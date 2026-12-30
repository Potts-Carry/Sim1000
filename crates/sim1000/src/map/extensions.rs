// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines that prolong the runways of the airports in the flight plan.
//!
//! Their look is derived: measured in 02177-03b#tab-5-3, where they are dotted in black and white.

use sim1000_avionics::map::{Extensions, Line};

use super::marks::Thing;
use super::view::View;
use crate::colours::{BLACK, WHITE};

/// The dark line, and on it the white dashes: from one to the next, how long each is and how wide.
const DARK: f32 = 2.5;
const STEP: f32 = 6.0;
const DASH: [f32; 2] = [3.0, 1.5];

/// What is drawn of those that are seen.
pub(super) fn things<'a>(view: &View, extensions: &Extensions) -> Vec<Thing<'a>> {
    let mut things = Vec::new();
    for line in extensions.lines.iter().map(|ends| Line::Straight(*ends)) {
        for chain in view.whole(&line) {
            let dashes = view.beads(&chain, STEP);
            if dashes.is_empty() {
                continue;
            }
            let seen = view.cut(vec![chain]).into_iter();
            things.extend(seen.map(|chain| Thing::Leg(chain, DARK, BLACK)));
            things.push(Thing::Dashes(dashes, DASH, WHITE));
        }
    }
    things
}
