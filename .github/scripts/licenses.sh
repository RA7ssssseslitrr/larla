#!/usr/bin/env bash
# Writes the licenses of everything that the program carries inside. It needs cargo-about and jq.
#   licenses.sh <file to write>
set -euo pipefail

to=$1
# The loader of WebView2 that has the license of .github/licenses: the one of Microsoft.Web.WebView2 1.0.3800.47.
LOADER=89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8

# Offline: what the source says, without asking a service on the internet. `fetch` brings the source.
cargo fetch --locked
# With the updates, which only some versions have: better one too many than one missing.
cargo about generate --locked --offline --workspace --features app-desktop/updates \
  --config .github/about.toml .github/about.hbs --output-file "$to"

# The folder of the source of a crate.
source_of() {
  cargo metadata --locked --format-version 1 \
    | jq --raw-output --arg name "$1" '.packages[] | select(.name == $name) | .manifest_path | rtrimstr("/Cargo.toml")'
}
# add <title> <file>
add() {
  {
    printf '%s\n%s\n\n' "================================================================================" "$1"
    cat "$2"
    echo
  } >> "$to"
}
# What the crates bring that is not theirs: no tool sees it.
for one in libgit2-sys:libgit2/COPYING openssl-src:openssl/LICENSE.txt libz-sys:src/zlib/LICENSE \
  aws-lc-sys:aws-lc/LICENSE; do
  add "${one#*:}" "$(source_of "${one%%:*}")/${one#*:}"
done
# The library of Rust itself, which goes in every program. It comes as a page: only its text is wanted.
rust=$(mktemp)
trap 'rm -f "$rust"' EXIT
sed -e 's/<[^>]*>//g' -e "s/&#39;/'/g" -e 's/&#34;/"/g; s/&#60;/</g; s/&#62;/>/g; s/&amp;/\&/g; s/ *$//' \
  "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" | cat -s > "$rust"
add "The standard library of Rust" "$rust"

# The crate brings the loader of WebView2 without its license, which is in the package of Microsoft where it comes from.
loader="$(source_of webview2-com-sys)/x64/WebView2LoaderStatic.lib"
if ! echo "$LOADER  $loader" | sha256sum --check --status; then
  echo "The loader of WebView2 is another one: docs/RELEASING.md says how to bring its license" >&2
  exit 1
fi
add "Microsoft.Web.WebView2, only in the program for Windows" .github/licenses/webview2-loader.txt

# The letter of the interface.
add "Hanken Grotesk" crates/app-ui/fonts/LICENSE.txt
