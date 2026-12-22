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
fn chat_color_picker(ui: &mut Ui, color: &mut Color32) -> bool {
    use egui::{color_picker, popup};

    let popup_id = ui.auto_id_with("chat-color");
    let swatch = ui
        .add(
            Button::new("")
                .fill(*color)
                .stroke(ui.visuals().widgets.inactive.bg_stroke)
                .min_size(ui.spacing().interact_size),
        )
        .on_hover_text("Изменить цвет");
    if swatch.clicked() {
        ui.memory_mut(|memory| memory.toggle_popup(popup_id));
    }

    popup::popup_below_widget(
        ui,
        popup_id,
        &swatch,
        popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            let field_width = 64.;
            let popup_width = 5. * field_width + 4. * ui.spacing().item_spacing.x + 8.;
            ui.set_width(popup_width);
            ui.spacing_mut().interact_size.x = field_width;
            ui.spacing_mut().slider_width = popup_width;
            color_picker::color_picker_color32(ui, color, color_picker::Alpha::Opaque)
        },
    )
    .unwrap_or(false)
}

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
    pub fn controls(&mut self, ui: &mut Ui) -> Result<()> {
        ui.horizontal_wrapped(|ui| {
            for (idx, name) in ["Стиль", "Текст", "Показ", "Анимации", "OBS"]
                .iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.chat_tab, idx, *name);
            }
        });
        ui.separator();
        if self.chat_tab == 0 {
            ui.horizontal_wrapped(|ui| {
                if ui.button("+ Добавить стиль").clicked() {
                    self.asset_picker(imports::AssetAction::LoadStyle);
                }
                if ui.button("Экспорт стиля").clicked() {
                    self.asset_picker(imports::AssetAction::SaveStyle);
                }
            });
            if !self.imported_styles.is_empty() {
                let mut picked = None;
                ComboBox::from_id_salt("imported-chat-styles")
                    .selected_text("Применить импортированный стиль")
                    .truncate()
                    .show_ui(ui, |ui| {
                        for (index, style) in self.imported_styles.iter().enumerate() {
                            if ui.selectable_label(false, text(&style["name"])).clicked() {
                                picked = Some(index);
                            }
                        }
                    });
                if let Some(index) = picked {
                    self.apply_imported_style(index)?;
                }
            }
        }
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
                                    crystal_gem(p, c, vec2(17., 22.), accent);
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
                        let mut swatch = color(&cfg[k]);
                        if chat_color_picker(ui, &mut swatch) {
                            let [r, g, b, _] = swatch.to_array();
                            cfg[k] = json!(format!("#{r:02x}{g:02x}{b:02x}"));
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
                    ("emotes", "Смайлики Twitch"),
                    ("sevenTv", "Смайлики 7TV"),
                    ("animatedEmotes", "Анимировать смайлики"),
                    ("timestamps", "Время сообщения"),
                ] {
                    let mut v = cfg[key] == true;
                    if ui.checkbox(&mut v, label).changed() {
                        cfg[key] = json!(v);
                    }
                }
                if cfg["sevenTv"] == true {
                    let mut channel = text(&cfg["sevenTvChannel"]).to_owned();
                    ui.label("Twitch ID канала для 7TV");
                    if ui
                        .add(
                            TextEdit::singleline(&mut channel)
                                .hint_text("Автоматически")
                                .char_limit(20),
                        )
                        .changed()
                    {
                        cfg["sevenTvChannel"] = json!(channel.trim());
                    }
                    ui.label("Глобальные смайлики загрузятся сразу, смайлики канала — после первого сообщения. Проверить их можно в OBS.");
                }
            }
            2 => {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut cfg["align"], json!("left"), "Слева");
                    ui.selectable_value(&mut cfg["align"], json!("right"), "Справа");
                });
                choices(
                    ui,
                    cfg,
                    "widthMode",
                    "Ширина плашек",
                    &[("content", "По тексту"), ("fixed", "Одинаковая")],
                );
                let width_label = if cfg["widthMode"] == "fixed" {
                    "Ширина, %"
                } else {
                    "Макс. ширина, %"
                };
                slider(ui, cfg, "width", width_label, 45, 100);
                slider(ui, cfg, "gap", "Интервал, px", 0, 32);
                slider(ui, cfg, "limit", "Лимит сообщений", 1, 40);
                let mut fit_height = cfg["fitHeight"] != false;
                if ui
                    .checkbox(&mut fit_height, "Уместить чат по высоте")
                    .changed()
                {
                    cfg["fitHeight"] = json!(fit_height);
                }
                if !fit_height {
                    ui.label("Если места не хватит, чат покажет меньше сообщений. Увеличьте высоту источника в OBS.");
                }
                slider(ui, cfg, "ttl", "Скрыть через, с", 0, 300);
                ui.label("При 0 с сообщения остаются до вытеснения новыми.");
            }
            3 => {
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
                slider(ui, cfg, "enterMs", "Вход, мс", 0, 2000);
                ui.label("0 мс — скорость по стилю");
                slider(ui, cfg, "shiftMs", "Сдвиг чата, мс", 0, 2000);
                choices(
                    ui,
                    cfg,
                    "exitMotion",
                    "Уход",
                    &[
                        ("up", "Вверх с затуханием"),
                        ("fade", "Затухание"),
                        ("shrink", "Сжатие"),
                        ("none", "Сразу"),
                    ],
                );
                slider(ui, cfg, "exitMs", "Уход, мс", 0, 2000);
                slider(ui, cfg, "motionDistance", "Расстояние, px", 6, 120);
                choices(
                    ui,
                    cfg,
                    "easing",
                    "Плавность",
                    &[
                        ("out", "С замедлением"),
                        ("soft", "Мягкая"),
                        ("linear", "Равномерная"),
                    ],
                );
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
        Ok(())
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
        let limit = self.settings["limit"].as_u64().unwrap_or(8).clamp(1, 40) as usize;
        ui.horizontal_wrapped(|ui| {
            if ui.button("+ Сообщение").clicked() {
                self.demo = true;
                self.samples += 1;
                self.demo_arrival = Some(now());
            }
            if ui.button("Заполнить до лимита").clicked() {
                self.demo = true;
                self.samples = limit;
                self.demo_arrival = None;
                self.preview_motion = PreviewMotion::default();
            }
            if ui.button("Очистить").clicked() {
                if self.demo {
                    self.samples = 0;
                    self.demo_arrival = None;
                    self.preview_motion = PreviewMotion::default();
                } else {
                    self.chat.clear();
                }
            }
        });
        let cfg = &self.settings;
        let mut next = Vec::new();
        let mut zoom = 1.;
        let timestamp = now();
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
                let gap = cfg["gap"].as_f64().unwrap_or(10.) as f32;
                let max_width = w * cfg["width"].as_f64().unwrap_or(96.) as f32 / 100.;
                let style = text(&cfg["style"]);
                let ttl = cfg["ttl"].as_f64().unwrap_or(0.);
                let mut measured = Vec::new();
                for i in (0..count).rev().take(limit) {
                    let example;
                    let line = if self.demo {
                        let (nick, body) = EXAMPLES[i % EXAMPLES.len()];
                        example = ChatLine {
                            nick: nick.into(),
                            body: body.into(),
                            color: Some(
                                [rgb(197, 159, 255), rgb(85, 201, 178), rgb(255, 154, 108)][i % 3],
                            ),
                            received: timestamp,
                        };
                        &example
                    } else {
                        if ttl > 0. && timestamp - self.chat[i].received >= ttl {
                            break;
                        }
                        &self.chat[i]
                    };
                    let start = if self.demo {
                        (i + 1 == count).then_some(self.demo_arrival).flatten()
                    } else {
                        Some(line.received)
                    };
                    let galley = message_layout(ui, cfg, line, max_width);
                    let mut size = galley.size() + vec2(message_padding(style), 15.);
                    size.x = if cfg["widthMode"] == "fixed" {
                        max_width
                    } else {
                        size.x.min(max_width)
                    };
                    if style == "crystal" {
                        size.y = size.y.max(42.);
                    }
                    let key = if self.demo {
                        i
                    } else {
                        self.chat_count - self.chat.len() + i
                    };
                    measured.push((key, size, galley, start));
                }

                let total = measured.iter().map(|(_, size, _, _)| size.y).sum::<f32>()
                    + gap * measured.len().saturating_sub(1) as f32;
                if cfg["fitHeight"] != false && total > area.height() {
                    zoom = area.height() / total;
                }

                ui.allocate_exact_size(area.size(), Sense::hover());
                let mut bottom = area.bottom();
                for (key, size, galley, start) in measured {
                    let size = size * zoom;
                    let top = bottom - size.y;
                    if !next.is_empty() && top < area.top() - 0.1 {
                        break;
                    }
                    let left = if cfg["align"] == "right" {
                        area.right() - size.x
                    } else {
                        area.left()
                    };
                    next.push((
                        key,
                        Rect::from_min_size(pos2(left, top), size),
                        galley,
                        start,
                    ));
                    bottom = top - gap * zoom;
                }
                let painter = ui.painter().with_clip_rect(area);
                self.preview_motion.paint(
                    ui.ctx(),
                    &painter,
                    cfg,
                    self.demo,
                    timestamp,
                    zoom,
                    next,
                );
            });
        ui.horizontal_wrapped(|ui| {
            for (idx, label) in ["Тёмный", "Светлый", "Сетка"].iter().enumerate()
            {
                ui.selectable_value(&mut self.stage, idx, *label);
            }
        });
        ui.label(format!(
            "На экране: {} из {} · масштаб {:.0}%",
            self.preview_motion.rows.len(),
            limit,
            zoom * 100.
        ));
        ui.label("Добавьте несколько сообщений, чтобы проверить сдвиг и уход.");
    }
}
fn message_layout(ui: &Ui, cfg: &Value, line: &ChatLine, width: f32) -> std::sync::Arc<Galley> {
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
    job.wrap.max_width = (width - message_padding(style)).max(35.);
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
    ui.fonts(|f| f.layout_job(job))
}

