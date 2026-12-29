// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The command line.

use std::net::SocketAddr;
use std::path::PathBuf;

use sim1000_avionics::faults::{self, Faults};
use sim1000_avionics::softkeys::Display;

/// How the program is called.
pub const USAGE: &str = "\
sim1000 [--xplane 127.0.0.1:49000] [--cockpit 127.0.0.1:48100] [--window] [--window-right]
        [--instants] [--metric] [--silent]
        [--engine-hours FILE] [--user-waypoints FILE] [--memory FOLDER] [--fault HEAD]

  --xplane        where X-Plane listens
  --cockpit       where the plugin in the cockpit calls this program
  --window        shows the display on the left in a window too
  --window-right  shows the display on the right in a window too
  --instants      for measuring: the log says when a key was heard and when its picture was sent
  --metric        shows altitude and vertical speed in meters and meters per second
  --silent        makes no sound. Without it the chimes, the tones and the voice of the deck are heard
  --engine-hours  keeps how long the engine has been in service, as whole seconds, in this file. Without it
                  the engine is new at every start
  --user-waypoints  keeps the waypoints that the crew makes in this file, but for the temporary ones: a line
                  for each with its name, latitude, longitude and comment. Without it they end with the program
  --memory        keeps what the crew sets on the setup page in this folder. Without it that ends with the
                  program
  --fault         for training: a unit reports the fault whose message has this head, such as \"COM1 SERVICE\".
                  Several faults can have the same head, and the option can be given several times

In a window the mouse presses the softkeys, and so do F1 to F12. The arrows up and down turn the altimeter
knob. The arrows left and right turn the large ring of the knob for the pages, page up and down the small one;
Home pushes it. Enter is the key ENT, Backspace CLR, M MENU and P FPL.

The tuning knobs and transfer keys in the cockpit set the frequencies of X-Plane's radios. The softkeys of the
transponder set its code and its mode, and have it identify the aircraft. Nothing else is written to X-Plane.

To fly with it, build it with `cargo build --release -p sim1000-beside`. Without `--release` it draws
only about a third of the pictures.
With RUST_LOG=info,wgpu_hal=error,sim1000_beside=debug the log says what the display shows.";

/// Where the program finds X-Plane, where the cockpit finds the program, and what it shows and keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arguments {
    /// Where X-Plane listens.
    pub xplane: SocketAddr,
    /// Where the plugin in the cockpit calls the deck. Windows gives ports from 49152 on to whoever asks
    /// for any, so it is one below.
    pub cockpit: SocketAddr,
    /// The displays that are shown in a window too, from the left, for a screen of their own.
    pub windows: [bool; 2],
    /// Whether the log says when a key was heard, and when the picture after it was made and sent.
    pub instants: bool,
    /// Whether altitude and vertical speed use metric units.
    pub metric: bool,
    /// Whether nothing is to be heard.
    pub silent: bool,
    /// The file with the time that the engine has been in service.
    pub engine_hours: Option<PathBuf>,
    /// The file with the waypoints of the crew.
    pub user_waypoints: Option<PathBuf>,
    /// The folder for what the crew sets.
    pub memory: Option<PathBuf>,
    /// The faults that the units report of themselves.
    pub faults: Faults,
}

impl Arguments {
    /// The displays that have a window.
    pub fn in_windows(&self) -> impl Iterator<Item = Display> {
        let both = Display::ALL.into_iter().zip(self.windows);
        both.filter_map(|(which, wanted)| wanted.then_some(which))
    }
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            xplane: ([127, 0, 0, 1], 49_000).into(),
            cockpit: ([127, 0, 0, 1], 48_100).into(),
            windows: [false; 2],
            instants: false,
            metric: false,
            silent: false,
            engine_hours: None,
            user_waypoints: None,
            memory: None,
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
    /// This option has no file or folder behind it.
    #[error("{0} needs the name of a file or a folder")]
    File(String),
    /// No fault has this head.
    #[error("no unit reports a fault {0:?}")]
    Fault(String),
}

/// Reads what stands behind the name of the program.
pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Wanted, UsageError> {
    let mut arguments = Arguments::default();
    let mut heads = Vec::new();
    let mut words = words.into_iter();
    while let Some(option) = words.next() {
        let [left, right] = &mut arguments.windows;
        let place = match option.as_str() {
            "--xplane" => &mut arguments.xplane,
            "--cockpit" => &mut arguments.cockpit,
            "--window" => {
                *left = true;
                continue;
            }
            "--window-right" => {
                *right = true;
                continue;
            }
            "--instants" => {
                arguments.instants = true;
                continue;
            }
            "--silent" => {
                arguments.silent = true;
                continue;
            }
            "--metric" => {
                arguments.metric = true;
                continue;
            }
            "--engine-hours" | "--user-waypoints" | "--memory" => {
                // Another option is no name of a file.
                let file = words.next().filter(|word| !word.starts_with("--"));
                let place = match option.as_str() {
                    "--engine-hours" => &mut arguments.engine_hours,
                    "--memory" => &mut arguments.memory,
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
    arguments.faults = Faults::of(|fault| heads.iter().any(|head| head == fault.head));
    Ok(Wanted::Flight(Box::new(arguments)))
}

#[cfg(test)]
mod tests;
