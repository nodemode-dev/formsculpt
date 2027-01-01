import json
import logging
import urllib.parse

from fastapi import APIRouter, HTTPException, Request, Response
from pydantic import BaseModel
from starlette.concurrency import run_in_threadpool

from app import __version__
from app.core import window_key
from app.services import agent_calls, agent_paths, agents, engine, events, worker

router = APIRouter()
log = logging.getLogger(__name__)
CLIENT_HEADER = "x-formsculpt-client"
VERSIONS = ["2026-07-28", "2025-11-25"]
CACHE_HINTS = {"ttlMs": 300_000, "cacheScope": "public"}
INSTRUCTIONS = (
    "formsculpt is a 3D sculpting app running on this computer; these tools change the scene its engine holds, which the "
    "formsculpt window shows live when it is open and which works without it. Start with get_scene for object ids, sizes and "
    "bounds. Coordinates are object space; a default sphere has radius 1, so brush radii around 0.05 to 0.3 suit it. Every change "
    "is one undoable step (undo). For the order of work, get the sculpt_strategy prompt. A change asks the person in the "
    "formsculpt window, per call and per tool; with no window open it is refused. Paths must be full paths, given exactly; "
    "files are read and written freely only in formsculpt's Agent folder (Agent in formsculpt's data folder) and folders the "
    "person granted, anything else is asked about every time, and an existing file is never replaced."
)
STRATEGY = """How to sculpt in formsculpt with these tools.

1. Look first. get_scene lists every object with its id, vertex and triangle counts and bounds; read the bounds before choosing a brush radius (about a tenth of the object's size is a good start).
2. Start from a primitive. add_primitive with kind sphere (detail 6 or 7 for sculpting, 81,920 or 327,680 triangles), cube, cylinder, cone, torus or plane, and size for its radius or edge.
3. Block out big forms with grab (two points: where to grab and where to move it), inflate and draw with a large radius and moderate strength.
4. Refine with clay and flatten for planes, crease for folds and lines, pinch to sharpen edges, smooth to relax noise. Build a stroke from points spaced about radius * 0.15 apart along the surface; points can carry a fourth number, pressure 0 to 1.
5. Protect areas with the mask: sculpt_stroke with brush mask paints it, mask_invert flips it, mask_blur softens its edge, mask_clear removes it. Masked vertices do not move under other brushes.
6. Use symmetry for anything bilateral: symmetry {x: true} mirrors across the x = 0 plane; radial repeats around the y axis.
7. Check your work with get_scene (bounds) after each step, and undo a step that went wrong rather than trying to repair it with more strokes.
"""
PROMPTS = [{"name": "sculpt_strategy", "title": "How to sculpt in formsculpt", "description": "The order of work for formsculpt's tools: looking, primitives, blocking out, refining, masking, symmetry and checking.", "arguments": []}]


def _local_origin(origin: str | None) -> bool:
    if not origin:
        return True
    host = urllib.parse.urlparse(origin).hostname or ""
    return host in ("localhost", "127.0.0.1", "::1", "tauri.localhost") or origin.startswith("tauri://")


def _ok(req_id, result: dict, modern: bool, cacheable: bool = False) -> dict:
    extra = {"resultType": "complete", **(CACHE_HINTS if cacheable else {})} if modern else {}
    return {"jsonrpc": "2.0", "id": req_id, "result": {**result, **extra}}


def _err(req_id, code: int, message: str) -> dict:
    return {"jsonrpc": "2.0", "id": req_id, "error": {"code": code, "message": message}}


HINTS = ("readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint")
JSON_TYPES = {"string": (str,), "number": (int, float), "integer": (int,), "boolean": (bool,), "array": (list,), "object": (dict,), "null": (type(None),)}


def tool(c: dict) -> dict:
    """One listed tool, refused at load when a hint is missing or not a boolean, a read-only tool is destructive, or the
    title is empty or only the name."""
    hints = c.get("annotations") or {}
    if any(not isinstance(hints.get(h), bool) for h in HINTS):
        raise ValueError(f"{c.get('name')} does not declare all four hints as booleans")
    if hints["readOnlyHint"] and hints["destructiveHint"]:
        raise ValueError(f"{c.get('name')} is read-only and destructive")
    title = str(c.get("label") or "").strip()
    if not title or title == c.get("name"):
        raise ValueError(f"{c.get('name')} has no title of its own")
    schema = c.get("inputSchema") or {}
    if schema.get("additionalProperties") is not False:
        raise ValueError(f"{c.get('name')} accepts unknown arguments")
    return {"name": c["name"], "title": title, "description": c["description"], "inputSchema": schema, "annotations": {"title": title, **{h: hints[h] for h in HINTS}}}


