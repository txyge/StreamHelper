use super::*;

const SPRITES: &str = include_str!("../assets/viewer-sprites.json");
const DEMO_NAMES: [&str; 8] = [
    "neon_fox",
    "mira",
    "pixelpilot",
    "lisa_live",
    "artem",
    "violet",
    "sova",
    "kot",
];

pub struct ViewerSettings {
    style: i64,
    size: i64,
    speed: i64,
    floor: i64,
    limit: i64,
    ttl: i64,
    names: bool,
    jumps: bool,
    specials: bool,
    choose: bool,
    url: String,
    demo: bool,
    jump_demo: Option<f64>,
    skill_demo: Option<(usize, f64)>,
    preview_time: Option<f64>,
    distance: f32,
    textures: Vec<[TextureHandle; 2]>,
    packs: Vec<String>,
    pack_name: Option<String>,
    custom_pack: Option<packs::SpritePack>,
    pack_to_delete: Option<String>,
    pack_options: serde_json::Map<String, Value>,
}

impl ViewerSettings {
    pub fn load(dir: &std::path::Path, default_url: &str) -> Self {
        let saved: Value = fs::read(dir.join("viewers.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let number = |key: &str, fallback: i64, min, max| {
            saved[key].as_i64().unwrap_or(fallback).clamp(min, max)
        };
        let packs = packs::pack_names(dir);
        let pack_name = saved["pack"]
            .as_str()
            .filter(|name| packs.iter().any(|entry| entry == *name));
        let custom_pack = pack_name.and_then(|name| {
            packs::SpritePack::from_path(&dir.join("viewer-packs").join(name)).ok()
        });
        let pack_name = pack_name
            .filter(|_| custom_pack.is_some())
            .map(str::to_owned);
        Self {
            style: number("style", -1, -1, 4),
            size: number("size", 64, 32, 120),
            speed: number("speed", 62, 0, 180),
            floor: number("floor", 16, 0, 160),
            limit: number("limit", 20, 1, 50),
            ttl: number("ttl", 300, 0, 3600),
            names: saved["names"].as_bool().unwrap_or(true),
            jumps: saved["jumps"].as_bool().unwrap_or(true),
            specials: saved["specials"].as_bool().unwrap_or(true),
            choose: saved["choose"].as_bool().unwrap_or(true),
            url: saved["url"].as_str().unwrap_or(default_url).into(),
            demo: true,
            jump_demo: None,
            skill_demo: None,
            preview_time: None,
            distance: 0.,
            textures: vec![],
            packs,
            pack_name,
            custom_pack,
            pack_to_delete: None,
            pack_options: saved["packOptions"]
                .as_object()
                .cloned()
                .unwrap_or_default(),
        }
    }

    fn config(&self) -> Value {
        json!({
            "style":self.style, "size":self.size, "speed":self.speed, "floor":self.floor,
            "limit":self.limit,"ttl":self.ttl,"names":self.names,"jumps":self.jumps,"specials":self.specials,"choose":self.choose,
            "url":self.url.trim(), "pack":self.pack_name, "packOptions":self.pack_options,
        })
    }

    fn options(&self) -> &Value {
        self.pack_options
            .get(self.pack_name.as_deref().unwrap_or(""))
            .unwrap_or(&Value::Null)
    }

    fn set_option(&mut self, field: &str, value: Value) {
        let options = self
            .pack_options
            .entry(self.pack_name.clone().unwrap_or_default())
            .or_insert(Value::Null);
        if !options.is_object() {
            *options = json!({});
        }
        options[field] = value;
    }

    fn active_specs(&self, defaults: &[Value]) -> Vec<Value> {
        defaults
            .iter()
            .enumerate()
            .map(|(i, default)| {
                let options = self.options();
                let custom = self
                    .custom_pack
                    .as_ref()
                    .is_some_and(|pack| pack.has_skill(i));
                let original = if custom {
                    json!({"kind":"sprite", "label":"Анимация из пака", "duration":1000})
                } else {
                    default["skill"].clone()
                };
                let skill = match options["skills"][i].as_str() {
                    Some("sprite") if custom => original.clone(),
                    Some(kind) => defaults
                        .iter()
                        .find(|spec| spec["skill"]["kind"] == kind)
                        .map(|spec| spec["skill"].clone())
                        .unwrap_or(original),
                    None => original,
                };
                let mut spec = default.clone();
                spec["skill"] = skill;
                spec
            })
            .collect()
    }

    fn enabled_slots(&self) -> Vec<usize> {
        let slots: Vec<_> = (0..5)
            .filter(|&i| self.options()["enabled"][i] != false)
            .collect();
        if slots.is_empty() {
            (0..5).collect()
        } else {
            slots
        }
    }

    fn default_slot(&self, slots: &[usize]) -> Option<usize> {
        let legacy = if self.pack_name.is_none() {
            self.style
        } else {
            -1
        };
        let slot = self.options()["default"].as_i64().unwrap_or(legacy);
        usize::try_from(slot)
            .ok()
            .filter(|slot| slots.contains(slot))
    }

    pub fn import_pack(&mut self, dir: &std::path::Path, path: &std::path::Path) -> Result<String> {
        let (name, pack) = packs::import(dir, path)?;
        self.packs.push(name.clone());
        self.packs.sort();
        self.pack_name = Some(name.clone());
        self.custom_pack = Some(pack);
        self.skill_demo = None;
        services::save(&dir.join("viewers.json"), &self.config())?;
        Ok(name.strip_suffix(".zip").unwrap_or(&name).to_owned())
    }

    fn set_pack(&mut self, dir: &std::path::Path, name: String) -> Result<()> {
        self.custom_pack = Some(packs::SpritePack::from_path(
            &dir.join("viewer-packs").join(&name),
        )?);
        self.pack_name = Some(name);
        self.skill_demo = None;
        services::save(&dir.join("viewers.json"), &self.config())
    }

    fn use_starter_pack(&mut self) {
        self.pack_name = None;
        self.custom_pack = None;
        self.skill_demo = None;
    }

    fn delete_pack(&mut self, dir: &std::path::Path, name: &str) -> Result<()> {
        use anyhow::Context as _;

        anyhow::ensure!(self.packs.iter().any(|pack| pack == name), "Пак не найден");
        match fs::remove_file(dir.join("viewer-packs").join(name)) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("Не удалось удалить пак персонажей"),
        }
        self.packs.retain(|pack| pack != name);
        self.pack_options.remove(name);
        if self.pack_name.as_deref() == Some(name) {
            self.use_starter_pack();
        }
        services::save(&dir.join("viewers.json"), &self.config())
            .context("Пак удалён, но не удалось сохранить настройки персонажей")?;
        Ok(())
    }

