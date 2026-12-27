# Sim1000

**In development. For simulation only: not approved for flight, navigation or training credit.**

A flight deck on the [shared avionics core](https://github.com/luofang34/avionics-core): two displays, their controls and the autopilot of a light single-engine aircraft.

## Fly it beside X-Plane

```bash
cargo build --locked --release -p sim1000-beside
target/release/sim1000 --window
```

`--release` matters: without it the program draws only about a third of the pictures. It flies beside an X-Plane on the same computer, in any order of starting. `--window` shows the display on the left in a window, `--window-right` the one on the right. In the cockpit of X-Plane they are shown by the plugin of the shared core, `cockpit-xplane-plugin`, once that is installed and has a line for each of them. With `--engine-hours FILE` the hours of the engine go on from one flight to the next, and with `--user-waypoints FILE` the waypoints that the crew has made. `target/release/sim1000 --help` has the rest.

The tuning knobs and the transfer keys of both displays set the active and standby frequencies of X-Plane's COM and NAV radios. The softkeys of the transponder set its code and its mode, and have it identify the aircraft. The program writes nothing else to X-Plane, and that only when a hand moves one of them.

With `--msfs ADDRESS` it flies beside Microsoft Flight Simulator instead and only reads; `--msfs-writes` lets the same knobs and keys set the frequencies there. No flight has tried this yet. The displays are in the program's own windows, and the transponder, the volts and the amperes are not shown.

## Check a change

```bash
scripts/ci.sh
```

It needs stable Rust with the target `thumbv7em-none-eabihf`, `cargo-deny`, `cargo-nextest` and `jq`. On Windows, run it in Git Bash and clone with `core.autocrlf=false`. The first run fetches and builds the check programs that `scripts/tool.sh` names. `scripts/coverage.sh` records the coverage of the pure logic.

## Where things are

- `crates/`: the product. `scripts/layers.tsv` says which crate may stand on which.
- `requirements/`: one row for each behaviour, with the place in the original that asks for it. A test names the rows it proves: `/// [2: CNS-122]`.
- `tools/`: what only the checks use.
- `scripts/tool.sh`: runs the check programs that all flight decks share. They come from the same revision of the core as the code.

## Licence

Copyright (C) 2026 Fang Luo. AGPL-3.0-or-later, see `LICENSE`.
