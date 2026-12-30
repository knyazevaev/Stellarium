const $ = (selector) => document.querySelector(selector);
const $$ = (selector) => [...document.querySelectorAll(selector)];
const defaults = { theme: "dark", accent: "#a78bfa", engine: "duckduckgo", setupDone: false, lastSettingsTab: "appearance", density: "comfortable", animations: true, cleanTrackingParams: false };
let prefs = { ...defaults };
let preferencesLoaded = false;
function savePreferences() {
  sendCommand({ cmd: "save-preferences", preferences: prefs });
}
window.__stelariumApplyPreferences = (nativePreferences) => {
  prefs = { ...defaults, ...nativePreferences, setupDone: !!nativePreferences.setupDone, lastSettingsTab: nativePreferences.lastSettingsTab || "appearance" };
  preferencesLoaded = true;
  applyPreferences();
  if (prefs.setupDone) {
    $("#setup").hidden = true;
    $("#browser-chrome").hidden = false;
    sendCommand({ cmd: "compact-ui" });
  } else {
    $("#setup").hidden = false;
    $("#browser-chrome").hidden = true;
    sendCommand({ cmd: "expand-ui" });
  }
};
function sendCommand(command) {
  if (window.ipc && typeof window.ipc.postMessage === "function") {
    window.ipc.postMessage(JSON.stringify(command));
  }
}
function toast(message) {
  let node = $("#toast");
  if (!node) {
    node = document.createElement("div");
    node.id = "toast";
    node.style.cssText = "position:fixed;bottom:18px;left:50%;transform:translateX(-50%);z-index:99;padding:11px 16px;border:1px solid var(--line);border-radius:10px;background:var(--surface-3);color:var(--text);box-shadow:var(--shadow);font-size:11px";
    document.body.appendChild(node);
  }
  node.textContent = message;
  node.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => { node.hidden = true; }, 2400);
}
window.__stelariumToast = toast;
function applyPreferences() {
  const resolved = prefs.theme === "system"
    ? (window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark")
    : prefs.theme;
  document.body.dataset.theme = resolved;
  document.body.dataset.density = prefs.density === "compact" ? "compact" : "comfortable";
  document.body.dataset.motion = prefs.animations === false ? "off" : "on";
  document.documentElement.style.setProperty("--accent", prefs.accent);
  $$("[data-theme-choice]").forEach(button => button.classList.toggle("selected", button.dataset.themeChoice === prefs.theme));
  $$("[data-accent]").forEach(button => button.classList.toggle("active", button.dataset.accent === prefs.accent));
  $$("[data-settings-tab]").forEach(button => button.classList.toggle("active", button.dataset.settingsTab === (prefs.lastSettingsTab || "appearance")));
}
function setTheme(theme) {
  prefs.theme = theme;
  savePreferences();
  applyPreferences();
}
function setAccent(accent) {
  prefs.accent = accent;
  savePreferences();
  applyPreferences();
}
function engineSearchUrl(query) {
  const encoded = encodeURIComponent(query);
  switch (prefs.engine) {
    case "duckduckgo": return "https://duckduckgo.com/?q=" + encoded;
    case "google": return "https://www.google.com/search?q=" + encoded;
    case "bing": return "https://www.bing.com/search?q=" + encoded;
    case "yandex": return "https://yandex.com/search/?text=" + encoded;
    case "brave": return "https://search.brave.com/search?q=" + encoded;
    case "startpage": return "https://www.startpage.com/sp/search?query=" + encoded;
    case "ecosia": return "https://www.ecosia.org/search?q=" + encoded;
    default: return "https://duckduckgo.com/?q=" + encoded;
  }
}
function normalizeAddress(value) {
  const text = value.trim();
  if (!text) return "https://duckduckgo.com";
  if (/^https?:\/\//i.test(text)) return text;
  if (/^[\w.-]+\.[a-z]{2,}([/:?#].*)?$/i.test(text)) return "https://" + text;
  return engineSearchUrl(text);
}
function navigate(value) {
  const url = normalizeAddress(value);
  $("#address").value = url;
  sendCommand({ cmd: "navigate", url });
}
let tabsModel = { count: 0, active: 0, urls: [], ids: [], titles: [] };
let pinnedTabUrls = [];
let tabGroups = [];
function renderTabs(count, active, urls = [], ids = [], titles = []) {
  tabsModel = { count, active, urls, ids, titles };
  const tabs = $("#tabs");
  const order = Array.from({ length: count }, (_, index) => index).sort((a, b) => Number(pinnedTabUrls.includes(urls[b])) - Number(pinnedTabUrls.includes(urls[a])) || a - b);
  tabs.innerHTML = order.map(index => {
    let label = "Новая вкладка";
    try { label = new URL(urls[index]).hostname || label; } catch {}
    label = titles[index] || label;
    const id = ids[index] ?? index;
    const group = tabGroups.find(item => item.urls.includes(urls[index]));
    const groupDot = group ? `<span class="tab-group-dot" style="--group-color:${group.color}" title="${escapeHtml(group.name)}"></span>` : "";
    return `<button class="tab ${index === active ? "active" : ""} ${pinnedTabUrls.includes(urls[index]) ? "pinned" : ""} ${group ? "in-group" : ""}" data-tab-index="${index}" data-tab-id="${id}" title="${escapeHtml(label)}">${groupDot}<span class="tab-favicon">${pinnedTabUrls.includes(urls[index]) ? "◆" : "✦"}</span><span class="tab-title">${escapeHtml(label)}</span><span class="tab-close" data-close-index="${index}" title="Закрыть вкладку">×</span></button>`;
  }).join("");
  renderTabSearch();
}
function tabLabel(index) {
  if (tabsModel.titles[index]) return tabsModel.titles[index];
  try { return new URL(tabsModel.urls[index]).hostname || "Новая вкладка"; } catch { return "Новая вкладка"; }
}
function renderTabSearch() {
  const host = $("#tab-search-results");
  if (!host) return;
  const query = ($("#tab-search-query")?.value || "").trim().toLowerCase();
  const matches = Array.from({ length: tabsModel.count }, (_, index) => index)
    .filter(index => (tabLabel(index) + " " + (tabsModel.urls[index] || "")).toLowerCase().includes(query));
  host.innerHTML = matches.length
    ? matches.map(index => `<button class="tab-search-result ${index === tabsModel.active ? "active" : ""}" data-tab-search-index="${index}"><span><b>${escapeHtml(tabLabel(index))}</b><small>${escapeHtml(tabsModel.urls[index] || "")}</small></span></button>`).join("")
    : '<div class="tab-search-empty">Совпадений не найдено</div>';
}
function openTabSearch() {
  $("#tab-search-panel").hidden = false;
  $("#tab-search-query").focus();
  $("#tab-search-query").select();
  renderTabSearch();
}
function closeTabSearch() {
  $("#tab-search-panel").hidden = true;
  $("#tab-search-query").value = "";
}
window.__stelariumApplyTabGroups = (groups) => {
  tabGroups = Array.isArray(groups) ? groups : [];
  renderTabs(tabsModel.count, tabsModel.active, tabsModel.urls, tabsModel.ids, tabsModel.titles);
};
window.__stelariumApplyPinnedTabs = (urls) => {
  pinnedTabUrls = Array.isArray(urls) ? urls : [];
  renderTabs(tabsModel.count, tabsModel.active, tabsModel.urls, tabsModel.ids, tabsModel.titles);
};
window.__stelariumSetTabs = renderTabs;
window.__stelariumSetTabTitle = (id, title) => {
  const tab = $$("[data-tab-id]").find(node => Number(node.dataset.tabId) === Number(id));
  if (tab) {
    const label = tab.querySelector(".tab-title");
    if (label) label.textContent = title || "Новая вкладка";
    tab.title = title || "Новая вкладка";
  }
  const index = tabsModel.ids.indexOf(Number(id));
  if (index >= 0) tabsModel.titles[index] = title;
  renderTabSearch();
};
window.__stelariumSetTabLoading = (id, loading) => { const tab = $("[data-tab-id]").find(node => Number(node.dataset.tabId) === Number(id)); if (tab) { const icon = tab.querySelector(".tab-favicon"); if (icon) { icon.textContent = loading ? "◌" : "✦"; icon.classList.toggle("loading", loading); } } };
window.__stelariumSetAddress = (url) => { if ($("#address")) $("#address").value = url || ""; updateBookmarkButton(); };
$("#tab-search-query").addEventListener("input", renderTabSearch);
$("#tab-search-panel").addEventListener("click", event => { const result = event.target.closest("[data-tab-search-index]"); if (result) { sendCommand({cmd:"switch-tab",index:Number(result.dataset.tabSearchIndex)}); closeTabSearch(); } });
$("#search-tabs").addEventListener("click", () => $("#tab-search-panel").hidden ? openTabSearch() : closeTabSearch());
$("#tabs").addEventListener("click", event => {
  const close = event.target.closest("[data-close-index]");
  if (close) {
    event.stopPropagation();
    sendCommand({ cmd: "close-tab", index: Number(close.dataset.closeIndex) });
    return;
  }
  const tab = event.target.closest("[data-tab-index]");
  if (tab) sendCommand({ cmd: "switch-tab", index: Number(tab.dataset.tabIndex) });
});

let tabContextMenu = null;
function closeTabContextMenu() { if (tabContextMenu) tabContextMenu.remove(); tabContextMenu = null; }
$("#tabs").addEventListener("contextmenu", event => {
  const tab = event.target.closest("[data-tab-index]");
  if (!tab) return;
  event.preventDefault();
  closeTabContextMenu();
  const index = Number(tab.dataset.tabIndex);
  const url = tabsModel.urls[index];
  if (!url || !/^https?:\/\//i.test(url)) return;
  const isPinned = pinnedTabUrls.includes(url);
  const currentGroup = tabGroups.find(group => group.urls.includes(url));
  const menu = document.createElement("div");
  menu.className = "tab-context-menu";
  const action = document.createElement("button");
  action.textContent = isPinned ? "Открепить вкладку" : "Закрепить вкладку";
  action.addEventListener("click", () => {
    sendCommand({ cmd: "set-pinned-tab", url, pinned: !isPinned });
    closeTabContextMenu();
  });
  menu.append(action);
  const groupTitle = document.createElement("div");
  groupTitle.className = "tab-context-label";
  groupTitle.textContent = currentGroup ? "Группа: " + currentGroup.name : "Добавить в группу";
  menu.append(groupTitle);
  tabGroups.forEach(group => {
    const item = document.createElement("button");
    item.textContent = (currentGroup?.name === group.name ? "✓ " : "") + group.name;
    item.addEventListener("click", () => {
      sendCommand({ cmd: "assign-tab-group", url, name: group.name });
      closeTabContextMenu();
    });
    menu.append(item);
  });
  if (currentGroup) {
    const ungroup = document.createElement("button");
    ungroup.textContent = "Убрать из группы";
    ungroup.addEventListener("click", () => {
      sendCommand({ cmd: "assign-tab-group", url, name: null });
      closeTabContextMenu();
    });
    menu.append(ungroup);
  }
  const create = document.createElement("button");
  create.textContent = "＋ Создать группу…";
  create.addEventListener("click", () => {
    closeTabContextMenu();
    const name = window.prompt("Название группы вкладок:");
    if (!name || !name.trim()) return;
    const palette = ["#a78bfa", "#78a9ff", "#64c9ad", "#f0a36d", "#e58aaa", "#e5c76b"];
    const color = palette[tabGroups.length % palette.length];
    sendCommand({ cmd: "create-tab-group", name: name.trim(), color, url });
  });
  menu.append(create);
  const close = document.createElement("button");
  close.textContent = "Закрыть вкладку";
  close.addEventListener("click", () => { sendCommand({ cmd: "close-tab", index }); closeTabContextMenu(); });
  menu.append(close);
  document.body.appendChild(menu);
  const rect = menu.getBoundingClientRect();
  menu.style.left = Math.max(8, Math.min(event.clientX, window.innerWidth - rect.width - 8)) + "px";
  menu.style.top = Math.max(8, Math.min(event.clientY, window.innerHeight - rect.height - 8)) + "px";
  tabContextMenu = menu;
});
document.addEventListener("pointerdown", event => { if (tabContextMenu && !tabContextMenu.contains(event.target)) closeTabContextMenu(); });
window.addEventListener("keydown", event => { if (event.key === "Escape") closeTabContextMenu(); });
sendCommand({ cmd: "load-pinned-tabs" });
sendCommand({ cmd: "load-tab-groups" });

let browserData = { history: [], bookmarks: [] };
let downloadsData = { items: [] };
function escapeHtml(value) { return String(value).replace(/[&<>"']/g, ch => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[ch])); }
function formatVisitTime(timestamp) { return new Date(timestamp * 1000).toLocaleString(); }
window.__stelariumApplyBrowserData = (data) => { browserData = data || { history: [], bookmarks: [] }; updateBookmarkButton(); if (!$("#settings-screen").hidden && ["history", "bookmarks"].includes(prefs.lastSettingsTab)) renderSettings(prefs.lastSettingsTab); };
function updateBookmarkButton() { const button = $(".address-action"); if (!button) return; const url = $("#address")?.value.trim() || ""; const saved = browserData.bookmarks.some(item => item.url === url); button.classList.toggle("bookmarked", saved); button.textContent = saved ? "★" : "☆"; button.title = saved ? "Удалить закладку" : "Добавить в закладки"; }
window.__stelariumApplyDownloads = (data) => { downloadsData = data || { items: [] }; if (!$("#settings-screen").hidden && prefs.lastSettingsTab === "downloads") renderSettings("downloads"); };
function fileName(path) { return String(path || "").split(/[\\/]/).pop() || "Файл"; }
function openFind() { $("#find-bar").hidden = false; $("#find-query").focus(); $("#find-query").select(); }
function closeFind() { $("#find-bar").hidden = true; $("#find-query").value = ""; $("#find-status").textContent = ""; sendCommand({ cmd: "find-in-page", query: "", direction: "clear" }); }
function findInPage(direction = "next") { const query = $("#find-query").value; $("#find-status").textContent = query ? "Поиск" : ""; sendCommand({ cmd: "find-in-page", query, direction }); }
function openSettings(tab = "appearance") {
  const screen = $("#settings-screen");
  if (screen.hidden) {
    $("#browser-chrome").hidden = true;
    $("#setup").hidden = true;
    screen.hidden = false;
    sendCommand({ cmd: "expand-ui" });
  }
  renderSettings(tab);
}
function closeSettings() {
  const screen = $("#settings-screen");
  if (screen.hidden) return;
  screen.classList.add("is-leaving");
  window.setTimeout(() => {
    screen.classList.remove("is-leaving");
    screen.hidden = true;
    $("#browser-chrome").hidden = false;
    sendCommand({ cmd: "compact-ui" });
  }, 150);
}
function renderSettings(tab) {
  prefs.lastSettingsTab = tab;
  savePreferences();
  applyPreferences();
  const titles = { appearance: "Внешний вид", startup: "При запуске", search: "Поиск", privacy: "Приватность", performance: "Производительность", tabs: "Вкладки и группы", security: "Безопасность", shortcuts: "Клавиши", history: "История", bookmarks: "Закладки", downloads: "Загрузки" };
  $("#settings-title").textContent = titles[tab] || "Настройки";
  const themeOptions = `<div class="setting-section"><h3>Тема оформления</h3><p>Выберите оформление интерфейса STELARIUM.</p><div class="setting-row"><div><div class="setting-row-title">Цветовая схема</div><div class="setting-row-desc">Можно использовать системную тему Windows</div></div><select id="settings-theme" class="setting-select"><option value="dark">Тёмная</option><option value="light">Светлая</option><option value="system">Системная</option></select></div><div class="setting-row"><div><div class="setting-row-title">Акцентный цвет</div><div class="setting-row-desc">Цвет активных элементов и выделения</div></div><div class="setting-colors">${["#a78bfa","#78a9ff","#64c9ad","#f0a36d","#e58aaa"].map(c=>`<button class="setting-color ${prefs.accent===c?"active":""}" data-setting-accent="${c}" style="--swatch:${c}" aria-label="Цвет ${c}"></button>`).join("")}</div></div></div><div class="setting-section"><h3>Интерфейс</h3><p>Настройки плотности и поведения элементов управления.</p><div class="setting-row"><div><div class="setting-row-title">Плотность интерфейса</div><div class="setting-row-desc">Высота вкладок и расстояние между элементами</div></div><select id="settings-density" class="setting-select"><option value="comfortable">Комфортная</option><option value="compact">Компактная</option></select></div><div class="setting-row"><div><div class="setting-row-title">Анимации интерфейса</div><div class="setting-row-desc">Плавное открытие настроек и переключение разделов</div></div><button id="settings-animations" class="setting-toggle ${prefs.animations !== false ? "on" : ""}" role="switch" aria-checked="${prefs.animations !== false}" aria-label="Анимации интерфейса"></button></div></div>`;
  const searchOptions = `<div class="setting-section"><h3>Поисковая система</h3><p>Выберите сервис для запросов из адресной строки.</p><div class="setting-row"><div><div class="setting-row-title">Поиск по умолчанию</div><div class="setting-row-desc">Изменение применяется сразу</div></div><select id="settings-engine" class="setting-select"><option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option><option value="bing">Bing</option><option value="yandex">Яндекс</option><option value="brave">Brave Search</option><option value="startpage">Startpage</option><option value="ecosia">Ecosia</option></select></div></div>`;
  const startupOptions = `<div class="setting-section"><h3>Запуск браузера</h3><p>Поведение при открытии STELARIUM.</p><div class="empty-feature">Последние вкладки и активная вкладка автоматически восстанавливаются при следующем запуске. Сессия хранится локально на этом устройстве. Закреплённые вкладки и рабочие пространства будут добавлены отдельно.</div></div>`;
  const privacyOptions = `<div class="setting-section"><h3>Приватность и данные</h3><p>Принципы работы STELARIUM.</p><div class="setting-row"><div><div class="setting-row-title">Телеметрия</div><div class="setting-row-desc">Сбор статистики использования отключён.</div></div><span class="status-dot"></span></div><div class="setting-row"><div><div class="setting-row-title">Отправка отчётов об ошибках</div><div class="setting-row-desc">Отчёты автоматически никуда не отправляются.</div></div><span class="status-dot"></span></div><div class="empty-feature">Запросы сайтов на доступ к камере, микрофону, геолокации и другим разрешениям сейчас автоматически отклоняются. Это безопасное поведение по умолчанию; управление разрешениями для отдельных сайтов появится позже. Менеджер паролей ещё не подключён — не сохраняйте важные пароли в этой ранней сборке.</div></div>`;
  const historyOptions = '<div class="setting-section"><div class="setting-section-head"><div><h3>Недавно посещённые</h3><p>История хранится локально на этом устройстве.</p></div><button class="subtle-btn" id="clear-history">Очистить историю</button></div><input class="library-search" id="history-search" type="search" placeholder="Поиск по адресам и сайтам…" autocomplete="off">' + (browserData.history.length ? '<div class="data-list" id="history-list">' + browserData.history.map(item => '<button class="data-item" data-open-url="' + escapeHtml(item.url) + '" data-history-text="' + escapeHtml(item.url.toLowerCase()) + '"><span class="data-item-main"><b>' + escapeHtml(item.url) + '</b><small>' + formatVisitTime(item.visitedAt) + '</small></span><span class="data-item-arrow">↗</span></button>').join('') + '</div>' : '<div class="empty-feature">История пока пуста. Посещённые сайты появятся здесь.</div>') + '<div class="library-empty" id="history-no-results" hidden>Ничего не найдено.</div></div>';
  const bookmarkOptions = '<div class="setting-section"><h3>Ваши закладки</h3><p>Сохранённые страницы доступны между запусками браузера.</p><input class="library-search" id="bookmark-search" type="search" placeholder="Поиск по закладкам…" autocomplete="off">' + (browserData.bookmarks.length ? '<div class="data-list" id="bookmark-list">' + browserData.bookmarks.map(item => '<div class="data-item" data-bookmark-text="' + escapeHtml((item.title + ' ' + item.url).toLowerCase()) + '"><button class="data-item-open" data-open-url="' + escapeHtml(item.url) + '"><b>' + escapeHtml(item.title) + '</b><small>' + escapeHtml(item.url) + '</small></button><button class="remove-bookmark" data-remove-url="' + escapeHtml(item.url) + '" title="Удалить закладку">×</button></div>').join('') + '</div>' : '<div class="empty-feature">Закладок пока нет. Нажмите ☆ рядом с адресной строкой, чтобы сохранить страницу.</div>') + '<div class="library-empty" id="bookmark-no-results" hidden>Ничего не найдено.</div></div>';
  const downloadsOptions = '<div class="setting-section"><div class="setting-section-head"><div><h3>Файлы</h3><p>Загрузки обрабатываются WebView2, а список хранится локально.</p></div><div class="library-actions"><button class="subtle-btn" id="open-downloads-folder">Открыть папку</button><button class="subtle-btn" id="clear-downloads">Очистить завершённые и ошибки</button></div></div>' + (downloadsData.items.length ? '<div class="data-list">' + downloadsData.items.slice().reverse().map(item => '<div class="data-item"><span class="data-item-main"><b>' + escapeHtml(fileName(item.path)) + '</b><small>' + escapeHtml(item.url) + '</small></span><span class="download-status">' + (item.status === "completed" ? "Готово" : item.status === "failed" ? "Ошибка" : "Загрузка…") + '</span></div>').join('') + '</div>' : '<div class="empty-feature">Загрузок пока нет. Когда сайт начнёт загрузку файла, он появится здесь.</div>') + '</div>';
  const performanceOptions = `<div class="setting-section"><h3>Производительность</h3><p>Цель проекта — быстрый запуск, плавный интерфейс и умеренное потребление памяти.</p><div class="empty-feature">Управление спящими вкладками, аппаратным ускорением и лимитами фоновых процессов ещё не реализовано. Мы не показываем фиктивные переключатели, которые пока ничего не меняют.</div></div>`;

  const tabsOptions = `<div class="setting-section"><h3>Организация вкладок</h3><p>Управление закреплением и группами доступно прямо из контекстного меню вкладки.</p><div class="setting-row"><div><div class="setting-row-title">Открытые вкладки</div><div class="setting-row-desc">Сейчас открыто ${tabsModel.count} из 30 доступных вкладок.</div></div><span class="setting-value">${tabsModel.count} / 30</span></div><div class="setting-row"><div><div class="setting-row-title">Закреплённые вкладки</div><div class="setting-row-desc">Закреплённые вкладки располагаются в начале панели.</div></div><span class="setting-value">${pinnedTabUrls.length}</span></div><div class="setting-row"><div><div class="setting-row-title">Группы вкладок</div><div class="setting-row-desc">Цветные группы сохраняются локально и переживают перезапуск.</div></div><span class="setting-value">${tabGroups.length}</span></div></div><div class="setting-section"><h3>Сохранение сеанса</h3><p>STELARIUM автоматически сохраняет открытые страницы и активную вкладку на этом устройстве. После перезапуска браузер восстанавливает предыдущий сеанс.</p></div>`;
  const securityOptions = `<div class="setting-section"><h3>Защита сайтов</h3><div class="setting-row"><div><div class="setting-row-title">Очистка параметров отслеживания</div><div class="setting-row-desc">Удаляет распространённые UTM, GCLID и FBCLID из адресов, введённых вручную. Не меняет ссылки внутри страниц.</div></div><button class="subtle-btn" id="settings-tracking-clean">${prefs.cleanTrackingParams ? "Включено" : "Выключено"}</button></div><p>Состояние защитных механизмов текущей версии.</p><div class="setting-row"><div><div class="setting-row-title">Разрешения сайтов</div><div class="setting-row-desc">Камера, микрофон, геолокация и уведомления отклоняются по умолчанию.</div></div><span class="setting-state">БЛОКИРУЮТСЯ</span></div><div class="setting-row"><div><div class="setting-row-title">Автоматическое воспроизведение</div><div class="setting-row-desc">Автозапуск медиа отключён в WebView.</div></div><span class="setting-state">ВЫКЛЮЧЕНО</span></div><div class="setting-row"><div><div class="setting-row-title">Переходы</div><div class="setting-row-desc">Верхнеуровневая навигация ограничена HTTP и HTTPS.</div></div><span class="setting-state">ОГРАНИЧЕНО</span></div><div class="empty-feature">Встроенный блокировщик рекламы и трекеров, управление разрешениями по сайтам и изоляция профилей ещё не портированы. Здесь нет фиктивных переключателей: функции появятся только после реализации на стороне Rust/WebView2.</div></div><div class="setting-section"><h3>Приватность STELARIUM</h3><p>Нет скрытой аналитики, телеметрии и автоматической отправки отчётов об ошибках. История, закладки и сессия хранятся локально.</p></div>`;
  const shortcutRows = [["Ctrl + T","Новая вкладка"],["Ctrl + W","Закрыть вкладку"],["Ctrl + L","Фокус адресной строки"],["Ctrl + R","Обновить страницу"],["Ctrl + H","История"],["Ctrl + D","Добавить в закладки"],["Ctrl + J","Загрузки"],["Ctrl + F","Поиск на странице"],["Ctrl + P","Печать"],["Ctrl + Tab","Следующая вкладка"],["Ctrl + Shift + Tab","Предыдущая вкладка"],["Ctrl + 1…9","Переключиться на вкладку"],["Ctrl + Shift + A","Поиск по вкладкам"],["Alt + ← / →","Назад / вперёд"],["F11","Полноэкранный режим"],["Ctrl + / Ctrl -","Изменить масштаб страницы"],["Ctrl + 0","Сбросить масштаб"],["Escape","Закрыть поиск по странице"]];
  const shortcutsOptions = '<div class="setting-section"><h3>Сочетания клавиш</h3><p>Доступные сочетания текущей сборки.</p><div class="shortcut-list">' + shortcutRows.map(([key,label]) => '<div class="shortcut-row"><span>'+label+'</span><kbd>'+key+'</kbd></div>').join('') + '</div></div>';
  const content = $("#settings-content");
  content.classList.remove("tab-changing");
  content.innerHTML = ({ appearance: themeOptions, search: searchOptions, startup: startupOptions, privacy: privacyOptions, performance: performanceOptions, tabs: tabsOptions, security: securityOptions, shortcuts: shortcutsOptions, history: historyOptions, bookmarks: bookmarkOptions, downloads: downloadsOptions })[tab] || themeOptions;
  void content.offsetWidth;
  content.classList.add("tab-changing");
  const historySearch = $("#history-search");
  if (historySearch) historySearch.addEventListener("input", () => {
    const query = historySearch.value.trim().toLowerCase();
    let visible = 0;
    $("#history-list [data-history-text]").forEach(item => {
      const match = item.dataset.historyText.includes(query);
      item.hidden = !match;
      if (match) visible++;
    });
    const empty = $("#history-no-results");
    if (empty) empty.hidden = visible !== 0 || !query;
  });
  const bookmarkSearch = $("#bookmark-search");
  if (bookmarkSearch) bookmarkSearch.addEventListener("input", () => {
    const query = bookmarkSearch.value.trim().toLowerCase();
    let visible = 0;
    $("#bookmark-list [data-bookmark-text]").forEach(item => {
      const match = item.dataset.bookmarkText.includes(query);
      item.hidden = !match;
      if (match) visible++;
    });
    const empty = $("#bookmark-no-results");
    if (empty) empty.hidden = visible !== 0 || !query;
  });
  const theme = $("#settings-theme");
  if (theme) { theme.value = prefs.theme; theme.addEventListener("change", e => setTheme(e.target.value)); }
  const density = $("#settings-density");
  if (density) { density.value = prefs.density || "comfortable"; density.addEventListener("change", e => { prefs.density = e.target.value; savePreferences(); applyPreferences(); }); }
  const animations = $("#settings-animations");
  if (animations) animations.addEventListener("click", () => { prefs.animations = prefs.animations === false; savePreferences(); applyPreferences(); renderSettings("appearance"); });
  const trackingClean = $("#settings-tracking-clean");
  if (trackingClean) trackingClean.addEventListener("click", () => { prefs.cleanTrackingParams = !prefs.cleanTrackingParams; savePreferences(); renderSettings("security"); toast(prefs.cleanTrackingParams ? "Очистка параметров включена." : "Очистка параметров выключена."); });
  const engine = $("#settings-engine");
  if (engine) { engine.value = prefs.engine; engine.addEventListener("change", e => { prefs.engine = e.target.value; savePreferences(); toast("Поисковая система обновлена."); }); }
  $$("[data-setting-accent]").forEach(button => button.addEventListener("click", () => { setAccent(button.dataset.settingAccent); renderSettings("appearance"); }));
}

$$("[data-theme-choice]").forEach(button => button.addEventListener("click", () => setTheme(button.dataset.themeChoice)));
$$("[data-accent]").forEach(button => button.addEventListener("click", () => setAccent(button.dataset.accent)));
$$('input[name="engine"]').forEach(input => input.addEventListener("change", () => {
  prefs.engine = input.value;
  $$(".engine-option").forEach(option => option.classList.toggle("selected", option.contains(input)));
}));
$$(".engine-option").forEach(option => option.addEventListener("click", () => {
  const input = option.querySelector("input");
  input.checked = true;
  prefs.engine = input.value;
  $$(".engine-option").forEach(item => item.classList.toggle("selected", item === option));
}));

$("#finish-setup").addEventListener("click", () => {
  const selected = $('input[name="engine"]:checked');
  if (selected) prefs.engine = selected.value;
  prefs.setupDone = true;
  savePreferences();
  applyPreferences();
  $("#setup").hidden = true;
  $("#browser-chrome").hidden = false;
  sendCommand({ cmd: "compact-ui" });
  sendCommand({ cmd: "home" });
});
$("#open-settings").addEventListener("click", () => openSettings());
$("#close-settings").addEventListener("click", closeSettings);
$$("[data-settings-tab]").forEach(button => button.addEventListener("click", () => renderSettings(button.dataset.settingsTab)));
$("#address-form").addEventListener("submit", event => { event.preventDefault(); navigate($("#address").value); });
$("#back").addEventListener("click", () => sendCommand({ cmd: "back" }));
$("#forward").addEventListener("click", () => sendCommand({ cmd: "forward" }));
$("#reload").addEventListener("click", () => sendCommand({ cmd: "reload" }));
$("#home").addEventListener("click", () => { $("#address").value = ""; sendCommand({ cmd: "home" }); });
$("#add-tab").addEventListener("click", () => { $("#address").value = ""; sendCommand({ cmd: "new-tab" }); });
$("#gemini").addEventListener("click", () => toast("AI-панель пока не подключена."));
$("#downloads").addEventListener("click", () => { openSettings("downloads"); sendCommand({ cmd: "load-downloads" }); });
$("#menu").addEventListener("click", () => openSettings("history"));
$("#find-query").addEventListener("input", () => findInPage("next"));
$("#find-query").addEventListener("keydown", event => { if (event.key === "Enter") { event.preventDefault(); findInPage(event.shiftKey ? "previous" : "next"); } else if (event.key === "Escape") closeFind(); });
$("#find-next").addEventListener("click", () => findInPage("next"));
$("#find-prev").addEventListener("click", () => findInPage("previous"));
$("#find-close").addEventListener("click", closeFind);

applyPreferences();
sendCommand({ cmd: "sync-tabs" });
sendCommand({ cmd: "load-preferences" });
sendCommand({ cmd: "load-browser-data" });
window.matchMedia("(prefers-color-scheme: light)").addEventListener?.("change", () => {
  if (prefs.theme === "system") applyPreferences();
});

$("#settings-content").addEventListener("click", event => {
  const open = event.target.closest("[data-open-url]");
  if (open) { closeSettings(); navigate(open.dataset.openUrl); return; }
  const remove = event.target.closest("[data-remove-url]");
  if (remove) { sendCommand({ cmd: "remove-bookmark", url: remove.dataset.removeUrl }); return; }
  if (event.target.closest("#clear-history")) sendCommand({ cmd: "clear-history" });
  if (event.target.closest("#clear-downloads")) sendCommand({ cmd: "clear-downloads" });
  if (event.target.closest("#open-downloads-folder")) sendCommand({ cmd: "open-downloads-folder" });
});
$(".address-action").addEventListener("click", () => {
  const url = $("#address").value.trim();
  if (!/^https?:\/\//i.test(url)) { toast("Сначала откройте страницу, которую хотите сохранить."); return; }
  const saved = browserData.bookmarks.some(item => item.url === url);
  if (saved) { sendCommand({ cmd: "remove-bookmark", url }); toast("Закладка удалена."); }
  else { const title = tabsModel.titles[tabsModel.active] || url; sendCommand({ cmd: "add-bookmark", url, title }); toast("Страница добавлена в закладки."); }
});

window.addEventListener("keydown", event => {
  const key = event.key.toLowerCase();
  if (event.key === "Escape" && !$("#tab-search-panel").hidden) { closeTabSearch(); return; }
  if (key === "f11") { event.preventDefault(); sendCommand({ cmd: "toggle-fullscreen" }); return; }
  if (event.ctrlKey && (key === "+" || key === "=" || key === "add")) { event.preventDefault(); sendCommand({ cmd: "zoom-in" }); return; }
  if (event.ctrlKey && (key === "-" || key === "_" || key === "subtract")) { event.preventDefault(); sendCommand({ cmd: "zoom-out" }); return; }
  if (event.ctrlKey && key === "0") { event.preventDefault(); sendCommand({ cmd: "zoom-reset" }); return; }
  if (event.ctrlKey && key === "t") { event.preventDefault(); sendCommand({ cmd: "new-tab" }); }
  else if (event.ctrlKey && key === "w") { event.preventDefault(); sendCommand({ cmd: "close-tab" }); }
  else if (event.ctrlKey && key === "tab") { event.preventDefault(); const direction = event.shiftKey ? -1 : 1; sendCommand({ cmd: "switch-tab", index: (tabsModel.active + direction + tabsModel.count) % tabsModel.count }); }
  else if (event.ctrlKey && /^[1-9]$/.test(key)) { event.preventDefault(); const index = key === "9" ? tabsModel.count - 1 : Number(key) - 1; if (index >= 0 && index < tabsModel.count) sendCommand({ cmd: "switch-tab", index }); }
  else if (event.ctrlKey && key === "l") { event.preventDefault(); $("#address").focus(); $("#address").select(); }
  else if (event.ctrlKey && key === "r") { event.preventDefault(); sendCommand({ cmd: "reload" }); }
  else if (event.ctrlKey && key === "p") { event.preventDefault(); sendCommand({ cmd: "print" }); }
  else if (event.ctrlKey && key === "j") { event.preventDefault(); openSettings("downloads"); sendCommand({ cmd: "load-downloads" }); }
  else if (event.ctrlKey && key === "h") { event.preventDefault(); openSettings("history"); }
  else if (event.ctrlKey && key === "f") { event.preventDefault(); openFind(); }
  else if (event.ctrlKey && event.shiftKey && key === "a") { event.preventDefault(); openTabSearch(); }
  else if (event.ctrlKey && key === "d") { event.preventDefault(); $(".address-action").click(); }
  else if (event.altKey && key === "arrowleft") { event.preventDefault(); sendCommand({ cmd: "back" }); }
  else if (event.altKey && key === "arrowright") { event.preventDefault(); sendCommand({ cmd: "forward" }); }
});
