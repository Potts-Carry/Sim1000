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
    /// In a corner at the foot.
    Inset,
    /// In the card of the compass.
    Compass,
}

impl OnFlight {
    /// That to which the softkey with this label leads.
    fn of(label: &str) -> Option<Self> {
        match label {
            "Map Off" => Some(Self::Nowhere),
            "Inset Map" => Some(Self::Inset),
            "HSI Map" => Some(Self::Compass),
            _ => None,
        }
    }

    /// Does what the softkey with this label is for, if it is one of these.
    pub(crate) fn press(&mut self, label: &str) {
        *self = Self::of(label).unwrap_or(*self);
    }

    /// How that softkey stands. None: it is none of these.
    pub(crate) fn state(self, label: &str) -> Option<KeyState> {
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
            Self::Inset if is_unusual => None,
            Self::Inset if is_in_reversion => Some(Room::InsetAtRight),
            Self::Inset => Some(Room::Inset),
            Self::Compass => Some(Room::Compass),
            Self::Nowhere => None,
        }
    }
}
