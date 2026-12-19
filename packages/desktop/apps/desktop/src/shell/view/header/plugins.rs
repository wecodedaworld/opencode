//! Native Rust `session.header` triggers for the bundled `context` usage ring (order 10) and
//! `details` button (order 20), waking their PsychoScript VMs on demand when clicked.
//!
//! Parity references:
//! - Context ring and compact menu trigger:
//!   `packages/gui-plugins/src/context/indicator.tsx` (formerly `plugins/context/indicator.js`).
//! - Session details button, project gate, and `details.toggle` shortcut tooltip:
//!   `packages/gui-plugins/src/details` (formerly `plugins/details/init.js`).

mod context;

use std::borrow::Cow;
use std::hash::{Hash, Hasher};

use opencode_kit::model::{SessionInfo, Transcript};
use opencode_plugin_runtime::icons as plugin_icons;
use opencode_plugin_spec::SlotName;
use rune::{El, Tx, icon, row};

use crate::App;
use crate::palette::Pal;
use crate::plugin_host::{Life, Tier, commands, sources};
use crate::view::INSTANT;

use super::scoped;
use context::context_button;
pub(crate) use context::{ContextSnapshot, context_snapshot};

/// Slot order of the bundled `context` usage ring trigger in `session.header`.
const CONTEXT_ORDER: i64 = 10;
/// Slot order of the bundled `details` button trigger in `session.header`.
const DETAILS_ORDER: i64 = 20;
/// Default shortcut bound by bundled `plugins/details/init.js` (`AddCommand("toggle")`).
const DETAILS_DEFAULT_BIND: &str = "mod+shift+y";

struct HeaderPluginsEntry {
    plugins_id: u64,
    plugins_ver: u64,
    contrib_epoch: u64,
    keymap_ver: u64,
    locale_id: &'static str,
    context_on: bool,
    details_on: bool,
    details_bind_found: bool,
    details_bind_hash: u64,
    details_keycaps: Vec<String>,
}

fn compute_native_enabled(plugins: &crate::plugin_host::PluginHost, id: &str) -> bool {
    if plugins.is_disabled(id) {
        return false;
    }
    if let Some(p) = plugins.list.iter().find(|p| p.manifest.id == id) {
        let eligible_tier = matches!(p.tier, Tier::Bundled | Tier::Dev);
        let active_life = p.life.listed() || matches!(p.life, Life::Loading | Life::Errored { script: None, .. });
        let has_header_slot = || {
            p.half.contribs.borrow().slots.iter().any(|sl| sl.spec.at == SlotName::SessionHeader)
        };
        return eligible_tier && active_life && !has_header_slot();
    }
    plugins.plugin_available(id)
}

/// Caches `context` / `details` eligibility, the `"details.toggle"` command bind digest, and its
/// precomputed localized keycaps by
/// `(Tracked::id(&s.plugins), Tracked::version(&s.plugins), plugin_host::contrib::epoch(), keymap_ver, locale_id)`
/// so builds never linearly scan `plugins.list` or re-parse `Keybind`s on every header render.
fn with_header_plugins<R>(s: &App, f: impl FnOnce(&HeaderPluginsEntry) -> R) -> R {
    const CAP: usize = 4;
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::VecDeque<HeaderPluginsEntry>> =
            const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
    }
    let plugins_id = rune::Tracked::id(&s.plugins);
    let plugins_ver = rune::Tracked::version(&s.plugins);
    let contrib_epoch = crate::plugin_host::contrib::epoch();
    let keymap_ver = crate::keymap::overrides::version();
    let locale_id = opencode_i18n::locale().id();
    CACHE.with_borrow_mut(|entries| {
        if let Some(pos) = entries.iter().position(|e| {
            e.plugins_id == plugins_id
                && e.plugins_ver == plugins_ver
                && e.contrib_epoch == contrib_epoch
                && e.keymap_ver == keymap_ver
                && e.locale_id == locale_id
        }) {
            return f(&entries[pos]);
        }
        let plugins = rune::Tracked::untracked(&s.plugins);
        let context_on = compute_native_enabled(plugins, "context");
        let details_on = compute_native_enabled(plugins, "details");
        let mut details_bind_found = false;
        let mut details_bind_hash = 0u64;
        let mut details_keycaps = Vec::new();
        if details_on {
            for (_, p) in plugins.listed() {
                let c = p.half.contribs.borrow();
                if let Some(cmd) = c.commands.iter().find(|c| c.key == "details.toggle") {
                    details_bind_found = true;
                    let mut bh = std::hash::DefaultHasher::new();
                    cmd.spec.bind.as_deref().hash(&mut bh);
                    details_bind_hash = bh.finish();
                    details_keycaps = compute_details_keycaps(cmd.spec.bind.as_deref());
                    break;
                }
            }
            if !details_bind_found {
                details_keycaps = compute_details_keycaps(None);
            }
        }
        let next = HeaderPluginsEntry {
            plugins_id,
            plugins_ver,
            contrib_epoch,
            keymap_ver,
            locale_id,
            context_on,
            details_on,
            details_bind_found,
            details_bind_hash,
            details_keycaps,
        };
        let idx = if let Some(pos) = entries.iter().position(|e| e.plugins_id == plugins_id) {
            entries[pos] = next;
            pos
        } else {
            if entries.len() >= CAP {
                entries.pop_front();
            }
            entries.push_back(next);
            entries.len() - 1
        };
        f(&entries[idx])
    })
}

