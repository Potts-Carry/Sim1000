// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The window of one display, and what is drawn in it.

use std::sync::Arc;

use sim_render::{
    ColorTransfer, OverlayQuad, QuadFilter, Renderer, RgbaPanelTexture, ViewportRect,
};
use sim1000::softkey_at;
use sim1000_avionics::softkeys::Display;
use sim1000_avionics::unit::Act;
use sim1000_cockpit::OWN_SIZE;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::monitor::MonitorHandle;
use winit::window::Window;

use super::screens::Screen;
use super::{WindowError, fills, fit, place};
use crate::pane::{News, Pane, Picture};

/// Where the window of the display on the right is if it fills no screen. The system puts each of them in the middle, one
/// exactly over the other.
const ASIDE: LogicalPosition<u32> = LogicalPosition::new(40, 40);

/// The window and what is drawn in it.
pub(super) struct Stage {
    /// The display that it shows.
    pub(super) which: Display,
    pub(super) window: Arc<Window>,
    /// The screen that it was made for, if it fills one.
    screen: Option<MonitorHandle>,
    /// Where the mouse is, pixels.
    pub(super) cursor: [f64; 2],
    /// The key that takes back is held here. A window that goes away hears no more of it.
    pub(super) holds_clear: bool,
    renderer: Renderer,
    /// The picture; none while the display is dark.
    picture: Option<RgbaPanelTexture>,
}

impl Stage {
    /// It fills the `screen`, if there is one for it.
    pub(super) fn new(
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
        let attributes = match which {
            Display::MultiFunction => attributes.with_position(ASIDE),
            Display::Flight => attributes,
        };
        let is_on_a_unit = screen
            .as_ref()
            .is_some_and(|screen| Screen::of(screen, false).is_of_a_unit());
        let window = fills::window(event_loop, attributes, screen.clone())?;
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
            screen,
            cursor: [0.0; 2],
            holds_clear: false,
            renderer,
            picture: None,
        })
    }

    /// What has to be told when this window hears no more of the keys.
    pub(super) fn let_go(&mut self) -> Option<Act> {
        std::mem::take(&mut self.holds_clear).then_some(Act::ClearReleased)
    }

    /// Whether it is still on the screen that it was made for.
    pub(super) fn is_at_home(&self) -> bool {
        self.screen.is_none() || self.window.current_monitor() == self.screen
    }

    fn size(&self) -> [u32; 2] {
        self.window.inner_size().into()
    }

    /// The softkey at `at`, pixels.
    pub(super) fn touched(&self, at: [f64; 2]) -> Option<Act> {
        let slot = place(self.size(), at).and_then(softkey_at)?;
        Some(Act::Softkey(slot))
    }

    /// Fetches what is new.
    pub(super) fn look(&mut self, pane: &Pane) -> Result<(), WindowError> {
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

    pub(super) fn draw(&mut self) -> Result<(), WindowError> {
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
