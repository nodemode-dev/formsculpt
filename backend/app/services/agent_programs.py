from __future__ import annotations

import json
import os
import secrets
import subprocess
import threading
import time
from pathlib import Path

from app.core import config
from app.services import agent_lookup, agents, claude_code, providers, terminal
from app.services.commands import CommandError

agent_lookup.register("opencode", "OpenCode", ("opencode",), setting="opencodeBin", install="curl -fsSL https://opencode.ai/install | bash",
                      install_windows="npm install -g opencode-ai", home=(".opencode/bin",), windows=("home:.opencode/bin",))
agent_lookup.register("ollama", "Ollama", ("ollama",), setting="ollamaBin", install="curl -fsSL https://ollama.com/install.sh | sh",
                      install_windows="irm https://ollama.com/install.ps1 | iex", windows=("local:Programs/Ollama",),
                      mac_files=("Ollama.app/Contents/Resources/ollama",))
agent_lookup.PROGRAMS["grok"]["title"] = "Grok Build"

PROGRAMS = {
    "codex": {"title": "Codex"},
    "opencode": {"title": "OpenCode"},
    "grok": {"title": "Grok Build"},
    "cursor": {"title": "Cursor"},
    "antigravity": {"title": "Antigravity"},
    "ollama": {"title": "Ollama"},
}
TABS = tuple(PROGRAMS)
OWN_FOLDER = ("antigravity", "grok")
TITLES = {"claude": "Claude Code", **{kind: p["title"] for kind, p in PROGRAMS.items()}}
OPENCODE_VAR = "OPENCODE_CONFIG"
OLLAMA_WAIT = 15.0
OLLAMA_ADDRESS = "http://127.0.0.1:11434/v1"
MCP_URL_VAR = "FSC_MCP_URL"
SERVER = claude_code.TAB_SERVER
CONTRACT = "2.3.1"
_cache: dict = {"at": 0.0, "value": None}


def mcp_url() -> str:
    return config.engine_url() + "/mcp"


def tab_folder(kind: str) -> Path:
    folder = config.data_dir() / "agent-tabs" / kind
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def _mcp_file(folder: Path, kind: str = "antigravity") -> Path:
    return folder / ".mcp.json" if kind == "grok" else folder / ".agents" / "mcp_config.json"


def _tab_entry(kind: str, token: str) -> dict:
    if kind == "grok":
        return {"type": "http", "url": mcp_url(), "headers": {agents.INAPP_HEADER: token}}
    return {"serverUrl": mcp_url(), "headers": {agents.INAPP_HEADER: token}}


def _servers(path: Path) -> dict:
    data = json.loads(path.read_text(encoding="utf-8") or "{}") if path.exists() else {}
    if not isinstance(data, dict) or not isinstance(data.get("mcpServers", {}), dict):
        raise OSError(f"{path} is not an MCP servers file formsculpt can read, so it was left alone")
    return data


