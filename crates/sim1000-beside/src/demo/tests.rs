// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::{Kilohertz, Message, State, Told, Unit, UnitKind};
use sim1000_avionics::autopilot::AutopilotKey;
use sim1000_avionics::chimes::Sounds;
use sim1000_avionics::crew_window::CrewWindow;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::softkeys::levels::Look;
use sim1000_avionics::tuning;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::Beside;

use super::*;
use crate::arguments::Arguments;
use crate::flight::database_blocking;
use crate::journal::lost;

/// Flies on for so many seconds, step by step.
fn fly(aircraft: &mut Aircraft, beside: &mut Beside<Said>, seconds: usize) {
    for _ in 0..seconds * 50 {
        let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
        beside.go_on(turn).unwrap();
        for tune in beside.asks() {
            assert!(aircraft.tune(tune, Instant::now()).is_ok());
        }
        aircraft.fly(&beside.servo_demand(), Instant::now());
    }
}

/// Whoever looks at the demonstration sees no red cross and reads no alert, whatever it does just then.
#[test]
fn everything_is_known_and_nobody_is_alerted() {
    let hour = 60;
    for minute in [0, 1, 2, 3, 4, hour, 4 * hour, 9 * hour, 30 * hour] {
        for ahead in [5, 35] {
            let (mut aircraft, mut beside) = (Aircraft::new(), Beside::default());
            let before = (minute * 60 + ahead) * 2;
            (0..before).for_each(|_| aircraft.flight.go_on(STEP * 25));
            // The first seconds are for what is measured over a while.
            fly(&mut aircraft, &mut beside, 5);
            let shown = beside.left().unwrap().unit.shown();
            for state in [
                shown.attitude.pitch.state(),
                shown.heading.state(),
                shown.airspeed.state(),
                shown.altitude.state(),
                shown.vertical_speed.state(),
            ] {
                assert_eq!(state, State::Valid, "in minute {minute}");
            }
            assert_eq!(shown.crew, CrewWindow::default(), "in minute {minute}");
            assert_eq!(shown.window, None);
            // Its label calls the crew when there is a message.
            let [.., alerts] = shown.softkeys;
            assert_eq!(alerts.unwrap().look, Look::Plain, "in minute {minute}");
            assert_eq!(beside.sounds(), Sounds::default(), "in minute {minute}");
            assert_eq!(lost(&beside.right().unwrap().unit.shown().engine), "");
        }
    }
}

/// Whoever presses the keys for the autopilot sees the aircraft do what they say, and its own flight go on afterwards.
#[test]
fn it_follows_the_autopilot_while_that_is_engaged() {
    let (mut aircraft, mut beside) = (Aircraft::new(), Beside::default().with_autopilot());
    let does = |beside: &mut Beside<Said>, acts: &[Act]| {
        for act in acts {
            let on = Display::MultiFunction;
            beside.take(Hand { on, act: *act });
        }
    };
    let flies = |beside: &Beside<Said>| {
        let shown = beside.left().unwrap().unit.shown();
        let [heading, altitude] = [
            shown.heading.valid().unwrap().0,
            shown.altitude.valid().unwrap().0,
        ];
        (heading - 90.0).abs() < 2.0 && (altitude - 4_500.0).abs() < 40.0
    };
    // Its servos are tested first.
    fly(&mut aircraft, &mut beside, 10);
    assert_eq!(beside.servo_demand().follow, None);
    does(
        &mut beside,
        &[
            Act::SelectHeading(90),
            Act::SelectAltitude(4_500),
            Act::Autopilot(AutopilotKey::Autopilot),
            Act::Autopilot(AutopilotKey::Heading),
            Act::Autopilot(AutopilotKey::VerticalSpeed),
        ],
    );
    does(&mut beside, &[Act::Autopilot(AutopilotKey::NoseUp); 7]);
    fly(&mut aircraft, &mut beside, 80);
    assert!(beside.servo_demand().follow.is_some());
    assert!(flies(&beside), "{:?}", aircraft.flight);
    does(&mut beside, &[Act::Autopilot(AutopilotKey::Autopilot)]);
    fly(&mut aircraft, &mut beside, 30);
    assert_eq!(beside.servo_demand().follow, None);
    assert!(!flies(&beside), "{:?}", aircraft.flight);
}

