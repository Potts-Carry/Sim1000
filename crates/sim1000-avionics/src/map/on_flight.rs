// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Where the flight display has its map, and the softkeys with which the crew chooses that: 02177-03b#s5-1.

use super::Room;
use crate::softkeys::levels::KeyState;

/// The place of the map of the flight display. None is there until the crew wants one, as in 02177-03b#fig-2-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum OnFlight {
    /// There is no map.
    #[default]
    Nowhere,
    /// Navigation map in a corner at the foot.
    Inset,
    /// Navigation map in the card of the compass.
    Compass,
    /// Traffic map in a corner at the foot.
    InsetTraffic,
    /// Traffic map in the card of the compass.
    CompassTraffic,
}

impl OnFlight {
    /// That to which the softkey with this label leads.
    fn of(label: &str) -> Option<Self> {
        match label {
            "Map Off" => Some(Self::Nowhere),
            "Inset Map" => Some(Self::Inset),
            "HSI Map" => Some(Self::Compass),
            "Inset Trfc" => Some(Self::InsetTraffic),
            "HSI Trfc" => Some(Self::CompassTraffic),
            _ => None,
        }
    }

    /// Whether the map currently shown on the flight display is the dedicated traffic map.
    pub(crate) const fn is_traffic(self) -> bool {
        matches!(self, Self::InsetTraffic | Self::CompassTraffic)
    }

    /// Does what the softkey with this label is for, if it is one of these.
    pub(crate) fn press(&mut self, label: &str) {
        if label == "TFC Map" {
            *self = match *self {
                Self::Nowhere | Self::Inset => Self::InsetTraffic,
                Self::Compass => Self::CompassTraffic,
                Self::InsetTraffic | Self::CompassTraffic => Self::Nowhere,
            };
            return;
        }
        *self = Self::of(label).unwrap_or(*self);
    }

    /// How that softkey stands. None: it is none of these.
    pub(crate) fn state(self, label: &str) -> Option<KeyState> {
        if label == "TFC Map" {
            return Some(if self.is_traffic() {
                KeyState::On
            } else {
                KeyState::Ready
            });
        }
        Self::of(label).map(|its| {
            if its == self {
                KeyState::On
            } else {
                KeyState::Ready
            }
        })
    }

    /// The room that the map has there. At an unusual attitude the inset goes, and the compass stays as it is.
    pub(crate) const fn room(self, is_in_reversion: bool, is_unusual: bool) -> Option<Room> {
        match self {
            Self::Inset | Self::InsetTraffic if is_unusual => None,
            Self::Inset | Self::InsetTraffic if is_in_reversion => Some(Room::InsetAtRight),
            Self::Inset | Self::InsetTraffic => Some(Room::Inset),
            Self::Compass | Self::CompassTraffic => Some(Room::Compass),
            Self::Nowhere => None,
        }
    }
}
