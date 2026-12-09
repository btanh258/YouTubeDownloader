use crate::{
    download::{self, Event, Notify},
    model::{
        Config, PlaylistEntry, PlaylistInfo, Preview, Request, SelectedItem, VideoInfo,
        is_playlist_link, youtube_url,
    },
    tools,
};
use egui::{Color32 as C, *};
use std::{
    borrow::Cow,
    collections::BTreeSet,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};

const PAPER: C = C::from_rgb(249, 248, 244);
const INK: C = C::from_rgb(35, 34, 31);
const MUTED: C = C::from_rgb(100, 98, 91);
const RED: C = C::from_rgb(185, 52, 38);
const LINE: C = C::from_rgb(211, 209, 200);
fn bold(s: &str, size: f32) -> RichText {
    RichText::new(s).font(FontId::new(size, FontFamily::Name("display".into())))
}
fn quiet(s: &str) -> RichText {
    RichText::new(s).size(14.).color(MUTED)
}
fn btn(s: &str) -> Button<'static> {
    Button::new(RichText::new(s.to_owned()).size(14.).color(INK))
        .min_size(vec2(0., 34.))
        .corner_radius(6)
}
fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let font_dir =
        PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into()))
            .join("Fonts");
    for (k, file) in [("ui", "segoeui.ttf"), ("display", "seguisb.ttf")] {
        if let Ok(bytes) = std::fs::read(font_dir.join(file)) {
            fonts
                .font_data
                .insert(k.into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    if fonts.font_data.contains_key("ui") {
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "ui".into());
    }
    let mut display = fonts.families[&FontFamily::Proportional].clone();
    if fonts.font_data.contains_key("display") {
        display.insert(0, "display".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("display".into()), display);
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
    let mut s = (*ctx.style()).clone();
    s.visuals = Visuals::light();
    s.visuals.panel_fill = PAPER;
    s.visuals.window_fill = PAPER;
    s.visuals.hyperlink_color = RED;
    s.visuals.override_text_color = Some(INK);
    s.visuals.extreme_bg_color = C::WHITE;
    for (w, bg) in [
        (&mut s.visuals.widgets.inactive, PAPER),
        (&mut s.visuals.widgets.hovered, C::from_rgb(236, 233, 225)),
        (&mut s.visuals.widgets.active, C::from_rgb(225, 220, 211)),
    ] {
        w.weak_bg_fill = bg;
        w.bg_fill = bg;
        w.bg_stroke = Stroke::new(1.0_f32, LINE);
        w.fg_stroke = Stroke::new(1.5_f32, INK);
        w.corner_radius = 6.into();
    }
    s.visuals.selection.bg_fill = C::from_rgb(250, 214, 202);
    s.visuals.selection.stroke = Stroke::new(1.5_f32, RED);
    s.spacing.item_spacing = vec2(9., 7.);
    s.spacing.button_padding = vec2(12., 6.);
    s.spacing.interact_size.y = 34.;
    s.text_styles
        .insert(TextStyle::Body, FontId::proportional(15.));
    ctx.set_style_of(Theme::Light, s);
}
#[derive(PartialEq)]
enum Page {
    Download,
    Settings,
}
pub enum Launch {
    Download(Option<String>),
    Uninstall,
    InvalidLink(String),
}

enum Confirmation {
    Install(tools::Update),
    Uninstall,
    StopAndClose,
}
impl Confirmation {
    fn copy(&self) -> (&'static str, Cow<'static, str>, &'static str, &'static str) {
        match self {
            Self::Install(update) => (
                "Cài đặt phiên bản mới?",
                format!(
                    "{} {} đã sẵn sàng. Bấm Cài đặt để tải và cài phiên bản này.",
                    update.kind.name(),
                    update.version
                )
                .into(),
                "Để sau",
                "Cài đặt",
            ),
            Self::Uninstall => (
                "Gỡ YouTube Downloader?",
                "Tiếp tục để gỡ ứng dụng khỏi máy. Các tệp bạn đã tải sẽ được giữ lại.".into(),
                "Giữ ứng dụng",
                "Gỡ ứng dụng",
            ),
            Self::StopAndClose => (
                "Hủy tác vụ và đóng?",
                "Tác vụ hiện tại sẽ dừng trước khi ứng dụng đóng.".into(),
                "Tiếp tục tác vụ",
                "Hủy và đóng",
            ),
        }
    }
}

struct PlaylistView {
    info: PlaylistInfo,
    selected: BTreeSet<usize>,
    requested: BTreeSet<usize>,
    saved: BTreeSet<usize>,
    active: Option<usize>,
}

impl PlaylistView {
    fn new(info: PlaylistInfo) -> Self {
        let mut view = Self {
            info,
            selected: BTreeSet::new(),
            requested: BTreeSet::new(),
            saved: BTreeSet::new(),
            active: None,
        };
        view.select_all();
        view
    }

    fn select_all(&mut self) {
        self.selected = self
            .info
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry
                    .as_ref()
                    .is_some_and(|entry| entry.unavailable().is_none())
            })
            .map(|(row, _)| row + 1)
            .collect();
    }

    fn items(&self) -> Vec<SelectedItem> {
        self.selected
            .iter()
            .filter_map(|&index| {
                let id = self.info.entries[index - 1].as_ref()?.id.clone()?;
                Some(SelectedItem { index, id })
            })
            .collect()
    }
}

