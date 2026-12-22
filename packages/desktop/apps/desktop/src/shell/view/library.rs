//! Studio's Library, after ChatGPT's Library and Claude's Artifacts page: the images,
//! documents and pages chats made, newest first, as a grid of previews. A file counts when it
//! sits in a chat's folder and changed while that chat ran; everything in a Chat-mode scratch
//! folder counts. Code and build output stay out: projects already hold those.
//!
//! The page shares `Route::Automations` with Scheduled (a full page that isn't a chat), which
//! keeps this fork's footprint off the ~60 places that match on `Route`. [`FullPage`] says which of
//! the two that route shows.

use std::cell::OnceCell;
use std::path::Path;
use std::rc::Rc;

use opencode_kernel::Slot;
use rune::{Color, El, TextStyle, Tx, col, el, row, spacer, text};
use rustc_hash::FxHashMap;

use crate::App;
use crate::palette::Pal;

pub(crate) static LIBRARY: Slot<Library> = Slot::new();

#[derive(Default)]
pub(crate) struct Library {
    pub(crate) page: FullPage,
    scan: Scan,
    filter: Filter,
}

/// Which full page `Route::Automations` shows.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FullPage {
    #[default]
    Scheduled,
    Library,
}

/// Finding the files: nothing yet, a worker walking folders (over the last scan's files, if any),
/// the same worker drawing previews for the files it listed, or all of it done and when.
#[derive(Default)]
enum Scan {
    #[default]
    Idle,
    Walking { last: Option<Rc<[Item]>> },
    Previewing { items: Rc<[Item]> },
    Ready { items: Rc<[Item]>, at_ms: i64 },
}

impl Scan {
    /// The files to show, however far the scan has got.
    fn items(&self) -> Option<&Rc<[Item]>> {
        match self {
            Scan::Idle => None,
            Scan::Walking { last } => last.as_ref(),
            Scan::Previewing { items } | Scan::Ready { items, .. } => Some(items),
        }
    }
}

enum Event {
    Opened { now_ms: i64 },
    Listed { items: Rc<[Item]> },
    Previewed { at: usize, thumb: rune::Pixels },
    Finished { now_ms: i64 },
    /// The app came to rest with the page closed.
    Rested,
}

#[derive(PartialEq, Eq)]
enum Effect {
    None,
    StartScan,
}

/// Opening the page rescans once its last result is a minute old; a scan in flight is left be.
fn step(scan: &mut Scan, event: Event) -> Effect {
    match (&*scan, event) {
        (Scan::Walking { .. } | Scan::Previewing { .. }, Event::Opened { .. }) => Effect::None,
        (Scan::Ready { at_ms, .. }, Event::Opened { now_ms }) if now_ms - at_ms < RESCAN_MS => Effect::None,
        (_, Event::Opened { .. }) => {
            *scan = Scan::Walking { last: scan.items().cloned() };
            Effect::StartScan
        }
        (_, Event::Listed { items }) => {
            *scan = Scan::Previewing { items };
            Effect::None
        }
        (Scan::Previewing { items }, Event::Previewed { at, thumb }) => {
            if let Some(item) = items.get(at) {
                _ = item.thumb.set(thumb);
            }
            Effect::None
        }
        (_, Event::Finished { now_ms }) => {
            let items = scan.items().cloned().unwrap_or_else(|| Rc::from([]));
            *scan = Scan::Ready { items, at_ms: now_ms };
            Effect::None
        }
        (Scan::Ready { .. }, Event::Rested) => {
            *scan = Scan::Idle;
            Effect::None
        }
        (_, Event::Previewed { .. } | Event::Rested) => Effect::None,
    }
}

const RESCAN_MS: i64 = 60_000;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Images,
    Documents,
    Pages,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Image,
    Document,
    Page,
}

struct Item {
    path: Box<str>,
    name: Box<str>,
    ext: Box<str>,
    kind: Kind,
    modified_ms: i64,
    session: Box<str>,
    chat: Box<str>,
    thumb: OnceCell<rune::Pixels>,
}

