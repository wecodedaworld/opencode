#!/usr/bin/env bash
# Update for a build made from a git checkout: pulls the branch's GitHub fork, then rebuilds,
# reinstalls and relaunches the app through dev.sh. Started by Check for updates in such a build
# (`src/surfaces/fork_update.rs`); arguments pass through to dev.sh (for example --release).
set -uo pipefail
export PATH="$HOME/bin:$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
LOG="$HOME/Library/Logs/OpenCode/fork-update.log"
mkdir -p "$(dirname "$LOG")"
exec >>"$LOG" 2>&1
notify() { osascript -e "display notification \"$1\" with title \"OpenCode\"" >/dev/null 2>&1 || true; }
echo "== $(date '+%F %T') updating $(git -C "$ROOT" rev-parse --abbrev-ref HEAD)"
git -C "$ROOT" pull --ff-only || { notify "Update stopped: the code on this Mac has changes that clash with GitHub. Details in ~/Library/Logs/OpenCode/fork-update.log"; exit 1; }
# The server runs from this checkout too, so its packages follow the pull.
( cd "$ROOT/../.." && bun install && git checkout -- bun.lock ) || { notify "Update stopped: couldn't install the server's packages. Details in ~/Library/Logs/OpenCode/fork-update.log"; exit 1; }
"$HERE/dev.sh" "$@" || { notify "Update stopped: the new version didn't build. Details in ~/Library/Logs/OpenCode/fork-update.log"; exit 1; }
echo "== $(date '+%F %T') done"
