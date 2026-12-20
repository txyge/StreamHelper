function time(seconds) {
  const wholeSeconds = Math.max(0, Math.floor(seconds));
  return [Math.floor(wholeSeconds / 3600), Math.floor(wholeSeconds / 60) % 60, wholeSeconds % 60]
    .map(value => String(value).padStart(2, "0")).join(":");
}

function renderSummary() {
  const panel = byId("report");
  panel.hidden = !current;
  if (!current) return;
  const report = current.report;
  const endpoint = "/api/sessions/" + report.session_id;
  byId("download-json").href = endpoint + "/summary?download=1";
  byId("download-credits").href = endpoint + "/credits";
  const url = location.origin + endpoint + "/summary";
  if (byId("summary-url").value !== url) byId("summary-url").value = url;
  byId("report-title").textContent = report.title;
  byId("report-duration").textContent = "Длительность " + time(report.duration);
  byId("donation-updated").textContent = report.donations_synced
    ? "Обновлено: " + date(report.donations_synced)
    : "История DonationAlerts ещё не загружена для этой сессии.";
  list("topics", report.topics, (row, item) => {
    row.textContent = [date(item.occurred), item.category, item.title].filter(Boolean).join(" · ");
  }, "Категории и названия ещё не получены.");
  list("viewers", report.viewers, (row, name) => { row.textContent = name; }, "Никого пока не обнаружено.");
  list("moderators", report.moderators, (row, name) => { row.textContent = name; }, "Модераторы пока не обнаружены.");
  list("donations", report.donations, (row, item) => {
    row.textContent = [date(item.occurred), item.name, item.amount + " " + item.currency].join(" · ");
  }, report.donations_synced ? "За этот интервал донатов нет." : "Данные пока недоступны.");
}

byId("sync-donations").addEventListener("click", run(async () => {
  const button = byId("sync-donations");
  button.disabled = true;
  try {
    await action("donations", {});
    await refresh();
  } finally {
    button.disabled = false;
  }
}, "История донатов обновлена."));

form("da-settings", async data => {
  await request("/api/donationalerts/settings", data);
  byId("da-settings").reset();
  byId("da-connect").hidden = false;
  await poll();
  return "Настройки сохранены. Теперь можно подключить DonationAlerts.";
});

byId("copy-summary-url").addEventListener("click", run(async () => {
  const field = byId("summary-url");
  try {
    await navigator.clipboard.writeText(field.value);
    return "URL скопирован.";
  } catch {
    field.focus();
    field.select();
    return "URL выделен. Нажмите Ctrl+C.";
  }
}));

let polling = false;
let chosenSession = popoutMode && selected !== null;
byId("sessions").addEventListener("change", () => { chosenSession = true; });
async function poll() {
  if (polling) return;
  polling = true;
  try {
    const state = await request("/api/connections");
    byId("bot-state").textContent = state.bot;

    const {donations} = state;
    if (donations.connected) {
      byId("da-state").textContent = donations.account
        ? "Подключено к аккаунту " + donations.account
        : "Подключено. Подтвердите доступ к профилю, чтобы показать имя аккаунта.";
    } else {
      byId("da-state").textContent = "Не подключено.";
    }
    byId("da-error").textContent = donations.message || "";
    byId("da-error").hidden = !donations.message;
    byId("da-settings").hidden = donations.connected;
    byId("da-connect").hidden = !donations.configured || Boolean(donations.connected && donations.account);
    byId("da-connect-button").textContent = donations.connected
      ? "Подтвердить доступ к профилю" : "Подключить DonationAlerts";
    await refresh(chosenSession ? selected : null);
  } catch {
    byId("bot-state").textContent = "Локальный сервер недоступен.";
  } finally {
    polling = false;
  }
}
window.addEventListener("DOMContentLoaded", () => {
  poll();
  setInterval(poll, 3500);
});
