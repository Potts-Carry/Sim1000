# Sim1000

**In development. For simulation only: not approved for flight, navigation or training credit.**

A flight deck on the [shared avionics core](https://github.com/luofang34/avionics-core): two displays, their controls and the autopilot of a light single-engine aircraft.

## Show it without a simulator, on hardware display units

```sh
cargo build --locked --release -p sim1000-beside -p panel-serial
target/release/sim1000 --demo --window --window-right
```

`--demo` flies a made-up flight, so no simulator is needed. The airports, waypoints and procedures around it are made up too. With `--panels` the keys and knobs of hardware display units on USB work the deck, there and beside X-Plane; press any key first on the unit that is to be on the left. The autopilot keys and the pan stick are wired; the keys for DME and ADF on the audio panel do nothing on this deck yet. The other keys of the audio panel work the deck alone: X-Plane hears of the volumes, and not of the radio that is chosen there for talking or listening. With `--full-screen` each display fills the screen of its unit. If it takes the wrong one, `--screen-left` and `--screen-right` name the screens by the numbers in the log. One unit alone shows either display: `--window` or `--window-right`. `target/release/panel-keys` writes down what a unit sends and which of the known keys have not come; it opens only units that it knows by their USB numbers, or the port that `--port` names, and never writes to one. A unit that it understands only with another `--speed` needs the same number as `--panel-speed` here. **The names of the keys were taken from programs of others and have not been checked on a unit yet.**

## Fly it beside X-Plane

```bash
cargo build --locked --release -p sim1000-beside
target/release/sim1000 --window
```

`--release` matters: without it the program draws only about a third of the pictures. It flies beside an X-Plane on the same computer, in any order of starting. `--window` shows the display on the left in a window, `--window-right` the one on the right. In the cockpit of X-Plane they are shown by the plugin of the shared core, `cockpit-xplane-plugin`, once that is installed and has a line for each of them. With `--engine-hours FILE` the hours of the engine go on from one flight to the next, with `--user-waypoints FILE` the waypoints that the crew has made, and with `--memory FOLDER` what the crew has set on the setup page. The chimes and the voice of the deck come from this program, unless it has `--silent`. `target/release/sim1000 --help` has the rest.

The tuning knobs and the transfer keys of both displays set the active and standby frequencies of X-Plane's COM and NAV radios. The softkeys of the transponder set its code and its mode, and have it identify the aircraft. The volume knobs set the volume of these radios on the audio panel of the pilot, and a push on the one for NAV silences that radio, with the Morse letters of its station, or lets it be heard again; X-Plane has no squelch for the one for COM. While the autopilot is engaged, the program also writes aileron, elevator, and elevator-trim servo demands. It writes nothing else to X-Plane.

With `--msfs 127.0.0.1:PORT` instead of `--xplane` the deck flies beside Microsoft Flight Simulator on the same computer, which has to listen for programs at that port. **It only reads there, and no flight has tried it yet**: no knob or key does anything to that simulator, and the deck has no autopilot. The transponder, the volts and the amperes are shown as missing until a flight has shown what the simulator tells of them. So is every other value that the simulator does not tell.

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

`sim1000` and `panel-keys` contain the crate `serialport`, unchanged and under the MPL-2.0. Its source is at <https://crates.io/crates/serialport>.
