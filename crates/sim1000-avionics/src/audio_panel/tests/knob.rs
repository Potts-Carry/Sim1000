// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The double knob: the cursor over the volumes, the squelch, and who hears the telephone and the music.

use super::*;

/// The lamps in the order in which the cursor goes over them.
const ORDER: [Lamp; 12] = [
    Lamp::Intercom(PILOT),
    Lamp::Intercom(COPILOT),
    Lamp::Intercom(PASSENGERS),
    Lamp::Speaker,
    Lamp::Marker,
    Lamp::HearCom(FIRST),
    Lamp::HearCom(SECOND),
    Lamp::HearNav(FIRST),
    Lamp::HearNav(SECOND),
    TELEPHONE,
    MUSIC_1,
    MUSIC_2,
];
const TELEPHONE: Lamp = Lamp::Extra(Extra::Telephone);
const MUSIC_1: Lamp = Lamp::Extra(Extra::Music1);
const MUSIC_2: Lamp = Lamp::Extra(Extra::Music2);
const PLACES: [Lamp; 3] = [ORDER[0], ORDER[1], ORDER[2]];

impl Cockpit {
    /// The lamps that flash.
    fn flashing(&self) -> Vec<Lamp> {
        let lamps = Lamp::ALL.into_iter();
        let flashes = |lamp: &Lamp| self.light(*lamp).is_some_and(|light| light.flashes);
        lamps.filter(flashes).collect()
    }

    /// What the bar shows: percent and segments.
    fn bar(&self) -> (Option<u8>, u8) {
        (self.panel().level(), self.panel().segments())
    }

    /// Sends what the deck asks of the volumes of the radios to them.
    fn obey(&mut self) {
        let asked: Vec<_> = self.deck.listens().collect();
        for listen in asked {
            let volume = listen.volume.unwrap();
            let which = if listen.radio.number == 1 {
                FIRST
            } else {
                SECOND
            };
            let radio = match listen.radio.kind {
                UnitKind::Com => self.com(which),
                _ => one_of(&mut self.navs, which),
            };
            radio.volume = Reading::measured(volume.0, Range::new(0.0, 100.0).unwrap());
        }
    }
}

/// [2: CNS-045] [2: CNS-167] [2: CNS-168] [2: CNS-208]
#[test]
fn the_large_ring_brings_the_cursor_and_moves_it_and_it_goes_by_itself() {
    for mut cockpit in Cockpit::each() {
        assert_eq!(cockpit.flashing(), []);
        // The first click brings it, wherever it was before.
        for click in [1, -1] {
            cockpit.go(&[Hand::Large(click)]);
            assert_eq!(cockpit.flashing(), [ORDER[0]]);
            cockpit.go(&[Hand::Large(2)]);
            assert_eq!(cockpit.flashing(), [ORDER[2]]);
            cockpit.go(&[Hand::Push]);
            assert_eq!(cockpit.flashing(), [], "the push ends it");
        }
        cockpit.go(&[Hand::Large(3)]);
        assert_eq!(cockpit.flashing(), [ORDER[2]]);
        cockpit.go(&[Hand::Large(-2)]);
        // It goes over all of them and around the end, whether their lamps are lit or not.
        for lamp in ORDER.into_iter().cycle().skip(1).take(13) {
            cockpit.go(&[Hand::Large(1)]);
            assert_eq!(cockpit.flashing(), [lamp]);
            assert_eq!(cockpit.light(lamp), FLASHES);
        }
        cockpit.go(&[Hand::Large(-2)]);
        assert_eq!(cockpit.flashing(), [ORDER[11]]);
        // Five seconds after the last turn of either ring it is gone.
        cockpit.wait(Duration::from_secs(5) - STEP);
        assert_eq!(cockpit.flashing(), [ORDER[11]]);
        cockpit.go(&[Hand::Small(1)]);
        cockpit.wait(Duration::from_secs(5) - STEP);
        assert_eq!(cockpit.flashing(), [ORDER[11]]);
        cockpit.go(&[]);
        assert_eq!(cockpit.flashing(), []);
        cockpit.go(&[Hand::Large(1)]);
        assert_eq!(cockpit.flashing(), [ORDER[0]]);
    }
}

/// Blue is for the mode in which something is given out, so the cursor is white on a source whose lamp is blue as well.
#[test]
fn the_cursor_is_white_whatever_the_colour_of_the_lamp() {
    let mut cockpit = Cockpit::new();
    cockpit.press(Key::Extra(Extra::Telephone));
    cockpit.press(Key::Extra(Extra::Telephone));
    assert_eq!(cockpit.light(TELEPHONE), BLUE);
    cockpit.go(&[Hand::Large(10)]);
    assert_eq!(cockpit.light(TELEPHONE), FLASHES);
    cockpit.go(&[Hand::Push]);
    assert_eq!(cockpit.light(TELEPHONE), BLUE);
    cockpit.go(&[Hand::Push]);
    assert_eq!(cockpit.light(TELEPHONE), FLASHES_BLUE);
}

