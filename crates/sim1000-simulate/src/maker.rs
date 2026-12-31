// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which aircraft this deck is for.

use std::path::PathBuf;
use std::rc::Rc;

use avionics_simulate::OnYoke;
use sim_avionics_bay::{AvionicsMaker, InstalledAvionics, PanelControl, PanelLamp, PowerOn, Tail};
use sim1000_avionics::setup::profiles::ProfileCard;
use sim1000_cockpit::{Database, checklists_blocking};

use crate::controls::audio::{AUDIO, LAMPS};
use crate::set::Lasting;
use crate::{Set, controls};

/// The simulator's name of the aircraft whose panel has the screens of this deck. `sim1000-aircraft`
/// makes it.
const AIRCRAFT: &str = "sim1000-light-single";

/// Installs this deck. That aircraft tells nothing of its electric system, so the displays have power
/// for as long as the set is switched on.
///
/// The engine starts new with the maker and ages from one set to the next: its hours belong to the aircraft,
/// and are not lost when the avionics are switched off. The waypoints of the crew go on in the same way. No
/// maker is given a place for files yet, so both are lost when the simulator ends.
#[derive(Debug, Clone, Default)]
pub struct Maker {
    kept: Rc<Lasting>,
}

impl Maker {
    /// One whose sets find waypoints in `database` and have the example of the checklists. Those of
    /// [`Maker::default`] have neither.
    #[must_use]
    pub fn with_database(database: Database) -> Self {
        Self {
            kept: Rc::new(Lasting::new(database, checklists_blocking(None))),
        }
    }

    /// Loads the navigation database of this computer (preferring `named` when provided).
    #[must_use]
    pub fn of_this_computer_blocking(named: Option<PathBuf>) -> Self {
        Self::with_database(Database::of_this_computer_blocking(named))
    }

    /// Marks whether a flight-log card is present for sets switched on by this maker.
    #[must_use]
    pub fn with_card(self, is_there: bool) -> Self {
        self.kept.set_card(is_there);
        self
    }

    /// Attaches an optional crew profile card for importing and exporting profiles.
    #[must_use]
    pub fn with_profile_card(self, card: Option<Box<dyn ProfileCard + Send>>) -> Self {
        self.kept.set_profile_card(card);
        self
    }
}

impl AvionicsMaker for Maker {
    fn name(&self) -> Option<&str> {
        Some("Sim1000")
    }

    fn fits(&self, tail: &Tail<'_>) -> bool {
        tail.aircraft == AIRCRAFT
    }

    fn controls(&self, _tail: &Tail<'_>) -> Vec<PanelControl> {
        let fitted = controls::fitted();
        let fitted = fitted.iter().map(|it| it.control().clone());
        fitted.chain(OnYoke::controls()).collect()
    }

    fn lamps(&self, _tail: &Tail<'_>) -> Vec<PanelLamp> {
        LAMPS.iter().map(|lamp| lamp.on(AUDIO)).collect()
    }

    fn switch_on(&self, _tail: &Tail<'_>, power: PowerOn) -> Box<dyn InstalledAvionics> {
        let set = Set::switched_on(Rc::clone(&self.kept));
        Box::new(set.with_controls(&power.signals).with_ground(power.ground))
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::sync::Arc;
    use std::time::Duration;

    use sim_avionics_bay::Ground;

    use super::*;
    use crate::sensed::tests::run_engine;

    #[test]
    fn it_fits_the_aircraft_with_the_screens_and_no_other() {
        let fits = |aircraft| {
            Maker::default().fits(&Tail {
                aircraft,
                livery: "plain",
                registration: "",
            })
        };
        assert!(fits(sim1000_aircraft::ID));
        // The one that it is made from.
        assert!(!fits("c172s"));
    }

    #[test]
    fn it_tells_the_name_of_the_deck() {
        assert_eq!(Maker::default().name(), Some("Sim1000"));
    }

    #[test]
    fn the_hours_of_the_engine_outlast_the_set() {
        let maker = Maker::default();
        let tail = Tail {
            aircraft: sim1000_aircraft::ID,
            livery: "plain",
            registration: "",
        };
        let hours = |from: u64| {
            let power = PowerOn {
                on_for_s: 0.0,
                ground: Ground::new(|_| None),
                signals: Arc::default(),
                takes: Arc::default(),
            };
            let mut set = maker.switch_on(&tail, power);
            for step in from..from + 3 {
                run_engine(set.as_mut(), step * 20, 2_300.0);
            }
            let set: &dyn Any = set.as_ref();
            let set: &Set = set.downcast_ref().unwrap();
            set.deck().engine_in_service()
        };
        // The first step of a set has none before it.
        assert_eq!(hours(1), Duration::from_millis(40));
        assert_eq!(hours(11), Duration::from_millis(80));
    }
}
