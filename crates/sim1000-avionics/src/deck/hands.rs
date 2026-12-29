// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the two displays: which of them each one reaches.

use super::{DeckError, Given, Hand};
use crate::engine_strip::Counted;
use crate::instruments::is_dial;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::navigation_source::Source;
use crate::softkeys::Display;
use crate::stored_plans::StoredPlans;
use crate::tuning::Tuning;
use crate::unit::{self, Act, FlightUnit};

/// Runs `hands` in slice order against whichever displays have power.
pub(super) fn dispatch(
    tuning: &mut Tuning,
    counted: &mut Counted,
    hands: &[Hand],
    given: Given<'_>,
    mut stored: Option<&mut StoredPlans>,
    left: &mut Option<(&mut FlightUnit, unit::FlightStep)>,
    right: &mut Option<(&mut MultiFunctionUnit, Result<(), DeckError>)>,
) {
    for hand in hands {
        let works = match hand.on {
            _ if is_dial(hand.act) => left.is_some() || right.is_some(),
            Display::Flight => left.is_some(),
            Display::MultiFunction => right.is_some(),
        };
        if !works {
            continue;
        }
        if let Act::Radios(does) = hand.act {
            tuning.work(hand.on, does, given.now);
            continue;
        }
        // The radio that is the source hears the station before while it goes to another one.
        let goes_away =
            |source| matches!(source, Source::Radio(which) if tuning.goes_to(which).is_some());
        if hand.act == Act::PushCourse && goes_away(counted.instruments.source()) {
            continue;
        }
        if counted.select(hand.act, given) {
            continue;
        }
        match hand.on {
            Display::Flight => {
                if let Some((unit, step)) = left {
                    unit.work_one(hand.act, given, counted, step);
                    unit.store_plan(counted, stored.as_deref_mut());
                    tuning.go_by(counted.instruments.source());
                    if let Some(khz) = unit.take_frequency() {
                        tuning.load_standby(khz, given.now);
                    }
                }
            }
            Display::MultiFunction => {
                if let Some((unit, went)) = right {
                    let lent = stored.as_deref_mut();
                    *went = went.and(unit.work_one(hand.act, given, counted, lent));
                    if let Some((window, place)) = unit.take_loaded() {
                        tuning.load(window, place, given.now);
                    }
                }
            }
        }
    }
}
