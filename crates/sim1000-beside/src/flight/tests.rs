// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use std::net::{SocketAddr, UdpSocket};

use sim_glass::UnitFrame;

use super::*;

/// Nobody wants a picture without a flight.
struct NoCard;

impl Camera for NoCard {
    type Error = std::io::Error;

    fn picture(&mut self, _: &UnitFrame, _: [u32; 2]) -> Result<Vec<u8>, Self::Error> {
        Err(std::io::Error::other("a picture without a flight"))
    }
}

fn arguments(xplane: &UdpSocket) -> Arguments {
    Arguments {
        xplane: xplane.local_addr().unwrap(),
        cockpit: ([127, 0, 0, 1], 0).into(),
        windows: [true; 2],
    }
}

/// A simulator that says nothing yet is waited for, until the window is closed.
#[test]
fn it_waits_for_a_simulator_until_it_is_closed() {
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let pane = Pane::new(&Display::ALL);
    let arguments = arguments(&silent);
    std::thread::scope(|scope| {
        let flight = scope.spawn(|| fly_blocking(arguments, [NoCard, NoCard], &pane));
        // It asks for what it needs, so it runs.
        let asked = silent.recv_from(&mut [0; 1024]).unwrap();
        assert!(asked.0 > 0);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!flight.is_finished());
        for which in Display::ALL {
            assert_eq!(pane.news(which), crate::pane::News::Same);
        }
        pane.close();
        assert!(flight.join().unwrap().is_ok());
    });
}

/// No other computer may reach the deck.
#[test]
fn it_does_not_listen_to_the_network() {
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut arguments = arguments(&silent);
    arguments.cockpit = SocketAddr::from(([0, 0, 0, 0], 0));
    let refused = fly_blocking(arguments, [NoCard, NoCard], &Pane::new(&[]));
    assert!(
        matches!(refused, Err(FlightError::Serving(_))),
        "{refused:?}"
    );
}
