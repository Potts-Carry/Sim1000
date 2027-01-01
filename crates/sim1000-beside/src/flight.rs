// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop of the program.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use avionics_xplane::LinkError;
use panel_serial::UnitsError;
use sim_glass_screen::Camera;
use sim1000_avionics::deck::DeckError;
use sim1000_avionics::faults::{DATA_LOST, Faults};
use sim1000_avionics::flight_display::HeightUnit;
use sim1000_avionics::softkeys::Display;
use sim1000_cockpit::{Beside, Database, Observation, Serving, ServingError, checklists_blocking};
use tracing::{info, warn};

use crate::arguments::Arguments;
use crate::engine_hours::{EngineHours, EngineHoursError};
use crate::flight_data::FlightData;
use crate::journal::Journal;
use crate::kept_plans::KeptPlans;
use crate::kept_setup::KeptSetup;
use crate::pace::Pace;
use crate::pane::Pane;
use crate::panels::{Did, Panels};
use crate::profile_card::FolderProfileCard;
use crate::simulator::Simulator;
use crate::sounds::Speaker;
use crate::user_waypoints::{UserWaypoints, UserWaypointsError};
use crate::{almanac, demo, msfs, xplane};

/// The least time between two pictures, but for what the crew has done.
const PICTURE: Duration = Duration::from_millis(33);