def _listed(c: dict) -> dict | None:
    try:
        return tool(c)
    except ValueError as err:
        log.error("MCP leaves out a tool that breaks the tool contract: %s", err)
        return None


def tools() -> list[dict]:
    return [t for t in (_listed(c) for c in (engine.declared() or engine.catalogue())["commands"]) if t is not None and not worker.hidden(t["name"])]


def _type_ok(value, spec: dict) -> bool:
    kinds = spec.get("type")
    if kinds is None:
        return True
    for kind in kinds if isinstance(kinds, list) else [kinds]:
        if kind in ("number", "integer") and isinstance(value, bool):
            continue
        if kind == "integer" and isinstance(value, float) and value.is_integer():
            return True
        if isinstance(value, JSON_TYPES.get(kind, ())):
            return True
        if isinstance(value, str) and kind in ("number", "integer", "boolean"):
            text = value.strip()
            if kind == "boolean" and text in ("true", "false"):
                return True
            try:
                number = float(text)
            except ValueError:
                continue
            if kind == "number" or number.is_integer():
                return True
    return False


def bad_args(spec: dict, args: dict) -> str | None:
    """Why the arguments do not fit the tool, naming what it takes, or None."""
    schema = spec["inputSchema"]
    props = schema.get("properties") or {}
    takes = ", ".join(sorted(props)) or "no arguments"
    unknown = sorted(k for k in args if k not in props)
    if unknown:
        return f"{spec['name']} does not take {', '.join(unknown)}. It takes: {takes}."
    missing = [k for k in schema.get("required") or [] if k not in args]
    if missing:
        return f"{spec['name']} needs {', '.join(missing)}. It takes: {takes}."
    for key, value in args.items():
        rule = props[key]
        if not _type_ok(value, rule):
            return f"{spec['name']}: {key} must be {rule.get('type')}. It takes: {takes}."
        if "enum" in rule and value not in rule["enum"]:
            return f"{spec['name']}: {key} must be one of {', '.join(map(str, rule['enum']))}."
    return None


def _text(payload: dict, error: bool = False) -> dict:
    out = {"content": [{"type": "text", "text": json.dumps(payload)}], "structuredContent": payload}
    if error:
        out["isError"] = True
    return out


def _refusal(text: str) -> dict:
    return {"content": [{"type": "text", "text": text}], "structuredContent": {"error": "refused", "message": text}, "isError": True}


async def call_tool(name: str, args: dict, caller: str = "agent", client=None) -> dict:
    windowless = worker.refusal(name, args)
    if windowless:
        return _refusal(windowless)
    spec = next((t for t in tools() if t["name"] == name), None)
    if spec is None:
        return _refusal(f"No tool named {name}.")
    problem = bad_args(spec, args)
    if problem:
        return _refusal(problem)
    if caller == "window":
        reply = await run_in_threadpool(engine.dispatch, name, args)
        return _answer(reply)
    if name in agent_calls.WINDOW_ONLY:
        return _refusal(agent_calls.WINDOW_ONLY[name])
    try:
        q = agent_calls.asked(name, args, agent_paths.granted())
    except agent_paths.PathRefused as err:
        return _refusal(f"{err} Do not retry with the same path.")
    refusal = await agents.permit(name, args, inapp=caller == "tab", client=client, files=q.files, changes=not engine.read_only(name))
    if refusal:
        return _refusal(refusal)
    try:
        p = await run_in_threadpool(agent_calls.plan, name, args, q)
        more = agent_calls.unshown(p, q, agent_paths.granted())
        if more:
            refusal = await agents.permit(name, args, inapp=caller == "tab", client=client, files=more)
            if refusal:
                return _refusal(refusal)
        staged = await run_in_threadpool(agent_calls.stage, name, args, p, engine.dispatch)
    except agent_paths.PathRefused as err:
        return _refusal(str(err))
    try:
        creates = staged.unasked(agent_paths.granted())
        if creates:
            refusal = await agents.permit(name, args, inapp=caller == "tab", client=client, files=creates)
            if refusal:
                return _refusal(f"{refusal} None of its files were written.")
        reply = await run_in_threadpool(agent_calls.finish, staged)
    except agent_paths.PathRefused as err:
        return _refusal(str(err))
    finally:
        agent_paths.drop(staged.staging)
    return _answer(reply)


def _answer(reply: dict) -> dict:
    if reply.get("ok"):
        result = reply["result"]
        if isinstance(result, dict) and "png_base64" in result:
            # A render comes back as an image the agent can look at, with the facts beside it as text.
            facts = {k: v for k, v in result.items() if k != "png_base64"}
            return {"content": [{"type": "image", "data": result["png_base64"], "mimeType": result.get("mime", "image/png")}, {"type": "text", "text": json.dumps(facts)}], "structuredContent": facts}
        return _text(result)
    error = reply.get("error") or {}
    return _text({"error": error.get("code"), "message": error.get("message")}, error=True)


