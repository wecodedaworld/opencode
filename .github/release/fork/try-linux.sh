#!/usr/bin/env bash
# Runs a fork's Linux app on a clean machine with a virtual screen (`.github/workflows/release-fork.yml`).
#
#   try-linux.sh start  <folder> <version> <shots>   the AppImage opens a window and starts its own server
#   try-linux.sh update <folder> <version> <shots>   the older AppImage in <folder> updates itself to <version>
#   try-linux.sh refuse <folder> <version> <shots>   the older app, trusting another key, refuses <version>
set -euo pipefail
mode=$1 folder=$(realpath "$2") version=$3
mkdir -p "$4"
shots=$(realpath "$4")
log="$shots/$mode.log"

if ! command -v xdotool > /dev/null; then
  sudo apt-get update -qq
  sudo apt-get install -y -qq --no-install-recommends xvfb openbox xdotool imagemagick dbus-x11 mesa-vulkan-drivers \
    libvulkan1 libegl1 libgl1 libfontconfig1 libxkbcommon-x11-0 libxcursor1 libxi6 libxrandr2 fonts-dejavu-core zstd > /dev/null
fi
export DISPLAY=:97 HOME="$RUNNER_TEMP/home-$mode"
export XDG_CONFIG_HOME="$HOME/.config" XDG_CACHE_HOME="$HOME/.cache" XDG_DATA_HOME="$HOME/.local/share" XDG_STATE_HOME="$HOME/.local/state"
mkdir -p "$HOME"
Xvfb "$DISPLAY" -screen 0 1440x900x24 > /dev/null 2>&1 &
screen=$!
sleep 2
openbox > /dev/null 2>&1 &
trap 'pkill -f "$HOME" || true; kill "$screen" || true' EXIT

fail() {
  echo "::error::$1"
  import -window root "$shots/$mode-failed.png" || true
  ps -eo pid,args | grep -i opencode || true
  tail -60 "$log" || true
  exit 1
}
until_ok() { # <seconds> <what> <command...>
  local left=$1 what=$2
  shift 2
  until "$@"; do
    left=$((left - 2))
    [ "$left" -gt 0 ] || fail "$what"
    sleep 2
  done
}
version_of() { "$1" --version 2> /dev/null | grep -o '0\.0\.0-dev-[0-9.]*' | head -1; }
is_version() { [ "$(version_of "$1")" = "$2" ]; }
window() { xdotool search --onlyvisible --name OpenCode > /dev/null 2>&1; }
# The bundled server answers with its own version.
server() { pgrep -f 'opencode-cli.* serve|cli/.*opencode.* serve' > /dev/null; }

app="$HOME/OpenCode.AppImage"
if [ "$mode" = refuse ]; then
  mkdir "$HOME/app"
  tar --zstd -xf "$folder/OpenCode-linux-x64.tar.zst" -C "$HOME/app"
  app=$(find "$HOME/app" -type f -name opencode-dev -perm -u+x | head -1)
  [ -n "$app" ] || fail "no app in the archive"
  # Trust another key: every update is now one with a wrong signature.
  python3 - "$app" "$OPENCODE_RUNE_UPDATE_KEY" <<'PY'
import sys
path, key = sys.argv[1], bytes.fromhex(sys.argv[2])
data = open(path, "rb").read()
assert data.count(key) >= 1, "the app doesn't hold the update key"
open(path, "wb").write(data.replace(key, bytes([key[0] ^ 1]) + key[1:]))
PY
else
  install -m755 "$folder/OpenCode-linux-x64.AppImage" "$app"
fi
before=$(version_of "$app")
echo "starting $before"
if [ "$mode" != start ]; then export OPENCODE_RUNE_AUTO_INSTALL_ON_READY=1; fi
dbus-run-session -- "$app" > "$log" 2>&1 &
until_ok 90 "the app opened no window" window

case $mode in
  start)
    [ "$before" = "$version" ] || fail "the app is $before, not $version"
    until_ok 90 "the app started no server" server
    sleep 15
    window || fail "the window closed"
    import -window root "$shots/$mode.png"
    [ "$(identify -format %k "$shots/$mode.png")" -gt 200 ] || fail "the window is blank"
    ;;
  update)
    until_ok 420 "the app didn't update itself from $before to $version" is_version "$app" "$version"
    until_ok 90 "the updated app didn't open again" window
    sleep 10
    window || fail "the updated app closed"
    import -window root "$shots/$mode.png"
    ;;
  refuse)
    until_ok 300 "the app never checked the signature" grep -qiE 'signature|ed25519|verif' "$log"
    sleep 30
    is_version "$app" "$before" || fail "the app installed an update with a wrong signature"
    import -window root "$shots/$mode.png"
    grep -iE 'signature|ed25519|verif' "$log" | head -3
    ;;
esac
echo "$mode: ok ($before -> $(version_of "$app"))"
