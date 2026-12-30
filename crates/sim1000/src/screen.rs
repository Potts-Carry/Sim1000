// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The screen of a display, and how its picture is put together. Both displays have the same.

use sim_glass::{Canvas, CanvasBuffers, Keep, LayerId, MapView, Rect, SceneSlot, Sheet, UnitFrame};
use sim1000_avionics::radios::{ComRadio, NavRadio, Radios};
use sim1000_avionics::setup::Intensity;
use sim1000_avionics::softkeys::levels::Row;

use crate::colours::{BLACK, LOST};
use crate::{FaceError, radios, softkeys};

/// Units of the original screen, across and down. Derived: no original gives a number, but the pictures
/// of a whole screen in 02177-03b#fig-4-1 and #fig-5-83 have this many pixels.
pub(crate) const SIZE: [u32; 2] = [1024, 768];
/// The whole screen.
pub(crate) const SCREEN: Rect = Rect::new(0.0, 0.0, SIZE[0] as f32, SIZE[1] as f32);

/// The dark screen beneath everything, with an opening for the map that lies there.
pub(crate) fn ground(
    buffers: &mut CanvasBuffers,
    map: Option<&MapView>,
) -> Result<Vec<u8>, FaceError> {
    let scene = buffers.scene(|canvas| {
        canvas.layer(LayerId::Background);
        match map {
            Some(map) => SCREEN
                .around(map.rect)
                .into_iter()
                .for_each(|beside| canvas.fill(beside, BLACK)),
            None => canvas.fill(SCREEN, BLACK),
        }
    })?;
    Ok(scene)
}

/// The scenes of what both displays have at their edges: the radios for navigation, those for talking,
/// and the softkeys.
pub(crate) fn edges(
    buffers: &mut CanvasBuffers,
    navigation: &Radios<NavRadio>,
    talking: &Radios<ComRadio>,
    row: &Row,
) -> Result<[Vec<u8>; 3], FaceError> {
    Ok([
        instrument(buffers, radios::NAV_FIELD, |canvas| {
            radios::navigation(canvas, navigation);
            Ok(())
        })?,
        instrument(buffers, radios::COM_FIELD, |canvas| {
            radios::talking(canvas, talking);
            Ok(())
        })?,
        instrument(buffers, softkeys::FIELD, |canvas| {
            softkeys::draw(canvas, row);
            Ok(())
        })?,
    ])
}

/// The picture of these scenes, each of which covers the screen, the lowest first, with the ground of a `map`
/// beneath them, on a screen with this light.
pub(crate) fn frame(
    map: Option<MapView>,
    scenes: impl IntoIterator<Item = Vec<u8>>,
    intensity: Intensity,
) -> UnitFrame {
    UnitFrame {
        size: SIZE,
        brightness: intensity.light(),
        sheets: [sheet(map, scenes), Sheet::default()],
    }
}

/// One of its two sheets.
pub(crate) fn sheet(map: Option<MapView>, scenes: impl IntoIterator<Item = Vec<u8>>) -> Sheet {
    let slot = |scene| SceneSlot {
        rect: SCREEN,
        scene,
        keep: Keep::Always,
    };
    Sheet {
        maps: map.into_iter().collect(),
        scenes: scenes.into_iter().map(slot).collect(),
    }
}

/// The scene of one instrument, or its crossed-out `field` when it cannot be drawn. Nothing of what was
/// drawn before the error is left.
pub(crate) fn instrument(
    buffers: &mut CanvasBuffers,
    field: Rect,
    draw: impl FnOnce(&mut Canvas<'_>) -> Result<(), FaceError>,
) -> Result<Vec<u8>, FaceError> {
    let mut drawn = Ok(());
    let scene = buffers.scene(|canvas| drawn = draw(canvas));
    if let (Ok(()), Ok(scene)) = (drawn, scene) {
        return Ok(scene);
    }
    let crossed = buffers.scene(|canvas| {
        canvas.layer(LayerId::Attitude);
        LOST.field(canvas, field);
        LOST.cross(canvas, field);
    })?;
    Ok(crossed)
}

#[cfg(test)]
mod tests;
