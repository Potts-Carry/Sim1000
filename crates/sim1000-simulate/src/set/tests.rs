// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::{AltimeterSetting, Unit, UnitKind};
use avionics_base::time::STEP;
use avionics_base::transponder::{Code, Mode, Squawk};
use avionics_simulate::NoTransponder;
use sim_avionics_bay::{AirData, InstalledAvionics, PanelKey};
use sim1000_avionics::setup::TemperatureUnit;
use sim1000_avionics::user_points::{Comment, Reference, UserPoint};
use sim1000_cockpit::Folders;

use super::*;
use crate::sensed::tests::{AIR, LIES, fly as step_at, fly_over, run_engine, shown, transponder};

mod autopilot;
mod host_wiring;
mod receivers;
mod stack;
mod stored_plans;

/// Takes `steps` steps of a level flight in which the pressure falls.
pub(crate) fn fly(set: &mut Set, steps: u32) {
    for _ in 0..steps {
        let millis = set.now.after(STEP).micros() / 1_000;
        let air = AirData {
            static_pa: Some(90_000.0 - 0.005 * millis as f64),
            ..AIR
        };
        step_at(set, millis, Some(LIES), Some(air));
    }
}

fn steps(set: &Set) -> u64 {
    set.deck().flight_display().unwrap().steps
}

#[test]
fn a_set_goes_by_the_clock_of_the_simulator() {
    let mut set = Set::switched_on(Rc::default());
    for millis in [3_600_000, 3_600_020] {
        step_at(&mut set, millis, Some(LIES), Some(AIR));
        assert_eq!(set.now, Time::from_micros(millis * 1_000));
    }
    assert_eq!(steps(&set), 2);
    assert_eq!(set.heard, Events::new().last());
}

#[test]
fn a_copy_goes_on_exactly_as_the_set_does() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    set.press(PanelKey::BaroUp);
    let mut copy = set.clone();
    fly(&mut set, 2);
    fly(&mut copy, 2);
    assert_eq!(shown(&set), shown(&copy));
    assert_eq!((steps(&set), set.now), (steps(&copy), copy.now));
}

#[test]
fn a_flight_that_is_taken_back_goes_on_and_is_heard_of_once() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    let kept = set.clone();
    set.press(PanelKey::BaroUp);
    fly(&mut set, 1);
    let first = set.heard;
    assert_eq!(first, kept.heard, "a copy alone is no rewind");
    let mut last = first;
    for _ in 0..2 {
        let mut back = kept.clone();
        fly(&mut back, 1);
        assert!(back.heard > last);
        last = back.heard;
        assert_eq!(back.clone().heard, last);
        fly(&mut back, 4);
        assert_eq!(back.heard, last);
        assert_eq!(steps(&back), 8, "no step is refused");
        assert!(shown(&back).altitude.valid().is_some());
        assert_ne!(shown(&back).altimeter, shown(&set).altimeter);
    }
}

/// The simulator asks of a copy that it goes on exactly as the set did, so a key that was pressed before the
/// copy was made counts in it too, once.
#[test]
fn a_key_that_waits_counts_once_in_each_flight_from_there() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    set.press(PanelKey::BaroUp);
    let kept = set.clone();
    fly(&mut set, 5);
    let hundredths = 2_993;
    let once = AltimeterSetting::InchesOfMercury { hundredths };
    assert_eq!(shown(&set).altimeter, once);
    for _ in 0..2 {
        let mut back = kept.clone();
        fly(&mut back, 5);
        assert!(back.heard > kept.heard, "it was taken back");
        assert_eq!(shown(&back).altimeter, once);
    }
}

#[test]
fn a_step_that_does_not_follow_is_no_step() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 3);
    let before = shown(&set);
    step_at(&mut set, 60, None, None);
    assert_eq!((steps(&set), shown(&set)), (3, before));
}

#[test]
fn more_hands_than_there_can_be_are_lost() {
    let mut set = Set::switched_on(Rc::default());
    for _ in 0..(MOST_HANDS + 50) {
        set.work(Act::Softkey(1));
    }
    assert_eq!(set.hands.len(), MOST_HANDS);
}