def _replace(path: Path, data: dict) -> None:
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    part = path.with_name(path.name + f".part-{os.getpid()}")
    with os.fdopen(os.open(part, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as fh:
        fh.write(json.dumps(data, indent=2) + "\n")
    os.replace(part, path)


def write_tab_entry(folder: Path, token: str, kind: str = "antigravity") -> None:
    path = _mcp_file(folder, kind)
    data = _servers(path)
    data.setdefault("mcpServers", {})[SERVER] = _tab_entry(kind, token)
    _replace(path, data)


def remove_tab_entry(folder: Path, token: str, kind: str = "antigravity") -> None:
    path = _mcp_file(folder, kind)
    try:
        data = _servers(path)
        entry = data.get("mcpServers", {}).get(SERVER)
        if not isinstance(entry, dict) or (entry.get("headers") or {}).get(agents.INAPP_HEADER) != token:
            return
        del data["mcpServers"][SERVER]
        _replace(path, data)
    except (OSError, ValueError):
        return


def _one(kind: str, fresh: bool) -> dict:
    found = claude_code.located(kind, fresh)
    install = agent_lookup.install(kind)
    return agent_lookup.answer(found, install) | {"signedIn": None, "install": "" if found.state == "runs" else install, "label": PROGRAMS[kind]["title"]}


def report(fresh: bool = False) -> dict:
    if fresh or _cache["value"] is None or time.time() - _cache["at"] >= 60:
        _cache.update(at=time.time(), value=_ollama_note({kind: _one(kind, fresh) for kind in TABS}))
    return {"claude": claude_code.info(fresh=fresh) | {"label": "Claude Code"}, **_cache["value"], "contract": CONTRACT}


def ollama_address() -> str:
    return (providers.find(providers.load(), "ollama") or {}).get("base_url") or OLLAMA_ADDRESS


def _ollama_note(out: dict) -> dict:
    row = out.get("ollama")
    if row and not row.get("installed") and providers.answers(ollama_address()):
        row["note"] = f"An Ollama server answers at {ollama_address()}. Choose Ollama in Preferences, Providers to use its models in the Assistant."
    return out


def opencode_config(token_var: str) -> Path:
    made = tab_folder("opencode") / f"opencode-{secrets.token_hex(6)}.json"
    entry = {"type": "remote", "url": mcp_url(), "enabled": True, "headers": {agents.INAPP_HEADER: "{env:" + token_var + "}"}}
    _replace(made, {"$schema": "https://opencode.ai/config.json", "mcp": {SERVER: entry}})
    return made


def ollama_model(path: str) -> str | None:
    chosen = (providers.find(providers.load(), "ollama") or {}).get("model")
    if chosen:
        return chosen
    try:
        out = agent_lookup.run([path, "list"], claude_code.child_env(path), OLLAMA_WAIT)
    except (OSError, subprocess.SubprocessError):
        return None
    rows = [line.split()[0] for line in (out.stdout or "").splitlines()[1:] if line.strip()]
    return rows[0] if rows else None


def open_ollama(path: str, cols: int, rows: int) -> dict:
    model = ollama_model(path)
    try:
        argv = agent_lookup.start_argv([path, "run", model] if model else [path, "list"])
        session = terminal.open_session(str(claude_code.workdir()), cols, rows, PROGRAMS["ollama"]["title"], argv, claude_code.child_env(path), "ollama")
    except (OSError, agent_lookup.CommandLineRefused) as exc:
        raise CommandError(f"Ollama could not start: {exc}", 500) from None
    return session.describe()


def codex_args() -> list[str]:
    return ["-c", f"mcp_servers.{SERVER}.url='{mcp_url()}'",
            "-c", f"mcp_servers.{SERVER}.env_http_headers={{'{agents.INAPP_HEADER}'='{agents.INAPP_VAR}'}}"]


def cursor_config(folder: str) -> None:
    path = Path(folder) / ".cursor" / "mcp.json"
    entry = {"url": "${env:" + MCP_URL_VAR + "}", "headers": {agents.INAPP_HEADER: "${env:" + agents.INAPP_VAR + "}"}}
    try:
        current = json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}
    except (OSError, ValueError):
        return
    servers = current.get("mcpServers", {}) if isinstance(current, dict) else None
    if not isinstance(servers, dict) or servers.get(SERVER) == entry:
        return
    try:
        _replace(path, {**current, "mcpServers": {**servers, SERVER: entry}})
    except OSError:
        return


def open_terminal(kind: str, cols: int, rows: int) -> dict:
    if kind not in TABS:
        raise CommandError(f"No agent program called {kind}; the kinds are {', '.join(TABS)}", 400)
    if config.is_android():
        raise CommandError(config.not_on_android(f"{PROGRAMS[kind]['title']} in the dock"), 424)
    found = claude_code.usable(kind)
    if found.state != "runs" or not found.path:
        raise CommandError(claude_code.said(found), 424)
    _cache["value"] = None
    if kind == "ollama":
        return open_ollama(found.path, cols, rows)
    try:
        argv = agent_lookup.start_argv([found.path] + (codex_args() if kind == "codex" else []))
    except agent_lookup.CommandLineRefused as exc:
        raise CommandError(f"{PROGRAMS[kind]['title']} could not start: {exc}", 400) from None
    own = tab_folder(kind) if kind in OWN_FOLDER else None
    folder = str(own) if own else str(claude_code.workdir())
    if kind == "cursor":
        cursor_config(folder)
    token = agents.issue()
    env = claude_code.terminal_env(token, found.path, {MCP_URL_VAR: mcp_url()})
    made: Path | None = None
    try:
        if own:
            write_tab_entry(own, token, kind)
        if kind == "opencode":
            made = opencode_config(agents.INAPP_VAR)
            env[OPENCODE_VAR] = str(made)
        session = terminal.open_session(folder, cols, rows, PROGRAMS[kind]["title"], argv, env, kind)
    except OSError as exc:
        agents.revoke(token)
        if own:
            remove_tab_entry(own, token, kind)
        if made is not None:
            made.unlink(missing_ok=True)
        raise CommandError(f"{PROGRAMS[kind]['title']} could not start: {exc}", 500) from None
    session.on_close.append(lambda: agents.revoke(token))
    if own:
        session.on_close.append(lambda: remove_tab_entry(own, token, kind))
    if made is not None:
        session.on_close.append(lambda: made.unlink(missing_ok=True))
    return session.describe()


def _forget_when_done(session: terminal.Session) -> None:
    def wait() -> None:
        while session.alive and session.id in terminal.SESSIONS:
            time.sleep(1.0)
        agent_lookup.forget()
        _cache["value"] = None
        claude_code._cache["value"] = None
    threading.Thread(target=wait, name=f"install-{session.id}", daemon=True).start()


def install_tab(kind: str, cols: int, rows: int) -> dict:
    if kind not in TITLES:
        raise CommandError(f"No agent program called {kind}; the kinds are {', '.join(TITLES)}", 400)
    env = terminal.base_env()
    argv = agent_lookup.install_argv(kind, env)
    if not argv:
        raise CommandError(f"formsculpt has no install command for {TITLES[kind]} on this computer", 400)
    title = f"Install {TITLES[kind]}"
    running = next((s for s in terminal.SESSIONS.values() if s.kind == "shell" and s.alive and s.title == title), None)
    if running is not None:
        return running.describe()
    line = agent_lookup.install(kind)
    try:
        session = terminal.open_session(str(Path.home()), cols, rows, title, argv, env, "shell", f"$ {line}\r\n")
    except OSError as exc:
        raise CommandError(f"{title} could not start: {exc}", 500) from None
    _forget_when_done(session)
    return session.describe() | {"install": line}
