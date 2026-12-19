use super::*;

/// Whether the new-session Easter egg is live and requires mounting the composer inline outside
/// `RetainedRegion`.
pub(super) fn egg_live(s: &App) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        s.kernel.slots.untracked(&crate::egg::EGG).live.is_some()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = s;
        false
    }
}

/// Untracked inputs shared between `draft` and its nested `draft-composer` region.
pub(super) fn composer_stamp(s: &App, p: &Pal) -> u64 {
    use std::hash::{Hash, Hasher};
    let missing = crate::location_missing::replaces_composer(s);
    let slot = s.kernel.slots.try_untracked(&super::composer::COMPOSER_EDITOR_REGION);
    let retained = !missing && !egg_live(s) && slot.is_some();
    // Refresh during every `Route::Draft` full view pass (including `draft_region` cache hits)
    // so `composer_on_change` re-arms `retained_only` once the sidebar has rendered the new title.
    if let Some(slot) = slot {
        slot.last_draft_title_hash
            .set(retained.then(|| super::composer::draft_title_hash(s)));
    }
    // When falling back to a plain inline composer (egg active or region slot absent), keep
    // stamping raw `s.composer` version because `composer_edit` reads it untracked.
    let fallback_edit_ver = (!missing && !retained).then(|| rune::Tracked::version(&s.composer));
    let mut h = std::hash::DefaultHasher::new();
    (
        super::shell_region_stamp(p),
        session_view::style::dock_w().to_bits(),
        (s.narrow(), s.layout.narrow.sm()),
        crate::speech::listening(s),
        super::project_servers_stamp(),
        (
            crate::plugin_host::composer_surfaces_version(s),
            crate::plugin_host::ui::tooltip::slot_version_any(s, &["pill:"]),
            crate::plugin_host::services::composer_state::ghost_version(s),
        ),
        (
            s.kernel.slots.version(&crate::egg::EGG),
            s.kernel.slots.version(&crate::new_worktree::NEW_WORKTREE),
            s.kernel.slots.version(&crate::location_missing::LOCATION_MISSING),
            missing,
            retained,
            super::draft_location::used_state(),
            s.draft_project().is_some_and(|proj| opencode_kit::model::project_git(&proj.id)),
        ),
        super::composer::selected_model_badge(s),
        (
            super::composer::composer_chrome_stamp_hash(s),
            super::composer::composer_draft_body_hash(s, p),
            fallback_edit_ver,
            super::composer::composer_launch_token(s),
        ),
    )
        .hash(&mut h);
    h.finish()
}

/// Only the swap that launches the session retires the draft this way. Rune has already
/// lifted the prompt and matched the composer, leaving the wordmark and location below
/// them. Clear the old ink before the dock passes it, so it can't reappear above the dock.
pub(crate) fn draft_handoff(s: &App, panel: El) -> El {
    use rune::{Curve, Easing, Transition};
    if let Route::Session { id, .. } = rune::Tracked::untracked(&s.route)
        && !s.settings_open()
        && rune::Tracked::untracked(&s.queue.starts).header_launching(id)
        && super::composer::composer_launch_token(s).is_some()
    {
        // The tray clears first. A broad feather passes up through the wordmark
        // as the whole page drifts down and slightly across, under the prompt.
        let mut exit = Transition::offset(1.5, 6.0).combined(Transition::opacity());
        exit.removal.reveal = Some(rune::Reveal { edge: rune::Edge::Top, feather: 288.0 });
        panel.child_exit(exit).child_exit_motion(Curve::tween(0.14, Easing::LINEAR))
    } else {
        panel
    }
}

fn draft_heading() -> El {
    el().key("draft-heading")
        .absolute(0.0, 0.0)
        .w_full()
        .h(1.0)
        .role("heading")
        .level(1)
        .label_static(opencode_i18n::t!("command.session.new"))
}

