#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Breaks one rule at a time in a copy of this repository and requires the gate that guards it to
# fail for that reason. The copy uses the same settings, so this also shows that they are in force.
set -euo pipefail
cd "$(dirname "$0")/.."

scratch="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT
export CARGO_TARGET_DIR="$scratch/target" CARGO_NET_OFFLINE=true
tree="$scratch/tree"
logic="$tree/crates/sim1000-avionics"
spdx='SPDX-License-Identifier: AGPL-3.0-or-later'

fresh() {
    rm -rf "$tree" "$scratch/outside"
    mkdir -p "$tree" "$scratch/outside/src"
    git ls-files -co --exclude-standard | while IFS= read -r file; do
        [ -e "$file" ] && printf '%s\n' "$file"
    done | tar -cf - -T - | tar -xf - -C "$tree"
    printf '[package]\nname = "outside"\nversion = "0.1.0"\nedition = "2024"\nlicense = "GPL-3.0-only"\n' > "$scratch/outside/Cargo.toml"
    touch "$scratch/outside/src/lib.rs"
}

# rejects GATE REASON: runs the gate in the copy. After a change to a manifest, `relock` comes first.
rejects() {
    local gate="$1" reason="$2" out
    if out="$("$tree/scripts/$gate.sh" 2>&1)"; then
        echo "check-gates: $gate passed, expected: $reason" >&2
        exit 1
    fi
    grep -qF -- "$reason" <<< "$out" || {
        printf 'check-gates: %s failed without saying: %s\n%s\n' "$gate" "$reason" "$out" >&2
        exit 1
    }
    fresh
}

relock() {
    (cd "$tree" && cargo metadata --format-version 1 > /dev/null 2>&1)
}

depend() {
    printf '\n[dependencies]\n%s\n' "$1" >> "$logic/Cargo.toml"
    relock
}

fresh

touch "$logic/src/new.rs"
rejects check-source "crates/sim1000-avionics/src/new.rs:1: does not start with"
printf '// %s\nfn f() {\n    loop {}\n}\n' "$spdx" > "$logic/src/new.rs"
rejects check-source "crates/sim1000-avionics/src/new.rs:3: \`loop\` has no limit"
head -1 <(grep -v '^#' "$tree/scripts/foreign-words.txt") > "$tree/NOTES.md"
rejects check-source "NOTES.md:1: "

depend 'rows = { path = "../../tools/rows" }'
rejects check-boundaries "sim1000-avionics stands on rows"
mkdir -p "$tree/crates/new/src"
sed 's/^name = .*/name = "new"/' "$logic/Cargo.toml" > "$tree/crates/new/Cargo.toml"
printf '// %s\n//! New.\n' "$spdx" > "$tree/crates/new/src/lib.rs"
relock
rejects check-boundaries "new is not in scripts/layers.tsv"
printf 'gone\tlogic\t-\n' >> "$tree/scripts/layers.tsv"
rejects check-boundaries "names gone, which is no crate here"

depend 'outside = { path = "../../../outside" }'
rejects check-pins "outside lies outside this repository"
source='git+https://example.com/core?rev='
a="$(printf 'a%.0s' {1..40})" b="$(printf 'b%.0s' {1..40})"
printf 'source = "%s"\n' "$source$a#$a" "$source$b#$b" >> "$tree/Cargo.lock"
rejects check-pins "git+https://example.com/core is pinned to more than one revision"
printf 'source = "git+https://example.com/core?branch=main#%s"\n' "$a" >> "$tree/Cargo.lock"
rejects check-pins "has no full revision"

depend 'outside = { path = "../../../outside" }'
rejects check-licenses "GPL-3.0-only"
sed -i.tmp '/^license/d' "$scratch/outside/Cargo.toml"
depend 'outside = { path = "../../../outside" }'
rejects check-licenses "unlicensed"
sed -i.tmp 's/^license\.workspace.*/license = "MIT"/' "$logic/Cargo.toml"
rejects check-licenses "not AGPL-3.0-or-later: sim1000-avionics"

printf 'extern crate alloc;\n' >> "$logic/src/lib.rs"
rejects check-no-alloc "no global memory allocator found"
sed -i.tmp '/^#!\[no_std\]/d' "$logic/src/lib.rs"
rejects check-no-alloc "can't find crate for \`std\`"
printf 'other\tlogic\t-\n' >> "$tree/scripts/layers.tsv"
rejects check-no-alloc "tools/no-alloc does not hold other"

mkdir -p "$logic/tests"
printf '// %s\n//! A.\n\n/// [2: SYS-999]\n#[test]\nfn a() {}\n' "$spdx" > "$logic/tests/a.rs"
rejects check-rows "no row [2: SYS-999]"
mkdir -p "$logic/tests"
printf '// %s\n//! A.\n\n/// [2: MAP-220]\n#[test]\nfn a() {\n    assert_eq!(1, 2);\n}\n' "$spdx" > "$logic/tests/a.rs"
rejects check-rows "a\` failed"
"$tree/scripts/check-rows.sh" > /dev/null 2>&1
mkdir -p "$logic/tests"
printf '// %s\nbroken\n' "$spdx" > "$logic/tests/a.rs"
rejects check-rows "junit.xml: No such file"
echo 'fms 7' >> "$tree/requirements/done.txt"
rejects check-rows "[2: MAP-220] is in a finished step and has neither test nor picture"
sed -i.tmp '1d' "$tree/requirements/anchors.txt"
rejects check-rows "which is not among the anchors"

echo "check-gates: ok"
