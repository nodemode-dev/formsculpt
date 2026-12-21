import asyncio
import importlib
import json
import os
import re
import stat
import threading
import time
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

from family import CLAIM_CODE, MCP_PATH, WINDOW_KEY_HEADER, agent_headers, own_origin, set_policy, window_headers

HOST = {"host": "127.0.0.1:8260"}
REFUSED = "Only the formsculpt window can do this"


@pytest.fixture()
def bare():
    from app.main import app

    with TestClient(app, base_url=own_origin()) as c:
        yield c


@pytest.fixture(autouse=True)
def consent_state():
    from app.services import agents, engine

    getattr(agents, "ALWAYS_TOOLS", set()).clear()
    getattr(agents, "_declined", {}).clear()
    agents._last_poll = 0.0
    yield
    getattr(agents, "ALWAYS_TOOLS", set()).clear()
    getattr(agents, "_declined", {}).clear()
    agents._last_poll = 0.0
    if engine.available():
        engine.dispatch("new_scene", {})


def agent_dir() -> Path:
    from app.core import config

    folder = config.data_dir() / "Agent"
    folder.mkdir(exist_ok=True)
    return folder


def rpc(client, name, args, headers=None):
    body = {"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": name, "arguments": args}}
    r = client.post(MCP_PATH, json=body, headers={**HOST, **agent_headers(), **(headers or {})})
    assert r.status_code == 200, r.text
    return r.json()["result"]


def text(result) -> str:
    return " ".join(c.get("text", "") for c in result.get("content", []) if c.get("type") == "text")


def answer_next(client, choice, seen=None, wait=20.0):
    deadline = time.monotonic() + wait
    while time.monotonic() < deadline:
        q = client.get("/api/mcp/window", headers=window_headers()).json()["consent"]
        if q and (seen is None or q["id"] not in seen):
            client.post("/api/mcp/consent", json={"id": q["id"], "answer": choice}, headers=window_headers())
            return q
        time.sleep(0.05)
    return None


def in_thread(fn):
    out = {}
    worker = threading.Thread(target=lambda: out.update(fn()), daemon=True)
    worker.start()
    return worker, out


# The window key, the claim and the guard


def test_the_open_list_is_short_and_named():
    from app.core import window_key

    assert set(window_key.OPEN) == {"/api/window/key", "/api/health", "/api/version", "/api/capabilities"}


def test_api_gets_need_a_key(bare):
    from app.core import window_key
    from app.main import app

    paths = [p for p, item in app.openapi()["paths"].items() if "get" in item and p.startswith("/api/") and p not in window_key.OPEN]
    assert len(paths) > 20
    answered = []
    for path in paths:
        url = re.sub(r"\{[^}]+\}", "x", path)
        r = bare.get(url)
        if r.status_code != 403:
            answered.append(f"{path} {r.status_code}")
    assert not answered, "reads that answer with no key: " + ", ".join(answered)


@pytest.mark.parametrize("path", ["//api/sculpts", "/api//sculpts", "/api/sculpts/", "/api/./sculpts", "/api/x/../sculpts", "/api/health/"])
def test_a_path_spelled_another_way_is_still_guarded(bare, path):
    assert bare.get(path).status_code in (403, 404)
    assert bare.get(path).status_code != 200


def test_a_window_write_without_an_origin_is_refused(bare):
    from app.core import window_key

    r = bare.post("/api/engine/dispatch", json={"name": "new_scene", "args": {}}, headers={window_key.HEADER: window_key.KEY})
    assert r.status_code == 403
    assert bare.post("/api/engine/dispatch", json={"name": "new_scene", "args": {}}, headers=window_headers()).status_code == 200


def test_there_is_no_first_come_claim(bare, monkeypatch):
    from app.core import window_key

    monkeypatch.setitem(window_key.STATE, "claimed", False)
    monkeypatch.setenv(window_key.CLAIM_PRINT_ENV, "1")
    for body in (None, {}, {"code": ""}, {"code": "wrong"}):
        r = bare.post("/api/window/key", json=body) if body is not None else bare.post("/api/window/key")
        assert r.status_code in (403, 404) and "key" not in r.json()
    assert window_key.STATE["claimed"] is False


@pytest.fixture()
def known_claim(monkeypatch):
    from app.core import window_key

    monkeypatch.setattr(window_key, "_CLAIM_DIGEST", window_key._digest("test-claim-code"))
    return "test-claim-code"


def test_with_no_terminal_the_claim_route_is_closed(bare, monkeypatch, known_claim):
    from app.core import window_key

    monkeypatch.setitem(window_key.STATE, "claimed", False)
    monkeypatch.delenv(window_key.CLAIM_PRINT_ENV, raising=False)
    r = bare.post("/api/window/key", json={"code": known_claim})
    assert r.status_code == 404 and window_key.STATE["claimed"] is False


def test_the_claim_code_opens_once_and_a_second_claim_is_409(bare, monkeypatch, known_claim):
    from app.core import window_key

    monkeypatch.setitem(window_key.STATE, "claimed", False)
    monkeypatch.setitem(window_key.STATE, "secondClaim", False)
    monkeypatch.setenv(window_key.CLAIM_PRINT_ENV, "1")
    first = bare.post("/api/window/key", json={"code": known_claim})
    assert first.status_code == 200 and first.json()["key"] == window_key.KEY
    assert bare.post("/api/window/key", json={"code": known_claim}).status_code == 409
    assert bare.post("/api/window/key", json={"code": "wrong"}).status_code == 403


