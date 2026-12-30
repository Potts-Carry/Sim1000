// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The graphics card that draws the displays.
//!
//! Not here yet: the ground beneath a map. It stays dark, as on a display without the data for it.

use std::borrow::Cow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sim_glass::{Faces, UnitFrame};
use sim_glass_screen::Camera;
use sim_glass_view::{GlassViewError, UnitCamera};
use sim_render::{HeadlessGpu, RenderError};
use sim1000_cockpit::OWN_SIZE;

/// Why there is no picture.
#[derive(Debug, thiserror::Error)]
pub enum CardError {
    /// No card draws for this program.
    #[error("no graphics card")]
    None(#[source] Box<RenderError>),
    /// The letters are not there.
    #[error("no letters to write with: {0}")]
    Letters(String),
    /// The card reports a fault of its own.
    #[error("the graphics card failed")]
    Failed(#[source] Box<RenderError>),
    /// The frame cannot be drawn.
    #[error("the frame cannot be drawn")]
    Draw(#[source] Box<GlassViewError>),
    /// The card went away while it drew.
    #[error("the graphics card was lost while it drew")]
    Lost,
}

/// The card that both displays draw on.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Option<Arc<HeadlessGpu>>>>);

impl Shared {
    fn card(&self) -> MutexGuard<'_, Option<Arc<HeadlessGpu>>> {
        // A card stands there whole or not at all.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The card, which is opened if nobody has it open.
    fn open(&self) -> Result<Arc<HeadlessGpu>, CardError> {
        let mut card = self.card();
        if let Some(gpu) = card.as_ref() {
            return Ok(Arc::clone(gpu));
        }
        let gpu = pollster::block_on(HeadlessGpu::new());
        let gpu = Arc::new(gpu.map_err(|error| CardError::None(Box::new(error)))?);
        tracing::info!(card = gpu.adapter.get_info().name, backend = ?gpu.backend, "draws");
        *card = Some(Arc::clone(&gpu));
        Ok(gpu)
    }

    /// `gpu` has failed. Unless the other display has a new one already, the next one to draw opens it.
    fn give_up(&self, gpu: &Arc<HeadlessGpu>) {
        let mut card = self.card();
        if card.as_ref().is_some_and(|open| Arc::ptr_eq(open, gpu)) {
            *card = None;
        }
    }
}

/// A camera for the size that was asked for last.
struct Ready {
    gpu: Arc<HeadlessGpu>,
    camera: ([u32; 2], UnitCamera),
}

/// Draws one display on the graphics card and brings the picture into main memory.
///
/// After a failure the card is taken anew for the next picture, since a card that was lost does not come
/// back by itself.
pub struct Card {
    shared: Shared,
    ready: Option<Ready>,
}

impl Card {
    /// One for each display, on the same graphics card.
    ///
    /// The card is opened here, which takes most of a second. During the flight the deck would stand still
    /// that long, and would take what it hears after it for a new beginning. Without a card the first
    /// picture tries again and says why there is none.
    #[must_use]
    pub fn both_blocking() -> [Self; 2] {
        let shared = Shared::default();
        [(); 2].map(|()| {
            let ready = Ready::new(&shared, OWN_SIZE);
            if let Err(error) = &ready {
                tracing::warn!(error = error as &dyn std::error::Error, "no card yet");
            }
            Self {
                shared: shared.clone(),
                ready: ready.ok(),
            }
        })
    }
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self
            .ready
            .as_ref()
            .map(|ready| ready.gpu.adapter.get_info().name);
        f.debug_tuple("Card").field(&name).finish()
    }
}

impl Camera for Card {
    type Error = CardError;

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, CardError> {
        let frame = &*without_ground(frame);
        let mut ready = match self.ready.take() {
            Some(ready) => ready,
            None => Ready::new(&self.shared, size)?,
        };
        // The library of the card panics when the card is lost in the middle of a picture. What it
        // leaves behind is dropped then, and nobody looks at it.
        let drawn = catch_unwind(AssertUnwindSafe(|| ready.picture(frame, size)));
        let drawn = drawn.unwrap_or(Err(CardError::Lost));
        if drawn.is_ok() {
            self.ready = Some(ready);
        } else {
            self.shared.give_up(&ready.gpu);
        }
        drawn
    }
}

impl Ready {
    fn new(shared: &Shared, size: [u32; 2]) -> Result<Self, CardError> {
        let gpu = shared.open()?;
        let camera = (size, camera(&gpu, size)?);
        Ok(Self { gpu, camera })
    }

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, CardError> {
        if self.camera.0 != size {
            self.camera = (size, camera(&self.gpu, size)?);
        }
        let picture = self
            .camera
            .1
            .picture(&self.gpu.device, &self.gpu.queue, frame);
        // The card's own fault says more than what comes of it.
        self.gpu
            .check_device()
            .map_err(|error| CardError::Failed(Box::new(error)))?;
        Ok(picture.map_err(refused)?.into_rgba())
    }
}

fn camera(gpu: &HeadlessGpu, size: [u32; 2]) -> Result<UnitCamera, CardError> {
    let faces = Faces::load().map_err(|error| CardError::Letters(error.to_string()))?;
    pollster::block_on(UnitCamera::new(&gpu.device, faces, size)).map_err(refused)
}

/// The same frame, and no map of it asks for ground: the camera refuses a frame of which it cannot draw all.
fn without_ground(frame: &UnitFrame) -> Cow<'_, UnitFrame> {
    let mut frame = Cow::Borrowed(frame);
    if frame.maps().next().is_some() {
        let sheets = &mut frame.to_mut().sheets;
        sheets.iter_mut().for_each(|sheet| sheet.maps.clear());
    }
    frame
}

fn refused(error: GlassViewError) -> CardError {
    CardError::Draw(Box::new(error))
}

#[cfg(test)]
mod tests;
