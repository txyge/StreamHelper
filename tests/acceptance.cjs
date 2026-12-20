const {chromium} = require("playwright");
const {spawn} = require("node:child_process");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const {pathToFileURL} = require("node:url");

(async () => {
  const directory = fs.mkdtempSync(path.join(process.env.STREAMHELPER_TEST_ROOT || os.tmpdir(), "streamhelper-"));
  const app = spawn(process.env.STREAMHELPER_PYTHON || "python",
    ["-m", "tests.fixture_server", directory], {cwd:path.join(__dirname, ".."), stdio:["ignore","pipe","inherit"]});
  let browser;
  try {
    const url = await new Promise((resolve,reject) => {
      app.once("error",reject);
      app.once("exit",code => reject(new Error("Fixture exited: " + code)));
      app.stdout.once("data",data => resolve(data.toString().trim()));
    });
    browser = await chromium.launch({channel:"msedge"});
    const context = await browser.newContext({acceptDownloads:true});
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    await context.routeWebSocket("ws://127.0.0.1:8080/", socket => {
      socket.onMessage(incoming => {
        const request = JSON.parse(incoming);
        if (request.request !== "Subscribe" || !request.events.Twitch.includes("ChatMessage")) return;
        socket.send(JSON.stringify({id:request.id, status:"ok"}));
        socket.send(JSON.stringify({
          event:{source:"Twitch", type:"ChatMessage"},
          data:{messageId:"obs-1", text:"Привет из Twitch", user:{name:"Зритель"}},
        }));
      });
      socket.send(JSON.stringify({request:"Hello"}));
    });
    await page.goto(url + "/welcome");
    await page.locator("#back").click();
    await page.waitForURL(url + "/");
    await page.goto(url + "/welcome");
    for (let step = 1; step <= 10; step++) {
      await page.locator("#next").click();
      await page.waitForURL(url + "/welcome#" + step);
      await page.getByText("Шаг " + step + " из 10").waitFor();
      await page.locator("#screen").evaluate(img => img.decode());
      await page.locator("#zoom").click();
      await page.locator("dialog button").click();
      if (step === 6) {
        await page.locator("#devices").click();
        await page.locator("#screen[src='/obs/audio.png']").evaluate(img => img.decode());
      }
      if (step === 5) {
        await page.locator("#speed").fill("3");
        assert.match(await page.locator("#advice").innerText(), /2100/);
      }
    }
    await page.locator("#next").click();
    await page.waitForURL(url + "/");
    await page.setViewportSize({width:360,height:800});
    await page.getByRole("button",{name:"Меню"}).click();
    await page.getByRole("link",{name:"Настройка OBS"}).click();
    await page.getByLabel("Перейти к шагу").selectOption("6");
    await page.getByText("Шаг 6 из 10").waitFor();
    await page.getByRole("link",{name:"В панель",exact:false}).first().click();
    await page.setViewportSize({width:1280,height:720});
    const editorLink = page.getByRole("link",{name:"Чат для OBS"});
    assert.equal(await page.locator(".rail nav a:last-child").getAttribute("href"),"/obs-chat");
    await page.getByLabel("Тема").selectOption("dark");
    await editorLink.click();
    assert.equal(new URL(page.url()).pathname,"/obs-chat");
    await page.getByRole("heading",{name:"Чат на стриме"}).waitFor();
    assert.equal(await page.getByLabel("Тема").inputValue(),"dark");
    await page.getByLabel("Тема").selectOption("light");
    await page.getByRole("button",{name:"Подключить",exact:true}).click();
    await page.locator("#preview-chat").getByText("Привет из Twitch",{exact:true}).waitFor();
    const overlayDownload = page.waitForEvent("download");
    await page.getByRole("button",{name:/Скачать оверлей для OBS/}).click();
    const overlay = await overlayDownload;
    assert.equal(overlay.suggestedFilename(),"obs-chat.html");
    const overlayPath = path.join(directory,overlay.suggestedFilename());
    await overlay.saveAs(overlayPath);
    const overlayPage = await context.newPage();
    await overlayPage.goto(pathToFileURL(overlayPath).href);
    await overlayPage.locator("#chat").getByText("Привет из Twitch",{exact:true}).waitFor();
    await overlayPage.close();
    await page.getByRole("link",{name:"Вернуться в StreamHelper"}).click();
    assert.equal(await page.getByLabel("Тема").inputValue(),"light");
    await page.getByRole("heading",{name:"Вопросы к стримеру"}).waitFor();
    await page.locator("#questions").getByText("Где база?", {exact:true}).waitFor();
    await page.locator("#questions").getByText("Новый", {exact:true}).waitFor();
    await page.getByRole("button",{name:"Отметить отвеченным"}).click();
    await page.locator("#questions").getByText("Отвечен", {exact:true}).waitFor();
    await page.getByLabel("Только без ответа").check();
    await page.getByText("Вопросов без ответа нет.").waitFor();
    await page.getByLabel("Только без ответа").uncheck();
    await page.locator("#questions").getByText("Где база?", {exact:true}).waitFor();
    await page.getByLabel("Подпись момента").fill("Важный момент");
    await page.getByRole("button",{name:"Поставить таймкод"}).click();
    await page.locator("#marks").getByText(/Важный момент/).waitFor();
    await page.locator("#topics").getByText(/Minecraft.*Строим базу/).waitFor();
    await page.locator("#viewers").getByText("Модератор").waitFor();
    await page.locator("#moderators").getByText("Модератор").waitFor();
    await page.locator("#donations").getByText(/Донатер.*200 RUB/).waitFor();
    await page.getByLabel("Тема").selectOption("dark");
    const questionsWindow = page.context().waitForEvent("page");
    await page.getByRole("link",{name:"Открыть вопросы в отдельном окне"}).click();
    const questions = await questionsWindow;
    await questions.locator("#questions").getByText("Где база?", {exact:true}).waitFor();
    assert.equal(new URL(questions.url()).searchParams.get("session"), "1");
    assert.equal(await questions.locator("#summary").isVisible(), false);
    assert.equal(await questions.locator("html").getAttribute("data-theme"), "dark");
    await page.getByLabel("Тема").selectOption("light");
    await questions.waitForFunction(() => document.documentElement.dataset.theme === "light");
    await questions.close();
    const marksWindow = page.context().waitForEvent("page");
    await page.getByRole("link",{name:"Открыть таймкоды в отдельном окне"}).click();
    const marks = await marksWindow;
    await marks.locator("#marks").getByText(/Важный момент/).waitFor();
    assert.equal(await marks.locator("#chat").isVisible(), false);
    await marks.getByLabel("Подпись момента").fill("Из отдельного окна");
    await marks.getByRole("button",{name:"Поставить таймкод"}).click();
    await page.locator("#marks").getByText(/Из отдельного окна/).waitFor();
    await marks.close();
    await page.getByLabel("Тема").selectOption("system");
    await page.emulateMedia({colorScheme:"dark"});
    assert.equal(await page.locator("html").getAttribute("data-theme"), "system");
    assert.equal(await page.locator("html").evaluate(el => getComputedStyle(el).backgroundColor), "rgb(16, 25, 22)");
    await page.getByRole("button",{name:"Завершить сессию"}).click();
    await page.locator("#session-info").getByText(/Завершение/).waitFor();
    assert.equal(await page.getByRole("heading",{name:"Итог трансляции"}).count(),1);
    const endpoint = await page.getByLabel("Локальный URL для интеграции").inputValue();
    const report = await (await fetch(endpoint)).json();
    assert.equal(report.title, "Строим базу");
    assert.equal(report.topics.at(-1).category, "Minecraft");
    assert.deepEqual(report.viewers, ["Модератор"]);
    assert.deepEqual(report.moderators, ["Модератор"]);
    assert.equal(report.donations[0].name, "Донатер");
    assert.ok(report.ended_at > report.started_at);
    for (const [label, filename] of [["Скачать JSON","stream-1.json"],
        ["Скачать текст для титров","stream-1-credits.txt"]]) {
      const pending = page.waitForEvent("download");
      await page.getByRole("link",{name:label}).click();
      const download = await pending;
      assert.equal(download.suggestedFilename(),filename);
      const content = fs.readFileSync(await download.path(),"utf8");
      if (filename.endsWith(".json")) assert.deepEqual(JSON.parse(content), report);
      else assert.match(content, /Донатер · 200 RUB/);
    }
    await page.locator("#da-state").getByText("Не подключено.", {exact:true}).waitFor();
    assert.equal(await page.getByLabel("Client ID", {exact:true}).isVisible(), true);
    assert.equal(await page.getByLabel("Client Secret", {exact:true}).isVisible(), true);
    await page.getByLabel("Client ID", {exact:true}).fill("123");
    await page.getByLabel("Client Secret", {exact:true}).fill("private-fixture");
    await page.getByRole("button",{name:"Сохранить настройки"}).click();
    await page.getByRole("button",{name:"Подключить DonationAlerts"}).waitFor();
    assert.equal(await page.getByLabel("Client Secret", {exact:true}).inputValue(), "");
    const connection = await (await fetch(url + "/api/connections")).text();
    assert.doesNotMatch(connection, /private-fixture/);
    const auth = await fetch(url + "/donationalerts/connect", {redirect:"manual"});
    const state = new URL(auth.headers.get("location")).searchParams.get("state");
    await page.goto(url + "/donationalerts/callback?code=fixture&state=" + state);
    await page.locator("#da-state").getByText("Подключено к аккаунту Тестовый стример").waitFor();
    assert.equal(await page.getByLabel("Client ID", {exact:true}).isVisible(), false);
    await page.getByRole("link",{name:"Инструкция подключения Streamer.bot"}).click();
    assert.equal(new URL(page.url()).hash,"#streamerbot");
    await page.getByRole("heading",{name:"Streamer.bot",exact:true}).waitFor();
    await page.getByRole("heading",{name:"DonationAlerts",exact:true}).waitFor();
    assert.equal(await page.getByRole("button",{name:/клип|показать зрителям/i}).count(),0);
    for (const [route, method] of [["/viewer","GET"],["/api/viewer","GET"],
        ["/api/sessions/1/publish","POST"],["/api/sessions/1/twitchclip","POST"]]) {
      assert.equal((await fetch(url+route,{method})).status,404);
    }
    await page.goto(url);
    page.once("dialog", dialog => dialog.dismiss());
    await page.locator("#delete-session").click();
    assert.equal((await fetch(endpoint)).status, 200);
    page.once("dialog", dialog => dialog.accept());
    await page.locator("#delete-session").click();
    await page.locator("#session").waitFor({state:"hidden"});
    assert.equal((await fetch(endpoint)).status, 404);
    const sessions = url + "/api/sessions";
    const post = (path, data = {}) => context.request.post(sessions + path, {data});
    const archived = await (await post("", {title:"Архив"})).json();
    assert.ok(archived.id > 1);
    await post("/" + archived.id + "/finish");
    const live = await (await post("", {title:"Сейчас"})).json();
    assert.equal((await post("/" + live.id + "/delete")).status(), 409);
    await page.reload();
    await page.getByRole("heading", {name:"Сейчас", exact:true}).waitFor();
    const clock = page.locator("#duration-value");
    const reading = await clock.innerText();
    assert.match(reading, /^\d{2}:\d{2}:\d{2}$/);
    await page.waitForFunction(previous => {
      const reading = document.getElementById("duration-value").textContent;
      return reading !== previous && /^\d{2}:\d{2}:\d{2}$/.test(reading);
    }, reading);
    page.once("dialog", dialog => dialog.accept());
    await page.locator("#clear-history").click();
    await page.locator("#clear-history").waitFor({state:"hidden"});
    assert.deepEqual((await (await fetch(sessions)).json()).map(row => row.id), [live.id]);
    console.log("PASS Edge: OBS editor and overlay, marks, questions, single session report, removed routes");
  } finally {
    if (browser) await browser.close();
    if (app.exitCode === null && app.pid) await new Promise(resolve => {
      app.once("exit",resolve);
      app.kill();
    });
    fs.rmSync(directory,{recursive:true,force:true});
  }
})().catch(error => {console.error(error);process.exitCode=1;});
