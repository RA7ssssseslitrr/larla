#!/usr/bin/env bash
# Writes latest.json, which the program reads to know if there is a newer version. Without signed updates, nothing.
#   latest-json.sh <folder of the installers> <version> <address where they will be>
# Its format: https://v2.tauri.app/plugin/updater/#static-json-file
set -euo pipefail
shopt -s nullglob

folder=$1
version=$2
address=$3

signatures=("$folder"/*.sig)
if [ "${#signatures[@]}" = 0 ]; then
  echo "The updates are not signed: there is no latest.json"
  exit 0
fi

platforms='{}'
# add <end of the name> <system>...
add() {
  local end=$1 file signature platform
  shift
  local files=("$folder"/*"$end")
  if [ "${#files[@]}" != 1 ] || [ ! -s "${files[0]}.sig" ]; then
    echo "There has to be one file that ends in $end, with its signature" >&2
    exit 1
  fi
  file=$(basename "${files[0]}")
  signature=$(cat "${files[0]}.sig")
  for platform in "$@"; do
    platforms=$(jq --arg platform "$platform" --arg signature "$signature" --arg url "$address/$file" \
      '. + {($platform): {signature: $signature, url: $url}}' <<< "$platforms")
  done
}

add _x64-setup.exe windows-x86_64 windows-x86_64-nsis
add _aarch64.app.tar.gz darwin-aarch64 darwin-aarch64-app
add _x64.app.tar.gz darwin-x86_64 darwin-x86_64-app
# With these the program only says that there is a newer version, and where to download it.
add .deb linux-x86_64-deb
add .rpm linux-x86_64-rpm

jq --null-input --arg version "$version" --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" --argjson platforms "$platforms" \
  '{version: $version, pub_date: $date, platforms: $platforms}' > "$folder/latest.json"
