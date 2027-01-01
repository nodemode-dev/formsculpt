"""The service a worker runs: MCP and the engine's file routes behind the agent key. No window, files of a window,
terminals, providers, library or autosave."""

import asyncio
import json
import logging
import re
import threading
import time
from contextlib import asynccontextmanager
from typing import Callable

from fastapi import FastAPI

from app.core import agent_key, config, quiet_log, window_key
from app.core.local_guard import LocalGuard
from app.routers import engine, mcp, system
from app.services import events, packs

OPEN = (("GET", "/api/health"), ("GET", "/api/version"))
ROUTES = tuple((method, re.compile(path)) for method, path in (
    ("POST", r"/mcp"),
    ("GET", r"/api/mcp/status"),
    ("GET", r"/api/capabilities"),
    ("GET", r"/api/engine/catalogue"),
    ("GET", r"/api/engine/mesh/\d+"),
    ("GET", r"/api/engine/maps/\d+"),
    ("GET", r"/api/engine/(export|project|view)"),
    ("POST", r"/api/engine/import"),
    ("POST", r"/api/worker/stop"),
))
NO_KEY = "This FormSculpt worker answers only the program that started it. Send the key from mcp-agent.key in its data folder as a bearer token."
NO_ROUTE = "This is a FormSculpt worker and it has no window. It answers /mcp, /api/engine/import, export, project, view, mesh, maps and catalogue, and /api/worker/stop."


class Use:
    """How many calls are running and when the last one ended."""

    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._running = 0
        self._ended = time.monotonic()

    def __enter__(self) -> None:
        with self._lock:
            self._running += 1

    def __exit__(self, *_) -> None:
        with self._lock:
            self._running -= 1
            self._ended = time.monotonic()

    def busy(self) -> bool:
        return self._running > 0

    def idle(self) -> float:
        with self._lock:
            return 0.0 if self._running else time.monotonic() - self._ended


class KeyGuard:
    def __init__(self, app, use: Use) -> None:
        self.app = app
        self.use = use

    async def __call__(self, scope, receive, send) -> None:
        if scope["type"] == "websocket":
            await send({"type": "websocket.close", "code": 4403})
            return
        if scope["type"] != "http":
            await self.app(scope, receive, send)
            return
        method, path = str(scope.get("method", "")), str(scope.get("path", ""))
        if (method, path) in OPEN:
            await self.app(scope, receive, send)
            return
        headers = {k.decode("latin-1").lower(): v.decode("latin-1") for k, v in scope.get("headers", [])}
        if not agent_key.valid(window_key.bearer(headers)):
            await refuse(send, 403, NO_KEY)
            return
        if not any(method == kind and route.fullmatch(path) for kind, route in ROUTES):
            await refuse(send, 404, NO_ROUTE)
            return
        with self.use:
            await self.app({**scope, window_key.CALLER: "agent"}, receive, send)


async def refuse(send, status: int, text: str) -> None:
    body = json.dumps({"detail": text}).encode("utf-8")
    await send({"type": "http.response.start", "status": status, "headers": [(b"content-type", b"application/json"), (b"content-length", str(len(body)).encode())]})
    await send({"type": "http.response.body", "body": body})


def build(use: Use, stop: Callable[[str], None]) -> FastAPI:
    @asynccontextmanager
    async def lifespan(_: FastAPI):
        quiet_log.install()
        events.bind(asyncio.get_running_loop())
        agent_key.issue(config.data_dir())
        try:
            packs.drop_withdrawn(config.data_dir() / "packs")
        except OSError as error:
            logging.getLogger("uvicorn.error").warning("a withdrawn data pack could not be deleted: %s", error)
        yield
        agent_key.withdraw()

    app = FastAPI(title=f"{config.APP_NAME} worker", version=config.VERSION, lifespan=lifespan)
    app.add_middleware(KeyGuard, use=use)
    app.add_middleware(LocalGuard, origins=[])

    @app.get("/api/health")
    def health() -> dict:
        return {"ok": True, "app": config.APP_NAME, "version": config.VERSION, "worker": True, "busy": use.busy()}

    @app.post("/api/worker/stop")
    async def stop_now() -> dict:
        stop("it was asked to stop")
        return {"ok": True, "stopping": True}

    app.include_router(system.router, prefix="/api")
    app.include_router(engine.router, prefix="/api/engine")
    app.include_router(mcp.router)
    return app