    fn load_textures(&mut self, ctx: &Context, specs: &Value) {
        if !self.textures.is_empty() {
            return;
        }
        for (i, sprite) in list(specs).iter().enumerate() {
            self.textures.push(std::array::from_fn(|frame| {
                let mut image = ColorImage::new([16, 18], Color32::TRANSPARENT);
                let mut paint = |rows: &Value, offset: usize| {
                    for (y, row) in list(rows).iter().enumerate() {
                        for (x, key) in text(row).chars().enumerate().take(16) {
                            if offset + y >= 18 {
                                break;
                            }
                            if let Some(hex) = sprite["palette"][key.to_string()].as_str() {
                                image[(x, offset + y)] = Color32::from_hex(hex).unwrap();
                            }
                        }
                    }
                };
                paint(&sprite["body"], 0);
                paint(
                    &sprite["feet"][frame],
                    sprite["footY"].as_u64().unwrap() as usize,
                );
                ctx.load_texture(
                    format!("viewer-{i}-{frame}"),
                    image,
                    TextureOptions::NEAREST,
                )
            }));
        }
    }

    fn preview(&mut self, ui: &mut Ui, specs: &[Value], defaults: &[Value]) -> bool {
        let mut changed = false;
        let t = ui.input(|i| i.time);
        if let Some(previous) = self.preview_time.replace(t).filter(|_| self.demo) {
            self.distance += (t - previous).clamp(0., 0.05) as f32 * self.speed as f32;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(bold("Предпросмотр", 18.));
            if ui
                .button(if self.demo {
                    "Пауза"
                } else {
                    "Запустить демо"
                })
                .clicked()
            {
                self.demo = !self.demo;
            }
            if self.jumps && ui.button("Проверить прыжок").clicked() {
                self.jump_demo = Some(ui.input(|i| i.time));
            }
        });
        let (space, _) = ui.allocate_exact_size(vec2(ui.available_width(), 214.), Sense::hover());
        let p = ui.painter().with_clip_rect(space);
        p.rect_filled(space, 11., rgb(24, 35, 54));

