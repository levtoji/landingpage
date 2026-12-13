"""End-to-end test for api/nhie.php.

Usage: python tests/api_test.py http://127.0.0.1:8099/nhie.php
CI runs it against `php -S`; it can also be pointed at the live site.
"""

import json
import os
import sys
import urllib.error
import urllib.request

URL = sys.argv[1]


def call(body=None, query=None):
    url = URL + ("?" + query if query else "")
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, headers={"Content-Type": "text/plain"})
    try:
        with urllib.request.urlopen(req, timeout=10) as res:
            return res.status, json.load(res)
    except urllib.error.HTTPError as err:
        return err.code, json.load(err)


def ok(body):
    status, res = call(body)
    assert status == 200, (body.get("action"), status, res)
    return res


def expect_error(body, status, error):
    got_status, res = call(body)
    assert (got_status, res.get("error")) == (status, error), (body.get("action"), got_status, res)


DECK = ["b0", "b1", "c0", "b2"]

# create + join
host = ok({"action": "create", "name": " Lev ", "mode": "points", "deck": DECK, "custom": ["im Regen getanzt."]})
code, room = host["room"]["code"], host["room"]
assert len(code) == 4 and room["players"] == [{"id": 0, "name": "Lev", "score": 0, "host": True}], room
assert "token" not in json.dumps(room)
anna = ok({"action": "join", "code": code.lower(), "name": "Anna"})
expect_error({"action": "join", "code": code, "name": "anna"}, 409, "name_taken")
expect_error({"action": "join", "code": "ZZZZ" if code != "ZZZZ" else "YYYY", "name": "X"}, 404, "no_room")
expect_error({"action": "join", "code": "AB1", "name": "X"}, 400, "bad_code")
expect_error({"action": "create", "name": "X", "deck": ["c0"], "custom": []}, 400, "bad_deck")

# polling
status, res = call(query=f"action=state&code={code}")
v = res["room"]["v"]
assert call(query=f"action=state&code={code}&v={v}")[1] == {"unchanged": True}

# next/prev only apply from the expected position
r = ok({"action": "next", "code": code, "token": anna["token"], "from": 0})["room"]
assert r["pos"] == 1
r = ok({"action": "next", "code": code, "token": host["token"], "from": 0})["room"]
assert r["pos"] == 1, "a stale tap must not skip a second card"
expect_error({"action": "next", "code": code, "token": "nope", "from": 1}, 403, "not_in_room")

# answers toggle per card
r = ok({"action": "answer", "code": code, "token": anna["token"], "pos": 1})["room"]
assert r["answers"] == {"1": [anna["id"]]} and r["players"][1]["score"] == 1, r
r = ok({"action": "answer", "code": code, "token": anna["token"], "pos": 1})["room"]
assert r["answers"] == {"1": []} and r["players"][1]["score"] == 0, r
r = ok({"action": "answer", "code": code, "token": anna["token"], "pos": 0})["room"]
assert r["players"][1]["score"] == 0, "answers for other cards are ignored"

# host-only actions
expect_error({"action": "mode", "code": code, "token": anna["token"], "mode": "fingers:3"}, 403, "not_host")
r = ok({"action": "mode", "code": code, "token": host["token"], "mode": "fingers:3"})["room"]
assert r["mode"] == "fingers:3"

# finger mode: Anna loses three fingers, then the game is won and frozen
for pos in range(3):
    ok({"action": "answer", "code": code, "token": anna["token"], "pos": pos + 1})
    ok({"action": "next", "code": code, "token": anna["token"], "from": pos + 1})
r = ok({"action": "prev", "code": code, "token": anna["token"], "from": 4})["room"]
assert r["players"][1]["score"] == 3, r
r = ok({"action": "answer", "code": code, "token": host["token"], "pos": 3})["room"]
assert r["players"][0]["score"] == 0, "no answers once someone has won"

# new round
r = ok({"action": "deal", "code": code, "token": host["token"], "deck": ["b5", "b6"], "custom": [], "reset_scores": True})["room"]
assert (r["pos"], r["deck"], r["answers"], [p["score"] for p in r["players"]]) == (0, ["b5", "b6"], {}, [0, 0]), r

# host leaves: Anna becomes host; last one out closes the room
r = ok({"action": "leave", "code": code, "token": host["token"]})["room"]
assert r["players"] == [{"id": anna["id"], "name": "Anna", "score": 0, "host": True}], r
assert ok({"action": "leave", "code": code, "token": anna["token"]}) == {"closed": True}
assert call(query=f"action=state&code={code}")[0] == 404

# Per-client create limit. Only when the server was started with a known
# NHIE_CREATE_LIMIT (CI), so a run against the live site creates no extra rooms.
limit = int(os.environ.get("NHIE_TEST_CREATE_LIMIT", "0"))
if limit:
    created = 2  # the two creates above (one valid, one rejected deck) both count
    while created < limit:
        ok({"action": "create", "name": "Spam", "deck": ["b0", "b1"], "custom": []})
        created += 1
    expect_error({"action": "create", "name": "Spam", "deck": ["b0", "b1"], "custom": []}, 429, "rate_limited")

print("api ok")
