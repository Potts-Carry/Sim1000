// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of the crew alerts at the right of the flight display, and what the softkeys have to do
//! with it.
//!
//! Not here yet: the window on the multi-function display, which takes over the flight instruments when
//! the flight display fails. The list belongs to the deck, so that it can stand on either. Until then a
//! warning that rings while the flight display is dark goes on ringing: no key of the other display
//! acknowledges it.

use crate::crew_alerts::{Cause, CrewAlerts, Level, in_places};
use crate::softkeys::levels::{KeyState, Look, Row};

/// The most lines that are shown at a time.
pub const LINES: usize = 12;

/// The softkeys that scroll the window, and the one that opens their level.
pub(crate) const KEY: &str = "CAS";
pub(crate) const UP: &str = "CAS Up";
pub(crate) const DOWN: &str = "CAS Down";

/// What stands on the softkey of the alerts while a warning or a caution waits for the crew.
const WARNING: &str = "WARNING";
const CAUTION: &str = "CAUTION";

/// What stands in the one line of both tanks.
const BOTH_TANKS: &str = "LOW FUEL L-R";

/// What an alert says.
const fn words(cause: Cause) -> &'static str {
    match cause {
        Cause::CarbonMonoxide => "CO LVL HIGH",
        Cause::HighVolts => "HIGH VOLTS",
        Cause::LowVolts => "LOW VOLTS",
        Cause::OilPressure => "OIL PRESSURE",
        Cause::UnderspeedProtection => "USP ACTIVE",
        Cause::LowFuelLeft => "LOW FUEL L",
        Cause::LowFuelRight => "LOW FUEL R",
        Cause::LowVacuum => "LOW VACUUM",
        Cause::PropellerHeat => "PROP HEAT",
        Cause::StandbyBattery => "STBY BATT",
        Cause::AileronTrim => "AP AIL DISC",
        Cause::ProtectionMisconfigured => "ESP CONFIG",
        Cause::ProtectionConfigured => "ESP CONFIG VALID",
        Cause::ProtectionDegraded => "ESP DEGRADE",
        Cause::ProtectionFailed => "ESP FAIL",
        Cause::ProtectionOff => "ESP OFF",
    }
}

/// A line of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrewLine {
    /// What it says.
    pub words: &'static str,
    /// How heavy it is.
    pub level: Level,
    /// The crew has acknowledged it, or need not.
    pub is_acknowledged: bool,
    /// It flashes, as it has risen to its level, and is in the dark half of that.
    pub is_dark: bool,
}

/// The window as it is shown. Without a line there is no window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CrewWindow {
    /// The lines from the top. Behind the last one is nothing.
    pub lines: [Option<CrewLine>; LINES],
    /// How many are scrolled away above those that can be scrolled, and how many below.
    pub away: [usize; 2],
}

/// Every line there is, from the top. That of both tanks stands for the alert that came last of the two: a press
/// acknowledges both at once, so while one waits that one does.
fn all(alerts: &CrewAlerts, is_dark: bool) -> impl Iterator<Item = CrewLine> {
    const TANKS: [Cause; 2] = [Cause::LowFuelLeft, Cause::LowFuelRight];
    let tanks = || alerts.all().filter(|alert| TANKS.contains(&alert.cause));
    let both = tanks().count() == TANKS.len();
    let upper = tanks().next().map(|alert| alert.cause);
    let shown = alerts
        .all()
        .filter(move |alert| !both || !TANKS.contains(&alert.cause) || Some(alert.cause) == upper);
    shown.map(move |alert| CrewLine {
        words: if both && TANKS.contains(&alert.cause) {
            BOTH_TANKS
        } else {
            words(alert.cause)
        },
        level: alert.level,
        is_acknowledged: alert.is_acknowledged,
        is_dark: is_dark && alert.has_risen && !alert.is_acknowledged,
    })
}

/// How far the crew has scrolled the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Scroll {
    /// So many lines are away above.
    above: usize,
}

impl Scroll {
    /// How many lines are away above and below. Warnings stay, so they take room from the others.
    fn away(self, alerts: &CrewAlerts) -> [usize; 2] {
        let count = |is_warning: bool| {
            let lines = all(alerts, false);
            lines
                .filter(|line| (line.level == Level::Warning) == is_warning)
                .count()
        };
        let room = LINES.saturating_sub(count(true));
        let too_many = count(false).saturating_sub(room);
        let above = self.above.min(too_many);
        [above, too_many.saturating_sub(above)]
    }

    /// How a softkey of the window stands.
    pub(crate) fn state(self, label: &str, alerts: &CrewAlerts) -> Option<KeyState> {
        let [above, below] = self.away(alerts);
        let works = match label {
            KEY => above > 0 || below > 0,
            UP => above > 0,
            DOWN => below > 0,
            _ => return None,
        };
        let state = if works {
            KeyState::Ready
        } else {
            KeyState::Unavailable
        };
        Some(state)
    }

    /// Presses a softkey: it scrolls by a line.
    pub(crate) fn press(&mut self, label: &str, alerts: &CrewAlerts) {
        let [above, _] = self.away(alerts);
        match label {
            UP => self.above = above.saturating_sub(1),
            DOWN => self.above = above.saturating_add(1),
            _ => {}
        }
    }

    /// Goes on with the alerts. A new one that waits for the crew brings the window back to its top, where
    /// it is seen.
    pub(crate) fn follow(&mut self, alerts: &CrewAlerts) {
        let [above, _] = self.away(alerts);
        self.above = if alerts.came().is_some() { 0 } else { above };
    }

    /// The window. `is_dark` is one half of the flashing.
    pub(crate) fn window(self, alerts: &CrewAlerts, is_dark: bool) -> CrewWindow {
        let away = self.away(alerts);
        let [above, _] = away;
        let warnings = all(alerts, is_dark).take_while(|line| line.level == Level::Warning);
        let others = all(alerts, is_dark).skip_while(|line| line.level == Level::Warning);
        let shown = warnings.chain(others.skip(above));
        CrewWindow {
            lines: in_places(shown),
            away,
        }
    }
}

/// The level that the softkey of the alerts tells: the heaviest of the two that ask for a press.
fn told(alerts: &CrewAlerts) -> Option<Level> {
    let two = [Level::Warning, Level::Caution];
    two.into_iter().find(|level| alerts.waits(*level))
}

/// Has the softkey of the alerts tell a warning or a caution while one waits, whatever else it says.
pub(crate) fn call(row: &mut Row, key: &str, alerts: &CrewAlerts, is_dark: bool) {
    let (label, look) = match told(alerts) {
        Some(Level::Warning) => (WARNING, Look::Warning),
        Some(_) => (CAUTION, Look::Caution),
        None => return,
    };
    for key in row.iter_mut().flatten().filter(|shown| shown.label == key) {
        key.label = label;
        key.look = if is_dark { Look::Plain } else { look };
    }
}

/// The crew presses the softkey of the alerts: it acknowledges what the key tells, and every advisory.
/// Whether it told a warning or a caution is the answer; otherwise the key works the window of the messages.
pub(crate) fn acknowledge(alerts: &mut CrewAlerts) -> bool {
    alerts.acknowledge(Level::Advisory);
    let told = told(alerts);
    if let Some(level) = told {
        alerts.acknowledge(level);
    }
    told.is_some()
}

#[cfg(test)]
mod tests;
