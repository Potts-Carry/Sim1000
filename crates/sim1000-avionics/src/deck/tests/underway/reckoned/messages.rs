// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which message the crew has while the satellites do not tell the place.

use super::*;
use crate::messages::Came;
use crate::system_messages::About;

const ALERTS: Act = Act::Softkey(12);

impl Trip {
    /// What the messages in the window are about, which is open.
    fn told(&self) -> Vec<About> {
        let window = self.deck.flight_display().unwrap().unit.shown().alerts();
        let messages = window.unwrap().messages.into_iter().flatten();
        let about = messages.map(|came| match came {
            Came::System(message) => message.about,
            other => panic!("{other:?}"),
        });
        about.collect()
    }

    /// Acknowledges what there is, and lets go of what has no cause any more.
    fn reads_all(&mut self) {
        let shown = self.deck.flight_display().unwrap().unit.shown();
        let calls = shown.softkeys[11].unwrap().label == "Message";
        let presses = if calls { 3 } else { 2 };
        for _ in 0..presses {
            self.work(ONE_STEP, Display::Flight, &[ALERTS]);
        }
    }
}

/// The receiver works and has no place, or it does not work. The place is reckoned either way.
///
/// [2: MAP-226] [2: ANN-172 failure] [2: MAP-242]
#[test]
fn while_the_place_is_reckoned_the_satellites_are_lost() {
    for receiver in [Receiver::Empty, Receiver::Broken] {
        let mut trip = Trip::new();
        trip.work(ONE_STEP, Display::Flight, &[ALERTS]);
        trip.go_for(5);
        assert_eq!(trip.told(), []);
        trip.lose(receiver);
        assert!(trip.deck.is_reckoning());
        trip.go_for(4);
        assert_eq!(trip.told(), [About::ReceiverFailed], "{receiver:?}");
        trip.reads_all();
        trip.go_for(300);
        assert!(trip.deck.is_reckoning());
        assert_eq!(trip.told(), [About::ReceiverFailed], "{receiver:?}");
        // It goes with its cause.
        trip.receiver = Receiver::Tells;
        trip.go_for(5);
        trip.reads_all();
        assert_eq!(trip.told(), [], "{receiver:?}");
    }
}

/// Near the airport of departure the place is not reckoned.
///
/// [2: MAP-242] [2: ANN-188 failure]
#[test]
fn where_the_place_is_not_reckoned_a_receiver_that_works_has_poor_coverage() {
    for (receiver, about) in [
        (Receiver::Empty, About::PoorCoverage),
        (Receiver::Broken, About::ReceiverFailed),
    ] {
        let mut trip = Trip::along(&[&two_points], 1, LatLon::new(0.4, 0.0));
        trip.work(ONE_STEP, Display::Flight, &[ALERTS]);
        trip.go_for(5);
        trip.lose(receiver);
        assert!(!trip.deck.is_reckoning());
        trip.go_for(4);
        assert_eq!(trip.told(), [about], "{receiver:?}");
    }
}

/// 31 miles before the destination the reckoning ends, and the receiver has no place yet.
///
/// [2: MAP-242 limit]
#[test]
fn once_the_reckoning_ends_the_coverage_of_a_receiver_that_works_is_poor() {
    use About::{PoorCoverage, ReceiverFailed};
    for (receiver, is_read, about) in [
        (Receiver::Empty, true, &[PoorCoverage][..]),
        (Receiver::Empty, false, &[ReceiverFailed, PoorCoverage]),
        (Receiver::Broken, true, &[ReceiverFailed]),
    ] {
        let mut trip = Trip::along(&[&two_points], 3, LatLon::new(3.4, 0.0));
        trip.work(ONE_STEP, Display::Flight, &[ALERTS]);
        trip.go_for(5);
        trip.lose(receiver);
        trip.go_for(4);
        if is_read {
            trip.reads_all();
        }
        assert_eq!(trip.told(), [ReceiverFailed]);
        let began = trip.now;
        while trip.deck.is_reckoning() {
            assert_eq!(trip.told(), [ReceiverFailed]);
            trip.go(SECOND);
            assert!(trip.now < began.after(SECOND * 600));
        }
        trip.go_for(4);
        assert_eq!(trip.told(), about, "{receiver:?}");
        trip.reads_all();
        let left = &about[about.len() - 1..];
        assert_eq!(trip.told(), left, "{receiver:?}");
    }
}
