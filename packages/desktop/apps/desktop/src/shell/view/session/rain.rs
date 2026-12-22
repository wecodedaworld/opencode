//! Drives Studio's backdrop (`opencode_ui::studio_backdrop`). Every step of the rain redraws the
//! whole window, so what it costs is how often it steps: the shader clock steps up to 60 times a
//! second for as long as the window is on screen. This steps it at decorative rates, and only
//! while the window is in front: behind another app the rain holds still and an idle window draws
//! nothing.

use opencode_kernel::Slot;
use rune::{Live, Tracked, Tx, WakeKey};

use crate::{App, Route};

static RAIN: Slot<Rain> = Slot::new_untracked_mut();
const WAKE: WakeKey = WakeKey::new(0x5354_5544_5241_494e);
/// Seconds between steps on Home, at the rate decorative motion is capped at.
const HOME: f64 = 1.0 / rune::AnimRate::DEFAULT_ICON_FPS as f64;
/// Seconds between steps over a chat, where the rain is dimmer and the page behind it heavier.
const CHAT: f64 = 1.0 / 20.0;
/// A wake lands on a display refresh, which can come this much before its deadline.
const EARLY: f64 = 0.004;

struct Rain {
    /// Seconds of rain fallen so far, which the shader reads.
    fallen: Live<f32>,
    phase: Phase,
}

impl Default for Rain {
    fn default() -> Self {
        Self { fallen: Live::new(0.0), phase: Phase::Still }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Still,
    /// Falling, last moved `at` this clock time.
    Falling { at: f64 },
}

enum Event {
    /// The window polled at `now` with the rain in front, due to step `every` so many seconds.
    Shown { now: f64, every: f64 },
    /// It polled with the rain covered, off the page, or held by reduced motion.
    Away,
}

enum Effect {
    None,
    /// Wake at `due`.
    Wait { due: f64 },
    /// Move the rain on by `by` seconds, and wake at `due`.
    Fall { by: f64, due: f64 },
    Cancel,
}

fn step(phase: &mut Phase, event: Event) -> Effect {
    match (*phase, event) {
        (Phase::Still, Event::Away) => Effect::None,
        (Phase::Falling { .. }, Event::Away) => {
            *phase = Phase::Still;
            Effect::Cancel
        }
        (Phase::Falling { at }, Event::Shown { now, every }) if now - at >= every - EARLY => {
            *phase = Phase::Falling { at: now };
            Effect::Fall { by: now - at, due: now + every }
        }
        (Phase::Falling { at }, Event::Shown { every, .. }) => Effect::Wait { due: at + every },
        (Phase::Still, Event::Shown { now, every }) => {
            *phase = Phase::Falling { at: now };
            Effect::Wait { due: now + every }
        }
    }
}

/// The time the backdrop's shader reads, or `None` where reduced motion holds it still.
pub(crate) fn fallen(s: &App) -> Option<&Live<f32>> {
    if *s.appearance_state.reduced_motion {
        return None;
    }
    s.kernel.slots.try_untracked(&RAIN).map(|r| &r.fallen)
}

/// Seconds between steps of the rain this window shows, or `None` when it shows none or isn't in
/// front.
pub(crate) fn every(s: &App) -> Option<f64> {
    let every = match Tracked::untracked(&s.route) {
        Route::Draft(_) => HOME,
        Route::Session { .. } => CHAT,
        Route::Home | Route::Automations => return None,
    };
    let falls = opencode_ui::themes::studio_active()
        && !s.settings_open()
        && !Tracked::untracked(&s.plugins).window_blurred.get()
        && !*Tracked::untracked(&s.appearance_state.reduced_motion);
    falls.then_some(every)
}

/// Runs at the end of every poll. The new time reaches the shader without a view commit.
pub(crate) fn poll(s: &mut App, now: f64, tx: &mut Tx) {
    let event = match every(s).filter(|_| tx.window_visible()) {
        Some(every) => Event::Shown { now, every },
        None => Event::Away,
    };
    let rain = s.kernel.slots.get_or_default_mut_untracked(&RAIN);
    match step(&mut rain.phase, event) {
        Effect::None => {}
        Effect::Wait { due } => tx.wake_at_key(WAKE, due),
        Effect::Fall { by, due } => {
            rain.fallen.set(rain.fallen.get() + by as f32);
            tx.wake_at_key(WAKE, due);
        }
        Effect::Cancel => tx.cancel_wake(WAKE),
    }
}
