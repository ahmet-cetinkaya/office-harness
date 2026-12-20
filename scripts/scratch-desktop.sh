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
#   4. runs the app until you close it;
#   5. stops the scratch server by its process id, found as the only process
#      that holds the scratch database open (never by name), and runs
#      `office-harnessd unregister` with the scratch environment;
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
# The database is in the private folder (0080); an office that still has the
# old layout keeps it beside server.json.
readonly DATABASE_FILES=("private/office.db" "office.db")
readonly APP_FOLDER_NAME="office-harness"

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

# The ids of the processes that hold the file open: `lsof -t` when present,
# else a scan of /proc/*/fd. Prints ids only.
holders_of() {
  local file=$1
  if command -v lsof >/dev/null 2>&1; then
    lsof -t -- "$file" 2>/dev/null || true
    return
  fi
  local link
  for link in /proc/[0-9]*/fd/*; do
    if [[ "$(readlink "$link" 2>/dev/null)" == "$file" ]]; then
      link=${link#/proc/}
      echo "${link%%/*}"
    fi
  done | sort -u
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

database=""
for candidate in "${DATABASE_FILES[@]}"; do
  if [[ -e "$XDG_DATA_HOME/$APP_FOLDER_NAME/$candidate" ]]; then
    database="$XDG_DATA_HOME/$APP_FOLDER_NAME/$candidate"
    break
  fi
done
if [[ -n "$database" ]]; then
  mapfile -t server_ids < <(holders_of "$(realpath "$database")")
  if [[ ${#server_ids[@]} -gt 1 ]]; then
    echo "more than one process holds $database: ${server_ids[*]}; stop them yourself" >&2
    exit 1
  fi
  if [[ ${#server_ids[@]} -eq 1 ]]; then
    echo "stopping the scratch server, process ${server_ids[0]}"
    kill "${server_ids[0]}"
  fi
fi

"$server_binary" unregister

after=$(record_login_folders)
if [[ "$before" != "$after" ]]; then
  echo "your real login folders changed during the run:" >&2
  diff <(echo "$before") <(echo "$after") >&2 || true
  exit 1
fi
echo "your real login folders did not change"