def test_the_claim_code_is_not_left_in_the_environment_or_in_memory():
    from app.core import window_key

    assert window_key.CLAIM_ENV not in os.environ
    assert not hasattr(window_key, "CLAIM_CODE")
    assert len(window_key._CLAIM_DIGEST) == 32


def test_the_claim_line_prints_only_when_it_may_and_only_once(capsys, monkeypatch):
    from app.core import window_key

    monkeypatch.setattr(window_key, "_CLAIM_TEXT", ["printed-once"])
    monkeypatch.delenv(window_key.CLAIM_PRINT_ENV, raising=False)
    monkeypatch.delenv(window_key.STDOUT_ENV, raising=False)
    window_key.announce("http://127.0.0.1:8260")
    assert "#claim=" not in capsys.readouterr().err
    monkeypatch.setenv(window_key.CLAIM_PRINT_ENV, "1")
    window_key.announce("http://127.0.0.1:8260")
    assert "/#claim=printed-once" in capsys.readouterr().err
    assert window_key._CLAIM_TEXT == []
    window_key.announce("http://127.0.0.1:8260")
    assert "#claim=" not in capsys.readouterr().err


def test_a_reload_keeps_the_claim_closed(tmp_path, monkeypatch):
    from app.core import window_key

    monkeypatch.setattr(window_key, "_CLAIM_GIVEN", True)
    monkeypatch.setattr(window_key, "_CLAIM_DIGEST", window_key._digest("given-code"))
    monkeypatch.setitem(window_key.STATE, "claimed", False)
    monkeypatch.setitem(window_key._SESSION, "path", tmp_path / window_key.SESSION_FILE)
    kept = dict(window_key._DIGESTS)
    try:
        assert window_key.claim("given-code") == window_key.KEY
        record = tmp_path / window_key.SESSION_FILE
        assert stat.S_IMODE(record.stat().st_mode) == 0o600 and window_key.KEY not in record.read_text()
        window_key._DIGESTS["key"] = b"\0" * 32
        monkeypatch.setitem(window_key.STATE, "claimed", False)
        assert window_key.restore(tmp_path) is True
        assert window_key.STATE["claimed"] and window_key.valid(window_key.KEY)
        assert window_key._CLAIM_DIGEST.hex() not in record.read_text()
    finally:
        window_key._DIGESTS.update(kept)


def _planted(tmp_path, record: dict, mode: int = 0o600):
    path = tmp_path / "window-session.json"
    path.write_text(json.dumps(record))
    os.chmod(path, mode)
    return path


@pytest.mark.parametrize("how", ["old plain digest", "made-up seal", "loose mode", "link", "no claim code"])
def test_a_planted_session_record_does_not_restore(tmp_path, monkeypatch, how):
    from app.core import window_key

    monkeypatch.setattr(window_key, "_CLAIM_GIVEN", how != "no claim code")
    monkeypatch.setattr(window_key, "_CLAIM_DIGEST", window_key._digest("given-code"))
    monkeypatch.setitem(window_key.STATE, "claimed", False)
    kept = dict(window_key._DIGESTS)
    planted = window_key._digest("a key someone else chose").hex()
    good_seal = window_key._session_mac(bytes.fromhex(planted)).hex()
    records = {
        "old plain digest": {"code": window_key._digest("given-code").hex(), "key": planted},
        "made-up seal": {"key": planted, "mac": "00" * 32},
        "loose mode": {"key": planted, "mac": good_seal},
        "link": {"key": planted, "mac": good_seal},
        "no claim code": {"key": planted, "mac": good_seal},
    }
    try:
        path = _planted(tmp_path, records[how], 0o644 if how == "loose mode" else 0o600)
        if how == "link":
            path.rename(tmp_path / "elsewhere.json")
            path.symlink_to(tmp_path / "elsewhere.json")
        assert window_key.restore(tmp_path) is False
        assert window_key.STATE["claimed"] is False and window_key._DIGESTS["key"] != bytes.fromhex(planted)
    finally:
        window_key._DIGESTS.update(kept)


# Signed tickets for pictures and the event stream


def test_a_ticket_needs_the_window_and_a_picture_path(bare):
    assert bare.post("/api/window/ticket", json={"path": "/api/events"}).status_code == 403
    assert bare.post("/api/window/ticket", json={"path": "/api/events"}, headers=agent_headers()).status_code == 403
    assert bare.post("/api/window/ticket", json={"path": "/api/mcp/window"}, headers=window_headers()).status_code == 400
    r = bare.post("/api/window/ticket", json={"path": "/api/chat/image/x.png"}, headers=window_headers())
    assert r.status_code == 200
    given = r.json()["ticket"]
    assert bare.get("/api/chat/image/x.png", params={"ticket": given}).status_code == 404
    assert bare.get("/api/chat/image/y.png", params={"ticket": given}).status_code == 403
    assert bare.get("/api/sculpt-settings", params={"ticket": given}).status_code == 403


