// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
mod at_once;
mod beside_msfs;
mod demo;
mod either;
#[cfg(unix)]
mod panels;
mod plans;
mod setup;
mod sounds;
mod transponder;
mod volume;
mod waypoints;
mod written;

use std::net::{SocketAddr, UdpSocket};

use avionics_xplane::StandIn;
use sim_glass::UnitFrame;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::tuning::{self, Kind};
use sim1000_avionics::unit::Act;

use super::*;
use crate::folder::Folder;
use crate::pane::News;

/// Flies with the waypoints that are made up, or with none: no test depends on what this computer has.
fn fly_blocking<C: Camera>(
    arguments: Arguments,
    cameras: [C; 2],
    pane: &Pane,
) -> Result<(), FlightError> {
    let database = if arguments.demo {
        database_blocking(&arguments)
    } else {
        Database::default()
    };
    super::fly_blocking(arguments, cameras, pane, database)
}

/// Nobody wants a picture without a flight.
struct NoCard;

impl Camera for NoCard {
    type Error = std::io::Error;

    fn picture(&mut self, _: &UnitFrame, _: [u32; 2]) -> Result<Vec<u8>, Self::Error> {
        Err(std::io::Error::other("a picture without a flight"))
    }
}

/// Its pictures are black, and are there at once.
struct Black;

impl Camera for Black {
    type Error = std::io::Error;

    fn picture(
        &mut self,
        _: &UnitFrame,
        [width, height]: [u32; 2],
    ) -> Result<Vec<u8>, Self::Error> {
        Ok([0, 0, 0, 255].repeat((width * height) as usize))
    }
}

const COM: &str = "sim/cockpit2/radios/actuators/com1_";

fn arguments(xplane: SocketAddr) -> Arguments {
    Arguments {
        xplane,
        cockpit: ([127, 0, 0, 1], 0).into(),
        windows: [true; 2],
        silent: true,
        ..Arguments::default()
    }
}

/// Without hardware units.
fn cabin(pane: &Pane, speaker: Speaker) -> Cabin<'_> {
    Cabin {
        pane,
        speaker,
        panels: Panels::default(),
    }
}

/// A simulator that says nothing yet is waited for, until the window is closed.
#[test]
fn it_waits_for_a_simulator_until_it_is_closed() {
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let pane = Pane::new(&Display::ALL);
    let arguments = arguments(silent.local_addr().unwrap());
    std::thread::scope(|scope| {
        let flight = scope.spawn(|| fly_blocking(arguments, [NoCard, NoCard], &pane));
        // It asks for what it needs, so it runs.
        let asked = silent.recv_from(&mut [0; 1024]).unwrap();
        assert!(asked.0 > 0);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!flight.is_finished());
        for which in Display::ALL {
            assert_eq!(pane.news(which), News::Same);
        }
        pane.close();
        assert!(flight.join().unwrap().is_ok());
    });
}

/// No other computer may reach the deck.
#[test]
fn it_does_not_listen_to_the_network() {
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut arguments = arguments(silent.local_addr().unwrap());
    arguments.cockpit = SocketAddr::from(([0, 0, 0, 0], 0));
    let refused = fly_blocking(arguments, [NoCard, NoCard], &Pane::new(&[]));
    assert!(
        matches!(refused, Err(FlightError::Serving(_))),
        "{refused:?}"
    );
}

/// Ends the flight also when a check fails, or the test would wait for it for ever.
struct Closes<'a>(&'a Pane);

