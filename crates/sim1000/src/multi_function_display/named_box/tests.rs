// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::BOX_GROUND;
use crate::seen::{Seen, areas};

/// The left, upper, right and lower edge of each box, in the order they are drawn.
pub(in crate::multi_function_display) fn boxes(seen: &[Seen]) -> impl Iterator<Item = [f32; 4]> {
    let edges = areas(seen, BOX_GROUND).into_iter().map(|corners| {
        let nothing = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        corners
            .iter()
            .fold(nothing, |[left, top, right, foot], at| {
                let [x, y] = *at;
                [left.min(x), top.min(y), right.max(x), foot.max(y)]
            })
    });
    // A strip of the ground also lies behind the lower half of the name.
    edges.filter(|[_, top, _, foot]| foot - top > 10.0)
}
