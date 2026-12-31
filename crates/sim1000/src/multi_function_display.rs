// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The multi-function display.
//!
//! Not here yet: the contents of most pages, where the screen is dark.

pub(crate) mod catalogue_page;
mod checklist_page;
mod direct_to;
pub(crate) mod engine_strip;
mod flight_plan;
mod gps_page;
mod hold_window;
pub(crate) mod load_window;
mod loading_page;
mod map_settings;
pub(crate) mod menu;
mod named_box;
mod nearest_page;
mod procedures;
mod setup_page;
mod system_page;
mod title;
mod trip_page;
pub(crate) mod user_page;
mod utility;
mod versions_page;
mod waypoint_page;
mod waypoint_window;
mod window;

use avionics_weather::Weather;
use sim_glass::{Canvas, CanvasBuffers, Faces, LayerId, Rect, UnitFrame};
use sim1000_avionics::dead_reckoning::Placed;
use sim1000_avionics::deck::start_page::StartPage;
use sim1000_avionics::key_window::KeyWindow;
use sim1000_avionics::map::Layers;
use sim1000_avionics::multi_function_display::MultiFunctionDisplay;
use sim1000_avionics::navigation_status::Ahead;
use sim1000_avionics::plan_work::{PlanFault, PlanWindow};
use sim1000_avionics::procedure_loading::LoadingPage;
use sim1000_avionics::setup::{North, Units};
use sim1000_avionics::setup_page::SetupPage;
use sim1000_avionics::system_page::Page;
use sim1000_avionics::waypoint::Duplicates;

use crate::FaceError;
use crate::map;
use crate::question;
use crate::screen::{edges, frame, ground, instrument};
use crate::start_page;

/// Draws the multi-function display. What it holds is the memory it draws in; what it draws comes from
/// the state alone.
#[derive(Debug, Clone)]
pub struct MultiFunctionFace {
    buffers: CanvasBuffers,
    host_maps: bool,
}

impl MultiFunctionFace {
    /// A face that is ready to draw. It fails when the letters in the build cannot be read.
    pub fn new() -> Result<Self, FaceError> {
        Ok(Self {
            buffers: CanvasBuffers::new(Faces::load()?),
            host_maps: false,
        })
    }

    /// Tells the face whether the host renders smooth topographic map tiles underneath maps.
    pub fn set_host_maps(&mut self, ready: bool) {
        self.host_maps = ready;
    }

    /// The picture of what it says when it gets its power.
    pub fn start(&mut self, page: &StartPage) -> Result<UnitFrame, FaceError> {
        let scene = instrument(&mut self.buffers, start_page::FIELD, |canvas| {
            start_page::draw(canvas, page);
            Ok(())
        })?;
        Ok(frame(None, [scene], page.intensity))
    }

    /// The picture of `shown`, as [`FlightFace::frame`](crate::FlightFace::frame) gives that of the
    /// flight display.
    pub fn frame(
        &mut self,
        shown: &MultiFunctionDisplay,
        layers: &Layers,
    ) -> Result<UnitFrame, FaceError> {
        self.frame_with_weather(shown, layers, None)
    }