/// No turn is a whole number of microseconds, nor as long as a step. After a quarter of an hour the units are as much
/// believed as at the beginning.
#[test]
fn the_clock_of_the_units_keeps_to_that_of_the_deck() {
    let took = Duration::from_nanos(20_900_900);
    let (mut aircraft, mut pacer) = (Aircraft::new(), Pacer::new(0));
    let mut events = Events::new();
    for turn in 0..43_000 {
        let Turn { steps, seen, .. } = aircraft.turn(&took, &mut pacer, &mut events);
        let now = steps.last().unwrap();
        let attitude = seen.unwrap().readings().attitude[0].read_at(now);
        assert_eq!(attitude.pitch.state(), State::Valid, "in turn {turn}");
    }
}

/// [2: CNS-059]
#[test]
fn a_radio_is_as_loud_as_its_knob_says() {
    let (mut aircraft, mut beside) = (Aircraft::new(), Beside::default());
    fly(&mut aircraft, &mut beside, 1);
    let turned = |beside: &mut Beside<Said>, clicks| {
        beside.take(Hand {
            on: Display::Flight,
            act: Act::Radios(tuning::Hand::Volume(tuning::Kind::Com, clicks)),
        });
    };
    turned(&mut beside, 7);
    let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
    beside.go_on(turn).unwrap();
    let [listen] = beside.listens() else {
        panic!("{:?}", beside.listens());
    };
    assert!(aircraft.listen(listen, Instant::now()).is_ok());
    // What was asked for is believed for a second only, unless the radio says it too.
    fly(&mut aircraft, &mut beside, 2);
    turned(&mut beside, 0);
    fly(&mut aircraft, &mut beside, 1);
    assert_eq!(
        beside.left().unwrap().unit.shown().com_radios.volume,
        Some(57)
    );
}

/// A frequency that the crew sets stays, in the radio and on the display.
#[test]
fn the_radios_do_what_is_asked() {
    let (mut aircraft, mut beside) = (Aircraft::new(), Beside::default());
    fly(&mut aircraft, &mut beside, 1);
    let com = Unit {
        kind: UnitKind::Com,
        number: 2,
    };
    let tune = Tune {
        radio: com,
        active: Some(Kilohertz(124_850.0)),
        standby: None,
    };
    assert!(aircraft.tune(&tune, Instant::now()).is_ok());
    fly(&mut aircraft, &mut beside, 1);
    let radio = beside.left().unwrap().unit.shown().com_radios.second;
    assert!(
        format!("{:?}", radio.frequencies).contains("124850"),
        "{radio:?}"
    );
}

/// What the units say of one flight, as numbers.
fn said(aircraft: &mut Aircraft) -> Said {
    let (mut pacer, mut events) = (Pacer::new(0), Events::new());
    let turn = aircraft.turn(&STEP, &mut pacer, &mut events);
    turn.seen.unwrap()
}

/// What a message says, read at once.
fn new<T: Told>(message: Message<T>) -> T {
    message.read_at(message.at())
}

/// The clock runs, the engine takes fuel, and the compass differs from the chart by what the magnetic field has there.
#[test]
fn the_units_say_what_such_a_flight_brings() {
    let mut aircraft = Aircraft::new();
    let before = said(&mut aircraft);
    // It turns to the right by then.
    (0..55).for_each(|_| aircraft.flight.go_on(STEP * 50));
    let attitude = new(said(&mut aircraft).readings().attitude[0]);
    let to_the_right = |value: f64| (2.0..20.0).contains(&value);
    assert!(
        to_the_right(attitude.turn.valid().unwrap().0),
        "{attitude:?}"
    );
    assert!(
        to_the_right(attitude.bank.valid().unwrap().0),
        "{attitude:?}"
    );
    (55..3_600).for_each(|_| aircraft.flight.go_on(STEP * 50));
    let after = said(&mut aircraft);
    let seconds = |said: &Said| new(said.readings().utc[0]).time.valid().unwrap().0;
    let gone = (seconds(&after) - seconds(&before)).rem_euclid(86_400.0);
    assert!((3_600.0..3_601.0).contains(&gone), "{gone}");
    let fuel = |said: &Said| -> f64 {
        let tanks = said.readings().tanks.iter();
        tanks.map(|tank| new(*tank).fuel.valid().unwrap().0).sum()
    };
    let used = fuel(&before) - fuel(&after);
    assert!((57.0..59.0).contains(&used), "{used}");
    // There a compass needle points some thirteen degrees to the east of the pole.
    let magnetic = new(after.readings().heading[0]).magnetic.valid().unwrap();
    let off = (aircraft.flight.heading_deg - magnetic.0).rem_euclid(360.0);
    assert!((11.0..15.0).contains(&off), "{off}");
}

