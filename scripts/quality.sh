#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Measures how good the tests are, for the weekly workflow (.github/workflows/quality.yml): mutation testing of the core
# with cargo-mutants shows code that runs but whose result no test checks, coverage with cargo-llvm-cov shows code no
# test runs. Both are signals for finding gaps, not targets: nothing here is a check that fails on a number.
#
#   mutants slice JOB JOBS DIR   the mutants of this week's slice, part JOB (0 … JOBS-1) of it: the core's mutants are
#                                split into SLICES (12) slices, one a week in turn, so all are tested every 12 weeks;
#                                QUALITY_SLICE=N picks the slice instead of the week
#   mutants changed SINCE DIR    the mutants in the lines of the core changed since SINCE (`7 days ago`), in a random
#                                order
#   coverage DIR                 the workspace's tests that run anywhere, with coverage: an HTML report and a summary
#   report DIR JOBS [--dry-run]  the findings in DIR as a comment on the open issue "Weekly test quality report", or a
#                                new one; with --dry-run, only print it. DIR holds the outputs of the steps above:
#                                mutants-changed/, mutants-slice-JOB/ for each of the JOBS parts, and coverage/; a part
#                                missing there, because its job failed before it wrote anything, is named without results
#
# A mutants run stops after QUALITY_MINUTES (default 300) and keeps what it tested, so a job ends inside its timeout.
# Its test binaries run with at most 8 GiB of memory and files of at most 1 GiB each.
#
# Needs cargo, cargo-mutants, prlimit (util-linux), and the GLib and PulseAudio headers the core builds with; coverage
# needs cargo-llvm-cov, the llvm-tools component and what the whole workspace builds with (GTK 4); report needs gh
# (logged in, or GH_TOKEN set) and targets the repository of the current checkout, or GH_REPO=owner/name if set.

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"

cd "$(dirname "$0")/.."

readonly slices=12
readonly title="Weekly test quality report"
# Lines of a list in the report; the rest is in the run's artifacts. An issue comment holds at most 65536 characters.
readonly list_lines=150

usage() {
  echo "usage: $0 mutants slice JOB JOBS DIR | mutants changed SINCE DIR | coverage DIR | report DIR JOBS [--dry-run]" >&2
  exit 2
}

# Writes the free memory and disk into FILE once a minute, until it is killed: the builds and the mutants' tests take
# both from the runner, and a job that ends shows how close it came to running out.
resources() {
  local file=$1 tmp=${TMPDIR:-/tmp}
  printf 'time\tmemory available (MiB)\tswap free (MiB)\tdisk free in %s (MiB)\n' "$tmp" >"$file"
  while true; do
    printf '%s\t%s\t%s\t%s\n' "$(date -u +%H:%M:%S)" \
      "$(awk '$1 == "MemAvailable:" { print int($2 / 1024) }' /proc/meminfo)" \
      "$(awk '$1 == "SwapFree:" { print int($2 / 1024) }' /proc/meminfo)" \
      "$(df --output=avail --block-size=M "$tmp" | tail -n 1 | tr -dc '0-9')" >>"$file"
    sleep 60
  done
}

# Prints the lowest free memory and disk in FILE of resources.
lowest_resources() {
  awk -F '\t' 'NR == 2 || (NR > 2 && $2 < memory) { memory = $2 }
    NR == 2 || (NR > 2 && $4 < disk) { disk = $4 }
    END { if (NR > 1) printf "lowest free memory: %d MiB, lowest free disk: %d MiB\n", memory, disk }' "$1"
}

# cargo mutants on the core with the given arguments, writing DIR/mutants.out; its stand-ins are test code.
mutants() {
  local dir=$1 status=0 sampler
  shift
  require cargo-mutants prlimit
  mkdir -p "$dir"
  # A mutant can make a loop allocate or write without end. Within cargo-mutants' test timeout that fills the memory or
  # the disk of a CI runner, which then dies with every result of its job. Each test binary runs with at most 8 GiB of
  # memory (half a runner's) and files of at most 1 GiB, so such a mutant aborts its own tests and counts as caught.
  # The builds have no limit; cargo runs only the test binaries through the target's runner.
  local host
  host=$(rustc -vV | sed -n 's/^host: //p')
  export "CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$host")_RUNNER=prlimit --as=$((8 << 30)) --fsize=$((1 << 30)) --"
  # With full debug info the core's test binaries take over 7 GB in the build directory, with line tables about 3 GB,
  # and they link faster. A panic still names its line.
  export CARGO_PROFILE_DEV_DEBUG=line-tables-only
  resources "$dir/resources.tsv" &
  sampler=$!
  # SIGINT makes cargo-mutants stop and write what it has; it exits 124 then, through timeout.
  timeout --signal=INT --kill-after=10m "${QUALITY_MINUTES:-300}m" \
    cargo mutants --package sway-things-core --features test-support --exclude stand_in.rs \
    --output "$dir" "$@" || status=$?
  kill "$sampler"
  wait "$sampler" || true
  lowest_resources "$dir/resources.tsv"
  # 2: mutants were missed, 3: tests timed out; both are findings. 124: stopped at the time limit.
  case $status in
    0 | 2 | 3) ;;
    124) echo "stopped after ${QUALITY_MINUTES:-300} minutes" >"$dir/stopped" ;;
    *) exit "$status" ;;
  esac
}

