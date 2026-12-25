#!/usr/bin/env bash
# Build the gallery's (or the site's) wasm module and static folder. Wraps Rune's own web build script so the
# patched dependencies and wasm-bindgen version resolution stay in one place.
#
#   scripts/web-build.sh              # release, target/web, copied to preview/web
#   scripts/web-build.sh --dev        # fast rebuilds
#   scripts/web-build.sh --watch      # rebuild on source changes
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# PACKAGE=site builds the docs site instead of the gallery. OUT names the folder in target/ and preview/:
# `web` for the gallery, the package name otherwise. (--watch never reaches the copy at the end.)
pkg=${PACKAGE:-gallery}
dir=${OUT:-$([ "$pkg" = gallery ] && echo web || echo "$pkg")}
out="target/$dir"
# Rune's own script, from the checkout Cargo fetched at the pinned revision (Cargo.toml).
rune=$(cargo xtask rune-dir)
rm -f "$out/index.html" # Rune's script keeps a page it did not write, and --watch needs its own
"$rune/scripts/web-build.sh" "$pkg" "$@" --out "$out"
# Rune's script finds its full Inter faces (fetched after the first frame) through Cargo's dependency file, which
# leaves out git dependencies: copy them from the checkout.
cp "$rune"/crates/rune/assets/web/Inter-*.ttf "$out/"
# A tap on a Rune text field raises the iPhone's keyboard (see scripts/web/ios-keyboard.js): hook it into the
# bridge's `mount`, just before its `return h;`.
for bridge in "$out"/snippets/rune-*/src/platform/web/bridge.js; do
    grep -q 'iosKeyboard(h, listen)' "$bridge" && continue
    grep -q '^    return h;$' "$bridge" || { echo "web-build.sh: $bridge has no 'return h;' to hook the iOS keyboard patch into" >&2; exit 1; }
    sed -i '0,/^    return h;$/s//    iosKeyboard(h, listen);\n    return h;/' "$bridge"
    cat scripts/web/ios-keyboard.js >> "$bridge"
done
# Our own page instead of Rune's, which shows the word "Loading…", stops at `!navigator.gpu` (a browser hides it on
# plain http from another machine, where the app draws on the CPU by itself), and forbids the browser to scroll and
# zoom, which a phone needs: it runs the site as a web document (`App::web_document`).
sed "s/WASM_BYTES \*/$(wc -c < "$out/app_bg.wasm" | tr -d ' ') */" scripts/web/index.html > "$out/index.html"
# The servers (scripts/serve.sh, cargo xtask serve) serve preview/: put the build there, next to the files
# that stay (preview/site/nogpu.html).
mkdir -p "preview/$dir" && cp -r "$out"/. "preview/$dir"/
