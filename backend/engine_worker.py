"""`worker`: the engine with no window, for another program on this computer to start, use and stop. It has its own data
folder, port, lock and key, so it runs beside an open FormSculpt and never touches it."""

from __future__ import annotations

import argparse
import contextlib
import json
import logging
import os
import signal
import socket
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import Callable

WORD = "worker"
IDLE = 900
GRACE = 5
LOOK = 0.5
INFO_NAME = "worker.json"
DATA_ENV = "FSC_DATA_DIR"
OWN_ENV = "FSC_"
APP_FILES = ("window-session.json", "preferences.json", "LightBox")


class CannotStart(RuntimeError):
    pass


class _Words(argparse.ArgumentParser):
    def error(self, message: str):
        raise CannotStart(f"{message[:1].upper()}{message[1:]}. See --help.")


def words() -> argparse.ArgumentParser:
    parser = _Words(prog="formsculpt worker", allow_abbrev=False, description="Runs FormSculpt's engine with no window, for another program on this computer. Prints one line of JSON when it is ready.")
    parser.add_argument("--data", required=True, metavar="FOLDER", help="the worker's own data folder (made when missing); never FormSculpt's own")
    parser.add_argument("--allow", action="append", default=[], metavar="FOLDER", help="a folder whose files it may read and write, beside its own Agent folder; may be given again")
    parser.add_argument("--parent", type=int, metavar="PID", help="stop when this process is gone (default: the program that started the worker; 0 to keep running)")
    parser.add_argument("--idle", type=float, default=IDLE, metavar="SECONDS", help=f"stop after this long with no call (default {IDLE}; 0 for never)")
    parser.add_argument("--port", type=int, default=0, metavar="N", help="the port on 127.0.0.1 (default: any free one)")
    parser.add_argument("--packs", metavar="FOLDER", help="read character data packs from this folder instead of the worker's own; never changed")
    return parser


def _folder(given: str, word: str) -> Path:
    path = Path(given).expanduser()
    if not path.is_absolute():
        raise CannotStart(f"{word} needs a full folder path, and {given} is not one.")
    return path


def _same(a: Path, b: Path) -> bool:
    return os.path.normcase(os.path.realpath(a)) == os.path.normcase(os.path.realpath(b))


def own_data(given: str) -> Path:
    data = Path(os.path.realpath(_folder(given, "--data")))
    apps = [Path.home() / "Formsculpt"]
    if os.environ.get(DATA_ENV, "").strip():
        apps.append(Path(os.environ[DATA_ENV].strip()).expanduser())
    if any(_same(here, app) for app in apps for here in (data, *data.parents)):
        raise CannotStart(f"{data} is in FormSculpt's own data folder. Give the worker a folder of its own.")
    if any((data / name).exists() for name in APP_FILES):
        raise CannotStart(f"{data} is the data folder of a FormSculpt window. Give the worker a folder of its own.")
    try:
        data.mkdir(mode=0o700, parents=True, exist_ok=True)
    except OSError as error:
        raise CannotStart(f"The worker cannot use the folder {data} ({error.strerror}).") from None
    return data


def allowed(given: list[str]) -> list[Path]:
    found = []
    for item in given:
        path = _folder(item, "--allow")
        if not path.is_dir():
            raise CannotStart(f"--allow names {item}, which is not a folder.")
        real = Path(os.path.realpath(path))
        if real == real.parent:
            raise CannotStart(f"--allow names {item}, which would let the worker use every file on the disk. Name a smaller folder.")
        found.append(path)
    return found


def _parent_of(pid: int) -> int:
    try:
        told = subprocess.run(["ps", "-o", "ppid=", "-p", str(pid)], stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=5, check=False)
        return int(told.stdout.strip() or 0)
    except (OSError, ValueError, subprocess.SubprocessError):
        return 0


def _unpacked() -> str:
    """The folder a one-file build unpacked itself into, or an empty string."""
    folder = getattr(sys, "_MEIPASS", "")
    return folder if os.path.basename(folder).startswith("_MEI") else ""


def starter() -> int:
    """The program that started the worker. A one-file build runs under its own unpacking process, so there it is that
    process's parent."""
    pid = os.getppid()
    if os.name != "nt" and _unpacked():
        pid = _parent_of(pid)
    return pid if pid > 1 else 0


def bind(port: int) -> socket.socket:
    from app.core.config import BACKEND_PORT

    if port == BACKEND_PORT:
        raise CannotStart(f"Port {port} is FormSculpt's own. Give the worker another one, or leave --port out.")
    if not 0 <= port <= 65535:
        raise CannotStart(f"{port} is not a port.")
    sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    if hasattr(socket, "SO_EXCLUSIVEADDRUSE"):
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_EXCLUSIVEADDRUSE, 1)
    try:
        sock.bind(("127.0.0.1", port))
    except OSError:
        sock.close()
        raise CannotStart(f"Port {port} on 127.0.0.1 is in use." if port else "There is no free port on 127.0.0.1.") from None
    return sock


