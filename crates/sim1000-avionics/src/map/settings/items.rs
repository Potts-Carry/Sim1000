// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The settings of the maps in their groups and in their order: 02177-03b#fig-5-8, 02177-03b#fig-5-37,
//! 02177-03b#fig-8-3, 02177-03b#tab-5-2 and 02177-03b#tab-5-5.
//!
//! What the maps do not show yet stands in its place and is subdued. Not here yet: what the group for the profile of
//! the flight holds.

mod tables;

use super::turned;
use super::value::{Choices, SettingLine, SettingPart, SettingValue, TimeForm};
use crate::map::{LookAhead, MapRange, MapSetup, Orientation, SymbolKind, ZoomedDisplays};
use crate::setup_page::{NumberEntry, Shape};
use crate::traffic::{ALTITUDE_MODES, TrafficFilter, VectorMode};
use tables::{AIRSPACE, AIRWAYS, AVIATION, LAND, MAP, TRAFFIC, WEATHER};

/// The longest reserve of fuel, minutes.
const MOST_RESERVE_MIN: u16 = 23 * 60 + 59;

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
            Self::Weather => &WEATHER,
            Self::Traffic => &TRAFFIC,
            Self::Profile => &[],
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
    AutoZoom,
    /// The times of that: what a map shows at most and at least, and how long a range that is chosen by hand holds.
    MostAhead,
    LeastAhead,
    TimeOut,
    TrackVector,
    AltitudeArc,
    WindVector,
    FuelRange,
    WxNexrad,
    WxMetar,
    WxLightning,
    WxCloudTops,
    WxLegend,
    TrafficOverlay,
    TrafficMode,
    TrafficAltMode,
    TrafficMotion,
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

