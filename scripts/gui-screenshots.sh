#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Runs the GUI tests (crates/gui/tests/gui/) on a private display and keeps a PNG of the window with every page, in
# light and dark. The display is GTK's Broadway backend, so no window opens on the desktop and no compositor is
# started. CI runs the same tests against a headless sway in scripts/check-integration.sh.
#
# Usage: scripts/gui-screenshots.sh [DIR [GROUP ...]]   (default: target/screenshots, every group of tests)
#
# GROUP is a part of the name of a group, such as "displays". The pages are in "contrast (light)" and "contrast (dark)".
#
# Needs cargo and gtk4-broadwayd (part of GTK 4).

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"
cd "$(dirname "$0")/.."

directory=$(realpath -m "${1:-target/screenshots}")
groups=("${@:2}")

require gtk4-broadwayd

runtime=$(mktemp -d)
chmod 700 "$runtime"
pid=""
cleanup() {
  if [[ -n $pid ]]; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
  rm -rf "$runtime"
}
trap cleanup EXIT

# The tests are built with this shell's environment, which cargo needs, and then run in one of their own (below).
executable=$(cargo test --locked --package sway-things-gui --test gui --no-run --message-format=json |
  grep '"name":"gui"' | grep -o '"executable":"[^"]*"' | tail -n 1 | cut -d '"' -f 4)
if [[ -z $executable ]]; then
  echo "error: cargo built no GUI tests" >&2
  exit 1
fi

# The daemon and the tests get their own XDG_RUNTIME_DIR, so the daemon's socket lives in $runtime (removed on exit)
# and never meets the socket of another run. Broadway also listens on TCP port 8080 + the display number; that bind is
# what tells whether a display is free, so try the next number while the daemon exits right away.
display=""
for number in $(seq 40 99); do
  XDG_RUNTIME_DIR=$runtime gtk4-broadwayd ":$number" >"$runtime/broadway.log" 2>&1 &
  pid=$!
  sleep 1
  if kill -0 "$pid" 2>/dev/null; then
    display=:$number
    break
  fi
  wait "$pid" 2>/dev/null || true
  pid=""
done
if [[ -z $display ]]; then
  echo "error: gtk4-broadwayd didn't start on any display from :40 to :99, last attempt:" >&2
  cat "$runtime/broadway.log" >&2
  exit 1
fi

rm -rf "$directory"
# Nothing from a running desktop: the tests see only their stand-ins, never the session this runs in. They start with
# an empty environment and an empty home of their own, as in the integration containers: no session bus, no sway or
# display, none of the user's files (enabled systemd units, environment.d, GTK settings and fonts), and a search path
# with only the system's programs. The language passes through, so scripts/update-website-screenshots.sh can set it.
home=$runtime/home
mkdir -p "$home"
environment=(HOME="$home" XDG_RUNTIME_DIR="$runtime" XDG_CONFIG_HOME="$home/.config" XDG_DATA_HOME="$home/.local/share"
  XDG_STATE_HOME="$home/.local/state" XDG_CACHE_HOME="$home/.cache" PATH=/usr/local/bin:/usr/bin:/bin
  GDK_BACKEND=broadway BROADWAY_DISPLAY="$display" GSK_RENDERER=cairo SWAY_THINGS_SCREENSHOTS="$directory")
for name in LANG LANGUAGE LC_ALL LC_MESSAGES LC_NUMERIC LC_TIME; do
  if [[ -n ${!name:-} ]]; then
    environment+=("$name=${!name}")
  fi
done
env -i "${environment[@]}" "$executable" --ignored ${groups[@]+"${groups[@]}"}
echo "Screenshots in $directory"