/// Why the program ends.
#[derive(Debug, thiserror::Error)]
pub enum FlightError {
    /// X-Plane cannot be heard.
    #[error("X-Plane cannot be heard")]
    XPlane(#[from] LinkError),
    /// Microsoft Flight Simulator cannot be called there.
    #[error("Microsoft Flight Simulator cannot be called there")]
    Msfs(#[from] avionics_msfs::Broken),
    /// No cockpit can be served.
    #[error("no cockpit can be served")]
    Serving(#[from] ServingError),
    /// The deck cannot go on.
    #[error("the deck cannot go on")]
    Deck(#[from] DeckError),
    /// The file with the time of the engine in service cannot be used.
    #[error("the time of the engine in service is not known")]
    EngineHours(#[from] EngineHoursError),
    /// The file with the waypoints of the crew cannot be used.
    #[error("the waypoints of the crew are not known")]
    UserWaypoints(#[from] UserWaypointsError),
    /// The hardware display units cannot be heard.
    #[error("the hardware display units cannot be heard")]
    Panels(#[from] UnitsError),
    /// What is fitted in the aircraft makes no sense.
    #[error("the ranges of the sensors are none")]
    Fitted,
}

/// What outlasts the program, each in a file if one is named.
struct Kept {
    hours: EngineHours,
    setup: KeptSetup,
    waypoints: UserWaypoints,
    plans: KeptPlans,
}

impl Kept {
    fn read_blocking(arguments: &Arguments) -> Result<Self, FlightError> {
        let hours = EngineHours::read_blocking(arguments.engine_hours.as_deref())?;
        Ok(Self {
            // No engine has run in a flight that is made up.
            hours: if arguments.demo {
                hours.left_alone()
            } else {
                hours
            },
            setup: KeptSetup::read_blocking(arguments.memory.as_deref()),
            waypoints: UserWaypoints::read_blocking(arguments.user_waypoints.as_deref())?,
            // They are read once there is a deck to put them into.
            plans: KeptPlans::default(),
        })
    }
}

/// What the crew sees, hears and works beside the cockpit of the simulator.
struct Cabin<'a> {
    pane: &'a Pane,
    speaker: Speaker,
    panels: Panels,
}

impl Cabin<'_> {
    /// Hands the deck what the crew has done here since the last call.
    fn work<O: Observation>(&mut self, beside: &mut Beside<O>) {
        for hand in self.pane.hands() {
            beside.take(hand);
        }
        for did in self.panels.did(self.pane.lone()) {
            match did {
                Did::Moved(hand) => beside.take(hand),
                Did::Left(display) => beside.leave(display),
                Did::LeftAudio => beside.leave_audio(),
            }
        }
    }
}

/// Whether the waypoints of the crew are those that are made up. Nobody may fly to them in X-Plane.
/// Where the crew finds its waypoints. What the demonstration has is made up, unless there is a folder in the
/// `arguments`.
#[must_use]
pub fn database_blocking(arguments: &Arguments) -> Database {
    chosen(arguments, Database::of_this_computer_blocking)
}

/// The same with another way to those of the computer, which takes the folder that is named.
fn chosen(arguments: &Arguments, there: impl FnOnce(Option<PathBuf>) -> Database) -> Database {
    match (arguments.demo, &arguments.navigation_data) {
        (true, None) => demo::database(),
        (_, named) => there(named.clone()),
    }
}

/// Flies beside a simulator, or the demonstration, until `pane` is closed. The `cameras` draw the displays, from the
/// left, and `pane` has the pictures too. The crew finds waypoints in `database`.
pub fn fly_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    database: Database,
) -> Result<(), FlightError> {
    fly_at_blocking(arguments, cameras, pane, database, Pace::new(PICTURE), None)
}

/// Same as [`fly_blocking`], forwarding the host conformal terrain readiness flag from [`Card`](crate::Card).
pub fn fly_with_terrain_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    database: Database,
    host_terrain: Arc<AtomicBool>,
) -> Result<(), FlightError> {
    fly_at_blocking(
        arguments,
        cameras,
        pane,
        database,
        Pace::new(PICTURE),
        Some(host_terrain),
    )
}

/// The same, drawing at that `pace`.
fn fly_at_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    database: Database,
    pace: Pace,
    host_terrain: Option<Arc<AtomicBool>>,
) -> Result<(), FlightError> {
    if arguments.demo {
        let aircraft = demo::Aircraft::new();
        return fly_in_blocking(
            aircraft,
            arguments,
            cameras,
            pane,
            database,
            pace,
            host_terrain,
        );
    }
    if let Some(address) = arguments.msfs {
        let aircraft = msfs::Aircraft::at(address)?;
        info!(%address, "{}", msfs::READS_ONLY);
        return fly_in_blocking(
            aircraft,
            arguments,
            cameras,
            pane,
            database,
            pace,
            host_terrain,
        );
    }
    let xplane = xplane::Aircraft::open(arguments.xplane)?;
    info!(address = %arguments.xplane, "asks X-Plane");
    fly_in_blocking(
        xplane,
        arguments,
        cameras,
        pane,
        database,
        pace,
        host_terrain,
    )
}

/// The same with this `simulator`.
fn fly_in_blocking<S: Simulator, C: Camera>(
    simulator: S,
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
    database: Database,
    pace: Pace,
    host_terrain: Option<Arc<AtomicBool>>,
) -> Result<(), FlightError> {
    let mut kept = Kept::read_blocking(&arguments)?;
    let host_maps = !arguments.no_maps && host_terrain.is_some();
    // The loop comes round with every record, so that nobody has to ring for it.
    let mut serving = Serving::new(arguments.cockpit, cameras, || {})?;
    serving.set_host_maps(host_maps);
    let checklists = checklists_blocking(arguments.checklists.as_deref());
    let deck = deck_blocking(&arguments, &mut kept, database).with_checklists(checklists);
    *serving.beside() = if S::HAS_SERVOS {
        deck.with_autopilot()
    } else {
        deck
    };
    let panels = Panels::listen(&arguments)?;
    info!(cockpit = %serving.address(), "waits for {}", S::NAME);
    if arguments.instants {
        serving.note_instants();
    }
    let speaker = if arguments.silent {
        Speaker::default()
    } else {
        Speaker::start_blocking()
    };
    let cabin = Cabin {
        pane,
        speaker,
        panels,
    };
    let mut card = FlightData::in_blocking(arguments.flight_log);
    let ended = go_on_blocking(
        simulator,
        &mut serving,
        &mut kept,
        cabin,
        &mut card,
        pace,
        host_terrain.as_deref(),
    );
    kept.hours
        .keep_blocking(serving.beside().engine_in_service());
    let beside = serving.beside();
    kept.setup
        .keep_blocking(beside.setup(), beside.crew_profiles());
    kept.waypoints.keep_blocking();
    kept.plans.keep_blocking(serving.beside().stored_plans());
    // Last, since a card that hangs is waited for.
    drop(card);
    ended
}

/// The deck as it is at the start.
fn deck_blocking<O: Observation>(
    arguments: &Arguments,
    kept: &mut Kept,
    database: Database,
) -> Beside<O> {
    let height_unit = if arguments.metric {
        HeightUnit::Meters
    } else {
        HeightUnit::Feet
    };
    let profile_card = FolderProfileCard::in_blocking(arguments.flight_log.as_deref())
        .map(|card| Box::new(card) as Box<_>);
    let mut deck = Beside::with_engine(kept.hours.kept())
        .with_user_points(kept.waypoints.kept())
        .with_setup(kept.setup.begins())
        .with_crew_profiles(kept.setup.profiles())
        .with_profile_card(profile_card)
        .with_height_unit(height_unit)
        .with_almanac(almanac::foresee)
        .with_database(database);
    kept.plans = KeptPlans::read_blocking(arguments.memory.as_deref(), deck.stored_plans());
    let is_lost = kept.setup.is_lost() || kept.plans.is_lost();
    deck.with_faults(faults(arguments.faults, is_lost))
}

/// The faults that were `asked` for, and that of the display when its memory is damaged.
fn faults(asked: Faults, is_lost: bool) -> Faults {
    asked.and(Faults::of(|fault| fault.head == DATA_LOST && is_lost))
}

/// The loop itself, until `pane` is closed or something cannot go on.
fn go_on_blocking<S: Simulator, C: Camera>(
    mut simulator: S,
    serving: &mut Serving<S::Seen, C>,
    kept: &mut Kept,
    mut cabin: Cabin<'_>,
    card: &mut FlightData,
    mut pace: Pace,
    host_terrain: Option<&AtomicBool>,
) -> Result<(), FlightError> {
    let pane = cabin.pane;
    let begun = Instant::now();
    let mut before = S::SILENT;
    let mut journal = Journal::default();
    while !pane.is_closed() {
        let heard = simulator.turn_blocking(Instant::now())?;
        let simulation = S::simulation(&heard);
        if simulation != before {
            info!(?simulation, "{}", S::NAME);
            before = simulation;
        }
        serving.attend();
        cabin.work(serving.beside());
        if S::is_gone(simulation) {
            serving.beside().fall_silent();
        }
        serving.beside().put_card(card.is_there());
        serving.go_on(|pacer, events| simulator.turn(&heard, pacer, events))?;
        card.write(serving.beside().logged());
        let beside = serving.beside();
        kept.hours.go_on_blocking(beside.engine_in_service());
        let profiles = beside.crew_profiles();
        kept.setup
            .go_on_blocking(Instant::now(), beside.setup(), profiles);
        kept.waypoints.go_on_blocking(beside.user_points());
        kept.plans
            .go_on_blocking(Instant::now(), beside.stored_plans());
        for tune in serving.beside().asks() {
            if let Err(refused) = simulator.tune(tune, Instant::now()) {
                warn!(?tune, %refused, "a radio is not tuned");
            }
        }
        for listen in serving.beside().listens() {
            if let Err(refused) = simulator.listen(listen, Instant::now()) {
                warn!(?listen, %refused, "a radio is not listened to in this way");
            }
        }
        simulator.fly(&serving.beside().servo_demand(), Instant::now());
        for squawk in serving.beside().squawks() {
            if let Err(refused) = simulator.squawk(squawk, Instant::now()) {
                warn!(?squawk, %refused, "the transponder is not set");
            }
        }
        if S::is_paused(simulation) {
            serving.beside().pause();
        }
        let voice = serving.beside().setup().audio.voice;
        cabin.speaker.hear(serving.beside().sounds(), voice);
        let beside = serving.beside();
        journal.note(Display::ALL.map(|which| beside.screen(which)));
        if pace.is_due(Instant::now(), serving.beside().has_acted()) {
            let now = begun.elapsed();
            let is_paused = serving.beside().is_paused();
            if let Some(flag) = host_terrain {
                serving.set_host_terrain(flag.load(Ordering::Relaxed));
            }
            serving.show(now);
            for which in Display::ALL {
                pane.show(which, serving.picture(which), is_paused, now);
            }
        }
        for line in serving.instants() {
            info!("{line}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
