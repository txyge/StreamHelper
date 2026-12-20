const byId = id => document.getElementById(id);
const query = new URLSearchParams(location.search);
const panelMode = {marks:"Таймкоды", questions:"Вопросы к стримеру"};
const requestedPanel = query.get("panel");
const popoutMode = Object.hasOwn(panelMode, requestedPanel) ? requestedPanel : null;
const requestedSession = query.get("session");
let selected = popoutMode && /^[0-9]+$/.test(requestedSession) ? requestedSession : null;

const menu = byId("menu-toggle");
menu.addEventListener("click", () => {
  menu.ariaExpanded = String(menu.ariaExpanded !== "true");
});
byId("sections").addEventListener("click", event => {
  if (event.target.closest("a")) menu.ariaExpanded = "false";
});

if (popoutMode) {
  document.body.dataset.panel = popoutMode;
  byId("page-title").textContent = panelMode[popoutMode];
  document.title = panelMode[popoutMode] + " · StreamHelper";
}

for (const link of document.querySelectorAll("[data-popout]")) {
  link.addEventListener("click", event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    window.open(link.href, "_blank", "popup,noopener,width=580,height=760");
  });
}
let current = null;
let sessionOptions = "";
let questionSnapshot = "";

async function request(path, data) {
  const options = data === undefined ? {} : {
    method: "POST",
    headers: {"Content-Type": "application/json"},
    body: JSON.stringify(data)
  };
  return parseResponse(await fetch(path, options));
}

async function parseResponse(response) {
  const payload = await response.json();
  if (!response.ok) throw new Error(payload.error);
  return payload;
}

function status(message, error = false) {
  byId("status").textContent = message;
  byId("status").classList.toggle("error", error);
}

function run(action, success = "") {
  return async event => {
    event?.preventDefault();
    try {
      const message = await action(event);
      status(typeof message === "string" ? message : success);
    } catch (error) {
      status(error.message, true);
    }
  };
}

function form(id, action) {
  byId(id).addEventListener("submit", run(async () => {
    const element = byId(id);
    const button = element.querySelector("button");
    button.disabled = true;
    try {
      return await action(Object.fromEntries(new FormData(element)));
    } finally {
      button.disabled = false;
    }
  }));
}

function option(value, label) {
  return new Option(label, value);
}

function list(id, items, render, empty) {
  const container = byId(id);
  container.replaceChildren();
  for (const item of items) {
    const row = document.createElement("li");
    render(row, item);
    container.append(row);
  }
  if (!items.length) {
    const row = document.createElement("li");
    row.textContent = empty;
    row.className = "empty";
    container.append(row);
  }
}

// Decorative equalizer, independent of any audio input.
const wave = document.querySelector(".wave");
for (let i = 0; i < 53; i++) {
  const bar = document.createElement("i");
  const envelope = Math.sin(i * Math.PI / 52);
  const height = 6 + 92 * envelope * Math.abs(Math.sin(i * .31) * Math.cos(i * .77));
  bar.style.height = height + "%";
  bar.style.animationDelay = -i * .17 + "s";
  wave.append(bar);
}

let refreshVersion = 0;
async function refresh(preferred = selected) {
  const version = ++refreshVersion;
  const sessions = await request("/api/sessions");
  if (version !== refreshVersion) return;
  const select = byId("sessions");
  byId("clear-history").hidden = !sessions.some(item => item.ended !== null);

  const snapshot = JSON.stringify(sessions);
  if (snapshot !== sessionOptions) {
    select.replaceChildren(option("", "Выберите эфир"), ...sessions.map(item =>
      option(String(item.id), item.title + (item.ended === null ? " · в эфире" : " · " + date(item.started)))
    ));
    sessionOptions = snapshot;
  }
  select.closest(".picker").hidden = !sessions.length;
  const activeSession = sessions.find(item => item.ended === null);
  byId("start").hidden = Boolean(activeSession);
  const latest = activeSession || sessions[0];
  const target = preferred === "" || sessions.some(item => String(item.id) === preferred)
    ? preferred : (latest ? String(latest.id) : "");
  if (String(current?.session.id) !== target) byId("delete-session").hidden = true;
  selected = target;
  select.value = target;
  const detail = target ? await request("/api/sessions/" + target) : null;
  if (version !== refreshVersion || selected !== target) return;
  byId("delete-session").hidden = !detail || detail.session.ended === null;
  current = detail;
  render();
}

function date(seconds) {
  return new Date(seconds * 1000).toLocaleString("ru-RU");
}

function tick() {
  if (current && current.session.ended === null) {
    const elapsed = Math.floor(Date.now() / 1000) - current.session.started;
    byId("duration-value").textContent = time(Math.max(0, elapsed));
  }
}
setInterval(tick, 1000);

