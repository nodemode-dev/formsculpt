import asyncio
import base64
import hashlib
import hmac
import json
import os
import re
import secrets
import stat
import sys
import time
from pathlib import Path
from urllib.parse import parse_qs, parse_qsl, unquote, urlencode

from fastapi import APIRouter, HTTPException, Request, WebSocket

HEADER = "x-formsculpt-window-key"
STDOUT_ENV = "FSC_WINDOW_KEY_STDOUT"
CLAIM_ENV = "FSC_WINDOW_CLAIM_CODE"
CLAIM_PRINT_ENV = "FSC_WINDOW_CLAIM_PRINT"
URL_ENV = "FSC_WINDOW_URL"
LINE = "formsculpt-window-key: "
CLAIM_LINE = "formsculpt window: open "
REFUSED = "Only the formsculpt window can do this"
AGENT_REFUSED = ("formsculpt's MCP server needs its agent key. Connect through formsculpt's stdio bridge (./formsculpt mcp), "
                 "or run ./formsculpt agents install to set up Claude Code, Codex, Cursor, Antigravity and Grok Build.")
CLAIM_CLOSED = ("This engine hands its window key only to the window it opened. Open formsculpt (the app, or the address "
                "./formsculpt printed in its terminal).")
NO_ORIGIN = "A change from the window carries its Origin; this request had none"
READS = ("GET", "HEAD")
OPEN = ("/api/window/key", "/api/health", "/api/version", "/api/capabilities")
AGENT_PATHS = ("/mcp",)
AGENT_READS = ("/api/mcp/status",)
TICKET_READS = (
    re.compile(r"/api/events"),
    re.compile(r"/api/chat/image/[^/]+"),
    re.compile(r"/api/sculpts/[^/]+/thumb"),
    re.compile(r"/api/sculpt-templates/[^/]+/thumb"),
    re.compile(r"/api/lightbox/projects/[^/]+/preview"),
)
SOCKET_WAIT = 5.0
TICKET_LIFE = 60
TICKET_PARAM = "ticket"
SESSION_FILE = "window-session.json"
CALLER = "fsc_caller"


def _digest(value: str) -> bytes:
    return hashlib.sha256(value.encode("utf-8")).digest()


KEY = secrets.token_urlsafe(32)
_given = os.environ.pop(CLAIM_ENV, "").strip()
_CLAIM_TEXT: list[str] = [] if _given else [secrets.token_urlsafe(18)]
_CLAIM_DIGEST = _digest(_given or _CLAIM_TEXT[0])
_CLAIM_GIVEN = bool(_given)
del _given
_TICKET_SECRET = secrets.token_bytes(32)
STATE = {"claimed": False, "secondClaim": False}
_DIGESTS: dict[str, bytes] = {"key": _digest(KEY)}
_SESSION: dict[str, Path | None] = {"path": None}

router = APIRouter(prefix="/api/window", tags=["window"])


def stdout_mode() -> bool:
    return os.environ.get(STDOUT_ENV) == "1"


def _same(given, digest: bytes) -> bool:
    return isinstance(given, str) and bool(given) and hmac.compare_digest(_digest(given), digest)


def valid(value) -> bool:
    return _same(value, _DIGESTS["key"])


def _session_mac(key_digest: bytes) -> bytes:
    """The session record's seal, keyed by the launcher's claim code (held only as a digest in memory, never on disk)."""
    return hmac.new(_CLAIM_DIGEST, b"formsculpt window session\n" + key_digest, hashlib.sha256).digest()