#[test]
fn over_64_baro_clicks_and_trailing_release_are_preserved() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    for _ in 0..100 {
        set.press(PanelKey::BaroUp);
    }
    assert_eq!(set.waiting().len(), 1);
    fly(&mut set, 1);
    let setting = shown(&set).altimeter;
    assert_eq!(
        setting,
        AltimeterSetting::InchesOfMercury { hundredths: 3_092 }
    );

    // Opposite-sign turns do not coalesce into a zero-click act.
    set.work(Act::AltimeterSetting(1));
    set.work(Act::AltimeterSetting(-1));
    assert_eq!(set.waiting().len(), 2);
    fly(&mut set, 1);

    // Turns exceeding i8 split across consecutive entries without dropping clicks.
    for _ in 0..150 {
        set.press(PanelKey::BaroUp);
    }
    assert_eq!(
        set.waiting(),
        &[
            Hand {
                on: Display::Flight,
                act: Act::AltimeterSetting(127),
            },
            Hand {
                on: Display::Flight,
                act: Act::AltimeterSetting(23),
            },
        ]
    );
    fly(&mut set, 1);

    // Altitude knob turns stay uncoalesced because clamping happens per call.
    set.work(Act::SmallAltitude(1));
    set.work(Act::SmallAltitude(1));
    assert_eq!(set.waiting().len(), 2);
    fly(&mut set, 1);

    // Trailing release acts keep headroom after a full burst of non-coalesceable hands.
    for _ in 0..(MOST_HANDS + 10) {
        set.work(Act::Softkey(1));
    }
    let com_release = Act::Radios(tuning::Hand::Release(tuning::Kind::Com));
    set.work(Act::ClearReleased);
    set.work(com_release);
    assert_eq!(set.waiting().len(), MOST_HANDS + 2);
    let tail = &set.waiting()[MOST_HANDS..];
    assert_eq!(
        tail,
        &[
            Hand {
                on: Display::Flight,
                act: Act::ClearReleased,
            },
            Hand {
                on: Display::Flight,
                act: com_release,
            },
        ]
    );
}

/// Time that is taken back has not aged the engine.
#[test]
fn the_engine_ages_with_the_flight_that_goes_on() {
    let hour = Duration::from_secs(3_600);
    let shared = Rc::new(Lasting::default());
    shared.in_service.set(hour);
    let mut set = Set::switched_on(Rc::clone(&shared));
    let run = |set: &mut Set, steps: std::ops::Range<u64>| {
        for step in steps {
            run_engine(set, step * 20, 2_300.0);
        }
        shared.in_service.get().checked_sub(hour).unwrap()
    };
    assert_eq!(run(&mut set, 1..4), Duration::from_millis(40));
    let mut kept = set.clone();
    assert_eq!(run(&mut set, 4..9), Duration::from_millis(140));
    assert_eq!(run(&mut kept, 4..6), Duration::from_millis(80));
}

/// The simulator makes a new set when the avionics get their power again. The next start of the program has a maker of
/// its own, with nothing kept.
///
/// [2: SYS-465]
#[test]
fn the_light_of_the_displays_outlasts_the_set_and_not_the_program() {
    let kept = Rc::new(Lasting::default());
    let mut set = Set::switched_on(Rc::clone(&kept));
    let light = |set: &Set| set.deck.setup().backlights;
    let at_first = light(&set);
    for act in [Act::Menu, Act::SmallFms(1), Act::Enter, Act::LargeFms(-3)] {
        set.work(act);
    }
    fly(&mut set, 2);
    let dimmed = light(&set);
    assert_ne!(dimmed, at_first);
    let mut next = Set::switched_on(Rc::clone(&kept));
    assert_eq!(light(&next), dimmed);
    fly(&mut next, 1);
    let shown = next.deck.flight_display().unwrap().unit.shown();
    assert_eq!((shown.settings.intensity.light() * 100.0).round(), 70.0);
    assert_eq!(light(&Set::switched_on(Rc::default())), at_first);
}

/// The names of the waypoints that a new set would have.
fn next_names(kept: &Rc<Lasting>) -> Vec<String> {
    let set = Set::switched_on(Rc::clone(kept));
    let all = set.deck.user_points().all().iter();
    all.map(|point| point.ident.to_string()).collect()
}

