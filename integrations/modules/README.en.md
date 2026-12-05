# shura modules

A module is any program that shows its own card in the shura capsule: an exchange rate, a build status, a smart lamp. Any language works as long as it can send an HTTP request to `127.0.0.1`. A card can have buttons, and the module finds out which ones were pressed.

[Русский](README.md)

## Port

shura listens on `127.0.0.1`, on the port set in the `port` field of `%APPDATA%\shura\config.json`. The default is `47821`.

## Send a card

```
POST /module/<id>
Content-Type: application/json
```

The module picks its own `<id>`: lowercase Latin letters, digits and `-`, up to 32 characters. For example `btc` or `home-lamp`.

```json
{
  "title": "Market",
  "icon": "₿",
  "pill": "97,000 ▲2%",
  "value": "$97,012",
  "sub": "24h +2.1%",
  "progress": 0.62,
  "rows": [["ETH", "$3,400"], ["SOL", "$210"]],
  "buttons": [{ "id": "refresh", "label": "Refresh" }],
  "peek": false,
  "ttl": 120
}
```

| Field | Type | What it is |
|---|---|---|
| `title` | string up to 40 characters, required | card title and the module's name in settings |
| `icon` | string up to 4 characters | an emoji or a couple of characters before the title and in the small capsule |
| `pill` | string up to 40 | text in the small capsule; falls back to `value`, then `title` |
| `value` | string up to 40 | large line |
| `sub` | string up to 80 | grey line under it |
| `progress` | number from 0 to 1 | progress bar |
| `rows` | up to 8 pairs of strings, 40 characters each | a "name: value" table |
| `buttons` | up to 4 buttons `{ "id", "label" }` | `id` follows the `<id>` rules; `label` up to 20 characters |
| `peek` | `true` / `false` | open the capsule on this card for a few seconds |
| `ttl` | integer, 10 seconds or more | how long the card lives without a new send |

Each send replaces the whole card. shura skips fields it doesn't know, so a module written for a newer version still works with an older one.

Response `200`:

```json
{ "clicks": [{ "button": "refresh", "at": 1765000000 }] }
```

`clicks` lists the presses since last time, in order; `at` is Unix time in seconds. The queue is empty after the response. shura keeps up to 16 presses and drops the oldest when there are more.

## Fetch clicks without sending

```
GET /module/<id>/clicks
```

Same response as `POST`. Useful when the data changes rarely but buttons need a quick answer.

## Remove the card

```
DELETE /module/<id>
```

The card leaves the capsule until the next send. The module stays in settings.

## Response codes

| Code | When |
|---|---|
| `200` | card accepted, presses in the body |
| `204` | card removed (`DELETE`) |
| `400` | bad `id`, not JSON, body over 16 KB, not UTF-8, a field of the wrong type or over its limit; the body has a one-line reason |
| `403` | the request has an `Origin` or `Sec-Fetch-*` header, which means a browser sent it |
| `404` | unknown path, or a module that hasn't sent anything yet |
| `415` | a `POST` without `Content-Type: application/json` |
| `429` | there are already 32 modules |

## What it looks like in shura

- After the first send the module appears under "Modules" in settings, and its card goes straight into the main capsule. You can also put it in a side capsule.
- If a module is silent for more than a minute, the card says "updated N min ago". When `ttl` runs out, the card leaves the capsule until the next send.
- A pressed button turns pale until the module sends the card again, so you can see the click got through.
- `peek` fires at most once every 30 seconds per module, and only when the card is turned on and the module has "Pop up" checked in settings.
- "Forget" in settings removes the module from the list. If it sends data again, it comes back with its card turned off. To keep a module quiet, uncheck its card.
- After shura restarts, cards stay empty until their modules send data again.

## Autostart

When shura starts, it runs every program in `%APPDATA%\shura\modules` and closes them when it exits. The folder appears after shura's first start. Modules run with this folder as their working directory.

| File | Started with |
|---|---|
| `.py`, `.pyw` | `pythonw`, no console window |
| `.exe` | itself |
| `.cmd`, `.bat` | `cmd /c` |
| `.ps1` | `powershell -File` |

shura leaves other files alone. A module's output goes to a file with the same name and a `.log` extension, such as `ping.log`. If a module crashes, shura doesn't restart it until shura itself restarts. To turn a module off, move it out of the folder or change its extension.

## Examples

Send Cyrillic and emoji as UTF-8. On Windows, `curl` re-encodes JSON typed on the command line, so put the body in a file.

curl:

```
curl -X POST -H "Content-Type: application/json" --data-binary @card.json http://127.0.0.1:47821/module/btc
curl http://127.0.0.1:47821/module/btc/clicks
```

PowerShell:

```powershell
$card = @{ title = "Market"; value = '$97,012'; buttons = @(@{ id = "refresh"; label = "Refresh" }) }
$body = [Text.Encoding]::UTF8.GetBytes(($card | ConvertTo-Json -Depth 4))
$r = Invoke-RestMethod -Method Post -Uri http://127.0.0.1:47821/module/btc -ContentType "application/json; charset=utf-8" -Body $body
$r.clicks
```

Python: a working example is in [examples/counter.py](examples/counter.py). It is a counter with "+1" and "Сброс" (reset) buttons that uses only the standard library:

```
python integrations/modules/examples/counter.py
```

The second example, [examples/ping.py](examples/ping.py), checks whether sites, APIs and servers answer. It reads the addresses from `%APPDATA%\shura\ping.json`, checks them every 30 seconds and opens the capsule when something goes down or comes back. To start it with shura, copy `ping.py` into the modules folder (see "Autostart").

## Security

- shura listens only on `127.0.0.1`; other computers can't reach it.
- All module text is shown as text. HTML and scripts don't run in a card.
- shura refuses requests from browsers, so an open website can't create a card.
- Files in the `modules` folder run with your permissions. Only put programs you trust there.
- There are no tokens: any program on this computer can send a card. Programs you run already have access to everything you do.
