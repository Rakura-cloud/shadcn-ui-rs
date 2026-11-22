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
ref/rune/scripts/web-build.sh "$pkg" "$@" --out "$out"
# Rune's page stops at `!navigator.gpu`, which a browser hides on plain http from another machine
# (a phone on http://<lan-ip>:8000). The app falls back to drawing on the CPU by itself, so drop the guard.
# Each patch below fails loudly if Rune's output changed under it, instead of silently doing nothing.
patch_check() { grep -q "$1" "$out/index.html" || { echo "web-build.sh: $out/index.html has no '$1' to patch; update this script" >&2; exit 1; }; }
if [[ -f $out/index.html ]]; then patch_check 'if (!navigator.gpu) throw'; sed -i "/if (!navigator.gpu) throw/d" "$out/index.html"; fi
# Without WebGPU the page paints on the CPU, and a phone at 3x repaints about 9x the pixels of 1x on every
# scroll step. Draw at no more than 2x there (a little softer, a lot cheaper).
[[ -f $out/index.html ]] && patch_check '<script type="module">' && sed -i "s|<script type=\"module\">|<script>if (!navigator.gpu \&\& window.devicePixelRatio > 2) Object.defineProperty(window, 'devicePixelRatio', { get: () => 2 });</script>\n<script type=\"module\">|" "$out/index.html"
# A tap on a Rune text field raises the iPhone's keyboard (see scripts/web/ios-keyboard.js): hook it into the
# bridge's `mount`, just before its `return h;`.
for bridge in "$out"/snippets/rune-*/src/platform/web/bridge.js; do
    grep -q 'iosKeyboard(h, listen)' "$bridge" && continue
    grep -q '^    return h;$' "$bridge" || { echo "web-build.sh: $bridge has no 'return h;' to hook the iOS keyboard patch into" >&2; exit 1; }
    sed -i '0,/^    return h;$/s//    iosKeyboard(h, listen);\n    return h;/' "$bridge"
    cat scripts/web/ios-keyboard.js >> "$bridge"
done
# Rune sizes the canvas to the visual viewport, which on an iPhone stops above Safari's floating toolbar, so
# nothing is drawn behind it (the site's corner grain shows a black band there). Make it at least as tall as
# the largest viewport (`100lvh`, the toolbar collapsed), as Rune already measures for `largest`.
for platform in "$out"/snippets/rune-*/src/platform/web/platform.js; do
    grep -q 'Math.max(v?.height ?? innerHeight, largest.offsetHeight)' "$platform" && continue
    grep -q 'canvas.style.height = `${v?.height ?? innerHeight}px`;' "$platform" || { echo "web-build.sh: $platform has no canvas height line to patch; update this script" >&2; exit 1; }
    sed -i 's|canvas.style.height = `${v?.height ?? innerHeight}px`;|canvas.style.height = `${Math.max(v?.height ?? innerHeight, largest.offsetHeight)}px`;|' "$platform"
done
# The servers (scripts/serve.sh, python http.server) serve preview/: put the build there, next to the files
# that stay (preview/site/nogpu.html).
mkdir -p "preview/$dir" && cp -r "$out"/. "preview/$dir"/
