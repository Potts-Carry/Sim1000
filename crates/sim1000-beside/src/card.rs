// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The graphics card that draws the displays, with optional open map tiles beneath them.

mod credits;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sim_glass::{Faces, UnitFrame};
use sim_glass_maps::{GroundState, OpenGround, OpenMapCamera, OpenMapError, OpenTiles, TileCache};
use sim_glass_screen::Camera;
use sim_render::{HeadlessGpu, RenderError};
use sim1000_cockpit::OWN_SIZE;

use credits::{TILE_CACHE_LIMIT_BYTES, credit_places, tile_cache_dir};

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
    Draw(#[source] Box<OpenMapError>),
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
    camera: ([u32; 2], OpenMapCamera),
    has_maps: bool,
}

/// Draws one display on the graphics card and brings the picture into main memory.
///
/// After a failure the card is taken anew for the next picture, since a card that was lost does not come
/// back by itself.
pub struct Card {
    shared: Shared,
    ground: Option<OpenGround>,
    has_maps: bool,
    ready: Option<Ready>,
    host_terrain: Arc<AtomicBool>,
}

impl Card {
    /// One for each display, on the same graphics card, backed by public open map tiles and the
    /// local disk cache (`$SIMULATE_TILE_CACHE_DIR` or OS cache directory).
    #[must_use]
    pub fn both_blocking() -> [Self; 2] {
        let cache = tile_cache_dir().map(|folder| {
            tracing::info!(folder = %folder.display(), "caches open map tiles");
            TileCache::new(folder, TILE_CACHE_LIMIT_BYTES)
        });
        let grounds = OpenGround::both_blocking(OpenTiles::from_public_servers(cache));
        Self::with_grounds(grounds, true)
    }

    /// One for each display with no map engine (`OpenGround::none`), for `--no-maps` and offline tests.
    #[must_use]
    pub fn both_without_maps_blocking() -> [Self; 2] {
        Self::with_grounds([OpenGround::none(), OpenGround::none()], false)
    }

    fn with_grounds(grounds: [OpenGround; 2], has_maps: bool) -> [Self; 2] {
        let shared = Shared::default();
        grounds.map(|ground| {
            let mut card = Self {
                shared: shared.clone(),
                ground: Some(ground),
                has_maps,
                ready: None,
                host_terrain: Arc::new(AtomicBool::new(false)),
            };
            let ready = card.open_ready(OWN_SIZE);
            if let Err(error) = &ready {
                tracing::warn!(error = error as &dyn std::error::Error, "no card yet");
            }
            card.ready = ready.ok();
            card
        })
    }

    /// Shared flag updated from each rendered frame: `true` when `"svt"` reports [`GroundState::Whole`].
    #[must_use]
    pub fn host_terrain_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.host_terrain)
    }

    /// Whether the most recent `"svt"` frame reported [`GroundState::Whole`].
    #[must_use]
    pub fn host_terrain_ready(&self) -> bool {
        self.host_terrain.load(Ordering::Relaxed)
    }

    fn open_ready(&mut self, size: [u32; 2]) -> Result<Ready, CardError> {
        let ground = self.ground.take().unwrap_or_else(OpenGround::none);
        let has_maps = self.has_maps;
        self.has_maps = false;
        Ready::new(&self.shared, size, ground, has_maps)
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
        let mut ready = match self.ready.take() {
            Some(ready) => ready,
            None => self.open_ready(size)?,
        };
        let host_terrain = Arc::clone(&self.host_terrain);
        // The library of the card panics when the card is lost in the middle of a picture. What it
        // leaves behind is dropped then, and nobody looks at it.
        let drawn = catch_unwind(AssertUnwindSafe(|| ready.picture(frame, size)));
        let drawn = drawn.unwrap_or(Err(CardError::Lost));
        match drawn {
            Ok((rgba, svt_ready)) => {
                host_terrain.store(svt_ready, Ordering::Relaxed);
                self.ready = Some(ready);
                Ok(rgba)
            }
            Err(error) => {
                host_terrain.store(false, Ordering::Relaxed);
                self.shared.give_up(&ready.gpu);
                Err(error)
            }
        }
    }
}

impl Ready {
    fn new(
        shared: &Shared,
        size: [u32; 2],
        ground: OpenGround,
        has_maps: bool,
    ) -> Result<Self, CardError> {
        let gpu = shared.open()?;
        let camera = (size, camera(&gpu, size, ground)?);
        Ok(Self {
            gpu,
            camera,
            has_maps,
        })
    }

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<(Vec<u8>, bool), CardError> {
        if self.camera.0 != size {
            if self.has_maps {
                tracing::warn!(
                    old = ?self.camera.0,
                    new = ?size,
                    "display resized; recreating OpenMapCamera without live ground"
                );
                self.has_maps = false;
            }
            self.camera = (size, camera(&self.gpu, size, OpenGround::none())?);
        }
        let places = credit_places(frame);
        let drawn =
            self.camera
                .1
                .picture_blocking((&self.gpu.device, &self.gpu.queue), frame, &places);
        // The card's own fault says more than what comes of it.
        self.gpu
            .check_device()
            .map_err(|error| CardError::Failed(Box::new(error)))?;
        let picture = drawn.map_err(refused)?;
        let svt_ready = picture
            .grounds
            .iter()
            .any(|(id, state)| id == "svt" && *state == GroundState::Whole);
        Ok((picture.picture.into_rgba(), svt_ready))
    }
}

fn camera(
    gpu: &HeadlessGpu,
    size: [u32; 2],
    ground: OpenGround,
) -> Result<OpenMapCamera, CardError> {
    let faces = Faces::load().map_err(|error| CardError::Letters(error.to_string()))?;
    pollster::block_on(OpenMapCamera::new(&gpu.device, faces, size, ground)).map_err(refused)
}

fn refused(error: OpenMapError) -> CardError {
    CardError::Draw(Box::new(error))
}

#[cfg(test)]
mod tests;
