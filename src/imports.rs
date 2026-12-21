use super::*;
use anyhow::{Context as _, ensure};
use egui_file_dialog::{DialogState, FileDialog, FileDialogLabels};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAX_STYLE_BYTES: u64 = 64 * 1024;
const MAX_STYLES: usize = 64;

#[derive(Clone, Copy)]
pub enum AssetAction {
    LoadStyle,
    SaveStyle,
    LoadPack,
}

pub struct AssetDialog {
    action: AssetAction,
    picker: FileDialog,
}

impl AssetDialog {
    fn open(action: AssetAction, data_dir: &Path) -> Self {
        let (extension, title) = match action {
            AssetAction::LoadStyle => ("json", "Выберите файл оформления чата"),
            AssetAction::SaveStyle => ("json", "Сохранить оформление чата"),
            AssetAction::LoadPack => ("zip", "Выберите ZIP с пятью персонажами"),
        };
        let dir = env::var_os("USERPROFILE")
            .or_else(|| env::var_os("HOME"))
            .map(|home| PathBuf::from(home).join("Downloads"))
            .filter(|path| path.is_dir())
            .unwrap_or_else(|| data_dir.to_owned());
        let mut picker = FileDialog::new()
            .initial_directory(dir)
            .labels(FileDialogLabels {
                title_select_file: title.into(),
                title_save_file: title.into(),
                open_button: "Открыть".into(),
                save_button: "Сохранить".into(),
                cancel_button: "Отмена".into(),
                cancel: "Отмена".into(),
                heading_places: "Места".into(),
                heading_devices: "Устройства".into(),
                home_dir: "Домашняя папка".into(),
                desktop_dir: "Рабочий стол".into(),
                documents_dir: "Документы".into(),
                downloads_dir: "Загрузки".into(),
                selected_file: "Выбранный файл".into(),
                file_name: "Имя файла".into(),
                file_filter_all_files: "Все файлы".into(),
                ..Default::default()
            })
            .add_file_filter(
                extension,
                Arc::new(move |path| has_extension(path, extension)),
            )
            .default_file_filter(extension)
            .default_file_name("StreamHelper-chat-style.json")
            .allow_file_overwrite(false);
        match action {
            AssetAction::SaveStyle => picker.save_file(),
            _ => picker.pick_file(),
        }
        Self { action, picker }
    }
}

pub fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
}

pub fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    ensure!(path.metadata()?.is_file(), "Нужен обычный файл");
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= limit, "Файл слишком большой");
    Ok(bytes)
}

pub fn style_name(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.trim().is_empty())
        .unwrap_or("Мой стиль")
        .trim()
        .chars()
        .take(64)
        .collect()
}

fn allowed_choice(key: &str, value: &str) -> bool {
    let list: &[&str] = match key {
        "style" => &[
            "crystal", "card", "neon", "caption", "bubble", "terminal", "sunset", "ice",
        ],
        "font" => &[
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
        ],
        "align" => &["left", "right"],
        "widthMode" => &["content", "fixed"],
        "motion" => &["auto", "slide", "fade", "pop", "none"],
        "exitMotion" => &["up", "fade", "shrink", "none"],
        "easing" => &["out", "soft", "linear"],
        "accent" | "text" | "background" => {
            return value.len() == 7
                && value.starts_with('#')
                && value[1..].bytes().all(|c| c.is_ascii_hexdigit());
        }
        _ => return false,
    };
    list.contains(&value)
}

pub fn style_settings(value: &Value, defaults: &Value) -> Result<Value> {
    let obj = value
        .as_object()
        .context("В файле нужны настройки оформления в формате JSON")?;
    let mut settings = json!({});
    for (key, value) in obj {
        if matches!(
            key.as_str(),
            "url" | "password" | "theme" | "sevenTvChannel"
        ) || defaults.get(key).is_none()
        {
            continue;
        }
        let valid = match defaults[key] {
            Value::String(_) => value.as_str().is_some_and(|v| allowed_choice(key, v)),
            Value::Bool(_) => value.is_boolean(),
            Value::Number(_) => {
                let (min, max) = match key.as_str() {
                    "opacity" => (0, 100),
                    "radius" | "gap" => (0, 32),
                    "size" => (12, 48),
                    "limit" => (1, 40),
                    "ttl" => (0, 300),
                    "width" => (45, 100),
                    "nickSize" => (60, 140),
                    "enterMs" | "shiftMs" | "exitMs" => (0, 2000),
                    "motionDistance" => (6, 120),
                    _ => continue,
                };
                value.as_i64().is_some_and(|n| (min..=max).contains(&n))
            }
            _ => false,
        };
        ensure!(valid, "Недопустимое значение поля «{key}»");
        settings[key] = value.clone();
    }
    ensure!(
        !settings.as_object().unwrap().is_empty(),
        "В файле нет поддерживаемых настроек чата"
    );
    Ok(settings)
}

