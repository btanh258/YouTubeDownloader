use super::{App, Icon, Kind, Page, bold, button};
use crate::window;
use egui::*;

#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Maximize,
    Restore,
    Close,
}

fn control(ui: &mut Ui, control: Control, width: f32) -> Response {
    let label = match control {
        Control::Minimize => "Thu nhỏ",
        Control::Maximize => "Phóng to",
        Control::Restore => "Khôi phục",
        Control::Close => "Đóng",
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let painter = ui.painter();
    let mut ink = ui.visuals().text_color();
    if response.hovered() || response.has_focus() || response.is_pointer_button_down_on() {
        let fill = if matches!(control, Control::Close) {
            ink = Color32::WHITE;
            super::theme::action(ui)
        } else {
            ui.style().interact(&response).bg_fill
        };
        painter.rect_filled(rect, 6, fill);
    }
    let c = rect.center();
    let stroke = Stroke::new(1.3_f32, ink);
    let outline = |center, size| {
        painter.rect_stroke(
            Rect::from_center_size(center, Vec2::splat(size)),
            1,
            stroke,
            StrokeKind::Middle,
        );
    };
    match control {
        Control::Minimize => {
            painter.line_segment([c - vec2(6., 0.), c + vec2(6., 0.)], stroke);
        }
        Control::Maximize => outline(c, 11.),
        Control::Restore => {
            painter.add(Shape::line(
                vec![
                    c + vec2(-3., -4.),
                    c + vec2(-3., -6.),
                    c + vec2(6., -6.),
                    c + vec2(6., 3.),
                    c + vec2(4., 3.),
                ],
                stroke,
            ));
            outline(c + vec2(-1.5, 1.5), 9.);
        }
        Control::Close => {
            for dy in [-5., 5.] {
                let d = vec2(5., dy);
                painter.line_segment([c - d, c + d], stroke);
            }
        }
    }
    response.on_hover_text(label)
}

impl App {
    pub(super) fn titlebar(&mut self, ui: &mut Ui) {
        let compact = ui.available_width() < 490.;
        let width = if compact { 32. } else { 42. };
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.;
                if control(ui, Control::Close, width).clicked() {
                    window::request_close(&self.window);
                }
                let maximized = self.window.is_maximized();
                let zoom = if maximized {
                    Control::Restore
                } else {
                    Control::Maximize
                };
                if control(ui, zoom, width).clicked() {
                    self.window.set_maximized(!maximized);
                }
                if control(ui, Control::Minimize, width).clicked() {
                    self.window.set_minimized(true);
                }
                ui.add_space(if compact { 6. } else { 14. });
                let guide = self.guide.is_some();
                let back = guide || self.page == Page::Settings;
                ui.spacing_mut().item_spacing.x = 6.;
                let (label, icon) = if back {
                    ("Quay lại", Icon::Back)
                } else {
                    ("Cài đặt", Icon::Settings)
                };
                let nav = ui.add_enabled(
                    guide || !self.busy,
                    button(label, icon, Kind::Quiet, vec2(0., 34.)),
                );
                let x = nav.rect.right() + if compact { 3. } else { 7. };
                ui.painter().vline(
                    x,
                    nav.rect.center().y - 10. ..=nav.rect.center().y + 10.,
                    ui.visuals().noninteractive().bg_stroke,
                );
                if nav.clicked() {
                    if guide {
                        self.guide = None;
                    } else if back {
                        self.page = Page::Download;
                    } else {
                        self.page = Page::Settings;
                    }
                }
                let mut left = nav.rect.left();
                if !back {
                    let help = ui
                        .add(button(
                            if compact { "" } else { "Hướng dẫn" },
                            Icon::Book,
                            Kind::Guide(true),
                            vec2(0., 34.),
                        ))
                        .on_hover_text("Hướng dẫn (F1)");
                    if help.clicked() {
                        self.guide = Some(Default::default());
                    }
                    left = help.rect.left();
                }
                let end = pos2(left - 4., nav.rect.bottom() + 12.);
                let bounds = (end, ui.ctx().pixels_per_point());
                if self.caption != Some(bounds) {
                    window::caption_bounds(&self.window, end, bounds.1);
                    self.caption = Some(bounds);
                }
                ui.add_space(2.);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 9.;
                    let size = if compact { 28. } else { 30. };
                    ui.add(Image::new(&self.logo).fit_to_exact_size(Vec2::splat(size)));
                    ui.add(
                        Label::new(bold("YouTube Downloader", if compact { 16. } else { 18. }))
                            .truncate(),
                    );
                });
            });
        });
    }
}