/// The next set has the waypoints of the flight that goes on, and no temporary ones.
///
/// [2: WPT-059] [2: WPT-063]
#[test]
fn the_waypoints_of_the_crew_outlast_the_set() {
    let kept = Rc::new(Lasting::default());
    let mut set = Set::switched_on(Rc::clone(&kept));
    let add = |set: &mut Set, name: &str, is_temporary| {
        let mut points = set.deck.user_points().clone();
        assert!(points.add(UserPoint {
            ident: Ident::new(name).unwrap(),
            at: LatLon::new(1.0, 2.0),
            reference: Reference::Place,
            comment: Comment::EMPTY,
            is_temporary,
        }));
        set.deck.take_user_points(&points);
    };
    add(&mut set, "A", false);
    run_engine(&mut set, 20, 2_300.0);
    let mut before = set.clone();
    add(&mut set, "B", false);
    run_engine(&mut set, 40, 2_300.0);
    assert_eq!(next_names(&kept), ["A", "B"]);
    // To look does not take them away.
    assert_eq!(next_names(&kept), ["A", "B"]);
    // The flight is taken back to where there was only one.
    run_engine(&mut before, 40, 2_300.0);
    assert_eq!(next_names(&kept), ["A"]);
}

/// The next set is set up as the crew left the one before it, in the flight that goes on.
#[test]
fn what_the_crew_has_set_up_outlasts_the_set() {
    let kept = Rc::new(Lasting::default());
    let mut set = Set::switched_on(Rc::clone(&kept));
    let next = || *Set::switched_on(Rc::clone(&kept)).deck.setup();
    run_engine(&mut set, 20, 2_300.0);
    let mut before = set.clone();
    let first = *set.deck.setup();
    let mut other = first;
    other.units.temperature = TemperatureUnit::Fahrenheit;
    set.deck.take_setup(other);
    run_engine(&mut set, 40, 2_300.0);
    assert_eq!(next(), other);
    run_engine(&mut before, 40, 2_300.0);
    assert_eq!(next(), first);
}

/// The profile that the crew has made is there in the next set, and that of a flight that is taken back is not.
#[test]
fn the_profiles_of_the_crew_outlast_the_set() {
    let kept = Rc::new(Lasting::default());
    let mut set = Set::switched_on(Rc::clone(&kept));
    let next = || {
        Set::switched_on(Rc::clone(&kept))
            .deck
            .crew_profiles()
            .len()
    };
    run_engine(&mut set, 20, 2_300.0);
    let mut before = set.clone();
    let makes = [
        Act::LargeFms(3),
        Act::SmallFms(3),
        Act::PushFms,
        Act::LargeFms(1),
        Act::Enter,
        Act::SmallFms(1),
        Act::Enter,
        Act::Enter,
        Act::Enter,
    ];
    for (act, now) in makes.into_iter().zip((40..).step_by(20)) {
        let on = Display::MultiFunction;
        set.hands.push(Hand { on, act });
        run_engine(&mut set, now, 2_300.0);
    }
    assert_eq!((set.deck.crew_profiles().len(), next()), (1, 1));
    run_engine(&mut before, 40, 2_300.0);
    assert_eq!(next(), 0);
}

#[test]
fn a_set_has_one_transponder() {
    let mut set = Set::switched_on(Rc::default());
    let mut asks = |number| {
        let kind = UnitKind::Transponder;
        set.sensors.squawk(&Squawk::nothing(Unit { kind, number }))
    };
    assert_eq!(asks(1), Ok(()));
    assert_eq!(asks(2), Err(NoTransponder));
    let says = transponder(&set, 20);
    assert_eq!(says.code.known(), Some(Code::VISUAL));
    assert_eq!(says.mode.known(), Some(Mode::Altitude));
}

/// Presses these softkeys of the flight display, all for the next step.
fn press(set: &mut Set, slots: &[u8]) {
    set.hands.extend(slots.iter().map(|slot| Hand {
        on: Display::Flight,
        act: Act::Softkey(*slot),
    }));
}

