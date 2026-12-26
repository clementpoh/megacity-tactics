#!/usr/bin/env bash
set -euo pipefail
export RUST_MIN_STACK=${RUST_MIN_STACK:-8388608}
case "${1:-}" in
    cast) shift; exec python3 "$(dirname "$0")/review_cast.py" "$@" ;;
    atlas|city) exec python3 "$(dirname "$0")/review_atlas.py" "$@" ;;
esac
exec python3 "$(dirname "$0")/review_art.py" "$@"
