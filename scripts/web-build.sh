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
# Pinch zoom, as on a normal web page. Rune's page forbids it three ways: the viewport meta (`maximum-scale=1,
# user-scalable=no`), `touch-action:none` on html and body (an element's touch-action is the intersection with
# its ancestors', so it cancels the canvas's own `pan-y pinch-zoom`), and a `gesturestart` listener in the
# bridge that stops Safari's pinch. Rune's canvas already follows the visual viewport, so the page reflows
# at the zoomed size like a desktop browser's zoom does.
if [[ -f $out/index.html ]]; then
    patch_check 'maximum-scale=1,user-scalable=no'
    patch_check 'overscroll-behavior:none;touch-action:none'
    sed -i 's|,maximum-scale=1,user-scalable=no||; s|overscroll-behavior:none;touch-action:none|overscroll-behavior:none;touch-action:pan-x pan-y pinch-zoom|' "$out/index.html"
fi
for bridge in "$out"/snippets/rune-*/src/platform/web/bridge.js; do
    grep -q "listen(document, 'gesturestart', event => event.preventDefault(), { passive: false });" "$bridge" || { echo "web-build.sh: $bridge has no gesturestart listener to remove; update this script" >&2; exit 1; }
    sed -i "/listen(document, 'gesturestart', event => event.preventDefault(), { passive: false });/d" "$bridge"
done
# The servers (scripts/serve.sh, python http.server) serve preview/: put the build there, next to the files
# that stay (preview/site/nogpu.html).
mkdir -p "preview/$dir" && cp -r "$out"/. "preview/$dir"/
