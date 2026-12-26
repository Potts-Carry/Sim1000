#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Breaks one rule at a time in a copy of this repository and requires the gate that guards it to
# fail for that reason. The copy uses the same settings, so this also shows that they are in force.
# Each gate has a copy of its own, and they run side by side.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/paths.sh

# The copies take the shared programs from here instead of building them again.
scripts/tool.sh source-rules --root . --words scripts/foreign-words.txt <<< README.md
# Only the finished ones: cargo has more in that folder while another check installs into it.
programs="target/tools/$(sed -n 's/^revision=//p' scripts/tool.sh)/bin"

scratch="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT
export CARGO_NET_OFFLINE=true
spdx='SPDX-License-Identifier: AGPL-3.0-or-later'

# begin NAME: a folder for the gate, with a copy that breaks no rule.
begin() {
    tree="$scratch/$1/tree"
    outside="$scratch/$1/outside"
    logic="$tree/crates/sim1000-avionics"
    export CARGO_TARGET_DIR="$scratch/$1/target"
    fresh
}

fresh() {
    rm -rf "$tree" "$outside"
    mkdir -p "$tree" "$outside/src"
    # The reader leaves the rest of the last block in the pipe, which stops the writer with an error.
    git -c core.quotePath=false ls-files -co --exclude-standard | while IFS= read -r file; do
        [ -e "$file" ] && printf '%s\n' "$file"
    done | tar -cf - -T - | { tar -xf - -C "$tree"; cat > /dev/null; }
    # The gates ask git for the files.
    git init --quiet "$tree"
    printf '[package]\nname = "outside"\nversion = "0.1.0"\nedition = "2024"\nlicense = "GPL-3.0-only"\n' > "$outside/Cargo.toml"
    touch "$outside/src/lib.rs"
    mkdir -p "$tree/$programs"
    cp "$programs"/rows* "$programs"/source-rules* "$tree/$programs/"
}

# rejects GATE REASON...: runs the gate in the copy, which has to give every reason. After a change to a manifest, `relock` comes first.
rejects() {
    local gate="$1" reason out
    shift
    if out="$("$tree/scripts/$gate.sh" 2>&1)"; then
        echo "check-gates: $gate passed, expected: $*" >&2
        exit 1
    fi
    for reason in "$@"; do
        grep -qF -- "$reason" <<< "$out" || {
            printf 'check-gates: %s failed without saying: %s\n%s\n' "$gate" "$reason" "$out" >&2
            exit 1
        }
    done
    fresh
}

# list MODE NAME: tells git of a file that need not be on the disk, not even one whose name or kind
# this system does not have.
list() {
    local empty
    empty="$(git -C "$tree" hash-object -w --stdin < /dev/null)"
    git -C "$tree" -c core.protectNTFS=false update-index --add --cacheinfo "$1,$empty,$2"
}

relock() {
    (cd "$tree" && cargo metadata --quiet --format-version 1 > /dev/null)
}

depend() {
    (cd "$logic" && cargo add --quiet --path "$@")
    relock
}

source() {
    begin source
    touch "$logic/src/new.rs"
    rejects check-source "crates/sim1000-avionics/src/new.rs:1: does not start with"
    printf '// %s\nfn f() {\n    loop {}\n}\n' "$spdx" > "$logic/src/new.rs"
    rejects check-source "crates/sim1000-avionics/src/new.rs:3: \`loop\` has no limit"
    head -1 <(grep -v '^#' "$tree/scripts/foreign-words.txt") > "$tree/NOTES.md"
    rejects check-source "NOTES.md:1: "
    list 120000 crates/sim1000-avionics/src/new.rs
    rejects check-source "a symbolic link" "crates/sim1000-avionics/src/new.rs"
    # On Windows a link needs a right that few have, and git writes a file in its place.
    if [ "$between" = / ]; then
        ln -s /nowhere "$logic/src/new.rs"
        rejects check-source "crates/sim1000-avionics/src/new.rs:1: a symbolic link"
    fi
    # The crates agree with the workspace here, so only the rule itself can tell.
    sed -i.tmp 's/^unsafe_code = .*/unsafe_code = "deny"/' "$tree"/{,crates/*/,tools/*/}Cargo.toml
    rm "$tree"/{,crates/*/,tools/*/}Cargo.toml.tmp
    rejects check-source '[workspace.lints.rust] needs `unsafe_code = "forbid"`'
    sed -i.tmp '/^panic = /d' "$logic/Cargo.toml"
    rejects check-source '[lints.clippy] lacks `panic="forbid"`'
    sed -i.tmp '/^arithmetic_side_effects = /d' "$logic/Cargo.toml"
    rejects check-source 'pure logic needs `arithmetic_side_effects = "deny"`'
    touch "$logic/src/höhe.rs"
    rejects check-source "crates/sim1000-avionics/src/höhe.rs:1: does not start with"
    head -1 <(grep -v '^#' "$tree/scripts/foreign-words.txt") > "$tree/requirements/guide.txt"
    rejects check-source "requirements/guide.txt:1: "
    printf '%%PDF-1.7\n' > "$tree/requirements/guide.pdf"
    rejects check-source "requirements/guide.pdf:1: no kind of file that belongs here"
    list 100644 'crates/sim1000-avionics/src/a"b.rs'
    rejects check-source "a name with quotes"
}

