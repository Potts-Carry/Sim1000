// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What the screens of this flight deck show.
//!
//! A unit of the deck works out what is on its screen, and here that becomes a picture. The same state
//! gives the same picture, whoever draws it: a face remembers nothing, so that the cockpit, a window and
//! a tablet show one page. Nothing here knows a simulator, a window, a file or a clock.

mod airport_words;
mod bar;
mod box_edge;
mod clock;
mod colours;
mod direct_to;
mod direction;
mod entry;
mod error;
mod flight_display;
mod hold_window;
mod map;
mod menu_options;
mod multi_function_display;
mod nearest_words;
mod place;
mod placed;
mod plan_list;
mod plan_window;
mod procedure_loading;
mod procedure_name;
mod procedures;
mod question;
mod radios;
mod screen;
mod scroll_bar;
#[cfg(test)]
mod seen;
mod signs;
mod softkeys;
mod standby;
mod start_page;
mod submenu;
mod waypoint_sign;

pub use error::FaceError;
pub use flight_display::FlightFace;
pub use multi_function_display::MultiFunctionFace;
pub use softkeys::softkey_at;
pub use standby::StandbyFace;
