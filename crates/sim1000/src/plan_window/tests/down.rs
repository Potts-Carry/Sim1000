// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The question whether to go down at once.

use sim1000_avionics::altitude_entry::CrossingAltitude;
use sim1000_avionics::leg_name::{LegEnd, LegName};

use super::*;

/// [2: VNV-093]
#[test]
fn the_crew_is_asked_before_it_goes_down_at_once() {
    let to = LegName {
        end: LegEnd::Point(Ident::new("SAMPL").unwrap()),
        ..LegName::default()
    };
    for (altitude, words) in [
        (CrossingAltitude::Feet(10_500.0), "10500FT at SAMPL?"),
        (CrossingAltitude::Level(180), "FL180 at SAMPL?"),
    ] {
        for (is_yes, lit) in [(true, "OK"), (false, "Cancel")] {
            let what = PlanQuestion::Down(to, altitude);
            for seen in both(PlanWindow::Question { what, is_yes }) {
                let white = all(&seen, WHITE);
                let first = "Activate vertical Direct-to to:";
                assert!(
                    [first, words]
                        .iter()
                        .all(|word| white.contains(&(*word).to_owned()))
                );
                assert_eq!(all(&seen, BLACK), [lit]);
            }
        }
    }
}
