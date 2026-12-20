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
      "Откройте OBS. Если мастер не появился, выберите «Сервис → Мастер автоматической настройки».",
      "Выберите оптимизацию для трансляции. Мастер проверит компьютер и предложит параметры. Если он запросит сервис, переходите к следующему шагу."
    ],
    caption: "Мастер автоматической настройки",
    image: "wizard",
    targets: [["Оптимизация для трансляции", 5, 27, 90, 8]],
  },
  {
    title: "Подключите Twitch",
    copy: "В мастере или в разделе «Настройки → Трансляция» выберите Twitch в поле «Служба». Если OBS предлагает выбрать сервер, оставьте автоматический выбор.",
    instructions: [
      "Нажмите «Привязать учётную запись (рекомендуется)». Войдите в Twitch, пройдите двухфакторную проверку и разрешите OBS доступ.",
      "Вернитесь в OBS и примените настройки. Проверьте имя канала в панели информации о трансляции. Ключ потока при таком входе вводить не нужно."
    ],
    caption: "Трансляция · привязка учётной записи Twitch",
    image: "service",
    targets: [["Служба Twitch", 33, 13, 65, 14], ["Привязать учётную запись", 38, 40, 34, 15]],
  },
  {
    title: "Соберите сцену",
    copy: "Сцена — это всё, что увидит зритель. Источники — отдельные слои картинки. Значок глаза рядом со слоем скрывает его. Если в кадре чёрный экран, проверьте видимость слоя и выбранное окно.",
    instructions: [
      "Нажмите «+» под списком сцен и назовите сцену «Игра». В источниках нажмите «+» и выберите «Захват игры» в Windows или «Захват окна» для отдельного приложения.",
      "Выберите окно и проверьте предпросмотр. Для веб-камеры добавьте «Устройство захвата видео» выше игры. В Linux источник камеры может называться «Устройство захвата видео V4L2» или «Устройство захвата видео (PipeWire)». Потяните за угол рамки и переместите камеру."
    ],
    caption: "Источники → +",
    image: "sources",
    targets: [["Захват окна", 2, 26, 31, 7], ["Камера", 2, 70, 31, 13]]
  },
  {
    title: "Выберите качество видео",
    copy: "В «Настройки → Видео» базовое разрешение задаёт размер холста, а выходное определяет детализацию картинки у зрителя.",
    instructions: [
      "Для экрана 16∶9 начните с выходного разрешения 1280 × 720 и 30 кадров в секунду. FPS отвечает за плавность движения.",
      "В «Настройки → Вывод» выберите простой режим. Аппаратный H.264 (NVENC, QSV или AMD) снижает нагрузку на процессор. Если он недоступен, выберите x264."
    ],
    caption: "Видео · пример настроек 720p и 30 FPS",
    image: "video",
    targets: [["Холст", 24, 21, 56, 13], ["Выход", 24, 34, 56, 13], ["FPS", 21, 60, 77, 13]],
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
    targets: [["Битрейт видео", 27, 30, 70, 10], ["Битрейт аудио", 27, 41, 70, 10], ["Кодировщик видео", 23, 53, 74, 10]],
    demo: '<label for="speed">Скорость отдачи</label><output id="rate"></output><input id="speed" type="range" min="1" max="12" value="5"><div id="advice" aria-live="polite"></div>'
  },
  {
    title: "Сведите голос и игру",
    copy: "В «Настройки → Аудио» выберите 48 кГц, стерео, свой микрофон и устройство воспроизведения для звука рабочего стола.",
    instructions: [
      "Наденьте наушники и поговорите в обычном темпе. Двигайте ползунок микрофона в микшере OBS, пока пики голоса не окажутся между −12 и −6 дБ. У 0 дБ звук искажается.",
      "Сделайте игру тише голоса. Если слышен вентилятор, откройте «Фильтры» микрофона и добавьте шумоподавление. При эхе проверьте, не захватывается ли одно устройство дважды."
    ],
    caption: "Микшер звука · пример с тестовым источником",
    image: "mixer",
    targets: [["Шкала уровня", 28, 30, 20, 47], ["Громкость", 12, 30, 15, 47], ["Отключить звук", 15, 77, 18, 13]],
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
    targets: [["Создать сцену", 1, 46, 10, 6], ["Добавить источник", 1, 95, 10, 4], ["Видимость", 80, 53, 10, 8]]
  },
  {
    title: "Настройте быстрое отключение звука",
    copy: "Откройте «Настройки → Горячие клавиши». Здесь можно назначить клавиши для микрофона и перехода на сцену перерыва.",
    instructions: [
      "Введите имя микрофона в поле «Фильтр» или найдите его в списке. Щёлкните в поле «Отключить звук» и нажмите свободное сочетание клавиш. Назначьте отдельное сочетание для включения и нажмите «Применить».",
      "Перейдите в игру и проверьте оба сочетания. Следите за значком динамика в микшере. Если игра реагирует на те же клавиши, выберите другие."
    ],
    caption: "Горячие клавиши · список действий",
    image: "keys",
    targets: [["Горячие клавиши", 2, 32, 18, 6], ["Фильтр", 20, 4, 33, 7]]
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
    targets: [["Начать запись", 3, 35, 94, 18]]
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
    targets: [["Начать трансляцию", 3, 15, 94, 18]],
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

const picker = element("step-picker");
steps.slice(1).forEach((step, index) => {
  picker.add(new Option((index + 1) + ". " + step.title, String(index + 1)));
});
picker.addEventListener("change", () => { location.hash = picker.value; });

function showStep() {
  const requested = Number(location.hash.slice(1));
  const index = Number.isInteger(requested) && steps[requested] ? requested : 0;
  picker.hidden = index === 0;
  picker.value = String(index);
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
        image: "audio", caption: "Аудио → Общие устройства аудио",
        targets: [["Звук рабочего стола", 26, 32, 70, 8], ["Микрофон", 22, 46, 74, 8]]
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
