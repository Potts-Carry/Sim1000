// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// Counts the pictures it draws. They are black.
struct Counts<'a>(&'a AtomicUsize);

impl Camera for Counts<'_> {
    type Error = std::io::Error;

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, Self::Error> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Black.picture(frame, size)
    }
}

/// The next picture is due in an hour, so that no busy computer brings it before. The first click on a knob
/// does not wait for that, and the many after it do.
#[test]
fn a_click_is_shown_at_once_and_a_fast_run_of_them_is_not_drawn_one_by_one() {
    let mut stand_in = StandIn::start().unwrap();
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let (left, right) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let drawn = || [&left, &right].map(|count| count.load(Ordering::SeqCst));
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let pace = Pace::new(Duration::from_secs(3_600));
        let cameras = [Counts(&left), Counts(&right)];
        let flight = scope
            .spawn(|| fly_at_blocking(arguments, cameras, &pane, Database::default(), pace, None));
        let click = |stand_in: &mut StandIn| {
            pane.work(Hand {
                on: Display::Flight,
                act: Act::AltimeterSetting(1),
            });
            frames(stand_in, 1);
        };
        // The deck is dark in the first picture, for there is no aircraft yet.
        frames(&mut stand_in, 100);
        assert_eq!(drawn(), [0, 0]);
        // Until the deck is in the aircraft a click is lost.
        assert!((0..6_000).any(|_| {
            click(&mut stand_in);
            drawn() == [1, 1]
        }));
        for _ in 0..100 {
            click(&mut stand_in);
        }
        assert_eq!(drawn(), [1, 1]);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}
