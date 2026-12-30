// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The panel without power, and one that has failed.

use super::*;

/// What stands between a panel and its work: no power, or a failure.
const BREAKS: [(Option<f64>, Option<FaultKind>); 2] =
    [(Some(8.9), None), (Some(28.0), Some(FaultKind::Hardware))];

impl Cockpit {
    fn stand(&mut self, (volts, fault): (Option<f64>, Option<FaultKind>)) {
        (self.panel, self.fault) = (volts, fault);
        self.go(&[]);
    }
}

/// [2: CNS-211 limit]
#[test]
fn it_works_from_nine_volts_on_and_when_nobody_tells_its_supply() {
    for mut cockpit in Cockpit::each() {
        for (volts, works) in [
            (Some(9.0), true),
            (Some(8.9), false),
            (None, true),
            (Some(0.0), false),
            // No bus of the aircraft has that much, so nothing is known of it.
            (Some(41.0), true),
            (Some(28.0), true),
        ] {
            cockpit.stand((volts, None));
            assert_eq!(cockpit.panel().works(), works, "{volts:?}");
            assert_eq!(cockpit.lit().is_empty(), !works, "{volts:?}");
        }
        // A fault that leaves it at work.
        cockpit.stand((None, Some(FaultKind::ConfigurationError)));
        assert_eq!(cockpit.lit(), AT_FIRST);
    }
}

/// [2: CNS-211 failure]
#[test]
fn a_panel_that_does_not_work_is_dark_and_leaves_the_pilot_on_the_first_radio() {
    for broken in BREAKS {
        for mut cockpit in Cockpit::each() {
            cockpit.press(Key::Talk(SECOND));
            cockpit.press(Key::Sensitivity);
            cockpit.go(&[
                Hand::Press(Key::Speaker),
                Hand::Large(2),
                Hand::Talk(Seat::Copilot),
            ]);
            assert!(cockpit.panel().transmits(SECOND));
            cockpit.stand(broken);
            let is_dark = |cockpit: &Cockpit| {
                let lamps = cockpit.panel().lamps(1.0);
                assert_eq!(lamps.lit().count(), 0);
                assert_eq!(
                    (cockpit.panel().level(), cockpit.panel().segments()),
                    (None, 0)
                );
                assert_eq!(cockpit.lit(), []);
                assert!(!cockpit.panel().is_sensitive());
            };
            is_dark(&cockpit);
            assert_eq!(cockpit.panel().talks_on(), [true, false]);
            // The key of the copilot is on no radio, that of the pilot on the first.
            let transmits =
                |cockpit: &Cockpit| [FIRST, SECOND].map(|which| cockpit.panel().transmits(which));
            assert_eq!(transmits(&cockpit), [false, false]);
            cockpit.go(&[Hand::Talk(Seat::Pilot)]);
            assert_eq!(transmits(&cockpit), [true, false]);
            cockpit.wait(Duration::from_secs(35));
            assert_eq!(transmits(&cockpit), [false, false]);
            assert!(cockpit.panel().is_held_to_talk(FIRST));
            cockpit.go(&[Hand::Hush(Seat::Pilot), Hand::Hush(Seat::Copilot)]);
            // Its keys do nothing, and what was held is not held for long.
            for key in [
                Key::Talk(FIRST),
                Key::Marker,
                Key::HearNav(FIRST),
                Key::Speaker,
            ] {
                cockpit.press(key);
            }
            cockpit.go(&[Hand::Push, Hand::Large(1), Hand::Small(1)]);
            cockpit.wait(HELD);
            is_dark(&cockpit);
            // What the crew had chosen comes back.
            cockpit.stand((None, None));
            let mut lit = AT_FIRST.to_vec();
            lit.retain(|lamp| ![Lamp::Talk(FIRST), Lamp::HearCom(FIRST)].contains(lamp));
            lit.extend([Lamp::Talk(SECOND), Lamp::HearCom(SECOND), Lamp::Sensitivity]);
            let now = cockpit.lit();
            assert_eq!(now.len(), lit.len(), "{now:?}");
            assert!(lit.iter().all(|lamp| now.contains(lamp)), "{now:?}");
            assert_eq!(cockpit.panel().talks_on(), [false, true]);
            assert_eq!(cockpit.panel().level(), Some(50));
        }
    }
}

