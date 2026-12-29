// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The displays, each in a window of its own, as for a second screen.
//!
//! A window shows the same picture as the cockpit. A softkey is pressed by its label, with the mouse, with a
//! finger, or with the keys F1 to F12. The arrows up and down turn the altimeter knob, those to the left and
//! the right the large ring of the knob for the pages, and page up and down its small ring. Home pushes this
//! knob. Enter, Backspace and M are the keys ENT, CLR and MENU.

mod fills;
mod keeper;
mod keys;
mod screens;
mod stage;

use std::time::{Duration, Instant};

use sim_glass::{Point, pt};
use sim_render::RenderError;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::OWN_SIZE;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::monitor::MonitorHandle;
use winit::window::WindowId;

use self::keeper::{Keeper, lone};
use self::keys::{ends, moved};
pub use self::screens::Wish;
use self::screens::{Look, SETTLES, Screen, Watch};
use self::stage::Stage;
use crate::pane::Pane;

/// How often the window looks for something new.
const LOOK: Duration = Duration::from_millis(16);

/// So often windows may fail before the program gives up, while no other one draws a picture. Basis: assumed.
const FAILURES: u32 = 30;

/// Why there is no window.
#[derive(Debug, thiserror::Error)]
pub enum WindowError {
    /// The system runs no windows for this program.
    #[error("the system runs no windows")]
    System(#[from] winit::error::EventLoopError),
    /// The system gives no window.
    #[error("the system gives no window")]
    Window(#[from] winit::error::OsError),
    /// The graphics card cannot draw in it.
    #[error("nothing can be drawn in the window")]
    Draw(#[source] Box<RenderError>),
}

impl From<RenderError> for WindowError {
    fn from(error: RenderError) -> Self {
        Self::Draw(Box::new(error))
    }
}

/// Shows what comes to `pane` for these displays until all `windows` or the pane are closed. It has to be
/// called on the thread that the program began with. With a wish in `fills` each display fills a screen, and the key
/// Escape closes them all.
pub fn show_blocking(
    pane: &Pane,
    windows: &[Display],
    fills: Option<Wish>,
) -> Result<(), WindowError> {
    let mut app = App {
        pane,
        open: windows.to_vec(),
        fills: fills.map(Keeper::new),
        watch: Watch::default(),
        stages: Vec::new(),
        failed: Vec::new(),
        again: Instant::now(),
        failures_left: 0,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    pane.close();
    app.failure.map_or(Ok(()), Err)
}

struct App<'a> {
    pane: &'a Pane,
    /// The displays whose windows the user has not closed.
    open: Vec<Display>,
    /// The screens that the displays fill, if they do.
    fills: Option<Keeper<MonitorHandle>>,
    /// Whether the displays are still on the screens that they were given.
    watch: Watch,
    stages: Vec<Stage>,
    /// The displays whose window has failed, and when to try again.
    failed: Vec<Display>,
    again: Instant,
    /// So often it may fail from now on. Before the first picture was drawn it may not at all: whatever is wrong then
    /// stays wrong.
    failures_left: u32,
    failure: Option<WindowError>,
}

impl App<'_> {
    fn stop(&mut self, event_loop: &ActiveEventLoop, why: WindowError) {
        self.failure = Some(why);
        event_loop.exit();
    }

    /// The window of a display could not be made or drawn in. The system may only be busy with its screens, and the
    /// flight and the other display go on.
    fn fail(&mut self, event_loop: &ActiveEventLoop, which: Display, why: WindowError) {
        let Some(left) = self.failures_left.checked_sub(1) else {
            return self.stop(event_loop, why);
        };
        self.failures_left = left;
        self.again = Instant::now() + SETTLES;
        if !self.failed.contains(&which) {
            tracing::warn!(
                error = &why as &dyn std::error::Error,
                ?which,
                "a display has no window; it is tried again"
            );
            self.failed.push(which);
        }
    }

    /// The window of `stage` has failed. A key that is held on it is let go: nobody will tell when that happens.
    fn lose(&mut self, event_loop: &ActiveEventLoop, mut stage: Stage, why: WindowError) {
        self.work(stage.which, stage.let_go());
        self.fail(event_loop, stage.which, why);
    }

    /// Makes the windows that are missing.
    fn make(&mut self, event_loop: &ActiveEventLoop) {
        let open = self.open.clone();
        let screens = self.screens(event_loop, &open);
        for (which, screen) in open.into_iter().zip(screens) {
            if self.stages.iter().any(|stage| stage.which == which) {
                continue;
            }
            match Stage::new(event_loop, which, screen) {
                Ok(stage) => {
                    self.stages.push(stage);
                    self.pane.show_again(which);
                }
                Err(error) => self.fail(event_loop, which, error),
            }
        }
    }

    /// Makes the windows anew when a screen has come, gone or changed: the system puts the windows of a screen that is
    /// gone on another one, over what is there. Tries those again that have failed.
    fn follow_the_screens(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let stages = &self.stages;
        let look = || Look {
            all: Screen::all(event_loop)
                .into_iter()
                .map(|(_, screen)| screen)
                .collect(),
            are_at_home: stages.iter().all(Stage::is_at_home),
        };
        let is_over = self.fills.is_some() && self.watch.is_over(now, look);
        if is_over {
            tracing::info!("the displays get their screens anew");
            for mut stage in std::mem::take(&mut self.stages) {
                self.work(stage.which, stage.let_go());
            }
        }
        if is_over || (self.stages.len() < self.open.len() && now >= self.again) {
            self.make(event_loop);
        }
    }

    /// The screen that each of these displays fills, or none.
    fn screens(
        &mut self,
        event_loop: &ActiveEventLoop,
        displays: &[Display],
    ) -> Vec<Option<MonitorHandle>> {
        let windows = vec![None; displays.len()];
        let Some(keeper) = &mut self.fills else {
            return windows;
        };
        let all = Screen::all(event_loop);
        // A window that is there keeps its screen, and what has changed for it is still to be noticed.
        if self.stages.is_empty() {
            self.watch
                .given(all.iter().map(|(_, screen)| *screen).collect());
        }
        for (number, (_, screen)) in (1_u32..).zip(&all) {
            let Screen { at, size, is_main } = screen;
            tracing::info!(number, ?at, ?size, is_main, "a screen of this computer");
        }
        let places = keeper.give(&all, displays);
        for number in keeper.not_found() {
            tracing::warn!(number, "there is no screen with this number");
        }
        let given = places.as_deref().unwrap_or_default();
        let filled = displays.iter().zip(given);
        let filled = filled.filter_map(|(which, place)| Some((*which, all.get(*place)?.1)));
        self.pane.tell_lone(lone(filled));
        let Some(places) = places else {
            tracing::warn!("there are too few screens, so the displays are in windows");
            return windows;
        };
        let screens = places.into_iter();
        screens
            .map(|place| all.get(place).map(|(monitor, _)| monitor.clone()))
            .collect()
    }

    /// Something changed in the window of `stage`.
    fn turn(&mut self, stage: &mut Stage, event: &WindowEvent) -> Result<(), WindowError> {
        match event {
            WindowEvent::RedrawRequested => {
                stage.draw()?;
                self.failures_left = FAILURES;
                self.failed.retain(|which| *which != stage.which);
            }
            WindowEvent::Resized(_) => stage.window.request_redraw(),
            WindowEvent::KeyboardInput { event, .. }
                if ends(self.fills.is_some(), &event.logical_key) =>
            {
                self.pane.close();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let act = moved(&event.logical_key, event.state, event.repeat);
                stage.holds_clear = match act {
                    Some(Act::Clear) => true,
                    Some(Act::ClearReleased) => false,
                    _ => stage.holds_clear,
                };
                self.work(stage.which, act);
            }
            WindowEvent::Focused(false) => self.work(stage.which, stage.let_go()),
            WindowEvent::CursorMoved { position, .. } => stage.cursor = (*position).into(),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.work(stage.which, stage.touched(stage.cursor)),
            WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => {
                self.work(stage.which, stage.touched(touch.location.into()));
            }
            _ => {}
        }
        Ok(())
    }

    fn work(&self, on: Display, act: Option<Act>) {
        if let Some(act) = act {
            self.pane.work(Hand { on, act });
        }
    }
}

/// The part of the window that the display takes: as much as has the form of the display, in the middle.
/// The left and the upper edge, the width and the height, as parts of the window.
fn fit(window: [u32; 2]) -> [f64; 4] {
    let [across, down] = window.map(|pixels| f64::from(pixels.max(1)));
    let [wide, high] = OWN_SIZE.map(f64::from);
    let scale = (across / wide).min(down / high);
    let (width, height) = (wide * scale / across, high * scale / down);
    [(1.0 - width) / 2.0, (1.0 - height) / 2.0, width, height]
}

/// Where the pixel `at` of the window lies on the display, in units of the original screen.
fn place(window: [u32; 2], at: [f64; 2]) -> Option<Point> {
    let [left, top, width, height] = fit(window);
    let [across, down] = window.map(|pixels| f64::from(pixels.max(1)));
    let [x, y] = at;
    let (x, y) = ((x / across - left) / width, (y / down - top) / height);
    let on_it = (0.0..1.0).contains(&x) && (0.0..1.0).contains(&y);
    let [wide, high] = OWN_SIZE.map(f64::from);
    on_it.then(|| pt((x * wide) as f32, (y * high) as f32))
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.stages.is_empty() {
            self.make(event_loop);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.pane.is_closed() {
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + LOOK));
        self.follow_the_screens(event_loop);
        for mut stage in std::mem::take(&mut self.stages) {
            match stage.look(self.pane) {
                Ok(()) => self.stages.push(stage),
                Err(error) => self.lose(event_loop, stage, error),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let place = self.stages.iter().position(|stage| stage.window.id() == id);
        let Some(mut stage) = place.map(|place| self.stages.swap_remove(place)) else {
            return;
        };
        if event == WindowEvent::CloseRequested {
            self.work(stage.which, stage.let_go());
            // The flight goes on while there is another window.
            self.open.retain(|which| *which != stage.which);
            if self.open.is_empty() {
                event_loop.exit();
            }
            return;
        }
        match self.turn(&mut stage, &event) {
            Ok(()) => self.stages.push(stage),
            Err(error) => self.lose(event_loop, stage, error),
        }
    }
}

#[cfg(test)]
mod tests;
