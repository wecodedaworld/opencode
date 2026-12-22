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
# The app runs the OpenCode server from ~/.opencode/bin, so rebuild that from this checkout too,
# then stop the old one; the app starts the new one.
( cd "$ROOT/../cli" && bun run script/build.ts --single --skip-web-ui --skip-install ) || { notify "Update stopped: the server didn't build. Details in ~/Library/Logs/OpenCode/fork-update.log"; exit 1; }
mkdir -p "$HOME/.opencode/bin"
cp "$ROOT/../cli/dist/cli-$(uname -s | tr A-Z a-z)-$(uname -m | sed s/x86_64/x64/)/bin/opencode" "$HOME/.opencode/bin/opencode.new" && mv -f "$HOME/.opencode/bin/opencode.new" "$HOME/.opencode/bin/opencode" || { notify "Update stopped: couldn't install the new server."; exit 1; }
"$HOME/.opencode/bin/opencode" service stop || true
# dev.sh gives the running app 10 s to quit before swapping it; if it needed longer, quit it
# here with more time and install the already built binary.
quit_app() {
  osascript -e "quit app \"${OPENCODE_RUNE_APP_NAME:-OpenCode Dev}\"" >/dev/null 2>&1 || true
  for _ in $(seq 1 120); do pgrep -f "/${OPENCODE_RUNE_APP_NAME:-OpenCode Dev}.app/Contents/MacOS/" >/dev/null || return 0; sleep 0.5; done
}
"$HERE/dev.sh" "$@" || { quit_app; "$HERE/dev.sh" "$@"; } || { notify "Update stopped: the new version didn't build. Details in ~/Library/Logs/OpenCode/fork-update.log"; exit 1; }
echo "== $(date '+%F %T') done"
