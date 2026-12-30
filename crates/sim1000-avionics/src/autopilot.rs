// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the flight display shows of the autopilot: the box of its modes, the command bars, the alert of its
//! servos and that of the airspeed.
//!
//! All of it is worked out from what the shared autopilot says of itself. Which words and colours that has is
//! of the drawing.

use core::time::Duration;

use avionics_afcs::demand::Commands;
use avionics_afcs::modes::{Lateral, Vertical};
use avionics_afcs::shown::{Director, Disconnected, Lost, Reference, SetBack, Shown, SpeedLimit};
use avionics_base::time::Time;

use crate::engine_strip::is_dark;

mod coupled;
mod heard;
mod inputs;
pub mod installation;
mod keys;
mod protections;
mod status_alert;

pub use coupled::TooMany;
pub(crate) use coupled::{Before, Coupled};
pub use keys::AutopilotKey;
pub(crate) use protections::Protections;
pub use status_alert::StatusAlert;

/// What the flight display shows of the autopilot. The default is one that is off: nothing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Autopilot {
    /// The modes, while the director is on.
    pub modes: Modes,
    /// Whether the autopilot flies.
    pub sign: Option<Sign>,
    /// The one alert of the servos and of the unit that counts most.
    pub alert: Option<StatusAlert>,
    /// The attitude that the command bars show.
    pub bars: Option<Commands>,
    /// What stands above the airspeed.
    pub airspeed: Option<AirspeedSign>,
}

/// The modes in the box, from left to right.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Modes {
    /// The mode of the bank that waits.
    pub lateral_armed: Option<Lateral>,
    /// The active one, or the one that has just been lost.
    pub lateral: Option<Active<Lateral>>,
    /// The active mode of the pitch, or the one that has just been lost.
    pub vertical: Option<Active<Vertical>>,
    /// What that mode keeps or goes to, where the crew is told.
    pub reference: Option<Reference>,
    /// The modes of the pitch that wait, in their two places.
    pub vertical_armed: [Option<Waiting>; 2],
}

/// An active mode and how its word is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active<M> {
    /// The mode.
    pub mode: M,
    /// How its word is written.
    pub look: Look,
}

/// How the word of an active mode is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// As that of any active mode.
    Steady,
    /// On a plate, for half of the flash of one that has become active by itself.
    Plate,
    /// As that of an armed one: a low airspeed has set it back, and it is active again when that is over.
    SetBack,
    /// It has lost what it followed. Another mode is active in its stead.
    Lost {
        /// The half of the flash in which it stands on a plate.
        on_plate: bool,
    },
}

/// What waits in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    /// This mode.
    One(Vertical),
    /// This path of an approach, and the descent of the plan too, for which there is no place of its own.
    AndDescent(Vertical),
}

/// Whether the autopilot flies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// It does.
    Engaged,
    /// The crew steers by hand, and it goes on when they let go.
    ByHand,
    /// The crew has disconnected it. There is no word in the dark half of the flash.
    Disconnected {
        /// This is that half.
        is_dark: bool,
    },
    /// It has let go by itself. The word flashes in two colours.
    LetGo {
        /// The half in the colour of a warning.
        is_warning: bool,
    },
}

/// What stands above the airspeed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AirspeedSign {
    /// The airspeed that a mode keeps, in knots.
    Kept(f64),
    /// The pitch is taken from the mode because the aircraft is too fast.
    TooFast,
    /// The aircraft has come down to the slowest airspeed at which the autopilot flies.
    TooSlow,
}

/// Whether something that began to flash so long ago is in its first half, in which it is seen.
fn is_lit(since: Duration) -> bool {
    !is_dark(Time::from_micros(0).after(since))
}

impl Autopilot {
    /// What there is to show of `shown` at the instant `now`. In an unusual attitude the crew sees nothing but
    /// what it needs to get out of it, and so the airspeed alone.
    #[must_use]
    pub fn of(shown: &Shown, now: Time, is_unusual: bool) -> Self {
        let director = shown.director.as_ref();
        let modes = director.map(Modes::of).unwrap_or_default();
        let airspeed = airspeed(shown, &modes, now);
        if is_unusual {
            return Self {
                airspeed: airspeed.filter(|sign| !matches!(sign, AirspeedSign::Kept(_))),
                ..Self::default()
            };
        }
        Self {
            modes,
            sign: Sign::of(shown),
            alert: StatusAlert::of(&shown.servos),
            bars: director
                .filter(|_| shown.has_attitude)
                .and_then(|director| director.commands)
                .filter(|to| to.roll_deg.is_finite() && to.pitch_deg.is_finite()),
            airspeed,
        }
    }

