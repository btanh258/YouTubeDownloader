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
        raw_window_handle::{HasWindowHandle, RawWindowHandle},
        window::{Icon, Theme, Window, WindowId},
    },
};
use std::{num::NonZeroU32, path::PathBuf, rc::Rc, time::Instant};

use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT},
    Graphics::Dwm::{
        DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_COLOR_NONE, DWMWA_TEXT_COLOR,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DwmSetWindowAttribute,
    },
    Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint, ScreenToClient,
    },
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            GetClientRect, GetCursorPos, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION,
            HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, IsZoomed, PostMessageW,
            WM_CLOSE, WM_NCDESTROY, WM_NCHITTEST,
        },
    },
};

const FORM_WIDTH: f64 = 700.;
const FORM_HEIGHT: f64 = 704.;

// Pack the three pixel measurements into the Win64 subclass value. The
// callback never retains a pointer to egui or application state.
pub fn caption_bounds(window: &Window, end: egui::Pos2, scale: f32) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return;
    };
    let end_x = (end.x * scale).round() as u32;
    let end_y = (end.y * scale).round() as u16;
    let edge = (6. * scale).round() as u16;
    let bounds = end_x as usize | ((end_y as usize) << 32) | ((edge as usize) << 48);
    // SAFETY: called on the window thread. Reusing this procedure and ID
    // updates its data without installing another subclass.
    unsafe {
        SetWindowSubclass(win.hwnd.get() as _, Some(frame_proc), 1, bounds);
    }
}

fn frame_hit(x: i32, y: i32, width: i32, height: i32, edge: i32, caption: (i32, i32)) -> u32 {
    match (x < edge, x >= width - edge, y < edge, y >= height - edge) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, _, _, _) => HTLEFT,
        (_, true, _, _) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ if x < caption.0 && y < caption.1 => HTCAPTION,
        _ => HTCLIENT,
    }
}

unsafe extern "system" fn frame_proc(
    hwnd: HWND,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    bounds: usize,
) -> isize {
    // SAFETY: comctl32 supplies the live HWND and message parameters.
    unsafe {
        if msg == windows_sys::Win32::UI::WindowsAndMessaging::WM_COPYDATA {
            return crate::bridge::receive(l).is_some_and(|arg| {
                BRIDGE
                    .get()
                    .is_some_and(|p| p.send_event(Event::Browser(arg)).is_ok())
            }) as isize;
        }
        if msg == WM_NCHITTEST {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            let mut rect = RECT::default();
            if ScreenToClient(hwnd, &mut pt) != 0 && GetClientRect(hwnd, &mut rect) != 0 {
                let edge = if IsZoomed(hwnd) != 0 {
                    0
                } else {
                    (bounds >> 48) as i32
                };
                let caption = (bounds as u32 as i32, (bounds >> 32) as u16 as i32);
                return frame_hit(pt.x, pt.y, rect.right, rect.bottom, edge, caption) as isize;
            }
        } else if msg == WM_NCDESTROY {
            RemoveWindowSubclass(hwnd, Some(frame_proc), id);
        }
        DefSubclassProc(hwnd, msg, w, l)
    }
}

pub fn request_close(window: &Window) {
    if let Ok(handle) = window.window_handle()
        && let RawWindowHandle::Win32(win) = handle.as_raw()
    {
        // SAFETY: WM_CLOSE carries no pointers and follows the same path as Alt+F4.
        unsafe {
            PostMessageW(win.hwnd.get() as _, WM_CLOSE, 0, 0);
        }
    }
}

fn colorref(c: egui::Color32) -> u32 {
    u32::from_le_bytes([c.r(), c.g(), c.b(), 0])
}

fn sync_frame(window: &Window, ctx: &Context, theme: Theme) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return;
    };
    let style = ctx.style_of(match theme {
        Theme::Light => egui::Theme::Light,
        Theme::Dark => egui::Theme::Dark,
    });
    let v = &style.visuals;
    // Keep the native caption and hit testing. Older Windows versions ignore
    // unsupported attributes and retain their default frame.
    for (attribute, value) in [
        (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND as u32),
        (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(v.dark_mode)),
        (DWMWA_CAPTION_COLOR, colorref(v.panel_fill)),
        (DWMWA_TEXT_COLOR, colorref(v.text_color())),
        (DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE),
    ] {
        // SAFETY: the window handle is borrowed on its owning thread and all
        // these attributes take one 32-bit value, valid throughout the call.
        unsafe {
            DwmSetWindowAttribute(
                win.hwnd.get() as _,
                attribute as u32,
                (&value as *const u32).cast(),
                size_of::<u32>() as u32,
            );
        }
    }
}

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

