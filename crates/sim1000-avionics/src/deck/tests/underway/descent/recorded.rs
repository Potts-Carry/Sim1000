// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the record of the flight has of the way down along the plan.

use std::string::ToString;

use super::*;
use crate::flight_log::Head;

impl Flight {
    /// The vertical deviation in the line at the end of the next second, so many miles before ONE at this altitude.
    fn recorded(&mut self, nm: f64, feet: f64) -> String {
        self.at = Some(LatLon::new(1.0, 0.0).moved(180.0, nm));
        self.says.altitude_ft = Some(feet);
        let mut written = None;
        for _ in 0..=50 {
            self.now = self.now.after(STEP);
            let (now, deck, last) = (self.now, &mut self.deck, self.events.last());
            let lent = Lent {
                has_card: true,
                ..Lent::default()
            };
            let line = self.says.hand(self.at, now, |readings| {
                let handed = HandedOver::new(last, readings);
                deck.step_with(now, handed, &[], &EmptyNavDb, lent).unwrap();
                let logged = deck.log(readings, &EmptyNavDb, 0.0)?;
                Some(logged.line.to_string())
            });
            written = line.or(written);
        }
        let head = Head.to_string();
        let is_it = |column: &str| column.starts_with("VDI/GP/GS");
        let place = head.split(',').position(is_it).unwrap();
        written.unwrap().split(',').nth(place).unwrap().to_owned()
    }
}

/// Half way down the path is at 4,000 feet, and the full scale is a thousand.
///
/// [2: ADD-245 normal] [2: ADD-320 limit]
#[test]
fn the_record_has_how_far_the_path_lies_above_the_aircraft() {
    const HALF_WAY_NM: f64 = TOP_NM / 2.0;
    // Well before the descent there is no path.
    assert_eq!(down().recorded(TOP_NM + 5.0, 5_000.0), "");
    for (feet, above) in [(4_000.0, 0.0), (3_600.0, 0.4), (4_300.0, -0.3)] {
        let told: f64 = on_the_way_down()
            .recorded(HALF_WAY_NM, feet)
            .parse()
            .unwrap();
        assert!((told - above).abs() < 0.002, "{feet}: {told}");
    }
    // A mile behind the top it is at 4,735 feet. An aircraft below it is shown it from a minute before they meet, and so
    // far below only a fast one is that near.
    for (feet, ground_kt, stop) in [(3_500.0, 600.0, "1.000"), (5_900.0, 120.0, "-1.000")] {
        let mut flight = on_the_way_down();
        flight.says.ground_kt = Some(ground_kt);
        assert_eq!(flight.recorded(TOP_NM - 1.0, feet), stop, "{feet}");
        let line = flight.told().path.unwrap().line.unwrap();
        assert!(line.above.abs() > 1.1, "{line:?}");
    }
}
