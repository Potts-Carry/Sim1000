// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The graphics card that draws the displays.

use std::panic::{AssertUnwindSafe, catch_unwind};

use sim_glass::{Faces, UnitFrame};
use sim_glass_screen::Camera;
use sim_glass_view::{GlassViewError, UnitCamera};
use sim_render::{HeadlessGpu, RenderError};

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

/// A card, with a camera for the size that was asked for last.
struct Ready {
    gpu: HeadlessGpu,
    camera: Option<([u32; 2], UnitCamera)>,
}

/// Draws on the graphics card and brings the picture into main memory.
///
/// After a failure the card is taken anew for the next picture, since a card that was lost does not come
/// back by itself.
#[derive(Default)]
pub struct Card(Option<Ready>);

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self
            .0
            .as_ref()
            .map(|ready| ready.gpu.adapter.get_info().name);
        f.debug_tuple("Card").field(&name).finish()
    }
}

impl Camera for Card {
    type Error = CardError;

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, CardError> {
        let mut ready = match self.0.take() {
            Some(ready) => ready,
            None => Ready::new()?,
        };
        // The library of the card panics when the card is lost in the middle of a picture. What it
        // leaves behind is dropped then, and nobody looks at it.
        let rgba = catch_unwind(AssertUnwindSafe(|| ready.picture(frame, size)))
            .map_err(|_| CardError::Lost)??;
        self.0 = Some(ready);
        Ok(rgba)
    }
}

impl Ready {
    fn new() -> Result<Self, CardError> {
        let gpu = pollster::block_on(HeadlessGpu::new());
        let gpu = gpu.map_err(|error| CardError::None(Box::new(error)))?;
        tracing::info!(card = gpu.adapter.get_info().name, backend = ?gpu.backend, "draws");
        Ok(Self { gpu, camera: None })
    }

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, CardError> {
        let refused = |error| CardError::Draw(Box::new(error));
        let mut camera = match self.camera.take() {
            Some((of, camera)) if of == size => camera,
            _ => {
                let faces = Faces::load().map_err(|error| CardError::Letters(error.to_string()))?;
                pollster::block_on(UnitCamera::new(&self.gpu.device, faces, size))
                    .map_err(refused)?
            }
        };
        let picture = camera.picture(&self.gpu.device, &self.gpu.queue, frame);
        // The card's own fault says more than what comes of it.
        self.gpu
            .check_device()
            .map_err(|error| CardError::Failed(Box::new(error)))?;
        let rgba = picture.map_err(refused)?.into_rgba();
        self.camera = Some((size, camera));
        Ok(rgba)
    }
}