/// [2: CNS-182] [2: CNS-211]
#[test]
fn a_loss_of_power_ends_what_was_going_on_and_clears_the_recorder() {
    for broken in BREAKS {
        for mut cockpit in Cockpit::each() {
            cockpit.com(FIRST).receiving = Reading::told(true);
            cockpit.wait(Duration::from_secs(5));
            cockpit.com(FIRST).receiving = Reading::told(false);
            cockpit.go(&[]);
            assert_eq!(cockpit.panel().recorder().blocks().count(), 1);
            cockpit.press(Key::Speaker);
            cockpit.press(Key::Intercom(PILOT));
            cockpit.press(Key::Intercom(PASSENGERS));
            cockpit.hold(Key::Speaker, HELD);
            cockpit.go(&[
                Hand::Small(4),
                Hand::Push,
                Hand::Press(Key::Intercom(COPILOT)),
            ]);
            cockpit.press(Key::Play);
            assert_eq!(cockpit.light(Lamp::Play), WHITE);
            assert_eq!(cockpit.light(Lamp::Address), WHITE);
            cockpit.go(&[Hand::Push]);
            cockpit.stand(broken);
            assert_eq!(cockpit.panel().recorder().blocks().count(), 0);
            cockpit.stand((None, None));
            // The speaker and the intercom are on, and nobody talks to the passengers any more.
            assert_eq!(cockpit.lit(), AT_FIRST);
            assert_eq!(cockpit.panel().recorder().blocks().count(), 0);
            // The volume is the one that was set, and so is who hears the telephone.
            assert_eq!(cockpit.panel().level(), Some(70));
            cockpit.go(&[Hand::Push]);
            assert_eq!(cockpit.light(Lamp::Intercom(COPILOT)), None);
            assert_eq!(cockpit.light(Lamp::Intercom(PASSENGERS)), BLUE);
        }
    }
}

/// A key whose release the dark panel does not hear would give each pilot a radio with the next one.
#[test]
fn a_microphone_key_that_was_held_when_the_power_went_is_not_held_afterwards() {
    for broken in BREAKS {
        for mut cockpit in Cockpit::each() {
            for (is_lost, talks_on) in [(false, [true, true]), (true, [false, true])] {
                cockpit.go(&[Hand::Press(Key::Talk(FIRST))]);
                if is_lost {
                    cockpit.stand(broken);
                    cockpit.go(&[Hand::Release(Key::Talk(FIRST))]);
                    cockpit.stand((None, None));
                }
                cockpit.press(Key::Talk(SECOND));
                assert_eq!(cockpit.panel().talks_on(), talks_on, "{broken:?}");
                cockpit.go(&[Hand::Release(Key::Talk(FIRST))]);
            }
        }
    }
}

/// While the panel is dark the simulator may choose another radio on its own. The crew sees it when the panel is back.
#[test]
fn what_the_simulator_chose_while_it_was_dark_is_heard_afterwards() {
    let mut cockpit = Cockpit::new();
    let say = |cockpit: &mut Cockpit, is_second: bool| {
        cockpit.com(FIRST).selected_to_transmit = Reading::told(!is_second);
        cockpit.com(SECOND).selected_to_transmit = Reading::told(is_second);
        cockpit.go(&[]);
    };
    say(&mut cockpit, false);
    cockpit.stand(BREAKS[0]);
    say(&mut cockpit, true);
    assert_eq!(cockpit.panel().talks_on(), [true, false]);
    cockpit.stand((None, None));
    assert_eq!(cockpit.panel().talks_on(), [false, true]);
    // What it chose and took back meanwhile is no news, and the crew has what it chose here.
    say(&mut cockpit, false);
    cockpit.press(Key::Talk(SECOND));
    cockpit.stand(BREAKS[0]);
    say(&mut cockpit, true);
    say(&mut cockpit, false);
    cockpit.stand((None, None));
    assert_eq!(cockpit.panel().talks_on(), [false, true]);
}
