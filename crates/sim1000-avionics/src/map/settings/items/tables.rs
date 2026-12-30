// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The lines of each group in their order.

use super::{Absent, Item};
use crate::map::settings::value::SettingValue;
use crate::map::{MapRange, SymbolKind};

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

pub(super) const MAP: [Item; 15] = [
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
    Item::AutoZoom,
    Item::MostAhead,
    Item::LeastAhead,
    Item::TimeOut,
    Item::TrackVector,
    Item::AltitudeArc,
    Item::WindVector,
    Item::FuelRange,
    absent("Field of View", None),
];

pub(super) const LAND: [Item; 12] = [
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

pub(super) const AVIATION: [Item; 14] = [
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

pub(super) const AIRSPACE: [Item; 8] = [
    absent("Smart Airspace", None),
    absent("Airspace ALT LBL", None),
    upto("CL B/TMA/AWY", MapRange::NM_50),
    upto("CL C/CTA", MapRange::NM_50),
    upto("CL A/D", MapRange::NM_10),
    upto("Restricted", MapRange::NM_50),
    upto("MOA (Military)", MapRange::NM_50),
    upto("Other", MapRange::NM_50),
];

pub(super) const AIRWAYS: [Item; 2] = [
    Item::Symbol(SymbolKind::LowAirway),
    Item::Symbol(SymbolKind::HighAirway),
];

pub(super) const WEATHER: [Item; 5] = [
    Item::WxNexrad,
    Item::WxMetar,
    Item::WxLightning,
    Item::WxCloudTops,
    Item::WxLegend,
];

pub(super) const TRAFFIC: [Item; 4] = [
    Item::TrafficOverlay,
    Item::TrafficMode,
    Item::TrafficAltMode,
    Item::TrafficMotion,
];
