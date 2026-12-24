#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Names, sizes, licence lines, other makers' names, the lints of each crate, and loops in the pure
# logic, in every file that git knows or would add.
set -euo pipefail
cd "$(dirname "$0")/.."

# The requirements quote the screens and messages of the originals word for word.
args=(--root . --words scripts/foreign-words.txt --words-exempt requirements)
while IFS=$'\t' read -r crate layer _; do
    [ "$layer" = logic ] && args+=(--logic "crates/$crate")
done < <(grep -v '^#' scripts/layers.tsv)
files="$(git -c core.quotePath=false ls-files -co --exclude-standard)"
while IFS= read -r file; do
    case "$file" in
        '"'*)
            echo "check-source: a name with quotes or control characters: $file" >&2
            exit 1
            ;;
    esac
    # A file that was deleted but not committed is still listed; a link to nowhere is there.
    if [ -e "$file" ] || [ -L "$file" ]; then printf '%s\n' "$file"; fi
done <<< "$files" | cargo run --quiet --locked -p source-rules -- "${args[@]}"
