const steps = [
  {
    title: "Впервые настраиваете стрим?",
    copy: "Пройдём путь от установки OBS до первой трансляции на Twitch. По дороге соберём сцену, подберём битрейт и проверим звук.",
    caption: "Предпросмотр сцены",
    scene: true
  },
  {
    title: "Установите OBS Studio",
    copy: '<a href="https://obsproject.com/ru/download" target="_blank" rel="noopener">Скачайте OBS Studio ↗</a> для своей системы и запустите установщик.',
    instructions: [
      "Откройте OBS. Если мастер не появился, выберите «Инструменты → Мастер автоматической настройки».",
      "Выберите оптимизацию для трансляции. Мастер проверит компьютер и предложит параметры. Если он запросит сервис, переходите к следующему шагу."
    ],
    caption: "Мастер настройки",
    rows: [["Режим", "Трансляция"], ["Базовое разрешение", "Как у экрана"], ["Частота кадров", "30 FPS"]]
  },
  {
    title: "Подключите Twitch",
    copy: "В мастере или в разделе «Настройки → Трансляция» выберите Twitch. Для первого эфира оставьте автоматический выбор сервера.",
    instructions: [
      "Нажмите «Подключить аккаунт». Войдите в Twitch, пройдите двухфакторную проверку и разрешите OBS доступ.",
      "Вернитесь в OBS и примените настройки. Проверьте имя канала в панели информации о трансляции. Ключ потока при таком входе вводить не нужно."
    ],
    caption: "Трансляция",
    rows: [["Сервис", "Twitch"], ["Сервер", "Автоматически"], ["Вход", "Подключить аккаунт"]]
  },
  {
    title: "Соберите сцену",
    copy: "Сцена — это всё, что увидит зритель. Источники — отдельные слои картинки. Попробуйте выключить камеру на иллюстрации.",
    instructions: [
      "Нажмите «+» под списком сцен и назовите сцену «Игра». В источниках нажмите «+» и выберите «Захват игры» в Windows или «Захват окна» для отдельного приложения.",
      "Выберите окно и проверьте предпросмотр. Для веб-камеры добавьте «Устройство захвата видео» выше игры. Потяните за угол рамки и переместите камеру."
    ],
    caption: "Предпросмотр сцены",
    scene: true
  },
  {
    title: "Выберите качество видео",
    copy: "В «Настройки → Видео» базовое разрешение задаёт размер холста, а выходное определяет детализацию картинки у зрителя.",
    instructions: [
      "Для экрана 16∶9 начните с выходного разрешения 1280 × 720 и 30 кадров в секунду. FPS отвечает за плавность движения.",
      "В «Настройки → Вывод» выберите расширенный режим и вкладку «Трансляция». Аппаратный H.264 (NVENC, QSV или AMD) снижает нагрузку на процессор. Если он недоступен, выберите x264 и предустановку veryfast."
    ],
    caption: "Видео и вывод",
    rows: [["Холст", "1920 × 1080"], ["Выход", "1280 × 720"], ["Частота", "30 FPS"], ["Кодировщик", "H.264"]]
  },
  {
    title: "Подберите битрейт",
    copy: "Битрейт показывает, сколько данных OBS отправляет за секунду. Слишком низкий размывает детали в движении, слишком высокий для вашего соединения приводит к пропускам кадров.",
    instructions: [
      "Измерьте скорость отдачи во время обычной нагрузки. Подвигайте ползунок в примере. Он оставляет около 30% запаса для звука и других программ.",
      "Для 720p и 30 FPS начните с 3000 кбит/с при отдаче от 5 Мбит/с. В «Вывод → Трансляция» задайте постоянный битрейт (CBR) и интервал ключевых кадров 2 секунды."
    ],
    caption: "Пример для 720p · 30 FPS",
    demo: '<label for="speed">Скорость отдачи</label><output id="rate"></output><input id="speed" type="range" min="1" max="12" value="5"><div id="advice" aria-live="polite"></div>'
  },
  {
    title: "Сведите голос и игру",
    copy: "В «Настройки → Аудио» выберите 48 кГц, стерео, свой микрофон и устройство воспроизведения для звука рабочего стола.",
    instructions: [
      "Наденьте наушники и поговорите в обычном темпе. Двигайте ползунок микрофона в микшере OBS, пока пики голоса не окажутся между −12 и −6 дБ. У 0 дБ звук искажается.",
      "Сделайте игру тише голоса. Если слышен вентилятор, откройте «Фильтры» микрофона и добавьте шумоподавление. При эхе проверьте, не захватывается ли одно устройство дважды."
    ],
    caption: "Пример уровней в микшере",
    demo: '<div class="row">Микрофон <strong>−8 дБ</strong></div><div class="meter"></div><div class="row">Игра <strong>−22 дБ</strong></div><div class="meter game"></div>'
  },
  {
    title: "Проверьте себя в записи",
    copy: "Нажмите «Начать запись», сыграйте 20 секунд и произнесите пару фраз. Остановите запись и откройте «Файл → Показать записи».",
    instructions: [
      "Послушайте голос на фоне игры. Проверьте, что в кадре нет личных сообщений и картинка движется плавно.",
      "Задайте название и категорию на Twitch. Когда будете готовы выйти в эфир, нажмите «Начать трансляцию» в OBS. В StreamHelper подключите Streamer.bot для автоматического учёта или начните сессию вручную."
    ],
    caption: "Перед выходом в эфир",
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

function showStep() {
  const index = /^#[1-7]$/.test(location.hash) ? Number(location.hash.slice(1)) : 0;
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
  element("caption").textContent = step.caption;
  element("demo").innerHTML = step.scene ? element("scene").innerHTML : step.demo ||
    step.rows.map(([key, value]) => '<div class="row">' + key + '<strong>' + value + '</strong></div>').join("");
  if (element("speed")) {
    element("speed").oninput = updateSpeed;
    updateSpeed();
  }
  if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
    element("demo").animate([{opacity: 0, transform: "translateY(10px)"}, {opacity: 1}], 300);
  }
  heading.focus({preventScroll: true});
  window.scrollTo(0, 0);
}
window.addEventListener("hashchange", showStep);
showStep();
