// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the key that confirms does on the page.

use avionics_base::earth::LatLon;
use avionics_base::memory::Ident;

use super::{Entry, Field, Question, UserFault, Work, WorkField};
use crate::around::Around;
use crate::setup::PositionFormat;
use crate::user_points::MakeError;

/// For what a name is entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Naming {
    /// To choose the waypoint of this name, or to be asked whether to make one.
    #[default]
    Choose,
    /// To make one, of which nothing more is asked.
    Make,
    /// To give this one another name.
    Rename(Ident),
}

impl Work {
    /// Confirms what is highlighted, with the aircraft `here`. A new waypoint is where the aircraft is; while that is
    /// not known none is made and the crew is told so, which is assumed. All of them are deleted only while the
    /// aircraft `is_on_ground` still.
    pub(crate) fn enter(
        &mut self,
        around: &mut Around<'_>,
        here: Option<LatLon>,
        is_on_ground: bool,
        format: PositionFormat,
    ) {
        if self.fault.take().is_some() {
            return;
        }
        if let Some((question, is_yes)) = self.question.take() {
            if is_yes && (is_on_ground || question != Question::DeleteAll) {
                self.carry_out(question, around, here);
            }
            return;
        }
        if let Some(storage) = self.storage {
            // The window stays until the knob is pushed.
            *around.storage = storage;
            return;
        }
        if self.enter_in_place(around, format) || self.enter_comment(around.points) {
            return;
        }
        let points = &mut *around.points;
        let shown = self.point(points).map(|point| point.ident);
        let Some(cursor) = &mut self.cursor else {
            return;
        };
        match (cursor.field, cursor.entry.take()) {
            (WorkField::At(Field::Name), Some(entry)) => {
                let naming = cursor.naming;
                self.enter_name(entry.ident(), naming, around, here);
            }
            (WorkField::At(Field::Temporary), _) => {
                if let Some(ident) = shown {
                    points.turn_temporary(ident);
                }
            }
            (WorkField::At(_), _) => {}
            // The cursor goes back to the fields of the one that is chosen. Basis: assumed.
            (WorkField::Listed(_), _) => {
                self.chosen = shown;
                cursor.field = WorkField::At(Field::Name);
            }
        }
    }

    /// Takes a name that was entered. Blanks are none.
    fn enter_name(
        &mut self,
        ident: Ident,
        naming: Naming,
        around: &mut Around<'_>,
        here: Option<LatLon>,
    ) {
        let is_there = around.points.get(ident).is_some();
        match naming {
            _ if ident.is_empty() => {}
            Naming::Choose if is_there => self.chosen = Some(ident),
            Naming::Choose => self.question = Some((Question::Make(ident), true)),
            Naming::Rename(from) if from == ident => {}
            Naming::Make | Naming::Rename(_) if is_there => self.fault = Some(UserFault::Exists),
            Naming::Make => self.carry_out(Question::Make(ident), around, here),
            Naming::Rename(from) => {
                self.question = Some((Question::Rename { from, to: ident }, true));
            }
        }
    }

    fn carry_out(&mut self, question: Question, around: &mut Around<'_>, here: Option<LatLon>) {
        match question {
            Question::Make(ident) => {
                match here {
                    Some(at) => {
                        let made = around.make(ident, at);
                        self.name(ident, made);
                    }
                    None => self.fault = Some(UserFault::NoPosition),
                }
                return;
            }
            // The other display may have put it in the plan while the question stood.
            Question::Rename { from, .. } if around.active().has_own(from) => {
                self.fault = Some(UserFault::Flown);
                return;
            }
            Question::Rename { to, .. } if around.active().has_own(to) => {
                self.fault = Some(UserFault::NameFlown);
                return;
            }
            Question::Rename { from, to } => {
                let renamed = around.points.rename(from, to);
                self.name(to, renamed);
                return;
            }
            Question::Delete(ident) => around.points.delete(ident),
            Question::DeleteAll => around.points.delete_all(),
        }
        // The cursor may have stood on the last one.
        self.large(0, around);
    }

    /// Makes one with this `name` there, and says so if there is none left, which counts as no room for another.
    pub(crate) fn make(&mut self, name: Option<Ident>, at: LatLon, around: &mut Around<'_>) {
        match name {
            Some(name) => {
                let made = around.make(name, at);
                self.name(name, made);
            }
            None => self.fault = Some(UserFault::Full),
        }
    }

    /// Chooses this one.
    pub(crate) const fn choose(&mut self, ident: Ident) {
        self.chosen = Some(ident);
    }

    /// Chooses the waypoint that was made or renamed, or says why it was not.
    fn name(&mut self, ident: Ident, went: Result<(), MakeError>) {
        match went {
            Ok(()) => self.chosen = Some(ident),
            Err(MakeError::Full) => self.fault = Some(UserFault::Full),
            Err(MakeError::Exists) => self.fault = Some(UserFault::Exists),
            Err(MakeError::Flown) => self.fault = Some(UserFault::NameFlown),
            Err(MakeError::Invalid) => {}
        }
    }

    /// Begins to enter a name with this one, or without a letter.
    pub(super) fn begin_name(&mut self, begins: Option<Ident>, naming: Naming) {
        self.cursor = Some(super::WorkCursor {
            field: WorkField::At(Field::Name),
            entry: Some(Entry::of(begins)),
            naming,
        });
    }
}
