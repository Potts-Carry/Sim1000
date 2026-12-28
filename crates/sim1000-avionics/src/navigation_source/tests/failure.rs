// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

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
    flight.deck.step(now, handed, &hands).unwrap();
    let shown = flight.deck.flight_display().unwrap().unit.shown();
    (shown.course, shown.glideslope)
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