def _write_info(path: Path, text: str) -> None:
    fresh = path.with_name(f"{INFO_NAME}.{os.getpid()}")
    with os.fdopen(os.open(fresh, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as out:
        out.write(text + "\n")
    os.replace(fresh, path)


def main(args: list[str], start_log: Callable, release: Callable, log_config: Callable) -> int:
    told, sys.stdout = sys.stdout, sys.stderr

    def tell(record: dict) -> str:
        line = json.dumps(record)
        try:
            told.write(line + "\n")
            told.flush()
        except (OSError, ValueError):
            pass
        return line

    if "-h" in args or "--help" in args:
        words().print_help(told)
        return 0
    try:
        return run(args, tell, start_log, release, log_config)
    except CannotStart as error:
        print(f"[formsculpt worker] {error}", file=sys.stderr)
        tell({"ready": False, "app": "formsculpt", "error": str(error)})
        return 2


def run(args: list[str], tell: Callable, start_log: Callable, release: Callable, log_config: Callable) -> int:
    asked = words().parse_args(args)
    if asked.idle < 0:
        raise CannotStart("--idle is a number of seconds, 0 or more.")
    data, folders = own_data(asked.data), allowed(asked.allow)
    packs = _folder(asked.packs, "--packs") if asked.packs else None
    if packs is not None and not packs.is_dir():
        raise CannotStart(f"--packs names {asked.packs}, which is not a folder.")
    for name in [k for k in os.environ if k.startswith(OWN_ENV)]:
        os.environ.pop(name, None)
    os.environ[DATA_ENV] = str(data)
    os.environ["FORMSCULPT_GOF"] = str(data / "GoF")
    os.environ["FSC_PACKS"] = str(packs or data / "packs")

    from app.core import agent_key, startup

    parent = starter() if asked.parent is None else asked.parent
    if parent and not startup.alive(parent):
        raise CannotStart(f"The process {parent} that --parent names is not running.")
    sock = bind(asked.port)
    try:
        startup.keep_errors(start_log(data))
        lock, _ = startup.claim(data, parent)
    except startup.Busy as error:
        raise CannotStart(str(error)) from None
    except OSError as error:
        raise CannotStart(f"The worker cannot use the folder {data} ({error.strerror}).") from None
    log = logging.getLogger("formsculpt")
    info = data / INFO_NAME

    def finish() -> None:
        agent_key.withdraw()
        if startup.read_lock(lock).get("pid") == os.getpid():
            info.unlink(missing_ok=True)
        release(lock)

    try:
        return _serve(sock, data, folders, parent, asked.idle, tell, log, info, finish, startup, agent_key, log_config)
    finally:
        finish()


def _serve(sock, data, folders, parent, idle, tell, log, info, finish, startup, agent_key, log_config) -> int:
    import uvicorn

    from app import __version__
    from app.services import agent_paths, engine, worker
    from app.worker_app import Use, build

    if not engine.available():
        raise CannotStart("The engine module is not built. Run ./formsculpt engine build, then start the worker again.")
    worker.start(folders)
    port, use = sock.getsockname()[1], Use()
    os.environ["FSC_PORT"] = str(port)
    url = f"http://127.0.0.1:{port}"

    class Server(uvicorn.Server):
        @contextlib.contextmanager
        def capture_signals(self):
            yield

        async def startup(self, sockets=None) -> None:
            await super().startup(sockets=sockets)
            if self.started:
                record = {"ready": True, "app": "formsculpt", "version": __version__, "url": url, "mcp": f"{url}/mcp", "port": port, "pid": os.getpid(),
                          "data": str(data), "key_file": str(agent_key.path_in(data)), "agent_folder": str(agent_paths.agent_dir()),
                          "folders": [str(f) for f in folders], "parent": parent or None, "idle_seconds": idle}
                _write_info(info, json.dumps(record))
                tell(record)

    stopping = threading.Event()

    def stop(why: str) -> None:
        if stopping.is_set():
            return
        stopping.set()
        server.should_exit = True
        threading.Thread(target=end_soon, name="formsculpt-worker-end", daemon=True).start()
        log.info("the worker is stopping: %s", why)

    def end_soon() -> None:
        time.sleep(GRACE)
        finish()
        _leave()

    def watch_idle() -> None:
        while not stopping.wait(LOOK):
            if use.idle() >= idle:
                stop(f"no call for {idle:g} seconds")

    server = Server(uvicorn.Config(build(use, stop), host="127.0.0.1", port=port, log_level="info", log_config=log_config(), timeout_graceful_shutdown=GRACE - 1))
    for name in ("SIGTERM", "SIGINT", "SIGBREAK"):
        if hasattr(signal, name):
            signal.signal(getattr(signal, name), lambda number, _frame: stop(f"signal {number}"))
    if parent:
        startup.watch(parent, lambda: stop(f"the program that started it is gone (process {parent})"))
    if os.name != "nt" and _unpacked():
        startup.watch(os.getppid(), lambda: stop("its own unpacking process was ended"))
    if idle:
        threading.Thread(target=watch_idle, name="formsculpt-worker-idle", daemon=True).start()
    server.run(sockets=[sock])
    if not server.started and not stopping.is_set():
        raise CannotStart(f"The worker could not start. Its log is in {data / 'Logs'}.")
    finish()
    _leave()
    return 0


def _leave() -> None:
    if _unpacked():
        import shutil

        shutil.rmtree(_unpacked(), ignore_errors=True)
    logging.shutdown()
    os._exit(0)