def test_a_ticket_past_its_life_is_refused(bare, monkeypatch):
    from app.core import window_key

    given = window_key.ticket("/api/chat/image/x.png")
    later = time.time() + window_key.TICKET_LIFE + 5
    monkeypatch.setattr(window_key.time, "time", lambda: later)
    assert bare.get("/api/chat/image/x.png", params={"ticket": given}).status_code == 403


def test_a_made_up_ticket_is_refused(bare):
    for given in ("", "z" * 32, f"{int(time.time()) + 30}.abc", f"{int(time.time()) + 30}.éé", "²³.abc"):
        assert bare.get("/api/chat/image/x.png", params={"ticket": given}).status_code == 403


def test_a_ticket_covers_the_query_it_was_given_for(bare):
    r = bare.post("/api/window/ticket", json={"path": "/api/sculpts/s1/thumb?v=2&w=1"}, headers=window_headers())
    given = r.json()["ticket"]
    assert bare.get("/api/sculpts/s1/thumb", params={"w": "1", "v": "2", "ticket": given}).status_code != 403
    assert bare.get("/api/sculpts/s1/thumb", params={"v": "3", "w": "1", "ticket": given}).status_code == 403
    assert bare.get("/api/sculpts/s1/thumb", params={"ticket": given}).status_code == 403


def test_tickets_stay_out_of_the_access_log():
    import logging

    from app.core import quiet_log

    quiet_log.install()
    record = logging.LogRecord("uvicorn.access", logging.INFO, "", 0, '%s - "%s %s HTTP/%s" %d', ("127.0.0.1:1", "GET", "/api/events?ticket=123.secret&x=1", "1.1", 403), None)
    for f in logging.getLogger("uvicorn.access").filters:
        f.filter(record)
    assert "secret" not in record.getMessage() and "x=1" in record.getMessage()


# The agent key


def test_the_agent_key_opens_mcp_only(bare):
    ping = {"jsonrpc": "2.0", "id": 1, "method": "ping", "params": {}}
    assert bare.post("/mcp", json=ping, headers=agent_headers()).status_code == 200
    r = bare.post("/mcp", json=ping)
    assert r.status_code == 403 and "agent key" in r.json()["detail"]
    assert bare.get("/api/mcp/status", headers=agent_headers()).status_code == 200
    for method, path, body in (("GET", "/api/mcp/window", None), ("POST", "/api/mcp/consent", {"id": "x", "answer": "once"}),
                               ("POST", "/api/engine/dispatch", {"name": "new_scene", "args": {}}), ("GET", "/api/sculpts", None),
                               ("POST", "/api/commands/agents.prefs", {"agentFolders": ["/"]})):
        r = bare.request(method, path, json=body, headers={**agent_headers(), "origin": own_origin()})
        assert r.status_code == 403 and r.json()["detail"] == REFUSED, path


def test_the_agent_key_file_is_private_and_only_its_digest_is_kept(tmp_path):
    from app.core import agent_key

    kept = dict(agent_key._STATE)
    try:
        path = agent_key.issue(tmp_path)
        token = path.read_text().strip()
        assert stat.S_IMODE(path.stat().st_mode) == 0o600
        assert token not in json.dumps({k: str(v) for k, v in agent_key._STATE.items()})
        assert agent_key.valid(token) and not agent_key.valid(token + "x")
        path.write_text("another engine's key\n")
        agent_key.withdraw()
        assert path.exists()
    finally:
        agent_key._STATE.update(kept)