def _private_record(target: Path) -> bytes | None:
    """The record's bytes, only from a regular file of this user's with mode 0600, opened without following a link."""
    try:
        fd = os.open(target, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    except OSError:
        return None
    try:
        st = os.fstat(fd)
        owner = getattr(os, "getuid", lambda: st.st_uid)()
        if not stat.S_ISREG(st.st_mode) or st.st_uid != owner or stat.S_IMODE(st.st_mode) != 0o600 or st.st_size > 4096:
            return None
        return os.read(fd, 4096)
    finally:
        os.close(fd)


def _save() -> None:
    target = _SESSION["path"]
    if target is None or not STATE["claimed"]:
        return
    record = {"key": _DIGESTS["key"].hex(), "mac": _session_mac(_DIGESTS["key"]).hex()}
    temp = target.with_name(f".{SESSION_FILE}.{secrets.token_hex(6)}")
    try:
        fd = os.open(temp, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            json.dump(record, handle)
        os.replace(temp, target)
    except OSError:
        temp.unlink(missing_ok=True)


def restore(data: Path) -> bool:
    """After a reload the launcher's code is the same: take the claimed key's digest back, so the claim stays closed."""
    if not _CLAIM_GIVEN or stdout_mode():
        return False
    target = Path(data) / SESSION_FILE
    _SESSION["path"] = target
    raw = _private_record(target)
    if raw is None:
        return False
    try:
        record = json.loads(raw)
        key_digest = bytes.fromhex(record["key"])
        sealed = hmac.compare_digest(bytes.fromhex(record["mac"]), _session_mac(key_digest))
    except (ValueError, KeyError, TypeError, AttributeError):
        sealed = False
    if not sealed or len(key_digest) != 32:
        target.unlink(missing_ok=True)
        return False
    _DIGESTS["key"] = key_digest
    STATE["claimed"] = True
    return True


def claim_printable() -> bool:
    if stdout_mode():
        return False
    if os.environ.get(CLAIM_PRINT_ENV) == "1":
        return True
    try:
        return sys.stderr is not None and sys.stderr.isatty()
    except (AttributeError, ValueError):
        return False


def claim_line(base: str, code: str) -> str:
    return f"{CLAIM_LINE}{base.rstrip('/')}/#claim={code}"


def _is_claim_code(code) -> bool:
    return isinstance(code, str) and bool(code) and hmac.compare_digest(_digest(code), _CLAIM_DIGEST)


def announce(base: str | None = None) -> None:
    """Desktop: the key on stdout. Otherwise the engine's own claim code, once, when nobody launched it with one."""
    if stdout_mode():
        if sys.stdout is not None:
            print(LINE + KEY, flush=True)
        return
    if base and _CLAIM_TEXT and claim_printable():
        print(claim_line(base, _CLAIM_TEXT.pop()), file=sys.stderr, flush=True)


def claim(code=None) -> str | None:
    if not _is_claim_code(code):
        return None
    if STATE["claimed"]:
        STATE["secondClaim"] = True
        return None
    STATE["claimed"] = True
    _save()
    return KEY


def signed_query(raw: str) -> str:
    """The query a ticket covers: every pair but the ticket itself, sorted."""
    pairs = [(k, v) for k, v in parse_qsl(raw, keep_blank_values=True) if k != TICKET_PARAM]
    return urlencode(sorted(pairs))


def _sign(path: str, query: str, expires: int) -> bytes:
    mac = hmac.new(_TICKET_SECRET, f"{path}\n{query}\n{expires}".encode("utf-8"), hashlib.sha256).digest()
    return base64.urlsafe_b64encode(mac).rstrip(b"=")


def ticketable(path: str) -> bool:
    return any(rule.fullmatch(path) for rule in TICKET_READS)


def ticket(path: str, query: str = "") -> str:
    expires = int(time.time()) + TICKET_LIFE
    return f"{expires}.{_sign(path, signed_query(query), expires).decode('ascii')}"


def ticket_valid(path: str, value, query: str = "") -> bool:
    if not isinstance(value, str) or not ticketable(path):
        return False
    stamp, _, sig = value.partition(".")
    if not (stamp.isascii() and stamp.isdigit()) or not sig:
        return False
    expires = int(stamp)
    if expires < time.time() or expires > time.time() + TICKET_LIFE + 1:
        return False
    return hmac.compare_digest(sig.encode("utf-8"), _sign(path, signed_query(query), expires))


def _query(scope) -> str:
    return scope.get("query_string", b"").decode("latin-1")


def ticket_of(scope) -> str:
    return (parse_qs(_query(scope)).get(TICKET_PARAM) or [""])[0]


async def socket_admitted(ws: WebSocket) -> bool:
    try:
        first = json.loads(await asyncio.wait_for(ws.receive_text(), timeout=SOCKET_WAIT))
    except Exception:
        return False
    return isinstance(first, dict) and first.get("type") == "key" and valid(first.get("key"))


def require(request: Request) -> None:
    if not valid(request.headers.get(HEADER)):
        raise HTTPException(403, REFUSED)


@router.post("/key")
async def claim_key(request: Request) -> dict:
    if stdout_mode():
        raise HTTPException(404, "Not Found")
    try:
        body = json.loads(await request.body() or b"{}")
    except ValueError:
        body = {}
    code = body.get("code") if isinstance(body, dict) else None
    if not STATE["claimed"] and not claim_printable():
        raise HTTPException(404, CLAIM_CLOSED)
    key = claim(code)
    if key is not None:
        return {"key": key}
    if STATE["secondClaim"] and _is_claim_code(code):
        raise HTTPException(409, "The window key was already given to a window of this engine.")
    raise HTTPException(403, CLAIM_CLOSED)


@router.get("/key")
def key_state() -> dict:
    return {"claimed": STATE["claimed"], "secondClaim": STATE["secondClaim"], "packaged": stdout_mode()}


@router.post("/ticket")
async def element_ticket(request: Request) -> dict:
    require(request)
    try:
        body = json.loads(await request.body() or b"{}")
    except ValueError:
        body = {}
    raw = body.get("path") if isinstance(body, dict) else None
    address, _, query = raw.partition("?") if isinstance(raw, str) else ("", "", "")
    path = unquote(address)
    if not ticketable(path):
        raise HTTPException(400, "A ticket opens a picture or the event stream only")
    return {"ticket": ticket(path, query)}


def normalised(path: str) -> str | None:
    """The path the guard judges: empty segments and a trailing slash dropped; None for a dot segment."""
    parts = [p for p in path.split("/") if p]
    if any(p in (".", "..") for p in parts):
        return None
    return "/" + "/".join(parts)


def _guarded(path: str | None) -> bool:
    return path is None or path == "/api" or path.startswith("/api/") or path == "/mcp" or path.startswith("/mcp/")


def _headers(scope) -> dict[str, str]:
    return {k.decode("latin-1").lower(): v.decode("latin-1") for k, v in scope.get("headers", [])}


def bearer(headers: dict[str, str]) -> str | None:
    scheme, _, value = headers.get("authorization", "").partition(" ")
    return value.strip() if scheme.lower() == "bearer" and value.strip() else None


def caller(scope) -> str | None:
    from app.core import agent_key
    from app.services import agents

    headers = _headers(scope)
    path = str(scope.get("path", ""))
    method = str(scope.get("method", ""))
    if valid(headers.get(HEADER)):
        if method not in READS and not headers.get("origin"):
            return None
        return "window"
    if path in AGENT_PATHS:
        if agent_key.valid(bearer(headers)):
            return "agent"
        if agents.is_tab_token(headers.get(agents.INAPP_HEADER)):
            return "tab"
        return None
    if method in READS and path in AGENT_READS and agent_key.valid(bearer(headers)):
        return "agent"
    if method in READS and ticket_valid(path, ticket_of(scope), _query(scope)):
        return "window"
    return None


class WindowKeyGuard:
    def __init__(self, app) -> None:
        self.app = app

    async def __call__(self, scope, receive, send) -> None:
        if scope["type"] != "http":
            await self.app(scope, receive, send)
            return
        path = str(scope.get("path", ""))
        method = str(scope.get("method", ""))
        if method == "OPTIONS" or path in OPEN or not _guarded(normalised(path)):
            await self.app(scope, receive, send)
            return
        who = caller(scope) if normalised(path) == path or path in AGENT_PATHS else None
        if who is not None:
            await self.app({**scope, CALLER: who}, receive, send)
            return
        headers = _headers(scope)
        detail = AGENT_REFUSED if path in AGENT_PATHS and not valid(headers.get(HEADER)) else NO_ORIGIN if valid(headers.get(HEADER)) else REFUSED
        body = json.dumps({"detail": detail}).encode("utf-8")
        await send({"type": "http.response.start", "status": 403, "headers": [(b"content-type", b"application/json"), (b"content-length", str(len(body)).encode())]})
        await send({"type": "http.response.body", "body": body})
