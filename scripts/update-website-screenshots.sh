#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Takes fresh screenshots of the app (scripts/gui-screenshots.sh, on GTK's Broadway backend: no window opens and no
# compositor starts) and copies those the website shows, in light and dark, into website/src/assets/screenshots/: the
# released pages marked "gallery" in website/src/data/released-pages.json, and Mouse & Touchpad. Part of a release pull request (wiki/Releasing.md).
# README.md shows those of Displays, Mouse & Touchpad and Network, so these three stay among the copied files.
#
# Usage: scripts/update-website-screenshots.sh
#
# Needs what scripts/gui-screenshots.sh needs (cargo, gtk4-broadwayd) and Node.js to read the page list.

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
no_arguments "$@"

cd "$(dirname "$0")/.."

require node

shots=$(mktemp -d)
trap 'rm -rf "$shots"' EXIT

# The groups of tests that take the pages: Displays with its displays comes from its own, after the pages.
groups=("contrast (light)" "contrast (dark)" "displays")

# The site is in American English: numbers and texts as an en-US user sees them. Only the screenshots count here: a
# test that fails on this machine (one that needs a program it lacks, or a stall on the slower Broadway backend) still
# leaves its pages' screenshots, and CI runs the tests against sway. A screenshot that is missing stops the script below.
if ! LC_ALL=C.UTF-8 LANG=C.UTF-8 LANGUAGE=en_US scripts/gui-screenshots.sh "$shots" "${groups[@]}"; then
  echo "warning: GUI tests failed on this machine, see above; checking that the screenshots are there" >&2
fi

mapfile -t ids < <(node -e '
  const pages = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"));
  console.log("mouse-touchpad");
  for (const page of pages) if (page.gallery) console.log(page.id);
' website/src/data/released-pages.json)

missing=()
for id in "${ids[@]}"; do
  for scheme in light dark; do
    [[ -f $shots/$id--$scheme.png ]] || missing+=("$id--$scheme.png")
  done
done
if ((${#missing[@]} > 0)); then
  echo "error: no screenshot ${missing[*]}; nothing was changed" >&2
  exit 1
fi

target=website/src/assets/screenshots
rm -f "$target"/*.png
for id in "${ids[@]}"; do
  for scheme in light dark; do
    cp "$shots/$id--$scheme.png" "$target/$id--$scheme.png"
  done
done

# The tests draw the pages in the frame of sway, with its title bar. A README can't round the corners of a picture, so
# they are round in the pictures themselves.
if [[ ! -d website/node_modules/sharp ]]; then
  echo "error: sharp is missing, run npm ci in website/ first" >&2
  exit 1
fi
node -e '
  const sharp = require("./website/node_modules/sharp");
  (async () => {
    for (const file of process.argv.slice(1)) {
      const { width, height } = await sharp(file).metadata();
      const size = "width=\"" + width + "\" height=\"" + height + "\"";
      const shape = "<svg " + size + "><rect " + size + " rx=\"12\"/></svg>";
      const rounded = await sharp(file)
        .ensureAlpha()
        .composite([{ input: Buffer.from(shape), blend: "dest-in" }])
        .png({ compressionLevel: 9 })
        .toBuffer();
      require("fs").writeFileSync(file, rounded);
    }
  })().catch((error) => {
    console.error(error);
    process.exit(1);
  });
' "$target"/*.png

echo "Screenshots of ${#ids[@]} pages in $target"