boundaries() {
    begin boundaries
    depend ../../../outside
    rejects check-boundaries "sim1000-avionics stands on outside"
    mkdir -p "$tree/crates/new/src"
    sed 's/^name = .*/name = "new"/' "$logic/Cargo.toml" > "$tree/crates/new/Cargo.toml"
    printf '// %s\n//! New.\n' "$spdx" > "$tree/crates/new/src/lib.rs"
    relock
    rejects check-boundaries "new is not in scripts/layers.tsv"
    printf 'gone\tlogic\t-\n' >> "$tree/scripts/layers.tsv"
    rejects check-boundaries "names gone, which is no crate here"
    sed -i.tmp 's/\tlogic\t/\tLogic\t/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "with a known layer, what sim1000-avionics is"
    sed -i.tmp 's/\tlogic\t.*/\tlogic\t*/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-avionics is logic and has to name"
    sed -i.tmp 's/\tdrawing\t.*/\tdrawing\t*/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000 is drawing and has to name"
    sed -i.tmp 's/\thost\t.*/\thost\t*/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-cockpit is host and has to name"
    # The graphics card and the simulator are for the adapter and the program alone.
    for crate in sim1000-avionics sim1000 sim1000-cockpit; do
        sed -i.tmp 's/^\[dependencies\]$/&\nsim-render = { workspace = true }/' "$tree/crates/$crate/Cargo.toml"
        relock
        rejects check-boundaries "$crate stands on sim-render"
    done
    # What an aircraft package is made of is for one crate alone, and not with the flight model.
    for crate in sim1000-avionics sim1000 sim1000-cockpit sim1000-simulate sim1000-beside; do
        sed -i.tmp 's/^\[dependencies\]$/&\nsim-pack = { workspace = true }/' "$tree/crates/$crate/Cargo.toml"
        relock
        rejects check-boundaries "$crate stands on sim-pack" "$crate stands on sim-devices"
    done
    sed -i.tmp 's/^name = .*/name = "jsbsim"/' "$outside/Cargo.toml"
    (cd "$tree/crates/sim1000-aircraft" && cargo add --quiet --optional --path ../../../outside)
    relock
    rejects check-boundaries "sim1000-aircraft stands on jsbsim"
    local adapter="$tree/crates/sim1000-simulate"
    (cd "$tree/tools/no-alloc" && cargo add --quiet --path ../../crates/sim1000-simulate)
    relock
    rejects check-boundaries "no-alloc stands on the adapter sim1000-simulate"
    sed -i.tmp '/\tadapter\t/s/ sim-geo / /' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-simulate stands on sim-geo"
    sed -i.tmp 's/\tadapter\t.*/\tadapter\t*/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-simulate is adapter and has to name"
    printf 'use sim_avionics_bay::Readings;\n' >> "$adapter/src/set.rs"
    rejects check-boundaries "belong in sensed.rs alone: crates/sim1000-simulate/src/set.rs:"
    printf 'use sim_avionics_bay::*;\n' > "$adapter/src/new.rs"
    rejects check-boundaries "belong in sensed.rs alone: crates/sim1000-simulate/src/new.rs:1:"
    (cd "$tree/tools/no-alloc" && cargo add --quiet --path ../../crates/sim1000-beside)
    relock
    rejects check-boundaries "no-alloc stands on the program sim1000-beside"
    sed -i.tmp '/\tprogram\t/s/ sim-geo / /' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-beside stands on sim-geo"
    sed -i.tmp 's/\tprogram\t.*/\tprogram\t*/' "$tree/scripts/layers.tsv"
    rejects check-boundaries "sim1000-beside is program and has to name"
    (cd "$tree/crates/sim1000" && cargo add --quiet --path ../../../outside)
    relock
    rejects check-boundaries "sim1000 stands on outside"
    printf '\n[[ bin ]]\nname = "new"\n"path"\t= "new.rs"\n' >> "$logic/Cargo.toml"
    printf 'fn main() {}\n' > "$logic/new.rs"
    rejects check-boundaries "sim1000-avionics is logic and starts in new.rs"
    printf '\n[[bin]]\nname = "new"\npath = "src/new.txt"\n' >> "$logic/Cargo.toml"
    printf 'fn main() {}\n' > "$logic/src/new.txt"
    rejects check-boundaries "sim1000-avionics is logic and starts in src/new.txt"
    mkdir -p "$logic/src/bin"
    printf 'fn main() {}\n' > "$logic/src/bin/tests.rs"
    rejects check-boundaries "sim1000-avionics is logic and starts in src/bin/tests.rs"
    mkdir -p "$tree/new"
    cp "$logic/Cargo.toml" "$tree/new/Cargo.toml"
    rejects check-boundaries "new/Cargo.toml is no crate of the workspace"
    mkdir -p "$tree/höhe"
    cp "$logic/Cargo.toml" "$tree/höhe/Cargo.toml"
    rejects check-boundaries "höhe/Cargo.toml is no crate of the workspace"
    depend ../../../outside --optional
    rejects check-boundaries "sim1000-avionics stands on outside"
}

