// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use avionics_base::navdata::EmptyNavDb;

fn step_with_active(
    flight: &mut Flight,
    active: [Option<f64>; 2],
    acts: &[Act],
) -> (Course, Option<Glideslope>) {
    flight.now = flight.now.after(STEP);
    let now = flight.now;
    let radios = [(1, active[0]), (2, active[1])].map(|(number, khz)| {
        let active = khz.map_or(Reading::failed(Failure::Told), is);
        Message::measured(
            now,
            UnitKind::Nav,
            number,
            Radio {
                active,
                standby: is(108_000.0),
                ..Radio::default()
            },
        )
    });
    let signals: Vec<_> = flight
        .signals
        .iter()
        .map(|(number, signal)| Message::measured(now, UnitKind::Nav, *number, *signal))
        .collect();
    let supply = Supply {
        supply: Reading::<Volts>::measured(flight.volts, Range::new(0.0, 40.0).unwrap()),
        ..Supply::default()
    };
    let displays = [Message::measured(now, UnitKind::Display, 1, supply)];
    let heading = [Message::measured(
        now,
        UnitKind::Attitude,
        1,
        Heading {
            magnetic: is(90.0),
            ..Heading::default()
        },
    )];
    let readings = Readings {
        heading: &heading,
        radios: &radios,
        signals: &signals,
        displays: &displays,
        ..Readings::NONE
    };
    let hands: Vec<_> = acts
        .iter()
        .map(|act| Hand {
            on: Display::Flight,
            act: *act,
        })
        .collect();
    let handed = HandedOver::new(flight.events.last(), &readings);
    flight.deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    (shown.course.measured().unwrap(), shown.glideslope)
}

/// [2: PFD-264]
#[test]
fn failed_nav_radio_keeps_localizer_and_missing_glideslope() {
    let localizer_with_gs = NavSignal {
        hears_slope: yes(true),
        slope: Deflection {
            by: is(0.4),
            is_least: false,
        },
        ..on_localizer(LOCALIZER, 90.0, 0.2)
    };
    let mut flight = Flight::new();
    flight.signals = std::vec![(1, localizer_with_gs), (2, localizer_with_gs)];
    let (course, gs) = step_with_active(
        &mut flight,
        [Some(LOCALIZER), Some(LOCALIZER)],
        &[Act::Softkey(6)],
    );
    assert!(course.is_localizer);
    assert_eq!(gs, Some(Glideslope::Above(0.4)));

    // NAV1 failing on localizer keeps LOC1, drops deviation, and shows NO GS.
    let (course, gs) = step_with_active(&mut flight, [None, Some(LOCALIZER)], &[]);
    assert!(course.is_localizer, "NAV1 lost LOC on failure");
    assert_eq!(course.deviation, None);
    assert_eq!(gs, Some(Glideslope::Missing));

    // Recovering on a VOR clears localizer state and hides glideslope.
    let (course, gs) = step_with_active(&mut flight, [Some(VOR), Some(LOCALIZER)], &[]);
    assert!(!course.is_localizer);
    assert_eq!(gs, None);

    // Failing while on a VOR stays non-localizer.
    let (course, gs) = step_with_active(&mut flight, [None, Some(LOCALIZER)], &[]);
    assert!(!course.is_localizer);
    assert_eq!(gs, None);

    // NAV2 failing on localizer keeps LOC2 and NO GS.
    let (course, gs) = step_with_active(
        &mut flight,
        [Some(VOR), Some(LOCALIZER)],
        &[Act::Softkey(6)],
    );
    assert!(course.is_localizer);
    assert_eq!(gs, Some(Glideslope::Above(0.4)));
    let (course, gs) = step_with_active(&mut flight, [Some(VOR), None], &[]);
    assert!(course.is_localizer, "NAV2 lost LOC on failure");
    assert_eq!(course.deviation, None);
    assert_eq!(gs, Some(Glideslope::Missing));
}

