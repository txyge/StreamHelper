const steps = [
  {
    title: "Впервые настраиваете стрим?",
    copy: "Пройдём путь от установки OBS до первой трансляции на Twitch. По дороге соберём сцену, подберём битрейт и проверим звук.",
    caption: "OBS Studio · главное окно",
    image: "studio"
  },
  {
    title: "Установите OBS Studio",
    copy: '<a href="https://obsproject.com/ru/download" target="_blank" rel="noopener">Скачайте OBS Studio ↗</a> для своей системы и запустите установщик.',
    instructions: [
      "Откройте OBS. Если мастер не появился, выберите «Инструменты → Мастер автоматической настройки».",
      "Выберите оптимизацию для трансляции. Мастер проверит компьютер и предложит параметры. Если он запросит сервис, переходите к следующему шагу."
    ],
    caption: "Мастер автоматической настройки",
    image: "wizard",
    targets: [["Оптимизация для трансляции", 4, 23, 88, 7]],
  },
  {
    title: "Подключите Twitch",
    copy: "В мастере или в разделе «Настройки → Трансляция» выберите Twitch. Для первого эфира оставьте автоматический выбор сервера.",
    instructions: [
      "Нажмите «Подключить аккаунт». Войдите в Twitch, пройдите двухфакторную проверку и разрешите OBS доступ.",
      "Вернитесь в OBS и примените настройки. Проверьте имя канала в панели информации о трансляции. Ключ потока при таком входе вводить не нужно."
    ],
    caption: "Сервис · смените YouTube на Twitch",
    image: "service",
    targets: [["Трансляция", 1, 12, 14, 6], ["Сервис", 29, 7, 69, 4], ["Сервер", 29, 11, 69, 4]],
  },
  {
    title: "Соберите сцену",
    copy: "Сцена — это всё, что увидит зритель. Источники — отдельные слои картинки. Значок глаза рядом со слоем скрывает его. Если в кадре чёрный экран, проверьте видимость слоя и выбранное окно.",
    instructions: [
      "Нажмите «+» под списком сцен и назовите сцену «Игра». В источниках нажмите «+» и выберите «Захват игры» в Windows или «Захват окна» для отдельного приложения.",
      "Выберите окно и проверьте предпросмотр. Для веб-камеры добавьте «Устройство захвата видео» выше игры. Потяните за угол рамки и переместите камеру."
    ],
    caption: "Источники → +",
    image: "sources",
    targets: [["Захват игры", 1, 35, 98, 6], ["Захват окна", 1, 79.5, 98, 6], ["Камера", 1, 74, 98, 6]]
  },
  {
    title: "Выберите качество видео",
    copy: "В «Настройки → Видео» базовое разрешение задаёт размер холста, а выходное определяет детализацию картинки у зрителя.",
    instructions: [
      "Для экрана 16∶9 начните с выходного разрешения 1280 × 720 и 30 кадров в секунду. FPS отвечает за плавность движения.",
      "В «Настройки → Вывод» выберите простой режим. Аппаратный H.264 (NVENC, QSV или AMD) снижает нагрузку на процессор. Если он недоступен, выберите x264."
    ],
    caption: "Видео · замените 1080p60 на 720p30",
    image: "video",
    targets: [["Холст", 20, 7, 69, 4], ["Выход", 20, 11, 69, 4], ["FPS", 20, 18, 69, 4]],
  },
  {
    title: "Подберите битрейт",
    copy: "Битрейт показывает, сколько данных OBS отправляет за секунду. Слишком низкий размывает детали в движении, слишком высокий для вашего соединения приводит к пропускам кадров.",
    instructions: [
      "Измерьте скорость отдачи во время обычной нагрузки. Подвигайте ползунок в примере. Он оставляет около 30% запаса для звука и других программ.",
      "Для 720p и 30 FPS начните с 3000 кбит/с при отдаче от 5 Мбит/с. Введите значение в «Вывод → Битрейт видео». Если используете расширенный режим, на вкладке «Трансляция» выберите постоянный битрейт (CBR) и интервал ключевых кадров 2 секунды."
    ],
    caption: "Вывод · введите результат расчёта ниже",
    image: "output",
    targets: [["Битрейт видео", 27, 13, 71, 4], ["Кодировщик", 27, 17, 71, 4], ["Битрейт аудио", 27, 20.5, 71, 4]],
    demo: '<label for="speed">Скорость отдачи</label><output id="rate"></output><input id="speed" type="range" min="1" max="12" value="5"><div id="advice" aria-live="polite"></div>'
  },
  {
    title: "Сведите голос и игру",
    copy: "В «Настройки → Аудио» выберите 48 кГц, стерео, свой микрофон и устройство воспроизведения для звука рабочего стола.",
    instructions: [
      "Наденьте наушники и поговорите в обычном темпе. Двигайте ползунок микрофона в микшере OBS, пока пики голоса не окажутся между −12 и −6 дБ. У 0 дБ звук искажается.",
      "Сделайте игру тише голоса. Если слышен вентилятор, откройте «Фильтры» микрофона и добавьте шумоподавление. При эхе проверьте, не захватывается ли одно устройство дважды."
    ],
    caption: "Микшер · следите за шкалой при разговоре",
    image: "mixer",
    targets: [["Рабочий стол", 1, 9, 98, 19], ["Микрофон", 1, 29, 98, 19]],
    demo: '<button id="devices">Где выбрать устройства?</button>'
  },
  {
    title: "Подготовьте сцену для перерыва",
    copy: "Если понадобится открыть почту или ввести пароль, переключитесь на заставку. Даже короткое всплывающее уведомление может попасть в запись.",
    instructions: [
      "Под списком «Сцены» нажмите «+» и создайте сцену «Перерыв». Через «Источники → + → Текст» добавьте «Скоро вернусь». Оставьте захват экрана в игровой сцене.",
      "Отключите уведомления системы и мессенджеров. Переключитесь на заставку и посмотрите на микшер. Глобальные устройства могут продолжать передавать звук на любой сцене."
    ],
    caption: "Сцены и источники",
    image: "scenes",
    targets: [["Создать сцену", 1, 87, 10, 12], ["Добавить источник", 51, 87, 10, 12], ["Видимость", 51, 12, 10, 25]]
  },
  {
    title: "Настройте быстрое отключение звука",
    copy: "Откройте «Настройки → Горячие клавиши». Здесь можно назначить клавиши для микрофона и перехода на сцену перерыва.",
    instructions: [
      "Прокрутите до своего микрофона. Щёлкните в поле «Отключить звук» и нажмите свободное сочетание клавиш. Назначьте отдельное сочетание для включения и нажмите «Применить».",
      "Перейдите в игру и проверьте оба сочетания. Следите за значком динамика в микшере. Если игра реагирует на те же клавиши, выберите другие."
    ],
    caption: "Горячие клавиши · список действий",
    image: "keys",
    targets: [["Горячие клавиши", 1, 36, 14, 7]]
  },
  {
    title: "Проверьте себя в записи",
    copy: "Нажмите «Начать запись», сыграйте 20 секунд и произнесите пару фраз. Остановите запись и откройте «Файл → Показать записи».",
    instructions: [
      "Послушайте голос на фоне игры. Проверьте, что в кадре нет личных сообщений и картинка движется плавно.",
      "Откройте папку записи и проверьте запас места. Если планируете сохранять эфир, выберите MKV в настройках записи. При аварийном завершении его обычно можно восстановить."
    ],
    caption: "Управление · локальная запись",
    image: "controls",
    targets: [["Начать запись", 1, 29, 98, 15]]
  },
  {
    title: "Выходите в эфир",
    copy: "Запись проверяет картинку и звук. Для проверки отдачи по сети используйте тест пропускной способности в настройках Twitch в OBS, если он доступен. Перед настоящим эфиром отключите тестовый режим.",
    instructions: [
      "Задайте название и категорию на Twitch. Когда будете готовы выйти в эфир, нажмите «Начать трансляцию» в OBS. В StreamHelper подключите Streamer.bot для автоматического учёта или начните сессию вручную.",
      "Откройте «Вид → Статистика». Если растут потери кадров из-за сети, снизьте битрейт или перейдите на кабель. При перегрузке кодировщика снизьте FPS или разрешение. В конце нажмите «Остановить трансляцию» в OBS и проверьте статус канала."
    ],
    caption: "Управление · публичный эфир",
    image: "controls",
    targets: [["Начать трансляцию", 1, 12, 98, 16]],
    demo: '<label><input type="checkbox"> Видно игру и нужные окна</label><label><input type="checkbox"> Голос слышно поверх игры</label><label><input type="checkbox"> Выбраны канал и категория</label>'
  }
];

