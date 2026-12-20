(() => {
  const themeControl = document.getElementById("theme-choice");
  const themeKey = "streamhelper.theme";
  function setTheme(value) {
    const theme = ["light", "dark"].includes(value) ? value : "system";
    document.documentElement.dataset.theme = theme;
    if (themeControl) themeControl.value = theme;
  }
  try { setTheme(localStorage.getItem(themeKey)); } catch { setTheme("system"); }
  themeControl?.addEventListener("change", () => {
    setTheme(themeControl.value);
    try { localStorage.setItem(themeKey, themeControl.value); } catch { /* Private storage is unavailable. */ }
  });
  window.addEventListener("storage", event => {
    if (event.key === themeKey || event.key === null) setTheme(event.newValue);
  });
})();
