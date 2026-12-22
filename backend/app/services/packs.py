"""form3d data packs (bodies first): fetched only when the person asks for the feature that needs one, checked against
the record the engine carries, and unpacked into the data folder's packs folder."""

import hashlib
import os
import shutil
import tarfile
import tempfile
import urllib.request
from pathlib import Path


class PackError(RuntimeError):
    pass


def folder() -> Path:
    raw = os.environ.get("FSC_PACKS", "").strip()
    if raw:
        return Path(raw).expanduser()
    data = os.environ.get("FSC_DATA_DIR", "").strip()
    return (Path(data).expanduser() if data else Path.home() / "Formsculpt") / "packs"


def archive_env(library: str) -> str:
    return library.upper().replace("-", "_") + "_ARCHIVE"


def digest(path: Path) -> str:
    sha = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            sha.update(block)
    return sha.hexdigest()


def installed(record: dict, into: Path | None = None) -> bool:
    target = (into or folder()) / f"{record['library']}-{record['version']}"
    stamp = target / ".pack-sha256"
    return stamp.is_file() and stamp.read_text(encoding="utf-8").strip() == record["sha256"]


def remove(record: dict, into: Path | None = None) -> int:
    """Deletes the pack the record names, and any older version of it, from the packs folder. Returns the bytes freed."""
    root = into or folder()
    freed = 0
    for target in root.glob(f"{record['library']}-*"):
        if target.is_dir() and not target.is_symlink() and (target / ".pack-sha256").is_file():
            freed += sum(f.stat().st_size for f in target.rglob("*") if f.is_file())
            shutil.rmtree(target)
    return freed


# Versions that must not stay on a computer: form3d-basemeshes 0.1.0 has the stylized female without her base layer.
WITHDRAWN = ("form3d-basemeshes-0.1.0",)


def drop_withdrawn(into: Path | None = None) -> list[str]:
    """Deletes installed packs that were withdrawn. Returns their names."""
    root = into or folder()
    gone = []
    for name in WITHDRAWN:
        target = root / name
        if target.is_dir() and not target.is_symlink() and (target / ".pack-sha256").is_file():
            shutil.rmtree(target)
            gone.append(name)
    return gone


def _unpack(archive: Path, top: str, root: Path) -> None:
    staging = Path(tempfile.mkdtemp(prefix=".pack-", dir=root))
    try:
        with tarfile.open(archive, "r:") as tar:
            members = tar.getmembers()
            for m in members:
                parts = m.name.split("/")
                if parts[0] != top or ".." in parts or m.name.startswith("/"):
                    raise PackError(f"{m.name} is outside {top}/ in the archive")
                if not (m.isfile() or m.isdir()):
                    raise PackError(f"{m.name} is neither a file nor a folder")
            tar.extractall(staging, members=members, filter="data")
        target = root / top
        if target.is_dir():
            shutil.rmtree(target)
        os.replace(staging / top, target)
    finally:
        shutil.rmtree(staging, ignore_errors=True)


def fetch(record: dict, into: Path | None = None, say=lambda text: None) -> Path:
    """Installs the pack the record names (a no-op when it is there). `<LIBRARY>_ARCHIVE` names a local copy, still
    hashed; otherwise the record's URL is downloaded. A hash that differs installs nothing."""
    for key in ("library", "version", "asset", "url", "sha256"):
        if not isinstance(record.get(key), str) or not record[key]:
            raise PackError(f"the pack record has no {key}")
    root = into or folder()
    top = f"{record['library']}-{record['version']}"
    if installed(record, root):
        return root / top
    root.mkdir(parents=True, exist_ok=True)
    local = os.environ.get(archive_env(record["library"]), "").strip()
    with tempfile.TemporaryDirectory(dir=root) as work:
        archive = Path(local) if local else Path(work) / record["asset"]
        if local:
            if not archive.is_file():
                raise PackError(f"{archive_env(record['library'])} names {local}, which is not a file")
            say(f"using {local}")
        else:
            say(f"downloading {record['url']}")
            try:
                with urllib.request.urlopen(record["url"], timeout=600) as response, open(archive, "wb") as out:
                    shutil.copyfileobj(response, out)
            except OSError as error:
                raise PackError(f"could not download {record['asset']}: {error}") from error
        found = digest(archive)
        if found != record["sha256"]:
            raise PackError(f"{record['asset']} has SHA-256 {found}, the record says {record['sha256']}; nothing was installed")
        _unpack(archive, top, root)
    (root / top / ".pack-sha256").write_text(record["sha256"] + "\n", encoding="utf-8")
    say(f"{record['library']} {record['version']} in {root / top}")
    return root / top
