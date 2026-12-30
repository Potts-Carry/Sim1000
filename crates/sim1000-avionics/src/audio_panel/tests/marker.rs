// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The sound of the marker beacons, and that of the flight display of them.

use super::*;

/// What the flight display says of the beacon.
fn annunciation(cockpit: &Cockpit) -> Option<Marker> {
    cockpit.deck.flight_display()?.unit.shown().heard.marker
}

/// [2: CNS-036] [2: CNS-092] [2: CNS-093] [2: CNS-094] [2: CNS-095]
#[test]
fn a_beacon_is_muted_until_the_next_one_and_deselected_by_a_second_press() {
    const LAMP: Lamp = Lamp::Marker;
    for mut cockpit in Cockpit::each() {
        let is_dark = annunciation_is_dark(&cockpit);
        let receive = |cockpit: &mut Cockpit, marker| {
            cockpit.marker = marker;
            cockpit.go(&[]);
            assert_eq!(annunciation(cockpit), marker.filter(|_| !is_dark));
        };
        let press = |cockpit: &mut Cockpit| {
            let before = annunciation(cockpit);
            cockpit.press(Key::Marker);
            assert_eq!(annunciation(cockpit), before);
        };
        let state = |cockpit: &Cockpit| (cockpit.light(LAMP), cockpit.panel().hears_marker());
        assert_eq!(state(&cockpit), (None, false));
        receive(&mut cockpit, Some(Marker::Outer));
        assert_eq!(state(&cockpit), (None, false));
        // Selected while the beacon is received already, it is heard.
        press(&mut cockpit);
        assert_eq!(state(&cockpit), (WHITE, true));
        press(&mut cockpit);
        assert_eq!(state(&cockpit), (WHITE, false), "muted");
        cockpit.wait(Duration::from_secs(10));
        assert_eq!(state(&cockpit), (WHITE, false));
        receive(&mut cockpit, None);
        assert_eq!(state(&cockpit), (WHITE, false));
        receive(&mut cockpit, Some(Marker::Outer));
        assert_eq!(state(&cockpit), (WHITE, true), "it is a new one");
        press(&mut cockpit);
        receive(&mut cockpit, Some(Marker::Middle));
        assert_eq!(
            state(&cockpit),
            (WHITE, true),
            "the next one follows at once"
        );
        press(&mut cockpit);
        press(&mut cockpit);
        assert_eq!(state(&cockpit), (None, false), "deselected");
        receive(&mut cockpit, None);
        receive(&mut cockpit, Some(Marker::Inner));
        assert_eq!(state(&cockpit), (None, false));
        // Without a beacon there is nothing to mute.
        receive(&mut cockpit, None);
        press(&mut cockpit);
        assert_eq!(state(&cockpit), (WHITE, false));
        press(&mut cockpit);
        assert_eq!(state(&cockpit), (None, false));
    }
}

fn annunciation_is_dark(cockpit: &Cockpit) -> bool {
    cockpit.deck.flight_display().is_none()
}
