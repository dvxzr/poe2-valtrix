"""Hourly mirror of poe.ninja's PoE 2 economy overviews for Valtrix.

poe.ninja asks desktop apps not to call its API from every user's machine but to go
through their own backend (https://poe.ninja/docs/api). This script is that backend:
a GitHub Actions job runs it once an hour (poe.ninja's PoE 2 data refreshes about
hourly), and the result is published as static files on GitHub Pages. The app reads
`<pages>/ninja/<league-slug>/<Type>.json` — the poe.ninja response, unchanged.

Only the documented public endpoints are used:
  GET /poe2/api/economy/leagues
  GET /poe2/api/economy/exchange/current/overview?league=..&type=..

Usage: python tools/ninja_mirror.py <out-dir>   (env MIRROR_LIMIT=n: first n types only)
"""

import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request

BASE = "https://poe.ninja/poe2/api/economy"
UA = "Valtrix-mirror/1.0 (contact: https://github.com/dvxzr/poe2-valtrix)"
# Must match `valtrix_economy::Category::api_type`.
TYPES = [
    "Currency", "Fragments", "Abyss", "UncutGems", "LineageSupportGems", "Essences",
    "SoulCores", "Idols", "Runes", "Ritual", "Expedition", "Delirium", "Breach",
    "Verisium", "Forgemarks",
]
PAUSE = 1.0  # seconds between requests: one polite client


def slug(league: str) -> str:
    """Same as `valtrix_economy::league_slug`."""
    return re.sub(r"[^a-z0-9]+", "-", league.lower()).strip("-")


def get(url: str):
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode("utf-8"))


def main() -> int:
    out = sys.argv[1] if len(sys.argv) > 1 else "site"
    limit = int(os.environ.get("MIRROR_LIMIT", "0")) or len(TYPES)
    leagues = get(f"{BASE}/leagues")
    index = {"generated_at": int(time.time()), "source": "https://poe.ninja", "leagues": []}
    failures = 0
    for lg in leagues:
        lid = lg["id"]
        entry = {"id": lid, "name": lg.get("name", lid), "slug": slug(lid), "types": []}
        for t in TYPES[:limit]:
            time.sleep(PAUSE)
            q = urllib.parse.urlencode({"league": lid, "type": t})
            try:
                data = get(f"{BASE}/exchange/current/overview?{q}")
            except Exception as e:  # noqa: BLE001 - keep mirroring the rest
                print(f"{lid} / {t}: {e}", file=sys.stderr)
                failures += 1
                continue
            if not isinstance(data, dict) or "lines" not in data:
                print(f"{lid} / {t}: unexpected response", file=sys.stderr)
                failures += 1
                continue
            path = os.path.join(out, "ninja", entry["slug"])
            os.makedirs(path, exist_ok=True)
            with open(os.path.join(path, f"{t}.json"), "w", encoding="utf-8") as f:
                json.dump(data, f, ensure_ascii=False, separators=(",", ":"))
            entry["types"].append(t)
        index["leagues"].append(entry)
        print(f"{lid}: {len(entry['types'])} types")
    os.makedirs(os.path.join(out, "ninja"), exist_ok=True)
    with open(os.path.join(out, "ninja", "index.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, ensure_ascii=False, indent=1)
    with open(os.path.join(out, "index.html"), "w", encoding="utf-8") as f:
        f.write(
            "<!doctype html><meta charset=utf-8><title>Valtrix data mirror</title>"
            "<p>Hourly mirror of poe.ninja PoE 2 economy data for "
            "<a href='https://github.com/dvxzr/poe2-valtrix'>Valtrix</a>. "
            "Data: <a href='https://poe.ninja'>poe.ninja</a>. "
            "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.</p>"
        )
    # Publish only if most of it worked; a failed run keeps the previous deployment.
    total = len(leagues) * limit
    return 1 if total == 0 or failures > total // 2 else 0


if __name__ == "__main__":
    sys.exit(main())
