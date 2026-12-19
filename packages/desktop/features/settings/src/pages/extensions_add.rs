//! Settings › Extensions' Add forms: an MCP server (by command, by URL or by pasting the JSON a
//! README gives), a plugin package, or a skill folder, saved into the global config through
//! `PATCH /api/experimental/config` so nobody has to open the file. Also the rows' Remove.

use opencode_kit::servers::ServerKey;
use opencode_ui::palette::{Pal, kit};
use opencode_ui::virtual_key::with_prefixed_key;
use opencode_ui::widgets;
use rune::{El, Key, KeyEvent, TextEdit, TextStyle, Tx, col, row, text};
use rune_kit::{ButtonVariant, ControlSize, Kit, TextArea, TextAreaMetrics, TextInput};
use rune_theme_opencode::icons as ic;
use serde_json::{Value, json};

use super::mcp_import;
use crate::host::SettingsHost;
use crate::jobs::{SettingsJob, SettingsRequest};

const MONO: TextStyle = TextStyle::new(12.0, 440.0).mono().lh(18.0);
const TITLE: TextStyle = TextStyle::new(13.0, 590.0).lh(18.0);
const HINT: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);
const PILL: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);

/// What an Add form adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Mcp,
    Plugin,
    Skill,
}

/// How the MCP form takes its server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Via {
    #[default]
    Command,
    Url,
    Json,
}

/// The form's lifecycle.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Phase {
    #[default]
    Closed,
    Editing { kind: Kind, error: Option<String> },
    Saving { kind: Kind },
}

/// What has been typed; kept while the form is closed so a mistaken Cancel loses nothing.
#[derive(Default)]
pub struct Fields {
    pub via: Via,
    pub name: TextEdit,
    pub command: TextEdit,
    pub env: TextEdit,
    pub url: TextEdit,
    pub headers: TextEdit,
    pub json: TextEdit,
    pub value: TextEdit,
}

#[derive(Default)]
pub struct Editor {
    pub phase: Phase,
    pub fields: Fields,
}

impl Editor {
    pub fn blur(&mut self) {
        let f = &mut self.fields;
        for e in [&mut f.name, &mut f.command, &mut f.env, &mut f.url, &mut f.headers, &mut f.json, &mut f.value] {
            e.focused = false;
        }
    }
}

/// A config edit in flight, carried through the job so its reply can say what happened.
#[derive(Clone, Debug)]
pub enum Edit {
    Added { kind: Kind, names: Vec<String> },
    Removed { kind: Kind, name: String },
}

pub enum Event {
    Open(Kind),
    Close,
    Pick(Via),
    Edited,
    Submit,
    Saved,
    Failed(String),
}

pub enum Effect {
    Save { body: Value, edit: Edit },
    Focus(&'static str),
}

pub fn step(ed: &mut Editor, event: Event) -> Vec<Effect> {
    match (&ed.phase, event) {
        (Phase::Saving { .. }, Event::Saved) => {
            ed.phase = Phase::Closed;
            ed.fields = Fields { via: ed.fields.via, ..Fields::default() };
            Vec::new()
        }
        (Phase::Saving { kind }, Event::Failed(error)) => {
            ed.phase = Phase::Editing { kind: *kind, error: Some(error) };
            Vec::new()
        }
        (Phase::Saving { .. }, _) => Vec::new(),
        (_, Event::Open(kind)) => {
            ed.phase = Phase::Editing { kind, error: None };
            vec![Effect::Focus(first_field(kind, ed.fields.via))]
        }
        (_, Event::Close) => {
            ed.phase = Phase::Closed;
            ed.blur();
            Vec::new()
        }
        (Phase::Editing { kind, .. }, Event::Pick(via)) => {
            let kind = *kind;
            ed.fields.via = via;
            ed.phase = Phase::Editing { kind, error: None };
            vec![Effect::Focus(first_field(kind, via))]
        }
        (Phase::Editing { kind, .. }, Event::Edited) => {
            ed.phase = Phase::Editing { kind: *kind, error: None };
            Vec::new()
        }
        (Phase::Editing { kind, .. }, Event::Submit) => {
            let kind = *kind;
            match build(kind, &ed.fields) {
                Ok((body, edit)) => {
                    ed.phase = Phase::Saving { kind };
                    vec![Effect::Save { body, edit }]
                }
                Err(error) => {
                    ed.phase = Phase::Editing { kind, error: Some(error) };
                    Vec::new()
                }
            }
        }
        _ => Vec::new(),
    }
}

fn first_field(kind: Kind, via: Via) -> &'static str {
    match (kind, via) {
        (Kind::Mcp, Via::Command) => "settings-add-command",
        (Kind::Mcp, Via::Url) => "settings-add-url",
        (Kind::Mcp, Via::Json) => "settings-add-json",
        _ => "settings-add-value",
    }
}

