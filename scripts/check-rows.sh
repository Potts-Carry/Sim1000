#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Joins the requirements with the tests that ran: tags cite rows that exist, and every row of a
# finished step has its evidence. Leaves the table of proofs in target/rows.tsv; nextest keeps its
# report in target/ too, wherever CARGO_TARGET_DIR points.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v cargo-nextest > /dev/null || {
    echo "check-rows: cargo-nextest is missing; cargo install --locked cargo-nextest" >&2
    exit 1
}
# `rows` reports a failed test itself, with the rows it leaves open. Without the report of an
# earlier run it also notices when the tests do not compile.
rm -f target/nextest/rows/junit.xml
cargo nextest run --locked --workspace --profile rows --no-fail-fast --status-level fail || true
args=(
    --table 2=requirements/requirements.md
    --steps 2=requirements/steps.md
    --anchors requirements/anchors.txt
    --junit target/nextest/rows/junit.xml
    --src crates
    --pictures target/pictures
    --out target/rows.tsv
)
while IFS= read -r step; do
    [ -n "$step" ] && args+=(--done "$step")
done < requirements/done.txt
cargo run --quiet --locked -p rows -- "${args[@]}"
