// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the crew hears: the chime of the alerts, the tones of the selected altitude and of the autopilot, and the
//! voice.
//!
//! The computer's own programs play and speak, each in a process of its own, and a thread starts and stops them, so
//! that neither a step nor a picture waits for a sound. Without such a program it is silent.

mod programs;
mod ringing;
mod tones;

use std::io;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::thread::JoinHandle;
use std::time::Instant;

use sim1000_avionics::chimes::Sounds;
use sim1000_avionics::setup::Voice;
use tracing::warn;

use programs::{Program, Programs};
use ringing::{Ringing, Sound};

/// So many words of the deck wait for the thread. It takes them at once, and one that finds no place is late anyway.
const WAITING: usize = 64;

/// So many programs make the same sound at most. One needs longer than its sound does, so that two chimes of a warning
/// overlap; if there are more, the first of them hangs.
const MOST: usize = 3;

/// Whoever makes the sounds. It ends with this.
#[derive(Debug, Default)]
pub struct Speaker {
    to: Option<SyncSender<(Sounds, Voice)>>,
    thread: Option<JoinHandle<()>>,
    /// What was told last.
    told: Sounds,
}

impl Speaker {
    /// One with the programs of this computer.
    pub fn start_blocking() -> Self {
        Self::with_blocking(Players::new_blocking(Programs::of(std::env::consts::OS)))
    }

    fn with_blocking(players: io::Result<Players>) -> Self {
        let mut players = match players {
            Ok(players) => players,
            Err(error) => {
                warn!(%error, "the deck is silent");
                return Self::default();
            }
        };
        let (to, from) = sync_channel(WAITING);
        let thread = std::thread::Builder::new().name("sounds".to_owned());
        match thread.spawn(move || players.go_on_blocking(&from)) {
            Ok(thread) => Self {
                to: Some(to),
                thread: Some(thread),
                told: Sounds::default(),
            },
            Err(error) => {
                warn!(%error, "the deck is silent");
                Self::default()
            }
        }
    }

    /// Hears what there is to be heard after a turn of the deck, and with whose voice words are said.
    pub fn hear(&mut self, sounds: Sounds, voice: Voice) {
        // What sounds once is news each time, and a chime that goes on is not.
        let is_news = sounds != self.told || sounds.is_once();
        if let Some(to) = self.to.as_ref().filter(|_| is_news)
            && to.try_send((sounds, voice)).is_ok()
        {
            self.told = sounds;
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.to = None;
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            warn!("the sounds broke off");
        }
    }
}

/// The processes that sound now.
#[derive(Debug)]
struct Players {
    programs: Programs,
    /// The folder with the tones, which goes with this.
    folder: PathBuf,
    /// The voice for words.
    voice: Voice,
    playing: Vec<(Sound, Child)>,
    /// The programs that could not be started, which is told once for each.
    missing: Vec<Program>,
}

impl Players {
    fn new_blocking(programs: Programs) -> io::Result<Self> {
        let name = format!("sim1000-sounds-{}", std::process::id());
        Self::in_folder_blocking(programs, std::env::temp_dir().join(name))
    }

    fn in_folder_blocking(programs: Programs, folder: PathBuf) -> io::Result<Self> {
        let players = Self {
            programs,
            folder,
            voice: Voice::default(),
            playing: Vec::new(),
            missing: Vec::new(),
        };
        std::fs::create_dir_all(&players.folder)?;
        for (name, tone) in tones::ALL {
            std::fs::write(players.folder.join(name), tone.in_a_file())?;
        }
        Ok(players)
    }

    /// Until the deck is gone.
    fn go_on_blocking(&mut self, from: &Receiver<(Sounds, Voice)>) {
        let mut ringing = Ringing::default();
        loop {
            let now = Instant::now();
            let heard = match ringing.next() {
                Some(next) => from.recv_timeout(next.saturating_duration_since(now)),
                None => from.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            let due = match heard {
                Ok((sounds, voice)) => {
                    self.voice = voice;
                    ringing.hear(sounds, Instant::now())
                }
                Err(RecvTimeoutError::Timeout) => ringing.go_on(Instant::now()),
                Err(RecvTimeoutError::Disconnected) => return,
            };
            for sound in due.stops.into_iter().flatten() {
                self.stop_blocking(sound);
            }
            for sound in due.begins.into_iter().flatten() {
                self.begin_blocking(sound);
            }
        }
    }

    fn begin_blocking(&mut self, sound: Sound) {
        self.playing
            .retain_mut(|(_, child)| matches!(child.try_wait(), Ok(None)));
        let Some(program) = self.programs.of_the_sound(sound, self.voice) else {
            return;
        };
        let mut same = self.playing.iter().filter(|(its, _)| *its == sound);
        if same.nth(MOST - 1).is_some()
            && let Some(first) = self.playing.iter().position(|(its, _)| *its == sound)
        {
            let (_, mut child) = self.playing.remove(first);
            end_blocking(&mut child);
        }
        let started = program
            .command(sound, &self.folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match started {
            Ok(child) => self.playing.push((sound, child)),
            Err(error) if !self.missing.contains(&program) => {
                warn!(program = program.name, %error, "a sound is missing");
                self.missing.push(program);
            }
            Err(_) => {}
        }
    }

    /// Ends these sounds, and all others that are over.
    fn stop_blocking(&mut self, what: Sound) {
        for (_, child) in self.playing.iter_mut().filter(|(sound, _)| *sound == what) {
            end_blocking(child);
        }
        self.playing.retain(|(sound, _)| *sound != what);
    }
}

impl Drop for Players {
    fn drop(&mut self) {
        for (_, child) in &mut self.playing {
            end_blocking(child);
        }
        if let Err(error) = std::fs::remove_dir_all(&self.folder) {
            warn!(folder = %self.folder.display(), %error, "the tones stay behind");
        }
    }
}

/// Ends it, and waits until it is gone.
fn end_blocking(child: &mut Child) {
    // One that is over already cannot be ended.
    child.kill().ok();
    child.wait().ok();
}

#[cfg(test)]
mod tests;