# The slice to test: QUALITY_SLICE, or the one of this week.
this_slice() {
  local slice=${QUALITY_SLICE:-$(($(date +%s) / 604800 % slices))}
  if [[ ! $slice =~ ^[0-9]+$ ]] || ((slice >= slices)); then
    echo "error: QUALITY_SLICE must be from 0 to $((slices - 1))" >&2
    exit 2
  fi
  echo "$slice"
}

# What part JOB of JOBS of SLICE tests, the heading of its section in the report.
slice_part() {
  echo "slice $(($3 + 1)) of $slices, part $(($1 + 1)) of $2"
}

mutants_slice() {
  local job=$1 jobs=$2 dir=$3 slice
  if [[ ! $job =~ ^[0-9]+$ || ! $jobs =~ ^[1-9][0-9]*$ ]] || ((job >= jobs)); then
    usage
  fi
  slice=$(this_slice)
  mkdir -p "$dir"
  slice_part "$job" "$jobs" "$slice" >"$dir/what"
  # A fixed order, so each slice holds the same mutants every time.
  mutants "$dir" --no-shuffle --shard "$((slice * jobs + job))/$((slices * jobs))" --sharding round-robin
}

mutants_changed() {
  local since=$1 dir=$2 base diff
  mkdir -p "$dir"
  # Written first, so the report names this part even when it fails here.
  echo "the lines of the core changed since $since" >"$dir/what"
  base=$(git rev-list -1 --before="$since" HEAD)
  if [[ -z $base ]]; then
    echo "error: no commit before $since; a shallow clone holds only the newest ones" >&2
    exit 1
  fi
  echo "the lines of the core changed since $since (${base:0:12})" >"$dir/what"
  diff=$dir/changed.diff
  git diff "$base" HEAD -- crates/core/src >"$diff"
  if [[ ! -s $diff ]]; then
    echo "no change" >"$dir/empty"
    return
  fi
  # In a random order: a week of many changes may not fit the time limit, and then the mutants tested are a sample of
  # all changed files rather than the first ones.
  mutants "$dir" --shuffle --in-diff "$diff"
}

coverage() {
  local dir=$1 status=0
  require cargo-llvm-cov
  mkdir -p "$dir"
  # The stand-ins are test code, as for the mutants. A failing test still leaves its coverage to report; the run fails
  # after the report is written.
  cargo llvm-cov --workspace --locked --no-fail-fast --ignore-filename-regex stand_in --no-report || status=$?
  cargo llvm-cov report --ignore-filename-regex stand_in --html --output-dir "$dir"
  cargo llvm-cov report --ignore-filename-regex stand_in --summary-only >"$dir/summary.txt"
  if ((status)); then
    echo "a test failed, so the coverage misses what it would have run" >"$dir/failed"
    exit "$status"
  fi
}