function render() {
  byId("stream-heading").textContent = current ? current.session.title :
    (byId("start").hidden ? "Выберите эфир" : "Новая сессия");
  byId("session").hidden = !current;
  byId("summary").hidden = !current;
  byId("chat").hidden = !current;
  byId("duration").hidden = !current;
  byId("session-state").hidden = !current;
  byId("session-state").classList.toggle("live", Boolean(current && current.session.ended === null));
  byId("session-state").textContent = current
    ? (current.session.ended === null ? "В эфире" : "Эфир завершён")
    : "Сессия не выбрана";
  for (const link of document.querySelectorAll("[data-session-link]")) link.hidden = !current;
  highlightSection();
  for (const link of document.querySelectorAll("[data-popout]")) {
    if (current) link.href = "/?panel=" + link.dataset.popout + "&session=" + current.session.id;
  }
  renderSummary();
  if (!current) {
    return;
  }
  renderChat();
  const {session, duration, marks} = current;
  const live = session.ended === null;
  byId("session-info").textContent = "Начало " + date(session.started)
    + (live ? "" : " · Завершение " + date(session.ended));
  byId("finish").hidden = !live;
  byId("mark").hidden = !live;
  byId("duration-label").textContent = live ? "От начала эфира" : "Длительность";
  if (live) tick();
  else byId("duration-value").textContent = time(duration);
  byId("mark-count").textContent = marks.length;
  byId("mark-count").hidden = !marks.length;
  const unanswered = current.questions.filter(question => !question.answered).length;
  byId("question-count").textContent = "Новых: " + unanswered;
  byId("question-count").hidden = !unanswered;
  list("marks", marks, (row, item) => {
    const timestamp = document.createElement("time");
    timestamp.textContent = time(item.seconds);
    const description = document.createElement("span");
    description.textContent = item.label;
    if (item.note) {
      const note = document.createElement("small");
      note.textContent = item.note;
      description.append(note);
    }
    row.append(timestamp, description);
  }, "Отметок пока нет.");
}

const action = (name, data, sid = selected) => request("/api/sessions/" + sid + "/" + name, data);
form("start", async data => {
  const result = await request("/api/sessions", data);
  byId("start").reset();
  await refresh(String(result.id));
});
form("mark", async data => {
  await action("marks", data);
  byId("mark").reset();
  await refresh();
});
byId("finish").addEventListener("click", run(async () => {
  await action("finish", {});
  await refresh();
}));
byId("sessions").addEventListener("change", run(async event => {
  selected = event.target.value;
  await refresh();
}));
function itemButton(row, label, name, id) {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = label;
  button.addEventListener("click", run(async () => {
    await action(name, {id});
    await refresh();
  }));
  row.append(button);
}


byId("pending-only").addEventListener("change", renderChat);

function renderChat() {
  if (!current) return;
  const pendingOnly = byId("pending-only").checked;
  const snapshot = JSON.stringify([current.session.id, current.questions, pendingOnly]);
  if (snapshot === questionSnapshot) return;
  questionSnapshot = snapshot;
  const questions = current.questions.filter(item => !pendingOnly || !item.answered).sort((a, b) => Number(a.answered) - Number(b.answered));
  list("questions", questions, (row, item) => {
    row.className = "question-card";
    const meta = document.createElement("div");
    meta.className = "question-meta";
    const author = document.createElement("strong");
    author.textContent = item.nick;
    const state = document.createElement("span");
    state.className = item.answered ? "question-state answered" : "question-state";
    state.textContent = item.answered ? "Отвечен" : "Новый";
    meta.append(author, state);
    const text = document.createElement("p");
    text.className = "question-text";
    text.textContent = item.body;
    row.append(meta, text);
    if (!item.answered) itemButton(row, "Отметить отвеченным", "answer", item.id);
  }, pendingOnly ? "Вопросов без ответа нет." : "Вопросы из чата появятся здесь по команде !вопрос.");
}

async function removeHistory(session) {
  const target = session ? 'эфир «' + session.title + '» от ' + date(session.started)
    : 'все завершённые эфиры';
  if (!confirm('Удалить ' + target + ' из StreamHelper? Таймкоды, вопросы и данные отчётов будут удалены безвозвратно.')) return;
  const path = session ? '/api/sessions/' + session.id + '/delete' : '/api/sessions/clear';
  const result = await request(path, {});
  await refresh(null);
  return 'Удалено эфиров: ' + result.deleted;
}
byId("delete-session").addEventListener("click", run(() => removeHistory(current.session)));
byId("clear-history").addEventListener("click", run(() => removeHistory(null)));

function highlightSection() {
  const links = document.querySelectorAll('.rail nav a[href^="#"]');
  const currentLink = Array.from(links).find(link => !link.hidden && link.hash === location.hash);
  for (const link of links) {
    if (link === (currentLink || links[0])) link.setAttribute("aria-current", "location");
    else link.removeAttribute("aria-current");
  }
}
window.addEventListener("hashchange", highlightSection);
highlightSection();
