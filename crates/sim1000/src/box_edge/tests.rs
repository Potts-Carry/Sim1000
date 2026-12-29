// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::seen::{Seen, Shape, drawn};

/// The left, upper, right and lower side of each edge that is drawn like this one, in the order they are drawn.
pub(crate) fn edges(seen: &[Seen]) -> impl Iterator<Item = [f32; 4]> {
    let level = |colour| {
        let lines = seen.iter().filter_map(move |it| match &it.shape {
            Shape::Line(corners, _) if it.colour == colour => Some(corners),
            _ => None,
        });
        lines.filter_map(|corners| match corners[..] {
            [[from, y], [to, other]] if y == other => Some([from, to, y]),
            _ => None,
        })
    };
    let feet: Vec<_> = level(FOOT).collect();
    level(TOP).filter_map(move |[left, right, top]| {
        let foot = feet
            .iter()
            .find(|[from, to, y]| [*from, *to] == [left, right] && *y > top);
        foot.map(|[.., y]| [left, top, right, *y])
    })
}

/// It is as light at the top of a low box as of a high one, and grows darker down to the foot.
#[test]
fn it_runs_evenly_from_the_top_to_the_foot() {
    for high in [22.0, 101.7, 400.0] {
        let whole = Rect::new(100.0, 50.0, 300.0, high);
        let seen = drawn(|canvas| draw(canvas, whole, 6.0, 1.5));
        assert_eq!(
            edges(&seen).collect::<Vec<_>>(),
            [[106.0, 50.0, 394.0, 50.0 + high]]
        );
        let at = |share: f32| {
            let y = 50.0 + high * share;
            let on_it = seen.iter().find(|it| match &it.shape {
                Shape::Line(corners, 1.5) => {
                    let [first, last] = [corners[0], corners[corners.len() - 1]];
                    first[0] == 100.0 && last[0] == 100.0 && first[1] <= y && y <= last[1]
                }
                _ => false,
            });
            on_it.expect("a gap in the side").colour
        };
        // The figure with the lossless edge has these at a quarter, half and three quarters: a little either way.
        for (share, green) in [(0.3, 152), (0.5, 136), (0.7, 119)] {
            assert!(
                at(share).g.abs_diff(green) <= 4,
                "{high} {share}: {:?}",
                at(share)
            );
        }
        assert!(at(0.5).b > at(0.5).g && at(0.5).g > at(0.5).r);
    }
}

/// No corner of a box is larger than the box.
#[test]
fn a_low_box_has_round_ends() {
    let seen = drawn(|canvas| draw(canvas, Rect::new(0.0, 0.0, 100.0, 16.0), 12.0, 1.0));
    assert_eq!(edges(&seen).collect::<Vec<_>>(), [[8.0, 0.0, 92.0, 16.0]]);
    // Their middles lie in the box, whichever corner it is.
    let middles = seen.iter().filter_map(|it| match &it.shape {
        Shape::Arc(middle, radius, [start, _]) => Some((*middle, *radius, start.round())),
        _ => None,
    });
    let [left, right] = [[8.0, 8.0], [92.0, 8.0]];
    let corners = [
        (left, 8.0, -90.0),
        (right, 8.0, 0.0),
        (left, 8.0, 180.0),
        (right, 8.0, 90.0),
    ];
    assert_eq!(middles.collect::<Vec<_>>(), corners);
}
