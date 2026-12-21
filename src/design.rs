use super::*;
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (key, bytes, family) in [
        (
            "Inter",
            include_bytes!("../assets/Inter-450.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "Bold",
            include_bytes!("../assets/Inter-720.ttf").as_slice(),
            FontFamily::Name("Bold".into()),
        ),
    ] {
        fonts
            .font_data
            .insert(key.into(), FontData::from_static(bytes).into());
        let mut faces = fonts.families[&FontFamily::Proportional].clone();
        faces.insert(0, key.into());
        fonts.families.insert(family, faces);
    }
    macro_rules! chat_fonts {
        ($($key:literal),+ $(,)?) => {
            $(
                let bytes=include_bytes!(concat!("../assets/chat-fonts/",$key,".ttf"));
                fonts.font_data.insert($key.into(),FontData::from_static(bytes).into());
                let mut faces=fonts.families[&FontFamily::Proportional].clone();
                faces.insert(0,$key.into());
                fonts.families.insert(FontFamily::Name($key.into()),faces);
            )+
        }
    }
    chat_fonts!(
        "rubik",
        "trebuchet",
        "bahnschrift",
        "georgia",
        "palatino",
        "cascadia",
        "comic",
        "runes",
        "italic",
        "script"
    );
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        let dark = v.dark_mode;
        v.panel_fill = if dark {
            rgb(15, 26, 24)
        } else {
            rgb(242, 246, 244)
        };
        v.window_fill = if dark {
            rgb(28, 43, 39)
        } else {
            Color32::WHITE
        };
        v.extreme_bg_color = if dark {
            rgb(17, 32, 28)
        } else {
            Color32::WHITE
        };
        v.selection.bg_fill = rgb(36, 105, 82);
        v.selection.stroke.color = Color32::WHITE;
        let fg = if dark { rgb(225, 239, 233) } else { INK };
        let line = if dark {
            rgb(54, 77, 69)
        } else {
            rgb(209, 224, 217)
        };
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = 8.into();
            w.fg_stroke.color = fg;
            w.bg_stroke = Stroke::new(1., line);
        }
        let normal = if dark {
            rgb(42, 62, 55)
        } else {
            rgb(231, 241, 235)
        };
        v.widgets.inactive.weak_bg_fill = normal;
        v.widgets.inactive.bg_fill = normal;
        v.widgets.hovered.weak_bg_fill = if dark {
            rgb(52, 85, 73)
        } else {
            rgb(210, 234, 222)
        };
        v.widgets.hovered.bg_stroke.color = rgb(82, 179, 143);
        s.spacing.item_spacing = vec2(12., 12.);
        s.spacing.button_padding = vec2(12., 9.);
        s.spacing.interact_size.y = 36.;
        for (kind, font) in &mut s.text_styles {
            font.size = match kind {
                TextStyle::Heading => 21.,
                TextStyle::Small => 13.,
                _ => 15.,
            };
            if *kind == TextStyle::Heading {
                font.family = FontFamily::Name("Bold".into())
            }
        }
    });
}
pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
pub fn bold(label: impl Into<String>, size: f32) -> RichText {
    RichText::new(label)
        .family(FontFamily::Name("Bold".into()))
        .size(size)
}
pub fn card(ui: &Ui) -> Frame {
    Frame::new()
        .inner_margin(18)
        .corner_radius(16)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .fill(if ui.visuals().dark_mode {
            rgb(25, 40, 36)
        } else {
            Color32::WHITE
        })
}
pub fn wave(ui: &Ui, rect: Rect) {
    let step = rect.width() / 51.;
    for i in 0..51 {
        let x = i as f32;
        let height = (0.07
            + (x * 2.35).sin().abs().powi(3)
                * (1. - ((x - 25.) / 26.).abs())
                * (0.62 + 0.38 * (x * 0.67).cos().abs()))
            * rect.height();
        ui.painter().rect_filled(
            Rect::from_center_size(
                pos2(rect.left() + (x + 0.5) * step, rect.center().y),
                vec2(step * 0.49, height),
            ),
            2.,
            GREEN,
        );
    }
}
pub fn hero(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    let idx = ui.painter().add(Shape::Noop);
    let r = Frame::new()
        .inner_margin(24)
        .show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(Color32::WHITE);
            ui.visuals_mut().extreme_bg_color = rgb(35, 76, 67);
            ui.visuals_mut().widgets.inactive.weak_bg_fill = rgb(33, 69, 61);
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1., rgb(93, 143, 124));
            ui.set_width(ui.available_width());
            body(ui);
        })
        .response
        .rect;
    let colors = [INK, rgb(22, 67, 58), rgb(32, 105, 86), rgb(17, 56, 48)];
    let mut gradient = Mesh::default();
    let center = r.center();
    gradient.colored_vertex(center, rgb(23, 69, 58));
    for (i, corner) in [
        r.left_top() + vec2(18., 18.),
        r.right_top() + vec2(-18., 18.),
        r.right_bottom() - vec2(18., 18.),
        r.left_bottom() + vec2(18., -18.),
    ]
    .iter()
    .enumerate()
    {
        for j in 0..=8 {
            let angle = std::f32::consts::PI * (1. + i as f32 * 0.5 + j as f32 / 16.);
            gradient.colored_vertex(*corner + Vec2::angled(angle) * 18., colors[i]);
        }
    }
    for i in 1..=36 {
        gradient.add_triangle(0, i, i % 36 + 1);
    }
    ui.painter().set(idx, Shape::mesh(gradient));
}
pub fn icon(ui: &Ui, center: Pos2, index: usize, color: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.6, color);
    let line = |x, y, a, b| {
        p.line_segment([center + vec2(x, y), center + vec2(a, b)], s);
    };
    let rect = Rect::from_center_size(center, vec2(17., 15.));
    match index {
        0 => {
            p.rect_stroke(rect, 3., s, StrokeKind::Inside);
            line(-2., -7., -2., 7.);
            line(-2., 0., 8., 0.);
        }
        1 => {
            for i in 0..3 {
                line(
                    -6. + i as f32 * 6.,
                    7.,
                    -6. + i as f32 * 6.,
                    [0., -7., -3.][i],
                );
            }
        }
        2 => {
            p.rect_stroke(rect.translate(vec2(0., -2.)), 4., s, StrokeKind::Inside);
            line(-5., 5., -5., 8.);
            line(-5., 8., 0., 5.);
            line(-4., -4., 4., -4.);
            line(-4., 0., 1., 0.);
        }
        3 => {
            for i in [-1., 1.] {
                p.circle_stroke(center + vec2(i * 4., -i * 4.), 4.5, s);
            }
            line(-4., 4., 4., -4.);
        }
        4 => {
            p.circle_stroke(center, 8., s);
            line(0., 0., 0., -5.);
            line(0., 0., 4., 2.);
        }
        6 => {
            let square = |x: f32, y: f32, w: f32, h: f32| {
                p.rect_filled(
                    Rect::from_min_size(center + vec2(x, y), vec2(w, h)),
                    0.,
                    color,
                );
            };
            square(-4., -7., 8., 6.);
            square(-3., 0., 6., 4.);
            square(-6., 1., 2., 3.);
            square(4., 1., 2., 3.);
            square(-3., 4., 2., 3.);
            square(1., 4., 2., 3.);
        }
        _ => {
            for (i, y) in [-3., 4., -1.].iter().enumerate() {
                let x = i as f32 * 6. - 6.;
                line(x, -8., x, 8.);
                p.circle_filled(center + vec2(x, *y), 2.6, color);
            }
        }
    }
}
