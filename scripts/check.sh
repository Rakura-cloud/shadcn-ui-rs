#!/bin/sh
# Everything to run before a commit: generated docs up to date, tests (including every docs
# snippet), clippy on this repo's crates, formatting. Run from anywhere.
set -e
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

# 1. Docs: regenerate, and fail if that changed anything (someone edited docs/src or a component's
#    doc comments without running the generator). The files are left regenerated, ready to commit.
GENERATED="docs/components docs/README.md docs/getting-started.md examples/site/src/pages.rs crates/shadcn-rune/tests/docs.rs"
before=$(cat $(find $GENERATED -type f | sort) | cksum)
python3 scripts/gen-docs.py >/dev/null
after=$(cat $(find $GENERATED -type f | sort) | cksum)
if [ "$before" != "$after" ]; then
  echo "docs: scripts/gen-docs.py had not been run; it has now regenerated:" >&2
  git status --short $GENERATED >&2
  echo "review and commit them, then run this again" >&2
  exit 1
fi

# 2. Tests: unit tests, and tests/docs.rs, which builds every ```rust block of docs/src.
cargo test --workspace

# 3. Clippy. Warnings from the upstream checkout (ref/rune) are not ours: fail only on crates/ and examples/.
if cargo clippy --workspace --all-targets 2>&1 | grep -E '^\s+--> (crates|examples)/'; then
  echo "clippy: warnings above in this repo" >&2
  exit 1
fi

# 4. Formatting (rustfmt.toml; the generated files are skipped there).
cargo fmt -p shadcn-rune -p gallery -p site --check >/dev/null || {
  echo "fmt: run cargo fmt -p shadcn-rune -p gallery -p site" >&2
  exit 1
}

echo ok
