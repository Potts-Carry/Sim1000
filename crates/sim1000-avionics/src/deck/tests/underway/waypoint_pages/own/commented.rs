// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What is written about a waypoint of the crew: by the system from its reference, or by the crew.

use super::*;
use crate::user_points::Comment;

impl Crew {
    fn comment(&self) -> String {
        self.point().comment.as_str().to_owned()
    }

    /// Turns the letter at this place of the comment by so many clicks, and confirms that.
    fn turn_letter(&mut self, place: i8, clicks: i8) {
        self.go_to(Field::Comment);
        // The first click opens the comment and turns its first letter, which the second one takes back.
        self.work(&[Act::SmallFms(1), Act::SmallFms(-1)]);
        self.work(&[Act::LargeFms(place), Act::SmallFms(clicks)]);
        self.work(&[Act::Enter]);
    }
}

/// [2: WPT-088] [2: WPT-126]
#[test]
fn the_system_writes_the_reference_in_whole_numbers() {
    let mut crew = Crew::with_own("A");
    assert_eq!(crew.comment(), "TOP160 / 60");
    for (radial, distance, written) in [
        ("0704", "0124", "TOP070 / 12"),
        ("0705", "0125", "TOP071 / 13"),
        // North is 360 on either side of it.
        ("3596", "0004", "TOP360 / 0"),
        ("0004", "9999", "TOP360 / 1000"),
        ("0005", "9994", "TOP001 / 999"),
    ] {
        crew.go_to(Field::Radial(0));
        crew.figures(radial);
        crew.figures(distance);
        assert_eq!(crew.comment(), written);
    }
}

/// [2: WPT-126]
#[test]
fn two_radials_are_written_and_a_latitude_is_not() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1)]);
    crew.go(4, Field::Station(1));
    crew.look_for("HORRO");
    assert_eq!(crew.comment(), "TOP160 / HORRO197");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(2), Act::Enter]);
    assert_eq!(crew.point().reference, Reference::Place);
    assert_eq!(crew.comment(), "");
    // Back to a reference it is written again.
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1), Act::Enter]);
    assert!(crew.comment().starts_with("TOP"), "{}", crew.comment());
}

/// [2: WPT-126]
#[test]
fn what_the_crew_has_written_stays_when_the_place_changes() {
    let mut crew = Crew::with_own("A");
    crew.turn_letter(0, 1);
    assert_eq!(crew.comment(), "UOP160 / 60");
    assert_eq!(crew.own_cursor().field, Field::Comment);
    crew.go_to(Field::Radial(0));
    crew.figures("0705");
    assert_eq!(crew.told().0.tenths, 705);
    assert_eq!(crew.comment(), "UOP160 / 60");
}

/// The letters go round, with the stroke that the system writes among them, and there is room for 25.
///
/// [2: WPT-127] [2: WPT-089 limit]
#[test]
fn the_crew_changes_the_comment_letter_by_letter() {
    let mut crew = Crew::with_own("A");
    crew.turn_letter(7, 1);
    assert_eq!(crew.comment(), "TOP160   60");
    crew.turn_letter(7, -1);
    assert_eq!(crew.comment(), "TOP160 / 60");
    crew.turn_letter(7, -1);
    assert_eq!(crew.comment(), "TOP160 9 60");
    // Beyond the last place there is none.
    crew.turn_letter(100, 1);
    assert_eq!(crew.comment(), "TOP160 9 60             A");
    assert_eq!(crew.comment().len(), 25);
}

/// [2: WPT-127]
#[test]
fn what_is_not_confirmed_is_not_written() {
    for back in [
        &[Act::Clear][..],
        &[Act::PushFms, Act::PushFms],
        // Another window opens over the page, and the cursor stays.
        &[Act::DirectTo, Act::DirectTo],
    ] {
        let mut crew = Crew::with_own("A");
        crew.go_to(Field::Comment);
        crew.work(&[Act::SmallFms(1), Act::LargeFms(1)]);
        let entry = crew.own_cursor().comment.unwrap();
        assert_eq!((&entry.letters[..3], entry.place), (&b"UOP"[..], 1));
        assert_eq!(crew.comment(), "TOP160 / 60");
        crew.work(back);
        assert_eq!(crew.own_cursor().comment, None);
        assert_eq!(crew.own().question, None);
        crew.work(&[Act::Enter]);
        assert_eq!(crew.comment(), "TOP160 / 60");
    }
}

/// The comment lies between the kind of the reference and its fields.
///
/// [2: WPT-126] [2: WPT-127]
#[test]
fn a_comment_can_be_written_while_the_reference_is_changed() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1)]);
    crew.go(1, Field::Comment);
    crew.work(&[Act::SmallFms(1), Act::Enter]);
    assert_eq!(crew.comment(), "UOP160 / 60");
    assert_eq!(crew.own().form.unwrap().kind, ReferenceKind::Radials);
    crew.go(3, Field::Station(1));
    crew.look_for("HORRO");
    assert!(matches!(crew.point().reference, Reference::Radials(_)));
    assert_eq!(crew.comment(), "UOP160 / 60");
}

/// On the comment too it takes back what the fields have and the waypoint has not, before anything is asked.
#[test]
fn the_key_that_takes_back_drops_a_changed_reference() {
    let mut crew = Crew::with_own("A");
    crew.go_to(Field::Kind);
    crew.work(&[Act::SmallFms(-1)]);
    crew.go(1, Field::Comment);
    assert_eq!(crew.own().form.unwrap().kind, ReferenceKind::Radials);
    crew.work(&[Act::Clear]);
    assert_eq!(crew.own().form.unwrap().kind, ReferenceKind::Distance);
    assert_eq!(crew.own().question, None);
}

/// The other display works on the same waypoints.
#[test]
fn a_comment_for_a_waypoint_that_has_gone_is_none() {
    for ends in [Act::Enter, Act::LargeFms(1), Act::SmallFms(1), Act::Clear] {
        let mut crew = Crew::with_own("A");
        crew.go_to(Field::Comment);
        crew.work(&[Act::SmallFms(1)]);
        crew.flight.deck.counted.points.delete_all();
        crew.work(&[]);
        assert_eq!(crew.own_cursor().comment, None);
        crew.work(&[ends]);
        // The large ring goes to another field at once.
        if ends == Act::LargeFms(1) {
            assert_ne!(crew.own_cursor().field, Field::Comment);
        }
        crew.work(&[Act::Enter]);
        assert!(crew.flight.deck.user_points().all().is_empty(), "{ends:?}");
    }
}

/// [2: WPT-127]
#[test]
fn a_comment_leaves_a_waypoint_as_temporary_as_it_was() {
    let mut crew = Crew::with_own("A");
    let name = crew.point().ident;
    for is_temporary in [true, false] {
        crew.flight.deck.counted.points.turn_temporary(name);
        crew.turn_letter(0, 1);
        assert_eq!(crew.point().is_temporary, is_temporary);
    }
}

/// A host can keep letters that no knob has here. They are not taken for the end of the comment.
///
/// [2: WPT-127 limit]
#[test]
fn a_comment_with_other_letters_is_changed_letter_by_letter() {
    let mut crew = Crew::with_own("A");
    let point = crew.point();
    let comment = Comment::new("B\u{c4}CKER\u{fc}\t").unwrap();
    assert!(
        crew.flight
            .deck
            .counted
            .points
            .replace(UserPoint { comment, ..point })
    );
    crew.turn_letter(2, 1);
    assert_eq!(crew.comment(), "B?DKER??");
    crew.turn_letter(1, 1);
    assert_eq!(crew.comment(), "BADKER??");
}
