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
exec ref/rune/scripts/web-build.sh "${PACKAGE:-gallery}" "$@" --out "target/${OUT:-web}"
