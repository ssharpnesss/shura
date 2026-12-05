"""A shura module: checks that sites, APIs and servers answer. Standard library only.

Addresses live in %APPDATA%\\shura\\ping.json, up to 8:
    [{"name": "site", "url": "https://example.com"},
     {"name": "api", "url": "https://example.com/health"},
     {"name": "server", "url": "tcp://example.com:22"}]

An http(s) address is up when it answers with anything below 500.
A tcp address is up when the port accepts a connection.
The file is read again before every check, so edits apply without a restart.

Run: python ping.py   (or pythonw ping.py to run without a console window)
"""

import json
import os
import socket
import time
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

DIR = os.path.join(os.environ.get("APPDATA", ""), "shura")
TARGETS = os.path.join(DIR, "ping.json")
EXAMPLE = [
    {"name": "github", "url": "https://github.com"},
    {"name": "github ssh", "url": "tcp://github.com:22"},
]
CHECK_EVERY = 30
POLL_EVERY = 2
TIMEOUT = 5
MAX = 8


def port() -> int:
    try:
        with open(os.path.join(DIR, "config.json"), encoding="utf-8") as f:
            return json.load(f).get("port", 47821)
    except OSError:
        return 47821


URL = f"http://127.0.0.1:{port()}/module/ping"


def targets() -> list:
    if not os.path.exists(TARGETS):
        os.makedirs(DIR, exist_ok=True)
        with open(TARGETS, "w", encoding="utf-8") as f:
            json.dump(EXAMPLE, f, ensure_ascii=False, indent=2)
    with open(TARGETS, encoding="utf-8") as f:
        return json.load(f)[:MAX]


def check(url: str) -> tuple:
    """Returns (up, text): text is the latency, the error code or why it failed."""
    start = time.monotonic()
    try:
        if url.startswith("tcp://"):
            u = urllib.parse.urlsplit(url)
            socket.create_connection((u.hostname, u.port), TIMEOUT).close()
        else:
            req = urllib.request.Request(url, headers={"User-Agent": "shura-ping"})
            urllib.request.urlopen(req, timeout=TIMEOUT).close()
    except urllib.error.HTTPError as e:
        if e.code >= 500:
            return False, str(e.code)
    except (socket.timeout, TimeoutError):
        return False, "таймаут"
    except (OSError, ValueError):
        return False, "нет связи"
    return True, f"{round((time.monotonic() - start) * 1000)} мс"


def check_all(items: list) -> list:
    """[(name, up, text)] in the order of the file."""
    with ThreadPoolExecutor(len(items) or 1) as pool:
        got = list(pool.map(lambda t: check(t["url"]), items))
    return [(t["name"][:40], up, text) for t, (up, text) in zip(items, got)]


def card(results: list, peek: bool, now: float) -> dict:
    down = [name for name, up, _ in results if not up]
    n = len(results)
    if not down:
        pill = f"все {n}"
    elif len(down) == 1:
        pill = f"упал: {down[0]}"
    else:
        pill = f"упало {len(down)} из {n}"
    return {
        "title": "Пинг",
        "icon": "🔴" if down else "🟢",
        "pill": pill[:40],
        "value": f"{n - len(down)} из {n} работают",
        "sub": "проверено в " + time.strftime("%H:%M", time.localtime(now)),
        "rows": [[name, text if up else "✕ " + text] for name, up, text in results],
        "buttons": [{"id": "check", "label": "Проверить"}],
        "peek": peek,
        "ttl": 120,
    }


def state(results: list) -> list:
    return [(name, up) for name, up, _ in results]


def call(method: str, path: str = "", body: dict = None) -> list:
    """Sends a request to shura, returns the clicks made since the last one."""
    data = json.dumps(body, ensure_ascii=False).encode("utf-8") if body else None
    req = urllib.request.Request(URL + path, data=data, method=method)
    if data:
        req.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(req, timeout=5) as r:
        return json.load(r)["clicks"]


def main() -> None:
    prev = None
    last = 0.0
    want = True
    while True:
        try:
            if want or time.time() - last >= CHECK_EVERY:
                results = check_all(targets())
                last = time.time()
                # Open the capsule when something went up or down, or is down at start.
                peek = state(results) != prev if prev is not None else any(not up for _, up, _ in results)
                prev = state(results)
                clicks = call("POST", body=card(results, peek, last))
            else:
                clicks = call("GET", "/clicks")
            want = any(c["button"] == "check" for c in clicks)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                want = True  # shura restarted and forgot the card: send it again
            else:
                print("shura:", e.code, e.read().decode("utf-8", "replace"))
        except (urllib.error.URLError, ConnectionError):
            pass  # shura is not running: try again later
        except (OSError, ValueError, KeyError, TypeError) as e:
            print("ping.json:", e)  # bad file: say so and try again later
        time.sleep(POLL_EVERY)


if __name__ == "__main__":
    main()
