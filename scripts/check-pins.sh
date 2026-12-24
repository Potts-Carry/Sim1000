#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Whoever builds this commit gets the same sources: every git dependency has a full revision, one
# for each repository, and no dependency lies outside this folder.
set -euo pipefail
cd "$(dirname "$0")/.."

failures=0
fail() {
    echo "check-pins: $*" >&2
    failures=$((failures + 1))
}

git="$(grep -oE 'git\+[^"]+' Cargo.lock | sort -u || true)"
while IFS= read -r source; do
    [ -n "$source" ] || continue
    grep -qE '\?rev=[0-9a-f]{40}#' <<< "$source" || fail "$source has no full revision"
done <<< "$git"
while IFS= read -r repository; do
    [ -n "$repository" ] && fail "$repository is pinned to more than one revision"
done < <(sed -E 's/[?#].*//; s/\.git$//' <<< "$git" | tr '[:upper:]' '[:lower:]' | sort | uniq -d)

here="$(pwd -P)"
tree="$(cargo tree --locked --workspace --all-features --target all -e all --prefix none --format '{p}')"
while IFS= read -r path; do
    case "$path/" in
        "$here"/*) ;;
        *) fail "$path lies outside this repository" ;;
    esac
done < <(sed -nE 's/^.* \((\/[^)]*)\).*/\1/p' <<< "$tree" | sort -u)

[ "$failures" -eq 0 ] || exit 1
echo "check-pins: ok"
