// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What there is once in the deck is told, asked and entered once, however many displays show the flight
//! instruments and whichever of them fails meanwhile.

use avionics_base::navdata::NavDbError;

use super::change::{Cause, FOR_LEFT, FOR_RIGHT};
use super::facility::{OTHER, TOWER, with};
use super::*;
use crate::arrival::Arrival;
use crate::faults::Faults;
use crate::messages::Came;
use crate::nearest::tests::Mood;
use crate::setup::{ArrivalAlert, Setup};
use crate::transponder::Pair;

const ALERTS: Act = Act::Softkey(12);
const FAULT: &str = "COM1 SERVICE";
/// Longer than anything waits here for a hand.
const LONG: Duration = Duration::from_secs(11);

fn causes() -> impl Iterator<Item = Cause> {
    FOR_LEFT.into_iter().chain(FOR_RIGHT)
}

impl Cockpit {
    /// Something of each display that shows the flight instruments, from the left.
    fn each<T>(&self, of: impl Fn(&FlightDisplay) -> T) -> Vec<T> {
        let shown = Display::ALL
            .iter()
            .filter_map(|which| self.instruments(*which));
        shown.map(of).collect()
    }

    /// Whether their softkeys call the crew to the messages. Both always say the same.
    fn calls(&self) -> bool {
        let calls = self.each(|shown| shown.softkeys[11].unwrap().label == "Message");
        assert!(calls.iter().all(|it| *it == calls[0]), "{calls:?}");
        calls[0]
    }

    /// The crew reads the messages on the display that is the last to show the instruments, and closes the window
    /// again. How many of them are that of the fault, and how many that of the arrival.
    fn reads(&mut self) -> [usize; 2] {
        let mut shows = Display::ALL.into_iter().rev();
        let on = shows
            .find(|which| self.instruments(*which).is_some())
            .unwrap();
        self.act_on(on, &[ALERTS]);
        let window = self.instruments(on).unwrap().alerts().unwrap();
        let count = |is_it: fn(&Came) -> bool| window.all().filter(is_it).count();
        let told = [
            count(|came| matches!(came, Came::Fault(fault) if fault.head == FAULT)),
            count(|came| matches!(came, Came::System(message) if message.waypoint.is_some())),
        ];
        self.act_on(on, &[ALERTS]);
        told
    }

    /// The digits in the box of the transponder of this display, and those on which the cursor is.
    pub(super) fn code(&self, on: Display) -> ([Option<u8>; 4], Option<Pair>) {
        let shown = self.instruments(on).unwrap().transponder.unwrap();
        (shown.code, shown.cursor)
    }
}

/// The message waits for the crew on whichever display has the instruments, and read on one it is read for both.
///
/// [2: ANN-352 failure]
#[test]
fn a_fault_that_a_unit_reports_calls_the_crew_once_whatever_display_fails() {
    let reported = Faults::of(|fault| fault.head == FAULT);
    for cause in causes() {
        let mut cockpit = Cockpit::with_selections();
        assert!(!cockpit.calls());
        cockpit.flight.deck.take_faults(reported);
        cockpit.go(&[]);
        assert!(cockpit.calls());
        // A message has no chime, with one display or with both.
        let is_quiet = |cockpit: &Cockpit| cockpit.flight.deck.sounds().chime.is_none();
        assert!(is_quiet(&cockpit));
        cockpit.begin(cause);
        assert!(cockpit.calls() && is_quiet(&cockpit), "{cause:?}");
        assert_eq!(cockpit.reads(), [1, 0], "{cause:?}");
        assert!(!cockpit.calls(), "{cause:?}");
        // It is no news to the display that comes back, nor to the one that takes over the next time.
        cockpit.end(cause);
        assert!(!cockpit.calls(), "{cause:?}");
        cockpit.begin(cause);
        assert!(!cockpit.calls(), "{cause:?}");
        // The fault goes and comes again during the mode.
        for faults in [Faults::NONE, reported] {
            cockpit.flight.deck.take_faults(faults);
            cockpit.go(&[]);
        }
        cockpit.end(cause);
        assert!(cockpit.calls(), "{cause:?}");
        assert_eq!(cockpit.reads(), [1, 0], "{cause:?}");
    }
}

