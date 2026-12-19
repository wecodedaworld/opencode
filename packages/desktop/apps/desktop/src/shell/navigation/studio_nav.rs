//! Studio's sidebar shortcuts and account menu, after Claude's and Codex's: New, Search,
//! Plugins, Design (Open Design) and Scheduled (automations) up top, and the person's name at the foot, opening a
//! menu with Settings, Usage and the rest.

use std::sync::OnceLock;

use opencode_ui::palette::Pal;
use opencode_ui::popup::{self, Item, Menu, MenuButton as _};
use rune::{Color, El, Icon, TextStyle, Tx, col, el, row, text};
use rune_theme_opencode::icons as ic;

use crate::App;
use crate::view::library::FullPage;
use crate::settings::pages::Page;

/// Where Open Design serves itself once started (its QUICKSTART's daemon address).
const OPEN_DESIGN_URL: &str = "http://127.0.0.1:7456";
const ACCOUNT_ANCHOR: &str = "studio-account";

/// Lucide `plus`, `plug`, `images` and `palette` (ISC licence, lucide.dev).
macro_rules! lucide {
    ($id:ident, $name:literal, $body:literal) => {
        static $id: Icon = Icon { name: $name, view: 24.0, body: concat!(r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#, $body, "</g>") };
    };
}
lucide!(PLUS, "studio-nav-plus", r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#);
lucide!(PLUG, "studio-nav-plug", r#"<path d="M12 22v-5"/><path d="M9 8V2"/><path d="M15 8V2"/><path d="M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/>"#);
lucide!(IMAGES, "studio-nav-images", r#"<path d="M18 22H4a2 2 0 0 1-2-2V6"/><path d="m22 13-1.296-1.296a2.41 2.41 0 0 0-3.408 0L11 18"/><circle cx="12" cy="8" r="2"/><rect width="16" height="16" x="6" y="2" rx="2"/>"#);
lucide!(PALETTE, "studio-nav-palette", r#"<circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>"#);

/// The rows above Projects and Recent.
pub(super) fn actions(p: &Pal, auto_active: bool, page: FullPage) -> El {
    let btn = super::list::action_btn;
    let library_active = auto_active && page == FullPage::Library;
    let scheduled_active = auto_active && page == FullPage::Scheduled;
    col()
        .w_full()
        .gap(3.0)
        .child(btn(p, "nav-new", &PLUS, "New", false).on_press(|s: &mut App, tx: &mut Tx| s.new_session(tx)))
        .child(btn(p, "nav-search", &ic::MAGNIFYING_GLASS, "Search", false).on_press(App::open_session_search))
        .child(btn(p, "nav-library", &IMAGES, "Library", library_active).on_press(crate::view::library::open))
        .child(btn(p, "nav-plugins", &PLUG, "Plugins", false).on_press(|s: &mut App, tx: &mut Tx| s.open_settings_page(Page::Extensions, tx)))
        .child(btn(p, "nav-design", &PALETTE, "Design", false).on_press(open_design))
        .child(
            btn(p, "nav-automations", &crate::automations::CLOCK, "Scheduled", scheduled_active).on_press(|s: &mut App, tx: &mut Tx| {
                // From the Library (same route) this switches pages instead of closing the route.
                let lib = s.kernel.slots.get_mut(&crate::view::library::LIBRARY);
                let from_library = lib.page == FullPage::Library;
                lib.page = FullPage::Scheduled;
                if from_library && *s.route == crate::Route::Automations && !s.settings_open() {
                    tx.instant();
                    return;
                }
                crate::automations::toggle(s, tx)
            }),
        )
}

/// Opens Open Design in the built-in browser, beside the current chat.
fn open_design(s: &mut App, tx: &mut Tx) {
    let sid = s.active_session_id().map(str::to_owned);
    s.show_pane_tab(tx, |s| s.open_new_browser_tab_for_session(sid.as_deref(), OPEN_DESIGN_URL, None, true));
}

/// The person's name and initial at the sidebar's foot; pressing it opens the account menu.
pub(super) fn account(s: &App, p: &Pal) -> El {
    let open = s.popup.open_at(ACCOUNT_ANCHOR);
    let name = person_name();
    let initial = name.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default();
    let ink = p.studio.map_or(p.text, |st| st.row_text);
    let button = row()
        .key(ACCOUNT_ANCHOR)
        .role("button")
        .label("Account and settings")
        .expanded(open)
        .h(36.0)
        .px(8.0)
        .gap(10.0)
        .center_y()
        .radius(8.0)
        .fill(if open { p.pressed } else { Color::TRANSPARENT })
        .hover(p.hover)
        .press(p.pressed)
        .menu_button(ACCOUNT_ANCHOR, |s: &mut App, tx: &mut Tx| {
            popup::open_drawn(s, menu(), ACCOUNT_ANCHOR.to_owned(), tx, |s: &mut App, picked, tx| {
                if let Some(id) = picked {
                    pick(s, id, tx);
                }
            });
        })
        .child(
            el().size(24.0, 24.0)
                .radius(12.0)
                .center()
                .fill(p.accent)
                .child(text(initial).font(TextStyle::new(11.5, 650.0).lh(14.0)).color(Color::WHITE)),
        )
        .child(text(name.to_owned()).font(TextStyle::new(13.0, 500.0).lh(16.0)).color(ink).truncate().shrink().min_w(0.0));
    col().key("studio-account-foot").w_full().pt(6.0).pb(8.0).child(button)
}

fn menu() -> Menu {
    Menu::new("Account")
        .min_width(220.0)
        .item(Item::new("acct:settings", "Settings").shortcut("⌘,"))
        .item(Item::new("acct:usage", "Usage"))
        .item(Item::new("acct:plugins", "Plugins and connectors"))
        .separator()
        .item(Item::new("acct:appearance", "Appearance"))
        .item(Item::new("acct:shortcuts", "Keyboard shortcuts"))
        .item(Item::new("acct:about", "About"))
}

fn pick(s: &mut App, id: &str, tx: &mut Tx) {
    tx.instant();
    match id {
        "acct:settings" => s.open_settings_page(Page::General, tx),
        "acct:usage" => {
            crate::plugin_host::commands::run_command(s, "usage.view", tx);
        }
        "acct:plugins" => s.open_settings_page(Page::Extensions, tx),
        "acct:appearance" => s.open_settings_page(Page::Appearance, tx),
        "acct:shortcuts" => s.open_settings_page(Page::Shortcuts, tx),
        "acct:about" => s.open_settings_page(Page::About, tx),
        _ => {}
    }
}

/// The signed-in person's full name from the system (`id -F` on macOS), else their user name,
/// read once.
fn person_name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        #[cfg(target_os = "macos")]
        if let Some(full) = std::process::Command::new("id").arg("-F").output().ok().and_then(|o| String::from_utf8(o.stdout).ok()) {
            let full = full.trim();
            if !full.is_empty() {
                return full.to_owned();
            }
        }
        std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "You".to_owned())
    })
}