/// The new-session page, as Desktop's `new-session/view.tsx`: the wordmark about a quarter of
/// the way down, the composer 32 below it with where the session will start under that, and the
/// wordmark's Easter egg (`egg`) about them while it's out.
/// `panel_sz`: the panel's `(width, height)` last frame, so Frame 1 positions the wordmark at
/// exact `25.375%` without waiting a frame for `layout_with("draft")` (preventing any mid-fade jump).
pub(crate) fn draft_page(s: &App, p: &Pal, panel_sz: (f32, f32)) -> El {
    let (width, panel_h) = panel_sz;
    // A server that refused our credentials or runs an incompatible version covers the draft
    // (`new-session/route.tsx:42-102`); one that's away leaves it mounted and editable.
    if let Route::Draft(id) = &*s.route
        && let Some(tab) = s.tab(id)
        && let Some(cover) = super::server_unavailable::cover(&tab.server)
    {
        if let Some(slot) = s.kernel.slots.try_untracked(&super::composer::COMPOSER_EDITOR_REGION) {
            slot.last_draft_chrome_stamp.set(None);
            slot.last_draft_title_hash.set(None);
        }
        return col()
            .key("draft")
            .transition(rune::Transition::none())
            .grow(1.0)
            .w_full()
            .children(crate::speech::listening(s).then(draft_heading))
            .child(super::server_unavailable::panel(p, cover, &tab.server, Some(id)));
    }
    // The wordmark's top is 25.375% down the panel (`view.tsx:105`), under the 48 pt header;
    // fall back to the already-laid-out `panel` height (minus 28 pt debug status bar when visible)
    // on Frame 1 so there is zero vertical jump.
    let fallback_h = (panel_h > 0.0).then(|| if *s.diag.debug { (panel_h - 28.0).max(0.0) } else { panel_h });
    let draft_h = rune::memo::layout_with("draft", |r| r[3]).or(fallback_h);
    // Studio sits its greeting and composer lower, near the middle, as Codex's home does.
    let studio = p.studio.is_some();
    let chat = studio && chat_mode(s);
    let above_h = draft_h.map(|h| if studio { (0.38 * h - 48.0 - GREETING_H).max(0.0) } else { (0.25375 * h - 48.0).max(0.0) });
    let max_w = if studio { 720.0 } else { 880.0 };
    // Isolate `draft-composer` from raw `panel_sz`: only the folder path visibility
    // (`width > 560.0`) depends on panel width, so wide-window sidebar toggles still update
    // `egg::view::wordmark` with exact `width` (preserving `#3720` splash alignment and egg
    // pointer geometry) while reusing the entire composer + location subtree untouched.
    let show_folder = width > 560.0;
    let missing = crate::location_missing::replaces_composer(s);
    let egg = egg_live(s);
    if let Some(slot) = s.kernel.slots.try_untracked(&super::composer::COMPOSER_EDITOR_REGION) {
        slot.last_draft_chrome_stamp
            .set((!missing && !egg).then(|| super::composer::composer_chrome_stamp_hash(s)));
    }
    let wrap = rune::region_with("draft-composer", (composer_stamp(s, p), show_folder, chat), || {
        let primary = if missing {
            crate::location_missing::panel(s, p).max_w(max_w)
        } else if !egg
            && let Some(slot) = s.kernel.slots.try_untracked(&super::composer::COMPOSER_EDITOR_REGION)
        {
            composer_retained(s, p, &slot.draft_region).max_w(max_w)
        } else {
            composer(s, p).max_w(max_w)
        };
        let location_inputs = (
            super::shell_region_stamp(p),
            super::project_servers_stamp(),
            s.kernel.slots.version(&crate::new_worktree::NEW_WORKTREE),
            super::draft_location::used_state(),
            s.draft_project().is_some_and(|proj| opencode_kit::model::project_git(&proj.id)),
            show_folder,
        );
        // Sibling region keeps `has_retained` from propagating onto the location bar; the inner
        // wrapper preserves `"location"` as the row's layout key for `draft_location::folder`.
        // Studio's Chat mode has no project, so there's nothing to say where it starts.
        let location = rune::region_with("draft-location", (location_inputs, chat), || {
            col()
                .transition(rune::Transition::none())
                .w_full()
                .children((!chat).then(|| super::draft_location::location(s, p, show_folder)))
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            let composer = crate::egg::view::composer_part(s, primary);
            let composer = if egg { composer.paint_order(1) } else { composer };
            let tray = crate::egg::view::composer_part(s, location);
            let wrap = col()
                .key("draft-composer")
                .w_full()
                .mt(32.0)
                .gap(4.0)
                .child(composer)
                .child(tray)
                .children(crate::egg::view::front(s));
            crate::egg::view::composer_wrap(s, wrap)
        }
        #[cfg(target_arch = "wasm32")]
        col()
            .key("draft-composer")
            .w_full()
            .mt(32.0)
            .gap(4.0)
            .child(primary)
            .child(location)
    });
    let draft_pills = match &*s.route {
        Route::Draft(id) => crate::plugin_host::draft_pill_views(s, p, id),
        _ => Vec::new(),
    };
    let after = crate::plugin_host::draft_composer_after_slots(s, p);
    let content = col()
        .key("draft-content")
        .w_full()
        .max_w(max_w)
        .children(studio.then(|| mode_switch(p, chat)))
        .child(if studio { greeting(p, chat) } else { crate::egg::view::wordmark(s, p, width, above_h.map(|a| 48.0 + a), p.dark) })
        .children((!draft_pills.is_empty()).then(|| {
            row().key("activity-lane").w_full().mt(16.0).mb(-24.0).gap(6.0).center_y().children(draft_pills)
        }))
        .children({
            let before = crate::plugin_host::composer_before_slots(s, p, true);
            (!before.is_empty()).then(|| col().key("plugin-composer-before").w_full().mt(16.0).mb(-20.0).gap(6.0).children(before))
        })
        .child(wrap)
        .children((!after.is_empty()).then(|| col().key("plugin-draft-composer-after").w_full().mt(12.0).gap(8.0).children(after)));
    let above = match above_h {
        Some(h) => el().key("above").h(h).shrink(),
        None => el().key("above").grow(0.3),
    };
    let root = col()
        .key("draft")
        .paint_order(-1)
        .transition(rune::Transition::none())
        .grow(1.0)
        .w_full()
        .children(crate::speech::listening(s).then(draft_heading));
    #[cfg(not(target_arch = "wasm32"))]
    let root = root.children(crate::egg::view::under(s).into_iter().flatten());
    let header = row().key("header").h(48.0).pl(14.0).center_y().child(collapsed_slot(s));
    let header = if chrome().sidebar_header() { header.window_drag_thresholded() } else { header };
    // Studio animates a star field behind its home; each new chat gets its own sky.
    let root = root.children(studio.then(|| {
        let seed = match &*s.route {
            Route::Draft(id) => id.bytes().fold(0u64, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b))),
            _ => 0,
        };
        opencode_ui::studio_backdrop::backdrop(Some([width, panel_h]), p.bg_base, p.dark, seed, opencode_ui::studio_backdrop::Look::Home, !*s.appearance_state.reduced_motion)
    }));
    let root = root
        .child(header)
        .child(above)
        .child(col().key("draft-column").w_full().px(24.0).center().child(content))
        .child(el().key("below").grow(0.7))
        .children(super::home::tip::new_session(s, p));
    #[cfg(not(target_arch = "wasm32"))]
    let root = root.children(crate::egg::view::over(s, p));
    root
}

