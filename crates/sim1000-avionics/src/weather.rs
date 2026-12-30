// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Zero-allocation weather overlay preferences and display flags for FIS-B data-link weather.
//!
//! Full weather grids, reports, and advisories live outside this crate in `avionics-weather` so
//! `sim1000-avionics` stays free of heap allocation.

use serde::{Deserialize, Serialize};

use crate::softkeys::levels::KeyState;

/// Softkey label for the radar precipitation overlay on PFD and MFD maps.
pub(crate) const NEXRAD_KEY: &str = "NEXRAD";
/// Softkey label for airport weather flags on PFD and MFD maps.
pub(crate) const METAR_KEY: &str = "METAR";
/// Softkey label for the weather legend/age box on PFD maps.
pub(crate) const WX_LEGEND_KEY: &str = "WX LGND";
/// Softkey label for the weather legend window on the MFD navigation map.
pub(crate) const LEGEND_KEY: &str = "Legend";

/// Crew-selected data-link weather overlays stored in [`MapSetup`](crate::map::MapSetup).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherPrefs {
    /// Whether the NEXRAD precipitation mosaic overlay is enabled.
    pub nexrad: bool,
    /// Whether graphical METAR flags are enabled.
    pub metar: bool,
    /// Whether the weather product legend and age box is shown.
    pub wx_legend: bool,
    /// Whether data-link lightning strikes are enabled.
    pub lightning: bool,
    /// Whether cloud top altitude shading is enabled.
    pub cloud_tops: bool,
}

impl WeatherPrefs {
    /// Whether at least one weather map product is currently switched on.
    #[must_use]
    pub const fn has_any(self) -> bool {
        self.nexrad || self.metar || self.lightning || self.cloud_tops
    }

    /// Handles a weather overlay softkey press. Returns `true` when the key belongs to weather.
    pub fn press(&mut self, label: &str) -> bool {
        match label {
            NEXRAD_KEY => {
                self.nexrad = !self.nexrad;
                true
            }
            METAR_KEY => {
                self.metar = !self.metar;
                true
            }
            WX_LEGEND_KEY => {
                self.wx_legend = !self.wx_legend;
                true
            }
            LEGEND_KEY => {
                if self.has_any() {
                    self.wx_legend = !self.wx_legend;
                }
                true
            }
            _ => false,
        }
    }

    /// State of a weather softkey (`Legend` is subdued when no product is on per WXR-203).
    #[must_use]
    pub fn state(self, label: &str) -> Option<KeyState> {
        let on_or_ready = |is_on: bool| {
            if is_on { KeyState::On } else { KeyState::Ready }
        };
        match label {
            NEXRAD_KEY => Some(on_or_ready(self.nexrad)),
            METAR_KEY => Some(on_or_ready(self.metar)),
            WX_LEGEND_KEY => Some(on_or_ready(self.wx_legend)),
            LEGEND_KEY if self.has_any() => Some(on_or_ready(self.wx_legend)),
            LEGEND_KEY => Some(KeyState::Unavailable),
            _ => None,
        }
    }

    /// Snapshot of overlay flags handed to the renderer on a [`Map`](crate::map::Map).
    #[must_use]
    pub const fn badge(self, is_weather_page: bool) -> WeatherBadge {
        WeatherBadge {
            is_weather_page,
            nexrad: self.nexrad,
            metar: self.metar,
            wx_legend: self.wx_legend,
            lightning: self.lightning,
            cloud_tops: self.cloud_tops,
        }
    }
}

/// Weather overlay state copied onto a [`Map`](crate::map::Map) for the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeatherBadge {
    /// Whether this map is the dedicated Weather Data Link page.
    pub is_weather_page: bool,
    /// Whether NEXRAD precipitation is selected.
    pub nexrad: bool,
    /// Whether graphical METAR flags are selected.
    pub metar: bool,
    /// Whether the product legend and age box is selected.
    pub wx_legend: bool,
    /// Whether data-link lightning is selected.
    pub lightning: bool,
    /// Whether cloud tops are selected.
    pub cloud_tops: bool,
}

impl WeatherBadge {
    /// Whether any data-link weather product overlay is enabled.
    #[must_use]
    pub const fn has_any(self) -> bool {
        self.is_weather_page || self.nexrad || self.metar || self.lightning || self.cloud_tops
    }

    /// Whether NEXRAD radar precipitation should be drawn.
    #[must_use]
    pub const fn shows_nexrad(self) -> bool {
        self.is_weather_page || self.nexrad
    }

    /// Whether graphical METAR flags should be drawn.
    #[must_use]
    pub const fn shows_metar(self) -> bool {
        self.is_weather_page || self.metar
    }

    /// Whether data-link lightning strikes should be drawn.
    #[must_use]
    pub const fn shows_lightning(self) -> bool {
        self.is_weather_page || self.lightning
    }

    /// Whether cloud top altitude shading should be drawn.
    #[must_use]
    pub const fn shows_cloud_tops(self) -> bool {
        self.is_weather_page || self.cloud_tops
    }

    /// Whether SIGMET, AIRMET, CWA, and TFR advisories should be drawn (WXR-187).
    #[must_use]
    pub const fn shows_advisories(self) -> bool {
        self.is_weather_page
    }

    /// Whether the FIS-B product legend and age box should be drawn.
    #[must_use]
    pub const fn shows_legend(self) -> bool {
        self.is_weather_page || self.wx_legend
    }
}

#[cfg(test)]
mod tests;