/// The `PATCH` body for what the form holds.
fn build(kind: Kind, f: &Fields) -> Result<(Value, Edit), String> {
    match kind {
        Kind::Mcp => {
            let entries = match f.via {
                Via::Command => vec![mcp_import::from_command(&f.name.text, &f.command.text, &f.env.text)?],
                Via::Url => vec![mcp_import::from_url(&f.name.text, &f.url.text, &f.headers.text)?],
                Via::Json => mcp_import::from_json(&f.name.text, &f.json.text)?,
            };
            let names = entries.iter().map(|(n, _)| n.clone()).collect();
            let servers: serde_json::Map<String, Value> = entries.into_iter().collect();
            Ok((json!({ "mcp": servers }), Edit::Added { kind, names }))
        }
        Kind::Plugin | Kind::Skill => {
            let value = f.value.text.trim();
            if value.is_empty() {
                return Err(match kind {
                    Kind::Plugin => "Enter a plugin package name, like opencode-wakatime.",
                    _ => "Enter a folder path or URL to load skills from.",
                }
                .into());
            }
            let key = if kind == Kind::Plugin { "plugins" } else { "skills" };
            Ok((json!({ key: { "add": [value] } }), Edit::Added { kind, names: vec![value.to_owned()] }))
        }
    }
}

/// Steps the form and runs what the step asks for.
pub fn dispatch(s: &mut dyn SettingsHost, event: Event, tx: &mut Tx) {
    tx.instant();
    let effects = step(&mut s.settings_pages_mut().extensions.add, event);
    for effect in effects {
        match effect {
            Effect::Save { body, edit } => spawn_patch(s, body, edit),
            Effect::Focus(key) => tx.focus_when_shown(key.to_owned(), tx.focus_visible()),
        }
    }
}

fn spawn_patch(s: &mut dyn SettingsHost, body: Value, edit: Edit) {
    let server = s.settings_pages().extensions.server.clone();
    s.spawn_job(SettingsJob::ForServer {
        server: server.clone(),
        request: SettingsRequest::PatchExtensions { server, body, edit },
    });
}

/// Removes an MCP server or a plugin package from the global config.
pub fn remove(s: &mut dyn SettingsHost, kind: Kind, name: String, tx: &mut Tx) {
    tx.instant();
    let body = match kind {
        Kind::Mcp => json!({ "mcp": { name.clone(): Value::Null } }),
        Kind::Plugin => json!({ "plugins": { "remove": [name.clone()] } }),
        Kind::Skill => json!({ "skills": { "remove": [name.clone()] } }),
    };
    spawn_patch(s, body, Edit::Removed { kind, name });
}

/// The reply to [`SettingsRequest::PatchExtensions`].
pub fn apply_patched(s: &mut dyn SettingsHost, server: ServerKey, edit: Edit, result: Result<(), String>, tx: &mut Tx) {
    if s.settings_pages().extensions.server != server {
        return;
    }
    tx.instant();
    let (kind, title) = match (&edit, &result) {
        (_, Err(_)) => (None, String::new()),
        (Edit::Added { kind, names }, Ok(())) => (Some(*kind), added_title(*kind, names)),
        (Edit::Removed { kind, name }, Ok(())) => (Some(*kind), format!("Removed {name}")),
    };
    match (&edit, result) {
        (Edit::Added { .. }, Ok(())) => dispatch(s, Event::Saved, tx),
        (Edit::Added { .. }, Err(e)) => dispatch(s, Event::Failed(e), tx),
        (Edit::Removed { name, .. }, Err(e)) => s.toast_fail(format!("Couldn't remove {name}"), e),
        (Edit::Removed { .. }, Ok(())) => {}
    }
    let Some(kind) = kind else { return };
    s.toast_succeed(title, "Saved to your global OpenCode config.".into());
    refresh(s, kind);
}

fn added_title(kind: Kind, names: &[String]) -> String {
    let what = match kind {
        Kind::Mcp => "MCP server",
        Kind::Plugin => "plugin",
        Kind::Skill => "skill source",
    };
    match names {
        [one] => format!("Added {what} {one}"),
        many => format!("Added {} {what}s", many.len()),
    }
}

