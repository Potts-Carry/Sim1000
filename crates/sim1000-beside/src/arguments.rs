// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command line.

use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use sim1000_avionics::faults::{self, Faults};
use sim1000_avionics::softkeys::Display;

use crate::panels::PanelPorts;

/// How the program is called.
pub const USAGE: &str = "\
sim1000 [--xplane 127.0.0.1:49000 | --msfs ADDRESS | --demo] [--cockpit 127.0.0.1:48100]
        [--window] [--window-right] [--full-screen] [--screen-left N] [--screen-right N]
        [--panels] [--panel-left PORT] [--panel-right PORT] [--panel-speed 115200] [--instants] [--metric] [--silent]
        [--engine-hours FILE] [--user-waypoints FILE] [--memory FOLDER]
        [--navigation-data FOLDER] [--checklists FILE] [--fault HEAD]

  --xplane        where X-Plane listens
  --msfs          flies beside Microsoft Flight Simulator instead, which listens for programs at this address,
                  and only reads there: no knob or key of the deck does anything to that simulator, and the
                  deck has no autopilot. No flight has tried it yet
  --demo          flies a made-up flight instead, without any simulator. It adds nothing to the file of
                  --engine-hours
  --cockpit       where the plugin in the cockpit calls this program
  --window        shows the display on the left in a window too
  --window-right  shows the display on the right in a window too
  --full-screen   each display fills a screen instead of a window: that of a hardware display unit if there is
                  one, and otherwise another than the main one. The display on the left gets the screen that
                  is further to the left. With both displays and only one unit, that has the display that its
                  keys work; without --panels, and with both ports named, it goes by where it stands. The key
                  Escape ends the program
  --screen-left   the display on the left fills the screen with this number, 1, 2 and so on. The log gives each
                  screen its number
  --screen-right  the display on the right fills the screen with this number. If only one of the two is given,
                  only that display is shown, unless --window or --window-right asks for the other one too
  --panels        the keys and knobs of hardware display units on USB work the deck. The first unit on which
                  something is pressed or turned is the one on the left, or with --window-right alone the
                  one on the right
  --panel-left    the port of the unit on the left, which `panel-keys --list` names
  --panel-right   the port of the unit on the right. If only one of the two is given, only that unit is heard
  --panel-speed   how many bits in a second the units send: the number with which `panel-keys --speed` understands
                  them, if it needs one
  --instants      for measuring: the log says when a key was heard and when its picture was sent
  --metric        shows altitude and vertical speed in meters and meters per second
  --no-maps       disables open map tiles and terrain ground downloads (maps remain black)
  --silent        makes no sound. Without it the chimes, the tones and the voice of the deck are heard
  --engine-hours  keeps how long the engine has been in service, as whole seconds, in this file. Without it
                  the engine is new at every start
  --user-waypoints  keeps the waypoints that the crew makes in this file, but for the temporary ones: a line
                  for each with its name, latitude, longitude, what they were entered from, and comment. Without
                  it they end with the program
  --memory        keeps what the crew sets on the setup page, the flight plans that it stores and the active one in
                  this folder, every half minute and when the last window is closed. Without it they end with the
                  program
  --navigation-data  looks for airports, navaids and fixes in this folder first, in the place of the folder that
                  Simulate keeps on this computer. Those that Flightbag has built here count too: its airports
                  where they are newer, its navaids and fixes where this folder has none. The log says which
                  there are, and until when they are good. For --demo they are made up. With none there are the
                  airports that the program carries within itself
  --checklists    the checklists for the display on the right come from this file: `[Name]` begins a group and
                  `[!Name]` the one for an emergency, `= Name` a checklist, and any other line is an item,
                  `what | response`. Without it there is an example, which is not for flight
  --flight-log    this folder, which has to be there already, is the card that the data of the flight is written
                  to: a new file each time the display on the right gets power, with a line for each second, for
                  a program for tables, and its `profiles` subfolder holds imported and exported crew profiles.
                  Without it there is no card
  --fault         for training: a unit reports the fault whose message has this head, such as \"COM1 SERVICE\".
                  Several faults can have the same head, and the option can be given several times

In a window the mouse presses the softkeys, and so do F1 to F12. The arrows up and down turn the altimeter
knob. The arrows left and right turn the large ring of the knob for the pages, page up and down the small one;
Home pushes it. Enter is the key ENT, Backspace CLR, M MENU and P FPL.