/// Opens the Library page (sidebar's Library row).
pub(crate) fn open(s: &mut App, tx: &mut Tx) {
    let now_ms = *s.now_ms;
    let lib = s.kernel.slots.get_mut(&LIBRARY);
    lib.page = FullPage::Library;
    let effect = step(&mut lib.scan, Event::Opened { now_ms });
    if *s.route != crate::Route::Automations || s.settings_open() {
        crate::automations::open(s, tx);
    }
    if effect == Effect::StartScan {
        start_scan(s);
    }
    tx.instant();
}

/// Whether `Route::Automations` shows the Library rather than Scheduled.
pub(crate) fn showing(s: &App) -> bool {
    s.kernel.slots.get(&LIBRARY).page == FullPage::Library
}

/// Lets go of the previews (up to ~60 MB) once the app rests with the page closed.
pub(crate) fn on_rest(s: &mut App) {
    let open = *rune::Tracked::untracked(&s.route) == crate::Route::Automations && s.kernel.slots.untracked(&LIBRARY).page == FullPage::Library;
    if !open && matches!(s.kernel.slots.untracked(&LIBRARY).scan, Scan::Ready { .. }) {
        step(&mut s.kernel.slots.get_mut(&LIBRARY).scan, Event::Rested);
    }
}

/// Collects each chat's folder and running window on this thread, walks the folders on a
/// worker, and hands back the files, then their previews a few at a time.
fn start_scan(s: &mut App) {
    let mut sources: Vec<Source> = Vec::new();
    for info in s.sessions.iter().filter(|i| i.parent.as_deref().is_none() && !i.directory.is_empty()) {
        let chat = Chat { id: info.id.to_string().into(), title: info.title.clone(), from: info.created, to: info.updated.max(info.created) };
        match sources.iter_mut().find(|src| *src.dir == *info.directory.as_str()) {
            Some(src) => src.chats.push(chat),
            None => sources.push(Source {
                dir: info.directory.as_str().into(),
                scratch: opencode_kit::path::is_scratch(info.directory.as_str()),
                chats: vec![chat],
            }),
        }
    }
    // Files unchanged since the last scan keep its previews.
    let known: FxHashMap<Box<str>, i64> = s
        .kernel
        .slots
        .untracked(&LIBRARY)
        .scan
        .items()
        .map(|items| items.iter().filter(|i| i.thumb.get().is_some()).map(|i| (i.path.clone(), i.modified_ms)).collect())
        .unwrap_or_default();
    let deliver = s.deliverer();
    let spawned = std::thread::Builder::new().name("library-scan".into()).spawn(move || {
        let found = scan(&sources);
        let to_draw: Vec<(usize, Box<str>)> = found
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind == Kind::Image && &*f.ext != "svg")
            .take(MAX_THUMBS)
            .filter(|(_, f)| known.get(&f.path) != Some(&f.modified_ms))
            .map(|(at, f)| (at, f.path.clone()))
            .collect();
        deliver(Box::new(move |s: &mut App, tx: &mut Tx| {
            let scan = &mut s.kernel.slots.get_mut(&LIBRARY).scan;
            let last: FxHashMap<(&str, i64), &rune::Pixels> = scan
                .items()
                .map(|items| items.iter().filter_map(|i| Some(((&*i.path, i.modified_ms), i.thumb.get()?))).collect())
                .unwrap_or_default();
            let items: Rc<[Item]> = found
                .into_iter()
                .map(|f| Item {
                    thumb: last.get(&(&*f.path, f.modified_ms)).map_or_else(OnceCell::new, |&px| OnceCell::from(px.clone())),
                    path: f.path,
                    name: f.name,
                    ext: f.ext,
                    kind: f.kind,
                    modified_ms: f.modified_ms,
                    session: f.session,
                    chat: f.chat,
                })
                .collect();
            step(scan, Event::Listed { items });
            tx.settle();
        }));
        for batch in to_draw.chunks(PREVIEW_BATCH) {
            let drawn: Vec<(usize, Vec<u8>)> = batch
                .iter()
                .filter_map(|(at, path)| {
                    let bytes = std::fs::read(&**path).ok()?;
                    Some((*at, rune::raster_rgba_cover(&bytes, THUMB_PX, rune::ImageLimits::default()).ok()?))
                })
                .collect();
            deliver(Box::new(move |s: &mut App, tx: &mut Tx| {
                let scan = &mut s.kernel.slots.get_mut(&LIBRARY).scan;
                for (at, rgba) in drawn {
                    step(scan, Event::Previewed { at, thumb: rune::Pixels::from_rgba(THUMB_PX, THUMB_PX, rgba) });
                }
                tx.settle();
            }));
        }
        deliver(Box::new(|s: &mut App, _: &mut Tx| {
            let now_ms = *s.now_ms;
            step(&mut s.kernel.slots.get_mut(&LIBRARY).scan, Event::Finished { now_ms });
        }));
    });
    if spawned.is_err() {
        // Without a worker the page says it found nothing rather than spinning forever.
        let now_ms = *s.now_ms;
        step(&mut s.kernel.slots.get_mut(&LIBRARY).scan, Event::Finished { now_ms });
    }
}