/// The departure from the page of the airport nearby, and the others through the window with the options. They are there
/// unless real data are asked for.
#[test]
fn the_crew_loads_one_of_each_kind() {
    let mut aircraft = Aircraft::new();
    let arguments = Arguments {
        demo: true,
        ..Arguments::default()
    };
    let mut beside = Beside::default().with_database(database_blocking(&arguments));
    fly(&mut aircraft, &mut beside, 1);
    let mut work = |acts: &[Act]| {
        for act in acts {
            let on = Display::MultiFunction;
            beside.take(Hand { on, act: *act });
            let turn = |pacer: &mut Pacer, events: &mut Events| aircraft.turn(&STEP, pacer, events);
            beside.go_on(turn).unwrap();
        }
        *beside.right().unwrap().unit.shown()
    };
    let shown = work(&[Act::LargeFms(2), Act::Softkey(6)]);
    assert_eq!(shown.title, "Departure Information");
    let page = format!("{:?}", shown.loading().unwrap());
    for name in ["DMHB", "DEMO1", "DEMOF", "DEMOB"] {
        assert!(page.contains(name), "{name}: {page}");
    }
    let plan = format!("{:?}", work(&[Act::Menu, Act::Enter]).plan);
    assert!(plan.contains("DEMO1") && plan.contains("DEMOF"), "{plan}");
    // The third option of the window, and then the letters of the airport. Behind the first one stand those of the
    // nearest airport that begins with it.
    let options = [
        Act::Procedures,
        Act::LargeFms(5),
        Act::LargeFms(-2),
        Act::Enter,
    ];
    work(&options);
    let shown = work(&[
        Act::SmallFms(1),
        Act::SmallFms(4),
        Act::LargeFms(2),
        Act::SmallFms(8),
        Act::Enter,
    ]);
    let page = format!("{:?}", shown.loading().unwrap());
    for name in ["DMPL", "RNAV 12", "VISUAL 12", "VISUAL 30", "RW12"] {
        assert!(page.contains(name), "{name}: {page}");
    }
    // With its one transition, and with the button before the last.
    work(&[Act::Enter, Act::SmallFms(1), Act::Enter]);
    work(&[Act::LargeFms(9), Act::LargeFms(-1), Act::Enter]);
    // The arrival at the airport where the plan ends now, with what is highlighted.
    let options = [
        Act::Procedures,
        Act::LargeFms(5),
        Act::LargeFms(-1),
        Act::Enter,
    ];
    work(&options);
    work(&[Act::Enter, Act::PushFms, Act::LargeFms(9)]);
    let plan = work(&[Act::Enter]).plan.unwrap();
    let loaded = plan
        .procedures
        .map(|own| own.map(|own| own.title.as_str().to_owned()));
    let mut loaded: Vec<_> = loaded.into_iter().flatten().collect();
    loaded.sort();
    assert_eq!(loaded, ["DEMO1", "DEMO2", "RNAV 12"]);
}

/// With the waypoint, the time and the date that the box begins with. The satellites are the ones of the almanac, which
/// this program has beside every simulator.
///
/// [2: SYS-131] [2: SYS-135]
#[test]
fn the_crew_is_told_whether_the_receiver_will_vouch() {
    let mut aircraft = Aircraft::new();
    let mut beside = Beside::default().with_almanac(crate::almanac::foresee);
    fly(&mut aircraft, &mut beside, 1);
    let on = Display::MultiFunction;
    let opens = [Act::LargeFms(3), Act::SmallFms(2), Act::Softkey(7)];
    let asks = [Act::PushFms, Act::LargeFms(3), Act::Enter];
    for acts in [opens, asks] {
        for act in acts {
            beside.take(Hand { on, act });
        }
        fly(&mut aircraft, &mut beside, 1);
    }
    let page = beside.right().unwrap().unit.shown().receivers.unwrap();
    assert_eq!(page.prediction.unwrap().verdict.name(), "RAIM Available");
}
