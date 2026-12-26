// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The identification of the flight in the window.

use super::*;

/// The window with the cursor on it, where two letters are entered.
const ENTERED: [Act; 5] = [
    PRESS,
    Act::LargeFms(20),
    Act::SmallFms(1),
    Act::LargeFms(1),
    Act::SmallFms(2),
];

/// What counts, and what is being entered.
fn id(acts: &[&[Act]]) -> (String, Option<String>) {
    let id = after(&acts.concat()).settings.flight_id;
    let entry = id.entry.map(|entry| entry.letters.written().into());
    (id.letters.written().into(), entry)
}

fn is(set: &str, entry: Option<&str>) -> (String, Option<String>) {
    (set.into(), entry.map(String::from))
}

/// [2: CNS-140 normal]
#[test]
fn it_is_the_last_field_and_the_enter_key_completes_it() {
    let on = [PRESS, Act::LargeFms(8), Act::SmallFms(1), Act::LargeFms(1)];
    assert_eq!(field(&on), Some(Field::MinimumFeet));
    let beyond = [&on[..], &[Act::LargeFms(1)]].concat();
    assert_eq!(field(&beyond), Some(Field::FlightId));
    assert_eq!(field(&ENTERED), Some(Field::FlightId));
    assert_eq!(id(&[&ENTERED]), is("", Some("AB")));
    let done = [&ENTERED[..], &[Act::Enter]].concat();
    assert_eq!(id(&[&done]), is("AB", None));
    assert_eq!(field(&done), Some(Field::FlightId));
    // Now the large ring goes back to the other fields.
    let left = [&done[..], &[Act::LargeFms(-1)]].concat();
    assert_eq!(field(&left), Some(Field::Minimum));
    assert_eq!(speeds(&left), FIRST);
}

/// [2: CNS-142] [2: PFD-263]
#[test]
fn what_is_not_confirmed_is_lost() {
    let begun: [&[Act]; 3] = [&ENTERED, &[Act::Enter], &[Act::SmallFms(1)]];
    assert_eq!(id(&begun), is("AB", Some("BB")));
    for act in [Act::Clear, PRESS, Act::Menu] {
        let [first, second, third] = begun;
        let acts = [first, second, third, &[act]];
        assert_eq!(id(&acts), is("AB", None), "{act:?}");
        let is_open = field(&acts.concat()).is_some();
        assert_eq!(is_open, act != PRESS, "{act:?}");
    }
}
