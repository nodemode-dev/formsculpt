"""Model provider keys through the family's shared store (app/core/form_secrets.py, CONTRACTS.md C5).

start() runs once when the engine starts, before any key is read. formsculpt kept no provider keys before 1.42.0, so
there is nothing earlier to move into the store.
"""

from app.core import config, form_secrets, key_index

APP_ID = "formsculpt"
SecretsError = form_secrets.SecretsError
_started: dict = {"done": False}


def start(android_key=None) -> None:
    form_secrets.configure(APP_ID, config.data_dir(), android_key=android_key)
    _started["done"] = True


def ready() -> None:
    if _started["done"]:
        return
    if config.is_android():
        raise SecretsError("the app gave the engine no data key from the Android Keystore, so keys cannot be kept")
    start()


def get(name: str) -> str | None:
    ready()
    return key_index.get(name)


def put(name: str, value: str) -> None:
    ready()
    if value:
        key_index.put(name, value)
    else:
        key_index.delete(name)


def summary(name: str) -> tuple[bool, str]:
    ready()
    return key_index.summary(name)


def adopt() -> None:
    ready()
    try:
        key_index.adopt()
    except (SecretsError, OSError):
        return


def kept() -> str:
    ready()
    return "keychain" if key_index.store() == "system" else "file"
