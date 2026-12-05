"""A shura module: a counter with two buttons. Standard library only.

Run: python counter.py   (stop with Ctrl+C)
"""

import json
import os
import time
import urllib.error
import urllib.request


def port() -> int:
    path = os.path.join(os.environ.get("APPDATA", ""), "shura", "config.json")
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f).get("port", 47821)
    except OSError:
        return 47821


URL = f"http://127.0.0.1:{port()}/module/counter"


def send(card: dict) -> list:
    """Sends the card, returns the clicks made since the last send."""
    req = urllib.request.Request(
        URL,
        data=json.dumps(card, ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=5) as r:
        return json.load(r)["clicks"]


count = 0
while True:
    card = {
        "title": "Счётчик",
        "icon": "🔢",
        "value": str(count),
        "sub": "нажми +1 или «Сброс»",
        "buttons": [{"id": "plus", "label": "+1"}, {"id": "reset", "label": "Сброс"}],
        "ttl": 30,
    }
    try:
        for click in send(card):
            count = 0 if click["button"] == "reset" else count + 1
    except urllib.error.HTTPError as e:
        print("shura:", e.code, e.read().decode("utf-8", "replace"))
    except OSError:
        pass  # shura is not running: try again later
    time.sleep(2)
