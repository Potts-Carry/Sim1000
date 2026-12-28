// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
extern crate std;

mod copy;
mod underway;

use core::num::NonZeroU8;
use std::boxed::Box;
use std::vec::Vec;

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{
    AltimeterSetting, Display as Report, Engine, Heading, Message, Range, Reading, Volts,
};
use avionics_base::step::{Events, Of};
use avionics_base::time::STEP;

use super::*;
use crate::flight_display::FlightDisplay;
use crate::pages::Group;
use crate::user_points::{Comment, UserPoint};

/// Steps `deck` from the instant after `now`, `count` times, and gives the last instant.
fn go_on(deck: &mut Deck, mut now: Time, count: u16, events: &Events) -> Time {
    let nothing = Readings::NONE;
    for _ in 0..count {
        now = now.after(STEP);
        let handed = HandedOver::new(events.last(), &nothing);
        deck.step(now, handed, &[]).unwrap();
    }
    now
}

fn softkey(slot: u8) -> Hand {
    Hand {
        on: Display::Flight,
        act: Act::Softkey(slot),
    }
}

fn first_label(deck: &Deck) -> &'static str {
    let unit = deck.flight_display().unwrap().unit;
    let [first, ..] = unit.shown().softkeys;
    first.unwrap().label
}

fn steps(deck: &Deck) -> u64 {
    deck.flight_display().unwrap().steps
}

/// What the flight display says of its supply at `now`.
fn supplied(volts: Reading<Volts>, now: Time) -> [Message<Report>; 1] {
    let report = Report {
        supply: volts,
        ..Report::default()
    };
    [Message::measured(now, UnitKind::Display, 1, report)]
}

fn volts(value: f64) -> Reading<Volts> {
    Reading::measured(value, Range::new(0.0, 40.0).unwrap())
}

/// Steps `deck` once more with a press of the second softkey and this supply, and says what it shows.
fn with(deck: &mut Deck, now: &mut Time, supply: Reading<Volts>) -> Option<(&'static str, u64)> {
    *now = now.after(STEP);
    let displays = supplied(supply, *now);
    let readings = Readings {
        displays: &displays,
        ..Readings::NONE
    };
    let handed = HandedOver::new(Events::new().last(), &readings);
    deck.step(*now, handed, &[softkey(2)]).unwrap();
    let running = deck.flight_display();
    running.map(|_| (first_label(deck), steps(deck)))
}

fn copy_of(deck: &Deck) -> Box<Deck> {
    let mut copy = Box::<Deck>::default();
    copy.copy_from(deck);
    copy
}

#[test]
fn a_display_forgets_everything_without_power() {
    let mut deck = Deck::default();
    let mut now = go_on(&mut deck, Time::START, 3, &Events::new());
    // The second softkey opens a level, and there it has no level of its own.
    assert_eq!(with(&mut deck, &mut now, volts(28.0)), Some(("Layout", 4)));
    assert_eq!(with(&mut deck, &mut now, volts(9.0)), Some(("Layout", 5)));
    for low in [8.9, 0.0] {
        assert_eq!(with(&mut deck, &mut now, volts(low)), None, "{low}");
    }
    // It begins anew, and its count goes on.
    now = go_on(&mut deck, now, 1, &Events::new());
    assert_eq!((first_label(&deck), steps(&deck)), ("CAS", 6));
    // Where nobody knows the supply, or what is told is no voltage, the display works.
    for unknown in [Reading::no_data(), volts(f64::NAN)] {
        assert!(with(&mut deck, &mut now, unknown).is_some());
    }
}

#[test]
fn the_supply_of_another_display_is_not_that_of_this_one() {
    let mut deck = Deck::default();
    let now = Time::START.after(STEP);
    let report = Report {
        supply: volts(0.0),
        ..Report::default()
    };
    let displays = [Message::measured(now, UnitKind::Display, 2, report)];
    let readings = Readings {
        displays: &displays,
        ..Readings::NONE
    };
    deck.step(now, HandedOver::new(Events::new().last(), &readings), &[])
        .unwrap();
    assert!(deck.flight_display().is_some());
}