/// The end of the flight is 240 miles from the equator, and the crew hears of it 99.9 miles before.
///
/// [2: FPL-229 failure]
#[test]
fn the_end_of_the_flight_is_told_once_whatever_display_fails() {
    for (cause, is_before) in causes().flat_map(|cause| [(cause, true), (cause, false)]) {
        let mut cockpit = Cockpit::with_selections();
        let arrival = ArrivalAlert {
            is_on: true,
            tenths_nm: 999,
        };
        let deck = &mut cockpit.flight.deck;
        deck.take_setup(Setup {
            arrival,
            ..*deck.setup()
        });
        cockpit.flight.activate(3);
        cockpit.go(&[]);
        assert!(!cockpit.calls());
        let says = |cockpit: &Cockpit, what: Option<Arrival>| {
            let all = cockpit.each(|shown| shown.navigation.arrival);
            assert!(all.iter().all(|it| *it == what), "{cause:?}: {all:?}");
        };
        if is_before {
            cockpit.begin(cause);
        }
        cockpit.flight.at = Some(LatLon::new(140.5 / 60.0, 0.0));
        cockpit.go(&[]);
        cockpit.skip(Duration::from_secs(4));
        says(&cockpit, Some(Arrival::Reached));
        if !is_before {
            cockpit.begin(cause);
        }
        says(&cockpit, Some(Arrival::Reached));
        assert!(cockpit.calls(), "{cause:?}");
        assert_eq!(cockpit.reads(), [0, 1], "{cause:?}");
        // The ten seconds do not begin anew with another display.
        cockpit.skip(Duration::from_secs(6));
        says(&cockpit, None);
        cockpit.end(cause);
        says(&cockpit, None);
        assert!(!cockpit.calls(), "{cause:?}");
        cockpit.begin(cause);
        says(&cockpit, None);
        assert!(!cockpit.calls(), "{cause:?}");
    }
}

/// A radio is lost with the display of its number, and with it the name of who answers there: no name stands beside
/// a frequency that is not known. The other one keeps its name, and nobody asks for it again.
///
/// [2: CNS-202 failure]
#[test]
fn who_answers_is_asked_once_and_named_as_long_as_the_radio_is_heard() {
    for (cause, transmits) in causes().flat_map(|cause| [(cause, 1), (cause, 2)]) {
        let mut cockpit = Cockpit::with_selections();
        let services = [("Tower", TOWER), ("Ground", OTHER)];
        cockpit.database.fields = Vec::from([with("KCCC", 20.0, &services)]);
        let names = |cockpit: &Cockpit, name: Option<&str>| {
            let all = cockpit.each(|shown| shown.heard.facility.map(|its| its.airport));
            let is_so = |its: &Option<Ident>| its.as_deref() == name;
            assert!(
                all.iter().all(is_so),
                "{cause:?}, radio {transmits}: {all:?}"
            );
        };
        cockpit.talks_on = Some((transmits, TOWER));
        cockpit.go(&[]);
        names(&cockpit, Some("KCCC"));
        assert_eq!(cockpit.database.asked.get(), 1);
        cockpit.begin(cause);
        let is_lost = matches!(cause, Cause::Fails(which, _) if which.number() == transmits);
        names(&cockpit, (!is_lost).then_some("KCCC"));
        cockpit.wait(Duration::from_secs(1));
        assert_eq!(cockpit.database.asked.get(), 1, "{cause:?}");
        // Another frequency is asked for once, with the instruments on both displays too.
        cockpit.talks_on = Some((transmits, OTHER));
        cockpit.wait(Duration::from_secs(1));
        names(&cockpit, (!is_lost).then_some("KCCC"));
        let asked = if is_lost { 1 } else { 2 };
        assert_eq!(cockpit.database.asked.get(), asked, "{cause:?}");
        cockpit.end(cause);
        names(&cockpit, Some("KCCC"));
        assert_eq!(cockpit.database.asked.get(), 2, "{cause:?}");
    }
}

/// While the database cannot be read it is asked once a second, not once for each display.
///
/// [2: CNS-202 invalid]
#[test]
fn a_database_that_cannot_be_read_is_asked_once_a_second_for_both_displays() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    let unreadable = Mood::Fails(NavDbError::Unreadable);
    cockpit.database.mood.set(unreadable);
    cockpit.talks_on = Some((1, TOWER));
    cockpit.go(&[]);
    cockpit.wait(Duration::from_secs(3));
    assert_eq!(cockpit.database.asked.get(), 4);
}