/// Whether the native header trigger should render for bundled (or `--plugin-dir` dev) plugin `id`:
/// returns `false` when the plugin is disabled, unavailable (`--no-plugins` or unbooted storybook
/// stage), overridden by a non-dev user/override plugin (`Tier::Override | Tier::User`), errored
/// or untrusted, or when the plugin itself registered a live/recorded `session.header` JS slot.
fn native_enabled(s: &App, id: &str) -> bool {
    match id {
        "context" => with_header_plugins(s, |e| e.context_on),
        "details" => with_header_plugins(s, |e| e.details_on),
        _ => compute_native_enabled(rune::Tracked::untracked(&s.plugins).as_ref(), id),
    }
}

/// Reads localized message `key` for plugin `plugin_id` in `lang` (falling back to English, then
/// `fallback`), preferring the plugin's already-loaded in-memory `Catalogs` (avoiding repeated
/// directory reads in debug / `--plugin-dir` builds) before falling back to `sources::builtin_message`.
fn plugin_message(
    s: &App,
    plugin_id: &str,
    lang: &str,
    key: &str,
    fallback: &'static str,
) -> Cow<'static, str> {
    let plugins = rune::Tracked::untracked(&s.plugins);
    if let Some(p) = plugins.list.iter().find(|p| p.manifest.id == plugin_id) {
        let catalogs = p.half.catalogs.borrow();
        if let Some(msg) = catalogs.get(lang, key).or_else(|| catalogs.get("en", key)) {
            return msg;
        }
    }
    Cow::Borrowed(sources::builtin_message(plugin_id, lang, key).unwrap_or(fallback))
}

/// Zero-allocation, untracked-on-`s.plugins` memo version covering everything the native
/// `session.header` triggers depend on outside `header_info_hash` / `context_snapshot` / palette /
/// locale. Included in both `header_with_context()` and `session_body()`'s `header_page_inputs`
/// (when `with_header` is true) so popover close (scrim/Escape), shortcut edits, knob changes,
/// provider catalog updates, and plugin enable/disable refresh only `session-header` without
/// invalidating `timeline-area`, `timeline-fade`, or `composer-dock`.
pub(crate) fn version(s: &App) -> u64 {
    let plugins = rune::Tracked::untracked(&s.plugins);
    let (context_on, details_on, details_bind_found, details_bind_hash) = with_header_plugins(s, |e| {
        (e.context_on, e.details_on, e.details_bind_found, e.details_bind_hash)
    });
    let cat_stamp = (
        rune::Tracked::id(&s.composer_ext.pickers.catalog),
        rune::Tracked::version(&s.composer_ext.pickers.catalog),
    );
    let mut h = std::hash::DefaultHasher::new();
    (
        context_on,
        details_on,
        plugins.overlay.popover_open("context", "usage"),
        plugins.overlay.popover_open("details", "main"),
        cat_stamp,
        crate::keymap::overrides::version(),
    )
        .hash(&mut h);
    if details_on {
        (details_bind_found, details_bind_hash).hash(&mut h);
    }
    h.finish()
}

