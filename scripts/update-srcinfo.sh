#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Writes the .SRCINFO of each AUR package in packaging/aur/ from its PKGBUILD, as `makepkg --printsrcinfo` would, but
# without makepkg (srcinfo_of in scripts/lib.sh), so it runs on any host. scripts/check-packaging.sh fails until it ran
# after a change to a PKGBUILD.
#
# Usage: scripts/update-srcinfo.sh

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
no_arguments "$@"

cd "$(dirname "$0")/.."

for aur in packaging/aur/*/; do
  srcinfo_of "${aur}PKGBUILD" >"${aur}.SRCINFO"
  echo "Wrote ${aur}.SRCINFO"
done
