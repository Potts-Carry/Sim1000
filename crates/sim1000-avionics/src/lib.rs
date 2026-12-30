// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! What this flight deck adds to the shared avionics core: installation values, words, softkeys,
//! page groups and the state of its displays.
//!
//! Pure logic. It knows no simulator, screen, file, network or clock, allocates nothing, and every
//! loop in it has a limit. Time comes in from the caller, so equal inputs give equal outputs.
#![no_std]

pub mod airspeed_ranges;
mod airspeed_trend;
pub mod alerts;
pub mod alerts_window;
mod altimeter;
pub mod altitude_entry;
mod approach_radio;
mod around;
pub mod arrival;
pub mod attitude_notice;
pub mod audio_panel;
pub mod autopilot;
pub mod backlight_menu;
pub mod bearings;
pub mod catalogue_page;
pub mod checklist_page;
pub mod checklists;
pub mod chimes;
pub mod controls;
pub mod crew_alerts;
pub mod crew_window;
pub mod data_bar;
pub mod dead_reckoning;
pub mod deck;
pub mod direct_to;
pub mod engine_strip;
pub mod facility;
pub mod faults;
pub mod flight_display;
pub mod flight_id;
pub mod flight_log;
pub mod flight_plan;
pub mod gauges;
pub mod glideslope;
pub mod gps_page;
mod instruments;
pub mod integrity;
pub mod key_window;
mod leaning;
pub mod leg_name;
pub mod load_frequency;
pub mod menu;
pub mod messages;
pub mod minimum_altitude;
pub mod multi_function_display;
pub mod multi_function_unit;
pub mod navigation_source;
pub mod navigation_status;
pub mod nearest;
pub mod nearest_page;
pub mod nearest_window;
pub mod pages;
pub mod plan_comment;
pub mod plan_list;
pub mod plan_view;
pub mod plan_work;
pub mod procedure_loading;
pub mod procedures;
pub mod radios;
mod reach;
mod reversion;
pub mod scales;
pub mod selected_altitude;
pub mod setup;
pub mod setup_page;
pub mod softkeys;
pub mod speed_references;
pub mod stored_plans;
mod strip;
pub mod submenu;
pub mod system_messages;
pub mod system_page;
pub mod temperature_compensation;
pub mod temperatures;
pub mod totalizer;
mod transition_alert;
pub mod transponder;
pub mod trip_page;
pub mod tuning;
pub mod turn_ahead;
pub mod unit;
pub mod unusual_attitude;
pub mod user_page;
pub mod user_points;
pub mod utility;
pub mod vertical_navigation;
pub mod voices;
pub mod waypoint;
pub mod waypoint_page;
pub mod wind_box;