/// [2: CNS-041] [2: CNS-042] [2: CNS-213]
#[test]
fn the_small_ring_sets_the_volume_of_what_flashes_and_the_bar_shows_it() {
    let mut cockpit = Cockpit::new();
    // Without a cursor it works on the place where that begins.
    assert_eq!(cockpit.bar(), (Some(50), 4));
    cockpit.go(&[Hand::Small(3)]);
    assert_eq!(cockpit.bar(), (Some(65), 6));
    for (at, _) in ORDER.iter().enumerate() {
        cockpit.go(&[Hand::Large(1)]);
        let before = if at == 0 {
            (Some(65), 6)
        } else {
            (Some(50), 4)
        };
        assert_eq!(cockpit.bar(), before, "{at}");
        for (clicks, bar) in [
            (100, (Some(100), 8)),
            (-1, (Some(95), 8)),
            (-19, (Some(0), 0)),
            (-1, (Some(0), 0)),
            (1, (Some(5), 1)),
            (3, (Some(20), 2)),
        ] {
            cockpit.go(&[Hand::Small(clicks)]);
            assert_eq!(cockpit.bar(), bar, "{at}: {clicks}");
            cockpit.obey();
        }
    }
    // Each has kept its own.
    for _ in ORDER {
        cockpit.go(&[Hand::Large(1)]);
        assert_eq!(cockpit.bar(), (Some(20), 2));
    }
}

/// [2: CNS-208]
#[test]
fn the_volume_of_a_radio_is_the_one_that_the_displays_show() {
    let mut cockpit = Cockpit::new();
    let shown = |cockpit: &Cockpit| {
        let shown = cockpit.deck.flight_display().unwrap().unit.shown();
        (shown.com_radios.volume, shown.navigation_radios.volume)
    };
    cockpit.go(&[Hand::Large(6)]);
    cockpit.go(&[Hand::Small(2)]);
    assert_eq!(shown(&cockpit), (Some(60), None));
    let asked: Vec<_> = cockpit.deck.listens().collect();
    let [listen] = asked[..] else {
        panic!("{asked:?}");
    };
    assert_eq!((listen.radio.kind, listen.radio.number), (UnitKind::Com, 1));
    assert_eq!(listen.volume.unwrap().0, 60.0);
    cockpit.go(&[Hand::Large(2), Hand::Small(-2)]);
    assert_eq!(shown(&cockpit), (Some(60), Some(40)));
    // A radio that does not tell its volume has none on the bar, and is not asked.
    cockpit.coms = [None; 2];
    cockpit.go(&[Hand::Large(-2)]);
    assert_eq!(cockpit.bar(), (None, 0));
    cockpit.go(&[Hand::Small(1)]);
    assert_eq!(cockpit.deck.listens().count(), 0);
    assert_eq!(cockpit.bar(), (None, 0));
}

/// [2: CNS-040] [2: CNS-169] [2: CNS-209]
#[test]
fn with_the_manual_squelch_on_a_push_lets_the_small_ring_set_that() {
    for mut cockpit in Cockpit::each() {
        let lamps = |cockpit: &Cockpit| {
            [Lamp::ManualSquelch, Lamp::Volume, Lamp::Squelch].map(|it| cockpit.light(it).is_some())
        };
        assert_eq!(lamps(&cockpit), [false, true, false]);
        assert_eq!(cockpit.panel().squelch(), None);
        cockpit.press(Key::ManualSquelch);
        assert_eq!(lamps(&cockpit), [true, true, false]);
        assert_eq!(cockpit.panel().squelch(), Some(0), "it is open");
        cockpit.go(&[Hand::Push]);
        assert_eq!(lamps(&cockpit), [true, false, true]);
        assert_eq!(cockpit.bar(), (Some(0), 0));
        cockpit.go(&[Hand::Small(5)]);
        assert_eq!(cockpit.bar(), (Some(25), 2));
        assert_eq!(cockpit.panel().squelch(), Some(25));
        // Also with a cursor, which the next push ends first.
        cockpit.go(&[Hand::Large(4), Hand::Small(1), Hand::Push]);
        assert_eq!(cockpit.flashing(), []);
        assert_eq!(cockpit.panel().squelch(), Some(30));
        assert_eq!(lamps(&cockpit), [true, false, true]);
        cockpit.go(&[Hand::Push]);
        assert_eq!(lamps(&cockpit), [true, true, false]);
        assert_eq!(cockpit.bar(), (Some(50), 4), "no volume has changed");
        // Without the key the panel finds the squelch itself, and the knob is back on the volume.
        cockpit.go(&[Hand::Push]);
        cockpit.press(Key::ManualSquelch);
        assert_eq!(lamps(&cockpit), [false, true, false]);
        assert_eq!(cockpit.panel().squelch(), None);
        cockpit.press(Key::ManualSquelch);
        assert_eq!(lamps(&cockpit), [true, true, false]);
        assert_eq!(
            cockpit.panel().squelch(),
            Some(30),
            "what was set is still there"
        );
    }
}

