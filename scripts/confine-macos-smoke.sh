#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The smoke set of the macOS sandbox profile (0080 D4, A9). Run it on a Mac
# with a built server program:
#
#   scripts/confine-macos-smoke.sh <path to office-harnessd>
#
# It makes a scratch data folder, runs each command under the profile that a
# session gets, and prints one line per check. Every line must say "ok"
# before the switch of the macOS hiding is turned on; a failing `ps` or
# `git` means `process-info*` leaves the profile (D4). The script exits 1
# when any check fails, else 0.
set -u
failed=0

program="${1:?usage: $0 <path to office-harnessd>}"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
data_folder="$scratch/office"
mkdir -p "$data_folder/private" "$data_folder/hooks" "$data_folder/bin" "$data_folder/worktrees/agent"
echo "not a real token" > "$data_folder/private/token"
echo "{}" > "$data_folder/server.json"
profile="$("$program" confine --print-profile --data-folder "$data_folder")" || exit 1

check() {
  local name="$1"
  shift
  if (cd "$data_folder/worktrees/agent" && sandbox-exec -p "$profile" "$@") >/dev/null 2>&1; then
    echo "$name: ok"
  else
    echo "$name: FAILED"
    failed=1
  fi
}

refused() {
  local name="$1"
  shift
  if (cd "$data_folder/worktrees/agent" && sandbox-exec -p "$profile" "$@") >/dev/null 2>&1; then
    echo "$name: FAILED (allowed)"
    failed=1
  else
    echo "$name: ok (refused)"
  fi
}

check "nested sandbox" sandbox-exec -p '(version 1)(allow default)' true
check "ps of the own shell" sh -c 'ps -p $$'
check "pgrep" sh -c 'pgrep -f x; test $? -le 1'
check "git status in the worktree" sh -c 'git init -q . && git status --short'
check "ssh -V" ssh -V
refused "read the token" cat "$data_folder/private/token"
refused "list the private folder" ls "$data_folder/private"
refused "write server.json" sh -c "echo x >> '$data_folder/server.json'"
refused "rename the data folder" mv "$data_folder" "$scratch/moved"

exit "$failed"
