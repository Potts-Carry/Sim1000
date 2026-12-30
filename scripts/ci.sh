#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Everything a commit has to pass before it is merged.
# With --without-gates-test it leaves out scripts/check-gates.test.sh, which takes as long as all the rest.
# On GitHub that has a computer of its own.
set -euo pipefail
cd "$(dirname "$0")/.."

left_out=
case "$*" in
    "") ;;
    --without-gates-test) left_out=scripts/check-gates.test.sh ;;
    *)
        echo "ci: unknown: $*" >&2
        exit 2
        ;;
esac

gate() {
    echo "==> $*"
    "$@"
}

gate cargo fmt --check
# A feature can bring code in and can take code out.
has_features=0
grep -q '^\[features\]' Cargo.toml crates/*/Cargo.toml 2>/dev/null && has_features=1
for features in "" --all-features; do
    # shellcheck disable=SC2086
    gate cargo clippy --locked --workspace --all-targets $features -- -D warnings
    if [ -z "$features" ] || [ "$has_features" -eq 1 ]; then
        if command -v cargo-nextest > /dev/null 2>&1; then
            # shellcheck disable=SC2086
            gate cargo nextest run --locked --workspace --all-targets $features --status-level fail
        else
            # shellcheck disable=SC2086
            gate cargo test --locked --workspace --all-targets $features
        fi
    fi
    # shellcheck disable=SC2086
    gate cargo test --locked --workspace $features --doc
    # shellcheck disable=SC2086
    RUSTDOCFLAGS="-D missing_docs -D rustdoc::broken_intra_doc_links" gate cargo doc --locked --workspace --no-deps $features
done
gate cargo build --locked --workspace --release

# Several checks use the shared programs. They are installed before the checks start side by side, or
# each of them would build them, and one would copy the folder while another still installs into it.
gate scripts/tool.sh source-rules --root . --words scripts/foreign-words.txt <<< README.md

# The checks do not depend on each other. Each keeps its words to itself until its turn.
logs="$(mktemp -d)"
trap 'rm -rf "$logs"' EXIT
running=()
checks=(scripts/check-*.sh)
# Coverage has no limit to fail, but the script that records it can break unseen.
if scripts/coverage.sh --ready; then
    checks+=(scripts/coverage.sh)
else
    echo "==> scripts/coverage.sh: not run on this computer"
fi
for check in "${checks[@]}"; do
    if [ "$check" = "$left_out" ]; then
        echo "==> $check: left out, it has to pass on its own"
        continue
    fi
    "$check" > "$logs/${check##*/}" 2>&1 &
    running+=("$check $!")
done
failed=()
for each in "${running[@]}"; do
    check="${each% *}"
    wait "${each##* }" || failed+=("$check")
    echo "==> $check"
    cat "$logs/${check##*/}"
done
if [ "${#failed[@]}" -gt 0 ]; then
    echo "ci: failed: ${failed[*]}" >&2
    exit 1
fi
changed="$(git status --porcelain)"
echo "ci: ok for $(git rev-parse HEAD)${changed:+ with changes that are not committed}${left_out:+, without $left_out}"