    /// The vertical speed in feet a minute that a mode keeps, which has a bug beside its figures.
    #[must_use]
    pub fn vertical_speed(&self) -> Option<f64> {
        match self.modes.reference {
            Some(Reference::VerticalSpeed(rate)) => Some(rate),
            _ => None,
        }
    }

    /// The airspeed in knots that a mode keeps, which has a bug on the tape.
    #[must_use]
    pub fn kept_airspeed(&self) -> Option<f64> {
        self.modes.kept_airspeed()
    }
}

impl Modes {
    fn of(director: &Director) -> Self {
        let flashing = &director.flashing;
        let sets_back = [
            director.set_back == Some(SetBack::Both),
            director.set_back.is_some(),
        ];
        let [lateral_back, vertical_back] = sets_back;
        let vertical = active(
            director.vertical,
            flashing.vertical,
            flashing.lost_vertical,
            vertical_back,
        );
        // Beside a mode that is lost nothing is kept that belongs to the one in its stead.
        let is_lost = matches!(vertical.look, Look::Lost { .. });
        Self {
            lateral_armed: director.lateral_armed,
            lateral: Some(active(
                director.lateral,
                flashing.lateral,
                flashing.lost_lateral,
                lateral_back,
            )),
            vertical: Some(vertical),
            reference: director.reference.filter(|kept| !is_lost && is_told(kept)),
            vertical_armed: waiting(director),
        }
    }

    fn kept_airspeed(&self) -> Option<f64> {
        match self.reference {
            Some(Reference::Airspeed(speed)) => Some(speed),
            _ => None,
        }
    }
}

/// Whether the crew is told what a mode keeps. A pitch is not told, and what is no finite number has no place on
/// an instrument.
fn is_told(kept: &Reference) -> bool {
    match kept {
        Reference::Pitch(_) => false,
        Reference::Altitude(value)
        | Reference::VerticalSpeed(value)
        | Reference::Airspeed(value) => value.is_finite(),
    }
}

/// The word of the active `mode`. One that is lost stands in its place until the crew has seen it.
fn active<M>(
    mode: M,
    became: Option<Duration>,
    lost: Option<Lost<M>>,
    is_set_back: bool,
) -> Active<M> {
    if let Some(Lost { mode, since }) = lost {
        let on_plate = is_lit(since);
        return Active {
            mode,
            look: Look::Lost { on_plate },
        };
    }
    let look = if is_set_back {
        Look::SetBack
    } else if became.is_some_and(is_lit) {
        Look::Plate
    } else {
        Look::Steady
    };
    Active { mode, look }
}

/// The modes of the pitch that wait. The first place is that of an altitude, and the descent of the plan has it
/// while no altitude waits. The second is that of the path of an approach.
fn waiting(director: &Director) -> [Option<Waiting>; 2] {
    let armed = &director.vertical_armed;
    let descent = armed.descent.then_some(Waiting::One(Vertical::Descent));
    let path = armed.path.map(Waiting::One);
    let Some(altitude) = armed.altitude else {
        return [descent, path];
    };
    let second = match armed.path {
        Some(path) if armed.descent => Some(Waiting::AndDescent(path)),
        Some(path) => Some(Waiting::One(path)),
        None => descent,
    };
    [Some(Waiting::One(altitude)), second]
}

impl Sign {
    fn of(shown: &Shown) -> Option<Self> {
        if shown.is_engaged {
            return Some(if shown.is_steered_by_hand {
                Self::ByHand
            } else {
                Self::Engaged
            });
        }
        let Disconnected {
            by_itself, since, ..
        } = shown.disconnected.filter(|told| told.flashes)?;
        Some(if by_itself {
            Self::LetGo {
                is_warning: is_lit(since),
            }
        } else {
            Self::Disconnected {
                is_dark: !is_lit(since),
            }
        })
    }
}

/// What stands above the airspeed. A limit counts more than what is kept, and the one that is too fast flashes.
fn airspeed(shown: &Shown, modes: &Modes, now: Time) -> Option<AirspeedSign> {
    match shown.speed.beyond {
        Some(SpeedLimit::Slowest) => Some(AirspeedSign::TooSlow),
        Some(SpeedLimit::Fastest) if shown.speed.acts && !is_dark(now) => {
            Some(AirspeedSign::TooFast)
        }
        _ => modes.kept_airspeed().map(AirspeedSign::Kept),
    }
}

#[cfg(test)]
mod tests;
