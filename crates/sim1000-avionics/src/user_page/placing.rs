// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew does in the fields that say where a waypoint is.
//!
//! The key that confirms takes over the field at the cursor, which goes on to the next one. As soon as a place follows
//! from all of them the waypoint is there; until then it stays where it was, and what was entered goes when the cursor
//! leaves these fields. Basis: assumed, for the guide has the key accept the changes and does not say of how many
//! fields.

use avionics_base::navdata::PointKind;
use avionics_base::readings::Degrees;
use avionics_plan::Here;

use super::fields::Field;
use super::form::Form;
use super::seek::{Seek, Sought};
use super::{UserFault, Work, WorkField};
use crate::around::Around;
use crate::dead_reckoning::Placed;
use crate::plan_work::PlanWindow;
use crate::setup::PositionFormat;
use crate::setup_page::NumberEntry;
use crate::user_points::{NoPlace, UserPoint, UserPoints};

/// What is entered in one of the fields.
#[expect(
    clippy::large_enum_variant,
    reason = "nothing here allocates, and there is one entry at a time"
)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Entered {
    #[default]
    Nothing,
    Number(NumberEntry),
    Seek(Seek),
}

/// The fields while they say something else than the waypoint, and what is entered in one of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Changing {
    form: Form,
    entered: Entered,
}

impl From<NoPlace> for UserFault {
    fn from(why: NoPlace) -> Self {
        match why {
            NoPlace::NoVariation => Self::NoVariation,
            NoPlace::NoCrossing => Self::NoCrossing,
        }
    }
}

impl Work {
    /// The field of the reference on which the cursor stands, and the waypoint that it is about.
    fn place_field(&self, points: &UserPoints) -> Option<(Field, UserPoint)> {
        match self.cursor?.field {
            WorkField::At(field) if field.is_of_the_reference() => {
                Some((field, *points.get(self.chosen?)?))
            }
            _ => None,
        }
    }

    /// What the crew changes. None also when the waypoint has gone in between: the other display can delete it.
    fn changed(&self, points: &UserPoints) -> Option<&Changing> {
        points.get(self.chosen?)?;
        self.changing.as_ref()
    }

    /// Drops what the crew changes of a waypoint that has gone.
    fn forget_gone(&mut self, points: &UserPoints) {
        if self.changed(points).is_none() {
            self.changing = None;
        }
    }

    /// What the fields have of the chosen waypoint.
    pub(super) fn form(&self, points: &UserPoints) -> Option<Form> {
        let changing = self.changed(points).map(|changing| changing.form);
        changing.or_else(|| Some(Form::of(points.get(self.chosen?)?)))
    }

    /// The number that is being entered.
    pub(super) fn number(&self, points: &UserPoints) -> Option<NumberEntry> {
        match self.changed(points)?.entered {
            Entered::Number(entry) => Some(entry),
            Entered::Nothing | Entered::Seek(_) => None,
        }
    }

    /// The window in which a waypoint is looked for.
    pub(super) fn window(
        &self,
        points: &UserPoints,
        ground: Placed<(Here, Option<Degrees>)>,
        is_dark: bool,
    ) -> Option<PlanWindow> {
        match &self.changed(points)?.entered {
            Entered::Seek(seek) => Some(seek.window(ground, is_dark)),
            Entered::Nothing | Entered::Number(_) => None,
        }
    }

    fn begun(&self, point: &UserPoint) -> Changing {
        self.changing.unwrap_or(Changing {
            form: Form::of(point),
            entered: Entered::Nothing,
        })
    }

    /// Remembers it, unless the fields say the same as the `point`.
    fn keep(&mut self, changing: Changing, point: &UserPoint) {
        let is_other = changing.entered != Entered::Nothing || changing.form != Form::of(point);
        self.changing = is_other.then_some(changing);
    }

    /// Turns the large ring in what is entered. False: nothing is.
    pub(super) fn large_in_place(&mut self, clicks: i8, around: &Around<'_>) -> bool {
        self.forget_gone(around.points);
        match self.changing.as_mut().map(|changing| &mut changing.entered) {
            Some(Entered::Seek(seek)) => seek.large(clicks, around),
            Some(Entered::Number(entry)) => entry.go(clicks),
            Some(Entered::Nothing) | None => return false,
        }
        true
    }

