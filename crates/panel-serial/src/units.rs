// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The units that are plugged in, each heard on a thread of its own.

use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use serialport::SerialPortBuilder;
use tracing::warn;

use crate::hearing::{News, Teller, What, hear_blocking};
use crate::ports::{Port, ports_blocking};

/// Bits in a second, of eight bits without parity and one stop bit each.
pub const SPEED: u32 = 115_200;
/// How often somebody looks for a plug that was put in.
const LOOK: Duration = Duration::from_secs(1);
/// How long a read waits for a byte.
const PATIENCE: Duration = Duration::from_millis(50);
/// How long the end waits for the threads, each of which looks once in [`PATIENCE`] whether it is time to end. Only one
/// whose port does not open takes longer, and nobody can break that off.
const END: Duration = Duration::from_secs(1);

/// Which units are to be heard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// Their ports. With none, every unit that is known by its USB numbers.
    pub ports: Vec<String>,
    /// Bits in a second.
    pub speed: u32,
}

impl Default for Wanted {
    fn default() -> Self {
        Self {
            ports: Vec::new(),
            speed: SPEED,
        }
    }
}

/// Nobody can look for units.
#[derive(Debug, thiserror::Error)]
#[error("no thread can be started that looks for the units")]
pub struct UnitsError(#[from] std::io::Error);

/// The units that are plugged in, now or later. The threads end with this, but for one whose port the system is still
/// opening.
#[derive(Debug)]
pub struct Units {
    news: Receiver<News>,
    stop: Arc<AtomicBool>,
    /// Whoever looks for units sleeps on the other end.
    wakes: Option<Sender<()>>,
    looks: Option<JoinHandle<()>>,
}

impl Units {
    /// Begins to look for the units that are `wanted`, and goes on with that: a plug may be put in later, and
    /// pulled and put back.
    pub fn listen(wanted: Wanted) -> Result<Self, UnitsError> {
        Self::listen_through(wanted, open_blocking)
    }

    fn listen_through(wanted: Wanted, opens: Opens) -> Result<Self, UnitsError> {
        let (tells, news) = channel();
        let (wakes, sleeps) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let looks = Looks {
            wanted,
            opens,
            news: tells,
            stop: Arc::clone(&stop),
            heard: Vec::new(),
            refused: Vec::new(),
        };
        let thread = Builder::new().name("panel units".to_string());
        Ok(Self {
            news,
            stop,
            wakes: Some(wakes),
            looks: Some(thread.spawn(move || looks.go_on_blocking(&sleeps))?),
        })
    }

    /// What is new since the last call.
    pub fn news(&self) -> impl Iterator<Item = News> {
        self.news.try_iter()
    }

    /// Waits for the next news, for so long at most.
    #[must_use]
    pub fn wait_blocking(&self, longest: Duration) -> Option<News> {
        self.news.recv_timeout(longest).ok()
    }
}

impl Drop for Units {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.wakes = None;
        if let Some(looks) = self.looks.take()
            && looks.join().is_err()
        {
            warn!("whoever looked for the units broke off");
        }
    }
}

/// Opens the port of this name at this speed, or says why it cannot.
type Opens = fn(&str, u32) -> Result<Box<dyn Read + Send>, String>;

/// The thread that opens and hears a port. It brings the reason when the port could not be opened.
type Hears = JoinHandle<Result<(), String>>;

/// Whoever looks for units.
struct Looks {
    wanted: Wanted,
    opens: Opens,
    news: Sender<News>,
    stop: Arc<AtomicBool>,
    /// The ports that somebody opens or hears, each on a thread of its own: one that never opens holds nobody up.
    heard: Vec<(Arc<str>, Hears)>,
    /// The ports that could not be opened when it was tried last, with the reason, so that it is told once.
    refused: Vec<(Arc<str>, String)>,
}

