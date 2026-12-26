#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Whoever builds this commit gets the same sources: every git dependency has a full revision, one
# for each repository, and no dependency lies outside this folder.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/paths.sh

failures=0
fail() {
    echo "check-pins: $*" >&2
    failures=$((failures + 1))
}

git="$(grep -oE 'git\+[^"]+' Cargo.lock | sort -u || true)"
while IFS= read -r source; do
    [ -n "$source" ] || continue
    if ! grep -qE '\?rev=[0-9a-f]{40}#' <<< "$source"; then
        fail "$source has no full revision"
    elif ! grep -qE '\?rev=([0-9a-f]{40})#\1$' <<< "$source"; then
        fail "$source is locked to another commit than its revision"
    fi
done <<< "$git"
while IFS= read -r repository; do
    [ -n "$repository" ] && fail "$repository is pinned to more than one revision"
done < <(sed -E 's/[?#].*//; s/\.git$//' <<< "$git" | tr '[:upper:]' '[:lower:]' | sort | uniq -d)

# The check programs and the code come from one revision of the core.
core="$(sed -n 's/^repository=//p' scripts/tool.sh)?rev=$(sed -n 's/^revision=//p' scripts/tool.sh)#"
grep -qF -- "git+$core" <<< "$git" || fail "scripts/tool.sh and Cargo.lock differ in the core: $core"

here="$(here)"
tree="$(cargo tree --locked --workspace --all-features --target all -e all --prefix none --format '{p}' | slashes)"
while IFS= read -r path; do
    case "$path/" in
        "$here"/*) ;;
        *) fail "$path lies outside this repository" ;;
    esac
done < <(folders <<< "$tree" | sort -u)

[ "$failures" -eq 0 ] || exit 1
echo "check-pins: ok"
