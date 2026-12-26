// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is told and for how long, with times that are handed in.

use std::num::NonZeroU64;
use std::time::UNIX_EPOCH;

use cockpit_link::Control;

use super::*;

/// So many milliseconds after the key.
fn at(millis: u64) -> Stamp {
    Stamp(UNIX_EPOCH + Duration::from_secs(10) + Duration::from_millis(millis))
}

/// The instants, with a softkey of the left display heard at 0.
fn after_a_key() -> Instants {
    let mut instants = Instants::default();
    instants.begin();
    let hand = Hand {
        place: Place::LEFT,
        control: Control::Softkey(2),
        movement: Movement::Press,
    };
    instants.hand(Display::Flight, &hand, at(0));
    assert_eq!(instants.take().len(), 1);
    instants
}

const fn shows(number: u64, steps: u64) -> Shown<'static> {
    Shown::Picture {
        size: [0, 0],
        rgba: &[],
        number,
        steps,
    }
}

/// The left display draws `number`, which it did not show before, from `began` to `ready`.
fn draw(instants: &mut Instants, number: u64, steps: u64, [began, ready]: [u64; 2]) {
    let before = number.checked_sub(1);
    let times = [at(began), at(ready)];
    instants.picture(Display::Flight, times, before, &shows(number, steps));
}

fn send(instants: &mut Instants, place: Place, deck: u64, [began, ended]: [u64; 2]) {
    instants.sent(&Sent {
        place,
        deck,
        link: NonZeroU64::MIN,
        began: at(began),
        ended: at(ended),
    });
}

/// The lines without the seconds before the key.
fn lines(instants: &mut Instants) -> Vec<String> {
    let lines = instants.take().into_iter();
    lines
        .map(|line| line.replacen("instant 1", "", 1))
        .collect()
}

#[test]
fn a_sending_that_takes_three_seconds_is_told_to_its_end() {
    let mut instants = after_a_key();
    instants.step(Display::Flight, Some(5), at(20));
    draw(&mut instants, 7, 5, [21, 40]);
    send(&mut instants, Place::LEFT, 7, [1_500, 4_500]);
    let expected = [
        "0020.000 step 5 taken on the left display",
        "0021.000 picture 7 of step 5 begun for the left display",
        "0040.000 picture 7 of step 5 read back for the left display",
        "1500.000 picture 7 as 1 begun to send for the left display",
        "4500.000 picture 7 as 1 sent for the left display",
    ];
    assert_eq!(lines(&mut instants), expected);
    // It is over. A cockpit that asks for the whole picture gets the same again, which comes of no key.
    send(&mut instants, Place::LEFT, 7, [4_600, 4_700]);
    assert_eq!(lines(&mut instants), Vec::<String>::new());
}

/// The second decides only what is begun: a step within it gets its picture, a later one is not told.
#[test]
fn a_step_that_was_told_gets_its_picture_and_a_later_one_is_not_told() {
    let mut instants = after_a_key();
    instants.step(Display::Flight, Some(5), at(999));
    // A picture of an earlier step does not show it.
    draw(&mut instants, 6, 4, [1_100, 1_200]);
    draw(&mut instants, 7, 6, [2_000, 3_000]);
    let told = lines(&mut instants);
    assert_eq!(told.len(), 3, "{told:?}");
    assert!(told[1].starts_with("2000.000 picture 7 of step 6 begun"));
    instants.step(Display::Flight, Some(7), at(1_000));
    draw(&mut instants, 8, 7, [3_100, 3_200]);
    assert_eq!(lines(&mut instants), Vec::<String>::new());
}

/// A step that changes nothing is shown by the picture that stands, and one before a dark display by none. A
/// picture that comes later does not belong to it.
#[test]
fn a_step_without_a_new_picture_is_over() {
    for shown in [shows(3, 5), Shown::Dark] {
        let mut instants = after_a_key();
        instants.step(Display::Flight, Some(5), at(20));
        instants.picture(Display::Flight, [at(21), at(22)], Some(3), &shown);
        assert_eq!(lines(&mut instants).len(), 1);
        draw(&mut instants, 4, 60, [1_100, 1_200]);
        assert_eq!(lines(&mut instants), Vec::<String>::new(), "{shown:?}");
    }
}

#[test]
fn a_picture_that_is_replaced_is_told_with_the_one_in_its_place() {
    let mut instants = after_a_key();
    draw(&mut instants, 7, 5, [21, 40]);
    draw(&mut instants, 8, 6, [41, 60]);
    draw(&mut instants, 9, 90, [2_000, 2_010]);
    assert_eq!(lines(&mut instants).len(), 4);
    // The one before them was still under way when they came, and the other display has nothing to do with it.
    send(&mut instants, Place::LEFT, 6, [10, 2_990]);
    send(&mut instants, Place::RIGHT, 9, [10, 20]);
    assert_eq!(lines(&mut instants), Vec::<String>::new());
    send(&mut instants, Place::LEFT, 9, [3_000, 3_005]);
    let expected = [
        "3000.000 picture 7 never sent, but 9, for the left display",
        "3000.000 picture 8 never sent, but 9, for the left display",
        "3000.000 picture 9 as 1 begun to send for the left display",
        "3005.000 picture 9 as 1 sent for the left display",
    ];
    assert_eq!(lines(&mut instants), expected);
}

#[test]
fn only_so_many_pictures_are_followed() {
    let mut instants = after_a_key();
    for number in 1..=65 {
        draw(&mut instants, number, number, [number, number]);
    }
    let told = lines(&mut instants);
    assert_eq!(told.len(), 131);
    assert_eq!(
        told.last().unwrap(),
        "0065.000 picture 1 given up for the left display"
    );
    send(&mut instants, Place::LEFT, 1, [70, 80]);
    assert_eq!(lines(&mut instants), Vec::<String>::new());
    send(&mut instants, Place::LEFT, 65, [81, 82]);
    assert_eq!(lines(&mut instants).len(), 65);
}

/// Nothing is told of what was begun before the key, as after a clock that was set back.
#[test]
fn what_was_before_the_key_is_not_told() {
    let mut instants = after_a_key();
    instants.pressed = Some((Display::Flight, at(500)));
    instants.step(Display::Flight, Some(5), at(499));
    assert_eq!(lines(&mut instants), Vec::<String>::new());
}
