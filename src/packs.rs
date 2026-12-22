use super::*;
use anyhow::{Context as _, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{ImageFormat, ImageReader, RgbaImage};
use imports::{has_extension, read_bounded};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::ZipArchive;

const MAX_ZIP: u64 = 10 * 1024 * 1024;
const MAX_PNG: u64 = 2 * 1024 * 1024;
const MAX_PACKS: usize = 32;

struct Sprite {
    name: String,
    png: Vec<u8>,
    image: RgbaImage,
    frames: u32,
    skill: Option<(Vec<u8>, RgbaImage)>,
    ability: Option<Value>,
}

pub struct SpritePack {
    sprites: Vec<Sprite>,
    textures: Vec<[TextureHandle; 2]>,
    skill_textures: Vec<Vec<TextureHandle>>,
}

impl SpritePack {
    pub fn from_path(path: &Path) -> Result<Self> {
        Self::read(&read_bounded(path, MAX_ZIP)?)
    }

    fn read(bytes: &[u8]) -> Result<Self> {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).context("Не удалось открыть ZIP")?;
        ensure!(archive.len() <= 128, "Слишком много файлов в архиве");
        let mut manifest = None;
        let mut files = Vec::new();
        let mut skills = std::collections::BTreeMap::new();
        for index in 0..archive.len() {
            let item = archive.by_index(index)?;
            let Some(path) = item.enclosed_name() else {
                anyhow::bail!("Недопустимый путь внутри ZIP")
            };
            if item.is_file() && path == Path::new("pack.json") {
                ensure!(
                    manifest.is_none() && item.size() <= 16_384,
                    "Некорректный pack.json"
                );
                let mut data = Vec::new();
                item.take(16_385).read_to_end(&mut data)?;
                ensure!(data.len() <= 16_384, "pack.json слишком большой");
                manifest = Some(
                    serde_json::from_slice::<Value>(&data)
                        .context("Не удалось прочитать pack.json")?,
                );
                continue;
            }
            if !item.is_file()
                || !has_extension(&path, "png")
                || path.components().any(|part| {
                    let part = part.as_os_str().to_string_lossy();
                    part.starts_with('.') || part == "__MACOSX"
                })
            {
                continue;
            }
            ensure!(item.size() <= MAX_PNG, "Каждый PNG должен весить до 2 МБ");
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            if let Some(hero) = name.strip_suffix("-skill") {
                ensure!(
                    skills.insert(hero.to_owned(), index).is_none(),
                    "Повтор анимации «{hero}»"
                );
            } else {
                files.push((name, index));
            }
        }
        ensure!(
            files.len() == 5,
            "В ZIP должно быть ровно 5 PNG, найдено {}",
            files.len()
        );
        files.sort_unstable();
        ensure!(
            files.windows(2).all(|pair| pair[0].0 != pair[1].0),
            "PNG должны иметь разные имена"
        );
        let heroes = if let Some(manifest) = &manifest {
            let heroes = manifest["heroes"]
                .as_array()
                .context("В pack.json нужен список heroes")?;
            ensure!(heroes.len() == 5, "В pack.json должно быть пять героев");
            let mut ordered = Vec::with_capacity(5);
            for hero in heroes {
                let model = hero["sprite"]
                    .as_str()
                    .context("У героя нужен файл sprite")?
                    .to_lowercase();
                let model = model
                    .strip_suffix(".png")
                    .context("В sprite укажите имя PNG")?;
                let index = files
                    .iter()
                    .position(|(name, _)| name == model)
                    .with_context(|| format!("PNG «{model}» отсутствует или уже назначен"))?;
                ordered.push(files.remove(index));
            }
            files = ordered;
            Some(heroes)
        } else {
            None
        };
        let mut sprites = Vec::with_capacity(5);
        for (slot, (name, index)) in files.into_iter().enumerate() {
            let mut png = Vec::new();
            archive
                .by_index(index)?
                .take(MAX_PNG + 1)
                .read_to_end(&mut png)?;
            ensure!(
                png.len() as u64 <= MAX_PNG,
                "Каждый PNG должен весить до 2 МБ"
            );
            let reader = || ImageReader::with_format(Cursor::new(&png), ImageFormat::Png);
            let frames = if name.ends_with("-walk") { 2 } else { 1 };
            let (width, height) = reader()
                .into_dimensions()
                .with_context(|| format!("«{name}» не является PNG"))?;
            ensure!(
                width >= frames
                    && width % frames == 0
                    && width / frames <= 512
                    && (1..=512).contains(&height),
                "У «{name}» каждый кадр должен быть не больше 512 × 512 px. У -walk.png должно быть два кадра одной ширины"
            );
            let image = reader().decode()?.into_rgba8();
            let hero = name.strip_suffix("-walk").unwrap_or(&name);
            let mut display: String = hero.chars().take(40).collect();
            let mut ability = None;
            let mut skill_file = hero.to_owned();
            if let Some(heroes) = heroes {
                let entry = &heroes[slot];
                let label = |field: &Value, what: &str| -> Result<String> {
                    let value = field.as_str().unwrap_or("").trim();
                    ensure!(
                        !value.is_empty()
                            && value.chars().count() <= 40
                            && !value.chars().any(char::is_control),
                        "Некорректное {what} в pack.json"
                    );
                    Ok(value.to_owned())
                };
                display = label(&entry["name"], "имя героя")?;
                let spec = &entry["skill"];
                let kind = spec["kind"].as_str().unwrap_or("");
                let duration = match kind {
                    "sleep" => 1800,
                    "laser" => 850,
                    "bloom" => 1400,
                    "boost" => 1300,
                    "ripple" => 950,
                    "sprite" => 1000,
                    _ => anyhow::bail!("Неизвестный тип умения у «{display}»"),
                };
                if kind == "sprite" && !spec["file"].is_null() {
                    let file = spec["file"].as_str().unwrap_or("").to_lowercase();
                    skill_file = file
                        .strip_suffix("-skill.png")
                        .context("Укажите PNG анимации с суффиксом -skill.png")?
                        .to_owned();
                }
                ability = Some(
                    json!({"kind":kind, "label":label(&spec["label"], "название умения")?, "duration":duration}),
                );
            }
            let skill = if let Some(index) = skills.remove(&skill_file) {
                let mut png = Vec::new();
                archive
                    .by_index(index)?
                    .take(MAX_PNG + 1)
                    .read_to_end(&mut png)?;
                ensure!(
                    png.len() as u64 <= MAX_PNG,
                    "PNG анимации должен весить до 2 МБ"
                );
                let reader = || ImageReader::with_format(Cursor::new(&png), ImageFormat::Png);
                let (w, h) = reader().into_dimensions()?;
                ensure!(
                    w >= 4 && w % 4 == 0 && w / 4 <= 512 && (1..=512).contains(&h),
                    "У «{hero}-skill.png» должно быть 4 кадра одной ширины, до 512 × 512 px каждый"
                );
                let image = reader().decode()?.into_rgba8();
                Some((png, image))
            } else {
                None
            };
            ensure!(
                ability
                    .as_ref()
                    .is_none_or(|value| value["kind"] != "sprite" || skill.is_some()),
                "У «{display}» не найден PNG умения"
            );
            sprites.push(Sprite {
                name: display,
                ability,
                skill,
                png,
                image,
                frames,
            });
        }
        ensure!(
            skills.is_empty(),
            "У PNG анимации нет соответствующего персонажа"
        );
        ensure!(
            sprites.iter().enumerate().all(|(i, sprite)| sprites[..i]
                .iter()
                .all(|other| other.name.to_lowercase() != sprite.name.to_lowercase())),
            "У персонажей должны быть разные имена"
        );
        Ok(Self {
            sprites,
            textures: vec![],
            skill_textures: vec![],
        })
    }

    pub fn textures(&mut self, ctx: &Context) -> (&[[TextureHandle; 2]], &[Vec<TextureHandle>]) {
        if self.textures.is_empty() {
            for (index, sprite) in self.sprites.iter().enumerate() {
                let w = sprite.image.width() / sprite.frames;
                let h = sprite.image.height();
                let sampling = if w <= 64 && h <= 64 {
                    TextureOptions::NEAREST
                } else {
                    TextureOptions::LINEAR
                };
                let first = ctx.load_texture(
                    format!("custom-sprite-{index}-0"),
                    Self::frame(&sprite.image, 0, w, h),
                    sampling,
                );
                let second = if sprite.frames == 2 {
                    ctx.load_texture(
                        format!("custom-sprite-{index}-1"),
                        Self::frame(&sprite.image, 1, w, h),
                        sampling,
                    )
                } else {
                    first.clone()
                };
                self.textures.push([first, second]);
                let mut skill_frames = Vec::new();
                if let Some((_, image)) = &sprite.skill {
                    let w = image.width() / 4;
                    let h = image.height();
                    for frame in 0..4 {
                        skill_frames.push(ctx.load_texture(
                            format!("custom-skill-{index}-{frame}"),
                            Self::frame(image, frame, w, h),
                            if w <= 64 && h <= 64 {
                                TextureOptions::NEAREST
                            } else {
                                TextureOptions::LINEAR
                            },
                        ));
                    }
                }
                self.skill_textures.push(skill_frames);
            }
        }
        (&self.textures, &self.skill_textures)
    }

    fn frame(image: &RgbaImage, frame: u32, w: u32, h: u32) -> ColorImage {
        let frame = image::imageops::crop_imm(image, w * frame, 0, w, h).to_image();
        ColorImage::from_rgba_unmultiplied([w as usize, h as usize], frame.as_raw())
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.sprites.iter().map(|sprite| sprite.name.as_str())
    }

    pub fn ability(&self, index: usize) -> Option<&Value> {
        self.sprites[index].ability.as_ref()
    }

    pub fn has_skill(&self, index: usize) -> bool {
        self.sprites[index].skill.is_some()
    }

    pub fn overlay_sprites(&self, specs: &[Value]) -> Value {
        json!(
            self.sprites
                .iter()
                .enumerate()
                .map(|(index, sprite)| json!({
                    "name": sprite.name,
                    "skill": specs[index]["skill"],
                    "skillPng": sprite.skill.as_ref().map(|(png, _)| format!("data:image/png;base64,{}", STANDARD.encode(png))),
                    "png": format!("data:image/png;base64,{}", STANDARD.encode(&sprite.png)),
                    "frames": sprite.frames,
                }))
                .collect::<Vec<_>>()
        )
    }
}