def test_the_stdio_bridge_sends_the_agent_key(tmp_path, monkeypatch):
    import importlib.util

    spec = importlib.util.spec_from_file_location("fsc_stdio", Path(__file__).resolve().parents[2] / "setup" / "mcp_stdio.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    (tmp_path / "mcp-agent.key").write_text("the-key\n")
    monkeypatch.setenv("FSC_DATA_DIR", str(tmp_path))
    assert bridge.agent_headers()["Authorization"] == "Bearer the-key"


def test_the_project_mcp_config_holds_no_key():
    text = (Path(__file__).resolve().parents[2] / ".mcp.json").read_text()
    assert "Bearer" not in text and "authorization" not in text.lower()


# The tool contract


def test_every_tool_has_a_title_and_four_boolean_hints():
    from app.routers import mcp

    listed = mcp.tools()
    assert len(listed) > 100
    for t in listed:
        hints = t["annotations"]
        assert t["title"] and t["title"] != t["name"] and hints["title"] == t["title"]
        assert all(isinstance(hints[h], bool) for h in ("readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint")), t["name"]
        assert not (hints["readOnlyHint"] and hints["destructiveHint"]), t["name"]
        assert t["inputSchema"]["additionalProperties"] is False


@pytest.mark.parametrize("broken", [
    {"annotations": {"readOnlyHint": True, "destructiveHint": False, "idempotentHint": True}},
    {"annotations": {"readOnlyHint": True, "destructiveHint": True, "idempotentHint": True, "openWorldHint": False}},
    {"annotations": {"readOnlyHint": 1, "destructiveHint": False, "idempotentHint": True, "openWorldHint": False}},
    {"label": "get_thing"},
    {"label": ""},
    {"inputSchema": {"type": "object", "properties": {}}},
])
def test_a_tool_that_breaks_the_contract_is_refused_at_load(broken):
    from app.routers import mcp

    good = {"name": "get_thing", "label": "Get the thing", "description": "d", "inputSchema": {"type": "object", "properties": {}, "additionalProperties": False},
            "annotations": {"readOnlyHint": True, "destructiveHint": False, "idempotentHint": True, "openWorldHint": False}}
    mcp.tool(good)
    with pytest.raises(ValueError):
        mcp.tool({**good, **broken})


@pytest.mark.parametrize("name", ["save_project", "export_mesh", "record_turntable", "gof_send", "send_to_substance", "bake_maps", "bridge_send"])
def test_tools_that_write_files_are_destructive(name):
    from app.routers import mcp

    t = next(t for t in mcp.tools() if t["name"] == name)
    assert t["annotations"]["destructiveHint"] is True


@pytest.mark.parametrize("name", ["undo", "redo"])
def test_undo_and_redo_are_not_destructive(name):
    from app.routers import mcp

    assert next(t for t in mcp.tools() if t["name"] == name)["annotations"]["destructiveHint"] is False


def test_an_unknown_argument_is_a_tool_error_naming_what_the_tool_takes(guard_client):
    result = rpc(guard_client, "get_scene", {"verbose": True})
    assert result["isError"] is True and "does not take verbose" in text(result) and "It takes" in text(result)


def test_a_wrong_type_is_a_tool_error(guard_client):
    set_policy("allowed")
    result = rpc(guard_client, "rename_object", {"name": 5})
    assert result["isError"] is True and "name must be string" in text(result)
    result = rpc(guard_client, "add_primitive", {"kind": "cube", "detail": True})
    assert result["isError"] is True


def test_a_number_given_as_text_is_still_accepted(guard_client):
    set_policy("allowed")
    result = rpc(guard_client, "add_primitive", {"kind": "cube", "detail": "8"})
    assert not result.get("isError"), text(result)


# Consent


def test_always_is_per_tool_and_the_question_shows_every_argument(guard_client):
    from app.services import engine

    guard_client.get("/api/mcp/window", headers=window_headers())
    long_name = "n" * 3000 + "‮ end"
    worker, out = in_thread(lambda: rpc(guard_client, "add_primitive", {"kind": "cube"}, {"x-formsculpt-client": "claude"}))
    q = answer_next(guard_client, "always")
    worker.join(20)
    assert q and q["tool"] == "add_primitive" and "always" in q["answers"]
    assert q["agent"] == "Outside agent: claude" and "kind=cube" in q["text"]
    assert not out.get("isError")
    assert engine.object_count() == 1
    assert not rpc(guard_client, "add_primitive", {"kind": "sphere"}).get("isError")
    worker, out = in_thread(lambda: rpc(guard_client, "rename_object", {"name": long_name}))
    q = answer_next(guard_client, "once")
    worker.join(20)
    assert q and "n" * 3000 in q["text"] and "\\u{202e}" in q["text"] and "\\u{2028}" in q["text"] and "‮" not in q["text"]


def test_arguments_too_long_to_show_are_refused(guard_client):
    guard_client.get("/api/mcp/window", headers=window_headers())
    result = rpc(guard_client, "rename_object", {"name": "x" * 30000})
    assert result["isError"] is True and "too long" in text(result)


def test_a_self_reported_name_is_shown_as_an_outside_agent_and_trusts_nothing(guard_client):
    from app.services import agents

    guard_client.get("/api/mcp/window", headers=window_headers())
    worker, out = in_thread(lambda: rpc(guard_client, "undo", {}, {"x-formsculpt-client": "formsculpt's agent tab"}))
    q = answer_next(guard_client, "deny")
    worker.join(20)
    assert q["agent"].startswith("Outside agent: ")
    assert agents.ALWAYS_TOOLS == set()


def test_nobody_but_the_window_answers(bare):
    from app.services import agents

    agents._waiting.append({"id": "q1", "tool": "undo", "agent": "a", "text": "t", "answers": ["deny", "once", "always"], "asked": 0})
    try:
        for headers in ({}, agent_headers(), {"origin": own_origin()}):
            assert bare.post("/api/mcp/consent", json={"id": "q1", "answer": "always"}, headers=headers).status_code == 403
        assert agents.ALWAYS_TOOLS == set()
        assert bare.post("/api/mcp/consent", json={"id": "q1", "answer": "maybe"}, headers=window_headers()).status_code == 409
    finally:
        agents._waiting.clear()


def test_at_most_four_questions_wait(guard_client):
    from app.services import agents

    guard_client.get("/api/mcp/window", headers=window_headers())
    agents._waiting.extend({"id": f"q{i}", "tool": "undo", "agent": "a", "text": "t", "answers": ["deny"], "asked": 0} for i in range(agents.MAX_WAITING))
    try:
        result = rpc(guard_client, "redo", {})
        assert result["isError"] is True and "questions waiting" in text(result)
    finally:
        agents._waiting.clear()


def test_the_wait_is_ninety_seconds():
    from app.services import agents

    assert agents.ASK_SECONDS == 90


@pytest.mark.parametrize("name", ["run_command", "terminal_open", "run_script", "plugin_install", "set_api_key", "agent_settings", "schedule_job", "extension_command"])
def test_always_is_never_offered_for_tools_that_run_code_or_change_settings(name):
    from app.services import agents

    assert agents.no_always(name)


def test_a_stored_always_is_not_honoured_for_a_tool_that_may_not_have_one():
    from app.services import agents

    agents.ALWAYS_TOOLS.update({"run_script", "add_primitive"})
    assert asyncio.run(agents.permit("add_primitive", {"kind": "cube"})) is None
    refused = asyncio.run(agents.permit("run_script", {"code": "x"}))
    assert refused and "window is not open" in refused


def test_no_listed_tool_that_starts_code_can_get_always():
    from app.routers import mcp
    from app.services import agents

    for t in mcp.tools():
        if re.search(r"(run|exec|script|shell|terminal|plugin|install|python|eval)", t["name"]):
            assert agents.no_always(t["name"]), t["name"]


# Files


def test_a_path_must_be_given_exactly(guard_client):
    set_policy("allowed")
    folder = agent_dir()
    for given in ("", " " + str(folder / "a.fsc"), str(folder / "a.fsc") + " ", "a.fsc", str(folder / ".." / "Agent" / "a.fsc"), str(folder) + "//a.fsc"):
        result = rpc(guard_client, "save_project", {"path": given})
        assert result["isError"] is True, given
        assert not (folder / "a.fsc").exists()


def test_the_agent_folder_is_used_and_nothing_is_replaced(guard_client):
    set_policy("allowed")
    target = agent_dir() / "kept.fsc"
    target.unlink(missing_ok=True)
    rpc(guard_client, "add_primitive", {"kind": "cube"})
    result = rpc(guard_client, "save_project", {"path": str(target)})
    assert not result.get("isError"), text(result)
    assert target.is_file() and result["structuredContent"]["path"] == str(target)
    before = target.read_bytes()
    again = rpc(guard_client, "save_project", {"path": str(target)})
    assert again["isError"] is True and "already exists" in text(again)
    assert target.read_bytes() == before
    opened = rpc(guard_client, "open_project", {"path": str(target)})
    assert not opened.get("isError"), text(opened)
    target.unlink()


def test_a_path_outside_the_folders_is_refused_with_no_window(guard_client, tmp_path):
    set_policy("allowed")
    result = rpc(guard_client, "save_project", {"path": str(tmp_path / "out.fsc")})
    assert result["isError"] is True and "outside the folders" in text(result)
    assert not (tmp_path / "out.fsc").exists()


def test_a_path_outside_is_asked_with_deny_and_once_and_shows_the_final_file(guard_client, tmp_path):
    set_policy("allowed")
    guard_client.get("/api/mcp/window", headers=window_headers())
    worker, out = in_thread(lambda: rpc(guard_client, "save_project", {"path": str(tmp_path / "asked.fsc")}))
    q = answer_next(guard_client, "once")
    worker.join(20)
    assert q["answers"] == ["deny", "once"] and os.path.realpath(tmp_path / "asked.fsc") in q["text"]
    assert (tmp_path / "asked.fsc").is_file()


def test_a_link_out_of_the_agent_folder_is_outside(guard_client, tmp_path):
    set_policy("allowed")
    link = agent_dir() / "out-link"
    link.unlink(missing_ok=True)
    link.symlink_to(tmp_path, target_is_directory=True)
    try:
        result = rpc(guard_client, "save_project", {"path": str(link / "x.fsc")})
        assert result["isError"] is True and "outside the folders" in text(result)
        assert not (tmp_path / "x.fsc").exists()
    finally:
        link.unlink()


def test_a_file_link_is_never_written_through_or_read(guard_client, tmp_path):
    set_policy("allowed")
    secret = tmp_path / "secret.png"
    secret.write_bytes(b"not a png")
    link = agent_dir() / "a-link.png"
    link.unlink(missing_ok=True)
    link.symlink_to(secret)
    try:
        assert rpc(guard_client, "record_turntable", {"path": str(link)})["isError"] is True
        assert secret.read_bytes() == b"not a png"
        result = rpc(guard_client, "alpha_load", {"name": "x", "path": str(link)})
        assert result["isError"] is True and "outside the folders" in text(result)
    finally:
        link.unlink()


def test_a_hard_linked_file_is_refused(guard_client, tmp_path):
    set_policy("allowed")
    source = tmp_path / "h.fsc"
    source.write_bytes(b"x")
    linked = agent_dir() / "h.fsc"
    linked.unlink(missing_ok=True)
    os.link(source, linked)
    try:
        result = rpc(guard_client, "open_project", {"path": str(linked)})
        assert result["isError"] is True and "hard link" in text(result)
    finally:
        linked.unlink()


def test_a_picture_path_is_read_through_the_check(guard_client):
    from app.services import engine

    set_policy("allowed")
    picture = agent_dir() / "alpha.png"
    rpc(guard_client, "add_primitive", {"kind": "sphere"})
    view = engine.dispatch("get_view", {"width": 64, "height": 64})
    import base64

    picture.write_bytes(base64.b64decode(view["result"]["png_base64"]))
    try:
        result = rpc(guard_client, "alpha_load", {"name": "fromfile", "path": str(picture)})
        assert not result.get("isError"), text(result)
    finally:
        picture.unlink()


def test_a_gltf_export_writes_both_files_in_place(guard_client):
    set_policy("allowed")
    target = agent_dir() / "both.gltf"
    for p in (target, target.with_suffix(".bin")):
        p.unlink(missing_ok=True)
    rpc(guard_client, "add_primitive", {"kind": "cube"})
    result = rpc(guard_client, "export_mesh", {"path": str(target)})
    try:
        assert not result.get("isError"), text(result)
        assert target.is_file() and target.with_suffix(".bin").is_file()
        assert result["structuredContent"]["bin"] == str(target.with_suffix(".bin"))
    finally:
        for p in (target, target.with_suffix(".bin")):
            p.unlink(missing_ok=True)


def test_the_agent_tab_skips_the_change_question_but_not_the_folder_gate(guard_client, tmp_path):
    from app.services import agents

    token = agents.issue()
    try:
        tab = {"x-formsculpt-inapp": token, "authorization": ""}
        assert not rpc(guard_client, "add_primitive", {"kind": "cube"}, tab).get("isError")
        result = rpc(guard_client, "save_project", {"path": str(tmp_path / "tab.fsc")}, tab)
        assert result["isError"] is True and "outside the folders" in text(result)
    finally:
        agents.revoke(token)


@pytest.mark.parametrize("name,args", [("gof_send", {"target": "blender"}), ("gof_send", {"target": "blender", "folder": "/tmp/gof"}),
                                       ("bridge_send", {"path": "/tmp/bridge.glb"})])
def test_tools_that_keep_a_path_for_later_are_window_only(guard_client, monkeypatch, tmp_path, name, args):
    set_policy("allowed")
    monkeypatch.setenv("FORMSCULPT_GOF", str(tmp_path / "gof"))
    rpc(guard_client, "add_primitive", {"kind": "cube"})
    result = rpc(guard_client, name, args)
    assert result["isError"] is True and "only the formsculpt window" in text(result)
    assert not (tmp_path / "gof").exists()
    window = guard_client.post("/api/engine/dispatch", json={"name": "get_scene", "args": {}}, headers=window_headers())
    assert window.status_code == 200


def test_a_path_outside_is_not_opened_before_the_person_answers(guard_client, tmp_path):
    set_policy("allowed")
    model = tmp_path / "model.gltf"
    model.write_text(json.dumps({"buffers": [{"uri": "/SECRET-URI-TEXT"}]}))
    there = text(rpc(guard_client, "import_mesh", {"path": str(model)}))
    missing = text(rpc(guard_client, "import_mesh", {"path": str(tmp_path / "missing.gltf")}))
    assert "SECRET-URI-TEXT" not in there and "outside the folders" in there
    assert there == missing


def test_a_file_swapped_between_the_question_and_the_call_is_refused(tmp_path):
    from app.services import agent_calls, agent_paths

    model = tmp_path / "m.fsc"
    model.write_bytes(b"first")
    q = agent_calls.asked("open_project", {"path": str(model)}, [])
    assert agent_calls.plan("open_project", {"path": str(model)}, q).targets
    model.unlink()
    (tmp_path / "other.fsc").write_bytes(b"second")
    (tmp_path / "other.fsc").rename(model)
    with pytest.raises(agent_paths.PathRefused):
        agent_calls.plan("open_project", {"path": str(model)}, q)
    folder = tmp_path / "out"
    folder.mkdir()
    q = agent_calls.asked("save_project", {"path": str(folder / "n.fsc")}, [])
    folder.rename(tmp_path / "away")
    folder.mkdir()
    with pytest.raises(agent_paths.PathRefused):
        agent_calls.plan("save_project", {"path": str(folder / "n.fsc")}, q)


def test_a_link_swapped_between_the_question_and_the_call_is_refused(tmp_path):
    from app.services import agent_calls, agent_paths

    granted = tmp_path / "granted"
    (granted / "real").mkdir(parents=True)
    outside = tmp_path / "outside"
    outside.mkdir()
    link = granted / "via"
    link.symlink_to(granted / "real", target_is_directory=True)
    args = {"path": str(link / "n.fsc")}
    q = agent_calls.asked("save_project", args, [granted])
    assert q.files == [] and q.outside == set()
    link.unlink()
    link.symlink_to(outside, target_is_directory=True)
    with pytest.raises(agent_paths.PathRefused):
        agent_calls.plan("save_project", args, q)
    assert not (outside / "n.fsc").exists()


def test_files_a_gltf_names_outside_are_asked_about_by_name(guard_client, tmp_path):
    from app.services import engine

    set_policy("allowed")
    rpc(guard_client, "add_primitive", {"kind": "cube"})
    model = agent_dir() / "send.gltf"
    for p in (model, model.with_suffix(".bin")):
        p.unlink(missing_ok=True)
    assert not rpc(guard_client, "export_mesh", {"path": str(model)}).get("isError")
    outside = tmp_path / "in"
    outside.mkdir()
    (outside / "send.gltf").write_bytes(model.read_bytes())
    (outside / "send.bin").write_bytes(model.with_suffix(".bin").read_bytes())
    for p in (model, model.with_suffix(".bin")):
        p.unlink()
    engine.dispatch("new_scene", {})
    guard_client.get("/api/mcp/window", headers=window_headers())
    seen = set()
    worker, out = in_thread(lambda: rpc(guard_client, "import_mesh", {"path": str(outside / "send.gltf")}))
    first = answer_next(guard_client, "once", seen)
    seen.add(first["id"])
    second = answer_next(guard_client, "deny", seen)
    worker.join(20)
    assert os.path.join(os.path.realpath(outside), "send.bin") in second["text"]
    assert out.get("isError") is True and engine.object_count() == 0


def test_a_folder_swapped_after_the_answer_is_not_written_into(tmp_path):
    from app.services import agent_paths

    place = tmp_path / "place"
    place.mkdir()
    t = agent_paths.resolve("path", str(place / "new.fsc"), "write")
    place.rename(tmp_path / "moved")
    place.mkdir()
    staged = tmp_path / "staged"
    staged.mkdir()
    (staged / "new.fsc").write_bytes(b"x")
    with pytest.raises(agent_paths.PathRefused):
        agent_paths.publish(staged, t, {"new.fsc"})
    assert list(place.iterdir()) == [] and list((tmp_path / "moved").iterdir()) == []


def test_substance_pictures_are_read_through_the_folder_without_links(tmp_path):
    from app.services import agent_paths

    folder = tmp_path / "painter"
    folder.mkdir()
    (folder / "A_BaseColor.png").write_bytes(b"png")
    (tmp_path / "secret.png").write_bytes(b"secret")
    (folder / "B_BaseColor.png").symlink_to(tmp_path / "secret.png")
    os.link(tmp_path / "secret.png", folder / "C_BaseColor.png")
    (folder / "notes.txt").write_text("x")
    t = agent_paths.resolve("folder", str(folder), "folder_read")
    assert agent_paths.folder_pictures(t, 64, 1 << 20) == [("A_BaseColor.png", b"png")]


def test_a_gltf_export_outside_names_both_files_in_the_question(guard_client, tmp_path):
    set_policy("allowed")
    guard_client.get("/api/mcp/window", headers=window_headers())
    rpc(guard_client, "add_primitive", {"kind": "cube"})
    worker, out = in_thread(lambda: rpc(guard_client, "export_mesh", {"path": str(tmp_path / "m.gltf")}))
    q = answer_next(guard_client, "once")
    worker.join(20)
    real = os.path.realpath(tmp_path)
    assert os.path.join(real, "m.gltf") in q["text"] and os.path.join(real, "m.bin") in q["text"]
    assert (tmp_path / "m.gltf").is_file() and (tmp_path / "m.bin").is_file()


def test_a_gltf_export_never_replaces_its_buffer_file(guard_client):
    set_policy("allowed")
    target = agent_dir() / "kept.gltf"
    buffer = target.with_suffix(".bin")
    target.unlink(missing_ok=True)
    buffer.write_bytes(b"keep")
    try:
        rpc(guard_client, "add_primitive", {"kind": "cube"})
        result = rpc(guard_client, "export_mesh", {"path": str(target)})
        assert result["isError"] is True and "already exists" in text(result)
        assert buffer.read_bytes() == b"keep" and not target.exists()
    finally:
        buffer.unlink()


def test_a_folder_outside_is_asked_again_with_every_file_before_anything_is_written(guard_client, tmp_path):
    set_policy("allowed")
    guard_client.get("/api/mcp/window", headers=window_headers())
    rpc(guard_client, "add_primitive", {"kind": "sphere"})
    rpc(guard_client, "uv_unwrap", {})
    folder = tmp_path / "maps"
    seen = set()
    worker, out = in_thread(lambda: rpc(guard_client, "bake_maps", {"path": str(folder), "size": 256}))
    first = answer_next(guard_client, "once", seen, wait=60)
    seen.add(first["id"])
    second = answer_next(guard_client, "deny", seen, wait=120)
    worker.join(30)
    assert second and "_color.png" in second["text"] and second["answers"] == ["deny", "once"]
    assert out.get("isError") is True and "None of its files were written" in text(out)
    assert not folder.exists() or not any(folder.iterdir())


NOT_FILE_PATHS = {
    ("get_view", "pass"), ("get_view", "render"), ("get_view", "tone"), ("set_visibility", "folder"), ("set_folder", "folder"),
    ("edit_build", "interp"), ("cut_shape", "shape"), ("curve_tube", "interp"), ("sculpt_stroke", "brush"), ("sculpt_stroke", "stroke"), ("brush_reach", "brush"), ("brush_reach", "stroke"),
    ("alpha_load", "png_base64"), ("spotlight_add", "png_base64"), ("paint_project", "png_base64"), ("fit_photo", "png_base64"), ("uv_straighten", "mode"),
    ("inspect_dna", "dna_base64"), ("import_dna", "dna_base64"),
    ("mask_shape", "shape"), ("group_from_outline", "shape"), ("hide_shape", "shape"), ("split_shape", "shape"), ("array_object", "interp"),
    ("import_mesh", "name"), ("import_mesh", "up_axis"), ("export_mesh", "up_axis"), ("gof_send", "target"),
}


def test_every_argument_that_names_a_file_goes_through_the_path_check():
    from app.routers import mcp
    from app.services import agent_calls

    unchecked = []
    for t in mcp.tools():
        for arg, spec in t["inputSchema"].get("properties", {}).items():
            kinds = spec.get("type") if isinstance(spec.get("type"), list) else [spec.get("type")]
            words = f"{arg} {spec.get('description', '')}".lower()
            if "string" in kinds and re.search(r"\b(path|file|folder|directory|png|exr|obj|glb)\b", words):
                checked = arg in agent_calls.PATH_ARGS.get(t["name"], {}) or t["name"] in agent_calls.WINDOW_ONLY
                if not checked and (t["name"], arg) not in NOT_FILE_PATHS:
                    unchecked.append(f"{t['name']}.{arg}")
    assert not unchecked, "path-like arguments the path check does not see: " + ", ".join(unchecked)


def test_tools_that_use_stored_paths_are_asked_every_time_without_always(guard_client):
    from app.routers import mcp
    from app.services import agent_calls, agents

    listed = {t["name"] for t in mcp.tools()}
    assert set(agent_calls.STORED_PATHS) <= listed
    for name in agent_calls.STORED_PATHS:
        agents.ALWAYS_TOOLS.add(name)
        assert agent_calls.asked(name, {}, [])
        result = rpc(guard_client, name, {})
        assert result["isError"] is True and "outside the folders" in text(result)


def test_every_tool_that_writes_or_reads_files_by_itself_is_listed():
    from app.routers import mcp
    from app.services import agent_calls

    by_itself = [t["name"] for t in mcp.tools() if re.match(r"(bridge|gof|substance|link)_", t["name"])
                 and not t["inputSchema"].get("properties", {}).keys() & {"path", "folder"}]
    unlisted = [n for n in by_itself if n not in agent_calls.STORED_PATHS and n not in ("link_pull", "link_push")]
    assert not unlisted, unlisted


def test_a_granted_folder_is_recognised_by_identity_not_spelling(tmp_path):
    from app.services import agent_paths

    folder = tmp_path / "Granted"
    folder.mkdir()
    (folder / "inner").mkdir()
    other = tmp_path / "other"
    other.mkdir()
    assert agent_paths.inside(str(folder / "inner" / "new.fsc"), [folder])
    assert not agent_paths.inside(str(other / "new.fsc"), [folder])
    respelled = str(tmp_path / "granted" / "inner" / "new.fsc")
    if os.path.exists(tmp_path / "granted"):
        assert agent_paths.inside(respelled, [folder])


def test_a_file_the_question_did_not_name_is_not_published(tmp_path):
    from app.services import agent_paths

    staged = tmp_path / "staged"
    staged.mkdir()
    (staged / "asked.fsc").write_bytes(b"a")
    (staged / "extra.txt").write_bytes(b"b")
    place = tmp_path / "place"
    place.mkdir()
    t = agent_paths.resolve("path", str(place / "asked.fsc"), "write")
    with pytest.raises(agent_paths.PathRefused):
        agent_paths.publish(staged, t, {"asked.fsc"})
    assert list(place.iterdir()) == []


def test_a_tool_that_breaks_the_contract_is_left_out_not_fatal(monkeypatch):
    from app.routers import mcp

    real = mcp.tool

    def broken(c):
        if c["name"] == "undo":
            raise ValueError("undo is broken")
        return real(c)

    monkeypatch.setattr(mcp, "tool", broken)
    names = {t["name"] for t in mcp.tools()}
    assert "undo" not in names and "redo" in names


def test_path_arguments_show_combining_marks_and_the_name_is_cut_before_escaping():
    from app.services import agents

    q = agents.question("save_project", {"path": "/a/é.fsc"}, [])
    assert "\\u{0301}" in q
    label = agents.agent_label("x" * 59 + "‮" + "y" * 10, False)
    assert label.endswith("\\u{202e}") and "y" not in label


def test_a_recent_decline_still_refuses_the_agent_tab():
    from app.services import agents

    agents._declined["add_primitive"] = time.monotonic() + 60
    assert "did not allow" in asyncio.run(agents.permit("add_primitive", {"kind": "cube"}, inapp=True))
    assert asyncio.run(agents.permit("rename_object", {"name": "x"}, inapp=True)) is None


def test_agent_folders_are_validated(bare, tmp_path):
    for value in (["relative"], [" /padded"], ["/a/../b"], ["/x"] * 51, "/not-a-list"):
        r = bare.post("/api/commands/agents.prefs", json={"agentFolders": value}, headers=window_headers())
        assert r.status_code == 400, value
    good = os.path.realpath(tmp_path)
    r = bare.post("/api/commands/agents.prefs", json={"agentFolders": [good]}, headers=window_headers())
    assert r.status_code == 200, r.text
    from app.services import agent_paths

    assert good in [str(p) for p in agent_paths.granted()]
    bare.post("/api/commands/agents.prefs", json={"agentFolders": []}, headers=window_headers())
