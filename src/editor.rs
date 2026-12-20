use super::*;
use views::color;
const STYLES: [(&str, &str); 8] = [
    ("crystal", "Кристаллы"),
    ("card", "Карточки"),
    ("neon", "Неон"),
    ("caption", "Титры"),
    ("bubble", "Облака"),
    ("terminal", "Терминал"),
    ("sunset", "Закат"),
    ("ice", "Лёд"),
];
const EXAMPLES: [(&str, &str); 6] = [
    ("neon_fox", "Привет! Хорошего стрима!"),
    ("lisa_live", "А где мы строим базу?"),
    ("pixelpilot", "Успел к началу!"),
    ("mira", "Какой красивый закат!"),
    ("artem", "Давайте ещё раунд"),
    ("violet", "Кто идёт с нами в команду?"),
];
fn slider(ui: &mut Ui, cfg: &mut Value, key: &str, label: &str, min: i64, max: i64) {
    let mut n = cfg[key].as_i64().unwrap_or(min);
    ui.spacing_mut().slider_width = (ui.available_width() - 175.).clamp(64., 170.);
    if ui.add(Slider::new(&mut n, min..=max).text(label)).changed() {
        cfg[key] = json!(n)
    }
}
fn choices(ui: &mut Ui, cfg: &mut Value, key: &str, title: &str, options: &[(&str, &str)]) {
    let selected = options
        .iter()
        .find(|(k, _)| cfg[key] == *k)
        .map(|(_, s)| *s)
        .unwrap_or_default();
    ComboBox::from_label(title)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for &(value, label) in options {
                ui.selectable_value(&mut cfg[key], json!(value), label);
            }
        });
}
impl Panel {
    pub fn profiles(&mut self, ui: &mut Ui) -> Result<()> {
        ui.horizontal_wrapped(|ui| {
            ui.label(bold("Мои стили", 15.));
            for i in 0..3 {
                ui.selectable_value(&mut self.profile, i, (i + 1).to_string());
            }
        });
        let path = self
            .dir
            .join(format!("chat-style-{}.json", self.profile + 1));
        let exists = path.is_file();
        ui.horizontal_wrapped(|ui| -> Result<()> {
            if ui.add_enabled(exists, Button::new("Применить")).clicked() {
                let saved: Value = serde_json::from_slice(&fs::read(&path)?)?;
                for (key, value) in self.styles["defaults"].as_object().unwrap() {
                    if key != "url"
                        && saved.get(key).is_some_and(|v| {
                            std::mem::discriminant(v) == std::mem::discriminant(value)
                        })
                    {
                        self.settings[key] = saved[key].clone();
                    }
                }
                self.error = format!("Применён стиль {}", self.profile + 1);
            }
            if ui
                .button(if exists {
                    "Перезаписать стиль"
                } else {
                    "Записать стиль"
                })
                .clicked()
            {
                let mut saved = self.settings.clone();
                saved
                    .as_object_mut()
                    .unwrap()
                    .retain(|key, _| key != "url" && self.styles["defaults"].get(key).is_some());
                services::save(&path, &saved)?;
                self.error = format!("Стиль {} сохранён", self.profile + 1);
            }
            Ok(())
        })
        .inner
    }
    pub fn controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (idx, name) in ["Стиль", "Текст", "Показ", "OBS"].iter().enumerate()
            {
                ui.selectable_value(&mut self.chat_tab, idx, *name);
            }
        });
        ui.separator();
        let cfg = &mut self.settings;
        match self.chat_tab {
            0 => {
                let presets = &self.styles["presets"];
                for pair in STYLES.chunks(2) {
                    ui.horizontal(|ui| {
                        let w = (ui.available_width() - ui.spacing().item_spacing.x) / 2.;
                        for &(key, title) in pair {
                            let (r, res) = ui.allocate_exact_size(vec2(w, 49.), Sense::click());
                            let p = ui.painter();
                            let palette = &presets[key];
                            let bg = color(&palette["background"]);
                            let accent = color(&palette["accent"]);
                            p.rect_filled(r, 9., bg);
                            if cfg["style"] == key || res.hovered() {
                                p.rect_stroke(
                                    r,
                                    9.,
                                    Stroke::new(
                                        2.,
                                        if ui.visuals().dark_mode {
                                            GREEN
                                        } else {
                                            rgb(34, 136, 104)
                                        },
                                    ),
                                    StrokeKind::Outside,
                                );
                            }
                            let c = r.left_center() + vec2(17., 0.);
                            match key {
                                "crystal" => {
                                    p.add(Shape::convex_polygon(
                                        vec![
                                            c - vec2(0., 10.),
                                            c + vec2(7., 0.),
                                            c + vec2(0., 10.),
                                            c - vec2(7., 0.),
                                        ],
                                        accent,
                                        Stroke::NONE,
                                    ));
                                }
                                "terminal" | "caption" => {
                                    p.text(
                                        c,
                                        Align2::CENTER_CENTER,
                                        if key == "terminal" { ">_" } else { "T" },
                                        FontId::monospace(15.),
                                        accent,
                                    );
                                }
                                "bubble" | "ice" => {
                                    p.circle_filled(c, 6., accent);
                                }
                                _ => {
                                    p.rect_stroke(
                                        Rect::from_center_size(c, vec2(13., 16.)),
                                        3.,
                                        Stroke::new(2., accent),
                                        StrokeKind::Inside,
                                    );
                                }
                            }
                            p.text(
                                r.left_center() + vec2(32., 0.),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::new(
                                    if w < 134. { 12. } else { 14. },
                                    FontFamily::Name("Bold".into()),
                                ),
                                color(&palette["text"]),
                            );
                            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                cfg["style"] = json!(key);
                                for (k, v) in palette.as_object().unwrap() {
                                    cfg[k] = v.clone();
                                }
                            }
                        }
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    for (k, label) in [
                        ("accent", "Акцент"),
                        ("text", "Текст"),
                        ("background", "Фон"),
                    ] {
                        let [r, g, b, _] = color(&cfg[k]).to_array();
                        let mut channels = [r, g, b];
                        if ui.color_edit_button_srgb(&mut channels).changed() {
                            let c = channels;
                            cfg[k] = json!(format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]));
                        }
                        ui.label(label);
                    }
                });
                if cfg["style"] != "caption" {
                    slider(ui, cfg, "opacity", "Фон, %", 0, 100);
                    slider(ui, cfg, "radius", "Скругление", 0, 32);
                }
            }
            1 => {
                choices(
                    ui,
                    cfg,
                    "font",
                    "Шрифт",
                    &[
                        ("default", "Segoe UI"),
                        ("rubik", "Rubik"),
                        ("trebuchet", "Trebuchet MS"),
                        ("bahnschrift", "Bahnschrift"),
                        ("georgia", "Georgia"),
                        ("palatino", "Palatino"),
                        ("cascadia", "Cascadia Mono"),
                        ("comic", "Comic Sans"),
                        ("runes", "Руны"),
                        ("italic", "Курсив"),
                        ("script", "Рукописный"),
                    ],
                );
                slider(ui, cfg, "size", "Размер, px", 12, 48);
                slider(ui, cfg, "nickSize", "Ник, %", 60, 140);
                for (key, label) in [
                    ("stacked", "Ник над сообщением"),
                    ("nickColors", "Цвета ников Twitch"),
                    ("badges", "Значки канала"),
                    ("emotes", "Эмоции Twitch"),
                    ("timestamps", "Время сообщения"),
                ] {
                    let mut v = cfg[key] == true;
                    if ui.checkbox(&mut v, label).changed() {
                        cfg[key] = json!(v);
                    }
                }
            }
            2 => {
                let previous = cfg["motion"].clone();
                choices(
                    ui,
                    cfg,
                    "motion",
                    "Появление",
                    &[
                        ("auto", "По стилю"),
                        ("slide", "Сдвиг"),
                        ("fade", "Плавно"),
                        ("pop", "Масштаб"),
                        ("none", "Без анимации"),
                    ],
                );
                if cfg["motion"] != previous {
                    self.demo = true;
                    self.samples = self.samples.max(1);
                    self.demo_arrival = Some(now());
                    ui.ctx().request_repaint();
                }
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut cfg["align"], json!("left"), "Слева");
                    ui.selectable_value(&mut cfg["align"], json!("right"), "Справа");
                });
                slider(ui, cfg, "width", "Ширина, %", 45, 100);
                slider(ui, cfg, "gap", "Интервал, px", 0, 32);
                slider(ui, cfg, "limit", "Сообщений", 1, 40);
                slider(ui, cfg, "ttl", "Скрыть через, с", 0, 300);
                ui.label("При 0 с сообщения остаются до вытеснения новыми.");
            }
            _ => {
                ui.label(bold("WebSocket оверлея", 17.));
                let mut address = text(&cfg["url"]).to_owned();
                if ui.text_edit_singleline(&mut address).changed() {
                    cfg["url"] = json!(address);
                }
                ui.add(
                    TextEdit::singleline(&mut self.password)
                        .password(true)
                        .hint_text("Пароль для файла OBS"),
                );
                if !self.password.is_empty() {
                    ui.label("Пароль попадёт в HTML. Храните файл локально.");
                }
                ui.label("Сохраните оверлей. В OBS добавьте источник «Браузер», включите «Локальный файл» и выберите obs-chat.html.");
                ui.label(
                    "Для просмотра живого чата используется соединение панели со Streamer.bot.",
                );
            }
        }
    }
    pub fn preview(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(bold("Предпросмотр", 18.));
            ui.selectable_value(&mut self.demo, true, "Демо");
            ui.selectable_value(&mut self.demo, false, "Twitch");
        });
        if !self.demo {
            ui.label(&self.bot);
        }
        let cfg = &self.settings;
        let base = [rgb(22, 25, 42), rgb(222, 228, 238), rgb(44, 63, 69)][self.stage];
        Frame::new()
            .fill(base)
            .inner_margin(14)
            .corner_radius(12)
            .show(ui, |ui| {
                let w = ui.available_width();
                ui.set_width(w);
                let area = Rect::from_min_size(ui.cursor().left_top(), vec2(w, 316.));
                let painter = ui.painter().with_clip_rect(area.expand(12.));
                if self.stage == 2 {
                    for x in 0..(w / 20.) as i32 + 1 {
                        for y in 0..17 {
                            if (x + y) % 2 == 0 {
                                painter.rect_filled(
                                    Rect::from_min_size(
                                        area.min + vec2(x as f32 * 20., y as f32 * 20.),
                                        Vec2::splat(20.),
                                    ),
                                    0.,
                                    Color32::from_white_alpha(25),
                                );
                            }
                        }
                    }
                } else {
                    wave(
                        ui,
                        Rect::from_center_size(area.center(), vec2(w * 0.94, 125.)),
                    );
                    painter.rect_filled(area, 0., base.gamma_multiply(0.94));
                }
                let count = if self.demo {
                    self.samples
                } else {
                    self.chat.len()
                };
                let limit = cfg["limit"].as_u64().unwrap_or(8) as usize;
                let gap = cfg["gap"].as_f64().unwrap_or(10.) as f32;
                let max_width = w * cfg["width"].as_f64().unwrap_or(96.) as f32 / 100.;
                ui.allocate_ui_with_layout(
                    area.size(),
                    Layout::bottom_up(if cfg["align"] == "right" {
                        Align::Max
                    } else {
                        Align::Min
                    }),
                    |ui| {
                        ui.set_clip_rect(ui.clip_rect().intersect(area));
                        ui.spacing_mut().item_spacing.y = gap;
                        for i in (0..count).rev().take(limit) {
                            let example;
                            let line = if self.demo {
                                let (nick, body) = EXAMPLES[i % EXAMPLES.len()];
                                example = ChatLine {
                                    nick: nick.into(),
                                    body: body.into(),
                                    color: Some(
                                        [rgb(197, 159, 255), rgb(85, 201, 178), rgb(255, 154, 108)]
                                            [i % 3],
                                    ),
                                    received: now(),
                                };
                                &example
                            } else {
                                let ttl = cfg["ttl"].as_f64().unwrap_or(0.);
                                if ttl > 0. && now() - self.chat[i].received >= ttl {
                                    break;
                                }
                                &self.chat[i]
                            };
                            let start = if self.demo {
                                (i + 1 == count).then_some(self.demo_arrival).flatten()
                            } else {
                                Some(line.received)
                            };
                            message(ui, cfg, line, max_width, start);
                            if ui.cursor().bottom() < area.top() {
                                break;
                            }
                        }
                    },
                );
            });
        ui.horizontal_wrapped(|ui| {
            for (idx, label) in ["Тёмный", "Светлый", "Сетка"].iter().enumerate()
            {
                ui.selectable_value(&mut self.stage, idx, *label);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("+ Сообщение").clicked() {
                self.demo = true;
                self.samples += 1;
                self.demo_arrival = Some(now());
                ui.ctx().request_repaint();
            }
            if ui.button("Очистить").clicked() {
                if self.demo {
                    self.samples = 0;
                    self.demo_arrival = None;
                } else {
                    self.chat.clear();
                }
            }
        });
        ui.label("Нажмите «+ Сообщение», чтобы увидеть появление. Шрифты могут отличаться в OBS.");
    }
}
fn message(ui: &mut Ui, cfg: &Value, line: &ChatLine, width: f32, start: Option<f64>) {
    let style = text(&cfg["style"]);
    let accent = color(&cfg["accent"]);
    let size = cfg["size"].as_f64().unwrap_or(18.) as f32;
    let nick_size = cfg["nickSize"].as_f64().unwrap_or(87.) as f32 * size / 100.;
    let nick_color = if cfg["nickColors"] == true {
        line.color.unwrap_or(accent)
    } else {
        accent
    };
    let nick_color =
        if matches!(style, "bubble" | "ice") && cfg["nickColors"] == true && line.color.is_some() {
            nick_color.lerp_to_gamma(color(&cfg["text"]), 0.55)
        } else {
            nick_color
        };
    let nick = &line.nick;
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = (width - 32.).max(40.);
    let prefix = match style {
        "terminal" => "> ",
        "ice" => "● ",
        _ => "",
    };
    let time = if cfg["timestamps"] == true {
        chrono::DateTime::from_timestamp(line.received as i64, 0)
            .unwrap_or_default()
            .with_timezone(&chrono::Local)
            .format("%H:%M  ")
            .to_string()
    } else {
        String::new()
    };
    let sep = if cfg["stacked"] == true { "\n" } else { "  " };
    job.append(
        &format!("{time}{prefix}{nick}{sep}"),
        0.,
        TextFormat::simple(
            FontId::new(nick_size, FontFamily::Name("Bold".into())),
            nick_color,
        ),
    );
    let font = text(&cfg["font"]);
    let family = match font {
        "default" if style == "terminal" => FontFamily::Name("cascadia".into()),
        "rubik" | "trebuchet" | "bahnschrift" | "georgia" | "palatino" | "cascadia" | "comic"
        | "runes" | "italic" | "script" => FontFamily::Name(font.into()),
        _ => FontFamily::Proportional,
    };
    let body = if font == "runes" {
        rune_text(&line.body)
    } else {
        line.body.clone()
    };
    job.append(
        &body,
        0.,
        TextFormat::simple(FontId::new(size, family), color(&cfg["text"])),
    );
    let galley = ui.fonts(|f| f.layout_job(job));
    let (layout_rect, _) = ui.allocate_exact_size(galley.size() + vec2(30., 15.), Sense::hover());
    let motion = arrival(
        text(&cfg["motion"]),
        style,
        start.map_or(f64::INFINITY, |t| now() - t),
    );
    if motion.active {
        ui.ctx().request_repaint();
    }
    let rect = Rect::from_center_size(layout_rect.center(), layout_rect.size() * motion.scale)
        .translate(motion.shift);
    let mut p = ui.painter().clone();
    p.multiply_opacity(motion.opacity);
    let mut radius = CornerRadius::same(cfg["radius"].as_u64().unwrap_or(10) as u8);
    let right = cfg["align"] == "right";
    if style == "bubble" {
        if right { radius.se = 3 } else { radius.sw = 3 }
    }
    if style != "caption" {
        p.rect_filled(
            rect,
            radius,
            color(&cfg["background"])
                .gamma_multiply(cfg["opacity"].as_f64().unwrap_or(0.) as f32 / 100.),
        );
    }
    let mut offset = vec2(12., 7.);
    match style {
        "card" => {
            let x = if right { rect.right() } else { rect.left() };
            p.vline(x, rect.y_range(), Stroke::new(3., accent));
        }
        "sunset" => {
            p.rect_filled(rect, radius, accent.gamma_multiply(0.12));
            p.hline(rect.x_range(), rect.top(), Stroke::new(2., accent));
        }
        "neon" | "ice" => {
            p.rect_stroke(
                rect,
                radius,
                Stroke::new(
                    1.,
                    if style == "ice" {
                        Color32::WHITE
                    } else {
                        accent
                    },
                ),
                StrokeKind::Inside,
            );
        }
        "crystal" => {
            let c = rect.left_top() + vec2(8., 16.);
            offset.x = 20.;
            p.add(Shape::convex_polygon(
                vec![
                    c - vec2(0., 8.),
                    c + vec2(6., 0.),
                    c + vec2(0., 8.),
                    c - vec2(6., 0.),
                ],
                accent,
                Stroke::NONE,
            ));
            p.hline(rect.x_range(), rect.top(), Stroke::new(1., accent));
        }
        _ => {}
    }
    let mut shape = Shape::galley(rect.min + offset * motion.scale, galley, Color32::WHITE);
    if motion.scale != 1. {
        use egui::emath::TSTransform;
        let origin = rect.min + offset * motion.scale;
        shape.transform(TSTransform::new(
            origin.to_vec2() * (1. - motion.scale),
            motion.scale,
        ));
    }
    p.add(shape);
}

