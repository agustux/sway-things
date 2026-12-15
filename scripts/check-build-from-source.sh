#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Checks that README.md#from-source names every package the build needs: in a clean container of each distribution,
# installs exactly the packages of its command in the README's first sh block of "From source" (the line after the
# comment that names it, with the lines it continues), then runs `just build` on the files of this checkout a clone
# would have, and `sway-things --version`. A package the line misses, or a name the distribution no longer has, fails
# that distribution.
#
# Check level: container (see scripts/run-checks.sh)
#
# Usage: scripts/check-build-from-source.sh [--container NAME|all]
#   NAME is opensuse-tumbleweed, fedora, debian-13, ubuntu-26.04, ubuntu-26.10 or archlinux; the default is all. The
#   images are the clean ones of ci/images/Dockerfile. The containers need the network, for the packages and the crates.
#
# Needs docker or podman (CONTAINER_ENGINE overrides the choice).

set -euo pipefail

# shellcheck source=scripts/lib.sh
source "$(dirname "$0")/lib.sh"
help_option "$@"

readonly all=(opensuse-tumbleweed fedora debian-13 ubuntu-26.04 ubuntu-26.10 archlinux)
case ${1-} in
  '') names=("${all[@]}") ;;
  --container)
    case ${2-} in
      all) names=("${all[@]}") ;;
      opensuse-tumbleweed | fedora | debian-13 | ubuntu-26.04 | ubuntu-26.10 | archlinux) names=("$2") ;;
      *)
        echo "usage: $0 [--container NAME|all]" >&2
        exit 2
        ;;
    esac
    ;;
  *)
    echo "usage: $0 [--container NAME|all]" >&2
    exit 2
    ;;
esac

cd "$(dirname "$0")/.."
engine=$(container_engine)

# The README's command for a distribution: the line after "# COMMENT" in the first sh block of "### From source",
# with the lines it continues (a trailing backslash) joined to it.
readme_line() {
  awk -v comment="# $1" '
    /^### From source$/ { section = 1; next }
    section && /^### / { exit }
    section && /^```sh$/ { block = 1; next }
    block && /^```$/ { exit }
    block && found {
      line = line $0
      if (sub(/ *\\$/, " ", line)) next
      gsub(/  +/, " ", line)
      print line
      exit
    }
    block && $0 == comment { found = 1 }
  ' README.md
}

# The README's comment line and the commands to make each image ready: the package lists of a fresh image are empty
# or old, and the README's line asks before it installs, which a container can't answer.
declare -A comment=(
  [opensuse-tumbleweed]="openSUSE Tumbleweed and Slowroll"
  [fedora]="Fedora"
  [debian-13]="Debian 13 and Ubuntu 26.04, 26.10"
  [ubuntu-26.04]="Debian 13 and Ubuntu 26.04, 26.10"
  [ubuntu-26.10]="Debian 13 and Ubuntu 26.04, 26.10"
  [archlinux]="Arch Linux"
)

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The tracked and new files of this checkout, as a clone would have them.
repo_files . | tar -cf "$work/source.tar" -T -

failures=0
for name in "${names[@]}"; do
  image=$(sed -n "s/^FROM \([^ ]*\) AS $name\$/\1/p" ci/images/Dockerfile)
  if [[ -z $image ]]; then
    echo "error: ci/images/Dockerfile has no image $name" >&2
    exit 1
  fi
  line=$(readme_line "${comment[$name]}")
  if [[ -z $line ]]; then
    echo "FAILED: README.md#from-source has no line after \"# ${comment[$name]}\"" >&2
    failures=$((failures + 1))
    continue
  fi
  # Root in the container: without sudo, and with the manager's own answer to its question.
  install=${line#sudo }
  case $install in
    zypper\ install\ *) install="zypper --non-interactive install ${install#zypper install }" ;;
    dnf\ install\ *) install="dnf install -y ${install#dnf install }" ;;
    apt\ install\ *) install="apt-get update -qq && apt-get install -y ${install#apt install }" ;;
    pacman\ -S\ *) install="pacman -Syu --noconfirm ${install#pacman -S }" ;;
    *)
      echo "FAILED: $name: the README's line isn't a package manager's install: $line" >&2
      failures=$((failures + 1))
      continue
      ;;
  esac
  printf '%s\n' "$install" >"$work/install-$name.sh"
  echo "== $name: $line"
  if "$engine" run --rm -e DEBIAN_FRONTEND=noninteractive -v "$work:/work:ro,z" "$image" bash -euc "
      sh /work/install-$name.sh >/tmp/install.log 2>&1 || { cat /tmp/install.log; exit 1; }
      mkdir /src && tar -xf /work/source.tar -C /src && cd /src
      just build
      target/release/sway-things --version"; then
    echo "ok: $name builds from source with the README's packages"
  else
    echo "FAILED: $name doesn't build from source with the README's packages" >&2
    failures=$((failures + 1))
  fi
done

if ((failures)); then
  echo "$failures distribution(s) failed" >&2
  exit 1
fi
