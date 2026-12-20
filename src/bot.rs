use crate::{Event, Sender, db::*};
use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    net::TcpStream,
    time::{Duration, Instant},
};
const EVENTS: [&str; 12] = [
    "StreamOnline",
    "StreamOffline",
    "StreamUpdate",
    "StreamUpdateGameOnConnect",
    "ChatMessage",
    "PresentViewers",
    "UserBanned",
    "UserTimedOut",
    "UserUnbanned",
    "UserUntimedOut",
    "ChatMessageDeleted",
    "WarnedUser",
];
fn first<'a>(v: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .map(|k| text(&v[k]))
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}
fn stamp(s: &str) -> Option<f64> {
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|x| x.timestamp_millis() as f64 / 1000.)
}
fn presence(db: &Connection, id: i64, u: &Value, forced: bool) -> Result<()> {
    let name = first(u, &["name", "displayName", "display", "login"]);
    let key = first(u, &["id", "login"]);
    if name.is_empty() || key.is_empty() {
        return Ok(());
    }
    let moderator = forced
        || u["isModerator"] == true
        || matches!(
            text(&u["role"]).to_lowercase().as_str(),
            "moderator" | "leadmoderator"
        )
        || list(&u["badges"]).iter().any(|b| {
            matches!(
                first(b, &["name", "set_id"]),
                "moderator" | "lead_moderator" | "lead-moderator"
            )
        });
    db.execute("INSERT INTO bot_people VALUES(?,?,?,?) ON CONFLICT(session_id,user_id) DO UPDATE SET name=excluded.name,moderator=max(moderator,excluded.moderator) WHERE name!=excluded.name OR moderator<excluded.moderator",params![id,key,name,moderator])?;
    Ok(())
}
#[derive(Default)]
pub struct Topic {
    title: String,
    game: String,
}
impl Topic {
    pub fn apply(&mut self, db: &Connection, msg: &Value) -> Result<Option<i64>> {
        let p = &msg["data"];
        let kind = text(&msg["event"]["type"]);
        let viewers = msg["id"] == "viewers" && msg["status"] == "ok";
        if !viewers
            && (msg["event"]["source"] != "Twitch"
                || p["isTest"] == true
                || p["isFromSharedChatGuest"] == true
                || !EVENTS.contains(&kind))
        {
            return Ok(None);
        }
        let at = stamp(text(&p["createdAt"]))
            .or_else(|| stamp(first(msg, &["timeStamp", "timestamp"])))
            .unwrap_or_else(now);
        let mut live: Option<(i64, f64)> = db
            .query_row(
                "SELECT id,started FROM sessions WHERE ended IS NULL",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let mut ended = None;
        if matches!(
            kind,
            "StreamOnline" | "StreamUpdate" | "StreamUpdateGameOnConnect"
        ) {
            let title = first(p, &["status", "title"]);
            let game = first(&p["game"], &["name", "Name"]);
            if !title.is_empty() {
                self.title = title.into()
            }
            if !game.is_empty() {
                self.game = game.into()
            }
            let mut occurred = at;
            if kind == "StreamOnline" {
                let ext = p["id"].as_str().filter(|s| !s.is_empty());
                if db.prepare_cached("SELECT 1 FROM bot_streams WHERE external_id=?1 UNION ALL SELECT 1 FROM removed_twitch_streams WHERE external_id=?1")?.exists([ext])?{return Ok(None)}
                occurred = stamp(text(&p["startedAt"])).unwrap_or(at);
                if let Some((id, t)) = live {
                    if db
                        .prepare_cached("SELECT 1 FROM bot_streams WHERE session_id=?")?
                        .exists([id])?
                    {
                        if occurred <= t {
                            return Ok(None);
                        }
                        db.execute(
                            "UPDATE sessions SET ended=? WHERE id=?",
                            params![occurred, id],
                        )?;
                        ended = Some(id);
                        live = None;
                    }
                }
                let id = if let Some((id, _)) = live {
                    db.execute(
                        "UPDATE sessions SET started=min(started,?) WHERE id=?",
                        params![occurred, id],
                    )?;
                    id
                } else {
                    start(db, "Прямой эфир Twitch", occurred)?
                };
                db.execute("INSERT INTO bot_streams VALUES(?,?)", params![id, ext])?;
                live = Some((id, occurred));
            }
            if let Some((id, _)) = live.filter(|(_, t)| occurred >= *t) {
                if !self.title.is_empty() {
                    db.execute(
                        "UPDATE sessions SET title=? WHERE id=?",
                        params![self.title, id],
                    )?;
                }
                if !self.title.is_empty() || !self.game.is_empty() {
                    db.execute("INSERT OR IGNORE INTO bot_topics SELECT ?1,?2,?3,?4 WHERE NOT EXISTS(SELECT 1 FROM (SELECT * FROM bot_topics WHERE session_id=?1 ORDER BY occurred DESC LIMIT 1) WHERE category=?3 AND title=?4)",params![id,occurred,self.game,self.title])?;
                }
            }
        } else if let Some((id, t)) = live.filter(|(_, t)| at >= *t) {
            match kind {
                "StreamOffline" => {
                    db.execute("UPDATE sessions SET ended=? WHERE id=?", params![at, id])?;
                    ended = Some(id);
                }
                "ChatMessage" => {
                    let u = &p["user"];
                    presence(db, id, u, false)?;
                    let body = text(&p["text"]).trim();
                    if let Some((cmd, q)) = body.split_once(char::is_whitespace) {
                        if cmd.to_lowercase() == "!вопрос" && !q.trim().is_empty() {
                            if let Some(mid) = p["messageId"].as_str().filter(|s| !s.is_empty()) {
                                if db.execute(
                                    "INSERT OR IGNORE INTO bot_messages VALUES(?)",
                                    [mid],
                                )? == 0
                                {
                                    return Ok(None);
                                }
                            }
                            let nick = first(u, &["name", "displayName", "login"]);
                            db.execute(
                                "INSERT INTO messages(session_id,nick,body) VALUES(?,?,?)",
                                params![id, nick, body],
                            )?;
                            db.execute("INSERT INTO questions(session_id,message_id,nick,body) VALUES(?,?,?,?)",params![id,db.last_insert_rowid(),nick,q.trim()])?;
                        }
                    }
                }
                _ if viewers => {
                    for user in list(&msg["viewers"]) {
                        if text(&user["type"]).eq_ignore_ascii_case("twitch")
                            && stamp(text(&user["previousActive"])).unwrap_or(at) >= t
                        {
                            presence(db, id, user, false)?
                        }
                    }
                }
                "PresentViewers" => {
                    for user in list(&p["viewers"]).iter().chain(list(&p["users"])) {
                        presence(db, id, user, false)?
                    }
                }
                _ => {
                    if p["moderator"]["id"] != p["broadcaster"]["id"] {
                        presence(db, id, &p["moderator"], true)?
                    }
                }
            }
        }
        Ok(ended)
    }
}
fn digest(s: String) -> String {
    STANDARD.encode(Sha256::digest(s))
}
pub fn listen(db: &mut Connection, tx: &Sender, address: &str, password: &str) -> Result<()> {
    let url = url::Url::parse(address)?;
    ensure!(url.scheme() == "ws", "Требуется ws://");
    let stream = TcpStream::connect((
        url.host_str().unwrap_or_default(),
        url.port_or_known_default().unwrap_or(80),
    ))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let (mut ws, _) = tungstenite::client(address, stream)?;
    let hello: Value = serde_json::from_str(ws.read()?.to_text()?)?;
    if hello["authentication"].is_object() {
        let a = &hello["authentication"];
        let secret = digest(password.to_owned() + text(&a["salt"]));
        ws.send(json!({"request":"Authenticate","id":"auth","authentication":digest(secret+text(&a["challenge"]))}).to_string().into())?;
        let auth: Value = serde_json::from_str(ws.read()?.to_text()?)?;
        ensure!(auth["status"] == "ok", "Проверьте пароль Streamer.bot");
    }
    ws.send(
        json!({"request":"Subscribe","id":"streams","events":{"Twitch":EVENTS}})
            .to_string()
            .into(),
    )?;
    let mut topic = Topic::default();
    let mut next = None;
    loop {
        if next.is_some_and(|t| Instant::now() >= t) {
            ws.send(
                json!({"request":"GetActiveViewers","id":"viewers"})
                    .to_string()
                    .into(),
            )?;
            next = Some(Instant::now() + Duration::from_secs(50));
        }
        let frame = match ws.read() {
            Err(tungstenite::Error::Io(e))
                if next.is_some()
                    && matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
            {
                continue;
            }
            other => other?,
        };
        if !frame.is_text() {
            continue;
        }
        let msg: Value = serde_json::from_str(frame.to_text()?)?;
        if msg["id"] == "streams" {
            ensure!(msg["status"] == "ok", "Ошибка подписки");
            next = Some(Instant::now());
            tx.send(Event::Bot("Streamer.bot подключён".into()))?;
            continue;
        }
        if msg["event"]["type"] == "ChatMessage" {
            let p = &msg["data"];
            tx.send(Event::Chat(crate::ChatLine {
                nick: first(&p["user"], &["name", "displayName", "login"]).into(),
                body: text(&p["text"]).into(),
                color: eframe::egui::Color32::from_hex(text(&p["user"]["color"])).ok(),
                received: now(),
            }))?;
        }
        let tr = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let ended = topic.apply(&tr, &msg)?;
        tr.commit()?;
        if let Some(id) = ended {
            tx.send(Event::Finish(id))?
        }
    }
}