/// Studio's greeting line's height.
const GREETING_H: f32 = 36.0;

/// Studio's home greeting in place of the wordmark, as Codex greets a new chat.
fn greeting(p: &Pal, chat: bool) -> El {
    let line = if chat { "What's on your mind?" } else { "What should we build today?" };
    row()
        .key("studio-greeting")
        .w_full()
        .h(GREETING_H)
        .center()
        .child(text(line).font(rune::TextStyle::new(28.0, 440.0).lh(GREETING_H)).color(p.text))
}

const MODE_NS: &str = "studio";
const MODE_KEY: &str = "mode";

/// A Studio home is in Chat mode when its draft starts in a scratch folder: no project.
fn chat_mode(s: &App) -> bool {
    opencode_kit::path::is_scratch(s.draft_dir())
}

/// Whether New should open a chat rather than a project session: the person last picked Chat
/// on Studio's home.
pub(crate) fn new_opens_chat() -> bool {
    opencode_ui::themes::studio_active() && crate::storage::json(MODE_NS, MODE_KEY).is_some_and(|v| v == "chat")
}

/// Studio's Chat / Code switch above the greeting, as Claude's home switches modes. Chat moves
/// the draft to a fresh scratch folder; Code moves it back to the last used project.
fn mode_switch(p: &Pal, chat: bool) -> El {
    let selected = p.studio.map_or(p.pressed, |st| st.composer);
    let segment = |key: &'static str, label: &'static str, on: bool| {
        row()
            .key(key)
            .role("tab")
            .label_static(label)
            .a11y_selected(on)
            .h(28.0)
            .px(14.0)
            .center()
            .radius(8.0)
            .fill(if on { selected } else { rune::Color::TRANSPARENT })
            .hover(if on { selected } else { p.hover })
            .press(p.pressed)
            .child(text(label).font(rune::TextStyle::new(13.0, 520.0).lh(16.0)).color(if on { p.text } else { p.muted }))
    };
    let chat_btn = segment("studio-mode-chat", "Chat", chat).on_press(|s: &mut App, tx: &mut Tx| {
        crate::storage::set_json(MODE_NS, MODE_KEY, &serde_json::json!("chat"));
        s.start_scratch(crate::start_location::Scratch::Chat, tx);
    });
    let code_btn = segment("studio-mode-code", "Code", !chat).on_press(|s: &mut App, tx: &mut Tx| {
        crate::storage::set_json(MODE_NS, MODE_KEY, &serde_json::json!("code"));
        if !chat_mode(s) {
            return;
        }
        match s.last_used_project().or_else(|| s.projects.first()).map(|p| p.directory.clone()) {
            Some(dir) => s.set_draft_dir(dir),
            None => s.open_project_switcher(),
        }
        tx.settle();
    });
    row()
        .key("studio-mode-row")
        .w_full()
        .mb(20.0)
        .center()
        .child(
            row()
                .key("studio-mode")
                .role("tablist")
                .label_static("Mode")
                .px(3.0).py(3.0)
                .gap(2.0)
                .radius(11.0)
                .fill(p.layer2)
                .child(chat_btn)
                .child(code_btn),
        )
}
