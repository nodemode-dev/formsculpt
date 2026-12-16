"""The engine inside FormSculpt for Android: Chaquopy imports this module and calls start() from Engine.kt.

The same FastAPI service as the desktop, with formsculpt's Rust engine module (fsc_engine, built for arm64-v8a by
setup/android_wheels.py), served on 127.0.0.1 for the app's WebView. start() returns the address and the window key
on two lines; nothing is printed and no other program is started.
"""

import logging
import os
import socket
import threading
import time
from pathlib import Path

START_LIMIT = 120.0
_HELD: dict = {}


def _free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def _environment(home: str, here: Path, port: int) -> Path:
    data = Path(home) / "Formsculpt"
    os.environ["HOME"] = home
    os.environ["FSC_DATA_DIR"] = str(data)
    os.environ["FSC_PORT"] = str(port)
    os.environ["FSC_PLATFORM"] = "android"
    os.environ["FSC_DESKTOP"] = "1"
    os.environ["FSC_WINDOW_KEY_STDOUT"] = "1"
    os.environ.setdefault("TMPDIR", str(Path(home) / "tmp"))
    Path(os.environ["TMPDIR"]).mkdir(parents=True, exist_ok=True)
    dist = here / "formsculpt_dist"
    if (dist / "index.html").is_file():
        os.environ["FSC_DIST"] = str(dist)
    notices = here / "formsculpt_notices" / "THIRD-PARTY-NOTICES.txt"
    if notices.is_file():
        os.environ["FSC_NOTICES"] = str(notices)
    return data


def _log(data: Path) -> None:
    from logging.handlers import RotatingFileHandler

    folder = data / "Logs"
    folder.mkdir(parents=True, exist_ok=True)
    handler = RotatingFileHandler(folder / "formsculpt-engine.log", maxBytes=1_048_576, backupCount=2, encoding="utf-8")
    handler.setFormatter(logging.Formatter("%(asctime)s %(levelname)s %(name)s %(message)s"))
    root = logging.getLogger()
    root.addHandler(handler)
    root.setLevel(logging.INFO)


def start(home: str, secret_key=None) -> str:
    """secret_key: the data key FormSecretKey.load unwrapped with the Android Keystore. It stays in this process; it is
    never put in os.environ or handed to another program."""
    if _HELD.get("address"):
        return _HELD["address"]
    if secret_key is None:
        raise RuntimeError("the app gave the engine no data key from the Android Keystore, so saved keys cannot be opened")
    here = Path(__file__).resolve().parent
    port = _free_port()
    data = _environment(home, here, port)

    import uvicorn

    from app.core import window_key
    from app.services import engine, keys

    if not engine.available():
        raise RuntimeError("FormSculpt's sculpting engine is not in this build")
    try:
        _log(data)
    except OSError:
        pass
    keys.start(android_key=bytes(secret_key))
    log = logging.getLogger("formsculpt")
    from app.main import app

    server = uvicorn.Server(uvicorn.Config(app, host="127.0.0.1", port=port, loop="asyncio", http="h11", ws="wsproto",
                                           lifespan="on", log_level="info", access_log=False))
    failure: list[BaseException] = []

    def serve() -> None:
        try:
            server.run()
        except BaseException as err:
            failure.append(err)
            log.exception("the engine stopped on an error")

    thread = threading.Thread(target=serve, name="formsculpt-engine", daemon=True)
    thread.start()
    deadline = time.monotonic() + START_LIMIT
    while not server.started:
        if failure or not thread.is_alive():
            raise RuntimeError(f"the engine stopped before it served: {failure[0] if failure else 'no reason given'}")
        if time.monotonic() > deadline:
            server.should_exit = True
            raise RuntimeError(f"the engine did not start within {int(START_LIMIT)} seconds")
        time.sleep(0.05)
    log.info("android engine serving on 127.0.0.1:%s with data in %s", port, data)
    _HELD.update(server=server, thread=thread, address=f"http://127.0.0.1:{port}\n{window_key.KEY}")
    return _HELD["address"]


def stop() -> None:
    server = _HELD.get("server")
    if server is not None:
        server.should_exit = True


def wait() -> None:
    thread = _HELD.get("thread")
    if thread is not None:
        thread.join()
    _HELD.pop("address", None)
