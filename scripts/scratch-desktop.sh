#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Runs the desktop app against a scratch office for a hands-on check, so the
# run never meets your own office, data folder, or keyring entry.
#
# The desktop core always uses the default data folder, and every start of
# the app registers the login item and leaves the server running. So the
# script:
#   1. makes a new scratch folder and runs the scratch guard on it first, and
#      stops when the guard refuses it;
#   2. records the entries and modification times of ~/.config/systemd/user
#      and ~/.config/autostart of your real home;
#   3. points HOME, XDG_DATA_HOME, XDG_CONFIG_HOME, and XDG_RUNTIME_DIR into
#      the scratch folder and unsets DBUS_SESSION_BUS_ADDRESS. With no session
#      bus, the login item falls back to an XDG autostart entry, which lands
#      under the scratch HOME, not under your home;
#      The programs that the app opens get this empty home too, so a link opens
#      in the default browser of an empty home, not in yours;
#   4. runs the app until you close it;
#   5. stops the scratch server by the process id in its server.json, after a
#      check that this process runs the given server binary, stops with an
#      error when the server still runs, and runs `office-harnessd unregister`
#      with the scratch environment;
#   6. records the two folders of your real home again and stops with an
#      error on any difference.
#
# Build both binaries first, outside the scratch environment; the script does
# not run cargo inside it:
#   (cd src/apps/desktop && bunx tauri build --debug --no-bundle)
#
# Usage: scripts/scratch-desktop.sh <desktop app binary> <office-harnessd binary>
set -euo pipefail

readonly USAGE="usage: scripts/scratch-desktop.sh <desktop app binary> <office-harnessd binary>"
# The data folder of a release build and of a development build.
readonly APP_FOLDER_NAMES=("office-harness" "office-harness-dev")
readonly STOP_LIMIT_SECONDS=20

if [[ $# -ne 2 ]]; then
  echo "$USAGE" >&2
  exit 2
fi
app_binary=$(realpath "$1")
server_binary=$(realpath "$2")
for binary in "$app_binary" "$server_binary"; do
  if [[ ! -x "$binary" ]]; then
    echo "not an executable file: $binary" >&2
    exit 2
  fi
done

repository_root=$(cd "$(dirname "$0")/.." && pwd)
real_home=$HOME
real_runtime_folder=${XDG_RUNTIME_DIR:-}
watched_folders=("$real_home/.config/systemd/user" "$real_home/.config/autostart")

# The entries and modification times of the watched folders, one per line.
record_login_folders() {
  local folder
  for folder in "${watched_folders[@]}"; do
    if [[ -d "$folder" ]]; then
      find "$folder" -mindepth 1 -printf '%p %T@\n' | sort
    else
      echo "$folder absent"
    fi
  done
}

# Whether the process runs the given server binary, or the copy of it that the
# app puts into the scratch data folder for the start at login. The server hides
# its open files and its environment, but its command line can be read.
is_scratch_server() {
  local command_line
  command_line=$(ps -ww -p "$1" -o args= 2>/dev/null) || return 1
  [[ "$command_line" == "$server_binary" ||
    "$command_line" == "$server_binary "* ]] && return 0
  local folder_name
  for folder_name in "${APP_FOLDER_NAMES[@]}"; do
    [[ "$command_line" == "$XDG_DATA_HOME/$folder_name/bin/"* ]] && return 0
  done
  return 1
}

# Stops the server that the server file names and waits until it is gone.
stop_scratch_server() {
  local server_file=$1 server_id waited
  if [[ ! -f "$server_file" ]]; then
    echo "no scratch server to stop: $server_file does not exist"
    return
  fi
  server_id=$(sed -nE 's/.*"pid"[[:space:]]*:[[:space:]]*([0-9]+).*/\1/p' "$server_file")
  if [[ -z "$server_id" ]]; then
    echo "$server_file names no process; look for a scratch server and stop it yourself" >&2
    return 1
  fi
  if ! ps -p "$server_id" >/dev/null 2>&1; then
    echo "the scratch server, process $server_id, already ended"
    return
  fi
  if ! is_scratch_server "$server_id"; then
    echo "process $server_id of $server_file does not run $server_binary; look at it and stop it yourself" >&2
    return 1
  fi
  echo "stopping the scratch server, process $server_id"
  kill "$server_id"
  for ((waited = 0; waited < STOP_LIMIT_SECONDS; waited++)); do
    is_scratch_server "$server_id" || return 0
    sleep 1
  done
  echo "the scratch server, process $server_id, still runs after $STOP_LIMIT_SECONDS seconds; stop it yourself" >&2
  return 1
}

scratch_folder=$(mktemp -d "${TMPDIR:-/tmp}/office-scratch.XXXXXX")
echo "scratch folder: $scratch_folder"

cargo run --quiet --manifest-path "$repository_root/Cargo.toml" \
  -p office-harnessd --example scratch_guard -- "$scratch_folder"

before=$(record_login_folders)

# A relative WAYLAND_DISPLAY names a socket in the real runtime folder, which
# moves next; make it absolute first so the window still opens.
if [[ -n "${WAYLAND_DISPLAY:-}" && "$WAYLAND_DISPLAY" != /* && -n "$real_runtime_folder" ]]; then
  export WAYLAND_DISPLAY="$real_runtime_folder/$WAYLAND_DISPLAY"
fi

mkdir -p "$scratch_folder/home" "$scratch_folder/data" "$scratch_folder/config"
mkdir -m 700 "$scratch_folder/runtime"
export HOME="$scratch_folder/home"
export XDG_DATA_HOME="$scratch_folder/data"
export XDG_CONFIG_HOME="$scratch_folder/config"
export XDG_RUNTIME_DIR="$scratch_folder/runtime"
unset DBUS_SESSION_BUS_ADDRESS

app_status=0
"$app_binary" || app_status=$?
echo "the app ended with code $app_status"

is_server_stopped=true
for folder_name in "${APP_FOLDER_NAMES[@]}"; do
  stop_scratch_server "$XDG_DATA_HOME/$folder_name/server.json" || is_server_stopped=false
done

"$server_binary" unregister

after=$(record_login_folders)
if [[ "$before" != "$after" ]]; then
  echo "your real login folders changed during the run:" >&2
  diff <(echo "$before") <(echo "$after") >&2 || true
  exit 1
fi
echo "your real login folders did not change"

if [[ "$is_server_stopped" == false ]]; then
  exit 1
fi