# The first lines of the input as a Markdown list item each, and a note on how many were left out.
listed() {
  local lines
  mapfile -t lines
  printf '%s\n' "${lines[@]:0:list_lines}" | sed "s/^/- \`/; s/\$/\`/"
  if ((${#lines[@]} > list_lines)); then
    echo "- … and $((${#lines[@]} - list_lines)) more, in the run's artifacts"
  fi
}

# The caught mutants in OUT (a mutants.out) whose tests hit a limit of their test binaries: Rust's message when an
# allocation fails at the memory limit, or the signal at the file size limit, in the mutant's log. A log names its mutant
# in its first line that starts with `*** `.
at_limit() {
  local out=$1 log
  if [[ ! -d $out/log || ! -f $out/caught.txt ]]; then
    return
  fi
  grep -rlE --include='*.log' 'memory allocation of [0-9]+ bytes failed|SIGXFSZ' "$out/log" | sort |
    while IFS= read -r log; do
      awk 'sub(/^\*\*\* /, "") { print; exit }' "$log"
    done | grep -Fx -f "$out/caught.txt" || true
}

# One section of the report for the mutants run in DIR.
mutants_section() {
  local dir=$1 out=$1/mutants.out count kind limited
  printf '### Mutants: %s\n\n' "$(head -n 1 "$dir/what")"
  if [[ -f $dir/empty ]]; then
    printf 'No change.\n\n'
    return
  fi
  if [[ ! -d $out ]]; then
    printf 'No results: the run failed before it tested a mutant.\n\n'
    return
  fi
  if [[ -f $dir/stopped ]]; then
    printf 'Stopped at the time limit; the mutants after it are tested again in this slice'"'"'s next turn.\n\n'
  fi
  for kind in caught missed timeout unviable; do
    count=0
    if [[ -f $out/$kind.txt ]]; then
      count=$(wc -l <"$out/$kind.txt")
    fi
    printf '%s %s' "$count" "$kind"
    [[ $kind == unviable ]] && printf '\n\n' || printf ', '
  done
  for kind in missed timeout; do
    if [[ -s $out/$kind.txt ]]; then
      if [[ $kind == missed ]]; then
        printf 'Missed (the tests still pass with this change):\n\n'
      else
        printf 'Timed out (the tests ran too long with this change):\n\n'
      fi
      listed <"$out/$kind.txt"
      echo
    fi
  done
  limited=$(at_limit "$out")
  if [[ -n $limited ]]; then
    printf 'Caught at the memory or file size limit (the tests aborted, likely in a loop without end):\n\n'
    listed <<<"$limited"
    echo
  fi
}

# The section for the coverage in DIR: the total and the files with the least line coverage.
coverage_section() {
  local summary=$1/summary.txt
  printf '### Coverage\n\n'
  if [[ ! -s $summary ]]; then
    printf 'No results: the run failed.\n\n'
    return
  fi
  if [[ -f $1/failed ]]; then
    printf 'A test failed, so the coverage misses what it would have run.\n\n'
  fi
  # cargo llvm-cov's table: Filename, then regions, functions, lines (total, missed, cover) and branches.
  printf 'Total: %s of the lines.\n\n' "$(awk '$1 == "TOTAL" { print $10 }' "$summary")"
  printf 'The 30 files with the least line coverage (the full report is in the run'"'"'s artifacts):\n\n'
  printf '| File | Lines | Missed | Covered |\n| --- | --- | --- | --- |\n'
  awk 'NR > 2 && $1 != "TOTAL" && $1 ~ /\.rs$/ && $8 > 0 { print $10 "\t" $1 "\t" $8 "\t" $9 }' "$summary" |
    sort -n | head -n 30 | awk -F'\t' '{ printf "| `%s` | %s | %s | %s |\n", $2, $3, $4, $1 }'
  echo
}

# The section for a part whose job left nothing to report: WHAT is what it would have tested.
missing_section() {
  printf '### Mutants: %s\n\nNo results: the job failed before it wrote anything; its log is in the run.\n\n' "$1"
}

report() {
  local dir=$1 jobs=$2 dry_run=${3-} run body slice job section existing
  if [[ ! $jobs =~ ^[1-9][0-9]*$ ]] || [[ -n $dry_run && $dry_run != --dry-run ]]; then
    usage
  fi
  slice=$(this_slice)
  run=${RUN_URL:-a local run}
  body="The weekly measurement of the tests, in $run (commit ${GITHUB_SHA:-$(git rev-parse HEAD)}). A missed mutant is a change no test notices; uncovered code runs in no test. Each is a lead for a test, not a target: some are fine as they are."$'\n\n'
  # Every part the workflow runs gets a section, so a failed job never goes unnoticed.
  if [[ -f $dir/mutants-changed/what ]]; then
    body+=$(mutants_section "$dir/mutants-changed")$'\n\n'
  else
    body+=$(missing_section "the lines of the core changed in the last week")$'\n\n'
  fi
  for ((job = 0; job < jobs; job++)); do
    section=$dir/mutants-slice-$job
    if [[ -f $section/what ]]; then
      body+=$(mutants_section "$section")$'\n\n'
    else
      body+=$(missing_section "$(slice_part "$job" "$jobs" "$slice")")$'\n\n'
    fi
  done
  body+=$(coverage_section "$dir/coverage")
  if [[ -n $dry_run ]]; then
    printf '==> Would report on "%s":\n%s\n' "$title" "$body"
    return
  fi
  require gh
  existing=$(gh issue list --state open --search "\"$title\" in:title" --json number,title \
    --jq ".[] | select(.title == \"$title\") | .number" | head -n 1)
  if [[ -n $existing ]]; then
    gh issue comment "$existing" --body-file - <<<"$body"
    return
  fi
  body="### Is there an existing issue for this?

- [X] I have searched the existing issues

### What do you think needs to change? Please describe.

$body

### Why should this be refactored?

Code whose result no test checks, or that no test runs, can break without a test failing.

### What outcome do you expect?

A test issue for each finding worth one; close this issue once they are opened. The next report then opens a new one.

### Anything else?

Opened by the weekly test quality workflow (.github/workflows/quality.yml). Its later reports are added as comments while this issue is open."
  if ! gh issue create --title "$title" --type Maintenance --label area:ci --body-file - <<<"$body"; then
    echo "warning: can't open the issue with the type Maintenance, opening it without" >&2
    gh issue create --title "$title" --label area:ci --body-file - <<<"$body"
  fi
}

# Fails with the usage unless the command got COUNT words.
arguments() {
  if (($1 != $2)); then
    usage
  fi
}

case "${1-}" in
  mutants)
    case "${2-}" in
      slice)
        arguments $# 5
        mutants_slice "$3" "$4" "$5"
        ;;
      changed)
        arguments $# 4
        mutants_changed "$3" "$4"
        ;;
      *) usage ;;
    esac
    ;;
  coverage)
    arguments $# 2
    coverage "$2"
    ;;
  report)
    if (($# != 3 && $# != 4)); then
      usage
    fi
    report "$2" "$3" "${4-}"
    ;;
  *) usage ;;
esac
