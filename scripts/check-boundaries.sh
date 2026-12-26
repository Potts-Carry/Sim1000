#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Every crate belongs to the workspace and has a layer, and nothing stands below it that its line in
# layers.tsv does not name.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/paths.sh

failures=0
fail() {
    echo "check-boundaries: $*" >&2
    failures=$((failures + 1))
}

tree="$(cargo tree --locked --workspace --depth 0 --prefix none --format '{p}' | slashes)"
members="$(awk 'NF { print $1 }' <<< "$tree" | sort -u)"
table="$(grep -v '^#' scripts/layers.tsv)"

here="$(here)"
manifests="$(git -c core.quotePath=false ls-files -co --exclude-standard -- '*/Cargo.toml')"
while IFS= read -r manifest; do
    [ -e "$manifest" ] || continue
    grep -qF -- "($here/${manifest%/Cargo.toml})" <<< "$tree" || fail "$manifest is no crate of the workspace"
done <<< "$manifests"

while IFS=$'\t' read -r crate layer allowed more; do
    case "$layer:$allowed:$more" in
        'logic:*:' | 'drawing:*:' | 'host:*:' | 'program:*:') fail "$crate is $layer and has to name what it stands on" ;;
        logic:?*: | drawing:?*: | host:?*: | program:?*: | tool:?*:) ;;
        *) fail "scripts/layers.tsv does not say in three columns, with a known layer, what $crate is" ;;
    esac
done <<< "$table"

# check-source looks for loops in the `.rs` files of `src`, and in no file of tests there. In a
# manifest a path has many notations, so cargo says where the library and each program start.
starts="$(cargo metadata --locked --no-deps --format-version 1 | jq -r --arg between "$between" '
    .packages[] | .name as $crate | (.manifest_path | rtrimstr("Cargo.toml")) as $home
    | .targets[] | select(.kind - ["test", "bench", "example", "custom-build"] != [])
    | [$crate, (.src_path | ltrimstr($home) | split($between) | join("/"))] | @tsv' | slashes)"
while IFS=$'\t' read -r crate start; do
    [ "$(awk -F'\t' -v crate="$crate" '$1 == crate { print $2 }' <<< "$table")" = logic ] || continue
    case "/$start" in
        */../* | */tests/* | */tests.rs) ;;
        /src/*.rs) continue ;;
    esac
    fail "$crate is logic and starts in $start"
done <<< "$starts"

# Our own crates, those of the core and those of the simulator, by where they come from.
ours() {
    grep -F -e "($here/" -e '(https://github.com/luofang34/avionics-core?rev=' \
        -e '(https://github.com/SokolySystems/Simulate?rev=' || true
}
programs="$(awk -F'\t' '$2 == "program" { print $1 }' <<< "$table")"

while IFS= read -r crate; do
    line="$(awk -F'\t' -v crate="$crate" '$1 == crate' <<< "$table")"
    if [ -z "$line" ]; then
        fail "$crate is not in scripts/layers.tsv"
        continue
    fi
    allowed="$(cut -f3 <<< "$line")"
    tree="$(cargo tree --locked -p "$crate" --all-features -e normal,build --target all --prefix none --format '{p}' | slashes)"
    for program in $programs; do
        [ "$crate" != "$program" ] && grep -q "^$program v" <<< "$tree" && fail "$crate stands on the program $program"
    done
    [ "$allowed" = '*' ] && continue
    [ "$(cut -f2 <<< "$line")" = program ] && tree="$(ours <<< "$tree")"
    below="$(awk -v crate="$crate" 'NF && $1 != crate { print $1 }' <<< "$tree" | sort -u)"
    for name in $below; do
        grep -qxF -- "$name" <<< "$(tr ' ' '\n' <<< "$allowed")" || fail "$crate stands on $name"
    done
done <<< "$members"

while IFS=$'\t' read -r crate _; do
    grep -qxF -- "$crate" <<< "$members" || fail "scripts/layers.tsv names $crate, which is no crate here"
done <<< "$table"

[ "$failures" -eq 0 ] || exit 1
echo "check-boundaries: ok"
