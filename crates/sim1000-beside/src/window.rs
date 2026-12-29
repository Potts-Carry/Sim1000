// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The displays, each in a window of its own, as for a second screen.
//!
//! A window shows the same picture as the cockpit. A softkey is pressed by its label, with the mouse, with a
//! finger, or with the keys F1 to F12. The arrows up and down turn the altimeter knob, those to the left and
//! the right the large ring of the knob for the pages, and page up and down its small ring. Home pushes this
//! knob. Enter, Backspace and M are the keys ENT, CLR and MENU.

mod fills;
mod screens;

use std::sync::Arc;
use std::time::{Duration, Instant};

use sim_glass::{Point, pt};
use sim_render::{
    ColorTransfer, OverlayQuad, QuadFilter, RenderError, Renderer, RgbaPanelTexture, ViewportRect,
};
use sim1000::softkey_at;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::OWN_SIZE;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::monitor::MonitorHandle;
use winit::window::{Window, WindowId};

pub use self::screens::Wish;
use self::screens::{Screen, Watch};
use crate::pane::{News, Pane, Picture};

/// How often the window looks for something new.
const LOOK: Duration = Duration::from_millis(16);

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
        windows,
        fills,
        watch: Watch::default(),
        stages: Vec::new(),
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    pane.close();
    app.failure.map_or(Ok(()), Err)
}

struct App<'a> {
    pane: &'a Pane,
    windows: &'a [Display],
    /// Which screens the displays fill, if they do.
    fills: Option<Wish>,
    /// Whether the screens are still those that the displays were given.
    watch: Watch,
    stages: Vec<Stage>,
    failure: Option<WindowError>,
}

/// The window and what is drawn in it.
struct Stage {
    /// The display that it shows.
    which: Display,
    window: Arc<Window>,
    /// Where the mouse is, pixels.
    cursor: [f64; 2],
    renderer: Renderer,
    /// The picture; none while the display is dark.
    picture: Option<RgbaPanelTexture>,
}

impl App<'_> {
    fn stop(&mut self, event_loop: &ActiveEventLoop, why: WindowError) {
        self.failure = Some(why);
        event_loop.exit();
    }

    /// Makes the windows of these displays.
    fn open(&mut self, event_loop: &ActiveEventLoop, displays: &[Display]) {
        let stages = displays.iter().zip(self.screens(event_loop, displays));
        let stages = stages.map(|(which, screen)| Stage::new(event_loop, *which, screen));
        match stages.collect() {
            Ok(stages) => self.stages = stages,
            Err(error) => self.stop(event_loop, error),
        }
    }

    /// Makes the windows anew when a screen has come, gone or changed: the system puts the windows of a screen that is
    /// gone on another one, over what is there.
    fn follow_the_screens(&mut self, event_loop: &ActiveEventLoop) {
        let screens = || {
            let all = Screen::all(event_loop).into_iter();
            all.map(|(_, screen)| screen).collect()
        };
        if self.fills.is_none() || !self.watch.is_over(Instant::now(), screens) {
            return;
        }
        tracing::info!("the screens of this computer are other ones now");
        let left = self.windows.iter().copied();
        let left = left.filter(|which| self.stages.iter().any(|stage| stage.which == *which));
        let left: Vec<_> = left.collect();
        self.stages.clear();
        self.open(event_loop, &left);
        for which in left {
            self.pane.show_again(which);
        }
    }

    /// The screen that each of these displays fills, or none.
    fn screens(
        &mut self,
        event_loop: &ActiveEventLoop,
        displays: &[Display],
    ) -> Vec<Option<MonitorHandle>> {
        let windows = vec![None; displays.len()];
        let Some(wish) = self.fills else {
            return windows;
        };
        let (monitors, all): (Vec<_>, Vec<_>) = Screen::all(event_loop).into_iter().unzip();
        self.watch.given(all.clone());
        for (number, screen) in (1_u32..).zip(&all) {
            let Screen { at, size, is_main } = screen;
            tracing::info!(number, ?at, ?size, is_main, "a screen of this computer");
        }
        for named in wish.named.into_iter().flatten() {
            if named.get() > all.len() {
                tracing::warn!(named, "there is no screen with this number");
            }
        }
        let Some(places) = wish.places(&all, displays) else {
            tracing::warn!("there are too few screens, so the displays are in windows");
            return windows;
        };
        let screens = places.into_iter();
        screens.map(|place| monitors.get(place).cloned()).collect()
    }

    /// Something changed in the window of `stage`.
    fn turn(&self, stage: &mut Stage, event: &WindowEvent) -> Result<(), WindowError> {
        match event {
            WindowEvent::RedrawRequested => stage.draw()?,
            WindowEvent::Resized(_) => stage.window.request_redraw(),
            WindowEvent::KeyboardInput { event, .. }
                if ends(self.fills.is_some(), &event.logical_key) =>
            {
                self.pane.close();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.work(stage, moved(&event.logical_key, event.state, event.repeat));
            }
            WindowEvent::CursorMoved { position, .. } => stage.cursor = (*position).into(),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.work(stage, stage.touched(stage.cursor)),
            WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => {
                self.work(stage, stage.touched(touch.location.into()));
            }
            _ => {}
        }
        Ok(())
    }

    fn work(&self, stage: &Stage, act: Option<Act>) {
        let on = stage.which;
        if let Some(act) = act {
            self.pane.work(Hand { on, act });
        }
    }
}