const element = id => document.getElementById(id);
function updateSpeed() {
  const speed = Number(element("speed").value);
  const bitrate = Math.min(3000, speed * 700);
  element("rate").textContent = speed + " Мбит/с";
  element("advice").textContent = bitrate + " кбит/с · " + (bitrate < 3000
    ? "При такой отдаче попробуйте 854 × 480 и 30 FPS. Проверьте стабильность соединения."
    : "Хватает для стартового профиля 720p при 30 FPS.");
}

function showScreenshot({image, caption, targets = []}) {
  element("caption").textContent = caption;
  const screen = element("screen");
  screen.src = "/obs/" + image + ".png";
  screen.alt = "OBS Studio · " + caption;
  const source = element("source");
  source.href = "https://obsproject.com/" + (image === "studio" ? "" :
    ["wizard", "sources", "mixer", "audio", "controls"].includes(image)
      ? "kb/quick-start-guide" : "wiki/OBS-Studio-Overview");
  const focus = element("focus");
  focus.hidden = !targets.length;
  const buttons = element("targets");
  buttons.replaceChildren();
  for (const [label, left, top, width, height] of targets) {
    const button = document.createElement("button");
    button.textContent = label;
    button.onclick = () => {
      for (const item of buttons.children) item.setAttribute("aria-pressed", item === button);
      Object.assign(focus.style, {
        left: left + "%", top: top + "%", width: width + "%", height: height + "%"
      });
    };
    buttons.append(button);
  }
  buttons.firstElementChild?.click();
}

