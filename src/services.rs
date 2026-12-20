use crate::{Event, Sender, db::*};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};
use url::Url;
const BASE: &str = "https://www.donationalerts.com";
const SCOPE: &str = "oauth-donation-index oauth-user-show";
pub enum Job {
    Login(String, String),
    Code(String, String),
    Sync(i64, bool),
}
pub fn save(path: &Path, v: &Value) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut opt = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opt.mode(0o600);
    }
    use std::io::Write;
    let mut file = opt.create(true).truncate(true).write(true).open(&tmp)?;
    file.write_all(&serde_json::to_vec_pretty(v)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)?;
    Ok(())
}
fn get(path: &str, token: &str) -> ureq::Request {
    ureq::get(&format!("{BASE}{path}"))
        .timeout(Duration::from_secs(15))
        .set("Accept", "application/json")
        .set("Authorization", &format!("Bearer {token}"))
}
struct Donations {
    auth: Value,
    path: PathBuf,
    redirect: String,
    pending: Option<(String, f64)>,
}
impl Donations {
    fn token(&self) -> &str {
        text(&self.auth["tokens"]["access_token"])
    }
    fn exchange(&mut self, code: Option<&str>) -> Result<()> {
        let mut form = vec![
            ("client_id", text(&self.auth["client_id"])),
            ("client_secret", text(&self.auth["client_secret"])),
        ];
        if let Some(c) = code {
            form.extend([
                ("grant_type", "authorization_code"),
                ("redirect_uri", &self.redirect),
                ("code", c),
            ])
        } else {
            form.extend([
                ("grant_type", "refresh_token"),
                ("refresh_token", text(&self.auth["tokens"]["refresh_token"])),
                (
                    "scope",
                    if self.auth["tokens"]["account"].is_string() {
                        SCOPE
                    } else {
                        "oauth-donation-index"
                    },
                ),
            ])
        }
        let mut tokens: Value = ureq::post(&format!("{BASE}/oauth/token"))
            .timeout(Duration::from_secs(15))
            .set("Accept", "application/json")
            .send_form(&form)?
            .into_json()?;
        let token = text(&tokens["access_token"]);
        ensure!(!token.is_empty(), "Ошибка авторизации");
        if code.is_some() {
            let user: Value = get("/api/v1/user/oauth", token).call()?.into_json()?;
            tokens["account"] = user["data"]["name"].clone();
        } else {
            for k in ["account", "refresh_token"] {
                if tokens[k].is_null() {
                    tokens[k] = self.auth["tokens"][k].clone()
                }
            }
        }
        self.auth["tokens"] = tokens;
        save(&self.path, &self.auth)
    }
    fn run(&mut self, db: &Connection, job: Job) -> Result<String> {
        match job {
            Job::Login(client, secret) => {
                if !client.is_empty() || !secret.is_empty() {
                    ensure!(
                        !client.is_empty()
                            && client.bytes().all(|c| c.is_ascii_digit())
                            && !secret.is_empty(),
                        "Заполните Client ID и Client Secret"
                    );
                    if self.auth["client_id"] != client || self.auth["client_secret"] != secret {
                        let auth = json!({"client_id":client,"client_secret":secret,"tokens":{}});
                        save(&self.path, &auth)?;
                        self.auth = auth;
                    }
                }
                ensure!(
                    !text(&self.auth["client_id"]).is_empty(),
                    "Укажите Client ID и Client Secret"
                );
                let state = format!("{:032x}", rand::random::<u128>());
                let mut url = Url::parse(&format!("{BASE}/oauth/authorize"))?;
                url.query_pairs_mut().extend_pairs([
                    ("client_id", text(&self.auth["client_id"])),
                    ("redirect_uri", &self.redirect),
                    ("response_type", "code"),
                    ("scope", SCOPE),
                    ("state", &state),
                ]);
                self.pending = Some((state, now() + 600.));
                webbrowser::open(url.as_str())?;
                Ok("Подтвердите доступ в браузере".into())
            }
            Job::Code(state, code) => {
                ensure!(
                    self.pending
                        .as_ref()
                        .is_some_and(|(s, t)| *s == state && *t > now())
                        && !code.is_empty(),
                    "Авторизация устарела"
                );
                self.pending = None;
                self.exchange(Some(&code))?;
                Ok(self.status())
            }
            Job::Sync(id, auto) => {
                if auto && self.token().is_empty() {
                    return Ok(self.status());
                }
                ensure!(!self.token().is_empty(), "Подключите DonationAlerts");
                let (start, end): (f64, Option<f64>) =
                    db.query_row("SELECT started,ended FROM sessions WHERE id=?", [id], |r| {
                        Ok((r.get(0)?, r.get(1)?))
                    })?;
                let end = end.unwrap_or_else(now);
                let mut donations = vec![];
                let mut refreshed = false;
                let offset = env::var("DA_UTC_OFFSET_MINUTES")
                    .ok()
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or_default();
                for page in 1.. {
                    let path = format!("/api/v1/alerts/donations?page={page}");
                    let response = match get(&path, self.token()).call() {
                        Err(ureq::Error::Status(401, _))
                            if !refreshed && self.auth["tokens"]["refresh_token"].is_string() =>
                        {
                            self.exchange(None)?;
                            refreshed = true;
                            get(&path, self.token()).call()?
                        }
                        other => other?,
                    };
                    let data: Value = response.into_json()?;
                    for item in data["data"].as_array().context("Нет истории донатов")?
                    {
                        let mut raw = text(&item["created_at"]).to_owned();
                        if raw.is_ascii() && raw.len() >= 19 {
                            raw.replace_range(11..19, &raw[11..19].replace('.', ":"));
                        }
                        let at = match chrono::DateTime::parse_from_rfc3339(&raw) {
                            Ok(d) => d.timestamp_millis() as f64 / 1000.,
                            Err(_) => {
                                chrono::NaiveDateTime::parse_from_str(
                                    &raw.replace('T', " "),
                                    "%Y-%m-%d %H:%M:%S%.f",
                                )?
                                .and_utc()
                                .timestamp_millis() as f64
                                    / 1000.
                                    - offset as f64 * 60.
                            }
                        };
                        if (start..=end).contains(&at) {
                            donations.push((at, item.clone()))
                        }
                    }
                    if text(&data["links"]["next"]).is_empty() {
                        break;
                    }
                }
                let tr = db.unchecked_transaction()?;
                tr.execute("DELETE FROM session_donations WHERE session_id=?", [id])?;
                for (at, item) in donations {
                    let val = |key: &str| {
                        item[key]
                            .as_str()
                            .map(String::from)
                            .unwrap_or_else(|| item[key].to_string())
                    };
                    tr.execute(
                        "INSERT OR REPLACE INTO session_donations VALUES(?,?,?,?,?,?)",
                        params![
                            id,
                            val("id"),
                            at,
                            item["username"].as_str().unwrap_or("Анонимно"),
                            val("amount"),
                            val("currency")
                        ],
                    )?;
                }
                tr.execute(
                    "INSERT OR REPLACE INTO donation_sync VALUES(?,?)",
                    params![id, now()],
                )?;
                tr.commit()?;
                Ok("История донатов обновлена".into())
            }
        }
    }
    fn status(&self) -> String {
        if self.token().is_empty() {
            "Нет подключения".into()
        } else {
            format!("Подключено  {}", text(&self.auth["tokens"]["account"]))
        }
    }
}
pub fn launch(dir: PathBuf, port: u16, tx: Sender) -> Result<mpsc::Sender<Job>> {
    let server = tiny_http::Server::http(("127.0.0.1", port))
        .map_err(|e| anyhow::anyhow!("Порт {port} занят: {e}"))?;
    let path = dir.join("donationalerts-auth.json");
    let mut auth: Value = if path.exists() {
        serde_json::from_slice(&fs::read(&path)?)?
    } else {
        json!({})
    };
    if auth["access_token"].is_string() {
        auth = json!({"tokens":auth})
    }
    for (k, var) in [
        ("client_id", "DA_CLIENT_ID"),
        ("client_secret", "DA_CLIENT_SECRET"),
    ] {
        if auth[k].is_null() {
            auth[k] = json!(env::var(var).unwrap_or_default())
        }
    }
    if let Ok(token) = env::var("DA_ACCESS_TOKEN") {
        auth["tokens"] = json!({"access_token":token})
    }
    let mut service = Donations {
        auth,
        path,
        redirect: format!("http://127.0.0.1:{port}/donationalerts/callback"),
        pending: None,
    };
    let (send, recv) = mpsc::channel();
    let db = open(&dir)?;
    let api = open(&dir)?;
    thread::spawn(move || {
        let _ = tx.send(Event::Da(service.status()));
        for job in recv {
            let result = service
                .run(&db, job)
                .unwrap_or_else(|e| format!("Ошибка DonationAlerts: {e}"));
            let _ = tx.send(Event::Da(result));
        }
    });
    let jobs = send.clone();
    thread::spawn(move || {
        for req in server.incoming_requests() {
            let base = format!("http://127.0.0.1:{port}");
            let Ok(url) = Url::parse(&(base.clone() + req.url())) else {
                continue;
            };

            if req.method() == &tiny_http::Method::Get
                && req
                    .headers()
                    .iter()
                    .any(|h| h.field.equiv("Host") && h.value.as_str() == &base[7..])
            {
                if url.path() == "/donationalerts/callback" {
                    let field = |k: &str| {
                        url.query_pairs()
                            .find(|(key, _)| key == k)
                            .map(|(_, v)| v.into_owned())
                            .unwrap_or_default()
                    };
                    let _ = jobs.send(Job::Code(field("state"), field("code")));
                    let _ = req.respond(tiny_http::Response::from_string(
                        "Вернитесь в StreamHelper для проверки подключения.",
                    ));
                    continue;
                }
                if let Some((id, kind)) = url
                    .path()
                    .strip_prefix("/api/sessions/")
                    .and_then(|path| path.split_once('/'))
                    .and_then(|(id, kind)| Some((id.parse::<i64>().ok()?, kind)))
                    .filter(|(_, kind)| matches!(*kind, "summary" | "credits"))
                {
                    let body = api
                        .unchecked_transaction()
                        .ok()
                        .and_then(|tr| report(&tr, id).ok());
                    if let Some(report) = &body {
                        let plain = kind == "credits";
                        let (data, mime, file) = if plain {
                            (
                                credits(report),
                                "text/plain; charset=utf-8",
                                format!("stream-{id}-credits.txt"),
                            )
                        } else {
                            (
                                report.to_string(),
                                "application/json",
                                format!("stream-{id}.json"),
                            )
                        };
                        let mut response = tiny_http::Response::from_string(data)
                            .with_header(
                                format!("Content-Type: {mime}")
                                    .parse::<tiny_http::Header>()
                                    .unwrap(),
                            )
                            .with_header(
                                "Cache-Control: no-store"
                                    .parse::<tiny_http::Header>()
                                    .unwrap(),
                            );
                        if plain || url.query_pairs().any(|(k, v)| k == "download" && v == "1") {
                            response.add_header(
                                format!("Content-Disposition: attachment; filename={file}")
                                    .parse::<tiny_http::Header>()
                                    .unwrap(),
                            );
                        }
                        let _ = req.respond(response);
                        continue;
                    }
                }
            }
            let _ = req.respond(tiny_http::Response::empty(404));
        }
    });
    Ok(send)
}
