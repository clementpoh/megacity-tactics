#!/usr/bin/env bash
# Local gates: the same checks CI would run (AGENTS.md, "Feedback loop").
# Run from anywhere; the script moves to the repo root first.
#
#   scripts/check.sh          run all gates, stop at the first failure
#   scripts/check.sh --quick  formatting, sim dependency boundary and sim tests
#   scripts/check.sh --sim    same checks as hosted CI, including sim clippy
#
# Each gate prints a header so a failure is easy to find in the output.

set -euo pipefail

cd "$(dirname "$0")/.."

mode=${1:-}
case "$mode" in
  ""|--quick|--sim) ;;
  *) echo "usage: scripts/check.sh [--quick|--sim]" >&2; exit 2 ;;
esac

step() { printf '\n==> %s\n' "$1"; }

step "documentation links and indexes"
python3 scripts/test_check_docs.py
python3 scripts/check_docs.py

step "art review comparisons"
python3 scripts/test_review_art.py

step "playtest summary scripts"
python3 scripts/test_summarize_campaign.py
python3 scripts/test_summarize_connected.py
python3 scripts/test_summarize_knacks.py
python3 scripts/test_summarize_senate.py

step "implemented rules table"
python3 scripts/check_implemented.py

step "fmt"
cargo fmt --all --check

step "sim dependency boundary"
sim_tree=$(cargo tree --locked -p sim --target all --edges normal,build --depth 1 --prefix none)
if [[ "$sim_tree" == *$'\n'* ]]; then
  printf 'sim must have no production dependencies. Found:\n%s\n' "$sim_tree" >&2
  exit 1
fi

if [ -z "$mode" ]; then
  step "clippy (workspace, warnings denied)"
  cargo clippy --locked --workspace --all-targets -- -D warnings

  step "test (workspace)"
  cargo test --locked --workspace
else
  if [ "$mode" = "--sim" ]; then
    step "clippy (sim, warnings denied)"
    cargo clippy --locked -p sim --all-targets -- -D warnings
  fi
  step "test (sim)"
  cargo test --locked -p sim
fi

printf '\nall gates passed\n'