The tuning knobs and transfer keys in the cockpit set the frequencies of X-Plane's radios, and the volume knobs
the volume of each and whether the letters of a station are heard. The softkeys of the transponder set its code
and its mode, and have it identify the aircraft. The autopilot moves X-Plane's aileron, elevator, and elevator
trim servos while engaged. Nothing else is written to X-Plane.

To fly with it, build it with `cargo build --release -p sim1000-beside`. Without `--release` it draws
only about a third of the pictures.
With RUST_LOG=info,wgpu_hal=error,sim1000_beside=debug the log says what the display shows.";

/// What the program flies beside, where the cockpit finds the program, and what it shows and keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Where X-Plane listens.
    pub xplane: SocketAddr,
    /// Where Microsoft Flight Simulator listens, if the deck flies beside that one.
    pub msfs: Option<SocketAddr>,
    /// Whether a made-up flight takes the place of X-Plane.
    pub demo: bool,
    /// Where the plugin in the cockpit calls the deck. Windows gives ports from 49152 on to whoever asks
    /// for any, so it is one below.
    pub cockpit: SocketAddr,
    /// The displays that are shown in a window too, from the left, for a screen of their own.
    pub windows: [bool; 2],
    /// Whether each of those fills a screen.
    pub full_screen: bool,
    /// The numbers of the screens that they fill, from 1 on, where the user has named one.
    pub screens: [Option<NonZeroUsize>; 2],
    /// The hardware display units that work the deck, if there are to be any.
    pub panels: Option<PanelPorts>,
    /// Whether the log says when a key was heard, and when the picture after it was made and sent.
    pub instants: bool,
    /// Whether altitude and vertical speed use metric units.
    pub metric: bool,
    /// Whether open map tiles and terrain ground fetching are disabled.
    pub no_maps: bool,
    /// Whether nothing is to be heard.
    pub silent: bool,
    /// The file with the time that the engine has been in service.
    pub engine_hours: Option<PathBuf>,
    /// The file with the waypoints of the crew.
    pub user_waypoints: Option<PathBuf>,
    /// The folder for what the crew sets.
    pub memory: Option<PathBuf>,
    /// The folder with the navigation data. None for those that this computer has for the simulator.
    pub navigation_data: Option<PathBuf>,
    /// The file with the checklists. None for the example.
    pub checklists: Option<PathBuf>,
    /// The folder that is the card for the data of the flight. None: there is no card.
    pub flight_log: Option<PathBuf>,
    /// The faults that the units report of themselves.
    pub faults: Faults,
}

impl Arguments {
    /// The displays that have a window.
    pub fn in_windows(&self) -> impl Iterator<Item = Display> {
        let both = Display::ALL.into_iter().zip(self.windows);
        both.filter_map(|(which, wanted)| wanted.then_some(which))
    }

    /// The display that a hardware unit has when it is the only one. None: that goes by where its screen stands.
    #[must_use]
    pub fn of_a_lone_unit(&self) -> Option<Display> {
        self.panels.as_ref()?.lone(self.windows)
    }
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            xplane: ([127, 0, 0, 1], 49_000).into(),
            cockpit: ([127, 0, 0, 1], 48_100).into(),
            msfs: None,
            demo: false,
            windows: [false; 2],
            full_screen: false,
            screens: [None; 2],
            panels: None,
            instants: false,
            metric: false,
            no_maps: false,
            silent: false,
            engine_hours: None,
            user_waypoints: None,
            memory: None,
            navigation_data: None,
            checklists: None,
            flight_log: None,
            faults: Faults::NONE,
        }
    }
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    /// To fly.
    Flight(Box<Arguments>),
    /// To say how the program is called.
    Help,
}

/// The command line is wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UsageError {
    /// This is no option.
    #[error("{0} is no option; --help says which there are")]
    Unknown(String),
    /// This option has no address behind it.
    #[error("{0} needs an address, such as 127.0.0.1:48100")]
    Address(String),
    /// This option has no port behind it.
    #[error("{0} needs the name of a port, which `panel-keys --list` shows")]
    Port(String),
    /// This option has no speed behind it.
    #[error("{0} needs a number of bits in a second, such as 115200")]
    Speed(String),
    /// This option has no number behind it.
    #[error("{0} needs the number of a screen, which the log tells: 1, 2 and so on")]
    Screen(String),
    /// Both displays are to fill the same screen, where one would hide the other.
    #[error("--screen-left and --screen-right both name the screen {0}")]
    SameScreen(NonZeroUsize),
    /// This option has no file or folder behind it.
    #[error("{0} needs the name of a file or a folder")]
    File(String),
    /// The deck flies beside one simulator.
    #[error("--xplane, --msfs and --demo exclude each other: the deck has one aircraft")]
    Aircraft,
    /// No fault has this head.
    #[error("no unit reports a fault {0:?}")]
    Fault(String),
}

