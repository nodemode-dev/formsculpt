import asyncio
import logging
import mimetypes
import os
from contextlib import asynccontextmanager

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from fastapi.staticfiles import StaticFiles

from app.core import config, quiet_log
from app.core.isolation import CrossOriginIsolation
from app.core.local_guard import LocalGuard
from app.core import agent_key, window_key
from app.core.window_key import WindowKeyGuard
from app.routers import android, commands, engine, events, gof, library, lightbox, mcp, nodemode, patina, plugins, providers, system, terminal_socket
from app.services import autosave, claude_code, cmd_chat, cmd_terminal, keys, packs, terminal
from app.services import events as bus

mimetypes.add_type("text/javascript", ".js")
mimetypes.add_type("text/javascript", ".mjs")
mimetypes.add_type("text/css", ".css")

WINDOW_COMMANDS = (cmd_terminal, claude_code, cmd_chat)


@asynccontextmanager
async def lifespan(_: FastAPI):
    # Installed at startup, after uvicorn has set up its loggers (a filter added at import can be replaced).
    quiet_log.install()
    if not config.is_android():
        keys.start()
    loop = asyncio.get_running_loop()
    bus.bind(loop)
    terminal.start(loop)
    agent_key.issue(config.data_dir())
    window_key.restore(config.data_dir())
    if not window_key.stdout_mode():
        window_key.announce(os.environ.get(window_key.URL_ENV) or config.engine_url())
    try:
        packs.drop_withdrawn()
    except OSError as error:
        logging.getLogger("uvicorn.error").warning("a withdrawn data pack could not be deleted: %s", error)
    task = asyncio.create_task(autosave.loop())
    yield
    agent_key.withdraw()
    task.cancel()
    cmd_chat.cancel()
    terminal.close_all()


app = FastAPI(title=config.APP_NAME, version=config.VERSION, lifespan=lifespan)
app.add_middleware(WindowKeyGuard)
app.add_middleware(CORSMiddleware, allow_origins=config.cors_origins(), allow_methods=["*"], allow_headers=["*"])
app.add_middleware(CrossOriginIsolation)
app.add_middleware(LocalGuard, origins=config.window_origins())
app.include_router(window_key.router)
app.include_router(system.router, prefix="/api")
app.include_router(engine.router, prefix="/api/engine")
app.include_router(nodemode.router)
app.include_router(mcp.router)
app.include_router(plugins.router, prefix="/api")
app.include_router(commands.router, prefix="/api")
app.include_router(events.router, prefix="/api")
app.include_router(lightbox.router, prefix="/api")
app.include_router(library.router, prefix="/api")
app.include_router(gof.router, prefix="/api")
app.include_router(providers.router, prefix="/api")
app.include_router(patina.router)
app.include_router(android.router, prefix="/api")
app.include_router(terminal_socket.router)

dist = config.dist_dir()
if dist is not None:
    app.mount("/", StaticFiles(directory=dist, html=True), name="frontend")