/// [2: CNS-188]
#[test]
fn before_the_flight_the_crew_sets_all_levels_with_the_squelch_open() {
    let mut cockpit = Cockpit::new();
    cockpit.press(Key::ManualSquelch);
    assert_eq!(cockpit.light(Lamp::ManualSquelch), WHITE);
    cockpit.go(&[Hand::Push, Hand::Small(-100)]);
    assert_eq!(
        (cockpit.light(Lamp::Squelch), cockpit.panel().squelch()),
        (WHITE, Some(0))
    );
    cockpit.go(&[Hand::Push]);
    for lamp in PLACES {
        assert_eq!(cockpit.light(lamp), WHITE);
    }
    for (at, lamp) in ORDER.into_iter().enumerate() {
        cockpit.go(&[Hand::Large(1)]);
        assert_eq!(cockpit.flashing(), [lamp]);
        let clicks = i8::try_from(at).unwrap() - 5;
        cockpit.go(&[Hand::Small(clicks)]);
        cockpit.obey();
        let percent = u8::try_from(50 + 5 * i16::from(clicks)).unwrap();
        assert_eq!(cockpit.panel().level(), Some(percent), "{lamp:?}");
    }
    cockpit.press(Key::ManualSquelch);
    assert_eq!(cockpit.light(Lamp::ManualSquelch), None);
    assert_eq!(cockpit.panel().squelch(), None);
}

/// [2: CNS-043] [2: CNS-177] [2: CNS-178] [2: CNS-210]
#[test]
fn a_push_without_a_cursor_lets_the_crew_say_who_hears_a_source() {
    for mut cockpit in Cockpit::each() {
        cockpit.go(&[Hand::Large(1), Hand::Push]);
        assert_eq!(cockpit.flashing(), [], "the first push ends the cursor");
        cockpit.go(&[Hand::Push]);
        assert_eq!(cockpit.light(TELEPHONE), FLASHES_BLUE);
        assert_eq!(PLACES.map(|lamp| cockpit.light(lamp)), [BLUE; 3]);
        // The keys of the places give it to them or not, and leave the intercom as it is.
        cockpit.press(Key::Intercom(COPILOT));
        cockpit.press(Key::Intercom(PILOT));
        assert_eq!(PLACES.map(|lamp| cockpit.light(lamp)), [None, None, BLUE]);
        cockpit.press(Key::Intercom(PILOT));
        assert_eq!(PLACES.map(|lamp| cockpit.light(lamp)), [BLUE, None, BLUE]);
        // Another source by its key, which does not turn that on, or by the large ring.
        cockpit.press(Key::Extra(Extra::Music2));
        assert_eq!(cockpit.flashing(), [MUSIC_2]);
        assert_eq!(cockpit.light(MUSIC_2), FLASHES_BLUE);
        assert_eq!(PLACES.map(|lamp| cockpit.light(lamp)), [BLUE; 3]);
        assert_eq!(cockpit.panel().input(Extra::Music2), Input::Off);
        cockpit.press(Key::Intercom(PASSENGERS));
        for (click, lamp, passengers) in [
            (1, TELEPHONE, BLUE),
            (1, MUSIC_1, BLUE),
            (1, MUSIC_2, None),
            (-1, MUSIC_1, BLUE),
        ] {
            cockpit.go(&[Hand::Large(click)]);
            assert_eq!(cockpit.flashing(), [lamp]);
            assert_eq!(cockpit.light(PLACES[2]), passengers, "{lamp:?}");
        }
        // The small ring sets its volume.
        cockpit.go(&[Hand::Small(-2)]);
        assert_eq!(cockpit.bar(), (Some(40), 4));
        cockpit.go(&[Hand::Push]);
        assert_eq!(cockpit.lit(), AT_FIRST);
        assert_eq!(cockpit.bar(), (Some(50), 4));
        cockpit.go(&[Hand::Large(11)]);
        assert_eq!(cockpit.flashing(), [MUSIC_1]);
        assert_eq!(cockpit.bar(), (Some(40), 4));
        // What was given out is still so.
        cockpit.go(&[Hand::Push, Hand::Push]);
        assert_eq!(PLACES.map(|lamp| cockpit.light(lamp)), [BLUE, None, BLUE]);
    }
}