impl Item {
    const fn name(self) -> &'static str {
        match self {
            Self::Orientation => "Orientation",
            Self::NorthUpAbove => "North Up Above",
            Self::MissedApproach => "Missed APPR",
            Self::CompassRose => "Compass Rose",
            Self::Callouts => "VNAV Constraints",
            Self::AllCallouts => "Show All",
            Self::AutoZoom => "Auto Zoom",
            Self::MostAhead => "Max Look FWD",
            Self::LeastAhead => "Min Look FWD",
            Self::TimeOut => "Time Out",
            Self::TrackVector => "Track Vector",
            Self::AltitudeArc => "Select ALT Arc",
            Self::WindVector => "Wind Vector",
            Self::FuelRange => "Fuel Range (RSV)",
            Self::WxNexrad => "NEXRAD",
            Self::WxMetar => "METAR",
            Self::WxLightning => "Lightning",
            Self::WxCloudTops => "Cloud Tops",
            Self::WxLegend => "WX Legend",
            Self::TrafficOverlay => "Traffic",
            Self::TrafficMode => "Traffic Mode",
            Self::TrafficAltMode => "ALT Mode",
            Self::TrafficMotion => "Motion Vector",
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
            Self::Orientation
            | Self::MissedApproach
            | Self::CompassRose
            | Self::AllCallouts
            | Self::AltitudeArc
            | Self::WindVector
            | Self::WxNexrad
            | Self::WxMetar
            | Self::WxLightning
            | Self::WxCloudTops
            | Self::WxLegend
            | Self::TrafficOverlay
            | Self::TrafficMode
            | Self::TrafficAltMode
            | Self::TrafficMotion => &[SettingPart::Word],
            Self::NorthUpAbove
            | Self::Callouts
            | Self::AutoZoom
            | Self::TrackVector
            | Self::FuelRange
            | Self::Symbol(_) => &[SettingPart::Word, SettingPart::Value],
            Self::MostAhead | Self::LeastAhead | Self::TimeOut => &[SettingPart::Value],
            Self::Absent(_) => &[],
        }
    }

    /// Its switch, if it has one that can be set.
    const fn switch(self, setup: &mut MapSetup) -> Option<&mut bool> {
        match self {
            Self::Orientation
            | Self::TrafficMode
            | Self::TrafficAltMode
            | Self::TrafficMotion
            | Self::MostAhead
            | Self::LeastAhead
            | Self::TimeOut
            | Self::Absent(_) => None,
            Self::WxNexrad => Some(&mut setup.weather.nexrad),
            Self::WxMetar => Some(&mut setup.weather.metar),
            Self::WxLightning => Some(&mut setup.weather.lightning),
            Self::WxCloudTops => Some(&mut setup.weather.cloud_tops),
            Self::WxLegend => Some(&mut setup.weather.wx_legend),
            Self::TrafficOverlay => Some(&mut setup.traffic.overlay_on),
            Self::AutoZoom => Some(&mut setup.auto_zoom.is_on),
            Self::TrackVector => Some(&mut setup.vectors.track),
            Self::AltitudeArc => Some(&mut setup.vectors.altitude),
            Self::WindVector => Some(&mut setup.vectors.wind),
            Self::FuelRange => Some(&mut setup.vectors.fuel),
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

    /// How the time is written that is set there.
    pub(super) const fn form(self) -> TimeForm {
        match self {
            Self::FuelRange => TimeForm::HoursAndMinutes,
            _ => TimeForm::Minutes,
        }
    }

    /// The minutes that are set there, and the largest figure at each of their places. None: the crew enters no figures
    /// there.
    fn minutes(self, setup: &MapSetup) -> Option<(u16, &'static [u8])> {
        let zoom = setup.auto_zoom;
        match self {
            Self::MostAhead => Some((zoom.most_min, &[9; 3])),
            Self::LeastAhead => Some((zoom.least_min.into(), &[9; 2])),
            Self::TimeOut => Some((zoom.time_out_min.into(), &[9; 2])),
            Self::FuelRange => Some((setup.vectors.reserve_min, &[2, 9, 5, 9])),
            _ => None,
        }
    }

    /// An entry that begins with the time that is set there. None: the crew enters no figures there.
    pub(super) fn entry(self, part: SettingPart, setup: &MapSetup) -> Option<NumberEntry> {
        let (minutes, largest) = self.minutes(setup).filter(|_| part == SettingPart::Value)?;
        let number = match self.form() {
            TimeForm::Minutes => minutes.into(),
            TimeForm::HoursAndMinutes => {
                let hours = i32::from(minutes / 60);
                hours
                    .saturating_mul(100)
                    .saturating_add((minutes % 60).into())
            }
        };
        let shape = Shape {
            has_sign: false,
            largest,
        };
        Some(NumberEntry::of(Some(number), shape))
    }

    /// Takes over the `number` that was entered there.
    pub(super) fn accept(self, number: i32, setup: &mut MapSetup) {
        let zoom = &mut setup.auto_zoom;
        // The figures leave no other numbers.
        let number = u16::try_from(number).unwrap_or_default();
        let few = u8::try_from(number).unwrap_or(u8::MAX);
        match self {
            Self::FuelRange => {
                let minutes = (number / 100)
                    .saturating_mul(60)
                    .saturating_add(number % 100);
                setup.vectors.reserve_min = minutes.min(MOST_RESERVE_MIN);
            }
            Self::MostAhead => zoom.most_min = number,
            Self::LeastAhead => zoom.least_min = few,
            Self::TimeOut => zoom.time_out_min = few,
            _ => {}
        }
    }

    /// What the list of this field offers. None: it has two values or figures, and no list.
    pub(super) const fn choices(self, part: SettingPart) -> Option<Choices> {
        match (self, part) {
            (Self::MostAhead | Self::LeastAhead | Self::TimeOut | Self::FuelRange, _) => None,
            (Self::AutoZoom, SettingPart::Value) => Some(Choices::Displays),
            (Self::TrackVector, SettingPart::Value) => Some(Choices::LookAhead),
            (_, SettingPart::Value) => Some(Choices::Ranges(self.most())),
            (Self::Orientation, SettingPart::Word) => Some(Choices::Orientations),
            (Self::TrafficMode, SettingPart::Word) => Some(Choices::TrafficFilters),
            (Self::TrafficAltMode, SettingPart::Word) => Some(Choices::AltitudeModes),
            (Self::TrafficMotion, SettingPart::Word) => Some(Choices::VectorModes),
            _ => None,
        }
    }

    /// Turns a knob there.
    pub(super) fn turn(self, part: SettingPart, clicks: i8, setup: &mut MapSetup) {
        if part == SettingPart::Value {
            if self == Self::AutoZoom {
                let displays = &mut setup.auto_zoom.displays;
                *displays = turned(&ZoomedDisplays::ALL, *displays, clicks);
            } else if self == Self::TrackVector {
                let look = &mut setup.vectors.look;
                *look = turned(&LookAhead::ALL, *look, clicks);
            } else if let Some(range) = self.range(setup) {
                *range = range.turned_within(clicks, self.most());
            }
        } else if let Some(is_on) = self.switch(setup) {
            // Off stands before on.
            *is_on = clicks > 0 || *is_on && clicks == 0;
        } else {
            match self {
                Self::TrafficMode => {
                    setup.traffic.filter =
                        turned(&TrafficFilter::ALL, setup.traffic.filter, clicks);
                }
                Self::TrafficAltMode => {
                    setup.traffic.altitude =
                        turned(&ALTITUDE_MODES, setup.traffic.altitude, clicks);
                }
                Self::TrafficMotion => {
                    setup.traffic.vectors = turned(&VectorMode::ALL, setup.traffic.vectors, clicks);
                }
                _ => {
                    setup.orientation = turned(&Orientation::ALL, setup.orientation, clicks);
                }
            }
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
            (Self::TrafficMode, SettingPart::Word) => {
                Some(SettingValue::TrafficFilter(setup.traffic.filter))
            }
            (Self::TrafficAltMode, SettingPart::Word) => {
                Some(SettingValue::AltitudeMode(setup.traffic.altitude))
            }
            (Self::TrafficMotion, SettingPart::Word) => {
                Some(SettingValue::VectorMode(setup.traffic.vectors))
            }
            (_, SettingPart::Word) => self
                .switch(&mut setup)
                .map(|is_on| SettingValue::Switch(*is_on)),
            (Self::AutoZoom, SettingPart::Value) => {
                Some(SettingValue::Displays(setup.auto_zoom.displays))
            }
            (Self::TrackVector, SettingPart::Value) => {
                Some(SettingValue::LookAhead(setup.vectors.look))
            }
            (
                Self::MostAhead | Self::LeastAhead | Self::TimeOut | Self::FuelRange,
                SettingPart::Value,
            ) => {
                let (minutes, _) = self.minutes(&setup)?;
                Some(SettingValue::Time(minutes, self.form()))
            }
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
                Self::CompassRose
                | Self::AllCallouts
                | Self::MostAhead
                | Self::LeastAhead
                | Self::TimeOut => true,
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