pub fn pack_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir.join("viewer-packs"))
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if !entry.file_type().ok()?.is_file() || !has_extension(&entry.path(), "zip") {
                return None;
            }
            entry.file_name().into_string().ok()
        })
        .collect();
    names.sort();
    names.truncate(MAX_PACKS);
    names
}

pub fn import(dir: &Path, path: &Path) -> Result<(String, SpritePack)> {
    ensure!(has_extension(path, "zip"), "Выберите архив .zip");
    ensure!(
        pack_names(dir).len() < MAX_PACKS,
        "Допустимо до {MAX_PACKS} паков"
    );
    let bytes = read_bounded(path, MAX_ZIP)?;
    let pack = SpritePack::read(&bytes)?;
    let stem: String = imports::style_name(path)
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let folder = dir.join("viewer-packs");
    fs::create_dir_all(&folder)?;
    for index in 1..=MAX_PACKS + 1 {
        let name = if index == 1 {
            format!("{stem}.zip")
        } else {
            format!("{stem} ({index}).zip")
        };
        // Prefix avoids Windows device names such as CON and NUL.
        let name = format!("Пак {name}");
        let target = folder.join(&name);
        match fs::File::create_new(&target) {
            Ok(mut file) => {
                if let Err(error) = file.write_all(&bytes) {
                    drop(file);
                    let _ = fs::remove_file(target);
                    return Err(error.into());
                }
                return Ok((name, pack));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
    anyhow::bail!("Не удалось сохранить пак")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_requires_five_png_and_accepts_a_walk_sheet() -> Result<()> {
        fn archive(count: usize, invalid_walk: bool) -> Result<Vec<u8>> {
            let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
            for index in 0..count {
                let name = if index == 0 {
                    "hero-walk.png".into()
                } else {
                    format!("hero-{index}.png")
                };
                let w = if index == 0 && invalid_walk { 7 } else { 8 };
                let mut png = Cursor::new(Vec::new());
                RgbaImage::new(w, 8).write_to(&mut png, ImageFormat::Png)?;
                zip.start_file(name, zip::write::SimpleFileOptions::default())?;
                zip.write_all(&png.into_inner())?;
            }
            Ok(zip.finish()?.into_inner())
        }
        let pack = SpritePack::read(&archive(5, false)?)?;
        assert_eq!(pack.sprites.len(), 5);
        assert!(pack.sprites.iter().any(|sprite| sprite.frames == 2));
        assert!(SpritePack::read(&archive(4, false)?).is_err());
        assert!(SpritePack::read(&archive(5, true)?).is_err());
        Ok(())
    }
}
