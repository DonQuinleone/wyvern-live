#!/usr/bin/env bash
# Renders the mock-ups to png/ with Playwright's Chromium.
set -euo pipefail
cd "$(dirname "$0")"
chrome=$(ls -d ~/Library/Caches/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell* | tail -1)
mkdir -p png
shot() { "$chrome" --headless --no-sandbox --allow-file-access-from-files --force-device-scale-factor=2 --window-size=1440,900 --virtual-time-budget=2000 --user-data-dir="$(mktemp -d "${TMPDIR:-/tmp}/shot.XXXXXX")" --screenshot="$PWD/png/$1.png" "file://$PWD/window.html?$2" 2>&1 | grep -v "written to" | head -3; }
shot audio-dark "screen=audio" & shot audio-light "screen=audio&theme=light" & shot fade-dark "screen=fade" & wait
shot fade-light "screen=fade&theme=light" & shot group-dark "screen=group" & shot show-dark "screen=show" & wait
shot show-light "screen=show&theme=light" & shot large-dark "screen=audio&text=200" & wait