        let horizon = space.bottom() - 34.;
        for (index, fraction) in [0.07, 0.23, 0.36, 0.52, 0.69, 0.82, 0.94]
            .iter()
            .enumerate()
        {
            let x = space.left() + space.width() * fraction;
            p.circle_filled(
                pos2(x, space.top() + 22. + (index % 3) as f32 * 15.),
                1.5,
                rgb(132, 160, 194),
            );
            let peak = 38. + (index % 3) as f32 * 22.;
            p.add(Shape::convex_polygon(
                vec![
                    pos2(x - 64., horizon),
                    pos2(x, horizon - peak),
                    pos2(x + 54., horizon),
                ],
                [rgb(40, 62, 84), rgb(48, 69, 94)][index % 2],
                Stroke::NONE,
            ));
        }
        p.rect_filled(
            Rect::from_min_max(pos2(space.left(), horizon), space.max),
            0.,
            rgb(24, 52, 57),
        );

        let size = self.size as f32 * 0.68;
        let width = (space.width() - size - 26.).max(1.);
        let ground = space.bottom() - (self.floor as f32 * 0.33 + 12.);
        let moving = self.demo && self.speed > 0;
        let jump_progress = self.jump_demo.map_or(1., |start| (t - start) / 0.55);
        let jumping = (0. ..1.).contains(&jump_progress);
        let special = self.skill_demo.and_then(|(slot, start)| {
            let duration = specs[slot]["skill"]["duration"].as_f64().unwrap_or(1000.) / 1000.;
            let progress = ((t - start) / duration) as f32;
            (0. ..1.).contains(&progress).then_some((slot, progress))
        });
        if moving || jumping || special.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(32));
        }
        let slots = self.enabled_slots();
        let fallback = self.default_slot(&slots);
        let (textures, skill_textures) = match &mut self.custom_pack {
            Some(pack) => pack.textures(ui.ctx()),
            None => (self.textures.as_slice(), &[][..]),
        };
        let mut labels = Vec::new();
        for (i, name) in DEMO_NAMES
            .iter()
            .take(self.limit.min(6) as usize)
            .enumerate()
        {
            let skill = special.filter(|_| i == 0);
            let default = fallback.unwrap_or_else(|| slots[i % slots.len()]);
            let style = skill.map_or(default, |(slot, _)| slot);
            let travel = self.distance * 0.62 / width * (0.9 + (i % 3) as f32 * 0.12);
            let phase = (i as f32 * 0.37 + 0.15 + travel).rem_euclid(2.);
            let x = space.center().x + ((1. - (phase - 1.).abs()) - 0.5) * width;
            let jump = if jumping && i == 0 {
                (jump_progress as f32 * std::f32::consts::PI).sin() * size * 0.72
            } else {
                0.
            };
            let frame = if skill.is_some() {
                0
            } else {
                (self.distance / 8. + i as f32) as usize % 2
            };
            let custom_frame = skill
                .filter(|_| specs[style]["skill"]["kind"] == "sprite")
                .and_then(|(_, progress)| skill_textures.get(style)?.get((progress * 4.) as usize));
            let texture = custom_frame.unwrap_or(&textures[style][frame]);
            let art = texture.size_vec2();
            let scale = (size / art.x).min(size * 1.5 / art.y);
            let mut art = art * scale;
            let mut lift = 0.;
            if let Some((slot, progress)) = skill {
                let wave = (progress * std::f32::consts::PI).sin();
                match text(&specs[slot]["skill"]["kind"]) {
                    "sleep" => art.y *= 1. - wave * 0.46,
                    "boost" => lift = wave * size * 1.08,
                    "ripple" => art.x *= 1. + wave * 0.22,
                    _ => {}
                }
            }
            let rect = Rect::from_min_size(pos2(x - art.x / 2., ground - art.y - jump - lift), art);
            p.add(Shape::ellipse_filled(
                pos2(x, ground),
                vec2(size * 0.27, 2.),
                Color32::from_black_alpha(65),
            ));
            let uv = if phase < 1. {
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.))
            } else {
                Rect {
                    min: pos2(1., 0.),
                    max: pos2(0., 1.),
                }
            };
            p.image(texture.id(), rect, uv, Color32::WHITE);
            if let Some((slot, progress)) = skill {
                preview_skill(
                    &p,
                    text(&specs[slot]["skill"]["kind"]),
                    rect,
                    progress,
                    if phase < 1. { 1. } else { -1. },
                );
            }
            if self.names {
                labels.push((
                    rect.center_top(),
                    p.layout_no_wrap((*name).into(), FontId::proportional(11.), Color32::WHITE),
                ));
            }
        }
        let mut occupied: Vec<Rect> = Vec::new();
        for (anchor, galley) in labels {
            let origin = pos2(
                (anchor.x - galley.size().x / 2.)
                    .clamp(space.left() + 1., space.right() - galley.size().x - 1.),
                anchor.y - galley.size().y - 3.,
            );
            let mut label = Rect::from_min_size(origin, galley.size()).expand(1.5);
            while occupied.iter().any(|other| other.intersects(label)) {
                label = label.translate(vec2(0., -label.height() - 2.));
            }
            if label.top() >= space.top() {
                p.rect_filled(label, 3., Color32::from_black_alpha(140));
                p.galley(label.min + Vec2::splat(1.5), galley, Color32::WHITE);
                occupied.push(label);
            }
        }
        ui.label("В OBS фон прозрачный. Персонаж появляется после сообщения в чате Twitch.");
        ui.separator();
        ui.label(bold("Герои активного пака", 16.));
        let names = match &self.custom_pack {
            Some(pack) => pack.names().map(str::to_owned).collect::<Vec<_>>(),
            None => specs
                .iter()
                .map(|sprite| text(&sprite["name"]).to_owned())
                .collect(),
        };
        let mut enabled: Vec<_> = (0..5).map(|i| slots.contains(&i)).collect();
        let mut assignments: Vec<_> = specs
            .iter()
            .map(|spec| text(&spec["skill"]["kind"]).to_owned())
            .collect();
        for (i, name) in names.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                let can_disable = !enabled[i] || enabled.iter().filter(|&&on| on).count() > 1;
                if ui
                    .add_enabled(
                        can_disable,
                        Checkbox::new(&mut enabled[i], format!("{} · {name}", i + 1)),
                    )
                    .changed()
                {
                    self.set_option("enabled", json!(enabled));
                    changed = true;
                }
                let previous = assignments[i].clone();
                ComboBox::from_id_salt(("viewer-skill", i))
                    .selected_text(text(&specs[i]["skill"]["label"]))
                    .show_ui(ui, |ui| {
                        if self
                            .custom_pack
                            .as_ref()
                            .is_some_and(|pack| pack.has_skill(i))
                        {
                            ui.selectable_value(
                                &mut assignments[i],
                                "sprite".into(),
                                "Анимация из пака",
                            );
                        }
                        for spec in defaults {
                            let skill = &spec["skill"];
                            ui.selectable_value(
                                &mut assignments[i],
                                text(&skill["kind"]).to_owned(),
                                text(&skill["label"]),
                            );
                        }
                    });
                if previous != assignments[i] {
                    self.set_option("skills", json!(assignments));
                    self.skill_demo = None;
                    changed = true;
                }
                if ui
                    .small_button("Показать")
                    .on_hover_text("Показать умение")
                    .clicked()
                {
                    self.skill_demo = Some((i, t));
                    ui.ctx().request_repaint();
                }
            });
        }
        if self.choose {
            ui.label("В Twitch: !персонаж 1–5 или !персонаж Имя");
        }
        if self.specials {
            ui.label("!умение — особая анимация выбранного героя");
        }
        changed
    }
}

