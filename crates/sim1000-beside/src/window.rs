// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The display on the left in a window of its own, as for a second screen.
//!
//! It shows the same picture as the cockpit. A softkey is pressed by its label, with the mouse, with a
//! finger, or with the keys F1 to F12. The arrows up and down turn the altimeter knob.

use std::sync::Arc;
use std::time::{Duration, Instant};

use sim_glass::{Point, pt};
use sim_render::{
    ColorTransfer, OverlayQuad, QuadFilter, RenderError, Renderer, RgbaPanelTexture, ViewportRect,
};
use sim1000::FlightFace;
use sim1000_avionics::deck::Hand;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::OWN_SIZE;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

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

/// Shows what comes to `pane` until the window or the pane is closed. It has to be called on the thread
/// that the program began with.
pub fn show_blocking(pane: &Pane) -> Result<(), WindowError> {
    let mut app = App {
        pane,
        stage: None,
        cursor: [0.0; 2],
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    pane.close();
    app.failure.map_or(Ok(()), Err)
}

struct App<'a> {
    pane: &'a Pane,
    stage: Option<Stage>,
    /// Where the mouse is, pixels.
    cursor: [f64; 2],
    failure: Option<WindowError>,
}

/// The window and what is drawn in it.
struct Stage {
    window: Arc<Window>,
    renderer: Renderer,
    /// The picture; none while the display is dark.
    picture: Option<RgbaPanelTexture>,
}

impl App<'_> {
    fn stop(&mut self, event_loop: &ActiveEventLoop, why: WindowError) {
        self.failure = Some(why);
        event_loop.exit();
    }

    fn work(&self, act: Act) {
        let on = Display::Flight;
        self.pane.work(Hand { on, act });
    }

    /// Something touches the window at `at`, pixels.
    fn touch(&self, at: [f64; 2]) {
        let Some(stage) = &self.stage else {
            return;
        };
        if let Some(slot) = place(stage.size(), at).and_then(FlightFace::softkey_at) {
            self.work(Act::Softkey(slot));
        }
    }

    fn key(&self, event: &KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        match act(&event.logical_key) {
            // A softkey that is held is pressed once.
            Some(Act::Softkey(_)) if event.repeat => {}
            Some(act) => self.work(act),
            None => {}
        }
    }
}

/// What a key of the keyboard does.
fn act(key: &Key) -> Option<Act> {
    let Key::Named(key) = key else {
        return None;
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
    fn new(event_loop: &ActiveEventLoop) -> Result<Self, WindowError> {
        let [width, height] = OWN_SIZE;
        let attributes = Window::default_attributes()
            .with_title("Sim1000")
            .with_inner_size(LogicalSize::new(width, height));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let size = window.inner_size();
        let renderer = Renderer::new(Arc::clone(&window), size.width.max(1), size.height.max(1));
        let mut renderer = pollster::block_on(renderer)?;
        renderer.set_backdrop(wgpu::Color::BLACK);
        Ok(Self {
            window,
            renderer,
            picture: None,
        })
    }

    fn size(&self) -> [u32; 2] {
        self.window.inner_size().into()
    }

    /// Takes a new picture.
    fn take(&mut self, picture: &Picture) -> Result<(), WindowError> {
        let [width, height] = picture.size;
        let device = self.renderer.device();
        let texture = match self.picture.take() {
            Some(old) if [old.width(), old.height()] == picture.size => old,
            _ => RgbaPanelTexture::new(device, "the display on the left", width, height)?,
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
        if self.stage.is_none() {
            match Stage::new(event_loop) {
                Ok(stage) => self.stage = Some(stage),
                Err(error) => self.stop(event_loop, error),
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.pane.is_closed() {
            event_loop.exit();
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + LOOK));
        let Some(stage) = &mut self.stage else {
            return;
        };
        let taken = match self.pane.news() {
            News::Same => return,
            News::Dark => {
                stage.picture = None;
                Ok(())
            }
            News::Picture(picture) => stage.take(&picture),
        };
        stage.window.request_redraw();
        if let Err(error) = taken {
            self.stop(event_loop, error);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let drawn = self.stage.as_mut().map_or(Ok(()), Stage::draw);
                if let Err(error) = drawn {
                    self.stop(event_loop, error);
                }
            }
            WindowEvent::Resized(_) => {
                if let Some(stage) = &self.stage {
                    stage.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::CursorMoved { position, .. } => self.cursor = position.into(),
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.touch(self.cursor),
            WindowEvent::Touch(touch) if touch.phase == TouchPhase::Started => {
                self.touch(touch.location.into());
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