pins() {
    begin pins
    depend ../../../outside
    rejects check-pins "outside lies outside this repository"
    printf '\n[lib]\nproc-macro = true\n' >> "$outside/Cargo.toml"
    depend ../../../outside --optional
    rejects check-pins "outside lies outside this repository"
    source='git+https://example.com/core?rev='
    a="$(printf 'a%.0s' {1..40})" b="$(printf 'b%.0s' {1..40})"
    printf 'source = "%s"\n' "$source$a#$a" "$source$b#$b" >> "$tree/Cargo.lock"
    rejects check-pins "git+https://example.com/core is pinned to more than one revision"
    printf 'source = "%s"\n' "$source$a#$a" "${source/core/Core}$b#$b" >> "$tree/Cargo.lock"
    rejects check-pins "git+https://example.com/core is pinned to more than one revision"
    printf 'source = "git+https://example.com/core?branch=main#%s"\n' "$a" >> "$tree/Cargo.lock"
    rejects check-pins "has no full revision"
    printf 'source = "%s"\n' "$source$a#$b" >> "$tree/Cargo.lock"
    rejects check-pins "is locked to another commit than its revision"
    sed -i.tmp "s/^revision=.*/revision=$a/" "$tree/scripts/tool.sh"
    rejects check-pins "scripts/tool.sh and Cargo.lock differ in the core"
}

licenses() {
    begin licenses
    depend ../../../outside
    rejects check-licenses "GPL-3.0-only"
    sed -i.tmp '/^license/d' "$outside/Cargo.toml"
    depend ../../../outside
    rejects check-licenses "no licence in the manifest: outside"
    sed -i.tmp 's/^license = .*/license-file = "LICENSE"/' "$outside/Cargo.toml"
    cp LICENSE "$outside/LICENSE"
    depend ../../../outside
    rejects check-licenses "no licence in the manifest: outside"
    # Indicate may go without a licence, but no namesake of its crates from elsewhere, nor its own
    # crates from another address, at another revision or under a name that is not in the list.
    sed -i.tmp -e '/^license/d' -e 's/^name = .*/name = "indicate-alerts"/' "$outside/Cargo.toml"
    depend ../../../outside
    rejects check-licenses "no licence in the manifest: indicate-alerts v0.1.0 ($(cd "$outside" && here))"
    sed -i.tmp 's|/SokolySystems/Indicate?|/other/Indicate?|' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: indicate-alerts"
    sed -i.tmp 's|Indicate?rev=2d16|Indicate?rev=3d16|' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: indicate-alerts"
    sed -i.tmp '/^without=/s/ indicate-sha256 / /' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: indicate-sha256"
    # The simulator's crates go by the licence of their repository, at one revision and by name.
    sed -i.tmp 's|Simulate?rev=.|Simulate?rev=x|' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: sim-apollo"
    sed -i.tmp '/^at_the_top=/s/ sim-render / /' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: sim-render"
    sed -i.tmp '/^at_the_top=/s/ sim-pack / /' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "no licence in the manifest: sim-pack"
    sed -i.tmp 's|{simulator}world?|{simulator}worlds?|' "$tree/scripts/check-licenses.sh"
    rejects check-licenses "AGPL, but not ours: world-"
    sed -i.tmp '/crate = "sim-core"/,/^$/s/hash = 0x[0-9a-f]*/hash = 0x1/' "$tree/deny.toml"
    rejects check-licenses "no-license-field" "'sim-core = "
    # cargo-deny has a list of its own.
    sed -i.tmp '/crate = "indicate-sha256", allow/d' "$tree/deny.toml"
    rejects check-licenses "LicenseRef-none"
    printf 'publish = false\n' >> "$outside/Cargo.toml"
    depend ../../../outside --optional
    rejects check-licenses "GPL-3.0-only"
    sed -i.tmp 's/GPL-3.0-only/AGPL-3.0-or-later/' "$outside/Cargo.toml"
    depend ../../../outside
    rejects check-licenses "AGPL, but not ours: outside"
    sed -i.tmp 's/^license\.workspace.*/license = "MIT"/' "$logic/Cargo.toml"
    rejects check-licenses "not AGPL-3.0-or-later: sim1000-avionics"
}