/// Takes an option that needs nothing behind it; false if this is none.
fn switch(arguments: &mut Arguments, option: &str) -> bool {
    let [left, right] = &mut arguments.windows;
    let it = match option {
        "--window" => left,
        "--window-right" => right,
        "--full-screen" => &mut arguments.full_screen,
        "--demo" => &mut arguments.demo,
        "--instants" => &mut arguments.instants,
        "--silent" => &mut arguments.silent,
        "--metric" => &mut arguments.metric,
        "--no-maps" => &mut arguments.no_maps,
        "--panels" => {
            arguments.panels.get_or_insert_default();
            return true;
        }
        _ => return false,
    };
    *it = true;
    true
}

/// Reads what stands behind the name of the program.
pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Wanted, UsageError> {
    let mut arguments = Arguments::default();
    let mut heads = Vec::new();
    let mut words = words.into_iter();
    let mut is_xplane_named = false;
    while let Some(option) = words.next() {
        if switch(&mut arguments, &option) {
            continue;
        }
        let place = match option.as_str() {
            "--xplane" => {
                is_xplane_named = true;
                &mut arguments.xplane
            }
            "--msfs" => arguments.msfs.get_or_insert(arguments.xplane),
            "--cockpit" => &mut arguments.cockpit,
            "--panel-left" | "--panel-right" => {
                let port = words.next().filter(|word| !word.starts_with("--"));
                let panels = arguments.panels.get_or_insert_default();
                let place = if option == "--panel-left" {
                    &mut panels.left
                } else {
                    &mut panels.right
                };
                *place = Some(port.ok_or(UsageError::Port(option))?);
                continue;
            }
            "--panel-speed" => {
                let speed = words.next().and_then(|word| word.parse().ok());
                let speed = speed.filter(|bits| *bits > 0);
                let panels = arguments.panels.get_or_insert_default();
                panels.speed = speed.ok_or(UsageError::Speed(option))?;
                continue;
            }
            "--screen-left" | "--screen-right" => {
                let number = words.next().and_then(|word| word.parse().ok());
                let [left, right] = arguments.screens.each_mut();
                let (place, window) = if option == "--screen-left" {
                    (left, "--window")
                } else {
                    (right, "--window-right")
                };
                *place = Some(number.ok_or(UsageError::Screen(option))?);
                for implied in [window, "--full-screen"] {
                    switch(&mut arguments, implied);
                }
                continue;
            }
            "--engine-hours" | "--user-waypoints" | "--memory" | "--navigation-data"
            | "--checklists" | "--flight-log" => {
                // Another option is no name of a file.
                let file = words.next().filter(|word| !word.starts_with("--"));
                let place = match option.as_str() {
                    "--engine-hours" => &mut arguments.engine_hours,
                    "--memory" => &mut arguments.memory,
                    "--navigation-data" => &mut arguments.navigation_data,
                    "--checklists" => &mut arguments.checklists,
                    "--flight-log" => &mut arguments.flight_log,
                    _ => &mut arguments.user_waypoints,
                };
                *place = Some(file.ok_or(UsageError::File(option))?.into());
                continue;
            }
            "--fault" => {
                let head = words.next().unwrap_or_default().to_uppercase();
                if !faults::all().any(|fault| fault.head == head) {
                    return Err(UsageError::Fault(head));
                }
                heads.push(head);
                continue;
            }
            "--help" | "-h" => return Ok(Wanted::Help),
            _ => return Err(UsageError::Unknown(option)),
        };
        let address = words.next().and_then(|word| word.parse().ok());
        *place = address.ok_or(UsageError::Address(option))?;
    }
    agree(&arguments, is_xplane_named)?;
    arguments.faults = Faults::of(|fault| heads.iter().any(|head| head == fault.head));
    Ok(Wanted::Flight(Box::new(arguments)))
}

/// Whether the options can hold together: there is one aircraft, and a screen for each display.
fn agree(arguments: &Arguments, is_xplane_named: bool) -> Result<(), UsageError> {
    let aircraft = [is_xplane_named, arguments.msfs.is_some(), arguments.demo];
    if aircraft.into_iter().filter(|is_named| *is_named).count() > 1 {
        return Err(UsageError::Aircraft);
    }
    match arguments.screens {
        [Some(left), Some(right)] if left == right => Err(UsageError::SameScreen(left)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
