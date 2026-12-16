#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Writes the index of the Sway Things wallpaper photos that the app and the CLI download from
# (crates/core/src/wallpaper/photos/wallpapers.toml, inside the core crate so it builds on its own): the photo
# repository's wallpapers.toml at the tag TAG, with the tag added. The core embeds the file, and its tests
# check that every entry is complete.
#
# Usage: scripts/update-wallpapers.sh TAG   (a tag of mowi12/sway-things-wallpapers, such as 2026.1)
#
# Needs the network and curl.

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"
if (($# != 1)); then
  echo "usage: $0 TAG" >&2
  exit 2
fi
tag=$1
if [[ ! $tag =~ ^[0-9]{4}\.[0-9]+$ ]]; then
  echo "error: $tag isn't a tag of the photo repository, such as 2026.1" >&2
  exit 2
fi

cd "$(dirname "$0")/.."
require curl

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl --fail --silent --show-error --location --proto =https --tlsv1.2 \
  --output "$work/upstream.toml" \
  "https://raw.githubusercontent.com/mowi12/sway-things-wallpapers/$tag/wallpapers.toml"

if ! grep -q '^version = 1$' "$work/upstream.toml"; then
  echo "error: the index of $tag isn't version 1, which this script knows" >&2
  exit 1
fi

{
  # REUSE-IgnoreStart
  echo '# SPDX-FileCopyrightText: 2026 Sway Things contributors'
  echo '# SPDX-License-Identifier: GPL-3.0-or-later'
  # REUSE-IgnoreEnd
  echo '#'
  echo "# Written by scripts/update-wallpapers.sh from the index of mowi12/sway-things-wallpapers at the tag $tag. Don't"
  echo '# edit it by hand: run the script with a newer tag.'
  echo '#'
  echo '# tag: the photos are downloaded from https://raw.githubusercontent.com/mowi12/sway-things-wallpapers/<tag>/<path>.'
  echo "tag = \"$tag\""
  # The upstream file without its leading comments and blank lines.
  sed -n '/^[^#]/,$p' "$work/upstream.toml"
} >"$work/wallpapers.toml"

index=crates/core/src/wallpaper/photos/wallpapers.toml
mv "$work/wallpapers.toml" "$index"
echo "$index: $(grep -c '^\[\[wallpaper\]\]$' "$index") photos of $tag"
