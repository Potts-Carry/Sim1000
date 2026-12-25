# Sim1000

**In development. For simulation only: not approved for flight, navigation or training credit.**

A flight deck on the [shared avionics core](https://github.com/luofang34/avionics-core): two displays, their controls and the autopilot of a light single-engine aircraft.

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
