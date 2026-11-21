#!/bin/sh
# Everything to run before a commit: tests, clippy on this repo's crates, generated docs up to date.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --workspace
# Warnings from the upstream checkout (ref/rune) are not ours: only fail on files under crates/ and examples/.
if cargo clippy --workspace --all-targets 2>&1 | grep -E '^\s+--> (crates|examples)/' ; then
  echo "clippy: warnings above in this repo" >&2; exit 1
fi
python3 scripts/gen-docs.py >/dev/null
if [ -n "$(git status --porcelain docs/components docs/README.md examples/site/src/pages.rs crates/shadcn-rune/tests/docs.rs)" ] && [ -z "$ALLOW_DOCS_DIFF" ]; then
  git status --short docs/components docs/README.md examples/site/src/pages.rs crates/shadcn-rune/tests/docs.rs >&2
  echo "docs: generated files changed, commit them (or set ALLOW_DOCS_DIFF=1 while editing)" >&2; exit 1
fi
echo ok
