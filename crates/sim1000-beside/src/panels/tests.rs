// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::time::{Duration, Instant};

use cockpit_link::Key;
use panel_link::NAMES;
use sim1000_avionics::audio_panel;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;

use super::*;

const ENTER: Control = Control::Key(Key::Enter);

fn news(port: &str, what: What) -> News {
    News {
        port: port.into(),
        at: Instant::now(),
        what,
    }
}

impl Panels {
    /// What is written to a port before it is open may be lost.
    pub(crate) fn until_one_is_there_blocking(&self) {
        let units = self.units.as_ref().unwrap();
        loop {
            let news = units.wait_blocking(Duration::from_secs(30)).unwrap();
            match news.what {
                What::Came => return,
                // A new pseudo terminal may have the name of one that another test has not quite let go of. The port is
                // tried again.
                What::Refused(_) => {}
                what => panic!("{what:?}"),
            }
        }
    }
}

impl Seats {
    /// What a press of ENT on the unit at this port does.
    fn press(&mut self, port: &str) -> Option<Display> {
        let did = self.hear(&news(port, What::Moved(ENTER, Movement::Press)));
        let hand = match did[..] {
            [] => return None,
            [Did::Moved(hand)] => hand,
            _ => panic!("{did:?}"),
        };
        assert_eq!(hand.act, Act::Enter);
        Some(hand.on)
    }
}

#[test]
fn the_first_unit_that_is_touched_is_the_one_on_the_left() {
    let mut seats = Seats::new([None, None], [true; 2]);
    for port in ["a", "b"] {
        assert_eq!(seats.hear(&news(port, What::Came)), []);
    }
    // This only gives it its place.
    assert_eq!(seats.press("b"), None);
    assert_eq!(seats.press("b"), Some(Display::Flight));
    // There is only one place left, so this is no question.
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
    assert_eq!(seats.press("b"), Some(Display::Flight));
    // Nobody has a third.
    assert_eq!(seats.press("c"), None);
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
}

/// With one unit only its display is on a screen, and its keys have to work that one.
#[test]
fn the_first_unit_is_the_one_on_the_right_if_only_that_display_is_shown() {
    let mut seats = Seats::new([None, None], [false, true]);
    assert_eq!(seats.press("a"), None);
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
    assert_eq!(seats.press("b"), Some(Display::Flight));
    let mut seats = Seats::new([None, None], [true; 2]);
    assert_eq!(seats.press("a"), None);
    assert_eq!(seats.press("a"), Some(Display::Flight));
}

/// The screen of a lone unit goes by the same rule as its keys.
#[test]
fn a_lone_unit_is_the_left_one_unless_only_the_right_one_is_wanted() {
    let port = |is_named: bool| is_named.then(|| "a".to_string());
    for (named, windows, lone) in [
        ([false, false], [true, true], Some(Display::Flight)),
        ([false, false], [true, false], Some(Display::Flight)),
        ([false, false], [false, true], Some(Display::MultiFunction)),
        ([false, false], [false, false], Some(Display::Flight)),
        ([false, true], [true, true], Some(Display::MultiFunction)),
        ([true, false], [true, true], Some(Display::Flight)),
        ([true, true], [true, true], None),
    ] {
        let [left, right] = named.map(port);
        let wanted = Arguments {
            panels: Some(PanelPorts {
                left,
                right,
                ..PanelPorts::default()
            }),
            windows,
            ..Arguments::default()
        };
        assert_eq!(wanted.of_a_lone_unit(), lone, "{named:?} {windows:?}");
        let mut seats = Seats::new(named.map(port), windows);
        if let Some(lone) = lone {
            // The first press may only give it its place.
            let works = seats.press("a").or_else(|| seats.press("a"));
            assert_eq!(works, Some(lone), "{named:?} {windows:?}");
        }
    }
    // Nobody hears its keys, so it goes by where it stands.
    assert_eq!(Arguments::default().of_a_lone_unit(), None);
}

