#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# The pure logic links for a processor that has neither an operating system nor an allocator.
set -euo pipefail
cd "$(dirname "$0")/.."

target=thumbv7em-none-eabihf
packages=(-p no-alloc)
while IFS=$'\t' read -r crate layer _; do
    [ "$layer" = logic ] || continue
    # A crate that is only named in the manifest is not linked.
    grep -qxF -- "use ${crate//-/_} as _;" tools/no-alloc/src/lib.rs || {
        echo "check-no-alloc: tools/no-alloc does not hold $crate" >&2
        exit 1
    }
    # Features are only turned on for crates that are named here.
    packages+=(-p "$crate")
done < <(grep -v '^#' scripts/layers.tsv)
cargo build --quiet --locked "${packages[@]}" --target "$target"
cargo build --quiet --locked "${packages[@]}" --all-features --target "$target"
echo "check-no-alloc: ok"
