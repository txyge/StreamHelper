#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod bot;
mod db;
mod services;
mod views;
use anyhow::Result;
use db::*;
use eframe::egui::{self, *};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use services::Job;
use std::{env, fs, path::PathBuf, sync::mpsc, thread, time::Duration};
type Sender = mpsc::SyncSender<Event>;
enum Event {
    Bot(String),
    Chat(String, String),
    Da(String),
    Finish(i64),
}
const GREEN: Color32 = Color32::from_rgb(156, 242, 196);
const INK: Color32 = Color32::from_rgb(16, 39, 35);
const PURPLE: Color32 = Color32::from_rgb(218, 201, 255);
fn action(ui: &mut Ui, label: &str) -> bool {
    ui.add(
        Button::new(RichText::new(label).strong().color(INK))
            .fill(GREEN)
            .corner_radius(8),
    )
    .clicked()
}
fn card() -> Frame {
    Frame::group(&Style::default())
        .inner_margin(18)
        .corner_radius(14)
        .stroke(Stroke::NONE)
        .fill(Color32::from_rgba_unmultiplied(104, 159, 139, 23))
}
fn main() -> Result<()> {
    let mut dir = PathBuf::from(
        env::var_os("LOCALAPPDATA")
            .or_else(|| env::var_os("XDG_DATA_HOME"))
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").unwrap_or_default())
                    .join(".local/share")
                    .into_os_string()
            }),
    )
    .join("StreamHelper");
    let mut port = 18768;
    let mut args = env::args_os().skip(1);
    while let Some(key) = args.next() {
        match key.to_str() {
            Some("--data") => {
                dir = PathBuf::from(args.next().ok_or_else(|| anyhow::anyhow!("--data"))?)
            }
            Some("--port") => port = args.next().unwrap_or_default().to_string_lossy().parse()?,
            _ => anyhow::bail!("--data DIR --port PORT"),
        }
    }
    fs::create_dir_all(&dir)?;
    let db = open(&dir)?;
    init(&db)?;
    let (tx, rx) = mpsc::sync_channel(256);
    let services = services::launch(dir.clone(), port, tx.clone());
    let mut socket_db = open(&dir)?;
    let address = env::var("STREAMERBOT_WS").unwrap_or_else(|_| "ws://127.0.0.1:8080/".into());
    let password = env::var("STREAMERBOT_PASSWORD").unwrap_or_default();
    let styles: Value = serde_json::from_str(include_str!("../assets/styles.json"))?;
    let mut settings = styles["defaults"].clone();
    settings["url"] = json!(address);
    if let Ok(bytes) = fs::read(dir.join("settings.json")) {
        if let Ok(Value::Object(saved)) = serde_json::from_slice(&bytes) {
            for (k, v) in saved {
                if settings.get(&k).is_some() || k == "theme" {
                    settings[k] = v
                }
            }
        }
    }
    thread::spawn(move || {
        loop {
            if let Err(e) = bot::listen(&mut socket_db, &tx, &address, &password) {
                if tx
                    .send(Event::Bot(format!("Нет связи со Streamer.bot · {e}")))
                    .is_err()
                {
                    break;
                }
            }
            thread::sleep(Duration::from_secs(5));
        }
    });
    let mut viewport = ViewportBuilder::default()
        .with_inner_size([1130., 770.])
        .with_min_inner_size([810., 540.]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(icon)
    }
    let options = eframe::NativeOptions {
        viewport,
        multisampling: 0,
        ..Default::default()
    };
    let error = services
        .as_ref()
        .err()
        .map(ToString::to_string)
        .unwrap_or_default();
    let app = Panel {
        dir,
        port,
        db,
        rx,
        jobs: services.ok(),
        error,
        settings,
        styles,
        guide: serde_json::from_str(include_str!("../assets/guide.json"))?,
        screen: Screen::Guide,
        step: 0,
        target: 0,
        texture: None,
        zoom: false,
        audio: false,
        speed: 5,
        bot: "Подключение…".into(),
        da: String::new(),
        client: String::new(),
        secret: String::new(),
        chat: vec![],
        demo: true,
        password: String::new(),
        id: None,
        follow: true,
        confirm: None,
        title: String::new(),
        label: String::new(),
        note: String::new(),
        pending: false,
        pop: [false; 2],
        sessions: vec![],
        marks: vec![],
        questions: vec![],
        report: Value::Null,
        version: -1,
        dirty: true,
    };
    eframe::run_native(
        "StreamHelper",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.all_styles_mut(|s| {
                if s.visuals.dark_mode {
                    s.visuals.panel_fill = Color32::from_rgb(15, 27, 24);
                    s.visuals.widgets.noninteractive.fg_stroke.color =
                        Color32::from_rgb(215, 232, 224);
                    s.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(230, 242, 235);
                }
                s.spacing.item_spacing = vec2(10., 10.);
                s.spacing.button_padding = vec2(14., 9.);
                s.spacing.interact_size.y = 34.;
                for (kind, font) in &mut s.text_styles {
                    font.size = if *kind == TextStyle::Heading {
                        25.
                    } else {
                        16.
                    };
                }
                s.visuals.selection.bg_fill = Color32::from_rgb(42, 112, 89);
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Guide,
    Dashboard,
    Chat,
    Connections,
    Report,
}
struct Panel {
    dir: PathBuf,
    port: u16,
    db: Connection,
    rx: mpsc::Receiver<Event>,
    jobs: Option<mpsc::Sender<Job>>,
    error: String,
    settings: Value,
    styles: Value,
    guide: Value,
    screen: Screen,
    step: usize,
    target: usize,
    texture: Option<(String, TextureHandle)>,
    zoom: bool,
    audio: bool,
    speed: i32,
    bot: String,
    da: String,
    client: String,
    secret: String,
    chat: Vec<(String, String)>,
    demo: bool,
    password: String,
    id: Option<i64>,
    follow: bool,
    confirm: Option<Option<i64>>,
    title: String,
    label: String,
    note: String,
    pending: bool,
    pop: [bool; 2],
    sessions: Vec<Value>,
    marks: Vec<Value>,
    questions: Vec<Value>,
    report: Value,
    version: i64,
    dirty: bool,
}
impl Panel {
    fn job(&mut self, job: Job) {
        if let Some(jobs) = &self.jobs {
            if jobs.send(job).is_ok() {
                self.da = "Обработка запроса…".into();
                return;
            }
        }
        self.error = "Сервис недоступен. Проверьте локальный порт.".into();
    }
    fn refresh(&mut self) -> Result<()> {
        let version = self
            .db
            .query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0))?;
        if !self.dirty && version == self.version {
            return Ok(());
        }
        let tr = self.db.unchecked_transaction()?;
        self.sessions = rows(&tr, "SELECT * FROM sessions ORDER BY id DESC", [])?;
        if self.follow || !self.sessions.iter().any(|v| v["id"].as_i64() == self.id) {
            self.follow = true;
            self.id = self.sessions.first().and_then(|v| v["id"].as_i64());
        }
        if let Some(id) = self.id {
            self.report = report(&tr, id)?;
            self.marks = rows(
                &tr,
                "SELECT * FROM marks WHERE session_id=? ORDER BY id DESC",
                [id],
            )?;
            self.questions = rows(
                &tr,
                "SELECT * FROM questions WHERE session_id=? ORDER BY answered,id",
                [id],
            )?;
        } else {
            self.report = Value::Null;
            self.questions.clear();
            self.marks.clear();
        }
        tr.commit()?;
        self.dirty = false;
        self.version = version;
        Ok(())
    }
    fn output(&mut self, name: &str, body: String) -> Result<()> {
        let folder = self.dir.join("Export");
        fs::create_dir_all(&folder)?;
        let path = folder.join(name);
        fs::write(&path, body)?;
        self.error = format!("Сохранено в {}", path.display());
        #[cfg(windows)]
        std::process::Command::new("explorer.exe")
            .arg(folder)
            .spawn()?;
        #[cfg(not(windows))]
        std::process::Command::new("xdg-open").arg(folder).spawn()?;
        Ok(())
    }
    fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("nav")
            .exact_width(206.)
            .resizable(false)
            .frame(Frame::new().inner_margin(16).fill(INK))
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(Color32::WHITE);
                ui.add_space(10.);
                ui.label(
                    RichText::new("StreamHelper")
                        .strong()
                        .size(23.)
                        .color(GREEN),
                );
                ui.add_space(24.);
                for (page, label) in [
                    (Screen::Dashboard, "Панель эфира"),
                    (Screen::Report, "Итог трансляции"),
                    (Screen::Chat, "Чат для OBS"),
                    (Screen::Connections, "Подключения"),
                ] {
                    if ui
                        .add_sized(
                            [ui.available_width(), 42.],
                            Button::new(label).fill(if self.screen == page {
                                Color32::from_rgb(43, 83, 71)
                            } else {
                                INK
                            }),
                        )
                        .clicked()
                    {
                        self.screen = page;
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.spacing_mut().button_padding.x = 4.;
                    ui.spacing_mut().item_spacing.x = 3.;
                    ui.horizontal(|ui| {
                        for (idx, name) in ["Авто", "Свет", "Тёмная"].iter().enumerate()
                        {
                            if ui
                                .selectable_label(
                                    self.settings["theme"].as_u64().unwrap_or(0) == idx as u64,
                                    *name,
                                )
                                .clicked()
                            {
                                self.settings["theme"] = json!(idx);
                                if let Err(e) =
                                    services::save(&self.dir.join("settings.json"), &self.settings)
                                {
                                    self.error = e.to_string()
                                }
                            }
                        }
                    });
                    ui.separator();
                    if ui
                        .add_sized(
                            [ui.available_width(), 42.],
                            Button::new(RichText::new("Настройка OBS").color(INK).strong())
                                .fill(PURPLE),
                        )
                        .clicked()
                    {
                        self.screen = Screen::Guide;
                        self.go(1);
                    }
                });
            });
    }
    fn history(&mut self, ui: &mut Ui) -> Result<()> {
        if self.sessions.is_empty() {
            return Ok(());
        }
        ui.label("История эфиров");
        let label = |v: &Value| {
            format!(
                "{}   ·   {}",
                if v["ended"].is_null() {
                    "В эфире".into()
                } else {
                    date(v["started"].as_f64().unwrap_or_default())
                },
                text(&v["title"])
            )
        };
        ComboBox::from_id_salt("history")
            .width(ui.available_width())
            .truncate()
            .selected_text(
                self.sessions
                    .iter()
                    .find(|v| v["id"].as_i64() == self.id)
                    .map(label)
                    .unwrap_or_default(),
            )
            .show_ui(ui, |ui| {
                for s in &self.sessions {
                    if ui
                        .selectable_label(s["id"].as_i64() == self.id, label(s))
                        .clicked()
                    {
                        self.id = s["id"].as_i64();
                        self.follow = s["ended"].is_null();
                        self.dirty = true;
                    }
                }
            });
        self.refresh()
    }
    fn dashboard(&mut self, ui: &mut Ui) -> Result<()> {
        self.history(ui)?;
        let active = self.sessions.iter().any(|s| s["ended"].is_null());
        if !active {
            let mut launch = false;
            card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.heading("Новая сессия");
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut self.title)
                            .hint_text("Название эфира")
                            .char_limit(120)
                            .desired_width(320.),
                    );
                    launch = action(ui, "Начать сессию");
                });
            });
            if launch {
                let tr = self.db.transaction()?;
                start(&tr, &self.title, now())?;
                tr.commit()?;
                self.error.clear();
                self.title.clear();
                self.follow = true;
                self.dirty = true;
                self.refresh()?;
            }
        }
        let Some(id) = self.id else {
            ui.label("Для автоматического старта подключите Streamer.bot.");
            return Ok(());
        };
        let live = self.report["ended_at"].is_null();
        let mut finish = false;
        let t = self.report["started_at"].as_f64().unwrap_or_default();
        card().fill(Color32::from_rgb(21, 68, 59)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.colored_label(
                GREEN,
                if live {
                    "В эфире"
                } else {
                    "Эфир завершён"
                },
            );
            ui.label(
                RichText::new(text(&self.report["title"]))
                    .strong()
                    .size(24.)
                    .color(Color32::WHITE),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(clock(
                        self.report["ended_at"].as_f64().unwrap_or_else(now) - t,
                    ))
                    .monospace()
                    .size(32.)
                    .color(GREEN),
                );
                ui.colored_label(Color32::WHITE, date(t));
                if live {
                    finish = ui.button("Завершить сессию").clicked();
                } else if ui.button("Удалить эфир").clicked() {
                    self.confirm = Some(Some(id))
                }
            });
        });
        if finish {
            if self.db.execute(
                "UPDATE sessions SET ended=max(started,?) WHERE id=? AND ended IS NULL",
                params![now(), id],
            )? > 0
            {
                self.job(Job::Sync(id, true));
            }
            self.dirty = true;
            self.refresh()?;
        }
        ui.columns(2, |cols| -> Result<()> {
            for (i, col) in cols.iter_mut().enumerate() {
                card().show(col, |ui| self.work(ui, i, false)).inner?;
            }
            Ok(())
        })?;
        if self.sessions.iter().any(|s| !s["ended"].is_null())
            && ui.button("Очистить историю").clicked()
        {
            self.confirm = Some(None)
        }
        Ok(())
    }
    fn work(&mut self, ui: &mut Ui, i: usize, popup: bool) -> Result<()> {
        let Some(id) = self.id else { return Ok(()) };
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.heading(["Таймкоды", "Вопросы"][i]);
            if !popup && ui.small_button("В окно").clicked() {
                self.pop[i] = true;
            }
        });
        if i == 0 {
            if self.report["ended_at"].is_null() {
                ui.add(
                    TextEdit::singleline(&mut self.label)
                        .char_limit(120)
                        .hint_text("Подпись момента")
                        .desired_width(f32::INFINITY),
                );
                ui.add(
                    TextEdit::singleline(&mut self.note)
                        .char_limit(500)
                        .hint_text("Заметка")
                        .desired_width(f32::INFINITY),
                );
                if action(ui, "Поставить таймкод") {
                    anyhow::ensure!(!self.label.trim().is_empty(), "Добавьте подпись момента");
                    anyhow::ensure!(self.db.execute("INSERT INTO marks(session_id,seconds,label,note) SELECT id,cast(max(0,?-started) AS INTEGER),?,? FROM sessions WHERE id=? AND ended IS NULL",params![now(),self.label.trim(),self.note.trim(),id])?>0,"Эфир завершён");
                    self.error.clear();
                    self.label.clear();
                    self.note.clear();
                    self.dirty = true;
                }
            }
            for mark in &self.marks {
                ui.separator();
                ui.strong(format!(
                    "{}   {}",
                    clock(mark["seconds"].as_f64().unwrap_or_default()),
                    text(&mark["label"])
                ));
                if mark["note"] != "" {
                    ui.label(text(&mark["note"]));
                }
            }
        } else {
            ui.checkbox(&mut self.pending, "Только без ответа");
            let mut count = 0;
            for q in &self.questions {
                let answered = q["answered"] == 1;
                if answered && self.pending {
                    continue;
                }
                count += 1;
                ui.separator();
                ui.strong(text(&q["nick"]));
                ui.label(text(&q["body"]));
                if answered {
                    ui.weak("Отвечен");
                } else if ui.small_button("Отметить отвеченным").clicked() {
                    self.db.execute(
                        "UPDATE questions SET answered=1 WHERE id=? AND session_id=?",
                        params![q["id"].as_i64(), id],
                    )?;
                    self.dirty = true;
                }
            }
            if count == 0 {
                ui.weak("Вопросы из чата появятся по команде !вопрос");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elapsed_time_uses_whole_seconds() {
        assert_eq!(clock(8.371519804), "00:00:08");
        assert_eq!(clock(3600.8), "01:00:00");
        assert_eq!(clock(-1.), "00:00:00");
    }
    #[test]
    fn twitch_history_is_idempotent() -> Result<()> {
        let db = Connection::open_in_memory()?;
        init(&db)?;
        let mut topic = bot::Topic::default();
        let mut send = |kind: &str, data: Value| {
            topic.apply(
                &db,
                &json!({"event":{"source":"Twitch","type":kind},"data":data}),
            )
        };
        let stream = json!({"id":"one","title":"Первый","game":{"Name":"Minecraft"}});
        send("StreamOnline", stream.clone())?;
        send("StreamOnline", stream.clone())?;
        send("StreamUpdate", json!({"status":"Строим базу"}))?;
        for _ in 0..2 {
            send(
                "ChatMessage",
                json!({"messageId":"q","user":{"id":"mod","name":"Мод","badges":[{"name":"moderator"}]},"text":"!Вопрос Где база?"}),
            )?;
        }
        assert!(remove(&db, Some(1)).is_err());
        assert_eq!(send("StreamOffline", json!({}))?, Some(1));
        let report = report(&db, 1)?;
        assert_eq!(report["moderators"], json!(["Мод"]));
        assert_eq!(report["title"], "Строим базу");
        assert_eq!(
            rows(&db, "SELECT body FROM questions", [])?,
            vec![json!({"body":"Где база?"})]
        );
        send("StreamOnline", json!({"id":"two"}))?;
        remove(&db, None)?;
        send("StreamOnline", stream)?;
        assert_eq!(
            rows(&db, "SELECT id FROM sessions", [])?,
            vec![json!({"id":2})]
        );
        Ok(())
    }
}
