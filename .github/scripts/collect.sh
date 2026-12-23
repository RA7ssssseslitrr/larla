#!/usr/bin/env bash
# Puts in one folder the installers that `tauri build` made for a system, with the signatures of their updates.
#   collect.sh <the `bundle` folder> <where to>
set -euo pipefail
shopt -s nullglob

bundle=$1
to=$2
mkdir -p "$to"
found=0
for file in "$bundle"/nsis/*-setup.exe "$bundle"/dmg/*.dmg "$bundle"/deb/*.deb "$bundle"/rpm/*.rpm; do
  cp "$file" "$to/"
  if [ -f "$file.sig" ]; then cp "$file.sig" "$to/"; fi
  found=1
done
if [ "$found" = 0 ]; then
  echo "There is no installer in $bundle" >&2
  exit 1
fi

# On macOS the update is not the .dmg, and its file is called the same for the two kinds of Mac.
for file in "$bundle"/macos/*.app.tar.gz; do
  # Without a signature it is of no use to the updater, and people have the .dmg.
  if [ ! -f "$file.sig" ]; then continue; fi
  for dmg in "$bundle"/dmg/*.dmg; do
    name=$(basename "$dmg" .dmg)
    cp "$file" "$to/$name.app.tar.gz"
    cp "$file.sig" "$to/$name.app.tar.gz.sig"
  done
done
ls -l "$to"
