// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The settings of the maps in their groups and in their order: 02177-03b#fig-5-8, 02177-03b#fig-5-37,
//! 02177-03b#fig-8-3, 02177-03b#tab-5-2 and 02177-03b#tab-5-5.
//!
//! What the maps do not show yet stands in its place and is subdued. Not here yet: what the groups for the weather, the
//! traffic and the profile of the flight hold.

use super::turned;
use super::value::{Choices, SettingLine, SettingPart, SettingValue};
use crate::map::{MapRange, MapSetup, Orientation, SymbolKind};

/// A group of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingGroup {
    /// The map itself.
    #[default]
    Map,
    /// What there is on the land.
    Land,
    /// What there is for flying.
    Aviation,
    /// The airspaces.
    Airspace,
    /// The airways.
    Airways,
    /// The weather.
    Weather,
    /// The other aircraft.
    Traffic,
    /// The flight seen from the side.
    Profile,
}

impl SettingGroup {
    /// All of them in their order. That of the last three is assumed: requirement MAP-294.
    pub(super) const ALL: [Self; 8] = [
        Self::Map,
        Self::Land,
        Self::Aviation,
        Self::Airspace,
        Self::Airways,
        Self::Weather,
        Self::Traffic,
        Self::Profile,
    ];

    /// What the window calls it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Map => "Map",
            Self::Land => "Land",
            Self::Aviation => "Aviation",
            Self::Airspace => "Airspace",
            Self::Airways => "Airways",
            Self::Weather => "Weather",
            Self::Traffic => "Traffic",
            Self::Profile => "VSD",
        }
    }

    pub(super) const fn items(self) -> &'static [Item] {
        match self {
            Self::Map => &MAP,
            Self::Land => &LAND,
            Self::Aviation => &AVIATION,
            Self::Airspace => &AIRSPACE,
            Self::Airways => &AIRWAYS,
            Self::Weather | Self::Traffic | Self::Profile => &[],
        }
    }

    /// Whether it has lines, and so can be chosen.
    pub(super) const fn is_available(self) -> bool {
        !self.items().is_empty()
    }

    /// The fields of its lines on which the cursor can stand, one after the other.
    pub(super) fn fields(self) -> impl Iterator<Item = Field> {
        let of = |item: &'static Item| item.parts().iter().map(|part| (*item, *part));
        self.items().iter().flat_map(of)
    }

    /// So many clicks farther among those that can be chosen, and not beyond their ends.
    pub(super) fn turned(self, clicks: i8) -> Self {
        let all = || Self::ALL.into_iter().filter(|group| group.is_available());
        let place = all().position(|group| group == self).unwrap_or(0);
        let last = all().count().saturating_sub(1);
        let to = place.saturating_add_signed(clicks.into()).min(last);
        all().nth(to).unwrap_or(self)
    }
}

/// Where the cursor can stand below the group.
pub(super) type Field = (Item, SettingPart);

/// A setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    Orientation,
    NorthUpAbove,
    MissedApproach,
    CompassRose,
    Callouts,
    AllCallouts,
    Symbol(SymbolKind),
    Absent(Absent),
}

/// One of something that the maps do not show yet, with what it would be before the crew sets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Absent {
    name: &'static str,
    is_indented: bool,
    word: Option<SettingValue>,
    value: Option<SettingValue>,
}

const OFF: Option<SettingValue> = Some(SettingValue::Switch(false));

/// One with a switch, and with this value beside it.
const fn absent(name: &'static str, value: Option<SettingValue>) -> Item {
    Item::Absent(Absent {
        name,
        is_indented: false,
        word: OFF,
        value,
    })
}

/// One with a switch and a range.
const fn upto(name: &'static str, range: MapRange) -> Item {
    absent(name, Some(SettingValue::Range(range)))
}

/// One with a switch and another figure.
const fn with(name: &'static str, value: &'static str) -> Item {
    absent(name, Some(SettingValue::Plain(value)))
}

