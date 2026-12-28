//! Offline guide. Keep the text searchable without loading any screenshots.
mod content;

use super::{Icon, Kind, bold, button, quiet, theme};
use content::{Block, LOAD, Photo, TOPICS};
use egui::*;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Guide {
    current: usize,
    query: String,
    results: Vec<Hit>,
    audio: bool,
    chrome: bool,
    question: Option<usize>,
    copied: Option<Instant>,
    image: Option<TextureHandle>,
    zoom: bool,
    reset_scroll: bool,
    reveal_answer: bool,
}

#[derive(Debug, Clone, Copy)]
struct Hit {
    index: usize,
    audio: bool,
    question: Option<usize>,
}

fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| {
            Some(match c {
                'á' | 'à' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ấ'
                | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' => 'a',
                'đ' => 'd',
                'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => {
                    'e'
                }
                'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' => 'i',
                'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ớ'
                | 'ờ' | 'ở' | 'ỡ' | 'ợ' => 'o',
                'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
                    'u'
                }
                'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
                '\u{0300}'..='\u{036f}' | '*' => return None,
                _ => c,
            })
        })
        .collect()
}

fn find(query: &str) -> Vec<Hit> {
    let query = fold(query.trim());
    if query.is_empty() {
        return vec![];
    }
    let matches = |s: &str| query.split_whitespace().all(|w| s.contains(w));
    let mut hits = Vec::new();
    for (index, topic) in TOPICS.iter().enumerate() {
        let heading = fold(&format!("{} {}", topic.name, topic.title));
        let mut full = heading.clone() + " " + &fold(topic.keywords);
        let mut question = None;
        let mut alternate_only = false;
        for (i, block) in topic
            .blocks
            .iter()
            .chain(topic.alternate.unwrap_or_default())
            .enumerate()
        {
            let text = match block {
                Block::Intro(t) | Block::Tip(t) => fold(t),
                Block::Step(h, t) | Block::Question(h, t) => fold(&format!("{h} {t}")),
                Block::Address => fold(LOAD),
                Block::Pictures(_) => continue,
            };
            if matches!(block, Block::Question(..)) && matches(&text) && question.is_none() {
                question = Some(i);
            }
            if i == topic.blocks.len() {
                alternate_only = !matches(&full);
            }
            full.push(' ');
            full.push_str(&text);
        }
        if matches(&full) {
            let audio = topic.alternate.is_some()
                && (alternate_only
                    || ["mp3", "am thanh", "audio", "nhac", "nghe"]
                        .iter()
                        .any(|w| query.contains(w)));
            let priority = if matches(&heading) || audio {
                0
            } else if question.is_some() || full.contains(&query) {
                1
            } else {
                2
            };
            hits.push((
                priority,
                Hit {
                    index,
                    audio,
                    question,
                },
            ));
        }
    }
    hits.sort_by_key(|(rank, _)| *rank);
    hits.into_iter().map(|(_, hit)| hit).collect()
}

fn paragraph(ui: &mut Ui, text: &str) {
    let mut job = text::LayoutJob::default();
    for (i, part) in text.split('*').enumerate() {
        let (font_id, color) = if i % 2 == 1 {
            (
                FontId::new(14.5, FontFamily::Name("display".into())),
                ui.visuals().text_color(),
            )
        } else {
            (FontId::proportional(14.5), ui.visuals().weak_text_color())
        };
        job.append(
            part,
            0.,
            TextFormat {
                font_id,
                color,
                line_height: Some(21.),
                ..Default::default()
            },
        );
    }
    ui.add(Label::new(job).wrap());
}

fn step(ui: &mut Ui, index: usize, heading: &str, description: &str) {
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(25.), Sense::hover());
        ui.painter()
            .circle_filled(r.center(), 12.5, ui.visuals().selection.bg_fill);
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            index.to_string(),
            FontId::proportional(14.),
            ui.visuals().hyperlink_color,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 3.;
            ui.label(bold(heading, 16.));
            paragraph(ui, description);
        });
    });
}

