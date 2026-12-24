#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Names, sizes, licence lines, other makers' names, and loops in the pure logic.
set -euo pipefail
cd "$(dirname "$0")/.."

# The requirements quote the screens and messages of the originals word for word.
args=(--root . --words scripts/foreign-words.txt --words-exempt requirements)
while IFS=$'\t' read -r crate layer _; do
    [ "$layer" = logic ] && args+=(--logic "crates/$crate/src")
done < <(grep -v '^#' scripts/layers.tsv)
cargo run --quiet --locked -p source-rules -- "${args[@]}"
