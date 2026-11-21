#!/usr/bin/env bash
# Screenshot the real shadcn components (reference/, React) and the Rune gallery with the same
# layout, both at 2x, and write side-by-side PNGs plus preview/compare/index.html.
# Needs the localhost preview server (python3 -m http.server 8001 --bind 127.0.0.1 in preview/; PORT=n to change).
#   scripts/compare.sh [scene ...]     # default: all scenes
set -euo pipefail
cd "$(dirname "$0")/.."
out=$PWD/preview/compare
mkdir -p "$out"
profile=$(mktemp -d)
python3 scripts/slow-server.py &
slow=$!
trap 'rm -rf "$profile"; kill $slow 2>/dev/null' EXIT

(cd reference && npx vite build >/dev/null 2>&1)
rm -rf preview/shadcn && cp -r reference/dist preview/shadcn
cargo build -q -p gallery

declare -A height=([buttons]=1800 [forms]=520 [inputs]=700 [display]=1400 [blocks]=1900 [controls]=2600 [layout]=1000 [popups]=900 [dialogs]=520 [alert]=420 [alert-sm]=420 [sheet-right]=560 [sheet-left]=560 [sheet-top]=560 [sheet-bottom]=560 [hovercard]=520 [drawer-bottom]=560 [drawer-right]=560 [drawer-left]=560 [drawer-top]=560 [dropdown]=520 [dropdown-checks]=520 [context]=520 [menubar]=520 [navmenu]=520 [command]=460 [combobox]=460 [combobox-search]=460 [calendar]=440 [calendar-range]=440 [nativeselect]=400 [scrollarea]=640 [resizable]=420 [carousel]=520 [sonner]=460 [sonner-types]=460 [sidebar]=460 [sidebar-icon]=460 [sidebar-floating]=460 [sidebar-inset]=460 [sidebar-mobile]=560 [chart]=520 [chart-line]=520 [chart-area]=520)
declare -A width=([popups]=800 [dialogs]=800 [alert]=800 [alert-sm]=800 [sheet-right]=800 [sheet-left]=800 [sheet-top]=800 [sheet-bottom]=800 [hovercard]=800 [drawer-bottom]=800 [drawer-right]=800 [drawer-left]=800 [drawer-top]=800 [dropdown]=800 [dropdown-checks]=800 [context]=800 [menubar]=800 [navmenu]=800 [command]=800 [combobox]=800 [combobox-search]=800 [calendar]=800 [calendar-range]=800 [nativeselect]=800 [scrollarea]=800 [resizable]=800 [carousel]=800 [sonner]=800 [sonner-types]=800 [sidebar]=800 [sidebar-icon]=800 [sidebar-floating]=800 [sidebar-inset]=800 [chart]=800 [chart-line]=800 [chart-area]=800)
# Popups are positioned by Radix/Floating UI, which CSS zoom breaks, so those scenes are 1x (and shown enlarged).
declare -A scale=([popups]=1 [dialogs]=1 [alert]=1 [alert-sm]=1 [sheet-right]=1 [sheet-left]=1 [sheet-top]=1 [sheet-bottom]=1 [hovercard]=1 [drawer-bottom]=1 [drawer-right]=1 [drawer-left]=1 [drawer-top]=1 [dropdown]=1 [dropdown-checks]=1 [context]=1 [menubar]=1 [navmenu]=1 [command]=1 [combobox]=1 [combobox-search]=1 [calendar]=1 [calendar-range]=1 [nativeselect]=1 [scrollarea]=1 [resizable]=1 [carousel]=1 [sonner]=1 [sonner-types]=1 [sidebar]=1 [sidebar-icon]=1 [sidebar-floating]=1 [sidebar-inset]=1 [sidebar-mobile]=1 [chart]=1 [chart-line]=1 [chart-area]=1)
scenes=("${@:-buttons forms inputs display blocks controls layout popups dialogs alert alert-sm sheet-right sheet-left sheet-top sheet-bottom hovercard drawer-bottom drawer-right drawer-left drawer-top dropdown dropdown-checks context menubar navmenu command combobox combobox-search calendar calendar-range nativeselect scrollarea resizable carousel sonner sonner-types sidebar sidebar-icon sidebar-floating sidebar-inset sidebar-mobile chart chart-line chart-area}")
for scene in ${scenes[@]}; do
  h=${height[$scene]}
  w=${width[$scene]:-420}
  z=${scale[$scene]:-2}
  for theme in light dark; do
    timeout 60 firefox --headless --profile "$profile" --no-remote --window-size=$((w * z)),$((h * z)) \
      --screenshot "$out/$scene-$theme-shadcn.png" \
      "http://127.0.0.1:${PORT:-8001}/shadcn/?scene=$scene&theme=$theme&zoom=$z" >/dev/null 2>&1
    ./target/debug/gallery --snap "$out/$scene-$theme-rune.png" --scene "$scene" --theme "$theme" \
      --size ${w}x$h --scale $z >/dev/null 2>&1
    magick "$out/$scene-$theme-shadcn.png" "$out/$scene-$theme-rune.png" +append "$out/$scene-$theme.png"
    if [ "$z" = 1 ]; then
      for f in shadcn rune; do magick "$out/$scene-$theme-$f.png" -resize 200% "$out/$scene-$theme-$f.png"; done
      magick "$out/$scene-$theme-shadcn.png" "$out/$scene-$theme-rune.png" +append "$out/$scene-$theme.png"
    fi
  done
done

{
  echo '<!doctype html><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1">'
  echo '<title>shadcn vs Rune</title><style>body{margin:0;font:14px system-ui;background:#888}'
  echo 'h2{margin:16px;color:#fff}.row{display:flex;gap:4px}.row figure{margin:0;flex:1}'
  echo 'figcaption{color:#fff;padding:4px 8px}img{width:100%;display:block}</style>'
  for scene in buttons forms inputs display blocks controls layout popups dialogs alert alert-sm sheet-right sheet-left sheet-top sheet-bottom hovercard drawer-bottom drawer-right drawer-left drawer-top dropdown dropdown-checks context menubar navmenu; do
    for theme in light dark; do
      [ -f "$out/$scene-$theme-rune.png" ] || continue
      echo "<h2>$scene · $theme</h2><div class=row>"
      echo "<figure><figcaption>shadcn (React)</figcaption><img src=$scene-$theme-shadcn.png></figure>"
      echo "<figure><figcaption>Rune</figcaption><img src=$scene-$theme-rune.png></figure></div>"
    done
  done
} > "$out/index.html"
echo "wrote $out"