/// Whether a key ends the program. A display that fills its screen has nothing else to close it with.
fn ends(fills: bool, key: &Key) -> bool {
    fills && *key == Key::Named(NamedKey::Escape)
}

/// What a key does that goes down or up. Only a knob turns on while its key is held.
fn moved(key: &Key, state: ElementState, is_repeated: bool) -> Option<Act> {
    let act = act(key)?;
    let turns = matches!(
        act,
        Act::AltimeterSetting(_) | Act::LargeFms(_) | Act::SmallFms(_)
    );
    match state {
        ElementState::Pressed => (turns || !is_repeated).then_some(act),
        ElementState::Released => (act == Act::Clear).then_some(Act::ClearReleased),
    }
}

/// What a key of the keyboard does.
fn act(key: &Key) -> Option<Act> {
    let key = match key {
        Key::Named(key) => key,
        Key::Character(letter) if letter.eq_ignore_ascii_case("m") => return Some(Act::Menu),
        Key::Character(letter) if letter.eq_ignore_ascii_case("p") => return Some(Act::FlightPlan),
        _ => return None,
    };
    Some(match key {
        NamedKey::F1 => Act::Softkey(1),
        NamedKey::F2 => Act::Softkey(2),
        NamedKey::F3 => Act::Softkey(3),
        NamedKey::F4 => Act::Softkey(4),
        NamedKey::F5 => Act::Softkey(5),
        NamedKey::F6 => Act::Softkey(6),
        NamedKey::F7 => Act::Softkey(7),
        NamedKey::F8 => Act::Softkey(8),
        NamedKey::F9 => Act::Softkey(9),
        NamedKey::F10 => Act::Softkey(10),
        NamedKey::F11 => Act::Softkey(11),
        NamedKey::F12 => Act::Softkey(12),
        NamedKey::ArrowUp => Act::AltimeterSetting(1),
        NamedKey::ArrowDown => Act::AltimeterSetting(-1),
        NamedKey::ArrowRight => Act::LargeFms(1),
        NamedKey::ArrowLeft => Act::LargeFms(-1),
        NamedKey::PageDown => Act::SmallFms(1),
        NamedKey::PageUp => Act::SmallFms(-1),
        NamedKey::Home => Act::PushFms,
        NamedKey::Enter => Act::Enter,
        NamedKey::Backspace => Act::Clear,
        _ => return None,
    })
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

impl Stage {
    /// It fills the `screen`, if there is one for it.
    fn new(
        event_loop: &ActiveEventLoop,
        which: Display,
        screen: Option<MonitorHandle>,
    ) -> Result<Self, WindowError> {
        let [width, height] = OWN_SIZE;
        let title = match which {
            Display::Flight => "Sim1000",
            Display::MultiFunction => "Sim1000, right",
        };
        let attributes = Window::default_attributes()
            .with_title(title)
            .with_inner_size(LogicalSize::new(width, height));
        let is_on_a_unit = screen
            .as_ref()
            .is_some_and(|screen| Screen::of(screen, false).is_of_a_unit());
        let window = fills::window(event_loop, attributes, screen)?;
        // A unit has softkeys of its own, so there is nothing to point at.
        window.set_cursor_visible(!is_on_a_unit);
        let window = Arc::new(window);
        let size = window.inner_size();
        let renderer = Renderer::new(Arc::clone(&window), size.width.max(1), size.height.max(1));
        let mut renderer = pollster::block_on(renderer)?;
        renderer.set_backdrop(wgpu::Color::BLACK);
        Ok(Self {
            which,
            window,
            cursor: [0.0; 2],
            renderer,
            picture: None,
        })
    }

    fn size(&self) -> [u32; 2] {
        self.window.inner_size().into()
    }

    /// The softkey at `at`, pixels.
    fn touched(&self, at: [f64; 2]) -> Option<Act> {
        let slot = place(self.size(), at).and_then(softkey_at)?;
        Some(Act::Softkey(slot))
    }

    /// Fetches what is new.
    fn look(&mut self, pane: &Pane) -> Result<(), WindowError> {
        match pane.news(self.which) {
            News::Same => return Ok(()),
            News::Dark => self.picture = None,
            News::Picture(picture) => self.take(&picture)?,
        }
        self.window.request_redraw();
        Ok(())
    }

    /// Takes a new picture.
    fn take(&mut self, picture: &Picture) -> Result<(), WindowError> {
        let [width, height] = picture.size;
        let device = self.renderer.device();
        let texture = match self.picture.take() {
            Some(old) if [old.width(), old.height()] == picture.size => old,
            _ => RgbaPanelTexture::new(device, "a display", width, height)?,
        };
        texture.upload(self.renderer.queue(), &picture.rgba)?;
        self.picture = Some(texture);
        Ok(())
    }

    fn draw(&mut self) -> Result<(), WindowError> {
        let [width, height] = self.size();
        // A window that was put away has no size, and nobody sees it.
        if width == 0 || height == 0 {
            return Ok(());
        }
        self.renderer.resize(width, height);
        let [x, y, width, height] = fit([width, height]).map(|part| part as f32);
        let quad = self.picture.as_ref().map(|picture| OverlayQuad {
            rect: ViewportRect {
                x,
                y,
                width,
                height,
            },
            view: picture.view(),
            transfer: ColorTransfer::HardwareLinear,
            filter: QuadFilter::Linear,
            opaque: true,
            bezel: false,
            opacity: 1.0,
            premultiplied: false,
        });
        self.renderer.render_composite(None, quad.as_slice())?;
        Ok(())
    }
}

impl ApplicationHandler for App<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.stages.is_empty() {
            self.open(event_loop, self.windows);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.pane.is_closed() {
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + LOOK));
        self.follow_the_screens(event_loop);
        let pane = self.pane;
        let looked = self
            .stages
            .iter_mut()
            .try_for_each(|stage| stage.look(pane));
        if let Err(error) = looked {
            self.stop(event_loop, error);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let place = self.stages.iter().position(|stage| stage.window.id() == id);
        let Some(mut stage) = place.map(|place| self.stages.swap_remove(place)) else {
            return;
        };
        if event == WindowEvent::CloseRequested {
            // The flight goes on while there is another window.
            if self.stages.is_empty() {
                event_loop.exit();
            }
            return;
        }
        let done = self.turn(&mut stage, &event);
        self.stages.push(stage);
        if let Err(error) = done {
            self.stop(event_loop, error);
        }
    }
}

#[cfg(test)]
mod tests;