function expandScreenshot() {
  const shot = document.querySelector("#zoom .shot").cloneNode(true);
  for (const child of shot.children) child.removeAttribute("id");
  element("full").replaceChildren(shot);
  document.querySelector("dialog").showModal();
}
element("zoom").onclick = expandScreenshot;
element("expand").onclick = expandScreenshot;

function showStep() {
  const requested = Number(location.hash.slice(1));
  const index = Number.isInteger(requested) && steps[requested] ? requested : 0;
  const step = steps[index];
  const heading = document.querySelector("h1");
  const total = steps.length - 1;
  element("progress").innerHTML = index
    ? 'Шаг ' + index + ' из ' + total + '<progress max="' + total + '" value="' + index + '"></progress>'
    : 'Первый эфир · OBS + Twitch';
  heading.textContent = step.title;
  element("copy").innerHTML = '<p>' + step.copy + '</p>' + (step.instructions || [])
    .map(line => '<p>' + line + '</p>').join("");
  element("back").href = index ? (index === 1 ? "/welcome" : "#" + (index - 1)) : "/";
  element("back").textContent = index ? "← Назад" : "Нет, в панель";
  element("next").href = index === total ? "/" : "#" + (index + 1);
  element("next").textContent = index === total ? "Открыть панель →" : index ? "Далее →" : "Да, начать обучение →";
  showScreenshot(step);
  element("demo").innerHTML = step.demo || "";
  const devices = element("devices");
  if (devices) {
    devices.onclick = () => {
      const mixer = element("screen").src.endsWith("/mixer.png");
      showScreenshot(mixer ? {
        image: "audio", caption: "Аудио → Глобальные аудиоустройства",
        targets: [["Устройства", 26, 34, 69, 46]]
      } : step);
      devices.textContent = mixer ? "Вернуться к микшеру" : "Где выбрать устройства?";
    };
  }
  if (element("speed")) {
    element("speed").oninput = updateSpeed;
    updateSpeed();
  }
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
    element("zoom").animate([{opacity: 0, transform: "translateY(10px)"}, {opacity: 1}], 300);
  }
  heading.focus({preventScroll: true});
  window.scrollTo(0, 0);
}
window.addEventListener("hashchange", showStep);
showStep();
