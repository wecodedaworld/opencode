//! Check for updates in a build made from a git checkout (a fork installed with
//! `scripts/dev.sh`). The official feed would replace such a build with OpenCode's own, so here
//! Update asks the branch's GitHub remote instead: when it has new commits, a native dialog offers
//! to pull them, and `scripts/update-from-fork.sh` rebuilds, reinstalls and relaunches the app.
//!
//! The whole check runs on one background thread; `State` only guards against a second check
//! while one is asking or building.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

use opencode_feature_updater::dialog;

const TITLE: &str = "Updates";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Idle,
    Checking,
    Asking,
    /// The rebuild runs outside the app, which relaunches when it is done.
    Building,
}

enum Event {
    Check,
    Fetched(Fetch),
    Answered(bool),
    Launched(bool),
}

enum Fetch {
    Behind(u32),
    Current,
    Failed(&'static str),
}

enum Effect {
    Fetch,
    Ask(u32),
    Tell(dialog::Kind, &'static str),
    Launch,
}

fn step(state: &mut State, event: Event) -> Option<Effect> {
    let (next, effect) = match (*state, event) {
        (State::Idle, Event::Check) => (State::Checking, Some(Effect::Fetch)),
        (State::Building, Event::Check) => (State::Building, Some(Effect::Tell(dialog::Kind::Info, "An update is already building. OpenCode restarts when it is ready."))),
        (State::Checking, Event::Fetched(Fetch::Behind(n))) => (State::Asking, Some(Effect::Ask(n))),
        (State::Checking, Event::Fetched(Fetch::Current)) => (State::Idle, Some(Effect::Tell(dialog::Kind::Info, "You're up to date with GitHub."))),
        (State::Checking, Event::Fetched(Fetch::Failed(why))) => (State::Idle, Some(Effect::Tell(dialog::Kind::Error, why))),
        (State::Asking, Event::Answered(true)) => (State::Building, Some(Effect::Launch)),
        (State::Asking, Event::Answered(false)) => (State::Idle, None),
        (State::Building, Event::Launched(false)) => (State::Idle, Some(Effect::Tell(dialog::Kind::Error, "Couldn't start the update."))),
        (s, _) => (s, None),
    };
    *state = next;
    effect
}

static STATE: Mutex<State> = Mutex::new(State::Idle);

fn send(event: Event) -> Option<Effect> {
    let mut state = STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    step(&mut state, event)
}

/// The checkout this build came from, when it still has its git history.
fn source() -> Option<&'static Path> {
    let dir = Path::new(option_env!("OPENCODE_SOURCE_DIR")?);
    dir.join("../../.git").exists().then_some(dir)
}

/// Whether Update pulls from GitHub instead of the official feed.
pub fn active() -> bool {
    source().is_some()
}

/// Checks the fork for new commits and offers to install them. Returns `false` when this build
/// is not from a checkout, so the official updater handles the request.
pub fn check() -> bool {
    let Some(dir) = source() else { return false };
    let spawned = std::thread::Builder::new().name("opencode-fork-update".into()).spawn(move || {
        let mut effect = send(Event::Check);
        while let Some(e) = effect.take() {
            effect = match e {
                Effect::Fetch => send(Event::Fetched(fetch(dir))),
                Effect::Ask(n) => {
                    let changes = if n == 1 { "1 new change".to_owned() } else { format!("{n} new changes") };
                    let body = format!("{changes} on GitHub. Update now? OpenCode rebuilds in the background and restarts when it is ready, which can take 10 to 20 minutes.");
                    send(Event::Answered(dialog::confirm(TITLE, &body, "Update", "Later")))
                }
                Effect::Tell(kind, message) => {
                    dialog::alert(kind, TITLE, message);
                    None
                }
                Effect::Launch => send(Event::Launched(launch(dir))),
            };
        }
    });
    if spawned.is_err() {
        let _ = send(Event::Fetched(Fetch::Failed("Couldn't check for updates.")));
    }
    true
}

fn fetch(dir: &Path) -> Fetch {
    if !git(dir, &["fetch", "--quiet"]).is_some_and(|o| o.status.success()) {
        return Fetch::Failed("Couldn't reach GitHub. Check your connection and try again.");
    }
    let Some(out) = git(dir, &["rev-list", "--count", "HEAD..@{u}"]).filter(|o| o.status.success()) else {
        return Fetch::Failed("This branch isn't linked to a branch on GitHub yet.");
    };
    match String::from_utf8_lossy(&out.stdout).trim().parse::<u32>() {
        Ok(0) => Fetch::Current,
        Ok(n) => Fetch::Behind(n),
        Err(_) => Fetch::Failed("Couldn't check for updates."),
    }
}

fn git(dir: &Path, args: &[&str]) -> Option<std::process::Output> {
    Command::new("git").arg("-C").arg(dir).args(args).stdin(Stdio::null()).output().ok()
}

/// Starts the rebuild detached, so it outlives this app when dev.sh relaunches it.
fn launch(dir: &Path) -> bool {
    let mut cmd = Command::new("/bin/bash");
    cmd.arg(dir.join("apps/desktop/scripts/update-from-fork.sh"));
    if !cfg!(debug_assertions) {
        cmd.arg("--release");
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().is_ok()
}