fn refresh(s: &mut dyn SettingsHost, kind: Kind) {
    let server = s.settings_pages().extensions.server.clone();
    let request = match kind {
        Kind::Mcp => {
            s.sync_mcp("");
            if let Some(dir) = s.settings_pages().extensions.active_dir.clone().filter(|d| !d.is_empty()) {
                s.sync_mcp(&dir);
            }
            return;
        }
        Kind::Plugin => SettingsRequest::ReloadPlugins { server: server.clone() },
        Kind::Skill => SettingsRequest::ReloadSkills { server: server.clone() },
    };
    s.spawn_job(SettingsJob::ForServer { server, request });
}

/// The header's Add button for `kind`.
pub fn add_button<H: SettingsHost + 'static>(p: &Pal, kind: Kind) -> El {
    let (label, key) = match kind {
        Kind::Mcp => ("Add server", "settings-add-mcp"),
        Kind::Plugin => ("Add plugin", "settings-add-plugin"),
        Kind::Skill => ("Add skill folder", "settings-add-skill"),
    };
    widgets::button(label, ButtonVariant::Neutral)
        .icon(&ic::PLUS)
        .control_size(ControlSize::Regular)
        .on_press(move |s: &mut H, tx: &mut Tx| dispatch(s, Event::Open(kind), tx))
        .build(&kit(p))
        .key(key)
}

/// A row's Remove button.
pub fn remove_button<H: SettingsHost + 'static>(p: &Pal, kind: Kind, name: &str) -> El {
    let owned = name.to_owned();
    let btn = widgets::button("Remove", ButtonVariant::GhostMuted)
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut H, tx: &mut Tx| remove(s, kind, owned.clone(), tx))
        .build(&kit(p));
    with_prefixed_key("settings-remove-", name, |k| btn.key(k)).label(format!("Remove {name}"))
}

/// The open form for `kind`, if it is open.
pub fn view<H: SettingsHost + 'static>(s: &H, p: &Pal, kind: Kind) -> Option<El> {
    let ed = &s.settings_pages().extensions.add;
    let (open_kind, error, saving) = match &ed.phase {
        Phase::Closed => return None,
        Phase::Editing { kind, error } => (*kind, error.clone(), false),
        Phase::Saving { kind } => (*kind, None, true),
    };
    if open_kind != kind {
        return None;
    }
    let k = kit(p);
    let f = &ed.fields;
    let (title, fields) = match kind {
        Kind::Mcp => ("Add MCP server", mcp_fields::<H>(p, &k, f, saving)),
        Kind::Plugin => ("Add plugin", vec![input::<H>(&k, &f.value, "settings-add-value", "Package name, like opencode-wakatime or @scope/plugin", false, saving, |s| &mut s.fields().value)]),
        Kind::Skill => ("Add skill folder", vec![input::<H>(&k, &f.value, "settings-add-value", "Folder path or URL, like ~/my-skills", true, saving, |s| &mut s.fields().value)]),
    };
    let head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(text(title).font(TITLE).color(p.text).grow(1.0))
        .children((kind == Kind::Mcp).then(|| via_pills::<H>(p, f.via, saving)));
    let error_el = error.map(|e| text(e).key("settings-add-error").role("alert").font(HINT).color(p.danger).wrap().w_full());
    let submit = widgets::button(if saving { "Saving…" } else { "Add" }, ButtonVariant::Contrast)
        .control_size(ControlSize::Regular)
        .disabled(saving)
        .on_press(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Submit, tx))
        .build(&k)
        .key("settings-add-submit")
        .busy(saving);
    let cancel = widgets::button("Cancel", ButtonVariant::GhostMuted)
        .control_size(ControlSize::Regular)
        .disabled(saving)
        .on_press(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Close, tx))
        .build(&k)
        .key("settings-add-cancel");
    let foot = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(text("Saved to your global OpenCode config. Takes effect right away.").font(HINT).color(p.muted).grow(1.0).shrink().min_w(0.0).wrap())
        .child(cancel)
        .child(submit);
    Some(
        col()
            .key("settings-add-form")
            .w_full()
            .px(16.0)
            .py(16.0)
            .gap(12.0)
            .radius(10.0)
            .fill(p.layer2)
            .box_shadow(Pal::ring_in(p.border))
            .child(head)
            .children(fields)
            .children(error_el)
            .child(foot),
    )
}

