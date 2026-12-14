# shellcheck shell=bash
# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Helpers for the scripts in this directory. A script sources it right after `set -euo pipefail`:
#
#   # shellcheck source=scripts/lib.sh
#   source "$(dirname "$0")/lib.sh"
#
# The scripts that run inside a container (check-integration.sh, build-packages.sh) are copied there with it.

# Prints the header comment of the running script, the lines after the SPDX header up to the first line that isn't a
# comment, and exits. For -h and --help.
print_help() {
  sed -n '5,/^[^#]/{/^#/s/^# \{0,1\}//p}' "$0"
  exit 0
}

# help_option "$@": prints the help if the first argument is -h or --help. A script with arguments calls it before
# parsing them.
help_option() {
  case "${1-}" in
    -h | --help) print_help ;;
  esac
}

# no_arguments "$@": for a script without arguments, -h and --help print the help, anything else the usage.
no_arguments() {
  help_option "$@"
  if (($#)); then
    echo "usage: $0" >&2
    exit 2
  fi
}

# require TOOL…: fails unless every TOOL is on PATH.
require() {
  local tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null; then
      echo "error: needs $tool" >&2
      exit 1
    fi
  done
}

# require_hint TOOL HINT: fails unless TOOL is on PATH, and says HINT about where to get it.
require_hint() {
  if ! command -v "$1" >/dev/null; then
    echo "error: needs $1 ($2)" >&2
    exit 1
  fi
}

# Prints the container engine to use: the CONTAINER_ENGINE variable if set, else docker or podman, whichever is
# installed. Fails if there is none.
container_engine() {
  local engine=${CONTAINER_ENGINE:-$(command -v docker || command -v podman || true)}
  if [[ -z $engine ]]; then
    echo "error: needs docker or podman" >&2
    exit 1
  fi
  printf '%s\n' "$engine"
}

# repo_files PATHSPEC…: the tracked and new files matching PATHSPEC, but none that git ignores.
repo_files() {
  git ls-files --cached --others --exclude-standard -- "$@"
}

# srcinfo_of PKGBUILD: prints what `makepkg --printsrcinfo` prints for PKGBUILD, without makepkg: the PKGBUILD is
# sourced in a subshell, then its global fields and a pkgname line per package are printed in makepkg's order
# (pacman's scripts/libmakepkg/srcinfo.sh). Fields set per package in package_*() aren't supported.
# SC2154: the fields (arch, pkgname, …) come from the sourced PKGBUILD.
# shellcheck disable=SC2154
srcinfo_of() (
  # shellcheck source=/dev/null
  source "$1"
  local sums=(cksums md5sums sha1sums sha224sums sha256sums sha384sums sha512sums b2sums)
  local single=(pkgdesc pkgver pkgrel epoch url install changelog)
  local multi=(arch groups license checkdepends makedepends depends optdepends provides conflicts replaces noextract
    options backup source validpgpkeys "${sums[@]}")
  local per_arch=(source checkdepends makedepends depends optdepends provides conflicts replaces "${sums[@]}")
  local key value name a
  printf 'pkgbase = %s\n' "${pkgbase:-${pkgname[0]}}"
  for key in "${single[@]}"; do
    if [[ -n ${!key-} ]]; then
      printf '\t%s = %s\n' "$key" "${!key}"
    fi
  done
  print_array() {
    local key=$1 name=$2
    local -n values=$name
    for value in "${values[@]}"; do
      printf '\t%s = %s\n' "$key" "$value"
    done
  }
  for key in "${multi[@]}"; do
    if declare -p "$key" &>/dev/null; then
      print_array "$key" "$key"
    fi
  done
  for a in "${arch[@]}"; do
    [[ $a == any ]] && continue
    for key in "${per_arch[@]}"; do
      name=${key}_$a
      if declare -p "$name" &>/dev/null; then
        print_array "$name" "$name"
      fi
    done
  done
  for name in "${pkgname[@]}"; do
    printf '\npkgname = %s\n' "$name"
  done
)