impl Looks {
    fn go_on_blocking(mut self, sleeps: &Receiver<()>) {
        let (runs, all_ended) = channel();
        loop {
            self.look_blocking(&runs);
            if sleeps.recv_timeout(LOOK) != Err(RecvTimeoutError::Timeout) {
                break;
            }
        }
        // Each thread has one of these, so that nobody has one when all of them have ended.
        drop(runs);
        let is_late = all_ended.recv_timeout(END) == Err(RecvTimeoutError::Timeout);
        for (port, thread) in self.heard {
            if is_late && !thread.is_finished() {
                warn!(%port, "the port is still being opened, and is left to that");
            } else if thread.join().is_err() {
                warn!(%port, "the thread of a unit broke off");
            }
        }
    }

    fn look_blocking(&mut self, runs: &Sender<()>) {
        self.take_ended_blocking();
        let ports = self.ports_blocking();
        self.refused.retain(|(port, _)| ports.contains(port));
        for port in ports {
            if self.heard.iter().all(|(heard, _)| *heard != port) {
                self.begin(port, runs.clone());
            }
        }
    }

    /// Takes in what came of the threads that have ended. That waits for none.
    fn take_ended_blocking(&mut self) {
        let all = std::mem::take(&mut self.heard).into_iter();
        let (ended, heard) = all.partition(|(_, thread)| thread.is_finished());
        self.heard = heard;
        let ended: Vec<_> = ended;
        for (port, thread) in ended {
            self.refused.retain(|(refused, _)| *refused != port);
            match thread.join() {
                Ok(Ok(())) => {}
                Ok(Err(why)) => self.refused.push((port, why)),
                Err(_) => warn!(%port, "the thread of a unit broke off"),
            }
        }
    }

    /// The ports that should be open.
    fn ports_blocking(&self) -> Vec<Arc<str>> {
        if !self.wanted.ports.is_empty() {
            let named = self.wanted.ports.iter();
            return named.map(|port| port.as_str().into()).collect();
        }
        match ports_blocking() {
            Ok(ports) => known(ports),
            Err(error) => {
                warn!(
                    error = &error as &dyn std::error::Error,
                    "no unit can be found"
                );
                Vec::new()
            }
        }
    }

    /// Begins to open the port and to hear the unit behind it. The thread `runs` for as long as it has that.
    fn begin(&mut self, port: Arc<str>, runs: Sender<()>) {
        let (opens, speed) = (self.opens, self.wanted.speed);
        let (news, stop) = (self.news.clone(), Arc::clone(&self.stop));
        let its = Arc::clone(&port);
        let last = self.refused.iter().find(|(refused, _)| *refused == port);
        let last = last.map(|(_, why)| why.clone());
        let hears = move || {
            let _runs = runs;
            let teller = Teller {
                port: its,
                news: &news,
            };
            // Nobody listens any more where the news cannot be told, so there is nobody to tell of that.
            match opens(&teller.port, speed) {
                Ok(opened) => hear_blocking(opened, &teller, &stop).ok(),
                Err(why) if last.as_ref() == Some(&why) => return Err(why),
                Err(why) => {
                    teller.tell(What::Refused(why.clone())).ok();
                    return Err(why);
                }
            };
            Ok(())
        };
        let thread = Builder::new().name(format!("panel unit {port}"));
        match thread.spawn(hears) {
            Ok(thread) => self.heard.push((port, thread)),
            Err(error) => warn!(%port, %error, "no thread can be started that hears this unit"),
        }
    }
}

/// Of all the ports those of the units that are known. Another board on this computer may start anew when its port is
/// opened, so none is opened to find out what it is.
fn known(ports: Vec<Port>) -> Vec<Arc<str>> {
    let known = ports.into_iter().filter(Port::is_known);
    known.map(|port| port.path.into()).collect()
}

/// How a port is opened.
fn builder(port: &str, speed: u32) -> SerialPortBuilder {
    serialport::new(port, speed)
        .timeout(PATIENCE)
        // Some units on USB send nothing before the computer says so that it listens.
        .dtr_on_open(true)
}

fn open_blocking(port: &str, speed: u32) -> Result<Box<dyn Read + Send>, String> {
    match builder(port, speed).open() {
        Ok(opened) => Ok(Box::new(opened)),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(unix)]
#[cfg(test)]
mod tests;
