// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::navdata::PointKind;
use sim1000_avionics::user_points::{FARTHEST, Radial, Reference};

use super::*;
use crate::folder::Folder;

const TWO: &str = "BARN 38.25 -94.1 OLD FARM\nCREEK -5.5 7\n";

/// Waypoints of these names, all at one place.
fn points(names: &[(&str, bool)]) -> UserPoints {
    let mut points = UserPoints::default();
    for (name, is_temporary) in names {
        assert!(points.add(UserPoint {
            ident: Ident::new(name).unwrap(),
            at: LatLon::new(38.1, -94.3),
            reference: Reference::Place,
            comment: Comment::EMPTY,
            is_temporary: *is_temporary,
        }));
    }
    points
}

/// [2: WPT-059 normal]
#[test]
fn the_waypoints_of_a_file_are_there_and_go_back_as_they_were() {
    let folder = Folder::new("points");
    let file = folder.file("points");
    std::fs::write(&file, TWO).unwrap();
    let mut kept = UserWaypoints::read_blocking(Some(&file)).unwrap();
    let [barn, creek] = kept.kept().all() else {
        panic!("two of them");
    };
    assert_eq!(barn.at, LatLon::new(38.25, -94.1));
    assert_eq!(barn.comment.as_str(), "OLD FARM");
    assert_eq!(
        (creek.ident.as_str(), creek.comment.as_str()),
        ("CREEK", "")
    );
    assert_eq!(written(kept.kept()), TWO);

    // One more, which is written at once, and nothing stays beside the file.
    let mut more = kept.kept().clone();
    let another = points(&[("A1", false)]);
    assert!(more.add(another.all()[0]));
    kept.go_on_blocking(&more);
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text, format!("A1 38.1 -94.3\n{TWO}"));
    assert_eq!(folder.count(), 1);
}

/// [2: WPT-063]
#[test]
fn the_temporary_ones_are_left_out() {
    let folder = Folder::new("temporary");
    let file = folder.file("points");
    let mut kept = UserWaypoints::read_blocking(Some(&file)).unwrap();
    kept.go_on_blocking(&points(&[("A", true)]));
    // There is nothing to write.
    assert_eq!(folder.count(), 0);
    kept.go_on_blocking(&points(&[("A", true), ("B", false)]));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "B 38.1 -94.3\n");
}

#[test]
fn a_file_that_cannot_be_written_is_tried_again() {
    let folder = Folder::new("again");
    let inside = folder.file("not-there-yet");
    let file = inside.join("points");
    let mut kept = UserWaypoints::read_blocking(Some(&file)).unwrap();
    kept.go_on_blocking(&points(&[("A", false)]));
    assert_eq!(folder.count(), 0);
    std::fs::create_dir(&inside).unwrap();
    kept.keep_blocking();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "A 38.1 -94.3\n");
    // What it holds is not written once more.
    std::fs::write(&file, "by hand").unwrap();
    kept.keep_blocking();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "by hand");

    let mut none = UserWaypoints::read_blocking(None).unwrap();
    none.go_on_blocking(&points(&[("A", false)]));
    assert_eq!(none.kept().all().len(), 1);
}

