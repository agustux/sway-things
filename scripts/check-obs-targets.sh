#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Checks that the OBS project builds for the releases the rule in wiki/Packaging.md names: every release of Fedora,
# Ubuntu and Debian that its distribution still supports and OBS offers. Fails when a release the project builds is past
# its end of life, or when a supported release newer than the newest one the project builds is out and OBS offers it.
# Older supported releases the project doesn't build (too old for its requirements) count as chosen. Prints one
# Markdown bullet per finding, used by the weekly workflow to open an issue (scripts/report-obs-targets.sh).
#
# Reads the project's repositories and the distributions OBS offers from OBS's public API, and the releases and their
# end of life from endoflife.date.
#
# Check level: network (see scripts/run-checks.sh)
#
# Usage: scripts/check-obs-targets.sh
#
# Needs curl and jq.

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
no_arguments "$@"

require curl jq

readonly obs_api=https://api.opensuse.org/public
readonly project=home:mowi12:sway-things

fetch() {
  curl -fsSL --proto =https --retry 3 "$1" || {
    echo "error: can't download $1" >&2
    exit 1
  }
}

# The OBS projects our repositories build against (Fedora:44, Ubuntu:26.04, …) and the ones OBS offers.
built=$(fetch "$obs_api/source/$project/_meta" | sed -n 's/.*<path project="\([^"]*\)".*/\1/p' | sort -u)
offered=$(fetch "$obs_api/distributions" | sed -n 's/.*<project>\([^<]*\)<\/project>.*/\1/p' | sort -u)
if [[ -z $built || -z $offered ]]; then
  echo "error: OBS returned no repositories or no distributions" >&2
  exit 1
fi

today=$(date -u +%F)
findings=0

# check NAME PRODUCT: NAME is the OBS project prefix (Fedora), PRODUCT the endoflife.date product (fedora).
check() {
  local name=$1 product=$2 releases version eol newest
  # One line per release: version, release date, end of life.
  releases=$(fetch "https://endoflife.date/api/v1/products/$product" |
    jq -r '.result.releases[] | [.name, (.releaseDate // ""), (.eolFrom // "")] | @tsv')
  newest=$(sed -n "s/^$name:\([0-9][0-9.]*\)\$/\1/p" <<<"$built" | sort -V | tail -n 1)
  if [[ -z $newest ]]; then
    echo "error: the project builds no release of $name" >&2
    exit 1
  fi
  while IFS=$'\t' read -r version released eol; do
    if grep -qxF "$name:$version" <<<"$built"; then
      if [[ -n $eol && $eol < $today ]]; then
        echo "- $name $version reached its end of life on $eol. Remove its repository from OBS."
        findings=$((findings + 1))
      fi
    elif [[ -n $released && ! $released > $today ]] && [[ -z $eol || ! $eol < $today ]] &&
      [[ $(printf '%s\n' "$newest" "$version" | sort -V | tail -n 1) != "$newest" ]] &&
      grep -qxF "$name:$version" <<<"$offered"; then
      echo "- $name $version came out on $released and OBS offers it. Add its repository on OBS."
      findings=$((findings + 1))
    fi
  done <<<"$releases"
}

check Fedora fedora
check Ubuntu ubuntu
check Debian debian

if ((findings)); then
  exit 1
fi
echo "The OBS project builds every supported release of Fedora, Ubuntu and Debian it should." >&2