#[test]
fn units_are_heard_only_if_somebody_wants_them() {
    let nobody = Panels::listen(&Arguments::default()).unwrap();
    assert!(nobody.units.is_none());
    let ports = PanelPorts {
        left: Some("no such port".to_string()),
        ..PanelPorts::default()
    };
    let wanted = Arguments {
        panels: Some(ports),
        windows: [false, true],
        ..Arguments::default()
    };
    let panels = Panels::listen(&wanted).unwrap();
    assert!(panels.seats.is_named && panels.seats.begins_right);
    let news = panels.units.unwrap().wait_blocking(Duration::from_secs(30));
    assert!(matches!(news.unwrap().what, What::Refused(_)));
}

#[test]
fn a_unit_that_comes_back_takes_the_place_that_is_free() {
    let mut seats = Seats::new([None, None], [true; 2]);
    seats.press("a");
    seats.press("b");
    let left = seats.hear(&news("a", What::Gone(None)));
    assert_eq!(left, [Did::Left(Display::Flight)]);
    assert_eq!(seats.press("b"), Some(Display::MultiFunction));
    // Its port has another name now.
    assert_eq!(seats.press("c"), Some(Display::Flight));
}

#[test]
fn a_unit_that_was_named_has_its_place_from_the_beginning() {
    let mut seats = Seats::new([None, Some("a".to_string())], [true; 2]);
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
    let left = seats.hear(&news("a", What::Gone(None)));
    assert_eq!(left, [Did::Left(Display::MultiFunction)]);
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
    assert_eq!(seats.press("b"), None);
    // One without a place leaves nothing behind.
    assert_eq!(seats.hear(&news("b", What::Gone(None))), []);
}

#[test]
fn the_audio_panel_takes_no_place_of_a_display() {
    let mut seats = Seats::new([None, None], [true; 2]);
    let marker = audio_panel::Key::Marker;
    for (movement, does) in [
        (Movement::Press, audio_panel::Hand::Press(marker)),
        (Movement::Release, audio_panel::Hand::Release(marker)),
    ] {
        let spoken = What::Moved(Control::Key(Key::Marker), movement);
        let did = Did::Moved(Hand {
            on: Display::Flight,
            act: Act::Audio(does),
        });
        assert_eq!(seats.hear(&news("audio", spoken)), [did]);
    }
    assert_eq!(seats.taken, [None, None]);
    assert!(seats.idle.is_empty());
    // Its plug is pulled, once.
    assert_eq!(seats.hear(&news("other", What::Gone(None))), []);
    let gone = || news("audio", What::Gone(None));
    assert_eq!(seats.hear(&gone()), [Did::LeftAudio]);
    assert_eq!(seats.hear(&gone()), []);
}

/// One cable may bring the keys of a display and those of the audio panel. With its plug pulled both are gone, and the
/// place of the display is free.
#[test]
fn a_port_with_a_display_and_the_audio_panel_leaves_both() {
    let marker = Control::Key(Key::Marker);
    for (named, is_free) in [(None, true), (Some("a".to_string()), false)] {
        let mut seats = Seats::new([named, None], [true; 2]);
        let works = seats.press("a").or_else(|| seats.press("a"));
        assert_eq!(works, Some(Display::Flight));
        let did = seats.hear(&news("a", What::Moved(marker, Movement::Press)));
        assert!(matches!(did[..], [Did::Moved(_)]), "{did:?}");
        let gone = || news("a", What::Gone(None));
        assert_eq!(
            seats.hear(&gone()),
            [Did::Left(Display::Flight), Did::LeftAudio]
        );
        assert_eq!(seats.taken[0].is_none(), is_free);
        assert_eq!(seats.audio, None);
    }
}

/// Of the keys of an audio panel that a unit can send all work but those that this aircraft has no use for.
#[test]
fn the_keys_of_the_audio_panel_work_but_for_two() {
    let mut idle = Vec::new();
    for named in NAMES.iter().filter(|named| is_audio(named.control)) {
        let mut seats = Seats::new([None, None], [true; 2]);
        let pressed = What::Moved(named.control, Movement::Press);
        if seats.hear(&news("audio", pressed)).is_empty() {
            idle.push(named.name);
        }
    }
    assert_eq!(idle, ["BTN_DME", "BTN_ADF"]);
}