/// Builds all `session.header` action triggers for `info`, interleaving native `context` (order
/// 10) and `details` (order 20) triggers with any third-party or overridden `session.header`
/// plugin slots in exact declared `order`.
pub(super) fn header_actions(
    s: &App,
    p: &Pal,
    info: &SessionInfo,
    t: Option<&Transcript>,
    compact: bool,
    scope: &str,
    precomputed: Option<ContextSnapshot>,
) -> Vec<El> {
    // Studio centres its usage gauge in the header ([`studio_gauge`]), apart from the actions.
    let ctx_el = (p.studio.is_none() && native_enabled(s, "context"))
        .then(|| context_button(s, p, info, t, compact, scope, precomputed))
        .flatten();
    // Studio trades the session-details button for quick tools: the built-in browser and terminal.
    let studio = p.studio.is_some();
    let det_el = (!studio && native_enabled(s, "details"))
        .then(|| details_button(s, p, info, scope))
        .flatten();

    let plugin_els =
        crate::plugin_host::slot_with_orders(s, p, "session.header", &info.id, true, compact);
    // Stable sort: with no plugin slots this keeps `context` (10) before `details` (20).
    let mut ordered: Vec<(i64, El)> = Vec::with_capacity(plugin_els.len() + 2);
    ordered.extend(ctx_el.map(|el| (CONTEXT_ORDER, el)));
    ordered.extend(det_el.map(|el| (DETAILS_ORDER, el)));
    ordered.extend(plugin_els);
    if studio {
        ordered.push((DETAILS_ORDER, tool_button(p, &scoped(scope, "studio-browser"), &BROWSER_ICON, "Open browser", open_browser)));
        ordered.push((DETAILS_ORDER + 1, tool_button(p, &scoped(scope, "studio-terminal"), &TERMINAL_ICON, "Open terminal", |s, tx| s.toggle_terminal(tx))));
    }
    ordered.sort_by_key(|(order, _)| *order);
    ordered.into_iter().map(|(_, el)| el).collect()
}

/// Lucide `globe` and `square-terminal` (ISC licence, lucide.dev).
static BROWSER_ICON: rune::Icon = rune::Icon {
    name: "studio-header-browser",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></g>"#,
};
static TERMINAL_ICON: rune::Icon = rune::Icon {
    name: "studio-header-terminal",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m7 11 2-2-2-2"/><path d="M11 13h4"/><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/></g>"#,
};

fn tool_button(p: &Pal, key: &str, glyph: &'static rune::Icon, label: &str, press: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .help(label)
        .size(28.0, 28.0)
        .center()
        .radius(8.0)
        .hover(p.hover)
        .press(p.pressed)
        .hover_motion(INSTANT, INSTANT)
        .on_press(press)
        .child(icon(glyph, 16.0).color(p.icon))
}

/// Opens a blank page in the built-in browser, in this chat's side panel.
fn open_browser(app: &mut App, tx: &mut Tx) {
    let sid = app.active_session_id().map(str::to_owned);
    app.show_pane_tab(tx, |app| app.open_new_browser_tab_for_session(sid.as_deref(), "about:blank", None, true));
}

/// Studio's usage gauge, which its header sets in the middle rather than among the actions.
pub(super) fn studio_gauge(
    s: &App,
    p: &Pal,
    info: &SessionInfo,
    t: Option<&Transcript>,
    scope: &str,
    precomputed: Option<ContextSnapshot>,
) -> Option<El> {
    (p.studio.is_some() && native_enabled(s, "context")).then(|| context_button(s, p, info, t, false, scope, precomputed)).flatten()
}

