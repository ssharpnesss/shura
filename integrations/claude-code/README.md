# Claude Code → shura

`shura-hook.exe` ставится рядом с shura. Claude Code вызывает его в двух местах:

- `statusLine`: передаёт JSON с лимитами (`rate_limits`), а в терминал печатает строку вида `Opus · 5ч 62% · нед 31%`;
- хуки `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Stop`, `SessionEnd` и `Notification` (только `permission_prompt`): по ним shura понимает, что делает каждая сессия: думает, читает файл, выполняет команду или ждёт тебя.

Всё уходит POST-запросом на `127.0.0.1:<port>`, порт берётся из `%APPDATA%\shura\config.json`. Если shura не запущен, `shura-hook` тихо выходит меньше чем за полсекунды, и Claude Code этого не замечает.

## Подключение

```
"%LOCALAPPDATA%\shura\shura-hook.exe" install
```

Команда сохраняет копию `~/.claude/settings.json` в `settings.json.bak` и дописывает туда записи shura. Чужие хуки она не трогает. Если `statusLine` уже занят другой программой, команда его не заменит и предупредит об этом. Повторный запуск ничего не дублирует.
