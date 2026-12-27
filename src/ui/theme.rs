use egui::{Color32 as C, *};

struct Palette {
    canvas: C,
    field: C,
    ink: C,
    muted: C,
    border: C,
    divider: C,
    hover: C,
    pressed: C,
    selection: C,
    accent: C,
    action: C,
}

const LIGHT: Palette = Palette {
    canvas: C::from_rgb(249, 248, 244),
    field: C::WHITE,
    ink: C::from_rgb(35, 34, 31),
    muted: C::from_rgb(100, 98, 91),
    border: C::from_rgb(211, 209, 200),
    divider: C::from_rgb(221, 219, 211),
    hover: C::from_rgb(236, 233, 225),
    pressed: C::from_rgb(225, 220, 211),
    selection: C::from_rgb(255, 234, 226),
    accent: C::from_rgb(185, 52, 38),
    action: C::from_rgb(185, 52, 38),
};
const DARK: Palette = Palette {
    canvas: C::from_rgb(27, 27, 29),
    field: C::from_rgb(40, 40, 43),
    ink: C::from_rgb(244, 242, 238),
    muted: C::from_rgb(191, 188, 183),
    border: C::from_rgb(84, 84, 89),
    divider: C::from_rgb(66, 65, 68),
    hover: C::from_rgb(52, 51, 54),
    pressed: C::from_rgb(67, 65, 68),
    selection: C::from_rgb(73, 40, 39),
    accent: C::from_rgb(255, 142, 126),
    action: C::from_rgb(205, 60, 46),
};

pub fn action(ui: &Ui) -> C {
    if ui.visuals().dark_mode {
        DARK.action
    } else {
        LIGHT.action
    }
}

pub fn setup(ctx: &Context) {
    ctx.set_theme(ThemePreference::System);
    ctx.options_mut(|options| options.fallback_theme = Theme::Light);
    for (theme, p) in [(Theme::Light, LIGHT), (Theme::Dark, DARK)] {
        ctx.style_mut_of(theme, |s| {
            let v = &mut s.visuals;
            v.panel_fill = p.canvas;
            v.window_fill = p.field;
            v.window_stroke = Stroke::new(1.0_f32, p.border);
            v.override_text_color = Some(p.ink);
            v.weak_text_color = Some(p.muted);
            v.hyperlink_color = p.accent;
            v.error_fg_color = p.accent;
            v.extreme_bg_color = p.field;
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.divider);
            v.widgets.noninteractive.fg_stroke.color = p.ink;
            for (w, bg, edge) in [
                (&mut v.widgets.inactive, p.field, p.border),
                (&mut v.widgets.hovered, p.hover, p.muted),
                (&mut v.widgets.active, p.pressed, p.accent),
                (&mut v.widgets.open, p.pressed, p.accent),
            ] {
                w.weak_bg_fill = bg;
                w.bg_fill = bg;
                w.bg_stroke = Stroke::new(1.0_f32, edge);
                w.fg_stroke = Stroke::new(1.5_f32, p.ink);
                w.corner_radius = 8.into();
                w.expansion = 0.;
            }
            v.selection.bg_fill = p.selection;
            v.selection.stroke = Stroke::new(1.5_f32, p.accent);
            v.text_cursor.stroke.color = p.accent;
            s.spacing.item_spacing = vec2(10., 7.);
            s.spacing.scroll = egui::style::ScrollStyle::solid();
            s.spacing.scroll.foreground_color = true;
            s.spacing.scroll.bar_width = 4.;
            s.spacing.scroll.bar_inner_margin = 8.;
            s.spacing.icon_width = 16.;
            s.spacing.icon_spacing = 7.;
            s.text_styles
                .insert(TextStyle::Button, FontId::proportional(14.));
            s.spacing.button_padding = vec2(12., 6.);
            s.spacing.interact_size.y = 34.;
            s.text_styles
                .insert(TextStyle::Body, FontId::proportional(15.));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: C, b: C) -> f32 {
        let luminance = |c: C| {
            let c = Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn switching_preserves_text_contrast_and_layout() {
        let ctx = Context::default();
        setup(&ctx);
        for (system_theme, palette) in [
            (None, LIGHT),
            (Some(Theme::Dark), DARK),
            (Some(Theme::Light), LIGHT),
        ] {
            let input = RawInput {
                system_theme,
                ..Default::default()
            };
            let _ = ctx.run(input, |_| {});
            let dark = system_theme == Some(Theme::Dark);
            let style = ctx.style();
            let v = &style.visuals;
            assert_eq!(v.dark_mode, dark);
            assert_eq!(v.panel_fill, palette.canvas);
            assert_eq!(style.spacing.interact_size.y, 34.);
            for bg in [v.panel_fill, v.window_fill, v.text_edit_bg_color()] {
                assert!(contrast(v.text_color(), bg) >= 4.5);
                assert!(contrast(v.weak_text_color(), bg) >= 4.5);
                assert!(contrast(v.error_fg_color, bg) >= 4.5);
            }
            assert!(contrast(v.text_color(), v.selection.bg_fill) >= 4.5);
            assert!(contrast(C::WHITE, palette.action) >= 4.5);
        }
    }
}