/// [2: WPT-059 invalid]
#[test]
fn a_file_with_something_else_is_refused_and_left_alone() {
    let folder = Folder::new("no-points");
    let file = folder.file("letter");
    for wrong in [
        "a letter",
        "",
        "barn 1 2",
        "BARNYARD 1 2",
        "FARM 1",
        "FARM 91 2",
        "FARM NaN 2",
        "BARN 1 2",
        "FARM 1 2 ABOUT THIRTY LETTERS OF COMMENT",
    ] {
        let text = format!("{TWO}{wrong}\n");
        std::fs::write(&file, &text).unwrap();
        let refused = UserWaypoints::read_blocking(Some(&file));
        assert!(
            matches!(refused, Err(UserWaypointsError::Line(_, 3))),
            "{wrong}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    }
    let a_folder = UserWaypoints::read_blocking(Some(&folder.0));
    assert!(matches!(a_folder, Err(UserWaypointsError::Read(..))));
}

/// A waypoint of this name, told from others.
fn told(name: &str, reference: Reference, comment: &str) -> UserPoint {
    UserPoint {
        ident: Ident::new(name).unwrap(),
        at: LatLon::new(38.1, -94.3),
        reference,
        comment: Comment::new(comment).unwrap(),
        is_temporary: false,
    }
}

fn radial(name: &str, kind: PointKind, tenths: u16) -> Radial {
    Radial {
        ident: Ident::new(name).unwrap(),
        kind,
        at: LatLon::new(39.137_25, -95.549),
        tenths,
    }
}

#[test]
fn a_reference_is_kept_with_its_waypoint() {
    let top = radial("TOP", PointKind::Vor, 2_203);
    let kinds = [
        PointKind::Airport,
        PointKind::Ndb,
        PointKind::Fix,
        PointKind::VisualPoint,
        PointKind::User,
    ];
    let mut all = vec![
        told("A", Reference::Distance(Some((top, 1_148))), "TOP220 / 115"),
        told("B", Reference::Distance(None), "OF NOWHERE"),
        told("C", Reference::Place, "[RAD/DIS OF"),
        told("D", Reference::Distance(Some((top, FARTHEST))), ""),
    ];
    for (name, kind) in ["E", "F", "G", "H", "I"].into_iter().zip(kinds) {
        let both = [radial("KC-7", kind, 0), radial("MCI", kind, 3_599)];
        all.push(told(name, Reference::Radials(both), ""));
    }
    let mut points = UserPoints::default();
    assert!(all.iter().all(|point| points.add(*point)));
    let text = written(&points);
    let first = "A 38.1 -94.3 [RAD/DIS TOP VOR 39.13725 -95.549 220.3 114.8] TOP220 / 115\n\
        B 38.1 -94.3 [RAD/DIS] OF NOWHERE\nC 38.1 -94.3 [RAD/DIS OF\n";
    assert!(text.starts_with(first), "{text}");

    let folder = Folder::new("references");
    let file = folder.file("points");
    std::fs::write(&file, &text).unwrap();
    let kept = UserWaypoints::read_blocking(Some(&file)).unwrap();
    assert_eq!(kept.kept().all(), all);
}

/// What the file could not take back would make the crew lose all of them.
#[test]
fn a_reference_that_no_line_can_have_is_left_out() {
    for (name, kind) in [
        ("A B", PointKind::Vor),
        ("A]B", PointKind::Vor),
        ("", PointKind::Vor),
        ("TOP", PointKind::City),
    ] {
        let from = radial(name, kind, 10);
        for reference in [
            Reference::Distance(Some((from, 10))),
            Reference::Radials([radial("MCI", PointKind::Vor, 20), from]),
        ] {
            let mut points = UserPoints::default();
            assert!(points.add(told("A", reference, "HOME")));
            assert_eq!(written(&points), "A 38.1 -94.3 HOME\n", "{name}");
        }
    }
}

/// Brackets with something else in them are what a person has written about the waypoint, if they have room there.
#[test]
fn only_a_whole_reference_is_one() {
    for wrong in [
        "[RAD/DIS TOP]",
        "[RAD/DIS] ",
        "[LAT/LON]",
        "[]",
        "[RAD/DIS",
        "[RAD/DIS T VOR 1 2 3.0]",
        "[RAD/RAD T VOR 1 2 3.0]",
    ] {
        let point = read(&format!("A 1 2 {wrong}")).unwrap();
        let is_one = wrong == "[RAD/DIS] ";
        assert_eq!(point.reference == Reference::Distance(None), is_one);
        assert_eq!(point.comment.is_empty(), is_one, "{wrong}");
    }
    for beyond in [
        "RAD/DIS TOP VOR 39.1 -95.5 360.0 114.8",
        "RAD/DIS TOP VOR 39.1 -95.5 220.3 1000.0",
        "RAD/DIS TOP VOR 91.1 -95.5 220.3 114.8",
        "RAD/DIS TOP VOR 39.1 -95.5 220.35 114.8",
        "RAD/DIS TOP VOR 39.1 -95.5 +20.3 114.8",
        "RAD/DIS TOP ILS 39.1 -95.5 220.3 114.8",
        "RAD/DIS TOP VOR 39.1 -95.5 220.3 114.8 9",
    ] {
        assert_eq!(read(&format!("A 1 2 [{beyond}]")), None, "{beyond}");
    }
}
