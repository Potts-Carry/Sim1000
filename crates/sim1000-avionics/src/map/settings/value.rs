// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the window with the settings of the maps shows: a line for each setting, and the list from which one is chosen.

use super::items::SettingGroup;
use crate::map::{LookAhead, MapRange, Orientation, ZoomedDisplays};
use crate::setup_page::NumberEntry;
use crate::traffic::{ALTITUDE_MODES, AltitudeMode, TrafficFilter, VectorMode, altitude_label};

/// The lines that it has room for.
pub const MOST_LINES: usize = 15;
/// As many choices are seen of a list at a time. Basis: assumed; the only list in a figure, 02177-03b#fig-8-3, has five
/// and is whole.
pub const MOST_CHOICES: usize = 8;

/// What stands in a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingValue {
    /// A group of settings.
    Group(SettingGroup),
    /// It is on or off.
    Switch(bool),
    /// Which way is up.
    Orientation(Orientation),
    /// A range.
    Range(MapRange),
    /// The displays whose maps choose their ranges.
    Displays(ZoomedDisplays),
    /// How far ahead the track vector looks.
    LookAhead(LookAhead),
    /// Traffic threat filter (`TFC-134..136`).
    TrafficFilter(TrafficFilter),
    /// Traffic altitude display band.
    AltitudeMode(AltitudeMode),
    /// Traffic motion vector mode.
    VectorMode(VectorMode),
    /// So many minutes.
    Time(u16, TimeForm),
    /// A time that is being entered.
    Entry(NumberEntry, TimeForm),
    /// What would stand there if the maps had what is set there.
    Plain(&'static str),
}

impl SettingValue {
    /// Its word. None: it is a figure.
    #[must_use]
    pub const fn word(self) -> Option<&'static str> {
        match self {
            Self::Group(group) => Some(group.name()),
            Self::Switch(true) => Some("On"),
            Self::Switch(false) => Some("Off"),
            Self::Orientation(up) => Some(up.word()),
            Self::Displays(displays) => Some(displays.word()),
            Self::LookAhead(look) => Some(look.word()),
            Self::TrafficFilter(filter) => Some(filter.label()),
            Self::AltitudeMode(mode) => Some(altitude_label(mode)),
            Self::VectorMode(mode) => Some(mode.label()),
            Self::Range(_) | Self::Time(..) | Self::Entry(..) => None,
            Self::Plain(word) => Some(word),
        }
    }
}

/// How a time is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeForm {
    /// In minutes, with their unit.
    Minutes,
    /// In hours and minutes with a sign between them.
    HoursAndMinutes,
}

/// Which of the two fields of a line it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingPart {
    /// The left one: how it is, or whether it is on.
    Word,
    /// The right one: how far, or how much.
    Value,
}

/// A line of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingLine {
    /// What is set there.
    pub name: &'static str,
    /// It belongs to the setting above it.
    pub is_indented: bool,
    /// The crew can set it. If not it is subdued.
    pub is_available: bool,
    /// What stands in its left field, if it has that.
    pub word: Option<SettingValue>,
    /// What stands in its right one.
    pub value: Option<SettingValue>,
    /// The field on which the cursor stands.
    pub cursor: Option<SettingPart>,
}

/// One of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// What it is.
    pub value: SettingValue,
    /// It can be chosen. If not it is subdued.
    pub is_available: bool,
}

/// The list that is open below the field with the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingList {
    /// The line with that field, counted from zero, and which of its fields. None: it is that with the group.
    pub field: Option<(usize, SettingPart)>,
    /// Those that are seen.
    pub choices: [Option<Choice>; MOST_CHOICES],
    /// Which of these is chosen.
    pub lit: usize,
    /// How many are above them.
    pub above: usize,
    /// How many there are.
    pub all: usize,
}

/// What the window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapSettings {
    /// The group that is chosen.
    pub group: SettingGroup,
    /// Its lines.
    pub lines: [Option<SettingLine>; MOST_LINES],
    /// The cursor stands on the group.
    pub is_on_group: bool,
    /// The list that is open.
    pub list: Option<SettingList>,
    /// The cursor is in the dark half of its flashing.
    pub is_dark: bool,
}

/// What a list offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choices {
    /// The groups.
    Groups,
    /// Which way can be up.
    Orientations,
    /// The ranges up to this one.
    Ranges(MapRange),
    /// The displays whose maps choose their ranges.
    Displays,
    /// The times of the track vector.
    LookAhead,
    /// Traffic threat filter options.
    TrafficFilters,
    /// Traffic altitude display bands.
    AltitudeModes,
    /// Traffic motion vector modes.
    VectorModes,
}

impl Choices {
    fn at(self, place: usize) -> Option<Choice> {
        let value = match self {
            Self::Groups => SettingValue::Group(*SettingGroup::ALL.get(place)?),
            Self::Orientations => SettingValue::Orientation(*Orientation::ALL.get(place)?),
            Self::Ranges(most) => SettingValue::Range(MapRange::settable(most).nth(place)?),
            Self::Displays => SettingValue::Displays(*ZoomedDisplays::ALL.get(place)?),
            Self::LookAhead => SettingValue::LookAhead(*LookAhead::ALL.get(place)?),
            Self::TrafficFilters => SettingValue::TrafficFilter(*TrafficFilter::ALL.get(place)?),
            Self::AltitudeModes => SettingValue::AltitudeMode(*ALTITUDE_MODES.get(place)?),
            Self::VectorModes => SettingValue::VectorMode(*VectorMode::ALL.get(place)?),
        };
        Some(Choice {
            value,
            is_available: match value {
                SettingValue::Group(group) => group.is_available(),
                _ => true,
            },
        })
    }

    fn all(self) -> impl Iterator<Item = Choice> {
        (0..u8::MAX).map_while(move |place| self.at(place.into()))
    }

    /// The list below this `field` while `now` is chosen.
    pub(super) fn list(
        self,
        field: Option<(usize, SettingPart)>,
        now: SettingValue,
    ) -> SettingList {
        let all = self.all().count();
        let place = self.all().position(|choice| choice.value == now);
        let place = place.unwrap_or(0);
        let above = place
            .saturating_sub(MOST_CHOICES / 2)
            .min(all.saturating_sub(MOST_CHOICES));
        let mut choices = [None; MOST_CHOICES];
        for (seen, choice) in choices.iter_mut().zip(self.all().skip(above)) {
            *seen = Some(choice);
        }
        SettingList {
            field,
            choices,
            lit: place.saturating_sub(above),
            above,
            all,
        }
    }
}
