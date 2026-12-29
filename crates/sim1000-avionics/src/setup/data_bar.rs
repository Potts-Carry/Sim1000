// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew wants to see in the data bar of the multi-function display.

use serde::{Deserialize, Serialize};

use crate::data_bar::{FIELDS, Item};

/// What each field of the bar tells, from the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataBar(pub [Item; FIELDS]);

impl Default for DataBar {
    /// As in 02177-03b#s5-1-pfd-navigation-status-box-and-mfd-data-bar.
    fn default() -> Self {
        Self([
            Item::GroundSpeed,
            Item::DesiredTrack,
            Item::Track,
            Item::TimeEnroute,
        ])
    }
}
