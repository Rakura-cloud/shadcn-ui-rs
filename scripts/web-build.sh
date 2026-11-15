#!/usr/bin/env bash
# Build the gallery's (or the site's) wasm module and static folder. Wraps Rune's own web build script so the
# patched dependencies and wasm-bindgen version resolution stay in one place.
#
#   scripts/web-build.sh              # release, target/web
#   scripts/web-build.sh --dev        # fast rebuilds
#   scripts/web-build.sh --watch      # rebuild on source changes
set -euo pipefail
cd "$(dirname "$0")/.."
# PACKAGE=site OUT=web-site builds the docs site instead of the gallery.
out="target/${OUT:-web}"
ref/rune/scripts/web-build.sh "${PACKAGE:-gallery}" "$@" --out "$out"
# Rune's page stops at `!navigator.gpu`, which a browser hides on plain http from another machine
# (a phone on http://<lan-ip>:8000). The app falls back to drawing on the CPU by itself, so drop the guard.
[[ -f $out/index.html ]] && sed -i "/if (!navigator.gpu) throw/d" "$out/index.html"
