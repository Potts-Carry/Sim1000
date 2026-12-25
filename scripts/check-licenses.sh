#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# Our crates are AGPL-3.0-or-later. What they stand on has a licence that also allows them to be
# licensed otherwise, and comes from a source that deny.toml names.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/paths.sh

ours="$(cargo tree --locked --workspace --depth 0 --prefix none --format '{p}: {l}')"
other="$(awk 'NF && !/: AGPL-3\.0-or-later$/' <<< "$ours")"
if [ -n "$other" ]; then
    echo "check-licenses: not AGPL-3.0-or-later: $other" >&2
    exit 1
fi
here="$(here)"
all="$(cargo tree --locked --workspace --all-features --target all -e all --prefix none --format '{p}: {l}' | slashes)"
# A crate whose manifest names no licence: what its files say is for a person to read.
silent="$(grep -E ': *(\(\*\))?$' <<< "$all" | sort -u || true)"
if [ -n "$silent" ]; then
    echo "check-licenses: no licence in the manifest: $silent" >&2
    exit 1
fi
foreign="$(grep AGPL <<< "$all" | grep -vF "($here/" | sort -u || true)"
if [ -n "$foreign" ]; then
    echo "check-licenses: AGPL, but not ours: $foreign" >&2
    exit 1
fi
command -v cargo-deny > /dev/null || {
    echo "check-licenses: cargo-deny is missing; cargo install --locked cargo-deny" >&2
    exit 1
}
cargo deny --locked --all-features check licenses sources