struct Source {
    dir: Box<str>,
    scratch: bool,
    chats: Vec<Chat>,
}

struct Chat {
    id: Box<str>,
    title: Box<str>,
    from: i64,
    to: i64,
}

struct Found {
    path: Box<str>,
    name: Box<str>,
    ext: Box<str>,
    kind: Kind,
    modified_ms: i64,
    session: Box<str>,
    chat: Box<str>,
}

/// Thumbnail side in pixels: a 2x card.
const THUMB_PX: u32 = 360;
/// The newest this many make the page; older ones are dropped.
const MAX_ITEMS: usize = 300;
/// Only the newest this many get a decoded preview, bounding memory (~0.5 MB each).
const MAX_THUMBS: usize = 120;
/// Previews reach the page this many at a time, about a screenful a second.
const PREVIEW_BATCH: usize = 6;
/// A big folder stops being walked after this many entries.
const MAX_ENTRIES: usize = 40_000;
const MAX_DEPTH: usize = 6;
/// A file written this long before a chat began or after it last moved still counts as its own.
const SLACK_MS: i64 = 5 * 60_000;

fn scan(sources: &[Source]) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for src in sources {
        let mut seen = 0usize;
        walk(Path::new(&*src.dir), 0, &mut seen, &mut |path, modified_ms| {
            let Some((ext, kind)) = classify(path) else { return };
            let chat = if src.scratch {
                src.chats.iter().max_by_key(|c| c.to)
            } else {
                src.chats.iter().filter(|c| modified_ms >= c.from - SLACK_MS && modified_ms <= c.to + SLACK_MS).max_by_key(|c| c.to)
            };
            let Some(chat) = chat else { return };
            found.push(Found {
                path: path.to_string_lossy().into(),
                name: path.file_name().map(|n| n.to_string_lossy().into()).unwrap_or_default(),
                ext: ext.into(),
                kind,
                modified_ms,
                session: chat.id.clone(),
                chat: chat.title.clone(),
            });
        });
    }
    found.sort_unstable_by(|a, b| b.modified_ms.cmp(&a.modified_ms).then_with(|| a.path.cmp(&b.path)));
    found.dedup_by(|a, b| a.path == b.path);
    found.truncate(MAX_ITEMS);
    found
}

/// Depth-first walk that skips hidden folders, dependency and build output, and symlinks.
fn walk(dir: &Path, depth: usize, seen: &mut usize, on_file: &mut dyn FnMut(&Path, i64)) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        *seen += 1;
        if *seen > MAX_ENTRIES {
            return;
        }
        let Ok(ft) = entry.file_type() else { continue };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        if ft.is_dir() {
            if depth < MAX_DEPTH && !SKIP_DIRS.contains(&&*name) {
                walk(&entry.path(), depth + 1, seen, on_file);
            }
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        let modified_ms = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
        on_file(&entry.path(), modified_ms);
    }
}

