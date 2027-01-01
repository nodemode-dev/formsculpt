import asyncio
import json
import secrets
import time
import unicodedata

from app.services import worker

INAPP_HEADER = "x-formsculpt-inapp"
INAPP_TOKEN = secrets.token_urlsafe(24)
INAPP_VAR = "FSC_INAPP_TOKEN"
TOKENS: set[str] = set()
LIVE_SECONDS = 4.0
DECLINE_SECONDS = 120.0
ASK_SECONDS = 90.0
MAX_WAITING = 4
ASK_ARGS_MAX = 20_000
NAME_MAX = 60
ANSWERS = ("deny", "once", "always")
HIDDEN = {"Cc", "Cf", "Zl", "Zp", "Co", "Cs", "Cn"}
NO_ALWAYS_WORDS = ("run", "execute", "exec", "script", "shell", "terminal", "command", "plugin", "install", "enable",
                   "schedule", "setting", "key", "approve", "overwrite", "eval")

ALWAYS_TOOLS: set[str] = set()
_declined: dict[str, float] = {}
_last_poll = 0.0
_waiting: list[dict] = []
_answers: dict[str, str] = {}
_events: dict[str, asyncio.Event] = {}


def issue() -> str:
    token = secrets.token_urlsafe(32)
    TOKENS.add(token)
    return token


def revoke(token: str | None) -> None:
    TOKENS.discard(token or "")


def is_tab_token(token: str | None) -> bool:
    return isinstance(token, str) and bool(token) and any(secrets.compare_digest(token, t) for t in list(TOKENS))


def is_inapp(token: str | None) -> bool:
    if not isinstance(token, str) or not token:
        return False
    return secrets.compare_digest(token, INAPP_TOKEN) or any(secrets.compare_digest(token, t) for t in list(TOKENS))


def seen() -> None:
    global _last_poll
    _last_poll = time.monotonic()


def window_live() -> bool:
    return time.monotonic() - _last_poll <= LIVE_SECONDS


def pending() -> dict | None:
    """The oldest waiting question, as the window shows it."""
    if not _waiting:
        return None
    q = _waiting[0]
    return {k: q[k] for k in ("id", "tool", "agent", "text", "answers", "asked")}


def status() -> dict:
    return {"window": window_live(), "asking": bool(_waiting), "waiting": len(_waiting), "always": sorted(ALWAYS_TOOLS)}


def answer(question: str, choice: str) -> bool:
    q = next((w for w in _waiting if w["id"] == question), None)
    if q is None or choice not in q["answers"]:
        return False
    _answers[question] = choice
    _waiting.remove(q)
    event = _events.get(question)
    if event is not None:
        event.set()
    return True


def reset() -> None:
    ALWAYS_TOOLS.clear()
    _declined.clear()


def no_always(tool: str) -> bool:
    words = tool.lower().replace("-", "_").replace(".", "_").split("_")
    return any(w in NO_ALWAYS_WORDS or w.rstrip("s") in NO_ALWAYS_WORDS for w in words)


def shown(value) -> str:
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False, default=str)
    return "".join(f"\\u{{{ord(ch):04x}}}" if unicodedata.category(ch) in HIDDEN else ch for ch in text)


def shown_path(path: str) -> str:
    return "".join(f"\\u{{{ord(ch):04x}}}" if unicodedata.category(ch).startswith("M") else ch for ch in shown(path))


def agent_label(name, inapp: bool) -> str:
    if inapp:
        return "formsculpt's agent tab"
    text = unicodedata.normalize("NFKC", str(name or "agent"))[:NAME_MAX]
    return f"Outside agent: {shown(text)}"


PATH_NAMES = ("path", "folder", "color")


def question(tool: str, args: dict, files: list[str]) -> str:
    parts = ", ".join(f"{shown(k)}={shown_path(v) if k in PATH_NAMES and isinstance(v, str) else shown(v)}" for k, v in args.items()) or "no arguments"
    head = f"use {tool.replace('_', ' ')}"
    if files:
        head += " with files outside the folders agents may use: " + ", ".join(shown_path(f) for f in files)
    return f"{head} (tool {tool}: {parts})"


def _decline_key(tool: str, files: list[str]) -> str:
    return f"{tool} outside" if files else tool


async def permit(tool: str, args: dict | None = None, *, inapp: bool = False, client=None, files: list[str] | None = None, changes: bool = True) -> str | None:
    """Asks the person in the window, per call and per tool. files are the final paths outside the granted folders,
    asked about every time with deny and once only. None lets the call run; otherwise the refusal to return."""
    files = list(files or [])
    if not files and not changes:
        return None
    if worker.on():
        return worker.outside(tool, files)
    if time.monotonic() < _declined.get(_decline_key(tool, files), 0.0):
        return f"The person did not allow {tool} in the formsculpt window just now. Do not retry unless they ask you to."
    if not files and (inapp or (tool in ALWAYS_TOOLS and not no_always(tool))):
        return None
    if not window_live():
        if files:
            return f"{tool} would use files outside the folders agents may use, and the formsculpt window is not open to ask the person. Use formsculpt's Agent folder, or ask the person to open formsculpt, then retry."
        return "The formsculpt window is not open, so nobody can approve this change. Ask the person to open formsculpt, then retry."
    if len(_waiting) >= MAX_WAITING:
        return "formsculpt already has questions waiting for the person in its window. Wait for them to be answered, then retry."
    text = question(tool, args or {}, files)
    label = agent_label(client, inapp)
    if len(text) + len(label) > ASK_ARGS_MAX:
        return f"The arguments to {tool} are too long to show the person in full ({len(text):,} characters, at most {ASK_ARGS_MAX:,}). Split the work into smaller calls, then retry."
    qid = secrets.token_urlsafe(12)
    answers = ["deny", "once"] if files or no_always(tool) else list(ANSWERS)
    event = asyncio.Event()
    _events[qid] = event
    _waiting.append({"id": qid, "tool": tool, "agent": label, "text": text, "answers": answers, "asked": time.time()})
    try:
        await asyncio.wait_for(event.wait(), ASK_SECONDS)
    except asyncio.TimeoutError:
        return "Nobody answered the question in the formsculpt window. Ask the person to answer it there, then retry."
    finally:
        _events.pop(qid, None)
        _waiting[:] = [w for w in _waiting if w["id"] != qid]
    choice = _answers.pop(qid, "deny")
    if choice == "always" and not files and not no_always(tool):
        ALWAYS_TOOLS.add(tool)
    if choice in ("once", "always"):
        return None
    _declined[_decline_key(tool, files)] = time.monotonic() + DECLINE_SECONDS
    return f"The person declined {tool} in the formsculpt window. Do not retry unless they ask you to."
