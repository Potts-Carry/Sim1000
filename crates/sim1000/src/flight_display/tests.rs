// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_scales::scales::TooManyMarks;
use sim_glass::Rgba8;

use super::*;
use crate::seen::{attitude, lines, scene};

#[test]
fn the_picture_has_the_size_of_the_original_screen_and_covers_it() {
    let frame = FlightFace::new().unwrap().frame(&FlightDisplay::default());
    let frame = frame.unwrap();
    assert_eq!(frame.size, [1024, 768]);
    let [instruments, over] = &frame.sheets;
    assert_eq!(over, &Sheet::default());
    let covers = |slot: &SceneSlot| slot.rect == Rect::new(0.0, 0.0, 1024.0, 768.0);
    assert!(instruments.scenes.iter().any(covers));
    assert_eq!(frame.maps().count(), 0);
}

#[test]
fn the_same_state_gives_the_same_picture_whatever_was_drawn_before() {
    let mut used = FlightFace::new().unwrap();
    for step in 0..=36 {
        let part = f64::from(step);
        let shown = attitude(part * 5.0 - 90.0, part * 10.0 - 180.0, part / 20.0 - 0.9);
        let fresh = FlightFace::new().unwrap().frame(&shown).unwrap();
        assert_eq!(used.frame(&shown).unwrap(), fresh, "{step}");
    }
}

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
