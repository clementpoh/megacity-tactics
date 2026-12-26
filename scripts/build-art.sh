#!/usr/bin/env bash
# Run from anywhere. Stage the entire set before touching game assets.
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-glasshouse}" in
    city|glasshouse) sets=("${1:-glasshouse}") ;;
    --check) sets=(glasshouse city) ;;
    *) echo "usage: scripts/build-art.sh [glasshouse|city|--check]" >&2; exit 2 ;;
esac
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
for set in "${sets[@]}"; do
    blender -b --factory-startup --python-exit-code 1 -P "art/blender/$set.py" -- "$stage"
done
for file in "$stage"/*.glb; do
    target="crates/game/assets/models/$(basename "$file")"
    if [[ ${1:-} == --check ]]; then
        cmp "$file" "$target"
    else
        cp "$file" "$target"
    fi
done
