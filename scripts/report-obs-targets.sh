#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Reports the findings of `scripts/check-obs-targets.sh`: opens a maintenance issue laid out like the Refactoring
# Request form, or comments on the one that's still open, so the same releases aren't reported in a new issue every
# week.
#
# Usage: scripts/report-obs-targets.sh REPORT
#
# Needs gh (logged in, or GH_TOKEN set). gh targets the repository of the current checkout, or GH_REPO=owner/name if set.

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"

if (($# != 1)); then
  echo "usage: $0 REPORT" >&2
  exit 2
fi

readonly title="Update the distribution releases OBS builds for"
readonly rule=https://github.com/mowi12/sway-things/blob/main/wiki/Packaging.md#which-releases-get-packages

findings=$(grep '^- ' "$1" || true)
if [[ -z $findings ]]; then
  echo "error: $1 lists no findings" >&2
  exit 1
fi

existing=$(gh issue list --state open --limit 100 --json number,title \
  --jq ".[] | select(.title == \"$title\") | .number" | head -n 1)

if [[ -n $existing ]]; then
  gh issue comment "$existing" --body-file - <<BODY
The weekly check still finds releases to add or remove:

$findings
BODY
  exit
fi

gh issue create --title "$title" --type Maintenance --label area:packaging --body-file - <<BODY
### Is there an existing issue for this?

- [X] I have searched the existing issues

### What do you think needs to change? Please describe.

The weekly check of the OBS project found releases to add or remove:

$findings

### Why should this be refactored?

The project builds every supported release of Fedora, Ubuntu and Debian that OBS offers ([rule]($rule)).

### What outcome do you expect?

The repositories on OBS match the rule, following [the steps]($rule).

### Anything else?

Opened by the scheduled distributions workflow.
BODY