/// [2: SYS-001]
#[test]
fn each_display_has_its_own_supply_and_its_own_hands() {
    let mut deck = Deck::default();
    let now = Time::START.after(STEP);
    let supplies = |[left, right]: [f64; 2]| {
        [(1, left), (2, right)].map(|(number, value)| {
            let report = Report {
                supply: volts(value),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        })
    };
    let hand = Hand {
        on: Display::MultiFunction,
        act: Act::Softkey(3),
    };
    let events = Events::new();
    for (step, supplied) in [[0.0, 28.0], [28.0, 28.0], [28.0, 0.0]]
        .into_iter()
        .enumerate()
    {
        let displays = supplies(supplied);
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let later = now.after(STEP * u32::try_from(step).unwrap());
        // The key is pressed in the first step alone.
        let hands: &[Hand] = if step == 0 { &[hand] } else { &[] };
        deck.step(later, HandedOver::new(events.last(), &readings), hands)
            .unwrap();
        let [left, right] = supplied.map(|volts| volts > 0.0);
        assert_eq!(deck.flight_display().is_some(), left);
        let running = deck.multi_function_display();
        assert_eq!(running.is_some(), right);
        if let Some(running) = running {
            // The third key opens a level there.
            let [first, ..] = running.unit.shown().softkeys;
            assert_eq!(first.unwrap().label, "Traffic");
            assert_eq!(running.steps, step as u64 + 1);
        }
    }
    assert_eq!(first_label(&deck), "CAS");
}

#[test]
fn the_same_flight_comes_out_the_same_and_a_copy_goes_on_alike() {
    let events = Events::new();
    let nothing = Readings::NONE;
    let fly = |deck: &mut Deck, from: Time| {
        let now = go_on(deck, from, 5, &events);
        let handed = HandedOver::new(events.last(), &nothing);
        deck.step(now.after(STEP), handed, &[softkey(4), softkey(6)])
            .unwrap();
        now.after(STEP)
    };
    let (mut one, mut other) = (Deck::default(), Deck::default());
    let now = fly(&mut one, Time::START);
    assert_eq!(fly(&mut other, Time::START), now);
    assert_eq!(one, other);
    let kept = copy_of(&one);
    fly(&mut one, now);
    assert!(one != *kept);
    let mut again = kept;
    fly(&mut again, now);
    assert!(one == *again);
}

#[test]
fn a_step_that_does_not_follow_changes_nothing() {
    let events = Events::new();
    let mut deck = Deck::default();
    let now = go_on(&mut deck, Time::START, 3, &events);
    let before = copy_of(&deck);
    let nothing = Readings::NONE;
    let handed = HandedOver::new(events.last(), &nothing);
    let refused = deck.step(now, handed, &[softkey(2)]);
    assert!(matches!(refused, Err(DeckError::Step(_))));
    assert!(deck == *before);
}

#[test]
fn what_was_measured_before_an_event_is_not_taken() {
    let mut events = Events::new();
    let mut deck = Deck::default();
    let now = go_on(&mut deck, Time::START, 3, &events);
    let old = events.last();
    let event = events.happen(now, Of::Deck, Happening::Rewind);
    deck.hear(&event).unwrap();
    let before = copy_of(&deck);
    let nothing = Readings::NONE;
    let refused = deck.step(now.after(STEP), HandedOver::new(old, &nothing), &[]);
    assert!(matches!(refused, Err(DeckError::HandedOver(_))));
    assert!(deck == *before);
    go_on(&mut deck, now, 1, &events);
    // A clock that was set back is followed.
    let event = events.happen(Time::START, Of::Deck, Happening::ClockSet);
    deck.hear(&event).unwrap();
    go_on(&mut deck, Time::START, 1, &events);
}

#[test]
fn the_age_of_the_engine_goes_on_from_what_it_was() {
    let mut deck = Deck::default();
    deck.set_engine_in_service(Duration::from_secs(3_600));
    let mut events = Events::default();
    let engine = |now| {
        let turns = Engine {
            speed: Reading::measured(700.0, Range::new(0.0, 5_000.0).unwrap()),
            ..Engine::of(NonZeroU8::MIN)
        };
        [Message::measured(now, UnitKind::EngineInterface, 1, turns)]
    };
    let step = |now, events: &Events, deck: &mut Deck| {
        let engines = engine(now);
        let readings = Readings {
            engines: &engines,
            ..Readings::NONE
        };
        deck.step(now, HandedOver::new(events.last(), &readings), &[])
            .unwrap();
        deck.engine_in_service()
    };
    let hour = Duration::from_secs(3_600);
    let first = Time::from_micros(8_000_000);
    assert_eq!(step(first, &events, &mut deck), hour);
    let second = first.after(STEP);
    assert_eq!(step(second, &events, &mut deck), hour + STEP);
    let shown = deck.multi_function_display().unwrap().unit.shown();
    assert_eq!(shown.engine.in_service, hour + STEP);
    // The time by which a clock is set is no time in service.
    let event = events.happen(Time::START, Of::Deck, Happening::ClockSet);
    deck.hear(&event).unwrap();
    let far = Time::from_micros(900_000_000);
    assert_eq!(step(far, &events, &mut deck), hour + STEP);
}

#[test]
fn a_pause_holds_until_the_next_step() {
    let events = Events::new();
    let mut deck = Deck::default();
    let now = go_on(&mut deck, Time::START, 2, &events);
    assert!(!deck.is_paused());
    let shown = |deck: &Deck| -> FlightDisplay { *deck.flight_display().unwrap().unit.shown() };
    let before = shown(&deck);
    deck.pause();
    assert!(deck.is_paused());
    assert_eq!((shown(&deck), steps(&deck)), (before, 2));
    go_on(&mut deck, now, 1, &events);
    assert!(!deck.is_paused());
}

#[test]
fn a_hand_on_the_other_display_does_nothing_here() {
    let hand = Hand {
        on: Display::MultiFunction,
        act: Act::Softkey(2),
    };
    let mut deck = Deck::default();
    let nothing = Readings::NONE;
    let handed = HandedOver::new(Events::new().last(), &nothing);
    deck.step(Time::START.after(STEP), handed, &[hand]).unwrap();
    assert_eq!(first_label(&deck), "CAS");
}

/// [2: SYS-023, SYS-027]
#[test]
fn either_display_sets_the_altimeter_and_the_heading_while_it_has_power() {
    let hundredths = |deck: &Deck| match deck.flight_display().unwrap().unit.shown().altimeter {
        AltimeterSetting::InchesOfMercury { hundredths } => hundredths,
        other => panic!("{other:?}"),
    };
    let acts = [Act::AltimeterSetting(1), Act::SelectedHeading(1)];
    let hands = Display::ALL.map(|on| acts.map(|act| Hand { on, act }));
    let hands = hands.concat();
    let mut deck = Deck::default();
    let events = Events::new();
    let mut now = Time::START;
    for (right, after, heading) in [(28.0, 2_994, 2), (0.0, 2_995, 3)] {
        now = now.after(STEP);
        let report = Report {
            supply: volts(right),
            ..Report::default()
        };
        let displays = [Message::measured(now, UnitKind::Display, 2, report)];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        deck.step(now, HandedOver::new(events.last(), &readings), &hands)
            .unwrap();
        assert_eq!(hundredths(&deck), after);
        let shown = deck.flight_display().unwrap().unit.shown();
        assert_eq!(shown.selected_heading, heading);
    }
}

#[test]
fn either_display_takes_a_finished_heading_and_altitude() {
    for on in Display::ALL {
        let mut deck = Deck::default();
        let mut now = Time::START;
        let mut selected = |act| {
            now = now.after(STEP);
            let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
            deck.step(now, handed, &[Hand { on, act }]).unwrap();
            let shown = deck.flight_display().unwrap().unit.shown();
            (shown.selected_heading, shown.selected_altitude.feet)
        };
        assert_eq!(selected(Act::SelectHeading(217)), (217, None));
        assert_eq!(selected(Act::SelectAltitude(4_321)), (217, Some(4_321)));
        for beyond in [361, u16::MAX] {
            assert_eq!(selected(Act::SelectHeading(beyond)).0, 217, "{beyond}");
        }
        for north in [0, 360] {
            assert_eq!(selected(Act::SelectHeading(1)).0, 1);
            assert_eq!(selected(Act::SelectHeading(north)).0, 360, "{north}");
        }
    }
}

/// [2: SYS-024]
#[test]
fn a_push_on_either_display_takes_the_present_heading() {
    let now = Time::START.after(STEP);
    let heading = Heading {
        magnetic: Reading::measured(143.0, Range::new(0.0, 360.0).unwrap()),
        ..Heading::default()
    };
    let heading = [Message::measured(now, UnitKind::Attitude, 1, heading)];
    let readings = Readings {
        heading: &heading,
        ..Readings::NONE
    };
    for on in Display::ALL {
        let mut deck = Deck::default();
        let act = Act::PushHeading;
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &[Hand { on, act }]).unwrap();
        let shown = deck.flight_display().unwrap().unit.shown();
        assert_eq!(shown.selected_heading, 143, "{on:?}");
    }
}

