#!/usr/bin/env bash
# Pulls upstream Rune (anomalyco/rune) into rune/, as one squashed commit merged over our own
# changes there. Conflicts, if any, are left for you to resolve like any merge.
#
#   scripts/rune-sync.sh          # upstream's dev branch
#   scripts/rune-sync.sh <ref>    # a branch, tag or commit
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
ref="${1:-dev}"
if [ -n "$(git status --porcelain)" ]; then
  echo "rune-sync: commit or set aside your changes first." >&2
  exit 1
fi
echo "rune-sync: pulling anomalyco/rune $ref into rune/ ..."
git subtree pull --prefix rune https://github.com/anomalyco/rune "$ref" --squash -m "Sync Rune with upstream ($ref)"
echo "rune-sync: done. Build Studio to check: cargo build -p studio"