/// Each code as far as the crew has entered it with the softkeys or with the knob: half of it, and all of it before
/// it takes effect.
const CODES: [&[Act]; 4] = [
    &[Act::Softkey(3), Act::Softkey(4)],
    &[
        Act::Softkey(3),
        Act::Softkey(4),
        Act::Softkey(5),
        Act::Softkey(6),
    ],
    &[Act::SmallFms(9)],
    &[Act::SmallFms(9), Act::LargeFms(1), Act::SmallFms(1)],
];
/// The keys that lead to the digits.
const TO_THE_DIGITS: [Act; 2] = [Act::Softkey(8), Act::Softkey(8)];
pub(super) const HAS: ([Option<u8>; 4], Option<Pair>) =
    ([Some(1), Some(2), Some(0), Some(0)], None);

/// The crew no longer sees what it has entered, on either display, so that is never asked for.
#[test]
fn a_code_that_is_begun_on_a_display_that_gives_way_never_takes_effect() {
    for (fails, code) in [NoPower, Stopped]
        .into_iter()
        .flat_map(|state| CODES.map(|code| (state, code)))
    {
        let mut cockpit = Cockpit::new();
        let enter = |cockpit: &mut Cockpit, on| {
            cockpit.act_on(on, &TO_THE_DIGITS);
            cockpit.act_on(on, code);
            assert_ne!(cockpit.code(on), HAS, "{on:?} {code:?}");
        };
        enter(&mut cockpit, LEFT);
        cockpit.with([fails, Works]);
        assert_eq!(cockpit.code(RIGHT), HAS, "{code:?}");
        // The knob of this display does not go on with it either.
        cockpit.act_on(RIGHT, &[Act::Enter]);
        cockpit.skip(LONG);
        cockpit.with([Works; 2]);
        assert_eq!(cockpit.code(LEFT), HAS, "{code:?}");
        cockpit.skip(LONG);
        // Begun on the one that has taken over, it goes with its instruments.
        for _ in 0..2 {
            cockpit.with([fails, Works]);
            assert_eq!(cockpit.code(RIGHT), HAS, "{code:?}");
            enter(&mut cockpit, RIGHT);
            cockpit.with([Works; 2]);
            assert_eq!(cockpit.code(LEFT), HAS, "{code:?}");
            cockpit.skip(LONG);
        }
        assert_eq!(cockpit.codes, [], "{code:?}");
    }
}

/// On the display that goes on, a code is completed as without the change, and asked for once.
#[test]
fn a_code_that_is_begun_on_the_display_that_stays_is_completed_there() {
    for cause in FOR_LEFT {
        for (code, rest, asked) in [
            (CODES[0], &[Act::Softkey(5), Act::Softkey(6)][..], 0o2345),
            (CODES[2], &[Act::LargeFms(1), Act::Enter][..], 0o2300),
        ] {
            let mut cockpit = Cockpit::new();
            cockpit.act_on(LEFT, &TO_THE_DIGITS);
            cockpit.act_on(LEFT, code);
            let before = cockpit.code(LEFT);
            cockpit.begin(cause);
            assert_eq!(cockpit.code(LEFT), before, "{cause:?}");
            cockpit.act_on(LEFT, rest);
            cockpit.skip(LONG);
            let codes: Vec<_> = cockpit.codes.iter().map(|code| code.digits()).collect();
            let digits = [9, 6, 3, 0].map(|bits| u8::try_from((asked >> bits) & 0o7).unwrap());
            assert_eq!(codes, [digits], "{cause:?}");
        }
    }
}

/// With both displays in reversion each has an entry of its own, and neither completes the other.
#[test]
fn two_codes_at_once_stay_apart() {
    let mut cockpit = Cockpit::new();
    cockpit.press();
    for on in Display::ALL {
        cockpit.act_on(on, &TO_THE_DIGITS);
    }
    cockpit.act_on(LEFT, CODES[2]);
    let by_knob = ([Some(2), Some(3), None, None], Some(Pair::First));
    assert_eq!((cockpit.code(LEFT), cockpit.code(RIGHT)), (by_knob, HAS));
    cockpit.act_on(RIGHT, CODES[0]);
    let by_softkeys = ([Some(2), Some(3), None, None], None);
    assert_eq!(cockpit.code(LEFT), by_knob);
    assert_eq!(cockpit.code(RIGHT), by_softkeys);
    cockpit.act_on(LEFT, &[Act::LargeFms(1), Act::Enter]);
    assert_eq!(cockpit.codes, [Code::from_digits([2, 3, 0, 0]).unwrap()]);
    assert_eq!(cockpit.code(RIGHT), by_softkeys);
    cockpit.act_on(RIGHT, &[Act::Clear]);
    cockpit.skip(LONG);
    assert_eq!(cockpit.codes.len(), 1);
}
