// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use sim1000_avionics::flight_display::{FlightDisplay, Window};
use sim1000_avionics::menu::MenuOption;
use sim1000_avionics::speed_references::{Field, ReferencesWindow};

use super::*;
use crate::colours::{BLACK, CYAN};
use crate::seen::{areas, instrument, texts};

/// [2: PFD-030 normal] [2: PFD-258]
#[test]
fn the_menu_stands_in_the_place_of_the_window_with_its_options() {
    let labels = ["First", "Second", "Third"];
    for chosen in 0..labels.len() {
        let options = labels.map(|label| MenuOption {
            label,
            is_available: true,
        });
        let menu = Menu::new(options, Some(chosen));
        let display = FlightDisplay {
            window: Some(Window::References(ReferencesWindow {
                field: Field::Knots(0),
                entry: None,
                menu: Some(menu),
            })),
            ..FlightDisplay::default()
        };
        let seen = instrument(&display, 12);
        let heights = [604.0, 634.5, 665.0];
        let mut white = vec![("Options".to_owned(), [768.0, 579.5])];
        for (line, label) in labels.iter().enumerate() {
            let at = ((*label).to_owned(), [753.0, heights[line]]);
            if line == chosen {
                assert_eq!(texts(&seen, BLACK), [at]);
            } else {
                white.push(at);
            }
        }
        assert_eq!(texts(&seen, WHITE), white);
        let title = [("Page Menu".to_owned(), [875.0, 551.0])];
        assert_eq!(texts(&seen, LABEL), title);
        let grounds = areas(&seen, CYAN);
        let [ground] = &grounds[..] else {
            panic!("{grounds:?}");
        };
        let y = heights[chosen];
        assert!(ground.contains(&[748.0, y - 10.0]) && ground.contains(&[987.0, y + 10.0]));
    }
}