@router.post("/mcp")
async def mcp(request: Request) -> Response:
    if not _local_origin(request.headers.get("origin")):
        return Response(status_code=403, content=json.dumps(_err(None, -32600, "Origin not allowed")), media_type="application/json")
    try:
        msg = json.loads(await request.body())
    except ValueError:
        return Response(content=json.dumps(_err(None, -32700, "Parse error")), media_type="application/json", status_code=400)
    if isinstance(msg, list):
        return Response(content=json.dumps(_err(None, -32600, "Batches are not supported")), media_type="application/json", status_code=400)
    if not isinstance(msg, dict):
        return Response(content=json.dumps(_err(None, -32600, "Invalid request")), media_type="application/json", status_code=400)
    req_id, method, params = msg.get("id"), msg.get("method"), msg.get("params") or {}
    if req_id is None:
        return Response(status_code=202)
    if not isinstance(params, dict):
        return Response(content=json.dumps(_err(req_id, -32602, "params must be an object")), media_type="application/json", status_code=400)
    meta = params.get("_meta") or {}
    version = meta.get("io.modelcontextprotocol/protocolVersion") or request.headers.get("mcp-protocol-version") or "2025-11-25"
    modern = version == "2026-07-28"
    server = {"name": "formsculpt", "version": __version__}
    instructions = worker.INSTRUCTIONS if worker.on() else INSTRUCTIONS
    if not engine.available() and (method == "tools/call" or method == "tools/list" and engine.declared() is None):
        out = _err(req_id, -32000, "The formsculpt engine module is not built; run ./formsculpt engine build in the formsculpt folder.")
    elif version not in VERSIONS and method != "initialize":
        out = _err(req_id, -32602, f"Unsupported protocol version {version}; supported: {', '.join(VERSIONS)}")
    elif method == "server/discover":
        out = _ok(req_id, {"supportedVersions": VERSIONS, "capabilities": {"tools": {}, "prompts": {}}, "_meta": {"io.modelcontextprotocol/serverInfo": server}, "instructions": instructions}, True, cacheable=True)
    elif method == "initialize":
        asked = params.get("protocolVersion")
        out = _ok(req_id, {"protocolVersion": asked if asked in VERSIONS else "2025-11-25", "capabilities": {"tools": {}, "prompts": {}}, "serverInfo": server, "instructions": instructions}, False)
    elif method == "ping":
        out = _ok(req_id, {}, modern)
    elif method == "prompts/list":
        out = _ok(req_id, {"prompts": PROMPTS}, modern, cacheable=True)
    elif method == "prompts/get":
        out = _ok(req_id, {"description": PROMPTS[0]["description"], "messages": [{"role": "user", "content": {"type": "text", "text": STRATEGY}}]}, modern) if params.get("name") == "sculpt_strategy" else _err(req_id, -32602, f"No prompt named {params.get('name')}")
    elif method == "tools/list":
        out = _ok(req_id, {"tools": tools()}, modern, cacheable=True)
    elif method == "tools/call":
        name, args = params.get("name"), params.get("arguments") or {}
        names = {t["name"] for t in tools()}
        caller = request.scope.get(window_key.CALLER) or "agent"
        if caller == "tab":
            events.publish("agent.activity", tool=name)
        if not isinstance(args, dict):
            out = _err(req_id, -32602, "arguments must be an object")
        else:
            out = _ok(req_id, await call_tool(name, args, caller, request.headers.get(CLIENT_HEADER)), modern) if isinstance(name, str) and (name in names or worker.hidden(name)) else _err(req_id, -32602, f"No tool named {name}")
    else:
        out = _err(req_id, -32601, f"Method not found: {method}")
    return Response(content=json.dumps(out), media_type="application/json")


class Consent(BaseModel):
    id: str
    answer: str


@router.get("/api/mcp/status")
def status() -> dict:
    return {"endpoint": "/mcp", "engine": engine.available(), "tools": len(tools()) if engine.available() else 0, **agents.status()}


@router.get("/api/mcp/window")
def window(since: int = -1) -> dict:
    agents.seen()
    return {"epoch": engine.epoch(), "changed": engine.epoch() != since, "consent": agents.pending()}


@router.post("/api/mcp/consent")
def consent(body: Consent) -> dict:
    if not agents.answer(body.id, body.answer):
        raise HTTPException(409, "That question is no longer waiting, or the answer is not one it offers.")
    return agents.status()


@router.post("/api/mcp/reset")
def reset() -> dict:
    agents.reset()
    return agents.status()
