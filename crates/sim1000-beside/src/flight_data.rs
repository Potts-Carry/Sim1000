// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The card that the data of the flight is written to, which is a folder.
//!
//! A thread of its own writes there, so that neither a step nor a picture waits for a disk that sleeps, or for a
//! folder on another computer that does not answer.
//!
//! Not here yet: while the card hangs the deck still says that data is written to it.

mod files;

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{
    Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError, channel, sync_channel,
};
use std::thread::JoinHandle;
use std::time::Duration;

use sim1000_cockpit::{LoggedLine, NewFile};
use tracing::{error, warn};

use files::Files;

/// So many lines wait for the thread, which are those of two minutes.
const WAITING: usize = 120;

/// The end of the program waits for so long until the last lines are written.
const PATIENCE: Duration = Duration::from_secs(5);

/// The card, as the loop of the program sees it. What still waits is written when this ends. The default has none.
#[derive(Debug, Default)]
pub struct FlightData {
    writer: Option<Writer>,
    /// The file that was to begin with a line for which there was no room.
    begins: Option<NewFile>,
    /// So many lines have found no room.
    lost: u64,
}

/// The thread that writes.
#[derive(Debug)]
struct Writer {
    to: SyncSender<LoggedLine>,
    /// So many lines are handed over and not written yet.
    waits: Arc<AtomicUsize>,
    thread: JoinHandle<()>,
    /// Nothing comes from here, and it closes when the thread is done.
    done: Receiver<()>,
    patience: Duration,
}

impl FlightData {
    /// A card in this `folder`. One that is not there is a card that nobody has put in: it is not made, so that
    /// nothing is written beside a card with a wrong name.
    pub fn in_blocking(folder: Option<PathBuf>) -> Self {
        let Some(folder) = folder else {
            return Self::default();
        };
        if !folder.is_dir() {
            warn!(folder = %folder.display(), "there is no such folder for the data of the flight");
            return Self::default();
        }
        let mut files = Files::new(folder);
        let write_blocking = move |line: &LoggedLine| {
            files.write_blocking(line).inspect_err(|error| {
                let folder = files.folder().display();
                error!(%folder, %error, "the data of the flight is no longer written");
            })
        };
        Self::with(write_blocking, PATIENCE)
    }

    /// One whose thread does this with each line, until that fails.
    fn with(
        mut write_blocking: impl FnMut(&LoggedLine) -> io::Result<()> + Send + 'static,
        patience: Duration,
    ) -> Self {
        let (to, from) = sync_channel(WAITING);
        let waits = Arc::new(AtomicUsize::new(0));
        let written = Arc::clone(&waits);
        let write_blocking = move |line: &LoggedLine| {
            write_blocking(line)?;
            written.fetch_sub(1, Ordering::Relaxed);
            Ok(())
        };
        let (is_done, done) = channel::<()>();
        let thread = std::thread::Builder::new().name("flight data".to_owned());
        let started = thread.spawn(move || {
            let lost = go_on_blocking(&from, write_blocking);
            if lost > 0 {
                error!(
                    lines = lost,
                    "what waited for the card is lost with the line that it did not take"
                );
            }
            drop(is_done);
        });
        let writer = match started {
            Ok(thread) => Some(Writer {
                to,
                waits,
                thread,
                done,
                patience,
            }),
            Err(error) => {
                error!(%error, "the data of the flight is not written");
                None
            }
        };
        Self {
            writer,
            begins: None,
            lost: 0,
        }
    }

    /// Whether there is a card to write to.
    pub fn is_there(&self) -> bool {
        let writer = self.writer.as_ref();
        writer.is_some_and(|writer| writer.done.try_recv() == Err(TryRecvError::Empty))
    }

    /// Hands on these `lines`. One that finds no room is lost and counted, and the log tells of the first.
    pub fn write(&mut self, lines: impl Iterator<Item = LoggedLine>) {
        let Some(writer) = &self.writer else {
            return;
        };
        for mut line in lines {
            // The file of a line that was lost begins with this one, or it would go under those of the file before.
            line.begins = line.begins.or(self.begins.take());
            // It counts before it is handed over, as the thread may write it at once.
            writer.waits.fetch_add(1, Ordering::Relaxed);
            let Err(refused) = writer.to.try_send(line) else {
                continue;
            };
            writer.waits.fetch_sub(1, Ordering::Relaxed);
            let TrySendError::Full(line) = refused else {
                continue;
            };
            if self.lost == 0 {
                warn!("the card is too slow, and data of the flight is lost");
            }
            self.lost = self.lost.wrapping_add(1);
            self.begins = line.begins;
        }
    }
}

impl Drop for FlightData {
    fn drop(&mut self) {
        if self.lost > 0 {
            warn!(
                lines = self.lost,
                "so much of the data of the flight is lost"
            );
        }
        let Some(writer) = self.writer.take() else {
            return;
        };
        // The thread writes what still waits, and then it ends.
        drop(writer.to);
        if writer.done.recv_timeout(writer.patience) == Err(RecvTimeoutError::Timeout) {
            // Nothing can end it from outside. It goes with the program.
            error!(
                lines = writer.waits.load(Ordering::Relaxed),
                "the card hangs, and the last data of the flight is not written"
            );
        } else if writer.thread.join().is_err() {
            error!("the thread for the data of the flight broke off");
        }
    }
}

/// Until nothing more comes, or a line cannot be written. So many are lost then: that one, and those that wait.
fn go_on_blocking(
    from: &Receiver<LoggedLine>,
    mut write_blocking: impl FnMut(&LoggedLine) -> io::Result<()>,
) -> usize {
    for line in from {
        if write_blocking(&line).is_err() {
            return from.try_iter().count().saturating_add(1);
        }
    }
    0
}

#[cfg(test)]
mod tests;
