// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// The autopilot learns by the number alone that this is another arc, or another end of the way down.
#[test]
fn a_number_stays_with_its_thing_and_another_thing_has_another_one() {
    let mut numbered = Numbered::default();
    assert_eq!(numbered.go_on(None), None);
    let first = numbered.go_on(Some('a'));
    assert!(first.is_some());
    assert_eq!(numbered.go_on(Some('a')), first);
    let second = numbered.go_on(Some('b'));
    assert!(second.is_some() && second != first);
    // The same one after it was gone is begun anew.
    assert_eq!(numbered.go_on(None), None);
    let third = numbered.go_on(Some('b'));
    assert!(third.is_some() && third != second);
}

/// What there is no room for is told once, and with the next step it is over.
#[test]
fn more_than_there_is_room_for_is_told_and_what_had_room_waits() {
    let of = crate::autopilot::installation::read(crate::autopilot::installation::OF_172S);
    let mut coupled = Coupled::default();
    coupled.press(AutopilotKey::Heading);
    assert!(coupled.asked.items().is_empty(), "there is no autopilot");
    coupled.install(of.unwrap().installation.checked().unwrap());
    for _ in 0..MOST {
        coupled.press(AutopilotKey::NoseUp);
    }
    assert_eq!(coupled.has_missed, None);
    coupled.press(AutopilotKey::Heading);
    assert!(coupled.has_missed.is_some());
    assert_eq!(coupled.asked.items(), [Asked::Key(Key::Wheel(1)); MOST]);
    coupled.forget(false);
    assert_eq!((coupled.asked.items().len(), coupled.has_missed), (0, None));
}