#[test]
fn a_control_that_does_nothing_yet_is_told_of_once() {
    let mut seats = Seats::new([Some("a".to_string()), None], [true; 2]);
    let idle = Control::Key(Key::HearDme);
    for _ in 0..2 {
        let pushed = What::Moved(idle, Movement::Press);
        assert_eq!(seats.hear(&news("a", pushed)), []);
    }
    // To let a key go is not to do nothing with it.
    seats.press("a");
    seats.hear(&news("a", What::Moved(ENTER, Movement::Release)));
    assert_eq!(seats.idle, [idle]);
}

#[test]
fn a_wrong_speed_is_told_of_once() {
    let mut seats = Seats::default();
    let port = "a".into();
    let told: Vec<_> = (1..100).filter(|_| seats.is_too_much(&port)).collect();
    assert_eq!(told, [5]);
}

/// The first unit that is touched has the display that it shows, and with both there again it is the one on the left.
#[test]
fn the_keys_of_a_lone_unit_work_what_it_shows() {
    let mut seats = Seats::new([None, None], [true; 2]);
    seats.show_alone(Some(Display::MultiFunction));
    assert_eq!(seats.press("a"), None);
    assert_eq!(seats.press("a"), Some(Display::MultiFunction));
    seats.show_alone(None);
    assert_eq!(seats.press("b"), Some(Display::Flight));
    for (shown, first) in [
        ([true, true], Display::Flight),
        ([false, true], Display::MultiFunction),
    ] {
        let mut seats = Seats::new([None, None], shown);
        seats.show_alone(Some(Display::Flight));
        seats.show_alone(None);
        assert_eq!(seats.press("a"), None);
        assert_eq!(seats.press("a"), Some(first));
    }
}

/// The lines of a unit count for its own time at its port.
#[test]
fn a_unit_does_not_answer_for_the_lines_of_another_one() {
    let mut seats = Seats::new([None, None], [true; 2]);
    let few = GARBLED - 1;
    for port in ["a", "b", "a", "b"].map(Arc::<str>::from) {
        for _ in 0..few {
            assert!(!seats.is_too_much(&port), "{port}");
        }
        seats.hear(&news(&port, What::Gone(None)));
    }
    // Also with both there, each has its own.
    let ports = ["a", "b"].map(Arc::<str>::from);
    for _ in 0..few {
        assert!(ports.iter().all(|port| !seats.is_too_much(port)));
    }
    assert!(ports.iter().all(|port| seats.is_too_much(port)));
    assert!(ports.iter().all(|port| !seats.is_too_much(port)));
}

/// Every `BTN_PAN_*` token from a hardware display unit reaches the deck's map-pointer actions end to end.
#[test]
fn the_pan_joystick_tokens_reach_the_deck_end_to_end() {
    use panel_link::{Heard, Unit};
    use sim1000_avionics::map::Toward;

    let mut seats = Seats::new([Some("a".to_string()), None], [true; 2]);
    let mut unit = Unit::new();
    let expected = [
        ("BTN_PAN_SYNC", Act::PushStick),
        ("BTN_PAN_UP", Act::TiltStick(Toward { right: 0, up: 1 })),
        ("BTN_PAN_DN", Act::TiltStick(Toward { right: 0, up: -1 })),
        ("BTN_PAN_LEFT", Act::TiltStick(Toward { right: -1, up: 0 })),
        ("BTN_PAN_RIGHT", Act::TiltStick(Toward { right: 1, up: 0 })),
    ];
    for (token, want) in expected {
        let down = format!("{token}=1");
        let Heard::Moved(pressed) = unit.hear(&down) else {
            panic!("{down} was not understood");
        };
        let did = seats.hear(&news("a", What::Moved(pressed.control, pressed.movement)));
        assert_eq!(
            did,
            [Did::Moved(Hand {
                on: Display::Flight,
                act: want,
            })],
            "{down}"
        );
        let up = format!("{token}=0");
        let Heard::Moved(released) = unit.hear(&up) else {
            panic!("{up} was not understood");
        };
        let did = seats.hear(&news("a", What::Moved(released.control, released.movement)));
        assert_eq!(
            did,
            [Did::Moved(Hand {
                on: Display::Flight,
                act: Act::ReleaseStick,
            })],
            "{up}"
        );
    }
}