/// From the key to the lines in the window with the nearest airports.
///
/// [2: WPT-033]
#[test]
fn the_crew_finds_the_airports_of_the_database_that_the_set_has() {
    // Those that the program carries, whatever is on the computer.
    let carried = Database::in_folders_blocking(&Folders::default(), 1_798_102_860);
    for (database, finds) in [(Database::default(), false), (carried, true)] {
        let mut set = Set::switched_on(Rc::new(Lasting::new(database, None)));
        for step in 1..150_u64 {
            if step == 50 {
                press(&mut set, &[11]);
            }
            fly_over(&mut set, step * 20, [39.13, -75.47]);
        }
        let window = format!("{:?}", shown(&set).window);
        assert_ne!(window, "None");
        assert_eq!(window.contains("KDOV"), finds, "{window}");
    }
}

/// Code and mode that the transponder has, and whether it identifies itself.
fn has(set: &Set) -> (Option<Code>, Option<Mode>, Option<bool>) {
    let says = transponder(set, set.now.after(STEP).micros() / 1_000);
    (
        says.code.known(),
        says.mode.known(),
        says.identifying.known(),
    )
}

#[test]
fn the_softkeys_set_the_transponder() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    // The level of the transponder, and in it standby.
    press(&mut set, &[8, 3]);
    fly(&mut set, 1);
    let visual = Some(Code::VISUAL);
    assert_eq!(has(&set), (visual, Some(Mode::Standby), Some(false)));
    // The digits 4, 5, 2 and 1, which take effect after five seconds.
    press(&mut set, &[8, 5, 6, 3, 2]);
    fly(&mut set, 200);
    assert_eq!(has(&set).0, visual);
    fly(&mut set, 60);
    let entered = Code::new(0o4521);
    assert_eq!(has(&set), (entered, Some(Mode::Standby), Some(false)));
    // Back to the modes, on, altitude, and the identification.
    press(&mut set, &[11, 4]);
    fly(&mut set, 1);
    assert_eq!(has(&set), (entered, Some(Mode::On), Some(false)));
    press(&mut set, &[5]);
    fly(&mut set, 1);
    assert_eq!(has(&set), (entered, Some(Mode::Altitude), Some(false)));
    press(&mut set, &[9]);
    fly(&mut set, 1);
    assert_eq!(has(&set), (entered, Some(Mode::Altitude), Some(true)));
}

/// How many steps `set` identifies itself from here on.
fn identifies(set: &mut Set) -> usize {
    let is_over = |_: &usize| {
        let (_, _, identifies) = has(set);
        fly(set, 1);
        identifies == Some(false)
    };
    (0..5_000).find(is_over).unwrap()
}

/// The key identifies the aircraft for as long as one single wish does.
#[test]
fn an_identification_is_asked_for_once() {
    let mut set = Set::switched_on(Rc::default());
    let mut once = set.clone();
    fly(&mut set, 1);
    press(&mut set, &[8, 9]);
    fly(&mut set, 1);
    fly(&mut once, 2);
    let kind = UnitKind::Transponder;
    let wish = Squawk {
        ident: true,
        ..Squawk::nothing(Unit { kind, number: 1 })
    };
    once.sensors.squawk(&wish).unwrap();
    assert_eq!(identifies(&mut set), identifies(&mut once));
}

/// The transponder hears the key at the step that is refused, and not once more at the next.
#[test]
fn a_step_that_is_refused_does_not_repeat_what_was_asked() {
    let mut set = Set::switched_on(Rc::default());
    fly(&mut set, 1);
    press(&mut set, &[8, 9]);
    fly(&mut set, 1);
    let mut refused = set.clone();
    step_at(&mut refused, set.now.micros() / 1_000, None, None);
    assert_eq!(steps(&refused), steps(&set));
    let (without, with) = (identifies(&mut set), identifies(&mut refused));
    assert!(with > 0 && with < without, "{with} and {without}");
}

/// Without it no leg of a flight plan would have a course.
#[test]
fn the_deck_knows_the_magnetic_variation() {
    let seattle = LatLon::new(47.6, -122.3);
    let east = (Set::switched_on(Rc::default()).deck.variation().0)(seattle).unwrap();
    assert!((14.0..17.0).contains(&east), "{east}");
}