static BRIDGE: std::sync::OnceLock<EventLoopProxy<Event>> = std::sync::OnceLock::new();
enum Event {
    Browser(String),
    Worker,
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
    confirm_update: bool,
}
impl View {
    fn draw(&mut self, ctx: &Context) -> Result<bool> {
        let size = self.window.inner_size();
        if !self.close_requested
            && (size.width == 0 || size.height == 0 || self.window.is_minimized() == Some(true))
        {
            return Ok(false);
        }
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
        if std::mem::take(&mut self.confirm_update) {
            use std::io::Write;
            let _ = writeln!(std::io::stdout(), "READY {}", env!("CARGO_PKG_VERSION"));
        }
        Ok(close)
    }
}
struct Desktop {
    ctx: Context,
    proxy: EventLoopProxy<Event>,
    graphics: softbuffer::Context<OwnedDisplayHandle>,
    root: PathBuf,
    initial: Option<Launch>,
    launch_lock: Option<std::fs::File>,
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
            .with_class_name(crate::bridge::class(&self.root)?)
            .with_decorations(false)
            .with_undecorated_shadow(true)
            .with_inner_size(LogicalSize::new(FORM_WIDTH, FORM_HEIGHT))
            .with_window_icon(Some(self.icon.clone()))
            .with_taskbar_icon(Some(self.icon.clone()))
            .with_visible(false);
        if let Some(rect) = work {
            // Put the hidden window on the intended monitor before measuring its frame and DPI.
            attrs = attrs.with_position(PhysicalPosition::new(rect.left, rect.top));
        }
        let window = Rc::new(el.create_window(attrs)?);
        let theme = window.theme().unwrap_or(Theme::Light);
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
            Some(theme),
            Some(2048),
        );
        input.init_accesskit(el, &window, self.proxy.clone());
        let wake = self.proxy.clone();
        let confirm_update = matches!(self.initial, Some(Launch::Updated));
        let app = App::new(
            &self.ctx,
            self.root.clone(),
            self.initial.take().expect("first window"),
            std::sync::Arc::new(move || {
                let _ = wake.send_event(Event::Worker);
            }),
            window.clone(),
        );
        caption_bounds(&window, egui::Pos2::ZERO, window.scale_factor() as f32);
        self.launch_lock.take();
        sync_frame(&window, &self.ctx, theme);
        window.set_visible(true);
        window.request_redraw();
        Ok(View {
            window,
            surface,
            input,
            app,
            renderer: EguiSoftwareRender::new(ColorFieldOrder::Bgra).with_caching(false),
            close_requested: false,
            confirm_update,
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
    fn user_event(&mut self, el: &ActiveEventLoop, event: Event) {
        let Some(v) = &mut self.view else {
            return;
        };
        match event {
            Event::Browser(arg) => {
                v.app.browser_link(&arg);
                v.window.request_redraw();
            }
            Event::Worker => {
                // Drain results even while minimized, without rendering each progress update.
                if v.app.events(&self.ctx) {
                    el.exit();
                } else if v.window.is_minimized() != Some(true) {
                    v.window.request_redraw();
                }
            }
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
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                v.window.request_redraw();
            }
            WindowEvent::ThemeChanged(theme) => {
                sync_frame(&v.window, &self.ctx, theme);
                v.window.request_redraw();
            }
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
pub fn run(
    root: PathBuf,
    initial: Launch,
    icon: image::RgbaImage,
    launch_lock: Option<std::fs::File>,
) -> Result<()> {
    let el = EventLoop::<Event>::with_user_event().build()?;
    let graphics =
        softbuffer::Context::new(el.owned_display_handle()).map_err(|e| anyhow!("{e}"))?;
    let ctx = Context::default();
    let proxy = el.create_proxy();
    let _ = BRIDGE.set(proxy.clone());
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
        launch_lock,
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
    fn frame_reserves_the_buttons_and_keeps_resize_edges() {
        let hit = |x, y, edge| frame_hit(x, y, 700, 704, edge, (450, 64));
        assert_eq!(hit(200, 32, 6), HTCAPTION);
        assert_eq!(hit(450, 32, 6), HTCLIENT);
        assert_eq!(hit(600, 32, 6), HTCLIENT);
        assert_eq!(hit(20, 64, 6), HTCLIENT);
        assert_eq!(hit(697, 702, 6), HTBOTTOMRIGHT);
        assert_eq!(hit(5, 5, 6), HTTOPLEFT);
        assert_eq!(hit(5, 5, 0), HTCAPTION);
    }

    #[test]
    fn caption_uses_windows_colorref_order() {
        assert_eq!(colorref(egui::Color32::from_rgb(249, 248, 244)), 0x00f4f8f9);
    }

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
