// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which aircraft this deck is for.

use sim_avionics_bay::{AvionicsMaker, InstalledAvionics, PowerOn, Tail};

use crate::Set;

/// The simulator's name of the aircraft whose panel has the screens of this deck. `sim1000-aircraft`
/// makes it.
const AIRCRAFT: &str = "sim1000-light-single";

/// Installs this deck. That aircraft tells nothing of its electric system, so the displays have power
/// for as long as the set is switched on.
#[derive(Debug, Clone, Copy, Default)]
pub struct Maker;

impl AvionicsMaker for Maker {
    fn fits(&self, tail: &Tail<'_>) -> bool {
        tail.aircraft == AIRCRAFT
    }

    fn switch_on(&self, _tail: &Tail<'_>, _power: PowerOn) -> Box<dyn InstalledAvionics> {
        Box::new(Set::switched_on())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_the_aircraft_with_the_screens_and_no_other() {
        let fits = |aircraft| {
            Maker.fits(&Tail {
                aircraft,
                livery: "plain",
                registration: "",
            })
        };
        assert!(fits(sim1000_aircraft::ID));
        // The one with the dials.
        assert!(!fits("c172s"));
    }
}
