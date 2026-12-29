// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew writes about a waypoint, letter by letter as about a flight plan. Basis: assumed, for the guide has the
//! small ring make the changes and does not say how.

use super::{Field, Work, WorkField};
use crate::plan_comment::CommentEntry;
use crate::user_points::{UserPoint, UserPoints};

impl Work {
    /// The waypoint about which is written, while the cursor stands on its comment.
    pub(super) fn commented(&self, points: &UserPoints) -> Option<UserPoint> {
        let is_here = self.cursor?.field == WorkField::At(Field::Comment);
        points.get(self.chosen.filter(|_| is_here)?).copied()
    }

    /// Goes to another letter. False: nothing is being written.
    pub(super) fn large_in_comment(&mut self, clicks: i8, points: &UserPoints) -> bool {
        self.comment = self.comment.filter(|_| self.commented(points).is_some());
        let entry = self.comment.as_mut();
        entry.map(|entry| entry.go(clicks)).is_some()
    }

    /// Chooses another letter. The first click opens what is there, and turns its first letter. False: the cursor is
    /// elsewhere.
    pub(super) fn small_in_comment(&mut self, clicks: i8, points: &UserPoints) -> bool {
        let Some(point) = self.commented(points) else {
            self.comment = None;
            return false;
        };
        let open = || CommentEntry::of_waypoint(&point.comment);
        self.comment.get_or_insert_with(open).turn(clicks);
        true
    }

    /// Takes over what was written. False: nothing was.
    pub(super) fn enter_comment(&mut self, points: &mut UserPoints) -> bool {
        let entry = self.comment.take();
        let written = entry.zip(self.commented(points)).map(|(entry, point)| {
            points.replace(UserPoint {
                comment: entry.comment(),
                ..point
            })
        });
        written.is_some()
    }
}
