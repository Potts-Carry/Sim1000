// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Reading;
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::flight_display::{FlightDisplay, Outside, OverGround};

use super::*;
use crate::seen::{Seen, crossed, instrument, is, texts};

fn told(ground_speed: Reading<Knots>, true_airspeed: Reading<Knots>) -> Vec<Seen> {
    let display = FlightDisplay {
        over_ground: OverGround {
            speed: Placed::Measured(ground_speed),
            ..OverGround::default()
        },
        outside: Outside {
            true_airspeed,
            ..Outside::default()
        },
        ..FlightDisplay::default()
    };
    instrument(&display, 10)
}

fn words(seen: &[Seen]) -> Vec<String> {
    let texts = texts(seen, WHITE).into_iter();
    texts.map(|(text, _)| text).collect()
}

fn is_crossed(seen: &[Seen], field: Rect) -> bool {
    crossed(seen, [field.x, field.y], [field.right(), field.bottom()])
}

/// [2: PFD-016, PFD-228] [2: SYS-093 failure]
#[test]
fn each_speed_has_its_box_which_is_crossed_out_without_it() {
    let lost = Reading::no_data;
    let seen = told(is(137.4), is(138.6));
    assert_eq!(words(&seen), ["GS", "KT", "137", "TAS", "KT", "139"]);
    assert!(!is_crossed(&seen, GROUND) && !is_crossed(&seen, TRUE));
    let seen = told(is(0.0), lost());
    assert_eq!(words(&seen), ["GS", "KT", "0"]);
    assert!(!is_crossed(&seen, GROUND) && is_crossed(&seen, TRUE));
    for ground in [lost(), is(1_000.0)] {
        let seen = told(ground, is(120.0));
        assert_eq!(words(&seen), ["TAS", "KT", "120"]);
        assert!(is_crossed(&seen, GROUND) && !is_crossed(&seen, TRUE));
    }
}
