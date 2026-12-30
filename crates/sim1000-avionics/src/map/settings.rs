// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window in which the crew sets the maps up. The settings stand in groups, of which it shows one.
//!
//! Not here yet: the groups for the land, the weather, the traffic, the airspaces and the airways, and in the others
//! what the maps do not show yet.

use super::{MapRange, MapSetup};
use crate::unit::Act;

/// The lines that it has room for.
const LINES: usize = 15;

/// A group of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingGroup {
    /// The map itself.
    #[default]
    Map,
    /// What there is for flying.
    Aviation,
}

impl SettingGroup {
    const ALL: [Self; 2] = [Self::Map, Self::Aviation];

    /// What the window calls it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Map => "Map",
            Self::Aviation => "Aviation",
        }
    }

    const fn items(self) -> &'static [Item] {
        match self {
            Self::Map => &[Item::Orientation, Item::NorthUpAbove],
            Self::Aviation => &[Item::MissedApproach],
        }
    }

    /// The fields of its lines, one after the other.
    fn fields(self) -> impl Iterator<Item = Field> {
        let of = |item: &'static Item| item.parts().iter().map(|part| (*item, *part));
        self.items().iter().flat_map(of)
    }

    fn turned(self, clicks: i8) -> Self {
        turned(&Self::ALL, self, clicks)
    }
}

/// A setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Orientation,
    NorthUpAbove,
    MissedApproach,
}

/// Which of the two values of a line it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingPart {
    /// The word: how it is, or whether it is on.
    Word,
    /// The range.
    Range,
}

/// The one of `all` that lies so many clicks behind `now`, and not beyond their ends.
pub(super) fn turned<T: Copy + PartialEq>(all: &[T], now: T, clicks: i8) -> T {
    let place = all.iter().position(|one| *one == now).unwrap_or(0);
    let to = place.saturating_add_signed(clicks.into());
    let last = all.last().copied().unwrap_or(now);
    all.get(to).copied().unwrap_or(last)
}

/// Where the cursor can stand below the group.
type Field = (Item, SettingPart);

impl Item {
    const fn name(self) -> &'static str {
        match self {
            Self::Orientation => "Orientation",
            Self::NorthUpAbove => "North Up Above",
            Self::MissedApproach => "Missed APPR",
        }
    }

    const fn parts(self) -> &'static [SettingPart] {
        match self {
            Self::Orientation | Self::MissedApproach => &[SettingPart::Word],
            Self::NorthUpAbove => &[SettingPart::Word, SettingPart::Range],
        }
    }

    /// Its switch, if it has one.
    const fn switch(self, setup: &mut MapSetup) -> Option<&mut bool> {
        match self {
            Self::Orientation => None,
            Self::NorthUpAbove => Some(&mut setup.north_up_above.is_on),
            Self::MissedApproach => Some(&mut setup.missed_approach),
        }
    }

    /// Its range, if it has one.
    const fn range(self, setup: &mut MapSetup) -> Option<&mut MapRange> {
        match self {
            Self::NorthUpAbove => Some(&mut setup.north_up_above.range),
            Self::Orientation | Self::MissedApproach => None,
        }
    }

    /// Turns the small ring there.
    fn turn(self, part: SettingPart, clicks: i8, setup: &mut MapSetup) {
        if part == SettingPart::Range {
            if let Some(range) = self.range(setup) {
                *range = range.turned(clicks);
            }
        } else if let Some(is_on) = self.switch(setup) {
            // Off stands before on.
            *is_on = clicks > 0 || *is_on && clicks == 0;
        } else {
            setup.orientation = setup.orientation.turned(clicks);
        }
    }

    /// Its line, with the cursor on this part of it.
    fn line(self, mut setup: MapSetup, cursor: Option<SettingPart>) -> SettingLine {
        let switch = self.switch(&mut setup).copied();
        SettingLine {
            name: self.name(),
            word: match switch {
                None => setup.orientation.word(),
                Some(true) => "On",
                Some(false) => "Off",
            },
            is_on: switch,
            range: self.range(&mut setup).copied(),
            cursor,
        }
    }
}

/// A line of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingLine {
    /// What is set there.
    pub name: &'static str,
    /// How it is set.
    pub word: &'static str,
    /// Whether it is on, if it is a switch.
    pub is_on: Option<bool>,
    /// The range that is set there, if it has one.
    pub range: Option<MapRange>,
    /// The part on which the cursor stands.
    pub cursor: Option<SettingPart>,
}

/// What the window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapSettings {
    /// The group that is chosen.
    pub group: SettingGroup,
    /// Its lines.
    pub lines: [Option<SettingLine>; LINES],
    /// The cursor stands on the group.
    pub is_on_group: bool,
    /// The cursor is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What the crew does in the window while it is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Work(Option<Open>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Open {
    group: SettingGroup,
    /// The field with the cursor. None: it stands on the group.
    field: Option<Field>,
    /// Everything that is set, with what is chosen in this field and not confirmed.
    chosen: Option<MapSetup>,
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
            Act::LargeFms(clicks) => open.large(clicks),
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
        let mut lines = [None; LINES];
        for (line, item) in lines.iter_mut().zip(open.group.items()) {
            let cursor = open.field.filter(|(at, _)| at == item);
            let setup = open.chosen.unwrap_or(setup);
            *line = Some(item.line(setup, cursor.map(|(_, part)| part)));
        }
        Some(MapSettings {
            group: open.group,
            lines,
            is_on_group: open.field.is_none(),
            is_dark,
        })
    }
}

impl Open {
    /// Turns the large ring: from the group through the fields. What is not confirmed is lost, as on the pages on
    /// which the system is set up.
    fn large(&mut self, clicks: i8) {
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
        let Some((item, part)) = self.field else {
            self.group = self.group.turned(clicks);
            return;
        };
        if clicks != 0 {
            item.turn(part, clicks, self.chosen.get_or_insert(*setup));
        }
    }

    /// Confirms what is chosen, and goes on to the next field.
    fn enter(&mut self, setup: &mut MapSetup) {
        if let Some(chosen) = self.chosen.take() {
            *setup = chosen;
        }
        self.large(1);
    }
}