    /// The picture of `shown` with optional FIS-B data-link `weather` overlays.
    pub fn frame_with_weather(
        &mut self,
        shown: &MultiFunctionDisplay,
        layers: &Layers,
        weather: Option<&Weather>,
    ) -> Result<UnitFrame, FaceError> {
        let buffers = &mut self.buffers;
        let map = shown
            .map
            .as_ref()
            .map(|map| (map::Field::of(map.room), map));
        let view = map.and_then(|(field, map)| field.ground(map));
        let ground = ground(buffers, view.as_ref())?;
        let title = instrument(buffers, title::FIELD, |canvas| {
            title::draw(canvas, shown);
            Ok(())
        })?;
        let engine = instrument(buffers, engine_strip::FIELD, |canvas| {
            engine_strip::draw(canvas, &shown.engine)
        })?;
        let [navigation, talking, softkeys] = edges(
            buffers,
            &shown.navigation_radios,
            &shown.com_radios,
            &shown.softkeys,
        )?;
        let edges = [ground, title, navigation, talking, softkeys, engine];
        let over = match &shown.key {
            Some(KeyWindow::Loading(page)) => {
                let over = if page.is_viewed {
                    windows(buffers, shown, layers)?
                } else {
                    Vec::new()
                };
                [loading(buffers, page, shown.units.north)?, over]
            }
            _ => [
                page(buffers, shown, layers)?,
                windows(buffers, shown, layers)?,
            ],
        };
        let over = over.into_iter().flatten();
        let on_map = match map {
            Some((field, map)) => {
                field.scenes_with_weather(buffers, map, layers, weather, self.host_maps)?
            }
            None => Vec::new(),
        };
        let scenes = edges.into_iter().chain(on_map).chain(over);
        Ok(frame(view, scenes, shown.intensity))
    }
}