fn tip(ui: &mut Ui, text: &str) {
    Frame::new()
        .inner_margin(Margin::symmetric(13, 11))
        .fill(ui.visuals().widgets.hovered.bg_fill)
        .corner_radius(8)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(18.), Sense::hover());
                Icon::Info.paint(
                    ui.painter(),
                    r.translate(vec2(0., 2.)),
                    ui.visuals().weak_text_color(),
                );
                paragraph(ui, text);
            });
        });
}

impl Guide {
    pub(super) fn close_requested(&mut self, ctx: &Context) -> bool {
        if self.image.is_some()
            || Popup::is_any_open(ctx)
            || !ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            return false;
        }
        if self.query.is_empty() {
            return true;
        }
        self.query.clear();
        self.results.clear();
        self.reset_scroll = true;
        false
    }
    fn go(&mut self, index: usize) {
        self.current = index;
        self.reveal_answer = false;
        self.copied = None;
        self.query.clear();
        self.results.clear();
        self.reset_scroll = true;
        self.question =
            matches!(TOPICS[index].blocks.first(), Some(Block::Question(..))).then_some(0);
    }
    fn open_hit(&mut self, hit: Hit) {
        let chrome = fold(&self.query).contains("chrome");
        self.go(hit.index);
        self.audio = hit.audio;
        self.chrome = chrome;
        self.question = hit.question.or(self.question);
        self.reveal_answer = hit.question.is_some();
    }
    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(bold("Hướng dẫn", 28.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let w = ui.available_width().min(275.);
                let r = ui.add_sized(
                    vec2(w, 38.),
                    TextEdit::singleline(&mut self.query)
                        .hint_text("Tìm trong hướng dẫn")
                        .char_limit(100)
                        .margin(Margin {
                            left: 37,
                            right: 28,
                            top: 8,
                            bottom: 8,
                        }),
                );
                let icon =
                    Rect::from_center_size(r.rect.left_center() + vec2(19., 0.), Vec2::splat(18.));
                Icon::Search.paint(ui.painter(), icon, ui.visuals().weak_text_color());
                if self.image.is_none()
                    && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F))
                {
                    r.request_focus();
                }
                if !self.query.is_empty() {
                    let area = Rect::from_center_size(
                        r.rect.right_center() - vec2(16., 0.),
                        Vec2::splat(25.),
                    );
                    let clear = ui
                        .interact(area, ui.id().with("clear"), Sense::click())
                        .on_hover_text("Xóa tìm kiếm");
                    ui.painter().text(
                        area.center(),
                        Align2::CENTER_CENTER,
                        "×",
                        FontId::proportional(19.),
                        ui.visuals().text_color(),
                    );
                    if clear.clicked() {
                        self.query.clear();
                        r.request_focus();
                    }
                }
                if r.changed() || self.query.is_empty() && !self.results.is_empty() {
                    self.results = find(&self.query);
                    self.reset_scroll = true;
                }
                if r.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && let Some(hit) = self.results.first().copied()
                {
                    self.open_hit(hit);
                }
            });
        });
    }

    fn navigation(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 5.;
        for (i, t) in TOPICS.iter().enumerate() {
            if i == TOPICS.len() - 1 {
                ui.add_space(3.);
                ui.separator();
                ui.add_space(3.);
            }
            if ui
                .add(button(
                    t.name,
                    t.icon,
                    Kind::Guide(self.current == i && self.query.trim().is_empty()),
                    vec2(ui.available_width(), 42.),
                ))
                .clicked()
            {
                self.go(i);
            }
        }
    }
    fn compact_navigation(&mut self, ui: &mut Ui) {
        ComboBox::from_id_salt("guide-topic")
            .width(ui.available_width())
            .selected_text(TOPICS[self.current].name)
            .show_ui(ui, |ui| {
                for (i, t) in TOPICS.iter().enumerate() {
                    if ui.selectable_label(i == self.current, t.name).clicked() {
                        self.go(i);
                    }
                }
            });
    }

    fn results(&mut self, ui: &mut Ui) {
        ui.label(bold("Kết quả tìm kiếm", 21.));
        if self.results.is_empty() {
            paragraph(
                ui,
                "Chưa tìm thấy chủ đề phù hợp. Thử “MP3”, “playlist” hoặc “Edge”.",
            );
        }
        for hit in self.results.iter().copied() {
            let topic = &TOPICS[hit.index];
            let title = match hit.question.and_then(|i| topic.blocks.get(i)) {
                Some(Block::Question(title, _)) => title,
                _ => topic.title,
            };
            if ui
                .add(button(
                    title,
                    topic.icon,
                    Kind::Guide(false),
                    vec2(ui.available_width(), 42.),
                ))
                .clicked()
            {
                self.open_hit(hit);
                break;
            }
        }
    }

    fn variants(&mut self, ui: &mut Ui, formats: bool) {
        let (labels, value) = if formats {
            (["Video MP4", "Âm thanh MP3"], &mut self.audio)
        } else {
            (["Microsoft Edge", "Google Chrome"], &mut self.chrome)
        };
        ui.horizontal(|ui| {
            let w = (ui.available_width() - ui.spacing().item_spacing.x) * 0.5;
            for (i, label) in labels.into_iter().enumerate() {
                let selected = *value == (i == 1);
                let r = if formats {
                    ui.add(button(
                        label,
                        if i == 0 { Icon::Video } else { Icon::Audio },
                        Kind::Format(selected),
                        vec2(w, 38.),
                    ))
                } else {
                    let mut b = Button::new(bold(label, 14.)).min_size(vec2(w, 38.));
                    if selected {
                        let v = ui.visuals();
                        b = Button::new(bold(label, 14.).color(v.hyperlink_color))
                            .min_size(vec2(w, 38.))
                            .fill(v.selection.bg_fill)
                            .stroke(v.selection.stroke);
                    }
                    ui.add(b)
                };
                if r.clicked() {
                    *value = i == 1;
                    self.copied = None;
                    self.reset_scroll = true;
                }
            }
        });
    }
    fn address(&mut self, ui: &mut Ui) {
        let address = if self.chrome {
            "chrome://extensions"
        } else {
            "edge://extensions"
        };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.;
            Frame::new()
                .fill(ui.visuals().window_fill)
                .stroke(ui.visuals().window_stroke)
                .corner_radius(8)
                .inner_margin(Margin::symmetric(9, 1))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(address);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let copied = self
                                .copied
                                .is_some_and(|time| time.elapsed() < Duration::from_secs(2));
                            if ui
                                .add(button(
                                    if copied { "Đã chép" } else { "Sao chép" },
                                    Icon::Copy,
                                    Kind::Link,
                                    vec2(0., 34.),
                                ))
                                .clicked()
                            {
                                ui.ctx().copy_text(address.into());
                                self.copied = Some(Instant::now());
                                ui.ctx().request_repaint_after(Duration::from_secs(2));
                            }
                        });
                    });
                });
            paragraph(ui, LOAD);
        });
    }

    fn article(&mut self, ui: &mut Ui) {
        let topic = &TOPICS[self.current];
        ui.spacing_mut().item_spacing.y = 7.;
        ui.label(bold(topic.title, 21.));
        if topic.alternate.is_some() {
            self.variants(ui, true);
        } else if self.current == 3 {
            self.variants(ui, false);
        }
        let blocks = if self.audio {
            topic.alternate.unwrap_or(topic.blocks)
        } else {
            topic.blocks
        };
        let mut n = 0;
        for (i, &block) in blocks.iter().enumerate() {
            match block {
                Block::Intro(text) => paragraph(ui, text),
                Block::Step(title, text) => {
                    ui.add_space(8.);
                    n += 1;
                    let title = match title {
                        "Nạp tiện ích" if self.chrome => "Nạp tiện ích vào Chrome",
                        "Nạp tiện ích" => "Nạp tiện ích vào Edge",
                        _ => title,
                    };
                    step(ui, n, title, text);
                }
                Block::Tip(text) => {
                    ui.add_space(7.);
                    tip(ui, text);
                }
                Block::Address => {
                    ui.indent("address", |ui| self.address(ui));
                }
                Block::Question(title, text) => {
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.separator();
                    let expanded = self.question == Some(i);
                    let row = CollapsingHeader::new(bold(title, 14.5))
                        .id_salt((self.current, i))
                        .open(Some(expanded))
                        .show(ui, |ui| paragraph(ui, text));
                    if expanded
                        && self.reveal_answer
                        && let Some(body) = row.body_response
                    {
                        ui.scroll_to_rect(
                            row.header_response.rect.union(body.rect),
                            Some(Align::Min),
                        );
                        self.reveal_answer = false;
                    }
                    if row.header_response.clicked() {
                        self.reveal_answer = !expanded;
                        self.question = if expanded { None } else { Some(i) };
                    }
                }
                Block::Pictures(pics) => {
                    ui.horizontal_wrapped(|ui| {
                        for &(photo, label) in pics {
                            if ui
                                .add(button(label, Icon::Photo, Kind::Link, vec2(0., 34.)))
                                .clicked()
                            {
                                self.open_photo(ui, photo);
                            }
                        }
                    });
                }
            }
        }
    }
    fn open_photo(&mut self, ui: &Ui, photo: Photo) {
        if let Ok(pic) = image::load_from_memory(photo.bytes(ui.visuals().dark_mode)) {
            let rgba = pic.into_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            self.image = Some(ui.ctx().load_texture(
                "guide-picture",
                ColorImage::from_rgba_unmultiplied(size, &rgba),
                TextureOptions::LINEAR,
            ));
            self.zoom = false;
        }
    }
    fn photo(&mut self, ctx: &Context) {
        let Some(texture) = &self.image else { return };
        let available = ctx.content_rect().size() - vec2(54., 112.);
        let original = texture.size_vec2();
        let fit = (available / original).min_elem().min(1.);
        let modal = Modal::new(Id::new("guide-photo")).show(ctx, |ui| {
            ui.set_width(available.x);
            ui.set_height(available.y + 43.);
            ui.horizontal(|ui| {
                if ui
                    .add(button(
                        if self.zoom { "Thu nhỏ" } else { "Phóng to" },
                        Icon::Search,
                        Kind::Normal,
                        vec2(0., 36.),
                    ))
                    .clicked()
                {
                    self.zoom = !self.zoom;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Đóng ảnh").clicked() {
                        ui.close();
                    }
                });
            });
            if self.zoom {
                ScrollArea::both()
                    .id_salt("guide-zoom")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.image((texture.id(), original * 1.5));
                    });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.image((texture.id(), original * fit));
                });
            }
        });
        if modal.should_close() {
            self.image = None;
        }
    }

    fn footer(&mut self, ui: &mut Ui, status: Option<&str>) -> bool {
        let next = self.current + 1;
        let label = TOPICS.get(next).map_or_else(
            || "Về màn hình tải".to_string(),
            |t| format!("Tiếp theo · {}", t.name),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let id = Id::new("next-icon");
            let btn = Button::new((
                bold(&label, 14.).color(Color32::WHITE),
                Atom::custom(id, Vec2::splat(17.)),
            ))
            .min_size(vec2(0., 40.))
            .fill(theme::action(ui))
            .stroke(Stroke::NONE)
            .corner_radius(8);
            let out = btn.atom_ui(ui);
            if let Some(rect) = out.rect(id) {
                Icon::Next.paint(ui.painter(), rect, Color32::WHITE);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                if let Some(text) = status {
                    ui.add(Label::new(quiet(text)).truncate());
                } else if ui.available_width() > 140. {
                    // Keep the keycap independent of the footer row height.
                    let (key, _) = ui.allocate_exact_size(vec2(25., 22.), Sense::hover());
                    ui.painter().rect(
                        key,
                        4,
                        ui.visuals().window_fill,
                        ui.visuals().window_stroke,
                        StrokeKind::Inside,
                    );
                    ui.painter().text(
                        key.center(),
                        Align2::CENTER_CENTER,
                        "F1",
                        FontId::proportional(12.),
                        ui.visuals().weak_text_color(),
                    );
                    ui.label(quiet("Mở hướng dẫn"));
                }
            });
            if out.response.clicked() {
                if next == TOPICS.len() {
                    return true;
                }
                self.go(next);
            }
            false
        })
        .inner
    }

    pub(super) fn show(&mut self, ui: &mut Ui, status: Option<&str>, allow_modal: bool) -> bool {
        self.header(ui);
        ui.add_space(11.);
        let compact = ui.available_width() < 560. || ui.available_height() < 438.;
        if compact {
            self.compact_navigation(ui);
        }
        let size = vec2(ui.available_width(), (ui.available_height() - 79.).max(40.));
        let (mut area, _) = ui.allocate_exact_size(size, Sense::hover());
        if !compact {
            let mut nav = area;
            nav.set_width(166.);
            ui.scope_builder(UiBuilder::new().max_rect(nav), |ui| self.navigation(ui));
            ui.painter().vline(
                nav.right() + 14.,
                area.y_range(),
                ui.visuals().widgets.noninteractive.bg_stroke,
            );
            area.min.x += 204.;
        }
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            let mut scroll = ScrollArea::vertical()
                .id_salt("guide-article")
                .auto_shrink([false, false]);
            if std::mem::take(&mut self.reset_scroll) {
                scroll = scroll.vertical_scroll_offset(0.);
            }
            scroll.show(ui, |ui| {
                ui.set_width(ui.available_width());
                if self.query.trim().is_empty() {
                    self.article(ui);
                } else {
                    self.results(ui);
                }
            });
        });
        ui.add_space(8.);
        ui.separator();
        if allow_modal {
            self.photo(ui.ctx());
        }
        self.footer(ui, status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_vietnamese_topics_and_answers() {
        assert_eq!(fold("Đường DẪN"), "duong dan");
        assert_eq!(fold("thu\u{031b} mu\u{0323}c"), "thu muc");
        assert!(find("   ").is_empty());
        assert!(find("xyzxyz").is_empty());
        assert_eq!(find("thu muc luu")[0].index, 4);
        assert_eq!(find("playlist")[0].index, 2);
        let hit = find("menu chuot phai")[0];
        assert_eq!((hit.index, hit.question), (6, Some(2)));
        for q in ["mp3", "Âm thanh", "am thanh", "chuyen doi"] {
            let hit = find(q)[0];
            assert_eq!(hit.index, 1);
            assert!(hit.audio);
        }
    }
    #[test]
    fn guide_fits_and_search_opens_answer_from_keyboard() {
        let ctx = Context::default();
        super::super::setup(&ctx);
        let mut guide = Guide::default();
        let render = |guide: &mut Guide, theme: Theme, size: Vec2, events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                system_theme: Some(theme),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let bounds = ui.max_rect().expand(1.);
                    assert!(!guide.show(ui, None, true));
                    assert!(
                        bounds.contains_rect(ui.min_rect()),
                        "topic {} bounds {bounds:?}, got {:?}",
                        guide.current,
                        ui.min_rect()
                    );
                });
            });
        };
        let regular = vec2(660., 620.);
        for theme in [Theme::Dark, Theme::Light] {
            for size in [vec2(445., 390.), regular] {
                for i in 0..TOPICS.len() {
                    guide.go(i);
                    render(&mut guide, theme, size, vec![]);
                }
            }
        }
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        render(
            &mut guide,
            Theme::Light,
            regular,
            vec![key(Key::F, Modifiers::COMMAND)],
        );
        render(
            &mut guide,
            Theme::Light,
            regular,
            vec![Event::Text("menu chuot phai".into())],
        );
        assert!(!guide.results.is_empty());
        render(
            &mut guide,
            Theme::Light,
            regular,
            vec![key(Key::Enter, Modifiers::NONE)],
        );
        assert_eq!((guide.current, guide.question), (6, Some(2)));
        assert!(guide.query.is_empty());
    }

    #[test]
    fn embedded_pictures_decode() {
        for photo in [
            Photo::Video,
            Photo::Mp3,
            Photo::Playlist,
            Photo::Settings,
            Photo::Extension,
        ] {
            for dark in [false, true] {
                let pic = image::load_from_memory(photo.bytes(dark)).unwrap();
                assert!(pic.width() > 200 && pic.height() > 200);
            }
        }
    }
}
