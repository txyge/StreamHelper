use super::*;
fn screenshot(name: &str) -> &'static [u8] {
    macro_rules! images{($($key:literal),*)=>{match name{$($key=>include_bytes!(concat!("../assets/obs/",$key,".png")),)*_=>include_bytes!("../assets/obs/studio.png")}}}
    images!(
        "audio", "controls", "keys", "mixer", "output", "scenes", "service", "sources", "video",
        "wizard"
    )
}
fn shot(ui: &mut Ui, tex: &TextureHandle, target: &Value, zoom: bool) -> bool {
    let mut size = tex.size_vec2();
    if !zoom {
        size *= (ui.available_width() / size.x).min(390. / size.y)
    }
    let response = ui.add(egui::Image::new((tex.id(), size)).sense(Sense::click()));
    if target.is_array() {
        let n = |i: usize| target[i].as_f64().unwrap_or_default() as f32 / 100.;
        let rect = Rect::from_min_size(
            response.rect.min + size * vec2(n(1), n(2)),
            size * vec2(n(3), n(4)),
        );
        ui.painter()
            .rect_stroke(rect, 4., Stroke::new(2., GREEN), StrokeKind::Outside);
    }
    response.clicked()
}
fn color(v: &Value) -> Color32 {
    Color32::from_hex(text(v)).unwrap_or(Color32::WHITE)
}
impl Panel {
    pub fn go(&mut self, step: usize) {
        self.step = step;
        self.audio = false;
        self.zoom = false;
        self.target = 0;
    }
    fn lesson(&mut self, ui: &mut Ui) -> Result<()> {
        let n = self.step;
        let data = self.guide[n].clone();
        let total = list(&self.guide).len() - 1;
        ui.horizontal(|ui| {
            ui.label(RichText::new("StreamHelper").strong().size(23.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("В панель >").clicked() {
                    self.screen = Screen::Dashboard;
                }
                if n > 0 {
                    let mut page = n;
                    ComboBox::from_id_salt("steps")
                        .selected_text(format!("Шаг {n} из {total}"))
                        .show_ui(ui, |ui| {
                            for i in 1..=total {
                                ui.selectable_value(
                                    &mut page,
                                    i,
                                    format!("{i}. {}", text(&self.guide[i]["title"])),
                                );
                            }
                        });
                    if page != n {
                        self.go(page);
                    }
                }
            });
        });
        if self.step != n {
            return Ok(());
        }
        ui.add_space(if n == 0 { 65. } else { 18. });
        if n > 0 {
            ui.add(
                ProgressBar::new(n as f32 / total as f32)
                    .desired_height(5.)
                    .fill(Color32::from_rgb(50, 175, 131)),
            );
        }
        let audio = json!([
            ["Звук рабочего стола", 26, 32, 70, 8],
            ["Микрофон", 22, 46, 74, 8]
        ]);
        let (name, targets) = if self.audio {
            ("audio", &audio)
        } else {
            (text(&data["image"]), &data["targets"])
        };
        if self.texture.as_ref().is_none_or(|(key, _)| key != name) {
            let img = image::load_from_memory(screenshot(name))?.into_rgba8();
            let tex = ui.ctx().load_texture(
                name,
                ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    &img,
                ),
                TextureOptions::LINEAR,
            );
            self.texture = Some((name.into(), tex));
        }
        let tex = self.texture.as_ref().unwrap().1.clone();
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            card().show(ui, |ui| {
                ui.label(RichText::new(text(&data["title"])).strong().size(32.));
                ui.label(text(&data["copy"]));
                if n == 1 {
                    ui.hyperlink_to("Скачать OBS Studio", "https://obsproject.com/ru/download");
                }
                for it in list(&data["instructions"]) {
                    ui.label(text(it));
                }
                if n == 5 {
                    ui.add(Slider::new(&mut self.speed, 1..=30).text("Отдача, Мбит/с"));
                    ui.strong(format!(
                        "{} кбит/с · {} при 30 FPS",
                        (self.speed * 700).min(3000),
                        if self.speed < 5 { "480p" } else { "720p" }
                    ));
                }
                ui.add_space(12.);
                ui.horizontal_wrapped(|ui| {
                    if action(
                        ui,
                        if n == total {
                            "Открыть панель >"
                        } else if n == 0 {
                            "Да, начать обучение"
                        } else {
                            "Далее >"
                        },
                    ) {
                        if n == total {
                            self.screen = Screen::Dashboard
                        } else {
                            self.go(n + 1)
                        }
                    }
                    if ui
                        .button(if n == 0 {
                            "Нет, в панель"
                        } else {
                            "< Назад"
                        })
                        .clicked()
                    {
                        if n == 0 {
                            self.screen = Screen::Dashboard
                        } else {
                            self.go(n - 1)
                        }
                    }
                });
            });
            card().fill(INK).show(&mut cols[1], |ui| {
                ui.colored_label(
                    GREEN,
                    if self.audio {
                        "Аудио · Устройства"
                    } else {
                        text(&data["caption"])
                    },
                );
                if shot(ui, &tex, &targets[self.target], false) {
                    self.zoom = true;
                }
                ui.horizontal_wrapped(|ui| {
                    for (i, t) in list(targets).iter().enumerate() {
                        if ui
                            .add(Button::new(RichText::new(text(&t[0])).color(INK)).fill(
                                if self.target == i {
                                    GREEN
                                } else {
                                    Color32::LIGHT_GRAY
                                },
                            ))
                            .clicked()
                        {
                            self.target = i;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Увеличить").clicked() {
                        self.zoom = true;
                    }
                    if n == 6
                        && ui
                            .button(if self.audio {
                                "К микшеру"
                            } else {
                                "Выбор устройств"
                            })
                            .clicked()
                    {
                        self.audio = !self.audio;
                        self.target = 0;
                    }
                    ui.colored_label(Color32::LIGHT_GRAY, "OBS Studio 33.0.3 · Linux");
                });
            });
        });
        if self.zoom {
            Window::new("OBS Studio")
                .open(&mut self.zoom)
                .default_size([850., 550.])
                .show(ui.ctx(), |ui| {
                    ScrollArea::both().show(ui, |ui| {
                        shot(ui, &tex, &targets[self.target], true);
                    });
                });
        }
        Ok(())
    }
    fn connections(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.heading("Streamer.bot");
            ui.label(&self.bot);
            ui.label("В Platforms > Twitch > Accounts войдите как Broadcaster. В Servers/Clients > WebSocket Server задайте 127.0.0.1, порт 8080, путь / и нажмите Start.");
            ui.label("Для другого адреса или пароля задайте STREAMERBOT_WS и STREAMERBOT_PASSWORD перед запуском. Проверьте чат командой !вопрос Как дела?");
            ui.hyperlink_to("Настройка WebSocket", "https://docs.streamer.bot/api/websocket/guide/configuration");
        });
        card().show(ui, |ui| {
            ui.heading("DonationAlerts");
            ui.label(&self.da);
            ui.hyperlink_to(
                "Зарегистрировать приложение в DonationAlerts",
                "https://www.donationalerts.com/apidoc",
            );
            ui.label("Адрес возврата");
            ui.code(format!(
                "http://127.0.0.1:{}/donationalerts/callback",
                self.port
            ));
            ui.add(TextEdit::singleline(&mut self.client).hint_text("Client ID"));
            ui.add(
                TextEdit::singleline(&mut self.secret)
                    .password(true)
                    .hint_text("Client Secret"),
            );
            if action(ui, "Сохранить и подключить") {
                let job = Job::Login(
                    std::mem::take(&mut self.client),
                    std::mem::take(&mut self.secret),
                );
                self.job(job);
            }
            ui.weak("Оставьте оба поля пустыми для входа с сохранёнными настройками.");
        });
    }
    fn summary(&mut self, ui: &mut Ui) -> Result<()> {
        self.history(ui)?;
        let Some(id) = self.id else {
            ui.label("Здесь появится итог первого эфира.");
            return Ok(());
        };
        let mut export = None;
        ui.horizontal_wrapped(|ui| {
            if action(ui, "Обновить донаты") {
                self.job(Job::Sync(id, false));
            }
            if ui.button("Сохранить JSON").clicked() {
                export = Some(true)
            }
            if ui.button("Текст для титров").clicked() {
                export = Some(false)
            }
        });
        if let Some(json) = export {
            let r = report(&self.db, id)?;
            if json {
                self.output(
                    &format!("stream-{id}.json"),
                    serde_json::to_string_pretty(&r)?,
                )?
            } else {
                self.output(&format!("stream-{id}-credits.txt"), credits(&r))?
            }
        }
        ui.label(&self.da);
        if self.jobs.is_some() {
            ui.code(format!(
                "http://127.0.0.1:{}/api/sessions/{id}/summary",
                self.port
            ));
        }
        if self.report["ended_at"].is_null() {
            self.report["duration"] =
                json!((now() - self.report["started_at"].as_f64().unwrap_or_default()) as u64);
        }
        card().show(ui, |ui| {
            ui.label(credits(&self.report));
        });
        Ok(())
    }
    fn editor(&mut self, ui: &mut Ui) -> Result<()> {
        let mut export = false;
        let mut save = false;
        ui.columns(2, |cols| {
            self.preview(&mut cols[0]);
            self.controls(&mut cols[1], &mut save, &mut export);
        });
        if save || export {
            let url = url::Url::parse(text(&self.settings["url"]))?;
            anyhow::ensure!(
                matches!(url.scheme(), "ws" | "wss"),
                "Нужен адрес WebSocket"
            );
            services::save(&self.dir.join("settings.json"), &self.settings)?;
            self.error = "Настройки сохранены".into();
        }
        if export {
            let mut cfg = self.settings.clone();
            cfg["password"] = json!(self.password);
            let body = include_str!("../assets/overlay.html")
                .replace("__SETTINGS__", &cfg.to_string().replace('<', "\\u003c"));
            self.output("obs-chat.html", body)?;
        }
        Ok(())
    }

    fn preview(&mut self, ui: &mut Ui) {
        card().fill(INK).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.colored_label(GREEN, "Предпросмотр");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Пример").clicked() {
                    self.demo = true;
                }
                if ui.button("Чат Twitch").clicked() {
                    self.demo = false;
                }
                if ui.button("Очистить").clicked() {
                    self.demo = false;
                    self.chat.clear();
                }
            });
            if !self.demo {
                ui.colored_label(Color32::WHITE, &self.bot);
            }
            ui.add_space(18.);
            let samples = vec![
                ("neon_fox".into(), "Всем привет, хорошего стрима!".into()),
                ("lisa_live".into(), "Какой сегодня план?".into()),
                ("pixelpilot".into(), "Успел к началу!".into()),
            ];
            let lines = if self.demo { &samples } else { &self.chat };
            let cfg = &self.settings;
            let size = cfg["size"].as_f64().unwrap_or(18.) as f32;
            let limit = cfg["limit"].as_u64().unwrap_or(8) as usize;
            for (nick, body) in lines.iter().skip(lines.len().saturating_sub(limit)) {
                let bg = color(&cfg["background"])
                    .gamma_multiply(cfg["opacity"].as_f64().unwrap_or(0.) as f32 / 100.);
                Frame::new()
                    .inner_margin(10)
                    .corner_radius(cfg["radius"].as_u64().unwrap_or(0) as u8)
                    .fill(bg)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(nick)
                                .size(size)
                                .color(color(&cfg["accent"]))
                                .strong(),
                        );
                        ui.label(RichText::new(body).size(size).color(color(&cfg["text"])));
                    });
            }
        });
        ui.label("В OBS добавьте источник «Браузер», включите «Локальный файл» и выберите obs-chat.html.");
        ui.label("Предпросмотр упрощён. Шрифты, значки и анимации отображаются в OBS.");
    }
    fn controls(&mut self, ui: &mut Ui, save: &mut bool, export: &mut bool) {
        let cfg = &mut self.settings;
        ui.horizontal_wrapped(|ui| {
            for (key, label) in [
                ("crystal", "Кристаллы"),
                ("card", "Карточки"),
                ("neon", "Неон"),
                ("caption", "Текст"),
            ] {
                if ui.selectable_label(cfg["style"] == key, label).clicked() {
                    cfg["style"] = json!(key);
                    for (k, v) in self.styles["presets"][key].as_object().unwrap() {
                        cfg[k] = v.clone()
                    }
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (key, label) in [
                ("accent", "Акцент"),
                ("text", "Текст"),
                ("background", "Плашка"),
            ] {
                let mut c = color(&cfg[key]);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    cfg[key] = json!(format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()))
                }
                ui.label(label);
            }
        });
        ComboBox::from_label("Шрифт")
            .selected_text(text(&cfg["font"]))
            .show_ui(ui, |ui| {
                for key in [
                    "default",
                    "rubik",
                    "trebuchet",
                    "bahnschrift",
                    "georgia",
                    "palatino",
                    "cascadia",
                    "comic",
                    "runes",
                    "italic",
                    "script",
                ] {
                    ui.selectable_value(&mut cfg["font"], json!(key), key);
                }
            });
        ui.horizontal(|ui| {
            ui.selectable_value(&mut cfg["align"], json!("left"), "Слева");
            ui.selectable_value(&mut cfg["align"], json!("right"), "Справа");
        });
        for (k, label, min, max) in [
            ("size", "Размер", 12, 48),
            ("opacity", "Фон, %", 0, 100),
            ("radius", "Скругление", 0, 32),
            ("limit", "Сообщений", 1, 40),
            ("ttl", "Исчезают через, с", 0, 300),
        ] {
            let mut x = cfg[k].as_i64().unwrap_or(min);
            if ui.add(Slider::new(&mut x, min..=max).text(label)).changed() {
                cfg[k] = json!(x);
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (k, label) in [
                ("nickColors", "Цвета ников"),
                ("emotes", "Эмоции"),
                ("badges", "Значки"),
                ("timestamps", "Время"),
            ] {
                let mut x = cfg[k] == true;
                if ui.checkbox(&mut x, label).changed() {
                    cfg[k] = json!(x);
                }
            }
        });
        ui.label("WebSocket для оверлея");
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
            ui.label("Пароль будет записан в HTML. Храните файл локально.");
        }
        *save = ui.button("Сохранить настройки").clicked();
        *export = action(ui, "Сохранить оверлей для OBS");
    }
}
impl eframe::App for Panel {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let theme = match self.settings["theme"].as_u64() {
            Some(1) => ThemePreference::Light,
            Some(2) => ThemePreference::Dark,
            _ => ThemePreference::System,
        };
        if ctx.options(|o| o.theme_preference) != theme {
            ctx.set_theme(theme)
        }
        ctx.request_repaint_after(Duration::from_secs(1));
        for _ in 0..256 {
            let Ok(event) = self.rx.try_recv() else { break };
            match event {
                Event::Bot(s) => self.bot = s,
                Event::Da(s) => self.da = s,
                Event::Finish(id) => self.job(Job::Sync(id, true)),
                Event::Chat(n, b) => {
                    if self.chat.len() >= 40 {
                        self.chat.remove(0);
                    }
                    self.chat.push((n, b));
                }
            }
        }
        if let Err(e) = self.refresh() {
            self.error = e.to_string();
        }
        if self.screen != Screen::Guide {
            self.sidebar(ctx)
        }
        CentralPanel::default().show(ctx, |ui| {
            if !self.error.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("×").clicked() {
                        self.error.clear()
                    }
                    ui.label(&self.error);
                });
            }
            ScrollArea::vertical()
                .id_salt((self.screen as u8, self.step))
                .show(ui, |ui| {
                    ui.add_space(12.);
                    let result = match self.screen {
                        Screen::Guide => self.lesson(ui),
                        Screen::Dashboard => {
                            ui.heading("Панель стримера");
                            self.dashboard(ui)
                        }
                        Screen::Connections => {
                            ui.heading("Подключения");
                            self.connections(ui);
                            Ok(())
                        }
                        Screen::Chat => {
                            ui.heading("Чат для OBS");
                            self.editor(ui)
                        }
                        Screen::Report => {
                            ui.heading("Итог трансляции");
                            self.summary(ui)
                        }
                    };
                    if let Err(e) = result {
                        self.error = e.to_string();
                    }
                });
        });
        if let Some(id) = self.confirm {
            Modal::new(Id::new("remove")).show(ctx, |ui| {
                ui.heading(if id.is_some() {
                    "Удалить выбранный эфир?"
                } else {
                    "Удалить все завершённые эфиры?"
                });
                ui.label(
                    "Таймкоды, вопросы и отчёты будут удалены без возможности восстановления.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Отмена").clicked() {
                        self.confirm = None;
                    }
                    if ui.button("Удалить").clicked() {
                        if let Err(e) = remove(&self.db, id) {
                            self.error = e.to_string()
                        }
                        self.confirm = None;
                        self.dirty = true;
                    }
                });
            });
        }
        for i in 0..2 {
            if self.pop[i] {
                ctx.show_viewport_immediate(
                    ViewportId::from_hash_of(("pop", i)),
                    ViewportBuilder::default()
                        .with_title(["Таймкоды", "Вопросы"][i])
                        .with_inner_size([430., 540.]),
                    |ctx, _| {
                        if ctx.input(|i| i.viewport().close_requested()) {
                            self.pop[i] = false;
                        }
                        CentralPanel::default().show(ctx, |ui| {
                            ScrollArea::vertical().show(ui, |ui| {
                                if let Err(e) = self.work(ui, i, true) {
                                    self.error = e.to_string();
                                }
                            });
                        });
                    },
                );
            }
        }
    }
}
