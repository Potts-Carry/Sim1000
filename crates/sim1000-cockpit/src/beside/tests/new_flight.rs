// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use sim1000_avionics::flight_display::FlightDisplay;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;

use super::*;

/// From the page that comes first to the one with the timers, where something is entered and not
/// confirmed. Every key and knob does something there.
const TO_THE_TIMERS: [&[Hand]; 2] = [
    &[right(Act::LargeFms(3)), right(Act::SmallFms(1))],
    &[right(Act::PushFms), right(Act::SmallFms(1))],
];

/// To the first radio as the source of the navigation, whose course the knob turns.
const TO_THE_RADIO: [&[Hand]; 1] = [&[left(Act::Softkey(6))]];

const fn left(act: Act) -> Hand {
    let on = Display::Flight;
    Hand { on, act }
}

const fn right(act: Act) -> Hand {
    let on = Display::MultiFunction;
    Hand { on, act }
}

/// What the displays show after `hand` waited for a step, and the clock was set before that step or not.
fn shown(
    before: &[&[Hand]],
    hand: Option<Hand>,
    is_set: bool,
) -> (FlightDisplay, MultiFunctionDisplay) {
    let (mut beside, _) = flying();
    for hands in before {
        for hand in *hands {
            beside.take(*hand);
        }
        miss(&mut beside, Duration::from_secs(5));
    }
    if let Some(hand) = hand {
        beside.take(hand);
    }
    if is_set {
        set(&mut beside, 0);
    }
    miss(&mut beside, Duration::from_millis(20));
    let left = *beside.left().unwrap().unit.shown();
    (left, *beside.right().unwrap().unit.shown())
}

/// Those of the `hands` that change what is shown.
fn counting(before: &[&[Hand]], hands: &[Hand], is_set: bool) -> Vec<Hand> {
    let without = shown(before, None, is_set);
    let counts = |hand: &Hand| shown(before, Some(*hand), is_set) != without;
    hands.iter().copied().filter(counts).collect()
}

/// A softkey, a knob or a key of the flight before does nothing in this one.
#[test]
fn a_hand_that_waits_does_not_reach_into_another_flight() {
    let on_both = [
        (Display::Flight, Act::Softkey(2)),
        (Display::Flight, Act::AltimeterSetting(1)),
        (Display::Flight, Act::SelectedHeading(1)),
        (Display::Flight, Act::PushHeading),
        (Display::Flight, Act::LargeAltitude(1)),
        (Display::Flight, Act::SmallAltitude(1)),
        (Display::MultiFunction, Act::Softkey(1)),
    ];
    let on_the_right = [
        Act::LargeFms(1),
        Act::SmallFms(-1),
        Act::PushFms,
        Act::Menu,
        Act::Enter,
        Act::Clear,
    ];
    let on_both = on_both.map(|(on, act)| Hand { on, act });
    let on_the_right = on_the_right.map(right);
    // A push selects the course to a station, and nothing here says that one is heard.
    let course = [left(Act::SelectedCourse(1))];
    let tries: [(&[&[Hand]], &[Hand]); 3] = [
        (&[], &on_both),
        (&TO_THE_TIMERS, &on_the_right),
        (&TO_THE_RADIO, &course),
    ];
    for (before, hands) in tries {
        assert_eq!(counting(before, hands, false), hands, "each does something");
        assert_eq!(counting(before, hands, true), [], "and nothing afterwards");
    }
}

/// Without it no leg of a flight plan would have a course.
#[test]
fn the_deck_knows_the_magnetic_variation() {
    let seattle = LatLon::new(47.6, -122.3);
    let east = (Beside::<Seen>::new().deck.variation().0)(seattle).unwrap();
    assert!((14.0..17.0).contains(&east), "{east}");
}