/// [2: EIS-071]
#[test]
fn the_fuel_that_was_entered_outlives_the_power_of_its_display() {
    let mut deck = Deck::default();
    let events = Events::new();
    let mut now = Time::START;
    let mut with = |deck: &mut Deck, supply: f64, slots: &[u8]| {
        now = now.after(STEP);
        let report = Report {
            supply: volts(supply),
            ..Report::default()
        };
        let displays = [Message::measured(now, UnitKind::Display, 2, report)];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let hands: std::vec::Vec<_> = slots
            .iter()
            .map(|slot| Hand {
                on: Display::MultiFunction,
                act: Act::Softkey(*slot),
            })
            .collect();
        deck.step(now, HandedOver::new(events.last(), &readings), &hands)
            .unwrap();
        deck.multi_function_display().is_some()
    };
    // Engine, System, GAL REM, 53 GAL.
    assert!(with(&mut deck, 28.0, &[1, 3, 8, 6]));
    assert!(!with(&mut deck, 0.0, &[]));
    assert!(with(&mut deck, 28.0, &[]));
    assert_eq!(deck.counted.fuel.remaining(), 53.0);
}

/// After an event the time that a key was held is not known.
#[test]
fn an_event_lets_the_key_go_that_takes_back() {
    for happens in [false, true] {
        let mut events = Events::new();
        let mut deck = Deck::default();
        let mut now = go_on(&mut deck, Time::START, 1, &events);
        let mut work = |deck: &mut Deck, events: &Events, after: Duration, acts: &[Act]| {
            now = now.after(after);
            let on = Display::MultiFunction;
            let hands: Vec<_> = acts.iter().map(|act| Hand { on, act: *act }).collect();
            let nothing = Readings::NONE;
            let handed = HandedOver::new(events.last(), &nothing);
            deck.step(now, handed, &hands).unwrap();
            now
        };
        let at = work(&mut deck, &events, STEP, &[Act::LargeFms(3), Act::Clear]);
        if happens {
            deck.hear(&events.happen(at, Of::Deck, Happening::Rewind))
                .unwrap();
        }
        for _ in 0..(crate::multi_function_unit::HELD.as_micros() / STEP.as_micros()) {
            work(&mut deck, &events, STEP, &[]);
        }
        let shown = deck.multi_function_display().unwrap().unit.shown();
        assert_eq!(shown.group == Group::Map, !happens);
    }
}

