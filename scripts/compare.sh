#!/usr/bin/env bash
# Screenshot the real shadcn components (reference/, React) and the Rune gallery with the same
# layout, both at 2x, and write side-by-side PNGs plus preview/compare/index.html.
# Needs the localhost preview server, `cargo xtask serve preview 8001` (PORT=n to change), firefox, ImageMagick
# (magick) and `npm ci` once in reference/. It starts `cargo xtask slow-server` on 8002.
#   scripts/compare.sh [scene ...]     # default: all scenes
set -euo pipefail
cd "$(dirname "$0")/.."
out=$PWD/preview/compare
mkdir -p "$out"
profile=$(mktemp -d)
cargo build -q -p xtask
target/debug/xtask slow-server &
slow=$!
trap 'rm -rf "$profile"; kill $slow 2>/dev/null' EXIT

(cd reference && npx vite build >/dev/null) || { echo "compare.sh: vite build failed (run npm ci in reference/ once)" >&2; exit 1; }
rm -rf preview/shadcn && cp -r reference/dist preview/shadcn
cargo build -q -p gallery
curl -sf -o /dev/null "http://127.0.0.1:${PORT:-8001}/shadcn/" || { echo "compare.sh: nothing serves preview/ on port ${PORT:-8001} (see the top of this file)" >&2; exit 1; }

# Scene heights in points. Every gallery scene needs one: add a row when you add a scene.
declare -A height=([buttons]=1800 [forms]=520 [inputs]=700 [display]=1400 [blocks]=1900 [typography]=1310 [chat]=1500 [agent]=1400 [message-scroller]=460 [controls]=2600 [layout]=1000 [popups]=900 [dialogs]=520 [alert]=420 [alert-sm]=420 [sheet-right]=560 [sheet-left]=560 [sheet-top]=560 [sheet-bottom]=560 [hovercard]=520 [drawer-bottom]=560 [drawer-right]=560 [drawer-left]=560 [drawer-top]=560 [dropdown]=520 [dropdown-checks]=520 [context]=520 [menubar]=520 [navmenu]=520 [command]=460 [combobox]=460 [combobox-search]=460 [calendar]=440 [calendar-range]=440 [data-table]=520 [data-table-pages]=520 [date-picker]=520 [date-picker-range]=520 [date-picker-presets]=580 [nativeselect]=400 [scrollarea]=640 [resizable]=420 [carousel]=520 [sonner]=460 [sonner-types]=460 [sidebar]=460 [sidebar-icon]=460 [sidebar-floating]=460 [sidebar-inset]=460 [sidebar-mobile]=560 [chart]=520 [chart-line]=520 [chart-area]=520)
# The full-page sections are 420 wide at 2x. The other scenes are popups, positioned by
# Radix/Floating UI, which CSS zoom breaks: 800 wide at 1x (shown enlarged); the phone sidebar is 420.
sections=" buttons forms inputs display blocks typography chat agent controls layout "
scenes=("$@")
[ ${#scenes[@]} -gt 0 ] || scenes=($(./target/debug/gallery --list-scenes))
for scene in "${scenes[@]}"; do
  h=${height[$scene]:-}
  [ -n "$h" ] || { echo "compare.sh: no height for scene $scene: add it to height above" >&2; exit 1; }
  case "$sections" in *" $scene "*) w=420 z=2 ;; *) w=800 z=1 ;; esac
  [ "$scene" = sidebar-mobile ] && w=420
  for theme in light dark; do
    timeout 60 firefox --headless --profile "$profile" --no-remote --window-size=$((w * z)),$((h * z)) \
      --screenshot "$out/$scene-$theme-shadcn.png" \
      "http://127.0.0.1:${PORT:-8001}/shadcn/?scene=$scene&theme=$theme&zoom=$z" >/dev/null 2>&1 \
      || echo "compare.sh: firefox failed on $scene $theme" >&2
    ./target/debug/gallery --snap "$out/$scene-$theme-rune.png" --scene "$scene" --theme "$theme" \
      --size ${w}x$h --scale $z >/dev/null 2>&1 || { echo "compare.sh: gallery --snap failed on $scene $theme" >&2; exit 1; }
    [ -f "$out/$scene-$theme-shadcn.png" ] || continue
    if [ "$z" = 1 ]; then
      for f in shadcn rune; do magick "$out/$scene-$theme-$f.png" -resize 200% "$out/$scene-$theme-$f.png"; done
    fi
    magick "$out/$scene-$theme-shadcn.png" "$out/$scene-$theme-rune.png" +append "$out/$scene-$theme.png"
  done
done

{
  echo '<!doctype html><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1">'
  echo '<title>shadcn vs Rune</title><style>body{margin:0;font:14px system-ui;background:#888}'
  echo 'h2{margin:16px;color:#fff}.row{display:flex;gap:4px}.row figure{margin:0;flex:1}'
  echo 'figcaption{color:#fff;padding:4px 8px}img{width:100%;display:block}</style>'
  for scene in $(./target/debug/gallery --list-scenes); do
    for theme in light dark; do
      [ -f "$out/$scene-$theme-rune.png" ] || continue
      echo "<h2>$scene · $theme</h2><div class=row>"
      echo "<figure><figcaption>shadcn (React)</figcaption><img src=$scene-$theme-shadcn.png></figure>"
      echo "<figure><figcaption>Rune</figcaption><img src=$scene-$theme-rune.png></figure></div>"
    done
  done
} > "$out/index.html"
echo "wrote $out"
