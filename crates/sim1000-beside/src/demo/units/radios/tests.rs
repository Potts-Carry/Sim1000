// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::readings::Percent;

use super::*;

const NOW: Time = Time::START;
/// Ten miles to the south of the station.
const NEAR: LatLon = LatLon::new(37.433, -122.35);
const FAR: LatLon = LatLon::new(30.0, -122.35);

#[test]
fn the_station_is_heard_where_it_can_be_and_on_its_frequency() {
    let radios = Radios::new();
    let [first, second] = radios.signals(NEAR, NOW);
    assert_eq!(first.read_at(NOW).heard, Reading::told(Heard::Vor));
    assert_eq!(second.read_at(NOW).heard, Reading::told(Heard::Nothing));
    let distance = radios
        .distance(NEAR, NOW)
        .read_at(NOW)
        .distance
        .valid()
        .unwrap()
        .0;
    assert!((9.5..10.5).contains(&distance), "{distance}");
    // The aircraft is to the south of the station, by the magnetic north there.
    let radial = first.read_at(NOW).radial.valid().unwrap().0;
    assert!((160.0..175.0).contains(&radial), "{radial}");
    let [first, _] = radios.signals(FAR, NOW);
    assert_eq!(first.read_at(NOW).heard, Reading::told(Heard::Nothing));
}

#[test]
fn only_the_frequency_that_is_asked_for_changes() {
    let mut radios = Radios::new();
    let ask = |kind, number, active, standby| Tune {
        radio: Unit { kind, number },
        active,
        standby,
    };
    radios.tune(&ask(UnitKind::Nav, 2, Some(Kilohertz(STATION_KHZ)), None));
    assert_eq!(
        radios.navs,
        [NAVS[0], Set::to(STATION_KHZ, NAVS[1].standby)]
    );
    radios.tune(&ask(UnitKind::Com, 1, None, Some(Kilohertz(127_000.0))));
    assert_eq!(radios.coms, [Set::to(COMS[0].active, 127_000.0), COMS[1]]);
    // There is no such radio.
    for (kind, number) in [(UnitKind::Com, 0), (UnitKind::Com, 3), (UnitKind::Dme, 1)] {
        let before = (radios.coms, radios.navs);
        radios.tune(&ask(kind, number, Some(Kilohertz(118_000.0)), None));
        assert_eq!((radios.coms, radios.navs), before);
    }
}

#[test]
fn a_radio_is_listened_to_as_the_crew_asks_and_says_so() {
    let mut radios = Radios::new();
    let radio = Unit {
        kind: UnitKind::Nav,
        number: 2,
    };
    let nothing = Listen {
        radio,
        volume: None,
        squelch_off: None,
        ident_audio: None,
    };
    radios.listen(&Listen {
        volume: Some(Percent(35.0)),
        ..nothing
    });
    radios.listen(&Listen {
        ident_audio: Some(true),
        ..nothing
    });
    let [_, _, first, second] = radios.say(NOW).map(|radio| radio.read_at(NOW));
    assert_eq!(first.volume.valid(), Some(Percent(50.0)));
    assert_eq!(second.volume.valid(), Some(Percent(35.0)));
    assert_eq!(first.ident_audio, Reading::told(false));
    assert_eq!(second.ident_audio, Reading::told(true));
    assert_eq!(second.squelch_off, Reading::told(false));
    for is_off in [true, false] {
        radios.listen(&Listen {
            radio: Unit {
                kind: UnitKind::Com,
                number: 1,
            },
            squelch_off: Some(is_off),
            ..nothing
        });
        let squelch = radios.say(NOW).map(|radio| radio.read_at(NOW).squelch_off);
        let [first, others @ ..] = squelch.map(|is_off| is_off.known());
        assert_eq!((first, others), (Some(is_off), [Some(false); 3]));
    }
}

#[test]
fn the_transponder_identifies_for_a_while_and_not_in_standby() {
    let mut radios = Radios::new();
    let unit = Unit {
        kind: UnitKind::Transponder,
        number: 1,
    };
    let begun = Duration::from_secs(60);
    let code = Code::new(0o4312);
    let squawk = Squawk {
        code,
        ident: true,
        ..Squawk::nothing(unit)
    };
    radios.squawk(&squawk, begun);
    let says = |radios: &Radios, later| {
        radios
            .answers(begun + Duration::from_secs(later), NOW)
            .read_at(NOW)
    };
    assert_eq!(says(&radios, 0).code.known(), code);
    assert_eq!(says(&radios, 17).identifying, Reading::told(true));
    assert_eq!(says(&radios, 18).identifying, Reading::told(false));
    let standby = Squawk {
        mode: Some(Mode::Standby),
        ..Squawk::nothing(unit)
    };
    radios.squawk(&standby, begun);
    let answer = says(&radios, 0);
    assert_eq!(answer.working, Reading::told(Working::Standby));
    assert_eq!(
        (answer.identifying, answer.replying),
        (Reading::told(false), Reading::told(false))
    );
    // The code stays.
    assert_eq!(answer.code.known(), code);
}
