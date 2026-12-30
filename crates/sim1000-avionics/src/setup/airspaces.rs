// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Of which airspaces the crew wants to hear: 02177-03b#s5-4-setting-airspace-alerts.

use avionics_base::navdata::AirspaceClass;
use serde::{Deserialize, Serialize};

use super::limits::{WIDEST_FT, at_most};

/// A kind of airspaces, as the box of the page has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum AirspaceKind {
    /// Class B, terminal manoeuvring areas and airways.
    ClassB,
    /// Class C and terminal control areas.
    ClassC,
    /// Class A and D.
    ClassD,
    /// Restricted and prohibited areas.
    Restricted,
    /// Areas for military operations.
    Military,
    /// All others.
    Other,
}

impl AirspaceKind {
    /// All of them, in the order of the box.
    pub const ALL: [Self; 6] = [
        Self::ClassB,
        Self::ClassC,
        Self::ClassD,
        Self::Restricted,
        Self::Military,
        Self::Other,
    ];

    /// The one to which an airspace of this class belongs. Where the guide has a class among the symbols of a map it
    /// belongs to the group there: 02177-03b#tab-5-4. None: nobody is told of it. Class E above the ground is nearly
    /// everywhere, and there every aircraft would be inside for good. Basis of both: assumed, ASP-025.
    pub(crate) const fn of(class: AirspaceClass) -> Option<Self> {
        Some(match class {
            AirspaceClass::B | AirspaceClass::EuroAirway => Self::ClassB,
            AirspaceClass::C => Self::ClassC,
            AirspaceClass::A
            | AirspaceClass::D
            | AirspaceClass::RadarService
            | AirspaceClass::TrafficZone
            | AirspaceClass::MilitaryZone => Self::ClassD,
            AirspaceClass::Restricted | AirspaceClass::Prohibited => Self::Restricted,
            AirspaceClass::Military => Self::Military,
            AirspaceClass::Warning
            | AirspaceClass::Alert
            | AirspaceClass::ModeCVeil
            | AirspaceClass::Radar
            | AirspaceClass::Identification
            | AirspaceClass::Other => Self::Other,
            AirspaceClass::E => return None,
        })
    }
}

/// What the crew has set for them. That all are off at first is assumed: 02177-03b#fig-1-14 has them so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AirspaceAlerts {
    /// By so much an airspace counts as higher and as lower than it is, in feet.
    #[serde(deserialize_with = "at_most::<WIDEST_FT, _>")]
    pub buffer_ft: u16,
    /// Whether there are messages for class B and its like.
    pub class_b: bool,
    /// For class C.
    pub class_c: bool,
    /// For class A and D.
    pub class_d: bool,
    /// For restricted areas.
    pub restricted: bool,
    /// For military ones.
    pub military: bool,
    /// For the others.
    pub other: bool,
}

impl AirspaceAlerts {
    /// Whether there are messages for this kind.
    #[must_use]
    pub const fn is_on(self, kind: AirspaceKind) -> bool {
        match kind {
            AirspaceKind::ClassB => self.class_b,
            AirspaceKind::ClassC => self.class_c,
            AirspaceKind::ClassD => self.class_d,
            AirspaceKind::Restricted => self.restricted,
            AirspaceKind::Military => self.military,
            AirspaceKind::Other => self.other,
        }
    }

    /// Switches the messages for this kind on or off.
    pub(crate) const fn switch(&mut self, kind: AirspaceKind, is_on: bool) {
        let switched = match kind {
            AirspaceKind::ClassB => &mut self.class_b,
            AirspaceKind::ClassC => &mut self.class_c,
            AirspaceKind::ClassD => &mut self.class_d,
            AirspaceKind::Restricted => &mut self.restricted,
            AirspaceKind::Military => &mut self.military,
            AirspaceKind::Other => &mut self.other,
        };
        *switched = is_on;
    }
}

impl Default for AirspaceAlerts {
    fn default() -> Self {
        Self {
            buffer_ft: 200,
            class_b: false,
            class_c: false,
            class_d: false,
            restricted: false,
            military: false,
            other: false,
        }
    }
}
