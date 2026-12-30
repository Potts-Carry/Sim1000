// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The channels on which the radios to talk with can be tuned: 02177-03b#s4-2-changing-com-frequency-channel-spacing.

use avionics_base::tuning::Channels;
use serde::{Deserialize, Serialize};

/// How far apart they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ChannelSpacing {
    /// 25 kHz: 760 channels.
    #[default]
    Wide,
    /// 8.33 kHz: 3040 channels with those of 25 kHz among them.
    Narrow,
}

impl ChannelSpacing {
    /// Those through which the knob goes.
    pub(crate) const fn channels(self) -> Channels {
        match self {
            Self::Wide => Channels::COM_25,
            Self::Narrow => Channels::COM_833,
        }
    }
}
