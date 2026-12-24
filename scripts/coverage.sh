#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Statement and branch coverage of the pure logic. It records and sets no limit.
# Further arguments replace the crates: scripts/coverage.sh -p rows
set -euo pipefail
cd "$(dirname "$0")/.."

# Branches need a nightly. From some later date on, cargo keeps test programs where cargo-llvm-cov
# does not look; try a newer one with this script before changing the date.
toolchain=nightly-2026-08-29
rustup component list --installed --toolchain "$toolchain" 2> /dev/null | grep -q '^llvm-tools' || {
    echo "coverage: rustup toolchain install $toolchain --component llvm-tools" >&2
    exit 1
}
if [ "$#" -eq 0 ]; then
    while IFS=$'\t' read -r crate layer _; do
        [ "$layer" = logic ] && set -- "$@" -p "$crate"
    done < <(grep -v '^#' scripts/layers.tsv)
fi
CARGO_LLVM_COV_SETUP=no cargo "+$toolchain" llvm-cov --locked --branch --summary-only "$@"
