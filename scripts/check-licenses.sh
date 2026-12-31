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
# The repository of Indicate names no licence. The owner of this project knows that and chose to go on.
# This holds for these crates, from this address at this revision, and for nothing else: another
# revision has to be looked at again. deny.toml names the same crates.
indicate='(https://github.com/SokolySystems/Indicate?rev=2d16c8e8f56be723b4d5df51b1c5c14d245de57b#2d16c8e8):'
without=' indicate-alerts indicate-frames indicate-instrument-analog indicate-instrument-descriptor indicate-instrument-feeder indicate-instrument-glyphs indicate-instrument-hmd indicate-instrument-hud indicate-instrument-panels indicate-instrument-raster indicate-instrument-registry indicate-instrument-scene indicate-instrument-state indicate-instrument-symbology indicate-instrument-volumes indicate-intent indicate-interaction indicate-sha256 '
# Same pinned-revision allowance for the four Navigate crates pulled in by sim-navdata.
navigate='(https://github.com/SokolySystems/Navigate?rev=926442f7309679b9e148fdc4143215376cc8e9a4#926442f7):'
navigate_without=' navigate-astrodynamics navigate-contract navigate-data navigate-geodesy '
# A crate whose manifest names no licence: what its files say is for a person to read.
silent="$({ grep -E ': *(\(\*\))?$' <<< "$all" || true; } | sort -u |
    awk -v indicate="$indicate" -v without="$without" -v navigate="$navigate" -v navigate_without="$navigate_without" \
        '!(($3 == indicate && index(without, " " $1 " ")) || ($3 == navigate && index(navigate_without, " " $1 " ")))')"
if [ -n "$silent" ]; then
    echo "check-licenses: no licence in the manifest: $silent" >&2
    exit 1
fi
# The shared core is ours as well, and some crates stand on the simulator and what belongs to
# it. Their addresses stand here whole, so a namesake elsewhere is none of them. Which crates may stand on
# the simulator is for check-boundaries.
core='(https://github.com/luofang34/avionics-core?rev='
maplibre='(https://github.com/luofang34/maplibre-rs-experimental?rev='
simulator='(https://github.com/SokolySystems/'
foreign="$(grep AGPL <<< "$all" | grep -vF -e "($here/" -e "$core" -e "$maplibre" -e "${simulator}Simulate?rev=" \
    -e "${simulator}Flightbag?rev=" -e "${simulator}mbd?rev=" -e "${simulator}world?rev=" | sort -u || true)"
if [ -n "$foreign" ]; then
    echo "check-licenses: AGPL, but not ours: $foreign" >&2
    exit 1
fi
command -v cargo-deny > /dev/null || {
    echo "check-licenses: cargo-deny is missing; cargo install --locked cargo-deny" >&2
    exit 1
}
# Of a crate that names no licence and has no entry in deny.toml, cargo-deny reads the text for itself. All
# that it says of this is a warning, so here that is an error.
cargo deny --locked --all-features check --deny no-license-field licenses sources