/// [2: SYS-049]
#[test]
fn either_display_selects_the_altitude() {
    for on in Display::ALL {
        let mut deck = Deck::default();
        let acts = [Act::LargeAltitude(3), Act::SmallAltitude(-2)];
        let events = Events::new();
        let handed = HandedOver::new(events.last(), &Readings::NONE);
        let now = Time::START.after(STEP);
        deck.step(now, handed, &acts.map(|act| Hand { on, act }))
            .unwrap();
        let shown = deck.flight_display().unwrap().unit.shown();
        assert_eq!(shown.selected_altitude.feet, Some(2_800), "{on:?}");
    }
}

/// [2: WPT-063]
#[test]
fn a_new_deck_gets_the_waypoints_that_are_not_temporary() {
    let mut points = UserPoints::default();
    for (name, is_temporary) in [("A", false), ("B", true)] {
        assert!(points.add(UserPoint {
            ident: Ident::new(name).unwrap(),
            at: LatLon::new(1.0, 2.0),
            comment: Comment::new("HOME").unwrap(),
            is_temporary,
        }));
    }
    let first = points.all()[0];
    // Its name is taken.
    assert!(!points.add(first));
    let mut deck = Deck::default();
    deck.take_user_points(&points);
    assert_eq!(deck.user_points().all(), [first]);
}

/// [2: FPL-202]
#[test]
fn the_plan_is_lost_when_both_displays_are_dark() {
    let mut deck = Deck::default();
    let two_points = &crate::flight_plan::tests::two_points;
    deck.counted.plan.change(two_points).unwrap();
    let mut now = Time::START;
    let legs = |deck: &Deck| deck.navigation().plan().legs().len();
    let mut supply = |deck: &mut Deck, [flight, multi_function]: [f64; 2]| {
        now = now.after(STEP);
        let one = |number, value| {
            let report = Report {
                supply: volts(value),
                ..Report::default()
            };
            Message::measured(now, UnitKind::Display, number, report)
        };
        let displays = [one(1, flight), one(2, multi_function)];
        let readings = Readings {
            displays: &displays,
            ..Readings::NONE
        };
        let handed = HandedOver::new(Events::new().last(), &readings);
        deck.step(now, handed, &[]).unwrap();
    };
    for one_is_dark in [[24.0, 24.0], [0.0, 24.0], [24.0, 0.0]] {
        supply(&mut deck, one_is_dark);
        assert_eq!(legs(&deck), 4, "{one_is_dark:?}");
    }
    supply(&mut deck, [0.0, 0.0]);
    assert_eq!(legs(&deck), 0);
}
