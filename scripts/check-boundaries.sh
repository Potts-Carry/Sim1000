#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Every crate has a layer, and nothing stands below it that its line in layers.tsv does not name.
set -euo pipefail
cd "$(dirname "$0")/.."

failures=0
fail() {
    echo "check-boundaries: $*" >&2
    failures=$((failures + 1))
}

members="$(cargo tree --locked --workspace --depth 0 --prefix none --format '{p}' | awk 'NF { print $1 }' | sort -u)"
table="$(grep -v '^#' scripts/layers.tsv)"

while IFS= read -r crate; do
    line="$(awk -F'\t' -v crate="$crate" '$1 == crate' <<< "$table")"
    if [ -z "$line" ]; then
        fail "$crate is not in scripts/layers.tsv"
        continue
    fi
    allowed="$(cut -f3 <<< "$line")"
    [ "$allowed" = '*' ] && continue
    below="$(cargo tree --locked -p "$crate" -e normal,build --target all --prefix none --format '{p}' |
        awk -v crate="$crate" 'NF && $1 != crate { print $1 }' | sort -u)"
    for name in $below; do
        grep -qxF -- "$name" <<< "$(tr ' ' '\n' <<< "$allowed")" || fail "$crate stands on $name"
    done
done <<< "$members"

while IFS=$'\t' read -r crate _; do
    grep -qxF -- "$crate" <<< "$members" || fail "scripts/layers.tsv names $crate, which is no crate here"
done <<< "$table"

[ "$failures" -eq 0 ] || exit 1
echo "check-boundaries: ok"
