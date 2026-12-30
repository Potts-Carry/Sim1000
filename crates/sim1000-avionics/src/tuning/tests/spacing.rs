// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The channels between those of 25 kHz, which the crew chooses on the page for the setup.

use super::*;
use crate::setup::{ChannelSpacing, Setup};
use crate::setup_page::Field;

impl Flight {
    fn set_channels(&mut self, channels: ChannelSpacing) {
        self.deck.take_setup(Setup {
            channels,
            ..*self.deck.setup()
        });
    }

    /// Does this on the display with the page, where the softkeys are then.
    fn on_the_page(&mut self, acts: &[Act]) -> usize {
        let hands = acts.iter().map(|act| deck::Hand {
            on: RIGHT,
            act: *act,
        });
        let hands: Vec<_> = hands.collect();
        self.step(&hands);
        let unit = self.deck.multi_function_display().unwrap().unit;
        unit.shown().softkeys.iter().flatten().count()
    }
}

/// [2: CNS-058] [2: CNS-071]
#[test]
fn a_radio_to_talk_with_has_three_channels_more_in_each_of_25_khz() {
    for (channels, clicks, standby) in [
        (ChannelSpacing::Wide, 1, 121_825),
        (ChannelSpacing::Narrow, 1, 121_805),
        (ChannelSpacing::Narrow, 2, 121_810),
        (ChannelSpacing::Narrow, 3, 121_815),
        (ChannelSpacing::Narrow, 4, 121_825),
        (ChannelSpacing::Narrow, -1, 121_790),
    ] {
        let mut flight = Flight::new();
        flight.set_channels(channels);
        let asks = flight.work(LEFT, &[Hand::Small(Kind::Com, clicks)]);
        let expected = [(UnitKind::Com, 1, [None, Some(standby)])];
        assert_eq!(asks, expected, "{channels:?} {clicks}");
        // Those to navigate by keep theirs.
        let asks = flight.work(LEFT, &[Hand::Small(Kind::Nav, 1)]);
        assert_eq!(asks, [(UnitKind::Nav, 1, [None, Some(110_550)])]);
    }
}

/// [2: CNS-058] [2: CNS-071]
#[test]
fn a_megahertz_has_forty_channels_or_a_hundred_and_sixty() {
    for (channels, there_are) in [(ChannelSpacing::Wide, 40), (ChannelSpacing::Narrow, 160)] {
        let mut flight = Flight::new();
        flight.set_channels(channels);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..there_are {
            let asks = flight.work(LEFT, &[Hand::Small(Kind::Com, 1)]);
            flight.obey(&asks);
            let [(_, _, [_, Some(standby)])] = asks[..] else {
                panic!("one is asked for");
            };
            seen.insert(standby);
        }
        // Once round, in nineteen megahertz: 760 and 3040.
        assert_eq!(seen.len(), there_are);
        assert_eq!(flight.radios[0].2[1], 121_800);
    }
}

/// A frequency between the wide channels stays until the crew turns the knob.
///
/// [2: CNS-071] [2: SYS-479]
#[test]
fn a_channel_that_there_is_no_more_stays_until_it_is_tuned() {
    let mut flight = Flight::new();
    flight.radios[0].2[1] = 121_805;
    assert_eq!(flight.work(LEFT, &[]), []);
    let asks = flight.work(LEFT, &[Hand::Small(Kind::Com, 1)]);
    assert_eq!(asks, [(UnitKind::Com, 1, [None, Some(121_825)])]);
}

/// [2: CNS-072]
#[test]
fn no_softkey_has_a_label_while_the_cursor_is_at_the_channels() {
    let mut flight = Flight::new();
    let open = [Act::LargeFms(3), Act::SmallFms(3), Act::PushFms];
    assert!(flight.on_the_page(&open) > 0);
    let field = |flight: &Flight| {
        let unit = flight.deck.multi_function_display().unwrap().unit;
        unit.shown().setup.unwrap().cursor.map(|at| at.field)
    };
    let mut clicks = 0;
    while field(&flight) != Some(Field::Channels) {
        assert!(flight.on_the_page(&[Act::LargeFms(1)]) > 0 || clicks < 60);
        clicks += 1;
        assert!(clicks < 60, "no such field");
    }
    assert_eq!(flight.on_the_page(&[]), 0);
    // Nor does one do anything: the seventh would go to the other page.
    assert_eq!(flight.on_the_page(&[Act::Softkey(7)]), 0);
    assert_eq!(field(&flight), Some(Field::Channels));
    assert_eq!(flight.on_the_page(&[Act::SmallFms(1)]), 0);
    assert_eq!(flight.deck.setup().channels, ChannelSpacing::Wide);
    flight.on_the_page(&[Act::Enter]);
    assert_eq!(flight.deck.setup().channels, ChannelSpacing::Narrow);
    // Without the cursor they are there again.
    assert!(flight.on_the_page(&[Act::PushFms]) > 0);
}

/// Opening procedures while the cursor is at the channels shows the procedure page's own softkeys.
///
/// [2: CNS-072]
#[test]
fn procedures_opened_from_the_channels_show_their_softkeys() {
    let mut flight = Flight::new();
    flight.on_the_page(&[Act::LargeFms(3), Act::SmallFms(3), Act::PushFms]);
    let field = |flight: &Flight| {
        let unit = flight.deck.multi_function_display().unwrap().unit;
        unit.shown().setup.unwrap().cursor.map(|at| at.field)
    };
    let mut clicks = 0;
    while field(&flight) != Some(Field::Channels) {
        flight.on_the_page(&[Act::LargeFms(1)]);
        clicks += 1;
        assert!(clicks < 60, "no such field");
    }
    assert_eq!(flight.on_the_page(&[]), 0);
    flight.on_the_page(&[Act::Procedures, Act::Enter]);
    let unit = flight.deck.multi_function_display().unwrap().unit;
    let labels: Vec<_> = unit
        .shown()
        .softkeys
        .iter()
        .flatten()
        .map(|key| key.label)
        .collect();
    assert!(labels.contains(&"DP"), "{labels:?}");
    assert!(labels.contains(&"STAR"), "{labels:?}");
    assert!(labels.contains(&"APR"), "{labels:?}");
    assert!(labels.contains(&"Go Back"), "{labels:?}");
}
