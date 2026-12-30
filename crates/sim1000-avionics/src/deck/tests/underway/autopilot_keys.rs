// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The keys for the autopilot on a deck to which none is bound.

use super::*;
use crate::autopilot::AutopilotKey;

/// Whatever the crew has open on a display stays as it is.
#[test]
fn the_keys_for_an_autopilot_change_nothing_on_a_deck_without_one() {
    let open: [&[Act]; 5] = [
        &[],
        &[Act::Menu],
        &[Act::DirectTo, Act::SmallFms(1)],
        &[Act::FlightPlan],
        &[Act::Procedures],
    ];
    for on in Display::ALL {
        for acts in open {
            let mut flights = [(); 2].map(|()| Flight::new(&[&two_points]));
            let [pressed, left_alone] = &mut flights;
            for flight in [&mut *pressed, &mut *left_alone] {
                flight.step();
                for act in acts {
                    flight.work_on(on, &[*act]);
                }
            }
            for key in AutopilotKey::ALL {
                pressed.work_on(on, &[Act::Autopilot(key)]);
                left_alone.step();
                assert!(pressed.deck == left_alone.deck, "{key:?} {on:?} {acts:?}");
            }
        }
    }
}
