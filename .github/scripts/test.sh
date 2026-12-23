#!/usr/bin/env bash
# Tests the scripts of this folder with invented files.
# shellcheck disable=SC2016 # What looks like an order between '' has to stay as text.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
place=$(mktemp -d)
trap 'rm -rf "$place"' EXIT
fail() { echo "FAILED: $1" >&2; exit 1; }

# version.sh
export CARGO_MANIFEST=$place/Cargo.toml
printf '[workspace.package]\nversion = "1.2.3"\n[other]\nversion = "9.9.9"\n' > "$CARGO_MANIFEST"
[ "$("$here/version.sh")" = 1.2.3 ] || fail "version"
[ "$("$here/version.sh" v1.2.3)" = 1.2.3 ] || fail "version with its tag"
for tag in v1.2.4 1.2.3 'v1.2.3;id' '$(id)' ''; do
  if "$here/version.sh" "$tag" 2> /dev/null; then fail "the tag '$tag' was accepted"; fi
done
printf '[workspace.package]\nversion = "1.2.3$(id)"\n' > "$CARGO_MANIFEST"
if "$here/version.sh" 2> /dev/null; then fail "a version that is not a number was accepted"; fi

# collect.sh
make() { mkdir -p "$(dirname "$1")"; echo "$1" > "$1"; }
for arch in aarch64 x64; do
  make "$place/$arch/dmg/app_1.2.3_$arch.dmg"
  make "$place/$arch/macos/app.app.tar.gz"
done
"$here/collect.sh" "$place/x64" "$place/plain" > /dev/null
[ "$(ls "$place/plain")" = app_1.2.3_x64.dmg ] || fail "only the .dmg goes out without signatures"
if "$here/collect.sh" "$place/nothing" "$place/none" 2> /dev/null; then fail "an empty folder was accepted"; fi
make "$place/linux/deb/app_1.2.3_amd64.deb"
make "$place/linux/rpm/app-1.2.3-1.x86_64.rpm"
make "$place/windows/nsis/app_1.2.3_x64-setup.exe"
"$here/collect.sh" "$place/windows" "$place/plain" > /dev/null

# latest-json.sh
"$here/latest-json.sh" "$place/plain" 1.2.3 https://example.com/v1.2.3 > /dev/null
[ ! -e "$place/plain/latest.json" ] || fail "latest.json without signatures"
for file in "$place"/{aarch64,x64}/macos/*.gz "$place"/linux/*/app* "$place"/windows/nsis/*.exe; do
  echo "signature of ${file#"$place/"}" > "$file.sig"
done
for system in aarch64 x64 linux windows; do "$here/collect.sh" "$place/$system" "$place/out" > /dev/null; done
"$here/latest-json.sh" "$place/out" 1.2.3 https://example.com/v1.2.3
json=$place/out/latest.json
[ "$(jq -r .version "$json")" = 1.2.3 ] || fail "the version of latest.json"
[ "$(jq '.platforms | length' "$json")" = 8 ] || fail "the systems of latest.json"
for system in aarch64:darwin-aarch64 x64:darwin-x86_64; do
  [ "$(jq -r --arg s "${system#*:}" '.platforms[$s].signature' "$json")" = "signature of ${system%:*}/macos/app.app.tar.gz" ] \
    || fail "the two kinds of Mac were mixed up"
done
while read -r url; do
  [ -f "$place/out/${url#https://example.com/v1.2.3/}" ] || fail "$url is not a file of the release"
done < <(jq -r '.platforms[].url' "$json")
rm "$place"/out/*.deb.sig
if "$here/latest-json.sh" "$place/out" 1.2.3 https://example.com 2> /dev/null; then fail "a signature was missing"; fi

# The program and the community library are guarded in the same way.
cmp "$here/../workflows/guard.yml" "$here/../../templates/community-library/.github/workflows/guard.yml" \
  || fail "guard.yml is not the same in the two places"

# The check of the community library is made with the same Rust as this one.
versions=$(cat "$here"/../workflows/{ci,release}.yml "$here/../../templates/community-library/.github/workflows/check.yml" \
  | grep -o 'RUSTUP_TOOLCHAIN: .*' | sort -u | wc -l)
[ "$versions" = 1 ] || fail "the version of Rust is not the same in the three places"

echo "The scripts work"
