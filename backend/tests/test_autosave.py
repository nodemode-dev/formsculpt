import pytest

from app.core import config
from app.services import autosave, engine

pytestmark = pytest.mark.skipif(not engine.available(), reason="the engine module is not built")


def names() -> list[str]:
    reply = engine.dispatch("get_scene", {})
    return [o["name"] for o in reply["result"]["objects"]]


def new_session(monkeypatch) -> None:
    monkeypatch.setattr(autosave, "_kept", False)
    monkeypatch.setattr(autosave, "_saved_epoch", 0)


def test_the_last_session_autosave_survives_the_next_session_saving(monkeypatch, tmp_path):
    monkeypatch.setenv("FSC_AUTOSAVE_DIR", str(tmp_path))
    engine.dispatch("new_scene", {})
    engine.dispatch("add_primitive", {"kind": "torus", "detail": 2})
    before = names()
    (tmp_path / "autosave.fsc").write_bytes(engine.save_bytes())
    new_session(monkeypatch)
    engine.dispatch("new_scene", {})
    engine.dispatch("add_primitive", {"kind": "cone", "detail": 2})
    assert names() != before
    assert autosave.save_now()
    assert autosave.info()["exists"]
    assert autosave.recover()["ok"]
    assert names() == before


def test_a_session_with_no_earlier_autosave_recovers_its_own(monkeypatch, tmp_path):
    monkeypatch.setenv("FSC_AUTOSAVE_DIR", str(tmp_path))
    new_session(monkeypatch)
    assert not autosave.info()["exists"]
    engine.dispatch("new_scene", {})
    engine.dispatch("add_primitive", {"kind": "cone", "detail": 2})
    kept = names()
    assert autosave.save_now()
    engine.dispatch("new_scene", {})
    assert autosave.recover()["ok"]
    assert names() == kept


def test_the_autosave_folder_follows_the_data_folder(monkeypatch, tmp_path):
    monkeypatch.delenv("FSC_AUTOSAVE_DIR", raising=False)
    monkeypatch.setenv("FSC_DATA_DIR", str(tmp_path / "one"))
    one = autosave.folder()
    monkeypatch.setenv("FSC_DATA_DIR", str(tmp_path / "two"))
    assert one != autosave.folder()
    assert autosave.folder().is_relative_to(config.data_dir())
