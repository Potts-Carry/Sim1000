// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the crew sets the maps up. The settings stand in groups, of which it shows one.

mod items;
mod value;

pub use items::SettingGroup;
pub use value::{
    Choice, MOST_CHOICES, MapSettings, SettingLine, SettingList, SettingPart, SettingValue,
    TimeForm,
};

use items::Field;
use value::{Choices, MOST_LINES};

use super::MapSetup;
use crate::setup_page::NumberEntry;
use crate::unit::Act;

/// The one of `all` that lies so many clicks behind `now`, and not beyond their ends.
fn turned<T: Copy + PartialEq>(all: &[T], now: T, clicks: i8) -> T {
    let place = all.iter().position(|one| *one == now).unwrap_or(0);
    let to = place.saturating_add_signed(clicks.into());
    let last = all.last().copied().unwrap_or(now);
    all.get(to).copied().unwrap_or(last)
}

/// What the crew does in the window while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work(Option<Open>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Open {
    group: SettingGroup,
    /// The field with the cursor. None: it stands on the group.
    field: Option<Field>,
    /// What is chosen there and not confirmed.
    chosen: Option<Chosen>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chosen {
    /// Another group.
    Group(SettingGroup),
    /// Everything that is set, with another value for this field.
    Setup(MapSetup),
    /// The figures that are being entered in it.
    Entry(NumberEntry),
}

impl Work {
    pub(crate) fn open(&mut self) {
        self.0 = Some(Open::default());
    }

    pub(crate) const fn close(&mut self) {
        self.0 = None;
    }

    /// Does `act` in the window. False: it is closed, or this is not for it.
    pub(crate) fn work(&mut self, act: Act, setup: &mut MapSetup) -> bool {
        let Some(open) = &mut self.0 else {
            return false;
        };
        match act {
            Act::LargeFms(clicks) => open.large(clicks, setup),
            Act::SmallFms(clicks) => open.small(clicks, setup),
            Act::Enter => open.enter(setup),
            Act::Clear => open.chosen = None,
            Act::PushFms => self.close(),
            // They open something else.
            Act::Menu | Act::DirectTo | Act::Procedures | Act::FlightPlan => {
                self.close();
                return false;
            }
            _ => return false,
        }
        true
    }

    /// What it shows.
    pub(crate) fn window(&self, setup: MapSetup, is_dark: bool) -> Option<MapSettings> {
        let open = self.0?;
        let (group, setup) = match open.chosen {
            None | Some(Chosen::Entry(_)) => (open.group, setup),
            Some(Chosen::Group(group)) => (group, setup),
            Some(Chosen::Setup(setup)) => (open.group, setup),
        };
        let mut lines = [None; MOST_LINES];
        for (line, item) in lines.iter_mut().zip(group.items()) {
            let cursor = open.field.filter(|(at, _)| at == item);
            let its = line.insert(item.line(setup, cursor.map(|(_, part)| part)));
            if let Some(Chosen::Entry(entry)) = open.chosen.filter(|_| cursor.is_some()) {
                its.value = Some(SettingValue::Entry(entry, item.form()));
            }
        }
        Some(MapSettings {
            group,
            lines,
            is_on_group: open.field.is_none(),
            list: open.list(group, setup),
            is_dark,
        })
    }
}

impl Open {
    /// What the list at the cursor offers, while that is open: it opens with the first click.
    fn choices(&self) -> Option<Choices> {
        self.chosen?;
        self.field
            .map_or(Some(Choices::Groups), |(item, part)| item.choices(part))
    }

    fn list(&self, group: SettingGroup, setup: MapSetup) -> Option<SettingList> {
        let choices = self.choices()?;
        let Some((item, part)) = self.field else {
            return Some(choices.list(None, SettingValue::Group(group)));
        };
        let line = group.items().iter().position(|one| *one == item)?;
        Some(choices.list(Some((line, part)), item.value(part, setup)?))
    }

    /// Turns the large ring: to another figure of a number that is being entered, through a list that is open, or else
    /// from the group through the fields. What is not confirmed there is lost, as on the pages on which the system is set
    /// up.
    fn large(&mut self, clicks: i8, setup: &MapSetup) {
        if let Some(Chosen::Entry(entry)) = &mut self.chosen {
            entry.go(clicks);
            return;
        }
        if self.choices().is_some() {
            self.small(clicks, setup);
            return;
        }
        self.go(clicks);
    }

    fn go(&mut self, clicks: i8) {
        let place = self
            .field
            .and_then(|at| self.group.fields().position(|field| field == at));
        let place = place.map_or(0, |place| place.saturating_add(1));
        let last = self.group.fields().count();
        let to = place.saturating_add_signed(clicks.into()).min(last);
        if to != place {
            self.field = to.checked_sub(1).and_then(|to| self.group.fields().nth(to));
            self.chosen = None;
        }
    }

    /// Turns the small ring: it chooses the group, or what is to stand in the field.
    fn small(&mut self, clicks: i8, setup: &MapSetup) {
        if clicks == 0 {
            return;
        }
        self.chosen = Some(match (self.field, self.chosen) {
            (None, Some(Chosen::Group(group))) => Chosen::Group(group.turned(clicks)),
            (None, _) => Chosen::Group(self.group.turned(clicks)),
            (Some(_), Some(Chosen::Entry(mut entry))) => {
                entry.turn(clicks);
                Chosen::Entry(entry)
            }
            (Some((item, part)), chosen) => {
                if let Some(mut entry) = item.entry(part, setup) {
                    entry.turn(clicks);
                    self.chosen = Some(Chosen::Entry(entry));
                    return;
                }
                let mut whole = match chosen {
                    Some(Chosen::Setup(whole)) => whole,
                    _ => *setup,
                };
                item.turn(part, clicks, &mut whole);
                Chosen::Setup(whole)
            }
        });
    }

    /// Confirms what is chosen, and goes on to the next field.
    fn enter(&mut self, setup: &mut MapSetup) {
        match self.chosen.take() {
            Some(Chosen::Group(group)) => self.group = group,
            Some(Chosen::Setup(chosen)) => *setup = chosen,
            Some(Chosen::Entry(entry)) => {
                if let Some((item, _)) = self.field {
                    item.accept(entry.number(), setup);
                }
            }
            None => {}
        }
        self.go(1);
    }
}
