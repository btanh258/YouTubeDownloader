use super::{bold, theme};
use egui::*;

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Book,
    Search,
    Start,
    List,
    Browser,
    Help,
    Info,
    Photo,
    Next,
    Settings,
    Back,
    Paste,
    Folder,
    Preview,
    Download,
    Video,
    Audio,
    Copy,
    Refresh,
    Open,
}

impl Icon {
    pub(super) fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let scale = rect.width() / 20.;
        let at = |x, y| rect.min + vec2(x, y) * scale;
        let pen = Stroke::new(1.55 * scale, color);
        let path = |points: &[(f32, f32)]| {
            painter.add(Shape::line(
                points.iter().map(|&(x, y)| at(x, y)).collect(),
                pen,
            ));
        };
        let outline = |x, y, w, h| {
            painter.rect_stroke(
                Rect::from_min_size(at(x, y), vec2(w, h) * scale),
                2,
                pen,
                StrokeKind::Middle,
            );
        };
        match self {
            Self::Book => {
                path(&[
                    (10., 5.),
                    (6., 3.5),
                    (1.5, 4.),
                    (1.5, 16.),
                    (6., 15.5),
                    (10., 17.),
                    (14., 15.5),
                    (18.5, 16.),
                    (18.5, 4.),
                    (14., 3.5),
                    (10., 5.),
                    (10., 17.),
                ]);
            }
            Self::Search => {
                painter.circle_stroke(at(8.5, 8.5), 6. * scale, pen);
                path(&[(13., 13.), (18., 18.)]);
            }
            Self::Start => {
                painter.circle_stroke(at(10., 10.), 8. * scale, pen);
                path(&[(8., 6.5), (13., 10.), (8., 13.5), (8., 6.5)]);
            }
            Self::List => {
                path(&[(2., 5.), (17., 5.)]);
                path(&[(2., 10.), (10., 10.)]);
                path(&[(2., 15.), (10., 15.)]);
                path(&[(13., 9.), (18., 12.5), (13., 16.), (13., 9.)]);
            }
            Self::Browser => {
                outline(1.5, 3., 17., 14.);
                path(&[(2., 8.), (18., 8.)]);
                for x in [4.5, 7.5] {
                    painter.circle_filled(at(x, 5.5), 0.8 * scale, color);
                }
            }
            Self::Help | Self::Info => {
                painter.circle_stroke(at(10., 10.), 8. * scale, pen);
                if matches!(self, Self::Info) {
                    painter.circle_filled(at(10., 6.), scale, color);
                    path(&[(10., 9.), (10., 14.)]);
                } else {
                    path(&[
                        (7.6, 7.),
                        (8., 6.),
                        (9.2, 5.4),
                        (11., 5.4),
                        (12.4, 6.5),
                        (12.4, 8.2),
                        (10., 10.5),
                        (10., 11.5),
                    ]);
                    painter.circle_filled(at(10., 14.3), scale, color);
                }
            }
            Self::Photo => {
                outline(2., 3., 16., 14.);
                painter.circle_stroke(at(6., 7.), 1.3 * scale, pen);
                path(&[(2., 14.), (8., 10.), (12., 14.), (15., 11.), (18., 14.)]);
            }
            Self::Next => {
                path(&[(2., 10.), (18., 10.)]);
                path(&[(12., 4.), (18., 10.), (12., 16.)]);
            }
            Self::Settings => {
                for (y, x) in [(6., 7.), (14., 13.)] {
                    path(&[(2., y), (x - 2., y)]);
                    path(&[(x + 2., y), (18., y)]);
                    painter.circle_stroke(at(x, y), 2.2 * scale, pen);
                }
            }
            Self::Back => {
                path(&[(9., 3.), (2., 10.), (9., 17.)]);
                path(&[(2., 10.), (18., 10.)]);
            }
            Self::Paste => {
                path(&[
                    (7., 4.),
                    (4., 4.),
                    (4., 18.),
                    (16., 18.),
                    (16., 4.),
                    (13., 4.),
                ]);
                outline(7., 2., 6., 4.);
                path(&[(7., 10.), (13., 10.)]);
                path(&[(7., 14.), (11., 14.)]);
            }
            Self::Folder => {
                path(&[
                    (2., 16.),
                    (2., 4.),
                    (8., 4.),
                    (10., 6.),
                    (18., 6.),
                    (18., 16.),
                    (2., 16.),
                ]);
                path(&[(2., 9.), (18., 9.)]);
            }
            Self::Preview => {
                path(&[
                    (1., 10.),
                    (4., 6.),
                    (7., 4.5),
                    (10., 4.),
                    (13., 4.5),
                    (16., 6.),
                    (19., 10.),
                    (16., 14.),
                    (13., 15.5),
                    (10., 16.),
                    (7., 15.5),
                    (4., 14.),
                    (1., 10.),
                ]);
                painter.circle_stroke(at(10., 10.), 2.6 * scale, pen);
            }
            Self::Download => {
                path(&[(10., 2.), (10., 13.)]);
                path(&[(5.5, 8.5), (10., 13.), (14.5, 8.5)]);
                path(&[(2., 13.), (2., 17.), (18., 17.), (18., 13.)]);
            }
            Self::Video => {
                outline(1.5, 3.5, 17., 13.);
                painter.add(Shape::convex_polygon(
                    vec![at(8., 6.5), at(13., 10.), at(8., 13.5)],
                    color,
                    Stroke::NONE,
                ));
            }
            Self::Audio => {
                for (x, h) in [(2., 2.), (6., 5.), (10., 8.), (14., 4.), (18., 2.)] {
                    path(&[(x, 10. - h), (x, 10. + h)]);
                }
            }
            Self::Copy => {
                outline(7., 7., 11., 11.);
                path(&[(4., 13.), (2., 13.), (2., 2.), (13., 2.), (13., 4.)]);
            }
            Self::Refresh => {
                path(&[(17., 3.), (17., 8.), (12., 8.)]);
                let points = (0..=24)
                    .map(|i| {
                        let a = -0.35 - i as f32 * 0.225;
                        at(10., 10.) + Vec2::angled(a) * 7. * scale
                    })
                    .collect();
                painter.add(Shape::line(points, pen));
            }
            Self::Open => {
                path(&[(8., 4.), (3., 4.), (3., 17.), (16., 17.), (16., 12.)]);
                path(&[(9., 11.), (17., 3.), (11., 3.)]);
                path(&[(17., 3.), (17., 9.)]);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Normal,
    Field,
    Quiet,
    Guide(bool),
    Link,
    Primary,
    Format(bool),
}

pub(super) fn button(label: &str, icon: Icon, kind: Kind, size: Vec2) -> impl Widget + '_ {
    move |ui: &mut Ui| {
        let primary = matches!(kind, Kind::Primary);
        let selected = matches!(kind, Kind::Format(true) | Kind::Guide(true));
        let ink = if primary {
            Color32::WHITE
        } else if selected || matches!(kind, Kind::Link) {
            ui.visuals().hyperlink_color
        } else {
            ui.visuals().text_color()
        };
        let id = Id::new("button-icon");
        let text = if matches!(kind, Kind::Guide(false)) {
            RichText::new(label).size(14.)
        } else {
            bold(label, if primary { 17. } else { 14. })
        }
        .color(ink);
        let symbol = Atom::custom(id, Vec2::splat(if primary { 20. } else { 17. }));
        let mut btn = if matches!(kind, Kind::Field | Kind::Guide(_)) {
            Button::new((symbol, text, Atom::grow()))
        } else if size.x > 0. {
            Button::new((Atom::grow(), symbol, text, Atom::grow()))
        } else {
            Button::new((symbol, text))
        }
        .min_size(size)
        .corner_radius(8);
        if matches!(kind, Kind::Guide(true)) {
            btn = btn
                .fill(ui.visuals().selection.bg_fill)
                .stroke(Stroke::NONE);
        } else if selected {
            btn = btn
                .fill(ui.visuals().selection.bg_fill)
                .stroke(Stroke::new(1.3_f32, ink));
        } else if primary {
            btn = btn.fill(theme::action(ui)).stroke(Stroke::NONE);
        } else if matches!(kind, Kind::Quiet | Kind::Guide(false) | Kind::Link) {
            btn = btn.frame_when_inactive(false);
        }
        let out = btn.atom_ui(ui);
        if let Some(rect) = out.rect(id) {
            icon.paint(ui.painter(), rect, ink);
        }
        let r = out.response;
        if primary && (r.hovered() || r.is_pointer_button_down_on()) {
            let alpha = if r.is_pointer_button_down_on() {
                38
            } else {
                16
            };
            ui.painter()
                .rect_filled(r.rect, 8, Color32::from_black_alpha(alpha));
        }
        if r.has_focus() && (primary || selected) {
            ui.painter().rect_stroke(
                r.rect.expand(2.),
                9,
                Stroke::new(1.5_f32, ui.visuals().hyperlink_color),
                StrokeKind::Inside,
            );
        }
        r
    }
}

// Allocate the field before laying out its contents. Long paths must never
// displace the shared column of actions on the right.
pub(super) fn field_row(
    ui: &mut Ui,
    label: &str,
    icon: Icon,
    field: impl FnOnce(&mut Ui),
) -> Response {
    const ACTION: Vec2 = vec2(152., 40.);
    ui.horizontal(|ui| {
        let width = (ui.available_width() - ACTION.x - ui.spacing().item_spacing.x).max(40.);
        ui.allocate_ui_with_layout(
            vec2(width, ACTION.y),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_width(width);
                ui.spacing_mut().interact_size.y = ACTION.y;
                field(ui);
            },
        );
        ui.add(button(label, icon, Kind::Field, ACTION))
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_actions_align_even_with_long_paths() {
        let ctx = Context::default();
        super::super::setup(&ctx);
        for width in [465., 700.] {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 704.))),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    let right = ui.max_rect().right();
                    let paste = field_row(ui, "Dán link", Icon::Paste, |ui| {
                        ui.text_edit_singleline(&mut String::new());
                    });
                    let preview = field_row(ui, "Xem thông tin", Icon::Preview, |ui| {
                        ui.checkbox(&mut false, "Tải playlist");
                    });
                    let folder = field_row(ui, "Duyệt…", Icon::Folder, |ui| {
                        ComboBox::from_id_salt("folder")
                            .width(ui.available_width())
                            .truncate()
                            .selected_text("Thư mục rất dài/".repeat(15))
                            .show_ui(ui, |_| {});
                    });
                    for action in [paste, preview, folder] {
                        assert_eq!(action.rect.size(), vec2(152., 40.));
                        assert!((action.rect.right() - right).abs() <= 1.);
                    }
                });
            });
        }
    }
}