const SKIP_DIRS: &[&str] = &[
    "node_modules", "target", "dist", "build", "out", "vendor", "Pods", "venv", "__pycache__", "coverage", "DerivedData", "bower_components",
];

fn classify(path: &Path) -> Option<(String, Kind)> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let kind = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "bmp" => Kind::Image,
        "pdf" | "md" | "docx" | "doc" | "xlsx" | "pptx" | "csv" | "rtf" => Kind::Document,
        "html" | "htm" => Kind::Page,
        _ => return None,
    };
    Some((ext, kind))
}

// ---- view ----

const TITLE: TextStyle = TextStyle::new(22.0, 560.0).lh(28.0);
const SUB: TextStyle = TextStyle::new(13.0, 440.0).lh(18.0);
const NAME: TextStyle = TextStyle::new(13.0, 520.0).lh(16.0);
const META: TextStyle = TextStyle::new(11.5, 440.0).lh(14.0);
const GAP: f32 = 16.0;
const ROW_GAP: f32 = GAP + 4.0;
/// The name and chat lines under a preview.
const CARD_TEXT_H: f32 = 44.0;
const CARD_MIN: f32 = 200.0;

/// The page: title, filters, and the grid (or what it's waiting on).
pub(crate) fn page(s: &App, p: &Pal, panel_sz: [f32; 2]) -> El {
    let lib = s.kernel.slots.get(&LIBRARY);
    let width = (panel_sz[0] - 64.0).clamp(240.0, 1120.0);
    let header = row().key("library-header").w_full().h(48.0).pl(14.0).center_y().child(super::collapsed_slot(s));
    let header = if super::chrome().sidebar_header() { header.window_drag_thresholded() } else { header };
    let body = match lib.scan.items() {
        None => message(p, "Looking through your chats…", ""),
        Some(items) => {
            let shown: Vec<usize> = (0..items.len()).filter(|&i| matches(lib.filter, items[i].kind)).collect();
            if shown.is_empty() {
                message(p, "Nothing here yet", "Images, documents and pages your chats make will show up here.")
            } else {
                grid(*s.now_ms, p, items.clone(), shown, width)
            }
        }
    };
    let content = col()
        .key("library-content")
        .w(width)
        .pb(48.0)
        .child(text("Library").role("heading").level(1).font(TITLE).color(p.text))
        .child(text("Images, documents and pages your chats made.").font(SUB).color(p.muted).mt(4.0))
        .child(filters(p, lib.filter).mt(20.0).mb(20.0))
        .child(body);
    let viewport = col().w_full().grow(1.0).shrink().min_h(0.0).scroll_fade(rune::ScrollFade::strength(16.0));
    let scroller = session_view::scroller::scroller("library-scroll")
        .bar(session_view::scroller::Bar::ScrollView)
        .build::<App>(p, viewport, col().w_full().center().pt(12.0).child(content));
    col().key("library-panel").w_full().h_full().min_h(0.0).child(header).child(scroller)
}

fn matches(filter: Filter, kind: Kind) -> bool {
    match filter {
        Filter::All => true,
        Filter::Images => kind == Kind::Image,
        Filter::Documents => kind == Kind::Document,
        Filter::Pages => kind == Kind::Page,
    }
}

fn filters(p: &Pal, current: Filter) -> El {
    let selected = p.studio.map_or(p.pressed, |st| st.composer);
    let chip = |key: &'static str, label: &'static str, f: Filter| {
        let on = current == f;
        row()
            .key(key)
            .role("tab")
            .label_static(label)
            .a11y_selected(on)
            .h(28.0)
            .px(12.0)
            .center()
            .radius(14.0)
            .fill(if on { selected } else { Color::TRANSPARENT })
            .hover(if on { selected } else { p.hover })
            .press(p.pressed)
            .child(text(label).font(NAME).color(if on { p.text } else { p.muted }))
            .on_press(move |s: &mut App, tx: &mut Tx| {
                s.kernel.slots.get_mut(&LIBRARY).filter = f;
                tx.instant();
            })
    };
    row()
        .key("library-filters")
        .role("tablist")
        .label_static("Show")
        .gap(6.0)
        .child(chip("library-all", "All", Filter::All))
        .child(chip("library-images", "Images", Filter::Images))
        .child(chip("library-docs", "Documents", Filter::Documents))
        .child(chip("library-pages", "Pages", Filter::Pages))
}

