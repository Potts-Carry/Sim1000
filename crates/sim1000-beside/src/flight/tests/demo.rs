// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The loop without any simulator.

use super::*;

/// The demonstration needs no X-Plane: with nobody at its address both displays get a picture.
#[test]
fn the_demonstration_shows_both_displays_by_itself() {
    let nobody = UdpSocket::bind("127.0.0.1:0").unwrap();
    let arguments = Arguments {
        demo: true,
        ..arguments(nobody.local_addr().unwrap())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        let begun = Instant::now();
        for which in Display::ALL {
            while !matches!(pane.news(which), News::Picture(_)) {
                assert!(begun.elapsed() < Duration::from_secs(60), "{which:?}");
                assert!(!flight.is_finished());
                std::thread::yield_now();
            }
        }
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}

/// The engine of a real flight gets no older by one that is made up.
#[test]
fn the_demonstration_leaves_the_hours_of_the_engine_alone() {
    let folder = Folder::new("demo-hours");
    let file = folder.file("engine");
    for (demo, holds) in [(true, "3600"), (false, "7200\n")] {
        std::fs::write(&file, "3600").unwrap();
        let arguments = Arguments {
            demo,
            engine_hours: Some(file.clone()),
            ..arguments(([127, 0, 0, 1], 0).into())
        };
        let mut kept = Kept::read_blocking(&arguments).unwrap();
        assert_eq!(kept.hours.kept(), Duration::from_secs(3_600));
        kept.hours.keep_blocking(Duration::from_secs(7_200));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), holds);
    }
}
