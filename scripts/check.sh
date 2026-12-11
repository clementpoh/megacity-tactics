#!/usr/bin/env bash
# Local gates: the same checks CI would run (AGENTS.md, "Feedback loop").
# Run from anywhere; the script moves to the repo root first.
#
#   scripts/check.sh          run all gates, stop at the first failure
#   scripts/check.sh --quick  fmt and sim tests only (fast, for every change)
#
# Gates run in order: fmt, clippy (warnings denied), tests. Each prints a header
# so a failure is easy to find in the output.

set -euo pipefail

cd "$(dirname "$0")/.."

quick=0
case "${1:-}" in
  --quick) quick=1 ;;
  "") ;;
  *) echo "usage: scripts/check.sh [--quick]" >&2; exit 2 ;;
esac

step() { printf '\n==> %s\n' "$1"; }

step "fmt"
cargo fmt --all --check

if [ "$quick" -eq 1 ]; then
  step "test (sim)"
  cargo test -p sim
else
  step "clippy (warnings denied)"
  cargo clippy --workspace --all-targets -- -D warnings

  step "test (workspace)"
  cargo test --workspace
fi

printf '\nall gates passed%s\n' "$([ "$quick" -eq 1 ] && echo ' (quick)')"