#[inline]
pub(crate) fn with_colon_key<R>(a: &str, b: &str, f: impl FnOnce(&str) -> R) -> R {
    let len = a.len().saturating_add(1).saturating_add(b.len());
    if len <= 128 {
        let mut buf = [0u8; 128];
        buf[..a.len()].copy_from_slice(a.as_bytes());
        buf[a.len()] = b':';
        buf[a.len() + 1..len].copy_from_slice(b.as_bytes());
        if let Ok(key) = std::str::from_utf8(&buf[..len]) {
            return f(key);
        }
    }
    let mut owned = String::with_capacity(len);
    owned.push_str(a);
    owned.push(':');
    owned.push_str(b);
    f(&owned)
}

// ---------------------------------------------------------------------------------------------
// Native `details` button trigger

fn details_button(s: &App, p: &Pal, info: &SessionInfo, scope: &str) -> Option<El> {
    // Match `Sessions.Get(sid)` and `ofProject(session)` (`plugins/details/init.js:160, 223`).
    let info = s.session_untracked(info.id.as_str())?;
    crate::plugin_host::services::session::session_project_id(s, info)?;

    let open = rune::Tracked::untracked(&s.plugins).overlay.popover_open("details", "main");
    let lang = opencode_i18n::locale().id();
    let (details_bind_found, details_bind_hash) =
        with_header_plugins(s, |e| (e.details_bind_found, e.details_bind_hash));
    let inputs = (
        (p.theme, p.generation, p.dark, p.forced),
        lang,
        open,
        crate::keymap::overrides::version(),
        details_bind_found,
        details_bind_hash,
        crate::plugin_host::contrib::epoch(),
        crate::plugin_host::scope_epoch(crate::plugin_host::SurfaceScope::Header),
        rune::Tracked::untracked(&s.plugins).half("details").map(|h| h.epoch.get()),
    );
    let key_owned;
    let region_key = if scope.is_empty() {
        "details-trigger"
    } else {
        key_owned = scoped(scope, "details-trigger");
        key_owned.as_str()
    };
    Some(rune::region_with(region_key, inputs, || {
        let title = plugin_message(s, "details", lang, "title", "Session details");
        let tooltip = plugin_message(s, "details", lang, "tooltip", "Session details");
        let keys = details_keycaps(s);

        let mut btn = row()
            .role("button")
            .label(title.as_ref())
            .has_popup(rune::HasPopup::Dialog)
            .expanded(open)
            .help(tooltip.into_owned())
            .size(28.0, 28.0)
            .center()
            .radius(6.0)
            .hover(p.hover)
            .press(p.pressed)
            .hover_motion(INSTANT, INSTANT)
            .on_press(|s: &mut App, tx: &mut Tx| {
                commands::run_command(s, "details.toggle", tx);
            })
            .child(
                icon(plugin_icons::resolve("details", "window-analytics"), 16.0)
                    .color(if open { p.icon } else { p.icon_muted }),
            );
        if !keys.is_empty() {
            btn = btn.help_keys(keys);
        }
        if open {
            btn = btn.fill(p.pressed);
        }
        btn
    }))
}

fn compute_details_keycaps(recorded_bind: Option<&str>) -> Vec<String> {
    const ID: &str = "details.toggle";
    if let Some(strokes) = crate::keymap::sequence::first(ID) {
        return crate::keymap::sequence::caps(&strokes);
    }
    if let Some(override_kb) = crate::keymap::overrides::command(ID) {
        return override_kb.chords().first().copied().map(crate::keymap::caps).unwrap_or_default();
    }
    let chord = recorded_bind
        .and_then(|b| b.parse::<rune::Keybind>().ok())
        .and_then(|k| k.chords().first().copied())
        .or_else(|| {
            DETAILS_DEFAULT_BIND
                .parse::<rune::Keybind>()
                .ok()
                .and_then(|k| k.chords().first().copied())
        });
    chord.map(crate::keymap::caps).unwrap_or_default()
}

/// Active shortcut keycaps for `details.toggle` (matching `Commands.Keybind("details.toggle")`),
/// served from `HeaderPluginsEntry` so builds avoid parsing `Keybind`s; empty when unbound.
fn details_keycaps(s: &App) -> Vec<String> {
    with_header_plugins(s, |e| e.details_keycaps.clone())
}
