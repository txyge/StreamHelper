use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension, params, types::ValueRef};
use serde_json::{Value, json};
use std::path::Path;
pub fn now() -> f64 {
    chrono::Utc::now().timestamp_millis() as f64 / 1000.
}
pub fn clock(t: f64) -> String {
    let s = t as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
pub fn date(t: f64) -> String {
    chrono::DateTime::from_timestamp(t as i64, 0)
        .unwrap_or_default()
        .with_timezone(&chrono::Local)
        .format("%d.%m.%Y %H:%M:%S")
        .to_string()
}
pub fn open(dir: &Path) -> Result<Connection> {
    let db = Connection::open(dir.join("streamhelper.sqlite"))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=2000;")?;
    Ok(db)
}
pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(include_str!("../schema.sql"))?;
    db.execute_batch(include_str!("../assets/integrations.sql"))?;
    Ok(())
}
pub fn start(db: &Connection, title: &str, t: f64) -> Result<i64> {
    ensure!(!title.trim().is_empty(), "Введите название эфира");
    let id: i64 = db.query_row(
        "UPDATE session_sequence SET last_id=last_id+1 WHERE id=1 RETURNING last_id",
        [],
        |r| r.get(0),
    )?;
    db.execute(
        "INSERT INTO sessions(id,title,started) VALUES(?,?,?)",
        params![id, title.trim(), t],
    )?;
    Ok(id)
}
pub fn remove(db: &Connection, id: Option<i64>) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    let filter = "SELECT id FROM sessions WHERE ended IS NOT NULL AND (?1 IS NULL OR id=?1)";
    tx.execute(&format!("INSERT OR IGNORE INTO removed_twitch_streams SELECT external_id FROM bot_streams WHERE external_id IS NOT NULL AND session_id IN ({filter})"),[id])?;
    for table in [
        "questions",
        "messages",
        "marks",
        "rules",
        "clips",
        "recordings",
        "bot_streams",
        "bot_people",
        "bot_topics",
        "session_donations",
        "donation_sync",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE session_id IN ({filter})"),
            [id],
        )?;
    }
    ensure!(
        tx.execute(
            &format!("DELETE FROM sessions WHERE id IN ({filter})"),
            [id]
        )? > 0,
        "Нет завершённых эфиров для удаления"
    );
    tx.commit()?;
    Ok(())
}
pub fn rows(db: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<Value>> {
    let mut stmt = db.prepare_cached(sql)?;
    let mut rows = stmt.query(args)?;
    let mut result = vec![];
    while let Some(row) = rows.next()? {
        let mut obj = json!({});
        for (i, name) in row.as_ref().column_names().iter().enumerate() {
            obj[*name] = match row.get_ref(i)? {
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(n) => json!(n),
                ValueRef::Text(s) => json!(std::str::from_utf8(s)?),
                _ => Value::Null,
            };
        }
        result.push(obj)
    }
    Ok(result)
}
pub fn report(db: &Connection, id: i64) -> Result<Value> {
    let (title, start, end): (String, f64, Option<f64>) = db.query_row(
        "SELECT title,started,ended FROM sessions WHERE id=?",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let until = end.unwrap_or_else(now);
    let people = rows(
        db,
        "SELECT name,moderator FROM bot_people WHERE session_id=? ORDER BY name COLLATE NOCASE",
        [id],
    )?;
    let synced: Option<f64> = db
        .query_row(
            "SELECT fetched_at FROM donation_sync WHERE session_id=?",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(
        json!({"session_id":id,"title":title,"started_at":start,"ended_at":end,"duration":(until-start) as u64,
"topics":rows(db,"SELECT occurred,category,title FROM bot_topics WHERE session_id=? ORDER BY occurred",[id])?,
"viewers":people.iter().map(|p|&p["name"]).collect::<Vec<_>>(),
"moderators":people.iter().filter(|p|p["moderator"]==1).map(|p|&p["name"]).collect::<Vec<_>>(),
"donations":rows(db,"SELECT occurred,name,amount,currency FROM session_donations WHERE session_id=? AND occurred BETWEEN ? AND ? ORDER BY occurred,id",params![id,start,until])?,"donations_synced":synced}),
    )
}
pub fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
pub fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn credits(r: &Value) -> String {
    let mut lines = vec![
        text(&r["title"]).into(),
        format!(
            "Длительность: {}",
            clock(r["duration"].as_f64().unwrap_or_default())
        ),
    ];
    for (name, key) in [
        ("Начало", "started_at"),
        ("Завершение", "ended_at"),
        ("История донатов обновлена", "donations_synced"),
    ] {
        if let Some(t) = r[key].as_f64() {
            lines.push(format!("{name}: {}", date(t)))
        }
    }
    for (name, key) in [
        ("Категории и темы", "topics"),
        ("Обнаруженные зрители", "viewers"),
        ("Модераторы на эфире", "moderators"),
        ("Донаты за эфир", "donations"),
    ] {
        lines.push(format!("\n{name}"));
        if list(&r[key]).is_empty() {
            lines.push(
                if key == "donations" && r["donations_synced"].is_null() {
                    "История не загружена"
                } else {
                    "Нет записей"
                }
                .into(),
            )
        }
        for v in list(&r[key]) {
            let at = || date(v["occurred"].as_f64().unwrap_or_default());
            lines.push(match key {
                "topics" => format!(
                    "{} · {} · {}",
                    at(),
                    text(&v["category"]),
                    text(&v["title"])
                ),
                "donations" => format!(
                    "{} · {} · {} {}",
                    at(),
                    text(&v["name"]),
                    text(&v["amount"]),
                    text(&v["currency"])
                ),
                _ => text(v).into(),
            })
        }
    }
    lines.join("\n")
}
