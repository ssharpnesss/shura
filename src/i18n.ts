export type Lang = "ru" | "en";

const pairs: Record<string, [string, string]> = {
  "card.sessions": ["Сессии", "Sessions"],
  "card.limits": ["Лимиты", "Limits"],
  "card.music": ["Музыка", "Music"],
  "card.update": ["Обновление", "Update"],
  "upd.title": ["Доступна версия {v}", "Version {v} is available"],
  "upd.go": ["Обновить", "Update"],
  "upd.busy": ["Скачиваю…", "Downloading…"],
  "card.github": ["GitHub", "GitHub"],
  "card.weather": ["Погода", "Weather"],
  "card.clock": ["Время", "Clock"],
  "card.volume": ["Звук", "Sound"],
  "card.mic": ["Микрофон", "Microphone"],
  "card.shelf": ["Полка", "Shelf"],
  "card.clipboard": ["Буфер обмена", "Clipboard"],
  "card.timer": ["Таймер", "Timer"],
  "card.system": ["Система", "System"],
  "card.network": ["Сеть", "Network"],
  "mod.wait": ["Ждём данные от модуля", "Waiting for the module"],
  "mod.ago": ["обновлено {n} мин назад", "updated {n} min ago"],
  "island.settings": ["Настройки", "Settings"],

  "act.shrink": ["Уменьшить", "Shrink"],
  "act.png": ["В PNG", "To PNG"],
  "act.jpg": ["В JPG", "To JPG"],
  "act.webp": ["В WEBP", "To WEBP"],
  "act.mp4": ["В MP4", "To MP4"],
  "act.gif": ["В GIF", "To GIF"],
  "act.mp3": ["В MP3", "To MP3"],
  "act.move": ["Переместить", "Move"],

  "gh.months": ["янв,фев,мар,апр,май,июн,июл,авг,сен,окт,ноя,дек", "Jan,Feb,Mar,Apr,May,Jun,Jul,Aug,Sep,Oct,Nov,Dec"],
  "gh.loading": ["Загружаю GitHub…", "Loading GitHub…"],
  "gh.total": ["{n} контрибуций за год", "{n} contributions this year"],
  "gh.streak": ["Серия: <b>{cur}</b> дн., рекорд <b>{max}</b>", "Streak: <b>{cur}</b> days, best <b>{max}</b>"],

  "limits.none": ["нет данных", "no data"],
  "limits.reset": ["сброс через {t}", "resets in {t}"],
  "limits.loading": ["Загружаю лимиты…", "Loading limits…"],
  "limits.title": ["Лимиты Claude", "Claude limits"],
  "limits.5h": ["5 часов", "5 hours"],
  "limits.week": ["Неделя", "Week"],

  "music.none": ["Сейчас ничего не играет", "Nothing is playing"],
  "music.prev": ["Предыдущий трек", "Previous track"],
  "music.pause": ["Пауза", "Pause"],
  "music.play": ["Играть", "Play"],
  "music.next": ["Следующий трек", "Next track"],

  "pill.days": ["{n} дн", "{n} d"],

  "sess.Working": ["работает", "working"],
  "sess.WaitingUser": ["ждёт ответа", "waiting for you"],
  "sess.WaitingPermission": ["ждёт разрешения", "needs permission"],
  "sess.none": ["Нет активных сессий Claude Code", "No active Claude Code sessions"],
  "perm.allow": ["Разрешить", "Allow"],
  "perm.always": ["Всегда", "Always"],
  "perm.deny": ["Отклонить", "Deny"],
  "perm.more": ["ещё {n}", "{n} more"],
  "sess.title": ["Сессии Claude Code", "Claude Code sessions"],

  "dur.dh": ["{d} д {h} ч", "{d} d {h} h"],
  "dur.hm": ["{h} ч {m} мин", "{h} h {m} min"],
  "dur.m": ["{m} мин", "{m} min"],

  "wx.clear": ["Ясно", "Clear"],
  "wx.partly": ["Переменная облачность", "Partly cloudy"],
  "wx.overcast": ["Пасмурно", "Overcast"],
  "wx.fog": ["Туман", "Fog"],
  "wx.drizzle": ["Морось", "Drizzle"],
  "wx.rain": ["Дождь", "Rain"],
  "wx.snow": ["Снег", "Snow"],
  "wx.showers": ["Ливень", "Showers"],
  "wx.snowfall": ["Снегопад", "Snowfall"],
  "wx.storm": ["Гроза", "Thunderstorm"],
  "wx.loading": ["Загружаю погоду…", "Loading weather…"],
  "wx.now": ["Сейчас", "Now"],
  "wx.range": ["от {min} до {max}", "from {min} to {max}"],
  "wx.stale": ["{e}, показаны прошлые данные", "{e}, showing older data"],

  "unit.bps": ["{n} Б/с", "{n} B/s"],
  "unit.kbps": ["{n} КБ/с", "{n} KB/s"],
  "unit.mbps": ["{n} МБ/с", "{n} MB/s"],
  "unit.gb": ["{used} / {total} ГБ", "{used} / {total} GB"],

  "vol.none": ["Нет устройств вывода", "No output devices"],
  "vol.muted": ["без звука", "muted"],
  "vol.unmute": ["Включить звук", "Unmute"],
  "vol.mute": ["Выключить звук", "Mute"],
  "vol.level": ["Громкость", "Volume"],

  "mic.none": ["Микрофон не найден", "No microphone found"],
  "mic.users": ["Слушают: <b>{list}</b>", "In use by: <b>{list}</b>"],
  "mic.nobody": ["Сейчас никто не слушает", "Nobody is listening"],
  "mic.turnOn": ["Включить микрофон", "Turn microphone on"],
  "mic.turnOff": ["Выключить микрофон", "Turn microphone off"],
  "mic.off": ["Выключен", "Off"],
  "mic.on": ["Включён", "On"],

  "shelf.clear": ["Очистить", "Clear"],
  "shelf.empty": ["Перетащи сюда файлы, потом забери их в любое окно", "Drop files here, then drag them out to any window"],
  "shelf.folder": ["папка", "folder"],
  "shelf.file": ["файл", "file"],
  "shelf.actions": ["Действия", "Actions"],
  "shelf.remove": ["Убрать", "Remove"],
  "shelf.busy": ["Делаю…", "Working…"],

  "clip.hint": ["клик показывает, второй копирует", "click to show, again to copy"],
  "clip.empty": ["Скопируй текст, и он появится здесь", "Copy some text and it shows up here"],
  "clip.translate": ["Перевести", "Translate"],

  "timer.timer": ["Таймер", "Timer"],
  "timer.work": ["Помодоро · работа", "Pomodoro · work"],
  "timer.rest": ["Помодоро · перерыв", "Pomodoro · break"],
  "timer.done": ["Время вышло", "Time's up"],
  "timer.min": ["{n} мин", "{n} min"],
  "timer.pomo": ["Помодоро 25 + 5", "Pomodoro 25 + 5"],
  "timer.paused": ["на паузе", "paused"],
  "timer.resume": ["Дальше", "Resume"],
  "timer.pause": ["Пауза", "Pause"],
  "timer.reset": ["Сброс", "Reset"],

  "sys.loading": ["Собираю данные о системе…", "Collecting system data…"],
  "sys.cpu": ["Процессор", "CPU"],
  "sys.ram": ["Память", "Memory"],
  "sys.vram": ["Видеопамять", "Video memory"],
  "sys.battery": ["Батарея", "Battery"],
  "sys.charging": ["Батарея · заряжается", "Battery · charging"],
  "sys.hot": ["GPU перегрелась", "GPU is overheating"],
  "sys.monitorOff": ["Погасить монитор", "Turn off monitor"],

  "net.offline": ["Нет подключения к сети", "No network connection"],
  "net.vpnOn": ["VPN включён", "VPN on"],
  "net.vpnOff": ["VPN выключен", "VPN off"],
  "net.proxy": ["Прокси: {p}", "Proxy: {p}"],
  "net.down": ["Загрузка", "Download"],
  "net.up": ["Отдача", "Upload"],

  "set.title": ["shura — настройки", "shura — settings"],
  "set.lang": ["Язык", "Language"],
  "set.langLabel": ["Язык интерфейса", "Interface language"],
  "set.langAuto": ["Как в системе", "Same as Windows"],
  "set.city": ["Город", "City"],
  "set.ghLogin": ["Логин", "Login"],
  "set.ghPh": ["тот, под которым вошёл gh", "the one gh is signed in as"],
  "set.ghHint": ["Данные берутся через <code>gh</code>. Если он не установлен, выполни <code>gh auth login</code>.", "Data comes from <code>gh</code>. If it isn't set up, run <code>gh auth login</code>."],
  "set.limitWarn": ["Предупреждать о лимите с", "Warn about limits from"],
  "set.connect": ["Подключить Claude Code", "Connect Claude Code"],
  "set.disconnect": ["Отключить Claude Code", "Disconnect Claude Code"],
  "set.connecting": ["Подключаю…", "Connecting…"],
  "set.disconnecting": ["Отключаю…", "Disconnecting…"],
  "set.main": ["Основная капсула", "Main capsule"],
  "set.mainHint": ["Колесо листает только отмеченные карточки.", "The mouse wheel scrolls only through checked cards."],
  "set.side": ["Боковые капсулы", "Side capsules"],
  "set.clock": ["Часы", "Clock"],
  "set.mods": ["Модули", "Modules"],
  "set.modsHint": [
    "Модуль — внешняя программа, которая присылает свою карточку. Как написать модуль: <code>integrations/modules</code>.",
    "A module is an outside program that sends its own card. How to write one: <code>integrations/modules</code>.",
  ],
  "set.modsNone": ["Модулей пока нет", "No modules yet"],
  "set.modsForget": ["Забыть", "Forget"],
  "set.modsPeek": ["Всплывать", "Pop up"],
  "set.modsSeen": ["был {n} мин назад", "{n} min ago"],
  "set.modsNever": ["не присылал с запуска", "silent since start"],
  "set.modsConfirm": [
    "Забыть модуль «{t}»? Если он пришлёт данные снова, вернётся выключенным.",
    "Forget module “{t}”? If it sends data again, it comes back turned off.",
  ],
  "set.clockStyle": ["Вид", "Style"],
  "set.clockPlain": ["обычные", "plain"],
  "set.clockFlip": ["перекидные", "flip"],
  "set.clockLed": ["точечные LED", "dot-matrix LED"],
  "set.clockSeg": ["7-сегментные", "7-segment"],
  "set.clockColor": ["Цвет", "Color"],
  "set.clock12": ["12-часовой формат (AM/PM)", "12-hour format (AM/PM)"],
  "set.left": ["Слева", "Left"],
  "set.right": ["Справа", "Right"],
  "set.sideHint": ["Маленькие капсулы рядом с основной. Наведи мышь, и капсула раскроется в свою карточку. Слева первая капсула ближе к центру.", "Small capsules next to the main one. Hover one and it opens into its card. On the left, the first capsule is closest to the center."],
  "set.capsule": ["Капсула", "Capsule"],
  "set.peek": ["Показывать уведомление", "Show notifications for"],
  "set.sec": ["сек", "sec"],
  "set.hideFs": ["Прятать над полноэкранными играми и видео", "Hide over fullscreen games and video"],
  "set.showOver": ["Не прятать поверх полноэкранных программ", "Stay visible over these fullscreen apps"],
  "set.showOverHint": ["Имена через запятую, например <code>Code.exe, WindowsTerminal.exe</code>. Поверх остальных полноэкранных окон (игры, видео) капсула прячется.", "Comma-separated, e.g. <code>Code.exe, WindowsTerminal.exe</code>. Over other fullscreen windows (games, video) the capsule hides."],
  "set.maxMode": ["Над развёрнутыми окнами", "Over maximized windows"],
  "set.maxNormal": ["как обычно", "as usual"],
  "set.maxThin": ["тонкая полоска", "thin strip"],
  "set.maxHide": ["прятать", "hide"],
  "set.maxApps": ["Каких программ", "Which apps"],
  "set.maxHint": ["Например, браузер на весь экран: капсула не закрывает вкладки. Полоска раскрывается, если задержать на ней мышь.", "For example, a maximized browser: the capsule won't cover the tabs. Hover the strip for a moment to open it."],
  "set.autostart": ["Запускать вместе с Windows", "Start with Windows"],
  "set.port": ["Порт", "Port"],
  "set.portHint": ["Порт меняется после перезапуска shura и повторного подключения Claude Code.", "A new port takes effect after restarting shura and reconnecting Claude Code."],
  "set.extra": ["Дополнительно", "Extras"],
  "set.translator": ["Переводчик в буфере обмена", "Translator in the clipboard"],
  "set.monitorOff": ["Кнопка «Погасить монитор»", "“Turn off monitor” button"],
  "set.shelfActions": ["Действия с файлами на полке", "File actions on the shelf"],
  "set.permButtons": ["Кнопки разрешения в капсуле", "Permission buttons in the capsule"],
  "set.ffmpegHint": ["Для действий с файлами нужен ffmpeg: <code>winget install Gyan.FFmpeg</code>.", "File actions need ffmpeg: <code>winget install Gyan.FFmpeg</code>."],
  "set.save": ["Сохранить", "Save"],
  "set.saving": ["Сохраняю…", "Saving…"],
  "set.saved": ["Сохранено", "Saved"],
  "set.w.network": ["Сеть и VPN", "Network and VPN"],
  "set.w.shelf": ["Полка для файлов", "File shelf"],
  "set.w.limits": ["Лимиты Claude", "Claude limits"],
  "set.w.sessions": ["Сессии Claude", "Claude sessions"],
};

export const dict: Record<Lang, Record<string, string>> = {
  ru: Object.fromEntries(Object.entries(pairs).map(([k, v]) => [k, v[0]])),
  en: Object.fromEntries(Object.entries(pairs).map(([k, v]) => [k, v[1]])),
};

let current: Lang = "ru";

export function setLang(l: Lang): void {
  current = l;
}

export function getLang(): Lang {
  return current;
}

/** Text for `key` in the current language; `{name}` placeholders filled from `vars`. Unknown key → the key itself. */
export function t(key: string, vars?: Record<string, string | number>): string {
  const s = dict[current][key] ?? key;
  return vars ? s.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? String(vars[k]) : m)) : s;
}

/** Word form for `n`: ru [one, few, many], en [one, other]. */
export function plural(n: number, forms: { ru: [string, string, string]; en: [string, string] }): string {
  if (current === "en") return n === 1 ? forms.en[0] : forms.en[1];
  const [one, few, many] = forms.ru;
  const d = n % 10, h = n % 100;
  if (h >= 11 && h <= 14) return many;
  if (d === 1) return one;
  if (d >= 2 && d <= 4) return few;
  return many;
}

export function locale(): string {
  return current === "ru" ? "ru-RU" : "en-US";
}
