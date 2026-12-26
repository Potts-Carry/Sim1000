// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_scales::scales::TooManyMarks;
use sim_glass::{Faces, Rgba8};

use super::*;
use crate::seen::{lines, scene};

#[test]
fn an_instrument_that_cannot_be_drawn_is_crossed_out_and_leaves_the_others() {
    let field = Rect::new(100.0, 50.0, 200.0, 80.0);
    let green = Rgba8::rgb(0, 255, 0);
    let mut buffers = CanvasBuffers::new(Faces::load().unwrap());
    let good = |canvas: &mut Canvas<'_>| {
        canvas.fill(field, green);
        Ok(())
    };
    let whole = instrument(&mut buffers, field, good).unwrap();
    // One gives up by itself, the other draws more than a scene can hold.
    let stopped = instrument(&mut buffers, field, |canvas| {
        canvas.fill(field, green);
        Err(TooManyMarks.into())
    });
    let refused = instrument(&mut buffers, field, |canvas| {
        for _ in 0..64 * 1024 {
            canvas.fill(field, green);
        }
        Ok(())
    });
    for crossed in [stopped.unwrap(), refused.unwrap()] {
        let drawn = scene(&crossed);
        assert!(!drawn.iter().any(|one| one.colour == green));
        assert_eq!(
            lines(&drawn, Rgba8::rgb(255, 0, 0), 1.5),
            [
                [[100.0, 50.0], [300.0, 130.0]],
                [[300.0, 50.0], [100.0, 130.0]]
            ]
        );
    }
    // What failed before does not touch the next.
    assert_eq!(instrument(&mut buffers, field, good).unwrap(), whole);
}
