#!/usr/bin/env bash
# Writes the version of the program. With a tag, checks that they say the same.
#   version.sh [tag]
set -euo pipefail

version=$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "${CARGO_MANIFEST:-Cargo.toml}")
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "Cargo.toml does not have a version such as 1.2.3" >&2
  exit 1
fi
if [ $# -gt 0 ] && [ "$1" != "v$version" ]; then
  printf 'The tag is %q and the version in Cargo.toml is %s\n' "$1" "$version" >&2
  exit 1
fi
echo "$version"