fn message(p: &Pal, title: &str, detail: &str) -> El {
    col()
        .key("library-message")
        .w_full()
        .pt(80.0)
        .gap(6.0)
        .center()
        .child(text(title.to_owned()).font(NAME).color(p.text))
        .children((!detail.is_empty()).then(|| text(detail.to_owned()).font(SUB).color(p.muted)))
}

/// The cards `shown` picks out of `items`, building only the rows in view.
fn grid(now_ms: i64, p: &Pal, items: Rc<[Item]>, shown: Vec<usize>, width: f32) -> El {
    let cols = (((width + GAP) / (CARD_MIN + GAP)).floor() as usize).max(1);
    let card_w = (width - GAP * (cols as f32 - 1.0)) / cols as f32;
    let rows = shown.len().div_ceil(cols);
    let p = *p;
    col().key("library-grid").w_full().growth(rune::GrowthSpec::default()).virtual_rows(
        rows,
        thumb_h(card_w) + CARD_TEXT_H + ROW_GAP,
        |_: &App, r| format!("library-row-{r}").into(),
        move |_: &App, r| {
            let chunk = &shown[r * cols..((r + 1) * cols).min(shown.len())];
            row()
                .w_full()
                .gap(GAP)
                .pb(if r + 1 < rows { ROW_GAP } else { 0.0 })
                .children(chunk.iter().map(|&i| card(&p, &items[i], card_w, now_ms)))
        },
    )
}

fn thumb_h(w: f32) -> f32 {
    (w * 0.75).round()
}

fn card(p: &Pal, item: &Item, w: f32, now_ms: i64) -> El {
    let tile = el().w(w).h(thumb_h(w)).radius(12.0).fill(p.layer2).clip_soft(12.0);
    let tile = match item.thumb.get() {
        Some(px) => tile.pixels_fit(px, rune::SurfaceFit::Fill),
        None => tile.center().child(
            col()
                .center()
                .gap(6.0)
                .child(text(item.ext.to_ascii_uppercase()).font(TextStyle::new(15.0, 640.0).lh(18.0)).color(p.muted))
                .child(text(kind_label(item.kind)).font(META).color(p.faint)),
        ),
    };
    let path = item.path.clone();
    let session = item.session.clone();
    col()
        .key(format!("library-item:{}", item.path))
        .role("button")
        .label(item.name.to_string())
        .w(w)
        .gap(8.0)
        .radius(14.0)
        .hover(p.hover)
        .press(p.pressed)
        .help(item.path.to_string())
        .child(tile)
        .child(
            col()
                .px(2.0)
                .pb(4.0)
                .gap(2.0)
                .child(text(item.name.to_string()).font(NAME).color(p.text).truncate())
                .child(
                    row()
                        .gap(4.0)
                        .child(text(item.chat.to_string()).font(META).color(p.muted).truncate().shrink().min_w(0.0))
                        .child(spacer().w(0.0))
                        .child(text(ago(now_ms - item.modified_ms)).font(META).color(p.faint)),
                ),
        )
        .on_press(move |s: &mut App, tx: &mut Tx| {
            s.open(&session, tx);
            s.open_workspace_file_viewer(&session, &path, false, None, true, tx);
        })
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Image => "Image",
        Kind::Document => "Document",
        Kind::Page => "Web page",
    }
}

fn ago(ms: i64) -> String {
    let min = ms.max(0) / 60_000;
    match min {
        0 => "just now".to_owned(),
        1..=59 => format!("{min}m ago"),
        60..=1439 => format!("{}h ago", min / 60),
        _ => format!("{}d ago", min / 1440),
    }
}
