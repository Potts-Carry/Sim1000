#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Statement and branch coverage of the pure logic. It records and sets no limit.
# Further arguments replace the crates: scripts/coverage.sh -p no-alloc
# With --ready it only says whether this computer has what it needs.
set -euo pipefail
cd "$(dirname "$0")/.."

# Branches need a nightly. To ask for one that is missing must not make rustup fetch it.
toolchain=nightly-2026-08-29
RUSTUP_AUTO_INSTALL=0 rustup component list --installed --toolchain "$toolchain" 2> /dev/null | grep -q '^llvm-tools' || {
    echo "coverage: rustup toolchain install $toolchain --component llvm-tools" >&2
    exit 1
}
cargo llvm-cov --version > /dev/null 2>&1 || {
    echo "coverage: cargo install --locked cargo-llvm-cov" >&2
    exit 1
}
[ "${1:-}" != --ready ] || exit 0
if [ "$#" -eq 0 ]; then
    while IFS=$'\t' read -r crate layer _; do
        [ "$layer" = logic ] && set -- "$@" -p "$crate"
    done < <(grep -v '^#' scripts/layers.tsv)
fi
# cargo-llvm-cov looks for the test programs in one folder, where this nightly puts them only when told.
export CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false
if command -v cargo-nextest > /dev/null 2>&1; then
    CARGO_LLVM_COV_SETUP=no cargo "+$toolchain" llvm-cov nextest --locked --branch --summary-only "$@"
else
    CARGO_LLVM_COV_SETUP=no cargo "+$toolchain" llvm-cov --locked --branch --summary-only "$@"
fi