fn paint_message(
    p: &Painter,
    cfg: &Value,
    galley: std::sync::Arc<Galley>,
    layout_rect: Rect,
    motion: Arrival,
) {
    let style = text(&cfg["style"]);
    let accent = color(&cfg["accent"]);
    let rect = Rect::from_center_size(layout_rect.center(), layout_rect.size() * motion.scale)
        .translate(motion.shift);
    let mut p = p.clone();
    p.multiply_opacity(motion.opacity);
    let mut radius = CornerRadius::same(cfg["radius"].as_u64().unwrap_or(10) as u8);
    let right = cfg["align"] == "right";
    if style == "bubble" {
        if right { radius.se = 3 } else { radius.sw = 3 }
    }
    if !matches!(style, "caption" | "crystal") {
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
            crystal_plate(&p, rect, cfg, accent, motion.scale);
            offset.x = 45.;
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

fn message_padding(style: &str) -> f32 {
    if style == "crystal" { 60. } else { 30. }
}

fn crystal_gem(p: &Painter, center: Pos2, size: Vec2, accent: Color32) {
    let pt = |x: f32, y: f32| center + size * vec2(x - 0.5, y - 0.5);
    let top = pt(0.49, 0.01);
    let upper_right = pt(0.84, 0.23);
    let lower_right = pt(0.93, 0.59);
    let foot = pt(0.64, 0.91);
    let tip = pt(0.41, 0.99);
    let lower_left = pt(0.09, 0.66);
    let upper_left = pt(0.15, 0.28);
    let shoulder = pt(0.72, 0.34);
    let base = pt(0.62, 0.66);
    let left = pt(0.29, 0.56);
    let crown = pt(0.34, 0.26);
    let white = rgb(255, 244, 255);
    let pale = accent.lerp_to_gamma(white, 0.72);
    let violet = accent.lerp_to_gamma(rgb(56, 24, 110), 0.66);
    let dark = accent.lerp_to_gamma(rgb(37, 18, 79), 0.82);
    let faces = [
        ([top, upper_right, shoulder, crown], pale),
        ([upper_right, lower_right, base, shoulder], violet),
        ([lower_right, foot, tip, base], dark),
        (
            [tip, lower_left, left, base],
            violet.lerp_to_gamma(accent, 0.24),
        ),
        ([lower_left, upper_left, crown, left], dark),
        (
            [upper_left, top, crown, left],
            accent.lerp_to_gamma(white, 0.33),
        ),
        (
            [crown, shoulder, base, left],
            accent.lerp_to_gamma(white, 0.2),
        ),
    ];
    let mut halo = Mesh::default();
    let size_glow = size * 0.73;
    halo.colored_vertex(center, accent.gamma_multiply(0.25));
    for n in 0..16 {
        halo.colored_vertex(
            center + Vec2::angled(n as f32 * std::f32::consts::TAU / 16.) * size_glow,
            Color32::TRANSPARENT,
        );
        halo.add_triangle(0, n + 1, (n + 1) % 16 + 1);
    }
    p.add(Shape::mesh(halo));
    for (points, color) in faces {
        p.add(Shape::convex_polygon(points.into(), color, Stroke::NONE));
    }
    p.line_segment([top, crown], Stroke::new(1.05, white));
    p.line_segment([crown, left], Stroke::new(0.75, pale));
    p.line_segment([shoulder, base], Stroke::new(0.65, pale));
    p.line_segment([base, tip], Stroke::new(0.55, pale));
    let star = pt(0.19, 0.18);
    p.line_segment(
        [
            star - vec2(size.x * 0.11, 0.),
            star + vec2(size.x * 0.11, 0.),
        ],
        Stroke::new(0.75, white),
    );
    p.line_segment(
        [
            star - vec2(0., size.y * 0.13),
            star + vec2(0., size.y * 0.13),
        ],
        Stroke::new(0.9, white),
    );
}

fn crystal_plate(p: &Painter, rect: Rect, cfg: &Value, accent: Color32, scale: f32) {
    let plate = Rect::from_min_max(rect.min + vec2(17. * scale, 0.), rect.max);
    let cut = (cfg["radius"].as_f64().unwrap_or(10.) as f32 * scale).min(plate.height() * 0.28);
    let a = plate.left_top() + vec2(cut, 0.);
    let b = plate.right_top() - vec2(cut, 0.);
    let c = plate.right_top() + vec2(0., cut);
    let d = plate.right_bottom() - vec2(0., cut);
    let e = plate.right_bottom() - vec2(cut, 0.);
    let f = plate.left_bottom() + vec2(cut, 0.);
    let g = plate.left_bottom() - vec2(0., cut);
    let h = plate.left_top() + vec2(0., cut);
    let opacity = cfg["opacity"].as_f64().unwrap_or(20.) as f32 / 100.;
    let base = color(&cfg["background"]);
    let fade = move |pos: Pos2| ((plate.right() - pos.x) / plate.width()).clamp(0., 1.);
    let mut mesh = Mesh::default();
    for pos in [a, b, c, d, e, f, g, h] {
        mesh.colored_vertex(pos, base.gamma_multiply(opacity * fade(pos)));
    }
    for i in 1..7 {
        mesh.add_triangle(0, i, i + 1);
    }
    p.add(Shape::mesh(mesh));
    let outline = accent.gamma_multiply(0.42);
    p.add(Shape::closed_line(
        vec![a, b, c, d, e, f, g, h],
        egui::epaint::PathStroke::new_uv(0.7, move |_, pos| outline.gamma_multiply(fade(pos))),
    ));
    p.line_segment(
        [a, a + (b - a) * 0.43],
        Stroke::new(
            1.1,
            accent
                .lerp_to_gamma(Color32::WHITE, 0.6)
                .gamma_multiply(0.66),
        ),
    );
    crystal_gem(
        p,
        rect.left_top() + vec2(20., 20.) * scale,
        vec2(30., 38.) * scale,
        accent,
    );
}

struct Arrival {
    opacity: f32,
    scale: f32,
    shift: Vec2,
    active: bool,
}
fn duration(cfg: &Value, key: &str) -> f64 {
    cfg[key].as_f64().unwrap_or_default().clamp(0., 2000.) / 1000.
}
fn progress(cfg: &Value, age: f64, seconds: f64) -> f32 {
    if seconds <= 0. {
        return 1.;
    }
    let t = (age / seconds).clamp(0., 1.) as f32;
    match text(&cfg["easing"]) {
        "linear" => t,
        "soft" => t * t * (3. - 2. * t),
        _ => 1. - (1. - t).powi(3),
    }
}
fn arrival(cfg: &Value, age: f64) -> Arrival {
    let mode = text(&cfg["motion"]);
    let crystal = cfg["style"] == "crystal";
    let seconds = match mode {
        "none" => 0.,
        _ if duration(cfg, "enterMs") > 0. => duration(cfg, "enterMs"),
        "slide" => 0.32,
        "fade" => 0.38,
        "pop" => 0.30,
        _ if crystal => 0.49,
        _ => 0.20,
    };
    let t = progress(cfg, age, seconds);
    let r = 1. - t;
    let d = cfg["motionDistance"].as_f64().unwrap_or(36.) as f32;
    let (shift, scale) = match mode {
        "slide" => (vec2(-d * r, 0.), 1.),
        "fade" => (Vec2::ZERO, 1.),
        "pop" => (Vec2::ZERO, 1. - 0.2 * r),
        _ if crystal => (vec2(0., (d + 4.) * r), 1. - 0.1 * r),
        _ => (vec2(0., 6. * r), 1.),
    };
    Arrival {
        opacity: t,
        scale,
        shift,
        active: t < 1.,
    }
}

type LayoutRow = (usize, Rect, std::sync::Arc<Galley>, Option<f64>);
struct PreviewRow {
    key: usize,
    target: Rect,
    origin: Vec2,
    moved: f64,
    visible: Rect,
    zoom: f32,
    galley: std::sync::Arc<Galley>,
}
#[derive(Default)]
pub struct PreviewMotion {
    demo: bool,
    rows: Vec<PreviewRow>,
    leaving: Vec<(Rect, std::sync::Arc<Galley>, f64, f32)>,
}
impl PreviewMotion {
    fn paint(
        &mut self,
        ctx: &Context,
        p: &Painter,
        cfg: &Value,
        demo: bool,
        t: f64,
        zoom: f32,
        next: Vec<LayoutRow>,
    ) {
        if self.demo != demo {
            *self = Self {
                demo,
                ..Default::default()
            };
        }
        let exit = duration(cfg, "exitMs");
        let exit_mode = text(&cfg["exitMotion"]);
        if exit_mode != "none" && exit > 0. {
            for row in &self.rows {
                if !next.iter().any(|(key, ..)| *key == row.key)
                    && row.visible.intersects(p.clip_rect())
                {
                    self.leaving
                        .push((row.visible, row.galley.clone(), t, row.zoom));
                }
            }
        }
        self.leaving
            .retain(|(_, _, start, _)| exit_mode != "none" && t - start < exit);
        if self.leaving.len() > 40 {
            self.leaving.drain(..self.leaving.len() - 40);
        }
        let mut active = !self.leaving.is_empty();
        for (rect, galley, start, zoom) in &self.leaving {
            let q = progress(cfg, t - start, exit);
            let d = cfg["motionDistance"].as_f64().unwrap_or(36.) as f32;
            let mut motion = Arrival {
                opacity: 1. - q,
                scale: if exit_mode == "shrink" {
                    1. - 0.32 * q
                } else {
                    1.
                },
                shift: vec2(
                    0.,
                    match exit_mode {
                        "up" => -d * q,
                        "shrink" => -14. * q,
                        _ => 0.,
                    },
                ),
                active: true,
            };
            let original_size = Rect::from_center_size(rect.center(), rect.size() / *zoom);
            motion.scale *= *zoom;
            paint_message(p, cfg, galley.clone(), original_size, motion);
        }
        let mut updated = Vec::with_capacity(next.len());
        for (key, target, galley, start) in next {
            let mut motion = arrival(cfg, start.map_or(f64::INFINITY, |s| t - s));
            let (origin, moved) = if let Some(row) = self.rows.iter().find(|r| r.key == key) {
                if row.target.min.distance(target.min) > 0.5 {
                    (row.visible.min - target.min, t)
                } else {
                    (row.origin, row.moved)
                }
            } else {
                (Vec2::ZERO, t)
            };
            let shift = origin * (1. - progress(cfg, t - moved, duration(cfg, "shiftMs")));
            // A reflow starts at the last painted position, including an interrupted entrance.
            let relocating = shift.length_sq() > 0.01;
            if relocating {
                motion.shift = shift;
            }
            let visible = target.translate(motion.shift);
            active |= relocating || motion.active;
            let original_size = Rect::from_center_size(target.center(), target.size() / zoom);
            motion.scale *= zoom;
            paint_message(p, cfg, galley.clone(), original_size, motion);
            updated.push(PreviewRow {
                key,
                target,
                origin,
                moved,
                visible,
                zoom,
                galley,
            });
        }
        self.rows = updated;
        if active {
            ctx.request_repaint();
        }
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
    fn chat_color_popup_keeps_its_bounds_when_rgb_digits_change() {
        let ctx = Context::default();
        let mut popup_id = Id::NULL;
        let mut baseline = None;
        for value in [9, 99, 255, 0] {
            for _ in 0..3 {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800., 620.))),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(660.);
                            popup_id = ui.auto_id_with("chat-color");
                            ui.memory_mut(|mem| mem.open_popup(popup_id));
                            chat_color_picker(ui, &mut Color32::from_rgb(value, value, value));
                        });
                    });
                });
            }
            let rect = ctx.memory(|mem| mem.area_rect(popup_id)).unwrap();
            assert_eq!(rect, *baseline.get_or_insert(rect));
        }
    }

    #[test]
    fn arrival_matches_selected_effect() {
        let cfg = |motion| json!({"motion":motion,"style":"crystal"});
        assert!(!arrival(&cfg("none"), 0.).active);
        assert!(arrival(&cfg("slide"), 0.1).shift.x < 0.);
        assert_eq!(arrival(&cfg("fade"), 0.1).shift, Vec2::ZERO);
        assert!(arrival(&cfg("fade"), 0.1).opacity < 1.);
        assert!(arrival(&cfg("pop"), 0.1).scale < 1.);
        assert!(!arrival(&cfg("pop"), 1.).active);
        assert!(arrival(&cfg("auto"), 0.1).shift.y > 0.);
        assert!(arrival(&json!({"motion":"pop","enterMs":1500}), 1.).active);
    }
}
