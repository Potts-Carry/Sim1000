// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the two displays: which of them each one reaches.

use avionics_base::readings::PressureUnit;

use super::{Deck, DeckError, Given, Hand};
use crate::engine_strip::Counted;
use crate::multi_function_unit::MultiFunctionUnit;
use crate::navigation_source::Source;
use crate::softkeys::Display;
use crate::stored_plans::StoredPlans;
use crate::tuning::Tuning;
use crate::unit::{self, Act, FlightUnit};
/// Either display sets the one altimeter and selects the one heading, altitude and course, for which the
/// unit of the flight display works. While that is dark the deck sets the altimeter itself.
const fn is_shared_on_flight(act: Act) -> bool {
    matches!(
        act,
        Act::AltimeterSetting(_)
            | Act::SelectAltimeter(_)
            | Act::SelectedCourse(_)
            | Act::SelectCourse { .. }
            | Act::PushCourse
            | Act::SelectedHeading(_)
            | Act::PushHeading
            | Act::SelectHeading(_)
            | Act::LargeAltitude(_)
            | Act::SmallAltitude(_)
            | Act::SelectAltitude(_)
    )
}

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
        let to_flight = hand.on == Display::Flight
            || (hand.on == Display::MultiFunction && is_shared_on_flight(hand.act));
        // The radio that is the source hears the station before while it goes to another one.
        let goes_away =
            |source| matches!(source, Source::Radio(which) if tuning.goes_to(which).is_some());
        let is_in_vain =
            |unit: &FlightUnit| matches!(hand.act, Act::PushCourse) && goes_away(unit.source());
        if to_flight
            && let Some((unit, step)) = left.as_mut()
            && !is_in_vain(unit)
        {
            unit.work_one(hand.act, given, counted, step);
            unit.store_plan(counted, stored.as_deref_mut());
            tuning.go_by(unit.source());
            if let Some(khz) = unit.take_frequency() {
                tuning.load_standby(khz, given.now);
            }
        }
        if hand.on == Display::MultiFunction
            && let Some((unit, went)) = right.as_mut()
        {
            *went = went.and(unit.work_one(hand.act, given, counted, stored.as_deref_mut()));
            if let Some((window, place)) = unit.take_loaded() {
                tuning.load(window, place, given.now);
            }
        }
    }
}

impl Deck {
    /// Does what `hands` do at the altimeter while the flight display is dark and the other one has power,
    /// whose knob sets it too: 02177-03b#s1-2-pfd-mfd-controls. A finished setting stands for a knob of the
    /// simulator, which is on neither bezel. A click is a hundredth of an inch, as on a flight display that
    /// begins. Basis: assumed for the click.
    pub(super) fn set_altimeter(&mut self, hands: &[Hand]) {
        for hand in hands {
            let is_finished = matches!(hand.act, Act::SelectAltimeter(_));
            if hand.on == Display::MultiFunction || is_finished {
                let qfe = &mut self.counted.setup.qfe;
                self.altimeter.work(hand.act, PressureUnit::Inches, qfe);
            }
        }
    }
}
