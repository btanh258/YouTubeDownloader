//! Single-window, event-driven desktop host. Rasterize into the Windows back buffer
//! on demand so a download form does not keep a graphics driver context resident.
use crate::ui::{App, Launch};
use anyhow::{Result, anyhow};
use egui::{Context, ViewportCommand, ViewportEvent, ViewportId};
use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use egui_winit::{
    accesskit_winit,
    winit::{
        application::ApplicationHandler,
        dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
        event::WindowEvent,
        event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy, OwnedDisplayHandle},
        platform::windows::WindowAttributesExtWindows,
        window::{Icon, Theme, Window, WindowId},
    },
};
use std::{num::NonZeroU32, path::PathBuf, rc::Rc, time::Instant};

use windows_sys::Win32::{
    Foundation::{POINT, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
    UI::WindowsAndMessaging::GetCursorPos,
};

const FORM_WIDTH: f64 = 700.;
const FORM_HEIGHT: f64 = 704.;

fn launch_work_area() -> Option<RECT> {
    let mut point = POINT::default();
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // The event loop has enabled per-monitor DPI awareness. All these coordinates are physical.
    unsafe {
        GetCursorPos(&mut point);
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        (GetMonitorInfoW(monitor, &mut info) != 0).then_some(info.rcWork)
    }
}

fn fit_axis(start: i32, end: i32, chrome: u32, ideal: f64, scale: f64) -> (i32, u32) {
    let available = end - start;
    let margin = (8. * scale).round() as i32;
    let client = ((ideal * scale).round() as i32)
        .min(available - chrome as i32 - 2 * margin)
        .max(1);
    (
        start + (available - client - chrome as i32) / 2,
        client as u32,
    )
}

fn center_window(window: &Window, work: RECT) {
    let client = window.inner_size();
    let outer = window.outer_size();
    let scale = window.scale_factor();
    let (x, width) = fit_axis(
        work.left,
        work.right,
        outer.width.saturating_sub(client.width),
        FORM_WIDTH,
        scale,
    );
    let (y, height) = fit_axis(
        work.top,
        work.bottom,
        outer.height.saturating_sub(client.height),
        FORM_HEIGHT,
        scale,
    );
    window.set_min_inner_size(Some(PhysicalSize::new(
        width.min((465. * scale) as u32),
        height.min((360. * scale) as u32),
    )));
    let _ = window.request_inner_size(PhysicalSize::new(width, height));
    window.set_outer_position(PhysicalPosition::new(x, y));
}

enum Event {
    Paint(Instant),
    Accessible(accesskit_winit::Event),
}
impl From<accesskit_winit::Event> for Event {
    fn from(value: accesskit_winit::Event) -> Self {
        Self::Accessible(value)
    }
}
struct View {
    window: Rc<Window>,
    surface: softbuffer::Surface<OwnedDisplayHandle, Rc<Window>>,
    input: egui_winit::State,
    renderer: EguiSoftwareRender,
    app: App,
    close_requested: bool,
}
impl View {
    fn draw(&mut self, ctx: &Context) -> Result<bool> {
        let size = self.window.inner_size();
        let mut raw = self.input.take_egui_input(&self.window);
        let info = raw.viewports.entry(ViewportId::ROOT).or_default();
        egui_winit::update_viewport_info(info, ctx, &self.window, false);
        if self.close_requested {
            info.events.push(ViewportEvent::Close);
        }
        let output = ctx.run(raw, |cx| self.app.update(cx));
        self.input
            .handle_platform_output(&self.window, output.platform_output);
        let mut close = std::mem::take(&mut self.close_requested);
        for cmd in &output.viewport_output[&ViewportId::ROOT].commands {
            match cmd {
                ViewportCommand::Close => close = true,
                ViewportCommand::CancelClose => close = false,
                _ => {}
            }
        }
        // Keep the atlas synchronized even for zero-sized/minimized windows.
        let w = NonZeroU32::new(size.width.max(1)).unwrap();
        let h = NonZeroU32::new(size.height.max(1)).unwrap();
        self.surface.resize(w, h).map_err(|e| anyhow!("{e}"))?;
        let mut pixels = self.surface.buffer_mut().map_err(|e| anyhow!("{e}"))?;
        let shapes = ctx.tessellate(output.shapes, output.pixels_per_point);
        self.renderer.render(
            &mut BufferMutRef::new(
                bytemuck::cast_slice_mut(&mut pixels),
                w.get() as usize,
                h.get() as usize,
            ),
            &shapes,
            &output.textures_delta,
            output.pixels_per_point,
        );
        self.window.pre_present_notify();
        pixels.present().map_err(|e| anyhow!("{e}"))?;
        Ok(close)
    }
}
struct Desktop {
    ctx: Context,
    proxy: EventLoopProxy<Event>,
    graphics: softbuffer::Context<OwnedDisplayHandle>,
    root: PathBuf,
    initial: Option<Launch>,
    icon: Icon,
    view: Option<View>,
    deadline: Option<Instant>,
    error: Option<anyhow::Error>,
}
impl Desktop {
    fn open(&mut self, el: &ActiveEventLoop) -> Result<View> {
        let work = launch_work_area();
        let mut attrs = Window::default_attributes()
            .with_title("YouTube Downloader")
            .with_theme(Some(Theme::Light))
            .with_inner_size(LogicalSize::new(FORM_WIDTH, FORM_HEIGHT))
            .with_window_icon(Some(self.icon.clone()))
            .with_taskbar_icon(Some(self.icon.clone()))
            .with_visible(false);
        if let Some(rect) = work {
            // Put the hidden window on the intended monitor before measuring its frame and DPI.
            attrs = attrs.with_position(PhysicalPosition::new(rect.left, rect.top));
        }
        let window = Rc::new(el.create_window(attrs)?);
        if let Some(rect) = work {
            center_window(&window, rect);
        }
        let surface =
            softbuffer::Surface::new(&self.graphics, window.clone()).map_err(|e| anyhow!("{e}"))?;
        let mut input = egui_winit::State::new(
            self.ctx.clone(),
            ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            Some(Theme::Light),
            Some(2048),
        );
        input.init_accesskit(el, &window, self.proxy.clone());
        let app = App::new(
            &self.ctx,
            self.root.clone(),
            self.initial.take().expect("first window"),
            window.clone(),
        );
        window.set_visible(true);
        window.request_redraw();
        Ok(View {
            window,
            surface,
            input,
            app,
            renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            close_requested: false,
        })
    }
}
impl ApplicationHandler<Event> for Desktop {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.view.is_none() {
            match self.open(el) {
                Ok(v) => self.view = Some(v),
                Err(e) => {
                    self.error = Some(e);
                    el.exit();
                }
            }
        }
    }
    fn user_event(&mut self, _: &ActiveEventLoop, event: Event) {
        let Some(v) = &mut self.view else {
            return;
        };
        match event {
            Event::Paint(t) => {
                self.deadline = Some(self.deadline.map_or(t, |d| d.min(t)));
            }
            Event::Accessible(e) => {
                match e.window_event {
                    accesskit_winit::WindowEvent::InitialTreeRequested => {
                        self.ctx.enable_accesskit()
                    }
                    accesskit_winit::WindowEvent::ActionRequested(r) => {
                        v.input.on_accesskit_action_request(r)
                    }
                    accesskit_winit::WindowEvent::AccessibilityDeactivated => {
                        self.ctx.disable_accesskit()
                    }
                };
                v.window.request_redraw();
            }
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.deadline.is_some_and(|t| t <= Instant::now()) {
            self.deadline = None;
            if let Some(v) = &self.view {
                v.window.request_redraw();
            }
        }
        el.set_control_flow(
            self.deadline
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let Some(v) = self.view.as_mut().filter(|v| v.window.id() == id) else {
            return;
        };
        let response = v.input.on_window_event(&v.window, &e);
        match e {
            WindowEvent::RedrawRequested => match v.draw(&self.ctx) {
                Ok(true) => el.exit(),
                Ok(false) => {}
                Err(e) => {
                    self.error = Some(e);
                    el.exit();
                }
            },
            WindowEvent::CloseRequested => {
                v.close_requested = true;
                v.window.request_redraw();
            }
            _ if response.repaint => v.window.request_redraw(),
            _ => {}
        }
    }
}
pub fn run(root: PathBuf, initial: Launch, icon: image::RgbaImage) -> Result<()> {
    let el = EventLoop::<Event>::with_user_event().build()?;
    let graphics =
        softbuffer::Context::new(el.owned_display_handle()).map_err(|e| anyhow!("{e}"))?;
    let ctx = Context::default();
    let proxy = el.create_proxy();
    let wake = proxy.clone();
    ctx.set_request_repaint_callback(move |r| {
        if let Some(t) = Instant::now().checked_add(r.delay) {
            let _ = wake.send_event(Event::Paint(t));
        }
    });
    let (w, h) = icon.dimensions();
    let icon = Icon::from_rgba(icon.into_raw(), w, h)?;
    let mut host = Desktop {
        ctx,
        proxy,
        graphics,
        root,
        initial: Some(initial),
        icon,
        view: None,
        deadline: None,
        error: None,
    };
    el.run_app(&mut host)?;
    host.error.map_or(Ok(()), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_frame_on_secondary_monitor_with_negative_origin() {
        assert_eq!(fit_axis(-1920, 0, 16, 700., 1.), (-1318, 700));
    }

    #[test]
    fn fits_small_scaled_work_area_including_title_bar() {
        let (y, client) = fit_axis(40, 768, 60, FORM_HEIGHT, 1.5);
        assert_eq!((y, client), (52, 644));
        assert_eq!(768 - (y + client as i32 + 60), y - 40);
    }
}