/// A figure that belongs to the setting above it.
const fn below(name: &'static str, value: &'static str) -> Item {
    Item::Absent(Absent {
        name,
        is_indented: true,
        word: None,
        value: Some(SettingValue::Plain(value)),
    })
}

const MAP: [Item; 15] = [
    Item::Orientation,
    Item::NorthUpAbove,
    // It has more than one way to be on, and so no arrows.
    Item::Absent(Absent {
        name: "Terrain Display",
        is_indented: false,
        word: Some(SettingValue::Plain("Off")),
        value: Some(SettingValue::Range(MapRange::LARGEST)),
    }),
    absent("Topo Scale", None),
    upto("Point Obstacle", MapRange::NM_10),
    upto("Wire Obstacle", MapRange::NM_10),
    with("Auto Zoom", "All"),
    below("Max Look FWD", "30min"),
    below("Min Look FWD", "5min"),
    below("Time Out", "0min"),
    with("Track Vector", "60 sec"),
    absent("Select ALT Arc", None),
    absent("Wind Vector", None),
    with("Fuel Range (RSV)", "0+45"),
    absent("Field of View", None),
];

const LAND: [Item; 12] = [
    Item::Symbol(SymbolKind::UserWaypoint),
    upto("Freeway", MapRange::NM_50),
    upto("National Highway", MapRange::NM_15),
    upto("Local Highway", MapRange::NM_2_5),
    upto("Local Road", MapRange::NM_4),
    upto("Railroad", MapRange::NM_7_5),
    upto("Large City", MapRange::NM_100),
    upto("Medium City", MapRange::NM_50),
    upto("Small City", MapRange::FIRST),
    upto("State/Province", MapRange::NM_400),
    upto("River/Lake", MapRange::NM_75),
    upto("LAT/LON", MapRange::NM_1),
];

const AVIATION: [Item; 14] = [
    Item::Symbol(SymbolKind::LargeAirport),
    Item::Symbol(SymbolKind::MediumAirport),
    Item::Symbol(SymbolKind::SmallAirport),
    upto("Taxi Diagram", MapRange::NM_1_5),
    Item::Symbol(SymbolKind::RunwayExtension),
    Item::MissedApproach,
    Item::Symbol(SymbolKind::Intersection),
    Item::Symbol(SymbolKind::Beacon),
    Item::Symbol(SymbolKind::Station),
    Item::CompassRose,
    Item::Symbol(SymbolKind::VisualPoint),
    upto("TFR", MapRange::NM_250),
    Item::Callouts,
    Item::AllCallouts,
];

const AIRSPACE: [Item; 8] = [
    absent("Smart Airspace", None),
    absent("Airspace ALT LBL", None),
    upto("CL B/TMA/AWY", MapRange::NM_50),
    upto("CL C/CTA", MapRange::NM_50),
    upto("CL A/D", MapRange::NM_10),
    upto("Restricted", MapRange::NM_50),
    upto("MOA (Military)", MapRange::NM_50),
    upto("Other", MapRange::NM_50),
];

const AIRWAYS: [Item; 2] = [
    Item::Symbol(SymbolKind::LowAirway),
    Item::Symbol(SymbolKind::HighAirway),
];

