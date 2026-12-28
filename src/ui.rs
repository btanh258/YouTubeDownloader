use crate::{
    browser::Incoming,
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

mod buttons;
mod cache;
mod guide;
use buttons::{Icon, Kind, button};
mod theme;
mod titlebar;

fn bold(s: &str, size: f32) -> RichText {
    RichText::new(s).font(FontId::new(size, FontFamily::Name("display".into())))
}
fn quiet(s: &str) -> RichText {
    RichText::new(s).size(14.).weak()
}
fn btn(s: &str) -> Button<'static> {
    Button::new(RichText::new(s.to_owned()).size(14.))
        .min_size(vec2(0., 34.))
        .corner_radius(8)
}
fn check<'a>(ui: &mut Ui, checked: &'a mut bool, label: impl IntoAtoms<'a>) -> Response {
    ui.scope(|ui| {
        let selected = *checked;
        let color = ui.visuals().hyperlink_color;
        let bg = ui.visuals().selection.bg_fill;
        let edge = ui.visuals().weak_text_color();
        let widgets = &mut ui.visuals_mut().widgets;
        for w in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            w.corner_radius = 4.into();
            if selected {
                w.bg_fill = bg;
                w.bg_stroke.color = color;
                w.fg_stroke = Stroke::new(2.0_f32, color);
            } else {
                w.bg_stroke.color = edge;
            }
        }
        ui.checkbox(checked, label)
    })
    .inner
}
fn setup(ctx: &Context) {
    // Windows supplies these fonts. Avoid shipping egui's four extra font files.
    let mut fonts = FontDefinitions::empty();
    let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into()))
        .join("Fonts");
    for (name, files) in [
        ("ui", ["segoeui.ttf", "arial.ttf", "tahoma.ttf"]),
        ("display", ["seguisb.ttf", "arialbd.ttf", "tahomabd.ttf"]),
    ] {
        if let Some(bytes) = files.iter().find_map(|f| std::fs::read(dir.join(f)).ok()) {
            fonts
                .font_data
                .insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    let regular: Vec<String> = ["ui", "display"]
        .into_iter()
        .filter(|n| fonts.font_data.contains_key(*n))
        .map(String::from)
        .collect();
    let mut display = regular.clone();
    display.reverse();
    fonts
        .families
        .insert(FontFamily::Proportional, regular.clone());
    fonts.families.insert(FontFamily::Monospace, regular);
    fonts
        .families
        .insert(FontFamily::Name("display".into()), display);
    ctx.set_fonts(fonts);
    theme::setup(ctx);
}
#[derive(PartialEq)]
enum Page {
    Download,
    Settings,
}
pub enum Launch {
    Download(Option<String>),
    Browser(Incoming),
    Updated,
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
            Self::Install(update) if matches!(update.kind, tools::UpdateKind::App) => (
                "Cập nhật bản portable?",
                format!("Phiên bản {} sẽ thay thế bản hiện tại trong cùng thư mục. Ứng dụng sẽ tự mở lại. Cấu hình và video của bạn được giữ nguyên.", update.version).into(),
                "Để sau", "Cập nhật",
            ),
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
                "Gỡ tệp EXE này, cấu hình và công cụ dùng chung của tài khoản Windows. Các video đã tải được giữ lại.".into(),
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
    info: Arc<PlaylistInfo>,
    selected: BTreeSet<usize>,
    requested: BTreeSet<usize>,
    saved: BTreeSet<usize>,
    active: Option<usize>,
}

impl PlaylistView {
    fn new(info: Arc<PlaylistInfo>) -> Self {
        let mut view = Self {
            info,
            selected: BTreeSet::new(),
            requested: BTreeSet::new(),
            saved: BTreeSet::new(),
            active: None,
        };
        if !view.info.mix {
            view.select_all();
        }
        view
    }

    fn append(&mut self, batch: PlaylistInfo) {
        let offset = self.info.entries.len();
        for (pos, row) in batch.entries.iter().enumerate() {
            if !self.info.mix
                && row
                    .as_ref()
                    .is_some_and(|entry| entry.unavailable().is_none())
            {
                self.selected.insert(offset + pos + 1);
            }
        }
        Arc::make_mut(&mut self.info).entries.extend(batch.entries);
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
    caption: Option<(Pos2, f32)>,
    root: PathBuf,
    cfg: Config,
    folder: PathBuf,
    url: String,
    audio: bool,
    height: Option<u32>,
    playlist: bool,
    preview: Option<PreviewView>,
    pending_preview: Option<cache::Key>,
    previews: cache::PreviewCache,
    notify: Notify,
    wake_pending: Arc<AtomicBool>,
    page: Page,
    guide: Option<guide::Guide>,
    status: String,
    title: String,
    error: bool,
    progress: Option<f32>,
    progress_stream: &'static str,
    last: Option<PathBuf>,
    busy: bool,
    stop: Arc<AtomicBool>,
    rx: mpsc::Receiver<Event>,
    close_after_job: bool,
    confirmation: Option<Confirmation>,
    uninstall_launch: bool,
    registered: bool,
    waiting: std::collections::VecDeque<Incoming>,
    received: Option<(Incoming, std::time::Instant)>,
}
fn worker_notifier(
    tx: mpsc::Sender<Event>,
    wake: Arc<dyn Fn() + Send + Sync>,
    pending: Arc<AtomicBool>,
) -> Notify {
    Arc::new(move |event| {
        if tx.send(event).is_ok() && !pending.swap(true, Ordering::AcqRel) {
            wake();
        }
    })
}

impl App {
    pub fn new(
        ctx: &Context,
        root: PathBuf,
        initial: Launch,
        wake: Arc<dyn Fn() + Send + Sync>,
        window: std::rc::Rc<egui_winit::winit::window::Window>,
    ) -> Self {
        setup(ctx);
        let cfg = Config::load(&root);
        let registered = tools::is_registered();
        let folder = cfg.folder();
        let (tx, rx) = mpsc::channel();
        let wake_pending = Arc::new(AtomicBool::new(false));
        let notify = worker_notifier(tx, wake, wake_pending.clone());

        let uninstall_launch = matches!(initial, Launch::Uninstall);
        let invalid = matches!(&initial, Launch::InvalidLink(_));
        let mut incoming = None;
        let (initial_url, status) = match initial {
            Launch::Updated => (
                None,
                format!("Đã cập nhật lên phiên bản {}.", env!("CARGO_PKG_VERSION")),
            ),
            Launch::Browser(req) => {
                incoming = Some(req);
                (Some(String::new()), "Sẵn sàng".into())
            }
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
        let mut app = Self {
            window,
            logo,
            caption: None,
            root,
            cfg,
            folder,
            url,
            audio: false,
            height: None,
            playlist,
            preview: None,
            pending_preview: None,
            previews: Default::default(),
            notify,
            wake_pending,
            page: Page::Download,
            guide: None,
            status,
            title: String::new(),
            error: invalid,
            progress: None,
            progress_stream: "",
            last: None,
            busy: false,
            stop: Default::default(),
            rx,
            close_after_job: false,
            confirmation: uninstall_launch.then_some(Confirmation::Uninstall),
            uninstall_launch,
            registered,
            waiting: Default::default(),
            received: None,
        };
        if let Some(req) = incoming {
            app.accept(req);
        }
        app
    }
    pub fn browser_link(&mut self, arg: &str) {
        match crate::browser::parse(&self.root, arg) {
            Ok(req) => self.accept(req),
            Err(e) if !self.busy => self.report(e.to_string(), true),
            Err(_) => {}
        }
    }
    fn accept(&mut self, req: Incoming) {
        if req.url.is_empty() || self.close_after_job {
            return;
        }
        if self
            .received
            .as_ref()
            .is_some_and(|(prev, t)| prev == &req && t.elapsed().as_secs() < 2)
            || self.waiting.contains(&req)
        {
            return;
        }
        self.received = Some((req.clone(), std::time::Instant::now()));
        if self.busy || self.confirmation.is_some() || !self.waiting.is_empty() {
            if self.waiting.len() < 50 {
                self.waiting.push_back(req);
            } else {
                self.report("Hàng chờ đã đủ 50 liên kết.".into(), true);
            }
        } else {
            self.open_request(req);
        }
    }
    fn open_request(&mut self, req: Incoming) {
        self.guide = None;
        self.page = Page::Download;
        self.playlist = req.preview();
        self.url = req.url;
        self.audio = req.audio;
        self.height = req.height;
        self.preview = None;
        self.pending_preview = None;
        self.last = None;
        self.title.clear();
        self.progress = None;
        self.report("Đã nhận liên kết từ trình duyệt.".into(), false);
        if self.playlist || req.quick {
            self.start(self.playlist);
        }
    }
    fn report(&mut self, s: String, error: bool) {
        self.status = s;
        self.error = error;
    }
    fn begin(
        &mut self,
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
        let notify = self.notify.clone();
        let root = self.root.clone();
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
    fn start(&mut self, preview: bool) {
        let url = match youtube_url(&self.url) {
            Ok(u) => u,
            Err(e) => {
                self.report(e.to_string(), true);
                return;
            }
        };
        let playlist = self.playlist || is_playlist_link(&url);
        let mix = playlist && crate::model::mix_url(&url).is_some();
        let preview = preview || (mix && !matches!(self.preview, Some(PreviewView::Playlist(_))));
        if preview {
            let key = (url.clone(), playlist);
            let refresh = matches!(self.preview, Some(PreviewView::Playlist(_)));
            self.last = None;
            self.title.clear();
            self.preview = self.previews.lookup(&key, refresh);
            if self.preview.is_some() {
                self.playlist = matches!(self.preview, Some(PreviewView::Playlist(_)));
                self.report("Đã lấy thông tin từ bộ nhớ đệm.".into(), false);
                return;
            }
            self.pending_preview = Some(key);
        }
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
        self.begin("Đang chuẩn bị…", move |p, stop, n| {
            download::run(&p, req, preview, stop, n)
        });
    }
    fn check_update(&mut self, kind: tools::UpdateKind) {
        self.begin(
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
    pub fn events(&mut self, ctx: &Context) -> bool {
        // Reset before draining so a concurrent send can always schedule the next pass.
        self.wake_pending.swap(false, Ordering::AcqRel);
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
                Event::Preview(Preview::Playlist(batch), _) => {
                    self.playlist = true;
                    if let Some(PreviewView::Playlist(view)) = &mut self.preview {
                        view.append(batch);
                    } else {
                        self.preview =
                            Some(PreviewView::Playlist(PlaylistView::new(Arc::new(batch))));
                    }
                    if let Some(PreviewView::Playlist(view)) = &self.preview {
                        self.status =
                            format!("Đã đọc {} mục trong playlist…", view.info.entries.len());
                    }
                }
                Event::Preview(Preview::Video(info), thumbnail) => {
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
                    self.preview = Some(PreviewView::Video(info, thumbnail));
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
                Event::Updated => return true,
                Event::Done(s) => {
                    let downloaded = self.pending_preview.is_none()
                        && self.last.is_some()
                        && !self.stop.load(Ordering::Relaxed);
                    if let Some(key) = self.pending_preview.take()
                        && let Some(view) = &self.preview
                        && !self.stop.load(Ordering::Relaxed)
                    {
                        self.previews.remember(key, view);
                    }
                    self.busy = false;
                    self.progress = None;
                    self.report(s, false);
                    if downloaded
                        && !self.close_after_job
                        && self.confirmation.is_none()
                        && let Some(next) = self.waiting.pop_front()
                    {
                        self.open_request(next);
                    }
                }
                Event::Error(s) => {
                    self.pending_preview = None;
                    self.busy = false;
                    self.progress = None;
                    self.report(s, true);
                }
                Event::Cancelled => {
                    self.pending_preview = None;
                    self.busy = false;
                    self.progress = None;
                    self.report("Đã hủy.".into(), false);
                }
            }
        }
        self.close_after_job && !self.busy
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
    fn form(&mut self, ui: &mut Ui) {
        ui.add_enabled_ui(!self.busy, |ui| self.link_controls(ui));
        self.preview_panel(ui);
        ui.add_enabled_ui(!self.busy, |ui| self.download_options(ui));
    }

    fn link_controls(&mut self, ui: &mut Ui) {
        let list = matches!(self.preview, Some(PreviewView::Playlist(_)));
        if !list {
            ui.label(bold("Tải xuống", 28.));
            ui.add_space(9.);
            ui.label(bold("Liên kết YouTube", 16.));
        } else if buttons::field_row(ui, "Làm mới", Icon::Refresh, |ui| {
            if is_playlist_link(&self.url) {
                ui.label(bold("Liên kết playlist", 16.));
            } else if check(ui, &mut self.playlist, "Tải playlist").changed() {
                self.preview = None;
                self.title.clear();
            }
        })
        .on_hover_text("Tải lại danh sách và chọn tất cả video khả dụng")
        .clicked()
        {
            self.start(true);
        }
        if buttons::field_row(ui, "Dán link", Icon::Paste, |ui| {
            let response = ui.add_sized(
                [ui.available_width(), 40.],
                TextEdit::singleline(&mut self.url)
                    .hint_text("Dán liên kết video hoặc playlist")
                    .margin(Margin::symmetric(12, 9)),
            );
            if response.changed() {
                self.playlist = is_playlist_link(&self.url);
                self.preview = None;
                self.title.clear();
                self.last = None;
                self.report("Sẵn sàng".into(), false);
            }
        })
        .clicked()
        {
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
        if !list {
            let label = if self.playlist {
                "Xem playlist"
            } else {
                "Xem thông tin"
            };
            if buttons::field_row(ui, label, Icon::Preview, |ui| {
                if is_playlist_link(&self.url) {
                    ui.label(quiet("Liên kết playlist"));
                } else if check(ui, &mut self.playlist, "Tải playlist").changed() {
                    self.preview = None;
                    self.title.clear();
                }
            })
            .clicked()
            {
                self.start(true);
            }
        }
    }

    fn download_options(&mut self, ui: &mut Ui) {
        // The completed-file actions and title take two extra footer rows.
        let compact = self.last.is_some() || matches!(self.preview, Some(PreviewView::Playlist(_)));
        ui.add_space(if compact { 2. } else { 10. });
        ui.separator();
        ui.add_space(if compact { 4. } else { 10. });
        ui.columns(2, |cols| {
            cols[0].label(bold("Định dạng", 16.));
            cols[0].horizontal(|ui| self.format_buttons(ui));
            self.quality(&mut cols[1]);
        });
        ui.add_space(if compact { 4. } else { 12. });
        ui.label(bold("Thư mục lưu", 16.));
        if buttons::field_row(ui, "Duyệt…", Icon::Folder, |ui| {
            let mut selected = None;
            ComboBox::from_id_salt("folder")
                .width(ui.available_width())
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
                })
                .response
                .on_hover_text(self.folder.display().to_string());
            if let Some(p) = selected {
                self.folder(p);
            }
        })
        .clicked()
            && let Some(p) = rfd::FileDialog::new()
                .set_parent(self.window.as_ref())
                .set_directory(&self.folder)
                .pick_folder()
        {
            self.folder(p);
        }
    }

    fn format_buttons(&mut self, ui: &mut Ui) {
        let gap = 6.;
        ui.spacing_mut().item_spacing.x = gap;
        let width = (ui.available_width() - gap) / 2.;
        let video = if width < 119. { "MP4" } else { "Video MP4" };
        for (audio, name, icon) in [(false, video, Icon::Video), (true, "MP3", Icon::Audio)] {
            let selected = self.audio == audio;
            let r = ui.add(button(name, icon, Kind::Format(selected), vec2(width, 40.)));
            if r.clicked() {
                self.audio = audio;
            }
        }
    }

    fn quality(&mut self, ui: &mut Ui) {
        ui.spacing_mut().interact_size.y = 40.;
        if self.audio {
            ui.label(bold("Nội dung", 16.));
            ui.horizontal(|ui| {
                ui.set_min_height(40.);
                ui.label(quiet("Chỉ lưu âm thanh"));
            });
        } else {
            ui.label(bold("Chất lượng", 16.));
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

    fn download_button(&mut self, ui: &mut Ui) {
        let selection = match &self.preview {
            Some(PreviewView::Playlist(view)) => Some(view.selected.len()),
            _ => None,
        };
        let label = if let Some(count) = selection {
            if count == 0 {
                "Chọn video để tải".into()
            } else if self.audio {
                format!("Tải {count} tệp MP3")
            } else {
                format!("Tải {count} video đã chọn")
            }
        } else if self.playlist && crate::model::mix_url(&self.url).is_some() {
            "Xem Mix và chọn video".into()
        } else if self.playlist {
            "Tải playlist".into()
        } else if self.audio {
            "Tải MP3".into()
        } else {
            "Tải video".into()
        };
        if ui
            .add_enabled_ui(!self.busy && selection != Some(0), |ui| {
                ui.add(button(
                    &label,
                    Icon::Download,
                    Kind::Primary,
                    vec2(ui.available_width(), 46.),
                ))
            })
            .inner
            .clicked()
        {
            self.start(false);
        }
    }

    fn preview_panel(&mut self, ui: &mut Ui) {
        let Some(preview) = &mut self.preview else {
            return;
        };
        ui.add_space(4.);
        ui.separator();
        ui.add_space(3.);
        match preview {
            PreviewView::Video(info, image) => {
                ui.horizontal(|ui| {
                    let has_image = image.is_some();
                    if let Some(image) = image {
                        ui.add(
                            Image::new(&*image)
                                .fit_to_exact_size(vec2(120., 90.))
                                .corner_radius(8),
                        );
                    }
                    ui.vertical(|ui| {
                        if has_image {
                            ui.add_space(18.);
                        }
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
                            let details = details.join(" · ");
                            ui.add(Label::new(quiet(&details)).truncate())
                                .on_hover_text(details);
                        }
                    });
                });
            }
            PreviewView::Playlist(view) => {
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
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(!self.busy && selected != 0, btn("Bỏ chọn hết"))
                            .clicked()
                        {
                            view.selected.clear();
                            ui.ctx().request_repaint();
                        }
                        if ui
                            .add_enabled(!self.busy && count != 0, btn("Chọn tất cả"))
                            .clicked()
                        {
                            view.select_all();
                            ui.ctx().request_repaint();
                        }
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.spacing_mut().item_spacing.y = 2.;
                            let name = view.info.title.as_deref().unwrap_or("Playlist YouTube");
                            ui.add(Label::new(bold(name, 18.)).truncate())
                                .on_hover_text(name);
                            let compact = format!("{count} video · Đã chọn {selected}");
                            let subtitle = if ui.available_width() < 270. {
                                &compact
                            } else {
                                &details
                            };
                            ui.add(Label::new(quiet(subtitle)).truncate())
                                .on_hover_text(&details);
                        });
                    });
                });
                if view.info.entries.is_empty() {
                    ui.label(quiet("Playlist không có video hiển thị."));
                    return;
                }
                let stop = self.stop.load(Ordering::Relaxed);
                let active = view.active;
                let progress = self.progress;
                ui.separator();
                // Leave room for the format, quality and folder fields, then
                // fit whole rows so the last checkbox is not cut in half.
                let gap = ui.spacing().item_spacing.y;
                let pitch = 34. + gap;
                let rows = ((ui.available_height() - 177. + gap) / pitch)
                    .floor()
                    .max(2.);
                ScrollArea::vertical()
                    .id_salt("playlist-items")
                    .max_height(rows * pitch - gap)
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
                                        (ui.available_width()
                                            - if detail.contains(':') { 72. } else { 148. })
                                        .max(40.)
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
                                                        check(
                                                            ui,
                                                            &mut checked,
                                                            format!("{index}. {title}"),
                                                        )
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

    fn settings(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(bold("Cài đặt", 25.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(quiet(concat!("Portable · ", env!("CARGO_PKG_VERSION"))));
            });
        });
        ui.add_space(12.);
        ui.label(bold("Tiện ích trình duyệt", 19.));
        ui.label(quiet("Chrome hoặc Edge · Bật chế độ nhà phát triển, chọn Load unpacked và dán đường dẫn. Sau khi cập nhật, chọn Reload rồi tải lại các thẻ YouTube."));
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(button(
                    "Sao chép đường dẫn",
                    Icon::Copy,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
            {
                match tools::extension(&self.root).and_then(|p| {
                    arboard::Clipboard::new()?.set_text(p.display().to_string())?;
                    Ok(())
                }) {
                    Ok(()) => self.report("Đã sao chép đường dẫn tiện ích.".into(), false),
                    Err(e) => self.report(e.to_string(), true),
                }
            }
            if ui
                .add(button(
                    "Mở thư mục",
                    Icon::Folder,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
                && let Err(e) = tools::extension(&self.root).and_then(|p| tools::open_folder(&p))
            {
                self.report(e.to_string(), true);
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.add_space(9.);
        ui.label(bold("Tích hợp với Windows", 19.));
        ui.label(quiet(
            "Chỉ đăng ký ytdl:// nếu bạn muốn mở ứng dụng từ trình duyệt.",
        ));
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(button(
                    if self.registered {
                        "Gỡ liên kết ytdl://"
                    } else {
                        "Đăng ký ytdl://"
                    },
                    Icon::Open,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
            {
                let result = if self.registered {
                    tools::unregister()
                } else {
                    std::env::current_exe()
                        .map_err(anyhow::Error::from)
                        .and_then(|p| tools::register(&p))
                };
                self.registered = tools::is_registered();
                match result {
                    Ok(()) => self.report(
                        if self.registered {
                            "Đã liên kết trình duyệt với ứng dụng."
                        } else {
                            "Đã gỡ liên kết trình duyệt."
                        }
                        .into(),
                        false,
                    ),
                    Err(e) => self.report(e.to_string(), true),
                }
            }
            if ui
                .add(button(
                    "Tạo lối tắt Desktop",
                    Icon::Open,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
            {
                self.begin("Đang tạo lối tắt…", |_, _, notify| {
                    crate::portable::shortcut()?;
                    notify(Event::Done("Đã tạo lối tắt trên Desktop.".into()));
                    Ok(())
                });
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.add_space(9.);
        ui.label(bold("Ứng dụng và công cụ", 19.));
        ui.label(quiet(
            "Bản mới thay thế tệp EXE tại chỗ. Dữ liệu được lưu riêng theo tài khoản Windows.",
        ));
        ui.add_space(4.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(button(
                    "Cập nhật ứng dụng",
                    Icon::Refresh,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
            {
                self.check_update(tools::UpdateKind::App);
            }
            if ui
                .add(button(
                    "Cập nhật FFmpeg",
                    Icon::Refresh,
                    Kind::Normal,
                    vec2(0., 38.),
                ))
                .clicked()
            {
                self.check_update(tools::UpdateKind::Ffmpeg);
            }
        });
        ui.add_space(12.);
        ui.separator();
        ui.add_space(9.);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(button(
                    "Mở dữ liệu",
                    Icon::Folder,
                    Kind::Normal,
                    vec2(0., 34.),
                ))
                .on_hover_text(self.root.display().to_string())
                .clicked()
                && let Err(e) = tools::open_folder(&self.root)
            {
                self.report(e.to_string(), true);
            }
            ui.hyperlink_to(
                "Dự án trên GitHub",
                "https://github.com/btanh258/YouTubeDownloader",
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(btn("Gỡ ứng dụng").frame_when_inactive(false))
                    .clicked()
                {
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
        let style = ctx.style();
        let dialog = Modal::new(Id::new("confirmation"))
            .backdrop_color(C::from_black_alpha(if style.visuals.dark_mode {
                145
            } else {
                72
            }))
            .frame(
                Frame::new()
                    .fill(style.visuals.window_fill)
                    .stroke(style.visuals.window_stroke)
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
                ui.add(Label::new(RichText::new(description).size(15.).weak()).wrap());
                ui.add_space(14.);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let primary = ui.add(
                        Button::new(bold(accept, 15.).color(C::WHITE))
                            .min_size(vec2(100., 38.))
                            .fill(theme::action(ui))
                            .stroke(Stroke::NONE)
                            .corner_radius(8),
                    );
                    let secondary = ui.add(btn(cancel).min_size(vec2(100., 38.)));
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
            Confirmation::Install(update) => {
                self.begin("Đang chuẩn bị cài đặt…", move |p, stop, n| {
                    let job = tools::Transfer {
                        stop: &stop,
                        note: &|s| download::send_note(&n, s),
                    };
                    let kind = update.kind;
                    let installed = update.install(&p, &job).map_err(|e|{
                        if e.is::<tools::Cancelled>() || matches!(kind,tools::UpdateKind::Ffmpeg){return e;}
                        if e.downcast_ref::<std::io::Error>().is_some() && e.chain().count()==1{
                            return anyhow::anyhow!("Không thể tải hoặc ghi bản cập nhật. Kiểm tra mạng và quyền ghi thư mục EXE.");
                        }
                        anyhow::anyhow!("{e}")
                    })?;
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
                })
            }
            Confirmation::Uninstall => match crate::portable::uninstall(&self.root) {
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
        if !self.waiting.is_empty() {
            ui.horizontal(|ui| {
                ui.label(quiet(&format!(
                    "Đang chờ · {} liên kết",
                    self.waiting.len()
                )));
                if !self.busy
                    && ui.button("Mở tiếp").clicked()
                    && let Some(next) = self.waiting.pop_front()
                {
                    self.open_request(next);
                }
                if ui.button("Xóa hàng chờ").clicked() {
                    self.waiting.clear();
                }
            });
        }
        if self.page == Page::Download && !self.title.is_empty() {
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
                        .fill(ui.visuals().hyperlink_color),
                );
                ui.label(quiet(&format!("{:.0}%", progress * 100.)));
            });
        }
        if !self.busy && (self.last.is_none() || self.page == Page::Settings) {
            self.status_line(ui);
            return;
        }
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.busy {
                    if ui
                        .add_enabled(
                            !self.stop.load(Ordering::Relaxed),
                            btn("Hủy").min_size(vec2(90., 38.)),
                        )
                        .clicked()
                    {
                        self.stop.store(true, Ordering::Relaxed);
                        self.status = "Đang hủy…".into();
                    }
                } else if self.page == Page::Download
                    && let Some(path) = self.last.clone()
                {
                    if let Some(parent) = path.parent()
                        && ui
                            .add(button(
                                "Mở thư mục",
                                Icon::Folder,
                                Kind::Normal,
                                vec2(0., 38.),
                            ))
                            .clicked()
                        && let Err(e) = tools::open_folder(parent)
                    {
                        self.report(e.to_string(), true);
                    }
                    if ui
                        .add(button("Mở tệp", Icon::Open, Kind::Normal, vec2(0., 38.)))
                        .clicked()
                        && let Err(e) = tools::open_file(&path)
                    {
                        self.report(e.to_string(), true);
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    if self.error {
                        self.status_line(ui);
                    } else {
                        ui.add(Label::new(quiet(&self.status)).truncate())
                            .on_hover_text(&self.status);
                    }
                });
            });
        });
    }
    fn status_line(&self, ui: &mut Ui) {
        let status = if self.error {
            RichText::new(&self.status).color(ui.visuals().error_fg_color)
        } else {
            quiet(&self.status)
        };
        ScrollArea::vertical()
            .id_salt("activity-status")
            .max_height(52.)
            .auto_shrink([false, true])
            .show(ui, |ui| ui.add(Label::new(status).wrap()));
    }
    pub fn update(&mut self, ctx: &Context) {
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
        if self.confirmation.is_none() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
                self.guide.get_or_insert_default();
            }
            if let Some(guide) = &mut self.guide
                && guide.close_requested(ctx)
            {
                self.guide = None;
            }
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(Margin::symmetric(
                        if ctx.content_rect().width() < 560. {
                            18
                        } else {
                            28
                        },
                        14,
                    )),
            )
            .show(ctx, |ui| {
                self.titlebar(ui);
                ui.add_space(5.);
                ui.separator();
                ui.add_space(9.);
                if let Some(guide) = &mut self.guide {
                    let status = self.busy.then_some(self.status.as_str());
                    if guide.show(ui, status, self.confirmation.is_none()) {
                        self.guide = None;
                        self.page = Page::Download;
                    }
                    return;
                }
                let bottom = ui.available_rect_before_wrap().bottom();
                let footer = TopBottomPanel::bottom("download-activity")
                    .show_separator_line(self.busy || self.page == Page::Settings)
                    .frame(
                        Frame::new()
                            .fill(ui.visuals().panel_fill)
                            .inner_margin(Margin {
                                top: 10,
                                ..Margin::ZERO
                            }),
                    )
                    .show_inside(ui, |ui| {
                        if self.page == Page::Download && !self.busy {
                            self.download_button(ui);
                            ui.add_space(3.);
                        }
                        self.activity(ui);
                    });
                // The panel starts with the previous frame's height. Resolve changes
                // before presenting, even if the worker sent its final event.
                if (footer.response.rect.bottom() - bottom).abs() > 1. {
                    ctx.request_discard("download footer resized");
                }
                ScrollArea::vertical()
                    .id_salt(("page", self.page == Page::Settings))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.page {
                        Page::Download => self.form(ui),
                        Page::Settings => {
                            ui.add_enabled_ui(!self.busy, |ui| self.settings(ui));
                        }
                    });
            });
        self.show_confirmation(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn mix_selection_is_explicit_across_batches() {
        let batch = |mix| PlaylistInfo {
            mix,
            entries: vec![Some(
                serde_json::from_str(r#"{"id":"jNQXAC9IVRw"}"#).unwrap(),
            )],
            ..Default::default()
        };
        let mut view = PlaylistView::new(Arc::new(batch(true)));
        view.append(batch(true));
        assert!(view.items().is_empty());
        view.selected.insert(2);
        assert_eq!(view.items()[0].index, 2);
        let regular = PlaylistView::new(Arc::new(batch(false)));
        assert_eq!(regular.items()[0].index, 1);
    }

    #[test]
    fn one_wakeup_per_burst_preserves_every_event() {
        let count = Arc::new(AtomicUsize::new(0));
        let counter = count.clone();
        let pending = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let notify = worker_notifier(
            tx,
            Arc::new(move || {
                counter.fetch_add(1, Ordering::Relaxed);
            }),
            pending.clone(),
        );
        for i in 0..100 {
            notify(Event::Percent(i as f32 / 100.0, "tệp"));
        }
        assert_eq!(count.load(Ordering::Relaxed), 1);
        pending.swap(false, Ordering::AcqRel);
        assert_eq!(rx.try_iter().count(), 100);
        notify(Event::Done("ok".into()));
        assert_eq!(count.load(Ordering::Relaxed), 2);
        assert!(matches!(rx.try_recv(), Ok(Event::Done(_))));
    }
}