impl Drop for Closes<'_> {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// Flies the stand-in for so many frames, and says what was written to it in that time.
fn frames(stand_in: &mut StandIn, count: usize) -> Vec<(String, f32)> {
    for _ in 0..count {
        stand_in.fly(0.02);
        stand_in.take().unwrap();
        stand_in.send().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
    std::mem::take(&mut stand_in.written)
}

/// Flies on until this was written last, and says all that was written. The computer may be busy, so this
/// has time.
fn until(stand_in: &mut StandIn, last: &(String, f32)) -> Vec<(String, f32)> {
    let mut written = Vec::new();
    for _ in 0..2_000 {
        written.extend(frames(stand_in, 1));
        if written.last() == Some(last) {
            return written;
        }
    }
    panic!("{last:?} was not written, but {written:?}");
}

/// The deck writes to X-Plane what a hand asks of a radio, and else nothing.
///
/// [2: SYS-020] [2: SYS-030] [2: SYS-073]
#[test]
fn a_hand_on_the_radios_reaches_x_plane_and_nothing_else_does() {
    let mut stand_in = StandIn::start().unwrap();
    let arguments = arguments(stand_in.address());
    let pane = Pane::new(&Display::ALL);
    let work = |on, act| pane.work(Hand { on, act });
    let radio = |does| Act::Radios(does);
    std::thread::scope(|scope| {
        let closes = Closes(&pane);
        let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
        // Before there is a picture there is no deck that takes a hand.
        let is_there = |stand_in: &mut StandIn| {
            assert_eq!(frames(stand_in, 1), []);
            matches!(pane.news(Display::Flight), News::Picture(_))
        };
        assert!((0..6_000).any(|_| is_there(&mut stand_in)));
        assert_eq!(frames(&mut stand_in, 100), []);
        work(Display::Flight, Act::AltimeterSetting(3));
        work(Display::MultiFunction, Act::Softkey(2));
        assert_eq!(frames(&mut stand_in, 50), []);

        let path = |field| format!("{COM}{field}");
        let (active, standby) = (path("frequency_hz_833"), path("standby_frequency_hz_833"));
        let before = [&active, &standby].map(|path| stand_in.get(path));
        for _ in 0..3 {
            work(Display::Flight, radio(tuning::Hand::Large(Kind::Com, 1)));
        }
        let tuned = before[1] + 3_000.0;
        // As many as there were steps in which it was turned, and the last one has it all.
        let written = until(&mut stand_in, &(standby.clone(), tuned));
        assert!(written.iter().all(|(path, _)| *path == standby));
        assert_eq!(frames(&mut stand_in, 100), []);

        work(
            Display::MultiFunction,
            radio(tuning::Hand::Press(Kind::Com)),
        );
        work(
            Display::MultiFunction,
            radio(tuning::Hand::Release(Kind::Com)),
        );
        let last = (standby, before[0]);
        let written = until(&mut stand_in, &last);
        assert_eq!(written, [(active, tuned), last]);
        assert_eq!(frames(&mut stand_in, 150), []);
        drop(closes);
        assert!(flight.join().unwrap().is_ok());
    });
}

/// The engine is as old at the start of a flight as it was at the end of the one before.
///
/// [2: EIS-023 normal]
#[test]
fn the_age_of_the_engine_outlives_the_program() {
    let folder = Folder::new("outlives");
    let file = folder.file("engine");
    std::fs::write(&file, "7200").unwrap();
    let age = || -> u64 {
        let text = std::fs::read_to_string(&file).unwrap();
        text.trim().parse().unwrap()
    };
    for least in [7_202, 7_204] {
        let mut stand_in = StandIn::start().unwrap();
        let arguments = Arguments {
            engine_hours: Some(file.clone()),
            ..arguments(stand_in.address())
        };
        let pane = Pane::new(&Display::ALL);
        std::thread::scope(|scope| {
            let closes = Closes(&pane);
            let flight = scope.spawn(|| fly_blocking(arguments, [Black, Black], &pane));
            let is_there = |stand_in: &mut StandIn| {
                frames(stand_in, 1);
                matches!(pane.news(Display::Flight), News::Picture(_))
            };
            assert!((0..6_000).any(|_| is_there(&mut stand_in)));
            // Whatever the computer is busy with, the emergency channel comes after two seconds of the deck.
            let act = Act::Radios(tuning::Hand::Press(Kind::Com));
            let on = Display::Flight;
            pane.work(Hand { on, act });
            until(
                &mut stand_in,
                &(format!("{COM}frequency_hz_833"), 121_500.0),
            );
            if least == 7_204 {
                // It is kept in the flight too, for a program that is killed.
                let before = age();
                assert!((0..2_000).any(|_| {
                    stand_in.fly(0.1);
                    frames(&mut stand_in, 1);
                    age() >= before + 60
                }));
            }
            drop(closes);
            assert!(flight.join().unwrap().is_ok());
        });
        assert!(age() >= least, "{} and not {least}", age());
    }
}

/// A flight does not begin with an engine whose age cannot be read, or its file would be lost.
#[test]
fn it_does_not_fly_with_a_file_that_it_cannot_read() {
    let folder = Folder::new("cannot-read");
    let file = folder.file("letter");
    std::fs::write(&file, "a letter").unwrap();
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let arguments = Arguments {
        engine_hours: Some(file.clone()),
        ..arguments(silent.local_addr().unwrap())
    };
    // Closed, so that a flight that begins all the same ends.
    let pane = Pane::new(&[]);
    pane.close();
    let refused = fly_blocking(arguments, [NoCard, NoCard], &pane);
    assert!(
        matches!(refused, Err(FlightError::EngineHours(_))),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "a letter");
}

/// Neither does one begin with a file of waypoints that cannot be read.
#[test]
fn it_does_not_fly_with_waypoints_that_it_cannot_read() {
    let folder = Folder::new("no-waypoints");
    let file = folder.file("letter");
    std::fs::write(&file, "a letter").unwrap();
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let arguments = Arguments {
        user_waypoints: Some(file.clone()),
        ..arguments(silent.local_addr().unwrap())
    };
    let pane = Pane::new(&[]);
    pane.close();
    let refused = fly_blocking(arguments, [NoCard, NoCard], &pane);
    assert!(
        matches!(refused, Err(FlightError::UserWaypoints(_))),
        "{refused:?}"
    );
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "a letter");
}
