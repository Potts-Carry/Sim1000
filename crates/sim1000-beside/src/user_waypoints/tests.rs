// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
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
