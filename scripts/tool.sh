#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Fang Luo
# scripts/tool.sh NAME ARGUMENTS..: runs a check program that all flight decks share. Its source is
# in one repository and is not copied. The revision here is also that of Cargo.toml, and
# check-pins.sh sees to it.
set -euo pipefail
cd "$(dirname "$0")/.."

repository=https://github.com/luofang34/avionics-core
revision=4205b84389f65da5382b00e828c883d1792da37d

# A branch or a short revision can mean something else tomorrow.
[[ "$revision" =~ ^[0-9a-f]{40}$ ]] || {
    echo "tool: $revision is no full revision" >&2
    exit 1
}
name="$1"
shift
# A new revision gets a new folder, so no program of an older one is run.
root="target/tools/$revision"
program="$root/bin/$name"
# All at once and source-rules last: where it is, the others are.
if [ ! -x "$program" ] && [ ! -x "$program.exe" ]; then
    cargo install --quiet --locked --git "$repository" --rev "$revision" --root "$root" rows source-rules >&2
fi
exec "$program" "$@"