struct Arrival {
    opacity: f32,
    scale: f32,
    shift: Vec2,
    active: bool,
}
fn arrival(mode: &str, style: &str, age: f64) -> Arrival {
    let seconds = match mode {
        "none" => 0.,
        "slide" => 0.32,
        "fade" => 0.38,
        "pop" => 0.30,
        _ if style == "crystal" => 0.55,
        _ => 0.20,
    };
    if age >= seconds || seconds == 0. {
        return Arrival {
            opacity: 1.,
            scale: 1.,
            shift: Vec2::ZERO,
            active: false,
        };
    }
    let remaining = (1. - (age / seconds).clamp(0., 1.) as f32).powi(3);
    let (shift, scale) = match mode {
        "slide" => (vec2(-36. * remaining, 0.), 1.),
        "fade" => (Vec2::ZERO, 1.),
        "pop" => (Vec2::ZERO, 1. - 0.2 * remaining),
        _ if style == "crystal" => (vec2(0., 40. * remaining), 1. - 0.1 * remaining),
        _ => (vec2(0., 6. * remaining), 1.),
    };
    Arrival {
        opacity: 1. - remaining,
        scale,
        shift,
        active: true,
    }
}
fn rune_text(body: &str) -> String {
    const RUS: &str = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
    const LAT: &str = "abcdefghijklmnopqrstuvwxyz";
    const RUNES_RU: [&str; 33] = [
        "ᚤ", "Ꮆ", "ᛒ", "ᛚ", "ᚦ", "ᛊ", "ᛊ", "ᛯ", "℥", "ᛋ", "ᛋ", "ᛕ", "ᚳ", "ᛖ", "ᚺ", "ᛜ", "ᚢ", "ᚹ",
        "ᛈ", "ᛠ", "ᚴ", "ᛄ", "ᚷ", "ᛪ", "ᛋ", "Ⱎ", "Ⱎᛧ", "Ⱃ", "Ⱃᛁ", "Ⱃ", "Ⰵ", "ᚿᛜ", "ᚱ",
    ];
    const RUNES_LAT: &str = "ᚣᛒᛈᚦᛊᚪᛩᚺᛙᛇᛕᚳᛖᚻᛜᚹᛟᚱᛢᛠᛋᚴᛞᚷᛉᛪ";
    let mut result = String::new();
    for ch in body.chars() {
        let c = ch.to_lowercase().next().unwrap_or(ch);
        if let Some(i) = RUS.chars().position(|v| v == c) {
            result.push_str(RUNES_RU[i]);
        } else if let Some(i) = LAT.find(c) {
            result.push(RUNES_LAT.chars().nth(i).unwrap_or(ch));
        } else {
            result.push(ch);
        }
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrival_matches_selected_effect() {
        assert!(!arrival("none", "crystal", 0.).active);
        assert!(arrival("slide", "card", 0.1).shift.x < 0.);
        assert_eq!(arrival("fade", "card", 0.1).shift, Vec2::ZERO);
        assert!(arrival("fade", "card", 0.1).opacity < 1.);
        assert!(arrival("pop", "card", 0.1).scale < 1.);
        assert!(!arrival("pop", "card", 1.).active);
        assert!(arrival("auto", "crystal", 0.1).shift.y > 0.);
    }
}