enum PreviewView {
    Playlist(PlaylistView),
    Video(VideoInfo, Option<TextureHandle>),
}

fn duration(seconds: Option<f64>) -> String {
    let Some(seconds) = seconds.filter(|s| s.is_finite() && *s >= 0.) else {
        return String::new();
    };
    let seconds = seconds as u64;
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

pub struct App {
    window: std::rc::Rc<egui_winit::winit::window::Window>,
    logo: TextureHandle,
    root: PathBuf,
    cfg: Config,
    folder: PathBuf,
    url: String,
    audio: bool,
    height: Option<u32>,
    playlist: bool,
    preview: Option<PreviewView>,
    page: Page,
    status: String,
    title: String,
    error: bool,
    progress: Option<f32>,
    progress_stream: &'static str,
    last: Option<PathBuf>,
    busy: bool,
    stop: Arc<AtomicBool>,
    tx: mpsc::Sender<Event>,
    rx: mpsc::Receiver<Event>,
    close_after_job: bool,
    confirmation: Option<Confirmation>,
    uninstall_launch: bool,
}
impl App {
    pub fn new(
        ctx: &Context,
        root: PathBuf,
        initial: Launch,
        window: std::rc::Rc<egui_winit::winit::window::Window>,
    ) -> Self {
        setup(ctx);
        let cfg = Config::load(&root);
        let folder = cfg.folder();
        let (tx, rx) = mpsc::channel();

        let uninstall_launch = matches!(initial, Launch::Uninstall);
        let invalid = matches!(&initial, Launch::InvalidLink(_));
        let (initial_url, status) = match initial {
            Launch::Download(url) => (url, "Sẵn sàng".into()),
            Launch::InvalidLink(message) => (Some(String::new()), message),
            Launch::Uninstall => (Some(String::new()), "Sẵn sàng".into()),
        };
        let url = initial_url
            .or_else(|| {
                arboard::Clipboard::new()
                    .ok()?
                    .get_text()
                    .ok()
                    .and_then(|v| youtube_url(&v).ok())
            })
            .unwrap_or_default();
        let rgba = image::load_from_memory(include_bytes!("../extension/icon-48.png"))
            .expect("packaged app icon")
            .into_rgba8();
        let logo = ctx.load_texture(
            "app-mark",
            ColorImage::from_rgba_unmultiplied([48, 48], rgba.as_raw()),
            TextureOptions::LINEAR,
        );
        let playlist = is_playlist_link(&url);
        Self {
            window,
            logo,
            root,
            cfg,
            folder,
            url,
            audio: false,
            height: None,
            playlist,
            preview: None,
            page: Page::Download,
            status,
            title: String::new(),
            error: invalid,
            progress: None,
            progress_stream: "",
            last: None,
            busy: false,
            stop: Default::default(),
            tx,
            rx,
            close_after_job: false,
            confirmation: uninstall_launch.then_some(Confirmation::Uninstall),
            uninstall_launch,
        }
    }
    fn report(&mut self, s: String, error: bool) {
        self.status = s;
        self.error = error;
    }
    fn begin(
        &mut self,
        ctx: &Context,
        label: &str,
        work: impl FnOnce(PathBuf, Arc<AtomicBool>, Notify) -> anyhow::Result<()> + Send + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.stop = Default::default();
        let stop = self.stop.clone();
        self.progress = None;
        self.report(label.into(), false);
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let root = self.root.clone();
        let notify: Notify = Arc::new(move |e| {
            let _ = tx.send(e);
            ctx.request_repaint();
        });
        thread::spawn(move || {
            if let Err(e) = work(root, stop, notify.clone()) {
                if e.is::<tools::Cancelled>() {
                    notify(Event::Cancelled);
                } else {
                    notify(Event::Error(format!("{e:#}")));
                }
            }
        });
    }
    fn start(&mut self, ctx: &Context, preview: bool) {
        let url = match youtube_url(&self.url) {
            Ok(u) => u,
            Err(e) => {
                self.report(e.to_string(), true);
                return;
            }
        };
        let playlist = self.playlist || is_playlist_link(&url);
        let mut items = Vec::new();
        if !preview
            && playlist
            && let Some(PreviewView::Playlist(view)) = &mut self.preview
        {
            items = view.items();
            if items.is_empty() {
                self.report("Hãy chọn ít nhất một video.".into(), true);
                return;
            }
            view.requested = view.selected.clone();
            view.saved.clear();
            view.active = None;
        }
        let req = Request {
            url,
            folder: self.folder.clone(),
            audio: self.audio,
            playlist,
            items,
            height: self.height,
        };
        self.last = None;
        self.title.clear();
        self.begin(ctx, "Đang chuẩn bị…", move |p, stop, n| {
            download::run(&p, req, preview, stop, n)
        });
    }
    fn check_update(&mut self, ctx: &Context, kind: tools::UpdateKind) {
        self.begin(
            ctx,
            &format!("Đang kiểm tra {}…", kind.name()),
            move |root, stop, notify| {
                let job = tools::Transfer {
                    stop: &stop,
                    note: &|s| download::send_note(&notify, s),
                };
                match tools::check_update(&root, kind, &job)? {
                    Some(update) => notify(Event::UpdateAvailable(update)),
                    None => notify(Event::Done(format!("{} đang ở bản mới nhất.", kind.name()))),
                }
                Ok(())
            },
        );
    }
    fn events(&mut self, ctx: &Context) {
        while let Ok(e) = self.rx.try_recv() {
            if self.stop.load(Ordering::Relaxed)
                && matches!(
                    e,
                    Event::Note(_) | Event::Percent(..) | Event::Item(_) | Event::Preview(..)
                )
            {
                continue;
            }
            match e {
                Event::Note(s) => self.status = s,
                Event::Preview(preview, thumbnail) => {
                    self.preview = Some(match preview {
                        Preview::Playlist(info) => {
                            self.playlist = true;
                            PreviewView::Playlist(PlaylistView::new(info))
                        }
                        Preview::Video(info) => {
                            self.playlist = false;
                            let thumbnail = thumbnail.map(|rgba| {
                                ctx.load_texture(
                                    "video-preview",
                                    ColorImage::from_rgba_unmultiplied(
                                        [rgba.width() as usize, rgba.height() as usize],
                                        rgba.as_raw(),
                                    ),
                                    TextureOptions::LINEAR,
                                )
                            });
                            PreviewView::Video(info, thumbnail)
                        }
                    });
                }
                Event::Item(item) => {
                    self.progress = None;
                    self.report("Đang chuẩn bị video…".into(), false);
                    if let Some(PreviewView::Playlist(view)) = &mut self.preview {
                        view.active = item.playlist_index;
                    }
                    self.title = match (item.playlist_autonumber, item.n_entries) {
                        (Some(number), Some(total)) => {
                            format!("Video {number}/{total} · {}", item.title)
                        }
                        (Some(number), None) => format!("Video {number} · {}", item.title),
                        _ => item.title,
                    };
                }
                Event::Percent(percent, stream) => {
                    self.progress = Some(percent);
                    self.progress_stream = stream;
                    self.status = if percent >= 1. {
                        format!("Đã tải {stream}. Đang xử lý…")
                    } else {
                        format!("Đang tải {stream}…")
                    };
                }
                Event::File(file) => {
                    self.progress = None;
                    if let Some(PreviewView::Playlist(view)) = &mut self.preview
                        && let Some(index) = file.playlist_index
                    {
                        view.saved.insert(index);
                    }
                    self.last = Some(file.filepath);
                }
                Event::UpdateAvailable(update) => {
                    self.busy = false;
                    if self.stop.load(Ordering::Relaxed) {
                        self.report("Đã hủy.".into(), false);
                    } else {
                        self.report(
                            format!("Đã tìm thấy {} {}.", update.kind.name(), update.version),
                            false,
                        );
                        self.confirmation = Some(Confirmation::Install(update));
                    }
                }
                Event::Updated => {
                    self.busy = false;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                Event::Done(s) => {
                    self.busy = false;
                    self.progress = None;
                    self.report(s, false);
                }
                Event::Error(s) => {
                    self.busy = false;
                    self.progress = None;
                    self.report(s, true);
                }
                Event::Cancelled => {
                    self.busy = false;
                    self.progress = None;
                    self.report("Đã hủy.".into(), false);
                }
            }
        }
    }
    fn folder(&mut self, p: PathBuf) {
        self.folder = p;
        if let Err(e) = self.cfg.remember(&self.root, &self.folder) {
            self.report(
                format!("Đã chọn thư mục cho lần này. Lưu cấu hình thất bại: {e}"),
                true,
            );
        }
    }
    fn form(&mut self, ui: &mut Ui, ctx: &Context) {
        ui.add_enabled_ui(!self.busy, |ui| self.link_controls(ui, ctx));
        self.preview_panel(ui);
        ui.add_enabled_ui(!self.busy, |ui| self.download_options(ui));
    }

    fn link_controls(&mut self, ui: &mut Ui, ctx: &Context) {
        ui.label(bold("Tải xuống", 36.));
        ui.add_space(12.);
        ui.label(bold("Liên kết YouTube", 16.));
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 112.).max(80.);
            let response = ui.add_sized(
                [width, 40.],
                TextEdit::singleline(&mut self.url)
                    .hint_text("Dán liên kết video hoặc playlist")
                    .margin(Margin::symmetric(10, 8)),
            );
            if response.changed() {
                self.playlist = is_playlist_link(&self.url);
                self.preview = None;
                self.title.clear();
                self.last = None;
                self.report("Sẵn sàng".into(), false);
            }
            if ui.add_sized([100., 40.], btn("Dán link")).clicked() {
                match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(v) => {
                        self.url = v.trim().into();
                        self.playlist = is_playlist_link(&self.url);
                        self.preview = None;
                        self.title.clear();
                        self.last = None;
                        self.report("Đã dán liên kết.".into(), false);
                    }
                    Err(_) => self.report(
                        "Clipboard chưa có văn bản. Hãy sao chép liên kết YouTube.".into(),
                        true,
                    ),
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if is_playlist_link(&self.url) {
                ui.label(quiet("Liên kết playlist"));
            } else if ui.checkbox(&mut self.playlist, "Tải playlist").changed() {
                self.preview = None;
                self.title.clear();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if self.playlist {
                    "Xem playlist"
                } else {
                    "Xem thông tin"
                };
                if ui.add(btn(label)).clicked() {
                    self.start(ctx, true);
                }
            });
        });
    }

    fn download_options(&mut self, ui: &mut Ui) {
        ui.add_space(9.);
        ui.separator();
        ui.add_space(8.);
        if matches!(self.preview, Some(PreviewView::Playlist(_))) {
            if !self.audio {
                self.quality(ui);
            }
        } else {
            ui.columns(2, |cols| {
                cols[0].label(bold("Định dạng", 16.));
                cols[0].horizontal(|ui| self.format_buttons(ui));
                self.quality(&mut cols[1]);
            });
        }
        ui.add_space(12.);
        ui.label(bold("Thư mục lưu", 16.));
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 108.).max(90.);
            let mut selected = None;
            ComboBox::from_id_salt("folder")
                .width(width)
                .truncate()
                .selected_text(self.folder.display().to_string())
                .show_ui(ui, |ui| {
                    for p in std::iter::once(&self.folder)
                        .chain(self.cfg.recent_dirs.iter().filter(|p| *p != &self.folder))
                    {
                        if ui
                            .selectable_label(*p == self.folder, p.display().to_string())
                            .clicked()
                        {
                            selected = Some(p.clone());
                        }
                    }
                });
            if let Some(p) = selected {
                self.folder(p);
            }
            if ui.add_sized([98., 34.], btn("Duyệt…")).clicked()
                && let Some(p) = rfd::FileDialog::new()
                    .set_parent(self.window.as_ref())
                    .set_directory(&self.folder)
                    .pick_folder()
            {
                self.folder(p);
            }
        });
    }

    fn format_buttons(&mut self, ui: &mut Ui) {
        for (audio, name) in [(false, "Video MP4"), (true, "MP3")] {
            let button = if self.audio == audio {
                Button::new(RichText::new(name).size(14.).color(C::WHITE))
                    .min_size(vec2(0., 34.))
                    .fill(INK)
                    .corner_radius(6)
            } else {
                btn(name)
            };
            if ui.add(button).clicked() {
                self.audio = audio;
            }
        }
    }

    fn quality(&mut self, ui: &mut Ui) {
        ui.label(bold("Chất lượng", 16.));
        if self.audio {
            ui.label(quiet("Âm thanh MP3"));
        } else {
            ComboBox::from_id_salt("quality")
                .width(ui.available_width())
                .selected_text(
                    self.height
                        .map(|h| format!("Tối đa {h}p"))
                        .unwrap_or("Cao nhất".into()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.height, None, "Cao nhất");
                    for h in [2160, 1440, 1080, 720, 480, 360] {
                        ui.selectable_value(&mut self.height, Some(h), format!("Tối đa {h}p"));
                    }
                });
        }
    }

    fn download_button(&mut self, ui: &mut Ui, ctx: &Context) {
        let selection = match &self.preview {
            Some(PreviewView::Playlist(view)) => Some(view.selected.len()),
            _ => None,
        };
        let label = if let Some(count) = selection {
            format!("Tải {count} video đã chọn")
        } else if self.playlist {
            "Tải playlist".into()
        } else if self.audio {
            "Tải MP3".into()
        } else {
            "Tải video".into()
        };
        if ui
            .add_enabled_ui(!self.busy && selection != Some(0), |ui| {
                ui.add_sized(
                    [ui.available_width(), 46.],
                    Button::new(bold(&label, 18.).color(C::WHITE))
                        .fill(RED)
                        .corner_radius(7),
                )
            })
            .inner
            .clicked()
        {
            self.start(ctx, false);
        }
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        let Some(preview) = &mut self.preview else {
            return;
        };
        ui.add_space(8.);
        ui.separator();
        ui.add_space(6.);
        match preview {
            PreviewView::Video(info, image) => {
                ui.horizontal(|ui| {
                    if let Some(image) = image {
                        ui.add(Image::new(&*image).fit_to_exact_size(vec2(104., 78.)));
                    }
                    ui.vertical(|ui| {
                        let name = info.title.as_deref().unwrap_or("Video YouTube");
                        ui.add(Label::new(bold(name, 17.)).truncate())
                            .on_hover_text(name);
                        let mut details = Vec::new();
                        if let Some(channel) = info.channel.as_ref().or(info.uploader.as_ref()) {
                            details.push(channel.clone());
                        }
                        if info.duration.is_some() {
                            details.push(duration(info.duration));
                        }
                        if let Some(date) = info.upload_date.as_deref()
                            && let (Some(year), Some(month), Some(day)) =
                                (date.get(..4), date.get(4..6), date.get(6..8))
                        {
                            details.push(format!("{day}/{month}/{year}"));
                        }
                        if !details.is_empty() {
                            ui.label(quiet(&details.join(" · ")));
                        }
                    });
                });
            }
            PreviewView::Playlist(view) => {
                let name = view.info.title.as_deref().unwrap_or("Playlist YouTube");
                ui.add(Label::new(bold(name, 19.)).truncate())
                    .on_hover_text(name);
                let count = view.info.playlist_count.unwrap_or(view.info.entries.len());
                let selected = view.selected.len();
                let details = format!("{count} video · Đã chọn {selected}");
                let channel = view
                    .info
                    .channel
                    .as_deref()
                    .or(view.info.uploader.as_deref());
                let details = match channel {
                    Some(channel) => format!("{channel} · {details}"),
                    None => details,
                };
                ui.add(Label::new(quiet(&details)).truncate())
                    .on_hover_text(&details);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!self.busy && count != 0, btn("Chọn tất cả"))
                        .clicked()
                    {
                        view.select_all();
                        ui.ctx().request_repaint();
                    }
                    if ui
                        .add_enabled(!self.busy && selected != 0, btn("Bỏ chọn hết"))
                        .clicked()
                    {
                        view.selected.clear();
                        ui.ctx().request_repaint();
                    }
                });
                if view.info.entries.is_empty() {
                    ui.label(quiet("Playlist không có video hiển thị."));
                    return;
                }
                let stop = self.stop.load(Ordering::Relaxed);
                let active = view.active;
                let progress = self.progress;
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("playlist-items")
                    .max_height(150.)
                    .auto_shrink([false, true])
                    .show_rows(ui, 34., view.info.entries.len(), |ui, rows| {
                        for row in rows {
                            let index = row + 1;
                            let entry = view.info.entries[row].as_ref();
                            let unavailable =
                                entry.map_or(Some("Không khả dụng"), PlaylistEntry::unavailable);
                            let detail = if let Some(reason) = unavailable {
                                reason.into()
                            } else if view.saved.contains(&index) {
                                "Đã lưu".into()
                            } else if self.busy && active == Some(index) {
                                match progress {
                                    Some(p) => {
                                        format!("{:.0}% · {}", p * 100., self.progress_stream)
                                    }
                                    None => "Đang chuẩn bị…".into(),
                                }
                            } else if view.requested.contains(&index) {
                                if self.busy && active.is_none_or(|current| index > current) {
                                    "Chờ tải".into()
                                } else if stop {
                                    "Chưa tải".into()
                                } else {
                                    "Chưa lưu".into()
                                }
                            } else {
                                duration(entry.and_then(|entry| entry.duration))
                            };
                            let title = entry
                                .and_then(|entry| entry.title.as_deref())
                                .unwrap_or("Video không có tiêu đề");
                            ui.push_id(index, |ui| {
                                ui.horizontal(|ui| {
                                    let mut checked = view.selected.contains(&index);
                                    let width = if detail.is_empty() {
                                        ui.available_width()
                                    } else {
                                        (ui.available_width() - 153.).max(40.)
                                    };
                                    ui.allocate_ui_with_layout(
                                        vec2(width, 34.),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ui.set_width(width);
                                            ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                                            let response = ui
                                                .add_enabled_ui(
                                                    !self.busy && unavailable.is_none(),
                                                    |ui| {
                                                        ui.add(Checkbox::new(
                                                            &mut checked,
                                                            format!("{index}. {title}"),
                                                        ))
                                                    },
                                                )
                                                .inner
                                                .on_hover_text(title);
                                            if response.changed() {
                                                ui.ctx().request_repaint();
                                                if checked {
                                                    view.selected.insert(index);
                                                } else {
                                                    view.selected.remove(&index);
                                                }
                                            }
                                        },
                                    );
                                    if !detail.is_empty() {
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.add(Label::new(quiet(&detail)).truncate());
                                            },
                                        );
                                    }
                                });
                            });
                        }
                    });
            }
        }
    }

    fn settings(&mut self, ui: &mut Ui, ctx: &Context) {
        ui.horizontal(|ui| {
            ui.label(bold("Cài đặt", 34.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(quiet(concat!("Phiên bản ", env!("CARGO_PKG_VERSION"))));
            });
        });
        ui.add_space(12.);
        ui.label(bold("Tiện ích trình duyệt", 19.));
        ui.label(quiet("Sao chép đường dẫn, bật chế độ nhà phát triển trong Chrome hoặc Edge rồi chọn Load unpacked."));
        ui.horizontal_wrapped(|ui| {
            if ui.add(btn("Sao chép đường dẫn")).clicked() {
                match tools::extension(&self.root).and_then(|p| {
                    arboard::Clipboard::new()?.set_text(p.display().to_string())?;
                    Ok(())
                }) {
                    Ok(()) => self.report("Đã sao chép thư mục extension.".into(), false),
                    Err(e) => self.report(e.to_string(), true),
                }
            }
            if ui.add(btn("Mở thư mục")).clicked()
                && let Err(e) = tools::extension(&self.root).and_then(|p| tools::open_folder(&p))
            {
                self.report(e.to_string(), true);
            }
        });
        ui.add_space(7.);
        ui.horizontal_wrapped(|ui| {
            ui.label(quiet("Mở liên kết từ trình duyệt"));
            if ui.add(btn("Đăng ký ytdl://")).clicked() {
                match std::env::current_exe()
                    .map_err(anyhow::Error::from)
                    .and_then(|p| tools::register(&p))
                {
                    Ok(()) => self.report("Đã liên kết trình duyệt với ứng dụng.".into(), false),
                    Err(e) => self.report(e.to_string(), true),
                }
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.add_space(9.);
        ui.label(bold("Ứng dụng và công cụ", 19.));
        ui.horizontal_wrapped(|ui| {
            if ui.add(btn("Cập nhật ứng dụng")).clicked() {
                self.check_update(ctx, tools::UpdateKind::App);
            }
            if ui.add(btn("Cập nhật FFmpeg")).clicked() {
                self.check_update(ctx, tools::UpdateKind::Ffmpeg);
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.add_space(9.);
        ui.horizontal_wrapped(|ui| {
            ui.hyperlink_to(
                "Dự án trên GitHub",
                "https://github.com/btanh258/YouTubeDownloader",
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(btn("Gỡ ứng dụng")).clicked() {
                    self.confirmation = Some(Confirmation::Uninstall);
                }
            });
        });
    }
    fn show_confirmation(&mut self, ctx: &Context) {
        let Some(action) = &self.confirmation else {
            return;
        };
        let (title, description, cancel, accept) = action.copy();
        let dialog = Modal::new(Id::new("confirmation"))
            .backdrop_color(C::from_black_alpha(72))
            .frame(
                Frame::new()
                    .fill(C::WHITE)
                    .stroke(Stroke::new(1.0_f32, LINE))
                    .corner_radius(14)
                    .inner_margin(24)
                    .shadow(Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: C::from_black_alpha(36),
                    }),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 80.).clamp(180., 370.));
                ui.horizontal(|ui| {
                    ui.add(Image::new(&self.logo).fit_to_exact_size(vec2(30., 30.)));
                    ui.label(bold(title, 22.));
                });
                ui.add_space(5.);
                ui.add(Label::new(RichText::new(description).size(15.).color(MUTED)).wrap());
                ui.add_space(14.);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let primary = ui.add(
                        Button::new(bold(accept, 15.).color(C::WHITE))
                            .min_size(vec2(94., 37.))
                            .fill(RED)
                            .corner_radius(6),
                    );
                    let secondary = ui.add(btn(cancel).min_size(vec2(80., 37.)));
                    if primary.clicked() {
                        Some(true)
                    } else if secondary.clicked() {
                        Some(false)
                    } else {
                        None
                    }
                })
                .inner
            });
        let choice = dialog
            .inner
            .or_else(|| dialog.should_close().then_some(false));
        let Some(accept) = choice else {
            return;
        };
        let action = self.confirmation.take().unwrap();
        if !accept {
            if self.uninstall_launch {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }
        match action {
            Confirmation::Install(update) => self.begin(
                ctx,
                "Đang chuẩn bị cài đặt…",
                move |p, stop, n| {
                    let job = tools::Transfer {
                        stop: &stop,
                        note: &|s| download::send_note(&n, s),
                    };
                    let kind = update.kind;
                    let installed = update.install(&p, &job)?;
                    match (kind, installed) {
                        (tools::UpdateKind::App, _) => n(Event::Updated),
                        (tools::UpdateKind::Ffmpeg, true) => {
                            n(Event::Done("Đã cập nhật FFmpeg.".into()))
                        }
                        (tools::UpdateKind::Ffmpeg, false) => {
                            n(Event::Done("FFmpeg đang ở bản mới nhất.".into()))
                        }
                    }
                    Ok(())
                },
            ),
            Confirmation::Uninstall => match tools::uninstall(&self.root) {
                Ok(()) => ctx.send_viewport_cmd(ViewportCommand::Close),
                Err(e) => {
                    self.uninstall_launch = false;
                    self.report(e.to_string(), true);
                }
            },
            Confirmation::StopAndClose => {
                self.close_after_job = true;
                self.stop.store(true, Ordering::Relaxed);
                self.status = "Đang hủy…".into();
            }
        }
    }
    fn activity(&mut self, ui: &mut Ui) {
        if !self.title.is_empty() {
            ui.add(Label::new(bold(&self.title, 16.)).truncate())
                .on_hover_text(&self.title);
        }
        if let Some(progress) = self.progress {
            ui.horizontal(|ui| {
                ui.add(
                    ProgressBar::new(progress)
                        .desired_width(ui.available_width() - 46.)
                        .desired_height(10.)
                        .corner_radius(5)
                        .fill(RED),
                );
                ui.label(quiet(&format!("{:.0}%", progress * 100.)));
            });
        }
        let status = if self.error {
            RichText::new(&self.status).color(RED)
        } else {
            quiet(&self.status)
        };
        ScrollArea::vertical()
            .id_salt("activity-status")
            .max_height(56.)
            .auto_shrink([false, true])
            .show(ui, |ui| ui.label(status));
        if self.busy {
            if ui
                .add_enabled(!self.stop.load(Ordering::Relaxed), btn("Hủy"))
                .clicked()
            {
                self.stop.store(true, Ordering::Relaxed);
                self.status = "Đang hủy…".into();
            }
        } else if let Some(path) = self.last.clone() {
            ui.horizontal_wrapped(|ui| {
                if ui.add(btn("Mở tệp")).clicked()
                    && let Err(e) = tools::open_file(&path)
                {
                    self.report(e.to_string(), true);
                }
                if let Some(parent) = path.parent()
                    && ui.add(btn("Mở thư mục")).clicked()
                    && let Err(e) = tools::open_folder(parent)
                {
                    self.report(e.to_string(), true);
                }
            });
        }
    }
    pub fn update(&mut self, ctx: &Context) {
        self.events(ctx);
        if !self.busy && matches!(self.confirmation, Some(Confirmation::StopAndClose)) {
            self.confirmation = None;
        }
        if self.close_after_job && !self.busy {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if self.busy && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.close_after_job && !self.stop.load(Ordering::Relaxed) {
                self.confirmation = Some(Confirmation::StopAndClose);
            }
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(PAPER)
                    .inner_margin(Margin::symmetric(30, 18)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Image::new(&self.logo).fit_to_exact_size(vec2(34., 34.)));
                    ui.label(bold("YouTube Downloader", 19.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let t = if self.page == Page::Download {
                            "Cài đặt"
                        } else {
                            "Quay lại"
                        };
                        if ui.add_enabled(!self.busy, btn(t)).clicked() {
                            self.page = if self.page == Page::Download {
                                Page::Settings
                            } else {
                                Page::Download
                            };
                        }
                    });
                });
                ui.add_space(10.);
                ui.separator();
                ui.add_space(10.);
                TopBottomPanel::bottom("download-activity")
                    .frame(Frame::new().fill(PAPER).inner_margin(Margin {
                        top: 10,
                        ..Margin::ZERO
                    }))
                    .show_inside(ui, |ui| {
                        if self.page == Page::Download
                            && matches!(self.preview, Some(PreviewView::Playlist(_)))
                            && !self.busy
                        {
                            ui.horizontal(|ui| {
                                self.format_buttons(ui);
                                self.download_button(ui, ctx);
                            });
                            ui.add_space(3.);
                        }
                        self.activity(ui);
                    });
                ScrollArea::vertical()
                    .id_salt("page")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        match self.page {
                            Page::Download => {
                                self.form(ui, ctx);
                                if !matches!(self.preview, Some(PreviewView::Playlist(_))) {
                                    ui.add_space(18.);
                                    self.download_button(ui, ctx);
                                }
                            }
                            Page::Settings => {
                                ui.add_enabled_ui(!self.busy, |ui| self.settings(ui, ctx));
                            }
                        }
                        ui.add_space(12.);
                    });
            });
        self.show_confirmation(ctx);
    }
}
