// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The box that says of which airspaces the crew hears.

use super::*;
use crate::setup::{AirspaceAlerts, AirspaceKind};
use crate::setup_page::AirspaceField;

/// [2: ASP-003] [2: ASP-012]
#[test]
fn the_small_ring_turns_each_alert_on_and_off() {
    let mut flight = opened();
    let set = |flight: &Flight| flight.deck.setup().airspaces;
    assert_eq!(set(&flight), AirspaceAlerts::default());
    for kind in AirspaceKind::ALL {
        flight.go_to(Field::Airspace(AirspaceField::Alert(kind)));
        for (clicks, is_on) in [(-1, false), (1, true), (1, true), (-1, false)] {
            flight.set_up(&[Act::SmallFms(clicks)]);
            assert_eq!(set(&flight).is_on(kind), is_on, "{kind:?}");
            // It is so on the page at once, and of no other kind.
            assert_eq!(flight.setup_page().setup.airspaces, set(&flight));
            let others = AirspaceKind::ALL.into_iter().filter(|other| *other != kind);
            for other in others {
                assert!(!set(&flight).is_on(other), "{other:?} with {kind:?}");
            }
        }
    }
}

/// [2: ASP-011] [2: ASP-012] [2: ASP-012 limit]
#[test]
fn the_buffer_is_entered_in_four_figures() {
    let mut flight = opened();
    let set = |flight: &Flight| flight.deck.setup().airspaces.buffer_ft;
    assert_eq!(set(&flight), 200);
    flight.go_to(Field::Airspace(AirspaceField::Buffer));
    // The ring at the first figure of 0200, and at the second.
    flight.set_up(&[Act::SmallFms(1), Act::LargeFms(1), Act::SmallFms(3)]);
    assert_eq!(set(&flight), 200, "before it is confirmed");
    flight.set_up(&[Act::Enter]);
    assert_eq!(set(&flight), 1_500);
    // What is not confirmed goes with the cursor.
    flight.go_to(Field::Airspace(AirspaceField::Buffer));
    flight.set_up(&[Act::SmallFms(1), Act::PushFms]);
    assert_eq!(set(&flight), 1_500);
    // The softkey for what was set at first asks, and then all is as it was.
    flight.go_to(Field::Airspace(AirspaceField::Alert(
        AirspaceKind::Military,
    )));
    flight.set_up(&[Act::SmallFms(1)]);
    flight.set_up(&[Act::Softkey(DEFAULTS), Act::Enter]);
    assert_eq!(flight.deck.setup().airspaces, AirspaceAlerts::default());
}
