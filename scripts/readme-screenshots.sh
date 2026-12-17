#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Takes the README screenshots into docs/images/, in the dark and the light
# theme. The desktop webview runs headless in Chromium against a faked office
# server that holds a fixed demo office, with a fixed clock, window size, and
# time zone, so each run gives the same pictures. The browser runs with a
# scratch home folder, so no file of your own home shows or changes.
#
# Needs: `bun install --frozen-lockfile` and the Playwright Chromium
# (`bunx playwright install chromium` in src/apps/desktop).
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
# The browsers stay where the real home keeps them.
export PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$HOME/.cache/ms-playwright}"

scratch_home="$(mktemp -d)"
trap 'rm -rf "$scratch_home"' EXIT

mkdir -p "$repo_root/docs/images"
cd "$repo_root/src/apps/desktop"
HOME="$scratch_home" TZ=UTC LANG=C.UTF-8 \
  bunx playwright test --config playwright.screenshots.config.ts "$@"