fn via_pills<H: SettingsHost + 'static>(p: &Pal, on: Via, saving: bool) -> El {
    let pills = [(Via::Command, "Command"), (Via::Url, "URL"), (Via::Json, "Paste JSON")].into_iter().map(|(via, label)| {
        let picked = via == on;
        let pill = with_prefixed_key("settings-add-via-", label, |k| row().key(k))
            .role("tab")
            .label(label)
            .focusable(!saving)
            .focus_selected(picked)
            .h(24.0)
            .px(10.0)
            .center()
            .radius(6.0)
            .child(text(label).font(PILL).color(if picked { p.text } else { p.muted }));
        let pill = if picked { pill.fill(p.layer3).box_shadow(Pal::ring_in(p.border_muted)) } else { pill.hover(p.layer3) };
        if saving { pill } else { pill.on_press(move |s: &mut H, tx: &mut Tx| dispatch(s, Event::Pick(via), tx)) }
    });
    row().role("tablist").gap(4.0).children(pills)
}

fn mcp_fields<H: SettingsHost + 'static>(p: &Pal, k: &Kit, f: &Fields, saving: bool) -> Vec<El> {
    let name = labelled(p, "Name", input::<H>(k, &f.name, "settings-add-name", "Optional, filled in from the command or URL", false, saving, |s| &mut s.fields().name));
    match f.via {
        Via::Command => vec![
            name,
            labelled(p, "Command to start the server", input::<H>(k, &f.command, "settings-add-command", "npx -y @modelcontextprotocol/server-github", true, saving, |s| &mut s.fields().command)),
            labelled(p, "Environment variables", area::<H>(k, &f.env, "settings-add-env", "One per line: GITHUB_TOKEN=…", 2, saving, |s| &mut s.fields().env)),
        ],
        Via::Url => vec![
            name,
            labelled(p, "Server URL", input::<H>(k, &f.url, "settings-add-url", "https://mcp.example.com/mcp", true, saving, |s| &mut s.fields().url)),
            labelled(p, "Headers", area::<H>(k, &f.headers, "settings-add-headers", "One per line: Authorization: Bearer …", 2, saving, |s| &mut s.fields().headers)),
        ],
        Via::Json => vec![
            text("Paste the JSON from the server's README. Claude, Cursor, VS Code and OpenCode formats all work, and every server in it is added.").font(HINT).color(p.muted).wrap().w_full(),
            area::<H>(k, &f.json, "settings-add-json", "{ \"mcpServers\": { \"github\": { \"command\": \"npx\", \"args\": [\"-y\", \"@modelcontextprotocol/server-github\"] } } }", 6, saving, |s| &mut s.fields().json),
        ],
    }
}

fn labelled(p: &Pal, label: &'static str, field: El) -> El {
    col().w_full().gap(6.0).child(text(label).font(HINT).color(p.muted)).child(field)
}

/// The host's form fields, for the inputs' edit hooks.
trait FieldsMut {
    fn fields(&mut self) -> &mut Fields;
}

impl<H: SettingsHost + ?Sized> FieldsMut for H {
    fn fields(&mut self) -> &mut Fields {
        &mut self.settings_pages_mut().extensions.add.fields
    }
}

fn on_escape<H: SettingsHost + 'static>(s: &mut H, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key != Key::Escape {
        return false;
    }
    dispatch(s, Event::Close, tx);
    true
}

#[allow(clippy::too_many_arguments)]
fn input<H: SettingsHost + 'static>(k: &Kit, edit: &TextEdit, key: &'static str, placeholder: &'static str, mono: bool, saving: bool, get: fn(&mut H) -> &mut TextEdit) -> El {
    let field = TextInput::new(edit)
        .placeholder(placeholder)
        .label(placeholder)
        .spellcheck(false)
        .width(None)
        .disabled(saving)
        .on_edit(get)
        .on_change(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Edited, tx))
        .on_key(on_escape::<H>)
        .on_submit(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Submit, tx));
    let field = if mono { field.text_style(MONO) } else { field };
    field.build(k).key(key).w_full()
}

fn area<H: SettingsHost + 'static>(k: &Kit, edit: &TextEdit, key: &'static str, placeholder: &'static str, rows: usize, saving: bool, get: fn(&mut H) -> &mut TextEdit) -> El {
    let mut code = k.clone();
    code.metrics.text_area = Some(TextAreaMetrics { style: MONO, ..TextAreaMetrics::kit(k) });
    TextArea::new(edit)
        .placeholder(placeholder)
        .label(placeholder)
        .width(None)
        .auto_grow(rows, 14)
        .return_inserts_newline(true)
        .spellcheck(false)
        .disabled(saving)
        .on_edit(get)
        .on_change(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Edited, tx))
        .on_key(on_escape::<H>)
        .on_submit(|s: &mut H, tx: &mut Tx| dispatch(s, Event::Submit, tx))
        .build(&code)
        .key(key)
        .w_full()
}
