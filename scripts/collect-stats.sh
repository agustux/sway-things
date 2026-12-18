#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Collects the repository statistics for the website's /stats/ page into website/public/stats/data/, which the build
# copies into the site (website/src/stats/collect/). It reads the whole history of HEAD and its tags, so a shallow
# clone gives short charts. The pull requests, issues and workflow runs come from GitHub through gh: logged in, or with
# GH_TOKEN set. Without gh, or with --no-github, those charts say that they have no data.
#
# A collector that fails leaves its charts without data; with STATS_REQUIRED set, as the deploy does, it fails the
# script instead. The blames of the strata chart are cached in website/node_modules/.cache/sway-things-stats.
#
# Usage: scripts/collect-stats.sh [--no-github]
#
# Needs Node.js 22.12 or newer, git and the website's packages (`npm ci --prefix website`).

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"

github=1
for arg in "$@"; do
  case "$arg" in
    --no-github) github=0 ;;
    *)
      echo "usage: $0 [--no-github]" >&2
      exit 2
      ;;
  esac
done

cd "$(dirname "$0")/.."
require node git

if [[ ! -d website/node_modules/smol-toml ]]; then
  echo "error: needs the website's packages (npm ci --prefix website)" >&2
  exit 1
fi

args=(website/public/stats/data website/node_modules/.cache/sway-things-stats)
if ((github)) && ! command -v gh >/dev/null; then
  if [[ -n "${STATS_REQUIRED:-}" ]]; then
    echo "error: needs gh" >&2
    exit 1
  fi
  echo "no gh: the GitHub charts stay empty" >&2
  github=0
fi
((github)) || args+=(--no-github)

if [[ "$(git rev-parse --is-shallow-repository)" == true ]]; then
  echo "warning: a shallow clone, so the history charts start at its first commit" >&2
fi

rm -rf website/public/stats/data
echo "collecting the stats into website/public/stats/data"
node website/src/stats/collect/index.mjs "${args[@]}"
