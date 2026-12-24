#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# The pure logic links for a processor that has neither an operating system nor an allocator.
set -euo pipefail
cd "$(dirname "$0")/.."

target=thumbv7em-none-eabihf
held="$(cargo tree --locked -p no-alloc -e normal --target "$target" --prefix none --format '{p}' | awk 'NF { print $1 }')"
while IFS=$'\t' read -r crate layer _; do
    [ "$layer" = logic ] || continue
    grep -qxF -- "$crate" <<< "$held" || {
        echo "check-no-alloc: tools/no-alloc does not hold $crate" >&2
        exit 1
    }
done < <(grep -v '^#' scripts/layers.tsv)
cargo build --quiet --locked -p no-alloc --target "$target"
echo "check-no-alloc: ok"
