# SPDX-License-Identifier: AGPL-3.0-or-later
# Read by the command `office-harness-desktop` of the nix package.
#
# The server that starts at login is a copy in the data folder, which still
# needs the C library of the package it came from. This link keeps that package
# after an update and a garbage collection, until the app opens again and
# copies the new server.
(
  kept="${XDG_STATE_HOME:-$HOME/.local/state}/office-harness/nix-package"
  mkdir -p "${kept%/*}" && nix-store --realise @out@ --add-root "$kept"
) </dev/null >/dev/null 2>&1 &