/// [2: PFD-264]
#[test]
fn nav2_localizer_seen_under_gps_is_retained_if_it_fails_before_selection() {
    let mut flight = Flight::new();
    let (course, _) = step_with_active(&mut flight, [Some(VOR), Some(LOCALIZER)], &[]);
    assert_eq!(course.source, Source::Satellites);
    // NAV2 fails while GPS is active, then the crew cycles GPS -> NAV1 -> NAV2.
    step_with_active(&mut flight, [Some(VOR), None], &[]);
    let (course, gs) = step_with_active(
        &mut flight,
        [Some(VOR), None],
        &[Act::Softkey(6), Act::Softkey(6)],
    );
    assert_eq!(course.source, Source::Radio(Which::Second));
    assert!(course.is_localizer);
    assert_eq!(course.deviation, None);
    assert_eq!(gs, Some(Glideslope::Missing));
}

fn step_with_displays(flight: &mut Flight, pfd_volts: f64, mfd_volts: f64, hands: &[Hand]) {
    flight.now = flight.now.after(STEP);
    let now = flight.now;
    let supply = |number, volts| {
        Message::measured(
            now,
            UnitKind::Display,
            number,
            Supply {
                supply: Reading::<Volts>::measured(volts, Range::new(0.0, 40.0).unwrap()),
                ..Supply::default()
            },
        )
    };
    let displays = [supply(1, pfd_volts), supply(2, mfd_volts)];
    let readings = Readings {
        displays: &displays,
        ..Readings::NONE
    };
    let handed = HandedOver::new(flight.events.last(), &readings);
    flight.deck.step(now, handed, hands, &EmptyNavDb).unwrap();
}

/// The other display goes on with the source that the crew has chosen, and its softkey changes it.
///
/// [2: PFD-292 failure]
#[test]
fn the_source_is_marked_on_the_display_that_takes_over() {
    use crate::tuning;

    let mut flight = Flight::new();
    let pfd_cdi = Hand {
        on: Display::Flight,
        act: Act::Softkey(6),
    };
    let mfd_push_nav = Hand {
        on: Display::MultiFunction,
        act: Act::Radios(tuning::Hand::Push(tuning::Kind::Nav)),
    };
    let mfd_nav = |flight: &Flight| match flight.deck.screen(Display::MultiFunction).unwrap() {
        Screen::Flight(running) => running.unit.shown().navigation_radios,
        Screen::Start(_) => panic!("the page of the start is open"),
        Screen::Pages(running) => running.unit.shown().navigation_radios,
    };

    step_with_displays(&mut flight, 28.0, 28.0, &[pfd_cdi]);
    assert_eq!(mfd_nav(&flight).selected, [true, false]);

    step_with_displays(&mut flight, 0.0, 28.0, &[]);
    assert!(flight.deck.flight_display().is_none());
    assert_eq!(mfd_nav(&flight).selected, [true, false]);

    let mfd_cdi = Hand {
        on: Display::MultiFunction,
        ..pfd_cdi
    };
    step_with_displays(&mut flight, 0.0, 28.0, &[mfd_cdi, mfd_push_nav]);
    assert_eq!(mfd_nav(&flight).selected, [false, true]);
    let tuned = mfd_nav(&flight).tuned;

    step_with_displays(&mut flight, 28.0, 28.0, &[]);
    assert_eq!(mfd_nav(&flight).selected, [false, true]);
    assert_eq!(mfd_nav(&flight).tuned, tuned);
}

/// [2: PFD-243]
#[test]
fn displays_that_were_both_without_power_begin_with_the_satellites() {
    let mut flight = Flight::by(on_radial(VOR, 90.0));
    let before = flight.work(&[Act::SelectedCourse(5)]);
    assert_eq!(
        (before.source, before.degrees),
        (Source::Radio(Which::First), Some(5))
    );
    flight.volts = 0.0;
    flight.work(&[]);
    assert_eq!(flight.course(), None);
    flight.volts = 28.0;
    assert_eq!(flight.work(&[]), before);
    (flight.volts, flight.other_volts) = (0.0, 0.0);
    flight.work(&[]);
    (flight.volts, flight.other_volts) = (28.0, 28.0);
    flight.work(&[]);
    flight.work_on(Display::MultiFunction, &[Act::Enter]);
    assert_eq!(flight.work(&[]), Course::without_a_leg());
    assert_eq!(flight.radios()[1].1, [false; 2]);
    assert_eq!(flight.work(&[Act::Softkey(6)]).degrees, Some(360));
}