    /// Turns the small ring: another kind of reference, or the letter or the figure at the cursor, with which an entry
    /// begins. False: the cursor is elsewhere.
    pub(super) fn small_in_place(
        &mut self,
        clicks: i8,
        around: &Around<'_>,
        format: PositionFormat,
    ) -> bool {
        let Some((field, point)) = self.place_field(around.points) else {
            self.forget_gone(around.points);
            return false;
        };
        let mut changing = self.begun(&point);
        match (&mut changing.entered, field) {
            (Entered::Seek(seek), _) => seek.small(clicks, around),
            (Entered::Number(entry), _) => entry.turn(clicks),
            (Entered::Nothing, Field::Kind) => changing.form.turn(clicks, around),
            (Entered::Nothing, Field::Station(_)) => {
                changing.entered = Entered::Seek(Seek::open(clicks, around));
            }
            (Entered::Nothing, _) => {
                if let Some(mut entry) = changing.form.entry(field, format) {
                    entry.turn(clicks);
                    changing.entered = Entered::Number(entry);
                }
            }
        }
        self.keep(changing, &point);
        true
    }

    /// Confirms the field at the cursor. What cannot be stays there to be corrected. False: the cursor is elsewhere.
    pub(super) fn enter_in_place(
        &mut self,
        around: &mut Around<'_>,
        format: PositionFormat,
    ) -> bool {
        let Some((field, point)) = self.place_field(around.points) else {
            self.forget_gone(around.points);
            return false;
        };
        let mut changing = self.begun(&point);
        let taken = match (&mut changing.entered, field) {
            (Entered::Seek(seek), Field::Station(which)) => match seek.enter(around) {
                Sought::Nothing => Ok(false),
                Sought::Unreadable => Err(UserFault::Unreadable),
                Sought::It(from) if (from.kind, from.ident) == (PointKind::User, point.ident) => {
                    Err(UserFault::Itself)
                }
                Sought::It(from) => {
                    let is_taken = changing.form.take(which, &from, around.variation());
                    is_taken.then_some(true).ok_or(UserFault::NoVariation)
                }
            },
            (Entered::Number(entry), _) => Ok(changing.form.accept(field, entry, format)),
            _ => Ok(true),
        };
        match taken {
            Ok(false) => {}
            Ok(true) => {
                changing.entered = Entered::Nothing;
                self.go_on(field.after(changing.form.kind));
            }
            Err(why) => {
                changing.entered = Entered::Nothing;
                self.fault = Some(why);
            }
        }
        self.keep(changing, &point);
        if taken == Ok(true) && self.changing.is_some() {
            self.settle(&changing.form, point, around);
        }
        true
    }

    /// Puts the waypoint where the fields have it, if they have a place.
    fn settle(&mut self, form: &Form, point: UserPoint, around: &mut Around<'_>) {
        match form.settled(around.variation()) {
            Ok(None) => {}
            Ok(Some((reference, at))) => {
                // What the crew has written itself stays.
                let is_ours = point.comment == point.reference.comment();
                around.points.replace(UserPoint {
                    reference,
                    at,
                    comment: if is_ours {
                        reference.comment()
                    } else {
                        point.comment
                    },
                    ..point
                });
                self.changing = None;
            }
            Err(why) => self.fault = Some(why.into()),
        }
    }

    /// Takes back what is entered in the fields, and then what they have. False: they have what the waypoint has.
    pub(super) fn clear_in_place(&mut self, points: &UserPoints) -> bool {
        self.forget_gone(points);
        let Some(mut changing) = self.changing.take() else {
            return false;
        };
        // The cursor may stand on the comment, which lies between the fields.
        let Some((_, point)) = self.place_field(points) else {
            return true;
        };
        let is_open = match &mut changing.entered {
            Entered::Nothing => return true,
            Entered::Seek(seek) => seek.clear(),
            Entered::Number(_) => false,
        };
        if !is_open {
            changing.entered = Entered::Nothing;
        }
        self.keep(changing, &point);
        true
    }
}
