// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The entry of a distance along the way, and the question whether such a point goes.

use sim1000_avionics::plan_work::PlanWindow::Along;

use super::*;
use crate::colours::CYAN;

/// The window over the page while the distance is entered from a point, after these hands.
fn entered(acts: &[Act]) -> PlanWindow {
    let mut deck = Box::<Deck>::default();
    let mut points = UserPoints::default();
    for (ident, north) in [("A", 1.0), ("B", 2.0)] {
        assert!(points.add(UserPoint {
            ident: name(ident),
            at: LatLon::new(north, 0.1),
            reference: Reference::Place,
            comment: Comment::new("").unwrap(),
            is_temporary: false,
        }));
    }
    deck.take_user_points(&points);
    let enter = |letter| [Act::SmallFms(letter), Act::Enter];
    let to_the_plan = [Act::FlightPlan, Act::PushFms];
    let begin = [Act::LargeFms(-1), Act::Softkey(9)];
    let hands = [&to_the_plan[..], &enter(2), &enter(3), &begin, acts].concat();
    let mut now = Time::START;
    for act in hands {
        now = now.after(core::time::Duration::from_millis(20));
        let hands = [Hand {
            on: Display::MultiFunction,
            act,
        }];
        let handed = HandedOver::new(Events::new().last(), &Readings::NONE);
        deck.step(now, handed, &hands, &EmptyNavDb).unwrap();
    }
    let right = deck.multi_function_display().unwrap();
    right.unit.shown().plan.unwrap().window.unwrap()
}

/// The name of the point stands before the entry and the unit behind it, all in the middle of the window.
///
/// [2: FPL-131]
#[test]
fn a_distance_is_entered_beside_the_name_of_its_point() {
    let window = entered(&[Act::LargeFms(1), Act::SmallFms(1)]);
    let Along { of, nm, .. } = window else {
        panic!("{window:?}");
    };
    assert_eq!(nm.number(), -100);
    for is_dark in [false, true] {
        for seen in both(Along { of, nm, is_dark }) {
            let white = all(&seen, WHITE);
            let title = "Create ATK Offset Waypoint";
            assert!(white.contains(&title.to_owned()), "{white:?}");
            assert!(white.contains(&"B ".to_owned()), "{white:?}");
            let lit: &[&str] = if is_dark { &[] } else { &["1"] };
            assert_eq!(all(&seen, BLACK), lit);
            // It is all in one line, on which the smaller letters of the unit stand with their middle lower.
            let of = texts(&seen, WHITE).into_iter();
            let y = of.last().unwrap().1[1];
            let mut line = texts(&seen, CYAN);
            line.retain(|(_, at)| (0.0..3.0).contains(&(at[1] - y)));
            assert_eq!(line.len(), 5 - lit.len(), "{line:?}");
        }
    }
}

/// [2: FPL-132]
#[test]
fn the_crew_is_asked_whether_such_a_point_goes() {
    for (is_yes, lit) in [(true, "OK"), (false, "Cancel")] {
        let what = PlanQuestion::RemoveAlong;
        for seen in both(PlanWindow::Question { what, is_yes }) {
            let white = all(&seen, WHITE);
            for words in ["Remove VNAV along-track", "waypoint"] {
                assert!(white.contains(&words.to_owned()), "{white:?}");
            }
            assert_eq!(all(&seen, BLACK), [lit]);
        }
    }
}
