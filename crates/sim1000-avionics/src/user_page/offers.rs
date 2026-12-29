// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the menu and the softkeys of the page do.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;
use avionics_base::readings::Readings;
use avionics_base::time::Time;

use super::confirmed::Naming;
use super::{Field, Question, UserFault, Work, WorkField};
use crate::around::Around;
use crate::softkeys::levels::Row;
use crate::user_points::{Reference, UserPoint, UserPoints, nearest};

/// The softkey that puts the list away, and what it is called while the list is not there. Basis of that: assumed.
const HIDE: &str = "Hide LST";
const SHOW: &str = "Show LST";

/// An option of the menu, or a softkey, that can be chosen now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Offer {
    /// Enter the name of a new one.
    Create,
    /// Enter another name for this one.
    Rename(Ident),
    /// Put this one where the aircraft is.
    Move(Ident, LatLon),
    /// Write the reference of this one as its comment again.
    Describe(Ident),
    /// Put the list away, or show it again.
    TurnList,
    /// Open the window for how long a new one is kept.
    SetUp,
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
    /// What the option or the softkey with this label does, with the aircraft at a place. None: it cannot be chosen now.
    /// It is about the waypoint that the page shows; all of them are deleted only on the ground.
    pub(crate) fn offers(
        &self,
        label: &str,
        points: &UserPoints,
        (here, is_on_ground): (Option<LatLon>, bool),
    ) -> Option<Offer> {
        let has_any = !points.all().is_empty();
        let shown = || self.point(points);
        match label {
            "Create New User Waypoint" | "New" => Some(Offer::Create),
            "Rename User Waypoint" | "Rename" => Some(Offer::Rename(shown()?.ident)),
            "Use Present Position" => Some(Offer::Move(shown()?.ident, here?)),
            "Auto Comment" => {
                let point = shown().filter(|point| !point.reference.comment().is_empty())?;
                Some(Offer::Describe(point.ident))
            }
            "Delete User Waypoint" | "Delete" => Some(Offer::Ask(Question::Delete(shown()?.ident))),
            "Delete All User Waypoints" if has_any && is_on_ground => {
                Some(Offer::Ask(Question::DeleteAll))
            }
            HIDE => Some(Offer::TurnList),
            "Waypoint Setup" => Some(Offer::SetUp),
            _ => None,
        }
    }

    /// Does it. The entry of a new name begins empty, that of another one with the name that is there, and what was
    /// entered goes. One that is flown to keeps its name and its place, and the crew is told so. Basis of all: assumed.
    pub(crate) fn take(&mut self, offer: Offer, around: &mut Around<'_>) {
        self.drop_unconfirmed();
        match offer {
            Offer::Create => self.begin_name(None, Naming::Make),
            Offer::Rename(ident) | Offer::Move(ident, _) if around.active().has_own(ident) => {
                self.fault = Some(UserFault::Flown);
            }
            Offer::Rename(ident) => {
                self.chosen = Some(ident);
                self.begin_name(Some(ident), Naming::Rename(ident));
            }
            Offer::Move(ident, to) => put(ident, to, around),
            Offer::Describe(ident) => {
                if let Some(point) = around.points.get(ident).copied() {
                    around.points.replace(UserPoint {
                        comment: point.reference.comment(),
                        ..point
                    });
                }
            }
            Offer::TurnList => {
                self.is_list_hidden = !self.is_list_hidden;
                // There is no line left on which the cursor could stand.
                if let Some(cursor) = &mut self.cursor
                    && matches!(cursor.field, WorkField::Listed(_))
                {
                    cursor.field = WorkField::At(Field::Name);
                }
            }
            Offer::SetUp => self.storage = Some(*around.storage),
            Offer::Ask(question) => self.question = Some((question, true)),
        }
    }

    /// Names the softkey for the list by what it does now.
    pub(crate) fn name_key(&self, row: &mut Row) {
        if self.is_list_hidden {
            for key in row.iter_mut().flatten().filter(|key| key.label == HIDE) {
                key.label = SHOW;
            }
        }
    }
}

/// Puts a waypoint there, told as a new one is. One that was entered by its latitude and longitude stays so. Basis of
/// both: assumed.
fn put(ident: Ident, to: LatLon, around: &mut Around<'_>) {
    let Some(point) = around.points.get(ident).copied() else {
        return;
    };
    let reference = match point.reference {
        Reference::Place => Reference::Place,
        Reference::Distance(_) | Reference::Radials(_) => {
            Reference::Distance(nearest(to, around.database, around.variation()))
        }
    };
    around.points.replace(point.moved(reference, to));
}