fn preview_skill(p: &Painter, kind: &str, rect: Rect, progress: f32, direction: f32) {
    let wave = (progress * std::f32::consts::PI).sin();
    let w = rect.width();
    let h = rect.height();
    let pos = |x: f32, y: f32| pos2(rect.center().x + direction * x * w, rect.top() + y * h);
    match kind {
        "sleep" => {
            for (letter, x, y) in [("z", 0.32, 0.22), ("Z", 0.59, 0.06)] {
                p.text(
                    pos(x, y - progress * 0.8),
                    Align2::CENTER_CENTER,
                    letter,
                    FontId::proportional((w * 0.29).max(12.)),
                    rgb(217, 237, 255).gamma_multiply(wave),
                );
            }
        }
        "laser" => {
            let line = [pos(0.25, 0.4), pos(0.42 + 1.65 * wave, 0.4)];
            p.line_segment(
                line,
                Stroke::new((w * 0.09).max(2.), rgb(92, 242, 255).gamma_multiply(wave)),
            );
            p.line_segment(line, Stroke::new(1.25, Color32::WHITE.gamma_multiply(wave)));
            p.circle_filled(line[1], w * 0.13, rgb(151, 247, 255).gamma_multiply(wave));
        }
        "bloom" => {
            for i in 0..3 {
                let x = -0.9 + 0.9 * i as f32;
                let y = 1. - wave * (0.38 + i as f32 * 0.12);
                p.line_segment(
                    [pos(x, 1.), pos(x, y)],
                    Stroke::new(2., rgb(142, 208, 152).gamma_multiply(wave)),
                );
                for j in 0..5 {
                    let angle = j as f32 * std::f32::consts::TAU / 5.;
                    let c = [rgb(255, 233, 150), rgb(246, 161, 228), rgb(175, 255, 255)][i];
                    p.circle_filled(
                        pos(x + angle.cos() * 0.10, y + angle.sin() * 0.075),
                        w * 0.075,
                        c.gamma_multiply(wave),
                    );
                }
            }
        }
        "boost" => {
            p.circle_filled(
                pos(-0.12, 1. + 0.28 * wave),
                w * (0.12 + 0.10 * wave),
                rgb(255, 158, 89).gamma_multiply(wave),
            );
            p.circle_filled(
                pos(0.12, 1. + 0.36 * wave),
                w * (0.10 + 0.06 * wave),
                rgb(255, 220, 115).gamma_multiply(wave),
            );
            for i in -1..=1 {
                p.circle_filled(
                    pos(i as f32 * 0.18, 1. + 0.73 * progress),
                    w * 0.09,
                    rgb(208, 204, 255).gamma_multiply(wave),
                );
            }
        }
        "ripple" => {
            for i in 0..2 {
                p.add(Shape::ellipse_stroke(
                    pos(0., 1.),
                    vec2(
                        w * (0.25 + progress + i as f32 * 0.18),
                        h * (0.06 + progress * 0.13),
                    ),
                    Stroke::new(2., rgb(155, 255, 230).gamma_multiply(wave)),
                ));
            }
        }
        _ => {}
    }
}

