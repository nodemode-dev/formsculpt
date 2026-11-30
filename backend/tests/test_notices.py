"""THIRD-PARTY-NOTICES.txt: the engine serves it, and setup/notices.py --check holds it to what ships."""

import importlib.util
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


def _load(name: str, path: Path):
    """Loads a setup script without leaving bytecode in setup/."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    writes, sys.dont_write_bytecode = sys.dont_write_bytecode, True
    try:
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = writes
    return module


@pytest.fixture(scope="module")
def notices():
    crates = _load("notices_crates", ROOT / "setup" / "notices_crates.py")
    kept = sys.modules.get("notices_crates")
    sys.modules["notices_crates"] = crates
    try:
        yield _load("formsculpt_setup_notices", ROOT / "setup" / "notices.py")
    finally:
        if kept is None:
            sys.modules.pop("notices_crates", None)
        else:
            sys.modules["notices_crates"] = kept


def test_the_engine_serves_the_third_party_notices(client):
    res = client.get("/api/notices")
    assert res.status_code == 200 and res.headers["content-type"].startswith("text/plain")
    for line in ("runtime: python ", "runtime: rust-std ", "python: fastapi ", "npm: @xterm/xterm ", "crate: tauri ", "crate: pyo3 "):
        assert line in res.text


def test_missing_notices_are_reported_not_invented(client, tmp_path, monkeypatch):
    monkeypatch.setenv("FSC_NOTICES", str(tmp_path / "none.txt"))
    assert client.get("/api/notices").status_code == 404


def test_the_notices_cover_everything_that_ships(notices):
    assert notices.check() == []


def test_the_installer_and_every_freeze_carry_the_notices():
    assert '"../THIRD-PARTY-NOTICES.txt": "THIRD-PARTY-NOTICES.txt"' in (ROOT / "src-tauri" / "tauri.conf.json").read_text(encoding="utf-8")
    assert 'THIRD-PARTY-NOTICES.txt")${sep}.' in (ROOT / "setup" / "freeze_backend").read_text(encoding="utf-8")
    for bat in ("build_app.bat", "formsculpt.bat"):
        assert '--add-data "%~dp0THIRD-PARTY-NOTICES.txt;."' in (ROOT / bat).read_text(encoding="utf-8")


def test_a_requirement_s_extras_bring_their_packages(notices):
    roots = notices.requirement_roots()
    assert roots["uvicorn"][1] == ("standard",) and "maturin" not in roots
    closure = notices.python_closure({"uvicorn": roots["uvicorn"]})
    assert {"uvicorn", "h11", "httptools", "websockets", "watchfiles"} <= set(closure)


def test_the_file_reads_back_as_it_was_written(notices):
    sections = [notices.Section("crate", "a", "1.0.0", "MIT", "https://example.org/a", [("LICENSE", "same text\n")]),
                notices.Section("crate", "b", "2.0.0", "MIT", "https://example.org/b", [("LICENSE-MIT", "same text\n")]),
                notices.Section("npm", "c", "3.0.0", "ISC", "https://example.org/c", [], "No file.")]
    text = notices.render(sections)
    assert text.count("same text") == 1 and "shared text T1" in text
    back = {(s.kind, s.name, s.version): s for s in notices.parse(text)}
    assert back[("crate", "b", "2.0.0")].files == [("LICENSE-MIT", "same text\n")]
    assert back[("npm", "c", "3.0.0")].note == "No file."
    assert notices.render(list(back.values())) == text


def test_a_crate_that_ships_without_a_notice_fails_the_check(notices):
    listed = {("crate", "a", "1.0.0"), ("crate", "old", "0.1.0")}
    assert notices._compare("crate", {("a", "1.0.0"), ("new", "2.0.0")}, listed) == [
        "crate new 2.0.0 ships but has no notice", "crate old 0.1.0 has a notice but no longer ships"]


def test_a_workspace_crate_s_dev_dependencies_do_not_ship(notices, tmp_path):
    (tmp_path / "app").mkdir()
    (tmp_path / "app" / "Cargo.toml").write_text('[package]\nname = "app"\n\n[dependencies]\nkept = "1"\n\n[dev-dependencies]\ntesty = "1"\n')
    (tmp_path / "Cargo.lock").write_text(
        'version = 4\n\n[[package]]\nname = "app"\nversion = "0.1.0"\ndependencies = ["kept", "testy"]\n\n'
        '[[package]]\nname = "kept"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\ndependencies = ["deep"]\n\n'
        '[[package]]\nname = "deep"\nversion = "1.2.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n\n'
        '[[package]]\nname = "testy"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n')
    assert sys.modules["notices_crates"].locked_crates(str(tmp_path), ("app",)) == [("deep", "1.2.0"), ("kept", "1.0.0")]


def test_every_crate_without_a_licence_file_carries_a_kept_text_and_its_source(notices):
    texts = sys.modules["notices_crates"].vendored_texts()
    assert texts, "setup/licence_texts/INDEX.json is missing"
    for (name, version), kept in texts.items():
        assert (ROOT / "setup" / "licence_texts" / "crate" / f"{name}-{version}" / "SOURCE.txt").is_file()
        assert kept["files"] and "SOURCE.txt" not in {file for file, _ in kept["files"]}
    sections = {(s.name, s.version): s for s in notices._previous() if s.kind == "crate"}
    for crate, kept in texts.items():
        written = [(file, body.rstrip("\n")) for file, body in sections[crate].files]
        assert written == [(file, body.rstrip("\n")) for file, body in kept["files"]]
        assert "Details in setup/licence_texts/" in sections[crate].note


def test_a_crate_with_no_licence_file_and_no_kept_text_fails_the_check(notices, tmp_path, monkeypatch):
    bare = notices.Section("crate", "bare", "1.0.0", "MIT", "https://example.org/bare", [], notices.CRATE_NOTES["no-files"])
    monkeypatch.setattr(notices, "_previous", lambda: [bare])
    monkeypatch.setattr(notices, "OUT", str(tmp_path / "x.txt"))
    (tmp_path / "x.txt").write_text("")
    assert "crate bare 1.0.0 carries no licence file and setup/licence_texts has no text for it" in notices.check()


def test_a_reconstructed_text_names_the_spdx_source(notices):
    note = sys.modules["notices_crates"]._vendored_note({
        "folder": "crate/x-1.0.0",
        "source": {"kind": "reconstructed", "spdx": ["MIT"], "spdx_ref": "v3.29.0", "holders": ["A"],
                   "holders_from": "authors in the crate's Cargo.toml",
                   "urls": ["https://github.com/spdx/license-list-data/blob/v3.29.0/text/MIT.txt"]}})
    assert "reconstructed from the SPDX MIT text" in note and "crate/x-1.0.0/SOURCE.txt" in note
