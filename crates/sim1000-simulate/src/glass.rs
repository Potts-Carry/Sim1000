// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Pictures of frames, drawn by the graphics card of the simulator.

use std::panic::{AssertUnwindSafe, catch_unwind};

use sim_glass::{Faces, GlassError, UnitFrame};
use sim_glass_screen::Camera;
use sim_glass_view::{GlassViewError, UnitCamera};

/// Why there is no picture.
#[derive(Debug, thiserror::Error)]
pub(crate) enum GlassPictureError {
    /// The letters in the build cannot be read.
    #[error("the letters cannot be read")]
    Faces(#[source] GlassError),
    /// The graphics card has not drawn it.
    #[error(transparent)]
    View(#[from] GlassViewError),
    /// The library of the graphics card panicked, as it may when the card is lost while it is waited for.
    /// That is caught here: the screen goes dark and the simulator goes on.
    #[error("the graphics card was lost while it drew")]
    Gone,
}

/// A camera of the core, with the device and the size it was made for.
pub(crate) struct Kept {
    camera: UnitCamera,
    device: wgpu::Device,
    size: [u32; 2],
}

/// The device of one frame of the simulator, and the camera that is kept from one to the next.
pub(crate) struct Glass<'a> {
    pub(crate) device: &'a wgpu::Device,
    pub(crate) queue: &'a wgpu::Queue,
    pub(crate) kept: &'a mut Option<Kept>,
}

impl Glass<'_> {
    /// The camera that is kept, or a new one when the device or the size is another.
    fn camera(&mut self, size: [u32; 2]) -> Result<UnitCamera, GlassPictureError> {
        let kept = self.kept.take();
        let kept = kept.filter(|kept| kept.size == size && kept.device == *self.device);
        if let Some(kept) = kept {
            return Ok(kept.camera);
        }
        let faces = Faces::load().map_err(GlassPictureError::Faces)?;
        Ok(pollster::block_on(UnitCamera::new(
            self.device,
            faces,
            size,
        ))?)
    }
}

impl Camera for Glass<'_> {
    type Error = GlassPictureError;

    /// The camera is out of its place while it draws, so one that failed is not used again.
    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, GlassPictureError> {
        let mut camera = self.camera(size)?;
        let draw = AssertUnwindSafe(|| camera.picture(self.device, self.queue, frame));
        let picture = catch_unwind(draw).map_err(|_| GlassPictureError::Gone)??;
        *self.kept = Some(Kept {
            camera,
            device: self.device.clone(),
            size,
        });
        Ok(picture.into_rgba())
    }
}
