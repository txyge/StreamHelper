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
                            message(ui, cfg, line, max_width);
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
            }
            if ui.button("Очистить").clicked() {
                if self.demo {
                    self.samples = 0
                } else {
                    self.chat.clear();
                }
            }
        });
        ui.label("Точные шрифты, анимации и значки видны в OBS.");
    }
}
fn message(ui: &mut Ui, cfg: &Value, line: &ChatLine, width: f32) {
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
    let mut format = TextFormat::simple(
        if style == "terminal" || cfg["font"] == "cascadia" {
            FontId::monospace(size)
        } else {
            FontId::proportional(size)
        },
        color(&cfg["text"]),
    );
    format.italics = cfg["font"] == "italic";
    job.append(&line.body, 0., format);
    let galley = ui.fonts(|f| f.layout_job(job));
    let (rect, _) = ui.allocate_exact_size(galley.size() + vec2(30., 15.), Sense::hover());
    let p = ui.painter();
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
    p.galley(rect.min + offset, galley, Color32::WHITE);
}