pub fn load_style_library(dir: &Path, defaults: &Value) -> Vec<Value> {
    read_bounded(
        &dir.join("imported-chat-styles.json"),
        MAX_STYLES as u64 * 4096,
    )
    .ok()
    .and_then(|bytes| serde_json::from_slice::<Vec<Value>>(&bytes).ok())
    .unwrap_or_default()
    .into_iter()
    .take(MAX_STYLES)
    .filter_map(|value| {
        let name = value["name"]
            .as_str()?
            .trim()
            .chars()
            .take(80)
            .collect::<String>();
        let settings = style_settings(&value["settings"], defaults).ok()?;
        Some(json!({"name":name,"settings":settings}))
    })
    .collect()
}

impl Panel {
    pub fn asset_picker(&mut self, action: AssetAction) {
        self.asset_dialog = Some(AssetDialog::open(action, &self.dir));
    }

    pub fn update_asset_picker(&mut self, ctx: &Context) -> Result<()> {
        let Some(dialog) = &mut self.asset_dialog else {
            return Ok(());
        };
        dialog.picker.update(ctx);
        if dialog.picker.state() == DialogState::Cancelled {
            self.asset_dialog = None;
            return Ok(());
        }

        let Some(path) = dialog.picker.take_picked() else {
            return Ok(());
        };
        let action = dialog.action;
        self.asset_dialog = None;
        match action {
            AssetAction::LoadStyle => self.import_style(&path),
            AssetAction::SaveStyle => self.export_style(path),
            AssetAction::LoadPack => {
                let name = self.viewers.import_pack(&self.dir, &path)?;
                self.error = format!("Добавлен пак «{name}»");
                Ok(())
            }
        }
    }

    fn import_style(&mut self, path: &Path) -> Result<()> {
        ensure!(has_extension(path, "json"), "Выберите файл .json");
        ensure!(
            self.imported_styles.len() < MAX_STYLES,
            "Допустимо до {MAX_STYLES} импортированных стилей"
        );
        let value: Value = serde_json::from_slice(&read_bounded(path, MAX_STYLE_BYTES)?)
            .context("Не удалось прочитать файл стиля JSON")?;
        let settings = style_settings(
            value.get("settings").unwrap_or(&value),
            &self.styles["defaults"],
        )?;
        let base = value["name"]
            .as_str()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(|name| name.chars().take(64).collect())
            .unwrap_or_else(|| style_name(path));
        let mut name = base.clone();
        let mut number = 2;
        while self
            .imported_styles
            .iter()
            .any(|entry| entry["name"] == name)
        {
            name = format!("{base} ({number})");
            number += 1;
        }
        let mut library = self.imported_styles.clone();
        library.push(json!({"name":name, "settings":settings}));
        services::save(&self.dir.join("imported-chat-styles.json"), &json!(library))?;
        self.imported_styles = library;
        self.apply_imported_style(self.imported_styles.len() - 1)
    }

    pub fn apply_imported_style(&mut self, index: usize) -> Result<()> {
        let Some(style) = self.imported_styles.get(index) else {
            return Ok(());
        };
        let mut settings = self.settings.clone();
        // Keep the connection and other settings outside the file's supplied values.
        for (key, value) in style["settings"].as_object().unwrap() {
            settings[key] = value.clone();
        }
        services::save(&self.dir.join("settings.json"), &settings)?;
        self.settings = settings;
        self.error = format!("Применён стиль «{}»", text(&style["name"]));
        Ok(())
    }

    fn export_style(&mut self, mut path: PathBuf) -> Result<()> {
        if path.extension().is_none() {
            path.set_extension("json");
        }
        ensure!(
            has_extension(&path, "json"),
            "Файл стиля должен иметь расширение .json"
        );
        let settings = style_settings(&self.settings, &self.styles["defaults"])?;
        let value = json!({"name": style_name(&path),"settings":settings});
        let bytes = serde_json::to_vec_pretty(&value)?;
        fs::File::create_new(&path)
            .context("Не удалось создать файл. Если имя занято, выберите другое")?
            .write_all(&bytes)?;
        self.error = format!("Стиль сохранён в {}", path.display());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styles_cannot_change_connection_settings() -> Result<()> {
        let defaults: Value = serde_json::from_str(include_str!("../assets/styles.json"))?;
        let source = json!({"accent":"#ffdddd","limit":15,"style":"crystal","url":"ws://unwanted/",
            "password":"ignored","sevenTvChannel":"12345"});
        assert_eq!(
            style_settings(&source, &defaults["defaults"])?,
            json!({"accent":"#ffdddd","limit":15,"style":"crystal"})
        );
        assert!(style_settings(&json!({"limit":300}), &defaults["defaults"]).is_err());
        assert!(
            style_settings(&json!({"accent":"red; color:black"}), &defaults["defaults"]).is_err()
        );
        Ok(())
    }
}
