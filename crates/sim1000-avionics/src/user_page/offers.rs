// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the menu of the page does.
//!
//! Not here yet: whether a new waypoint goes with the power or stays, for which the menu has a window.

use avionics_base::readings::Readings;
use avionics_base::time::Time;

use super::{Entry, Field, Question, Work, WorkCursor, WorkField};
use crate::user_points::UserPoints;

/// An option of the menu that can be chosen now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Offer {
    /// Enter the name of a new one.
    Create,
    /// Ask one of the questions about deleting.
    Ask(Question),
}

/// Whether the aircraft is known to stand on the ground. While it is not known it counts as in flight, which is
/// assumed.
pub(crate) fn is_on_ground(readings: &Readings<'_>, now: Time) -> bool {
    let airframe = readings.airframe.map(|told| told.read_at(now));
    airframe.unwrap_or_default().on_ground.known() == Some(true)
}

impl Work {
    /// What the option with this label does. None: it cannot be chosen now. The one is deleted that the page
    /// shows, and all of them only on the ground.
    pub(crate) fn offers(
        &self,
        label: &str,
        points: &UserPoints,
        is_on_ground: bool,
    ) -> Option<Offer> {
        let has_any = !points.all().is_empty();
        match label {
            "Create New User Waypoint" => Some(Offer::Create),
            "Delete User Waypoint" => {
                let shown = self.point(points)?.ident;
                Some(Offer::Ask(Question::Delete(shown)))
            }
            "Delete All User Waypoints" if has_any && is_on_ground => {
                Some(Offer::Ask(Question::DeleteAll))
            }
            _ => None,
        }
    }

    /// Does it. The entry of a new name begins empty, and what is entered goes with a question. Basis of both:
    /// assumed.
    pub(crate) fn take(&mut self, offer: Offer) {
        (self.fault, self.changing) = (None, None);
        match offer {
            Offer::Create => {
                self.question = None;
                self.cursor = Some(WorkCursor {
                    field: WorkField::At(Field::Name),
                    entry: Some(Entry::of(None)),
                    is_new: true,
                });
            }
            Offer::Ask(question) => {
                if let Some(cursor) = &mut self.cursor {
                    cursor.entry = None;
                }
                self.question = Some((question, true));
            }
        }
    }
}
