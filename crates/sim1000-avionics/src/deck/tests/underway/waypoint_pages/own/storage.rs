// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How long the waypoints are kept that the crew makes: the window `Waypoint Setup`.

use super::*;
use crate::setup::Storage;

const SETUP: &str = "Waypoint Setup";

impl Crew {
    fn storage(&self) -> Storage {
        self.flight.deck.setup().storage
    }

    /// What the window has, while it is open.
    fn window(&self) -> Option<Storage> {
        self.own().setup.map(|(storage, _)| storage)
    }

    /// Whether the waypoint of this name goes with the power.
    fn is_temporary(&self, name: &str) -> bool {
        let points = self.flight.deck.user_points();
        points.get(Ident::new(name).unwrap()).unwrap().is_temporary
    }
}

/// [2: WPT-086] [2: WPT-100] [2: WPT-136]
#[test]
fn new_waypoints_are_kept_as_the_crew_has_set() {
    let mut crew = Crew::with_own("A");
    crew.work(&[Act::PushFms]);
    crew.choose_option(SETUP);
    assert_eq!(crew.window(), Some(Storage::Normal));
    crew.work(&[Act::SmallFms(1)]);
    assert_eq!(crew.window(), Some(Storage::Temporary));
    // It holds from the key that confirms on, and the window stays.
    assert_eq!(crew.storage(), Storage::Normal);
    crew.work(&[Act::Enter]);
    assert_eq!(crew.storage(), Storage::Temporary);
    assert_eq!(crew.window(), Some(Storage::Temporary));
    crew.work(&[Act::PushFms]);
    assert_eq!((crew.window(), crew.own().cursor), (None, None));
    crew.work(&[Act::PushFms]);
    crew.make("B");
    assert!(crew.is_temporary("B") && !crew.is_temporary("A"));
    // In the flight plan of the other display too.
    for act in [Act::FlightPlan, Act::SmallFms(4), Act::Enter, Act::Enter] {
        let on = Display::Flight;
        crew.give(&[Hand { on, act }]);
    }
    assert!(crew.is_temporary("C"));
    // Back to where it was. The window opens with what is set.
    crew.choose_option(SETUP);
    assert_eq!(crew.window(), Some(Storage::Temporary));
    crew.work(&[Act::SmallFms(-1), Act::Enter]);
    assert_eq!(crew.storage(), Storage::Normal);
    assert!(crew.is_temporary("B"));
}

/// [2: WPT-100 limit] [2: WPT-136]
#[test]
fn what_is_not_confirmed_in_the_window_does_not_hold() {
    let ends: [&[Act]; 3] = [
        &[Act::PushFms],
        &[Act::Clear],
        // Another page.
        &[Act::PushFms, Act::SmallFms(-1), Act::SmallFms(-1)],
    ];
    for end in ends {
        let mut crew = Crew::with_own("A");
        crew.choose_option(SETUP);
        let field = crew.own_cursor().field;
        // There are two, and the large ring goes nowhere.
        crew.work(&[Act::SmallFms(3), Act::LargeFms(1), Act::SmallFms(1)]);
        assert_eq!(crew.own_cursor().field, field);
        assert_eq!(crew.window(), Some(Storage::Temporary));
        crew.work(end);
        crew.open_own();
        assert_eq!((crew.window(), crew.storage()), (None, Storage::Normal));
        assert_eq!(crew.own().question, None);
    }
}

/// Without power the window goes, and what is set stays.
///
/// [2: WPT-136]
#[test]
fn the_choice_outlives_the_power() {
    let mut crew = Crew::with_own("A");
    crew.choose_option(SETUP);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    crew.volts = 0.0;
    crew.work(&[]);
    crew.has_power_again();
    crew.open_own();
    assert_eq!((crew.window(), crew.storage()), (None, Storage::Temporary));
}