no_alloc() {
    begin no_alloc
    printf 'extern crate alloc;\n' >> "$logic/src/lib.rs"
    rejects check-no-alloc "no global memory allocator found"
    printf '\n[features]\nmore = []\n' >> "$logic/Cargo.toml"
    printf '#[cfg(feature = "more")]\nextern crate alloc;\n' >> "$logic/src/lib.rs"
    rejects check-no-alloc "no global memory allocator found"
    printf '\n[features]\nless = []\n' >> "$logic/Cargo.toml"
    printf '#[cfg(not(feature = "less"))]\nextern crate alloc;\n' >> "$logic/src/lib.rs"
    rejects check-no-alloc "no global memory allocator found"
    sed -i.tmp '/^#!\[no_std\]/d' "$logic/src/lib.rs"
    rejects check-no-alloc "can't find crate for \`std\`"
    printf 'other\tlogic\t-\n' >> "$tree/scripts/layers.tsv"
    rejects check-no-alloc "tools/no-alloc does not hold other"
}

rows() {
    begin rows
    mkdir -p "$logic/tests"
    printf '// %s\n//! A.\n\n/// [2: SYS-999]\n#[test]\nfn a() {}\n' "$spdx" > "$logic/tests/a.rs"
    rejects check-rows "no row [2: SYS-999]"
    printf '\n#[cfg(test)]\nmod more {\n    /// [2: SYS-999]\n    #[test]\n    fn a() {}\n}\n' >> "$tree/tools/no-alloc/src/lib.rs"
    rejects check-rows "no row [2: SYS-999]"
    mkdir -p "$logic/tests"
    printf '// %s\n//! A.\n\n/// [2: MAP-220]\n#[test]\nfn a() {\n    assert_eq!(1, 2);\n}\n' "$spdx" > "$logic/tests/a.rs"
    rejects check-rows "a\` failed"
    local out
    out="$("$tree/scripts/check-rows.sh" 2>&1)" || {
        printf 'check-gates: check-rows failed, though no rule is broken\n%s\n' "$out" >&2
        exit 1
    }
    mkdir -p "$logic/tests"
    printf '// %s\nbroken\n' "$spdx" > "$logic/tests/a.rs"
    # The words for a missing file differ from system to system, the number does not.
    rejects check-rows "junit.xml: " "(os error 2)"
    printf 'fms 7' >> "$tree/requirements/done.txt"
    rejects check-rows "[2: MAP-220] is in a finished step and has neither test nor picture"
    printf 'SYS-001\tno need\n' >> "$tree/requirements/reasons.tsv"
    rejects check-rows "a reason for [2: SYS-001]"
    sed -i.tmp '1d' "$tree/requirements/anchors.txt"
    rejects check-rows "which is not among the anchors"
}

tool() {
    begin tool
    sed -i.tmp 's/^revision=.*/revision=main/' "$tree/scripts/tool.sh"
    rejects check-source "main is no full revision"
}

running=()
for each in source boundaries pins licenses no_alloc rows tool; do
    "$each" &
    running+=("$!")
done
failed=0
for each in "${running[@]}"; do
    wait "$each" || failed=1
done
[ "$failed" -eq 0 ] || exit 1
echo "check-gates: ok"
