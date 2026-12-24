#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Everything a commit has to pass before it is merged.
set -euo pipefail
cd "$(dirname "$0")/.."

gate() {
    echo "==> $*"
    "$@"
}

gate cargo fmt --check
gate cargo clippy --locked --workspace --all-targets -- -D warnings
gate cargo test --locked --workspace --all-targets
RUSTDOCFLAGS="-D missing_docs -D rustdoc::broken_intra_doc_links" gate cargo doc --locked --workspace --no-deps
gate cargo build --locked --workspace --release
for check in scripts/check-*.sh; do
    gate "$check"
done
echo "ci: ok"
