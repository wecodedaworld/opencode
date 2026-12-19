//! Studio: this fork's shape and depth layer. Every corner radius, lift and Studio-only colour
//! the redesign changes lives here, so tuning the look is a one-file edit and upstream merges
//! touch only the few call sites that read these values. Base colours live in the Studio theme
//! (`packages/ui/src/theme/themes/studio.json`), which also carries the `studio-*` colours read
//! into [`Ink`]: a theme without them (every stock theme) keeps the stock look.
//!
//! Depth comes from layered surfaces and soft drop shadows only: no backdrop blur, which pins
//! extra GPU memory on macOS (see `AGENTS.md`, Memory & performance guardrails).

use rune::{Color, Shadow, Theme};

/// The main session frame and the settings window.
pub const PANEL_RADIUS: f32 = 14.0;
/// The flush session frame's top-start corner, where it meets the sidebar (Studio only).
pub const PANEL_CORNER: f32 = 10.0;
/// The chat box (composer) and the popups that grow out of it.
pub const COMPOSER_RADIUS: f32 = 20.0;
/// Dialog cards.
pub const DIALOG_RADIUS: f32 = 16.0;
/// Menus and lists: added to each look's row radius and inset.
pub const MENU_RADIUS_EXTRA: f32 = 6.0;
/// The send and stop button: a 28 pt circle.
pub const SUBMIT_RADIUS: f32 = 14.0;
/// A sent prompt's bubble: a pill on one line, rounded on many (Studio only).
pub const BUBBLE_RADIUS: f32 = 18.0;
/// A sent prompt's bubble side padding (Studio only).
/// The kit's corner steps: buttons, fields and selects take `md`.
pub const KIT_RADIUS: rune_kit::Radius = rune_kit::Radius { xs: 3.0, sm: 6.0, md: 10.0, lg: 12.0, xl: 16.0 };
pub const BUBBLE_PAD_X: f32 = 16.0;

/// The Studio theme's own colours, present only when the active theme defines them.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    /// A sent prompt's bubble.
    pub bubble: Color,
    /// The chat box's fill.
    pub composer: Color,
    /// The send button's fill and its glyph.
    pub send: Color,
    pub send_ink: Color,
    /// A sidebar row's title at rest (bright, as Codex lists them).
    pub row_text: Color,
    /// Menus and popovers, a step above cards.
    pub menu: Color,
}

impl Ink {
    pub(crate) fn from_theme(t: &Theme) -> Option<Ink> {
        Some(Ink {
            bubble: t.try_color("studio-bubble")?,
            composer: t.try_color("studio-composer")?,
            send: t.try_color("studio-send")?,
            send_ink: t.try_color("studio-send-ink")?,
            row_text: t.try_color("studio-row-text")?,
            menu: t.try_color("studio-menu")?,
        })
    }
}

/// The chat box's lift: flat in Studio (it stands out by its lighter fill), `raised` otherwise.
pub fn composer_lift(p: &crate::palette::Pal) -> [Shadow; 4] {
    if p.studio.is_some() { [Shadow::default(); 4] } else { p.raised }
}

/// Soft, layered elevation stored back-to-front (`[far, near, ring, top]`), replacing
/// `palette::elevation`'s tighter drops in Studio: a wide ambient shadow, a close contact shadow,
/// a hairline ring and, in dark, a lit top edge. `far` is the lift (2 raised, 8 floating, 16 overlay).
pub fn elevation(dark: bool, far: f32) -> [Shadow; 4] {
    let drop = |y: f32, blur: f32, spread: f32, color| Shadow { y, blur, spread, color, ..Shadow::default() };
    let near = far / 2.0;
    let (white, black) = (Color::WHITE, Color::BLACK);
    if dark {
        return [
            drop(far * 1.5, far * 4.0, 0.0, black.alpha(0.38)),
            drop(near, near * 2.0 + 1.0, 0.0, black.alpha(0.32)),
            drop(0.0, 0.0, 0.5, white.alpha(0.07)),
            drop(-0.5, 0.0, 0.0, white.alpha(0.06)),
        ];
    }
    [
        drop(far * 1.5, far * 4.0, 0.0, black.alpha(0.07)),
        drop(near, near * 2.0 + 1.0, 0.0, black.alpha(0.06)),
        drop(0.0, 0.0, 0.5, black.alpha(0.08)),
        Shadow::default(),
    ]
}

/// A menu or popup's corner: Studio's 14, or the stock `radius`.
pub fn menu_radius(p: &crate::palette::Pal, radius: f32) -> f32 {
    if p.studio.is_some() { 14.0 } else { radius }
}

/// A menu row's corner: Studio's 8, or the stock `radius`.
pub fn menu_row_radius(p: &crate::palette::Pal, radius: f32) -> f32 {
    if p.studio.is_some() { 8.0 } else { radius }
}

/// A menu or popup's fill: Studio's menu grey, a step above its cards, or the stock `fill`.
pub fn menu_fill(p: &crate::palette::Pal, fill: Color) -> Color {
    p.studio.map_or(fill, |ink| ink.menu)
}

/// A 28 pt control's corner: a full pill in Studio (Codex's toolbar buttons), or the stock `radius`.
pub fn pill(p: &crate::palette::Pal, radius: f32) -> f32 {
    if p.studio.is_some() { 14.0 } else { radius }
}

/// A search field's corner inside a menu: Studio's 10, or the stock `radius`.
pub fn field_radius(p: &crate::palette::Pal, radius: f32) -> f32 {
    if p.studio.is_some() { 10.0 } else { radius }
}