impl Item {
    const fn name(self) -> &'static str {
        match self {
            Self::Orientation => "Orientation",
            Self::NorthUpAbove => "North Up Above",
            Self::MissedApproach => "Missed APPR",
            Self::CompassRose => "Compass Rose",
            Self::Callouts => "VNAV Constraints",
            Self::AllCallouts => "Show All",
            Self::Absent(its) => its.name,
            Self::Symbol(kind) => match kind {
                SymbolKind::LargeAirport => "Large Airport",
                SymbolKind::MediumAirport => "Medium Airport",
                SymbolKind::SmallAirport => "Small Airport",
                SymbolKind::Intersection => "INT",
                SymbolKind::Beacon => "NDB",
                SymbolKind::Station => "VOR",
                SymbolKind::VisualPoint => "VRP",
                SymbolKind::UserWaypoint => "User Waypoint",
                SymbolKind::RunwayExtension => "Runway Extension",
                SymbolKind::LowAirway => "Low ALT Airways",
                SymbolKind::HighAirway => "High ALT Airways",
            },
        }
    }

    /// The fields on which the cursor can stand.
    const fn parts(self) -> &'static [SettingPart] {
        match self {
            Self::Orientation | Self::MissedApproach | Self::CompassRose | Self::AllCallouts => {
                &[SettingPart::Word]
            }
            Self::NorthUpAbove | Self::Callouts | Self::Symbol(_) => {
                &[SettingPart::Word, SettingPart::Value]
            }
            Self::Absent(_) => &[],
        }
    }

    /// Its switch, if it has one that can be set.
    const fn switch(self, setup: &mut MapSetup) -> Option<&mut bool> {
        match self {
            Self::Orientation | Self::Absent(_) => None,
            Self::NorthUpAbove => Some(&mut setup.north_up_above.is_on),
            Self::MissedApproach => Some(&mut setup.missed_approach),
            Self::CompassRose => Some(&mut setup.symbols.compass_rose),
            Self::Callouts => Some(&mut setup.callouts.is_on),
            Self::AllCallouts => Some(&mut setup.callouts.has_all),
            Self::Symbol(kind) => Some(&mut setup.symbols.of_mut(kind).is_on),
        }
    }

    /// Its range, if it has one that can be set.
    const fn range(self, setup: &mut MapSetup) -> Option<&mut MapRange> {
        match self {
            Self::NorthUpAbove => Some(&mut setup.north_up_above.range),
            Self::Callouts => Some(&mut setup.callouts.longest),
            Self::Symbol(kind) => Some(&mut setup.symbols.of_mut(kind).longest),
            _ => None,
        }
    }

    /// The longest range that can be set there.
    const fn most(self) -> MapRange {
        match self {
            Self::Symbol(kind) => kind.most(),
            _ => MapRange::LARGEST,
        }
    }

    /// What the list of this field offers. None: it has two values and no list.
    pub(super) const fn choices(self, part: SettingPart) -> Option<Choices> {
        match (self, part) {
            (_, SettingPart::Value) => Some(Choices::Ranges(self.most())),
            (Self::Orientation, SettingPart::Word) => Some(Choices::Orientations),
            _ => None,
        }
    }

    /// Turns a knob there.
    pub(super) fn turn(self, part: SettingPart, clicks: i8, setup: &mut MapSetup) {
        if part == SettingPart::Value {
            if let Some(range) = self.range(setup) {
                *range = range.turned_within(clicks, self.most());
            }
        } else if let Some(is_on) = self.switch(setup) {
            // Off stands before on.
            *is_on = clicks > 0 || *is_on && clicks == 0;
        } else {
            setup.orientation = turned(&Orientation::ALL, setup.orientation, clicks);
        }
    }

    /// What stands in this field of it, if it has that.
    pub(super) fn value(self, part: SettingPart, mut setup: MapSetup) -> Option<SettingValue> {
        match (self, part) {
            (Self::Absent(its), SettingPart::Word) => its.word,
            (Self::Absent(its), SettingPart::Value) => its.value,
            (Self::Orientation, SettingPart::Word) => {
                Some(SettingValue::Orientation(setup.orientation))
            }
            (_, SettingPart::Word) => self
                .switch(&mut setup)
                .map(|is_on| SettingValue::Switch(*is_on)),
            (_, SettingPart::Value) => self
                .range(&mut setup)
                .map(|range| SettingValue::Range(*range)),
        }
    }

    /// Its line, with the cursor on this part of it.
    pub(super) fn line(self, setup: MapSetup, cursor: Option<SettingPart>) -> SettingLine {
        SettingLine {
            name: self.name(),
            is_indented: match self {
                Self::CompassRose | Self::AllCallouts => true,
                Self::Absent(its) => its.is_indented,
                _ => false,
            },
            is_available: !matches!(self, Self::Absent(_)),
            word: self.value(SettingPart::Word, setup),
            value: self.value(SettingPart::Value, setup),
            cursor,
        }
    }
}