impl Panel {
    pub fn viewer_overlay(&mut self, ui: &mut Ui) -> Result<()> {
        ui.label(bold("Персонажи зрителей", 29.));
        let defaults: Value = serde_json::from_str(SPRITES)?;
        self.viewers.load_textures(ui.ctx(), &defaults);
        let specs = self.viewers.active_specs(list(&defaults));
        let mut export = false;
        let mut save = false;
        let mut save_pack = false;
        let mut import = false;
        let mut picked_pack = None;
        let mut use_builtins = false;
        ui.columns(2, |cols| {
            card(&cols[0]).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                save_pack |= self.viewers.preview(ui, &specs, list(&defaults));
            });
            card(&cols[1]).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                let v = &mut self.viewers;
                ui.label(bold("Паки персонажей", 18.));
                import = ui.button("+ Добавить пак персонажей").clicked();
                ScrollArea::vertical()
                    .id_salt("viewer-pack-list")
                    .max_height(122.)
                    .show(ui, |ui| {
                        if ui
                            .selectable_label(v.pack_name.is_none(), "Стартовый · 5 персонажей")
                            .clicked()
                        {
                            use_builtins = true;
                        }
                        for name in &v.packs {
                            let display = name.strip_prefix("Пак ").unwrap_or(name);
                            let display = display.strip_suffix(".zip").unwrap_or(display);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Удалить").clicked() {
                                    v.pack_to_delete = Some(name.clone());
                                }
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    let label = format!("{display} · 5 персонажей");
                                    if ui
                                        .add(
                                            Button::new(&label)
                                                .selected(v.pack_name.as_ref() == Some(name))
                                                .truncate(),
                                        )
                                        .on_hover_text(&label)
                                        .clicked()
                                    {
                                        picked_pack = Some(name.clone());
                                    }
                                });
                            });
                        }
                    });
                ui.separator();
                ui.label(bold("Настройки сцены", 17.));
                let slots = v.enabled_slots();
                let mut selected = v.default_slot(&slots);
                let before = selected;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Кто появляется по умолчанию");
                    ui.selectable_value(&mut selected, None, "Вперемешку");
                    let names = match &v.custom_pack {
                        Some(pack) => pack.names().collect::<Vec<_>>(),
                        None => specs.iter().map(|spec| text(&spec["name"])).collect(),
                    };
                    for &slot in &slots {
                        ui.selectable_value(&mut selected, Some(slot), names[slot]);
                    }
                });
                if before != selected {
                    v.set_option("default", json!(selected.map_or(-1, |i| i as i64)));
                    save_pack = true;
                }
                ui.spacing_mut().slider_width = (ui.available_width() - 151.).clamp(50., 150.);
                ui.add(Slider::new(&mut v.size, 32..=120).text("Размер, px"));
                ui.add(Slider::new(&mut v.speed, 0..=180).text("Скорость, px/с"));
                ui.add(Slider::new(&mut v.floor, 0..=160).text("Отступ снизу, px"));
                ui.add(Slider::new(&mut v.limit, 1..=50).text("Персонажей"));
                ui.add(Slider::new(&mut v.ttl, 0..=3600).text("Без чата, с"));
                ui.label("0 с — зритель остаётся, пока его не вытеснит лимит.");
                ui.checkbox(&mut v.names, "Ники над персонажами");
                ui.checkbox(&mut v.jumps, "Прыжки по команде !прыжок");
                ui.checkbox(&mut v.specials, "Особые анимации по команде !умение");
                ui.checkbox(&mut v.choose, "Разрешить выбор через !персонаж");
                ui.collapsing("Подключение Streamer.bot", |ui| {
                    ui.add(TextEdit::singleline(&mut v.url).hint_text("ws://127.0.0.1:8080/"));
                    ui.add(
                        TextEdit::singleline(&mut self.password)
                            .password(true)
                            .hint_text("Пароль для файла OBS"),
                    );
                    if !self.password.is_empty() {
                        ui.label("Пароль попадёт в HTML. Храните файл локально.");
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    save |= ui.button("Сохранить").clicked();
                    export = action(ui, "Оверлей для OBS");
                });
            });
        });
        ui.label("Добавьте в OBS источник «Браузер», включите «Локальный файл» и выберите obs-viewers.html. Размер источника задайте по размеру сцены.");
        if import {
            self.asset_picker(imports::AssetAction::LoadPack);
        }
        if use_builtins {
            self.viewers.use_starter_pack();
            save = true;
        }
        if let Some(name) = picked_pack {
            self.viewers.set_pack(&self.dir, name)?;
        }
        if save_pack && !save && !export {
            services::save(&self.dir.join("viewers.json"), &self.viewers.config())?;
        }
        if let Some(name) = &self.viewers.pack_to_delete {
            let display = name.strip_prefix("Пак ").unwrap_or(name);
            let display = display.strip_suffix(".zip").unwrap_or(display);
            let dialog = Modal::new(Id::new("delete-viewer-pack")).show(ui.ctx(), |ui| {
                ui.heading("Удалить пак персонажей?");
                ui.label(display);
                ui.horizontal(|ui| {
                    let cancel = ui.button("Отмена").clicked();
                    let delete = ui.button("Удалить").clicked();
                    (cancel, delete)
                })
                .inner
            });
            let (cancel, delete) = dialog.inner;
            if delete {
                let name = name.clone();
                self.viewers.pack_to_delete = None;
                self.viewers.delete_pack(&self.dir, &name)?;
                self.error = "Пак персонажей удалён".into();
            } else if cancel || dialog.should_close() {
                self.viewers.pack_to_delete = None;
            }
        }
        if save || export {
            let cfg = self.viewers.config();
            let url = url::Url::parse(text(&cfg["url"]))?;
            anyhow::ensure!(
                matches!(url.scheme(), "ws" | "wss") && url.host_str().is_some(),
                "Укажите адрес WebSocket Streamer.bot"
            );
            services::save(&self.dir.join("viewers.json"), &cfg)?;
            self.error = "Настройки сохранены".into();
            if export {
                let mut cfg = cfg;
                cfg["password"] = json!(self.password);
                let slots = self.viewers.enabled_slots();
                cfg["enabled"] = json!(slots);
                cfg["style"] = json!(self.viewers.default_slot(&slots).map_or(-1, |i| i as i64));
                let specs = self.viewers.active_specs(list(&defaults));
                let sprites = match &self.viewers.custom_pack {
                    Some(pack) => pack.overlay_sprites(&specs),
                    None => json!(specs),
                }
                .to_string()
                .replace('<', r"\u003c");
                let overlay = include_str!("../assets/viewers.html")
                    .replacen("__SPRITES__", &sprites, 1)
                    .replacen("__SETTINGS__", &cfg.to_string().replace('<', r"\u003c"), 1)
                    .replacen(
                        "__STREAMERBOT__",
                        include_str!("../assets/streamerbot.js"),
                        1,
                    );
                self.output("obs-viewers.html", overlay)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn deleting_packs_keeps_another_selection_and_resets_the_deleted_selection() -> Result<()> {
        let dir =
            env::temp_dir().join(format!("streamhelper-viewers-{:x}", rand::random::<u128>()));
        fs::create_dir(&dir)?;
        let result = (|| {
            let source = dir.join("test.zip");
            let mut zip = zip::ZipWriter::new(fs::File::create(&source)?);
            for index in 0..5 {
                zip.start_file(
                    format!("sprite-{index}.png"),
                    zip::write::SimpleFileOptions::default(),
                )?;
                zip.write_all(include_bytes!("../assets/icon.png"))?;
            }
            zip.start_file(
                "sprite-0-skill.png",
                zip::write::SimpleFileOptions::default(),
            )?;
            zip.write_all(include_bytes!("../assets/icon.png"))?;
            zip.finish()?;

            let url = "ws://localhost:8080/";
            let mut viewers = ViewerSettings::load(&dir, url);
            viewers.import_pack(&dir, &source)?;
            let inactive = viewers.pack_name.clone().unwrap();
            viewers.set_option("enabled", json!([true, false, false, false, false]));
            viewers.set_option("skills", json!(["ripple"]));
            let defaults: Value = serde_json::from_str(SPRITES)?;
            viewers.import_pack(&dir, &source)?;
            let active = viewers.pack_name.clone().unwrap();

            assert_eq!(viewers.enabled_slots(), [0, 1, 2, 3, 4]);
            let specs = viewers.active_specs(list(&defaults));
            assert_eq!(specs[0]["skill"]["kind"], "sprite");
            let sprites = viewers
                .custom_pack
                .as_ref()
                .unwrap()
                .overlay_sprites(&specs);
            assert!(
                sprites[0]["skillPng"]
                    .as_str()
                    .unwrap()
                    .starts_with("data:image/png;base64,")
            );
            viewers.set_pack(&dir, inactive.clone())?;
            assert_eq!(viewers.enabled_slots(), [0]);
            assert_eq!(
                viewers.active_specs(list(&defaults))[0]["skill"]["kind"],
                "ripple"
            );
            viewers.set_pack(&dir, active.clone())?;

            viewers.delete_pack(&dir, &inactive)?;
            assert!(!dir.join("viewer-packs").join(inactive).exists());
            assert_eq!(viewers.pack_name.as_deref(), Some(active.as_str()));
            assert!(viewers.custom_pack.is_some());

            viewers.delete_pack(&dir, &active)?;
            assert!(!dir.join("viewer-packs").join(active).exists());
            assert!(viewers.pack_name.is_none() && viewers.custom_pack.is_none());
            assert!(viewers.packs.is_empty());
            let saved: Value = serde_json::from_slice(&fs::read(dir.join("viewers.json"))?)?;
            assert!(saved["pack"].is_null());
            assert!(source.is_file());
            Ok(())
        })();
        fs::remove_dir_all(&dir)?;
        result
    }
}
