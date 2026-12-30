// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the hands of the crew do on the page with the checklists, and how it comes there.

use avionics_base::time::Time;

use super::MultiFunctionUnit;
use crate::checklist_page::{CHECKLIST, EXIT, Work};
use crate::checklists::Checklists;
use crate::deck::DeckError;
use crate::engine_strip::is_dark;
use crate::pages::Group;
use crate::softkeys::Key;
use crate::softkeys::levels::KeyState;
use crate::unit::Act;

/// The option that a file with checklists is.
const OPTION: &str = "electronic checklists";

impl MultiFunctionUnit {
    /// Says of an option whether it is installed. No other is yet.
    pub(super) fn installed(&self) -> impl Fn(&str) -> bool + use<> {
        let has_checklists = self.shown.has_checklists;
        move |option| has_checklists && option == OPTION
    }

    /// Whether their page is open, with nothing over it that has the knob.
    fn is_checklists(&self) -> bool {
        self.shown.group == Group::Checklists && !self.key.is_open()
    }

    /// Learns whether there are checklists, and how far the crew is with them.
    pub(super) fn look_up(&mut self, all: Option<&Checklists>) {
        self.shown.has_checklists = all.is_some();
        if let Some(all) = all {
            self.checklists.look(all);
        }
    }

    /// Works their page. False: the hand is for something else.
    pub(super) fn work_checklists(
        &mut self,
        act: Act,
        now: Time,
        all: Option<&Checklists>,
    ) -> bool {
        let is_open = self.is_checklists() && self.shown.menu.is_none();
        let Some(all) = all.filter(|_| is_open) else {
            return false;
        };
        match act {
            Act::PushFms => {
                self.checklists.push(all);
                self.turned = None;
            }
            Act::LargeFms(clicks) | Act::SmallFms(clicks) if self.checklists.has_knob() => {
                self.checklists.turn(clicks, all);
            }
            Act::Enter if self.checklists.has_knob() => self.checklists.enter(all),
            Act::Clear => {
                self.clear_held = Some(now);
                self.checklists.clear(all);
            }
            _ => return false,
        }
        true
    }

    /// How a key stands that belongs to them, on their page and on every other one.
    pub(super) fn checklists_key(&self, key: &Key<'_>) -> Option<KeyState> {
        if self.shown.group == Group::Checklists && key.page.is_some() {
            let state = self.checklists.state(key.label)?;
            // A window over the page has the knob and the keys, and these wait for it.
            let waits = self.key.is_open() && state != KeyState::Missing;
            return Some(if waits { KeyState::Unavailable } else { state });
        }
        let is_there = self.shown.has_checklists;
        (key.label == CHECKLIST).then_some(if is_there {
            KeyState::Ready
        } else {
            KeyState::Unavailable
        })
    }

    /// Presses such a key. False: it is another one.
    pub(super) fn press_checklists(
        &mut self,
        key: &Key<'_>,
        now: Time,
        all: Option<&Checklists>,
    ) -> Result<bool, DeckError> {
        let is_open = self.is_checklists() && key.page.is_some();
        match key.label {
            EXIT if is_open => self.leave_checklists(now)?,
            label if is_open && self.checklists.state(label).is_some() => {
                self.shown.menu = None;
                self.turned = None;
                if let Some(all) = all {
                    self.checklists.press(label, all);
                }
            }
            CHECKLIST => self.open_checklists(now, all)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Opens the page with the list that was open last, and the cursor in it. What the page before asks goes, and
    /// the windows over it.
    pub(super) fn open_checklists(
        &mut self,
        now: Time,
        all: Option<&Checklists>,
    ) -> Result<(), DeckError> {
        self.go_to_first(Group::Checklists, now)?;
        self.checklists.take_cursor();
        self.look_up(all);
        Ok(())
    }

    /// Goes back to the page from which the crew came. The navigation map stands in for one that is not known.
    fn leave_checklists(&mut self, now: Time) -> Result<(), DeckError> {
        let before = match self.before_checklists {
            None => self.first(Group::Map)?,
            before => before,
        };
        // The key of the flight plan goes on to lead to where it led before.
        let before_plan = self.before_plan;
        self.close_questions();
        self.open(before, now)?;
        self.before_plan = before_plan;
        Ok(())
    }

    /// Shows their page, if it is open. Without them the display goes from there to the map.
    pub(crate) fn show_checklists(
        &mut self,
        all: Option<&Checklists>,
        now: Time,
    ) -> Result<(), DeckError> {
        self.look_up(all);
        self.shown.checklist = None;
        if self.shown.group != Group::Checklists {
            return Ok(());
        }
        let Some(all) = all else {
            return self.go_to_first(Group::Map, now);
        };
        self.shown.checklist = self.checklists.page(all, is_dark(now));
        Ok(())
    }

    /// Names the softkey that checks an item by what it does now.
    pub(super) fn name_check(&mut self) {
        if self.shown.group == Group::Checklists {
            self.checklists.name_key(&mut self.shown.softkeys);
        }
    }

    /// Nothing in them is done yet when a new flight begins. Basis: assumed, requirement ADD-315.
    pub(crate) fn new_flight(&mut self) {
        self.checklists = Work::default();
    }
}
