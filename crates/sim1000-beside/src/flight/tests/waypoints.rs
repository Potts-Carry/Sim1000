// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

/// The page is the last of its group.
const TO_THE_PAGE: [Act; 3] = [Act::LargeFms(2), Act::SmallFms(127), Act::PushFms];
/// Enters the name A at the cursor, and says yes.
const MAKE: [Act; 3] = [Act::SmallFms(1), Act::Enter, Act::Enter];

fn work(pane: &Pane, acts: &[Act]) {
    for act in acts {
        let on = Display::MultiFunction;
        pane.work(Hand { on, act: *act });
    }
}

/// Flies until there is a picture.
fn until_it_is_there(stand_in: &mut StandIn, pane: &Pane) {
    assert!((0..6_000).any(|_| {
        frames(stand_in, 1);
        matches!(pane.news(Display::MultiFunction), News::Picture(_))
    }));
}

/// The crew deletes a waypoint of the file and makes one, which the file has while the flight goes on.
///
/// [2: WPT-059] [2: WPT-093]
#[test]
fn the_waypoints_of_the_crew_outlive_the_program() {
    let folder = Folder::new("waypoints");
    let file = folder.file("waypoints");
    std::fs::write(&file, "OLD 1 2\n").unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        until_it_is_there(&mut stand_in, &pane);
        // The deck has it from the first step on, or the file would be empty by now.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "OLD 1 2\n");
        let mut holds = |acts: &[Act], is: &dyn Fn(&str) -> bool| {
            work(&pane, acts);
            assert!((0..2_000).any(|_| {
                frames(&mut stand_in, 1);
                is(&std::fs::read_to_string(&file).unwrap())
            }));
        };
        let delete = [Act::LargeFms(2), Act::Clear, Act::Enter];
        holds(&[&TO_THE_PAGE[..], &delete[..]].concat(), &str::is_empty);
        work(&pane, &[Act::LargeFms(-2)]);
        holds(&MAKE, &|text| {
            text.starts_with("A ") && text.lines().count() == 1
        });
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}

struct Slow;

impl Camera for Slow {
    type Error = std::io::Error;

    fn picture(&mut self, frame: &UnitFrame, size: [u32; 2]) -> Result<Vec<u8>, Self::Error> {
        std::thread::sleep(Duration::from_millis(700));
        Black.picture(frame, size)
    }
}

#[test]
fn force_pause_held() {
    let folder = Folder::new("force_pause_held");
    let file = folder.file("waypoints");
    std::fs::write(&file, "OLD 1 2\n").unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        until_it_is_there(&mut stand_in, &pane);
        // The deck has it from the first step on, or the file would be empty by now.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "OLD 1 2\n");
        let mut holds = |acts: &[Act], is: &dyn Fn(&str) -> bool, more: usize| {
            work(&pane, acts);
            assert!((0..2_000).any(|_| {
                frames(&mut stand_in, 1);
                is(&std::fs::read_to_string(&file).unwrap())
            }), "step {more}");
            frames(&mut stand_in, more);
        };
        let delete = [Act::LargeFms(2), Act::Clear, Act::Enter];
        holds(&[&TO_THE_PAGE[..], &delete[..]].concat(), &str::is_empty, 150);
        work(&pane, &[Act::LargeFms(-2)]);
        holds(&MAKE, &|text| {
            text.starts_with("A ") && text.lines().count() == 1
        }, 1);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}


#[test]
fn force_pause_released() {
    let folder = Folder::new("force_pause_released");
    let file = folder.file("waypoints");
    std::fs::write(&file, "OLD 1 2\n").unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        until_it_is_there(&mut stand_in, &pane);
        // The deck has it from the first step on, or the file would be empty by now.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "OLD 1 2\n");
        let mut holds = |acts: &[Act], is: &dyn Fn(&str) -> bool, more: usize| {
            work(&pane, acts);
            assert!((0..2_000).any(|_| {
                frames(&mut stand_in, 1);
                is(&std::fs::read_to_string(&file).unwrap())
            }), "step {more}");
            frames(&mut stand_in, more);
        };
        let delete = [Act::LargeFms(2), Act::Clear, Act::ClearReleased, Act::Enter];
        holds(&[&TO_THE_PAGE[..], &delete[..]].concat(), &str::is_empty, 150);
        work(&pane, &[Act::LargeFms(-2)]);
        holds(&MAKE, &|text| {
            text.starts_with("A ") && text.lines().count() == 1
        }, 1);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}


#[test]
fn force_slow_held() {
    let folder = Folder::new("force_slow_held");
    let file = folder.file("waypoints");
    std::fs::write(&file, "OLD 1 2\n").unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Slow, Slow], &pane));
        until_it_is_there(&mut stand_in, &pane);
        // The deck has it from the first step on, or the file would be empty by now.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "OLD 1 2\n");
        let mut holds = |acts: &[Act], is: &dyn Fn(&str) -> bool| {
            work(&pane, acts);
            assert!((0..2_000).any(|_| {
                frames(&mut stand_in, 1);
                is(&std::fs::read_to_string(&file).unwrap())
            }));
        };
        let delete = [Act::LargeFms(2), Act::Clear, Act::Enter];
        holds(&[&TO_THE_PAGE[..], &delete[..]].concat(), &str::is_empty);
        work(&pane, &[Act::LargeFms(-2)]);
        holds(&MAKE, &|text| {
            text.starts_with("A ") && text.lines().count() == 1
        });
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}


#[test]
fn force_slow_released() {
    let folder = Folder::new("force_slow_released");
    let file = folder.file("waypoints");
    std::fs::write(&file, "OLD 1 2\n").unwrap();
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Slow, Slow], &pane));
        until_it_is_there(&mut stand_in, &pane);
        // The deck has it from the first step on, or the file would be empty by now.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "OLD 1 2\n");
        let mut holds = |acts: &[Act], is: &dyn Fn(&str) -> bool| {
            work(&pane, acts);
            assert!((0..2_000).any(|_| {
                frames(&mut stand_in, 1);
                is(&std::fs::read_to_string(&file).unwrap())
            }));
        };
        let delete = [Act::LargeFms(2), Act::Clear, Act::ClearReleased, Act::Enter];
        holds(&[&TO_THE_PAGE[..], &delete[..]].concat(), &str::is_empty);
        work(&pane, &[Act::LargeFms(-2)]);
        holds(&MAKE, &|text| {
            text.starts_with("A ") && text.lines().count() == 1
        });
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}


/// What could not be written in the flight is written at its end, if it can be then.
///
/// [2: WPT-059 failure]
#[test]
fn a_waypoint_that_could_not_be_kept_in_the_flight_is_kept_at_its_end() {
    let folder = Folder::new("waypoints-at-the-end");
    let inside = folder.file("not-there-yet");
    let file = inside.join("waypoints");
    let mut stand_in = StandIn::start().unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(stand_in.address())
    };
    let pane = Pane::new(&Display::ALL);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        until_it_is_there(&mut stand_in, &pane);
        work(&pane, &TO_THE_PAGE);
        work(&pane, &MAKE);
        // The hands are taken in their order: with the emergency channel the waypoint is made too.
        let act = Act::Radios(tuning::Hand::Press(Kind::Com));
        let on = Display::Flight;
        pane.work(Hand { on, act });
        until(
            &mut stand_in,
            &(format!("{COM}frequency_hz_833"), 121_500.0),
        );
        std::fs::create_dir(&inside).unwrap();
        frames(&mut stand_in, 20);
        assert!(!file.exists());
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("A "), "{text}");
}