/// Draws one more scene in its field.
fn add(
    scenes: &mut Vec<Vec<u8>>,
    buffers: &mut CanvasBuffers,
    field: Rect,
    draw: impl FnOnce(&mut Canvas<'_>),
) -> Result<(), FaceError> {
    let scene = instrument(buffers, field, |canvas| {
        draw(canvas);
        Ok(())
    })?;
    scenes.push(scene);
    Ok(())
}

/// What stands on the page that is open. Of these there is one at a time.
fn page(
    buffers: &mut CanvasBuffers,
    shown: &MultiFunctionDisplay,
    layers: &Layers,
) -> Result<Vec<Vec<u8>>, FaceError> {
    let (mut scenes, units) = (Vec::new(), shown.units);
    if let Some(page) = &shown.utility {
        add(&mut scenes, buffers, utility::FIELD, |canvas| {
            utility::draw(canvas, page)
        })?;
    }
    if let Some(plan) = &shown.plan {
        let around = &shown.around_plan;
        let (columns, way_down) = (around.columns.as_ref(), around.way_down.as_ref());
        add(
            &mut scenes,
            buffers,
            flight_plan::field(columns),
            |canvas| match &shown.stored {
                Some(stored) => flight_plan::draw_stored(canvas, stored, plan, units),
                None => flight_plan::draw(canvas, plan, columns, way_down, units),
            },
        )?;
    }
    if let Some(page) = &shown.catalogue {
        add(&mut scenes, buffers, catalogue_page::FIELD, |canvas| {
            catalogue_page::draw(canvas, page);
        })?;
    }
    if let Some(page) = &shown.checklist {
        add(&mut scenes, buffers, checklist_page::FIELD, |canvas| {
            checklist_page::draw(canvas, page);
        })?;
    }
    if let Some(page) = &shown.user {
        add(&mut scenes, buffers, user_page::FIELD, |canvas| {
            user_page::draw(canvas, page, units)
        })?;
    }
    if let Some(page) = &shown.waypoint {
        add(&mut scenes, buffers, waypoint_page::FIELD, |canvas| {
            waypoint_page::draw(canvas, page, units);
        })?;
    }
    if let Some(page) = &shown.setup {
        add(&mut scenes, buffers, setup_page::FIELD, |canvas| {
            setup_page::draw(canvas, page);
        })?;
    }
    if let Some(page) = &shown.nearest {
        add(&mut scenes, buffers, nearest_page::FIELD, |canvas| {
            nearest_page::draw(canvas, page, units);
        })?;
    }
    if let Some(page) = &shown.system {
        let field = utility::FIELD;
        add(&mut scenes, buffers, field, |canvas| match page {
            Page::System(page) => system_page::draw(canvas, page, shown.has_checklists),
            Page::Versions(page) => versions_page::draw(canvas, page),
        })?;
    }
    if let Some(page) = &shown.receivers {
        add(&mut scenes, buffers, gps_page::FIELD, |canvas| {
            gps_page::draw(canvas, page);
        })?;
    }
    if let Some(page) = &shown.trip {
        add(&mut scenes, buffers, trip_page::FIELD, |canvas| {
            trip_page::draw(canvas, page, units, layers);
        })?;
    }
    Ok(scenes)
}

/// The page on which a procedure is chosen, which hides the one that is open, and its menu.
fn loading(
    buffers: &mut CanvasBuffers,
    page: &LoadingPage,
    north: North,
) -> Result<Vec<Vec<u8>>, FaceError> {
    let mut scenes = Vec::new();
    add(&mut scenes, buffers, loading_page::field(page), |canvas| {
        loading_page::draw(canvas, page, north);
    })?;
    if let Some(open) = &page.menu() {
        add(&mut scenes, buffers, menu::field(open), |canvas| {
            menu::draw(canvas, open);
        })?;
    }
    Ok(scenes)
}

/// The windows over the page, the upper ones behind the others.
fn windows(
    buffers: &mut CanvasBuffers,
    shown: &MultiFunctionDisplay,
    layers: &Layers,
) -> Result<Vec<Vec<u8>>, FaceError> {
    let (mut scenes, units) = (Vec::new(), shown.units);
    let ownship = shown.map.as_ref().and_then(|map| map.at.either());
    let of_page = shown.waypoint.as_ref();
    if let Some((all, way)) = duplicates(shown) {
        add(&mut scenes, buffers, waypoint_window::ALIKE, |canvas| {
            canvas.layer(LayerId::Annunciation);
            waypoint_window::alike(canvas, all, way, units);
        })?;
    }
    if of_page.is_some_and(|page| page.is_unreadable) {
        let told = PlanWindow::Fault(PlanFault::DatabaseUnreadable);
        add(
            &mut scenes,
            buffers,
            waypoint_window::field(&told),
            |canvas| waypoint_window::draw(canvas, &told, units, layers, ownship),
        )?;
    }
    let of_user = user_notice(shown).map(|notice| (user_page::ASKED, notice));
    let of_plans = catalogue_page::notice(shown).map(|notice| (waypoint_window::ASKED, notice));
    for (field, (words, answers)) in of_user.into_iter().chain(of_plans) {
        let words = words.each_ref().map(String::as_str);
        add(&mut scenes, buffers, field, |canvas| {
            question::draw(canvas, field, words, answers);
        })?;
    }
    over_setup(&mut scenes, buffers, shown.setup.as_ref())?;
    if let Some(settings) = &shown.map_settings {
        add(&mut scenes, buffers, map_settings::FIELD, |canvas| {
            map_settings::draw(canvas, settings);
        })?;
    }
    let of_checklist = shown.checklist.as_ref();
    if let Some(choice) = of_checklist.and_then(|page| page.choice.as_ref()) {
        let field = checklist_page::choice_field(choice);
        add(&mut scenes, buffers, field, |canvas| {
            checklist_page::draw_choice(canvas, choice);
        })?;
    }
    if let Some(window) = &shown.load {
        add(&mut scenes, buffers, load_window::FIELD, |canvas| {
            load_window::draw(canvas, window);
        })?;
    }
    let of_plan = shown.plan.as_ref().and_then(|plan| plan.window.as_ref());
    let of_user = || shown.user.as_ref()?.window.as_ref();
    if let Some(window) = of_plan.or_else(of_user) {
        add(
            &mut scenes,
            buffers,
            waypoint_window::field(window),
            |canvas| {
                waypoint_window::draw(canvas, window, units, layers, ownship);
            },
        )?;
    }
    if let Some(key) = &shown.key {
        by_key(&mut scenes, buffers, key, units, layers, ownship)?;
    }
    if let Some(names) = &shown.window {
        add(&mut scenes, buffers, window::field(names), |canvas| {
            window::draw(canvas, names, shown);
        })?;
    }
    if let Some(open) = &shown.menu {
        add(&mut scenes, buffers, menu::field(open), |canvas| {
            menu::draw(canvas, open)
        })?;
    }
    Ok(scenes)
}

/// The window that a key of its own opens. The page on which a procedure is chosen is none.
fn by_key(
    scenes: &mut Vec<Vec<u8>>,
    buffers: &mut CanvasBuffers,
    key: &KeyWindow,
    units: Units,
    layers: &Layers,
    ownship: Option<avionics_base::earth::LatLon>,
) -> Result<(), FaceError> {
    match key {
        KeyWindow::Direct(window) => add(scenes, buffers, direct_to::field(window), |canvas| {
            direct_to::draw(canvas, window, units, layers, ownship);
        }),
        KeyWindow::Hold(window) => add(scenes, buffers, hold_window::field(window), |canvas| {
            hold_window::draw(canvas, window, units);
        }),
        KeyWindow::Procedures(window) => {
            add(scenes, buffers, procedures::field(window), |canvas| {
                procedures::draw(canvas, window);
            })
        }
        KeyWindow::Loading(_) => Ok(()),
    }
}

/// The waypoints among which the crew has to choose, and the way to the highlighted one.
fn duplicates(shown: &MultiFunctionDisplay) -> Option<(&Duplicates, Placed<Ahead>)> {
    let of_page = shown.waypoint.as_ref();
    let of_page = of_page.and_then(|page| Some((page.duplicates.as_ref()?, page.way)));
    let of_trip = shown.trip.as_ref();
    let of_trip = of_trip.and_then(|page| Some((page.duplicates.as_ref()?, page.way)));
    let foreseen = shown.receivers.as_ref();
    let foreseen = foreseen.and_then(|page| page.prediction.as_ref());
    let foreseen = foreseen.and_then(|of| Some((of.duplicates.as_ref()?, of.way)));
    of_page.or(of_trip).or(foreseen)
}

/// What stands over the pages of the settings.
fn over_setup(
    scenes: &mut Vec<Vec<u8>>,
    buffers: &mut CanvasBuffers,
    setup: Option<&SetupPage>,
) -> Result<(), FaceError> {
    let window = setup.and_then(|page| Some((page, setup_page::window_field(page)?)));
    if let Some((page, field)) = window {
        add(scenes, buffers, field, |canvas| {
            setup_page::draw_window(canvas, page);
        })?;
    }
    if let Some((page, field)) =
        setup.and_then(|page| Some((page, setup_page::transfer_field(page)?)))
    {
        add(scenes, buffers, field, |canvas| {
            setup_page::draw_transfer(canvas, page);
        })?;
    }
    if let Some((page, field)) = setup.and_then(|page| Some((page, setup_page::list_field(page)?)))
    {
        add(scenes, buffers, field, |canvas| {
            setup_page::draw_list(canvas, page);
        })?;
    }
    if let Some((page, field)) =
        setup.and_then(|page| Some((page, setup_page::transfer_notice_field(page)?)))
    {
        add(scenes, buffers, field, |canvas| {
            setup_page::draw_transfer_notice(canvas, page);
        })?;
    }
    if let Some((page, is_yes)) = setup.and_then(|page| Some((page, page.restores?))) {
        add(scenes, buffers, setup_page::ASKED, |canvas| {
            let answers = Some(question::two(&["OK", "Cancel"], is_yes));
            question::draw(canvas, setup_page::ASKED, setup_page::words(page), answers);
        })?;
    }
    Ok(())
}

fn user_notice(shown: &MultiFunctionDisplay) -> Option<([String; 2], Option<question::Answers>)> {
    let page = shown.user.as_ref()?;
    if let Some((question, is_yes)) = page.question {
        return Some((
            user_page::words(&question),
            Some(question::two(&["Yes", "No"], is_yes)),
        ));
    }
    if let Some((storage, is_dark)) = page.setup {
        let answers = user_page::storage(storage, is_dark);
        return Some((user_page::SETUP.map(String::from), Some(answers)));
    }
    page.fault
        .map(|fault| (user_page::fault_words(fault).map(String::from), None))
}

#[cfg(test)]
mod tests;
