# Sim1000

The second flight deck on the shared avionics core: two displays, their controls and the autopilot of a light single-engine aircraft, for simulation and training. Not for use in flight.

## Check a change

```bash
scripts/ci.sh
```

It needs stable Rust with the target `thumbv7em-none-eabihf`, `cargo-deny`, `cargo-nextest` and `jq`. `scripts/coverage.sh` records the coverage of the pure logic.

## Where things are

- `crates/`: the product. `scripts/layers.tsv` says which crate may stand on which.
- `requirements/`: one row for each behaviour, with the place in the original that asks for it. A test names the rows it proves: `/// [2: CNS-122]`.
- `tools/`: programs that check the rest.

## Licence

Copyright (C) 2026 Fang Luo. AGPL-3.0-or-later, see `LICENSE`.
