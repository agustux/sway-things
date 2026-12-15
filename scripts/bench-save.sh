#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Measures what saving the settings costs on this machine's disk: times Applier::persist (settings files, history
# snapshot, generated files and manifest, each written with fsync) and the reads of the settings files, and prints the
# median, the 90th and 99th percentile and the maximum. Runs the ignored test apply::bench of the core in a directory of
# its own and removes it; the user's own files are never touched, and sway isn't started.
#
# Measure on the file system the settings live on: the default directory is under ~/.cache, since /tmp is often a
# tmpfs, where fsync costs nothing.
#
# Usage: scripts/bench-save.sh [--runs N] [--load] [--release] [DIR]
#   --runs N    how many saves to time (default 200)
#   --load      write a large file in DIR meanwhile, as a copy or a download would, so fsync has to wait
#   --release   build the test optimized, as the packages are
#   DIR         where to measure (default ~/.cache/sway-things-bench)

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"

runs=200
load=false
profile=()
dir=
while (($# > 0)); do
  case $1 in
    --runs)
      runs=${2:?--runs needs a number}
      shift 2
      ;;
    --load)
      load=true
      shift
      ;;
    --release)
      profile=(--release)
      shift
      ;;
    -*)
      echo "usage: $0 [--runs N] [--load] [--release] [DIR]" >&2
      exit 2
      ;;
    *)
      dir=$1
      shift
      ;;
  esac
done
dir=${dir:-${XDG_CACHE_HOME:-$HOME/.cache}/sway-things-bench}
mkdir -p "$dir"
dir=$(cd "$dir" && pwd)

cd "$(dirname "$0")/.."

# Built first, so the build doesn't run while the disk is loaded.
cargo test "${profile[@]}" -p sway-things-core --lib --no-run --quiet

if command -v findmnt >/dev/null; then
  echo "file system: $(findmnt -n -o SOURCE,FSTYPE -T "$dir")"
fi

loader=
cleanup() {
  if [[ -n $loader ]]; then
    kill "$loader" 2>/dev/null || true
    wait "$loader" 2>/dev/null || true
  fi
  rm -f "$dir/load"
}
trap cleanup EXIT

if $load; then
  echo "load: writing 1 GiB at a time to $dir/load"
  (
    while true; do
      dd if=/dev/zero of="$dir/load" bs=1M count=1024 status=none
    done
  ) &
  loader=$!
  sleep 2
fi

SWAY_THINGS_BENCH_DIR=$dir SWAY_THINGS_BENCH_RUNS=$runs \
  cargo test "${profile[@]}" -p sway-things-core --lib --quiet apply::bench -- --ignored --nocapture