/// The knob goes on setting the volume while the crew says who hears a source: that of the one that flashes in blue.
///
/// [2: CNS-042] [2: CNS-208] [2: CNS-210]
#[test]
fn the_small_ring_sets_the_volume_of_what_is_given_out_and_changes_nothing_else() {
    for mut cockpit in Cockpit::each() {
        cockpit.go(&[Hand::Push]);
        cockpit.press(Key::Intercom(COPILOT));
        for (extra, lamp, clicks, bar) in [
            (Extra::Telephone, TELEPHONE, -3, (Some(35), 3)),
            (Extra::Music1, MUSIC_1, 6, (Some(80), 7)),
            (Extra::Music2, MUSIC_2, 100, (Some(100), 8)),
        ] {
            cockpit.press(Key::Extra(extra));
            assert_eq!(cockpit.bar(), (Some(50), 4), "{extra:?}");
            let places = PLACES.map(|place| cockpit.light(place));
            cockpit.go(&[Hand::Small(clicks)]);
            assert_eq!(cockpit.bar(), bar, "{extra:?}");
            assert_eq!(cockpit.light(Lamp::Volume), WHITE);
            // It is still given out, and to the same places.
            assert_eq!(cockpit.flashing(), [lamp]);
            assert_eq!(cockpit.light(lamp), FLASHES_BLUE);
            assert_eq!(PLACES.map(|place| cockpit.light(place)), places);
        }
        cockpit.go(&[Hand::Small(-100)]);
        assert_eq!(cockpit.bar(), (Some(0), 0));
        // Each has its own, and the cursor finds them again. A radio is not reached while its display is dark.
        let of_radios = (cockpit.displays > 0.0).then_some(50);
        cockpit.go(&[Hand::Push]);
        for (at, _) in ORDER.iter().enumerate() {
            cockpit.go(&[Hand::Large(1)]);
            let percent = match at {
                5..=8 => of_radios,
                9 => Some(35),
                10 => Some(80),
                11 => Some(0),
                _ => Some(50),
            };
            assert_eq!(cockpit.panel().level(), percent, "{at}");
        }
    }
}

/// [2: CNS-179] [2: CNS-210]
#[test]
fn it_ends_with_any_other_key_a_push_or_ten_seconds_without_a_hand() {
    for mut cockpit in Cockpit::each() {
        for key in [
            Key::Talk(FIRST),
            Key::Talk(SECOND),
            Key::TalkAuxiliary,
            Key::HearCom(FIRST),
            Key::HearAuxiliary,
            Key::HearNav(SECOND),
            Key::Speaker,
            Key::Marker,
            Key::Sensitivity,
            Key::Play,
        ] {
            cockpit.go(&[Hand::Push]);
            assert_eq!(cockpit.flashing(), [TELEPHONE], "{key:?}");
            cockpit.go(&[Hand::Press(key)]);
            assert_eq!(cockpit.flashing(), [], "{key:?}");
            cockpit.go(&[Hand::Release(key)]);
        }
        // These keys have done their own work as well.
        for lamp in [
            Lamp::Talk(SECOND),
            Lamp::HearNav(SECOND),
            Lamp::Marker,
            Lamp::Sensitivity,
        ] {
            assert_eq!(cockpit.light(lamp), WHITE, "{lamp:?}");
        }
        for lamp in [Lamp::Speaker, Lamp::Talk(FIRST)] {
            assert_eq!(cockpit.light(lamp), None, "{lamp:?}");
        }
        cockpit.go(&[Hand::Push]);
        cockpit.press(Key::ManualSquelch);
        assert_eq!(cockpit.flashing(), []);
        cockpit.press(Key::ManualSquelch);
        let lasts = Duration::from_secs(10);
        for hand in [
            Hand::Push,
            Hand::Large(1),
            Hand::Small(1),
            Hand::Press(Key::Intercom(COPILOT)),
            Hand::Press(Key::Extra(Extra::Music1)),
        ] {
            cockpit.go(&[hand]);
            cockpit.wait(lasts - STEP);
            assert_eq!(cockpit.flashing().len(), 1, "{hand:?}");
        }
        cockpit.go(&[]);
        assert_eq!(cockpit.flashing(), []);
    }
}
