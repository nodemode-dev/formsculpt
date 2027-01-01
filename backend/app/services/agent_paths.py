import os
import shutil
import stat
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

from app.core import config, prefs
from app.services import worker

SETTING = "agentFolders"
AGENT_FOLDER = "Agent"
MAX_FOLDERS = 50
NOFOLLOW = getattr(os, "O_NOFOLLOW", 0)
CLOEXEC = getattr(os, "O_CLOEXEC", 0)
DIRECTORY = getattr(os, "O_DIRECTORY", 0)
BINARY = getattr(os, "O_BINARY", 0)
NO_HANDLE = -1
F_GETPATH = 50
MAXPATHLEN = 1024


class PathRefused(PermissionError):
    pass


@dataclass(frozen=True)
class Target:
    """A path argument resolved once, when the question is asked: the real file (or folder) the call will use."""
    arg: str
    given: str
    real: str
    kind: str
    identity: tuple[int, int] | None = None
    stamp: tuple[int, int, int] | None = None


def _stamp(st: os.stat_result) -> tuple[int, int, int]:
    return st.st_ctime_ns, st.st_mtime_ns, st.st_size


def agent_dir() -> Path:
    folder = config.data_dir() / AGENT_FOLDER
    folder.mkdir(parents=True, exist_ok=True)
    if os.name != "nt":
        os.chmod(folder, 0o700)
    return folder


def valid_folders(value) -> list[str]:
    if not isinstance(value, list) or len(value) > MAX_FOLDERS:
        raise ValueError(f"{SETTING} is a list of at most {MAX_FOLDERS} full folder paths")
    for item in value:
        if not isinstance(item, str) or exact_error(item):
            raise ValueError(f"{SETTING} holds full folder paths only")
    return list(value)


def granted() -> list[Path]:
    named = prefs.load().get(SETTING)
    try:
        extra = valid_folders(named) if named else []
    except ValueError:
        extra = []
    return [agent_dir(), *[Path(p) for p in extra], *worker.folders()]


def real(path) -> str:
    return os.path.realpath(path)


def _identity(path) -> tuple[int, int] | None:
    try:
        st = os.stat(path)
    except OSError:
        return None
    return st.st_dev, st.st_ino


def sighting(given: str, kind: str) -> tuple[str, tuple[int, int] | None, tuple[int, int, int] | None]:
    """What a path argument names when the question is asked, from metadata only (nothing is opened): its final path
    and the identity and stamp resolve() records for that kind. plan() must find the same after the answer."""
    if kind == "read":
        try:
            st = os.lstat(given)
        except OSError:
            return real(given), None, None
        return real(given), (st.st_dev, st.st_ino), _stamp(st)
    if kind == "write":
        parent, name = os.path.split(given)
        return os.path.join(real(parent), name), _identity(real(parent)), None
    first = given if os.path.isdir(given) else os.path.dirname(given)
    return real(given), _identity(real(first)), None


def inside(path: str, folders: list[Path] | None = None) -> bool:
    """Whether the resolved path lies in one of the folders, judged by the folders' identity rather than by spelling,
    so a case-insensitive disk or another name for the same folder cannot change the answer."""
    wanted = {i for i in (_identity(f) for f in (folders if folders is not None else granted())) if i is not None}
    target = Path(real(path))
    for step in (target, *target.parents):
        if _identity(step) in wanted:
            return True
    return False


def exact_error(value) -> str | None:
    """Why a path argument cannot be used as given, or None. A path is used exactly as written: full, not padded,
    no empty, . or .. parts."""
    if not isinstance(value, str) or not value:
        return "is empty; give a full path"
    if value != value.strip() or "\x00" in value:
        return "has spaces or control characters around it; give the path exactly"
    if not os.path.isabs(value):
        return "is not a full path; give a full path such as one inside formsculpt's Agent folder"
    parts = value.replace("\\", "/").split("/")
    if any(p in (".", "..") for p in parts) or os.path.normpath(value) != value:
        return "has empty, . or .. parts; give the path exactly"
    return None


def resolve(arg: str, given: str, kind: str) -> Target:
    why = exact_error(given)
    if why:
        raise PathRefused(f"{arg} {why}.")
    if kind == "read":
        try:
            st = os.lstat(given)
        except OSError:
            raise PathRefused(f"{arg}: {given} does not exist.") from None
        if stat.S_ISLNK(st.st_mode):
            raise PathRefused(f"{arg}: {given} is a link; give the real file.")
        if not stat.S_ISREG(st.st_mode):
            raise PathRefused(f"{arg}: {given} is not a file.")
        if st.st_nlink > 1:
            raise PathRefused(f"{arg}: {given} has other names (a hard link), so formsculpt cannot tell where it lives; copy it into formsculpt's Agent folder.")
        target = real(given)
        return Target(arg, given, target, kind, (st.st_dev, st.st_ino), _stamp(st))
    if kind == "write":
        parent, name = os.path.split(given)
        if os.path.lexists(given):
            raise PathRefused(f"{arg}: {given} already exists; formsculpt does not replace a file for an agent. Choose a new name.")
        if not os.path.isdir(parent):
            raise PathRefused(f"{arg}: the folder {parent} does not exist.")
        return Target(arg, given, os.path.join(real(parent), name), kind, _identity(real(parent)))
    if os.path.islink(given):
        raise PathRefused(f"{arg}: {given} is a link; give the real folder.")
    if os.path.lexists(given) and not os.path.isdir(given):
        raise PathRefused(f"{arg}: {given} is not a folder.")
    if kind == "folder_read" and not os.path.isdir(given):
        raise PathRefused(f"{arg}: the folder {given} does not exist.")
    first = given if os.path.isdir(given) else os.path.dirname(given)
    return Target(arg, given, real(given), kind, _identity(real(first)))


def fd_path(fd: int) -> str | None:
    if sys.platform == "darwin":
        import fcntl

        try:
            raw = fcntl.fcntl(fd, F_GETPATH, b"\0" * MAXPATHLEN)
        except OSError:
            return None
        return os.fsdecode(raw.split(b"\0", 1)[0])
    if sys.platform.startswith("linux"):
        try:
            return os.readlink(f"/proc/self/fd/{fd}")
        except OSError:
            return None
    return None


def read_checked(t: Target) -> bytes:
    """Reads the file the person was asked about: no link followed, a regular file with one name, the same file as when
    it was asked about."""
    try:
        fd = os.open(t.given, os.O_RDONLY | NOFOLLOW | CLOEXEC | BINARY)
    except OSError as err:
        raise PathRefused(f"{t.arg}: {t.given} could not be opened ({err.strerror}).") from None
    try:
        st = os.fstat(fd)
        opened = fd_path(fd)
        same = t.identity == (st.st_dev, st.st_ino) and (opened is None or real(opened) == t.real)
        if not stat.S_ISREG(st.st_mode) or st.st_nlink > 1 or not same:
            raise PathRefused(f"{t.arg}: {t.given} changed after the question; formsculpt did not read it.")
        chunks = []
        while chunk := os.read(fd, 1 << 20):
            chunks.append(chunk)
        return b"".join(chunks)
    finally:
        os.close(fd)


def _parent_fd(folder: str, expected: str, identity: tuple[int, int] | None = None) -> int:
    """The folder's own handle. Where the system has none (Windows), a worker gets NO_HANDLE after the same checks,
    since its folders belong to the program that started it."""
    if os.open not in os.supports_dir_fd and worker.on():
        if real(folder) != expected or (identity is not None and _identity(folder) != identity):
            raise PathRefused(f"{folder} changed while the call ran; formsculpt did not write there.")
        return NO_HANDLE
    if os.open not in os.supports_dir_fd:
        raise PathRefused("formsculpt cannot write files for an agent safely on this system; save from the window instead.")
    try:
        fd = os.open(folder, os.O_RDONLY | DIRECTORY | NOFOLLOW | CLOEXEC)
    except OSError as err:
        raise PathRefused(f"{folder} could not be opened ({err.strerror}); formsculpt did not write there.") from None
    opened = fd_path(fd)
    st = os.fstat(fd)
    moved = (opened is not None and real(opened) != expected) or (opened is None and real(folder) != expected)
    if moved or (identity is not None and (st.st_dev, st.st_ino) != identity):
        os.close(fd)
        raise PathRefused(f"{folder} changed after the question; formsculpt did not write there.")
    return fd


def _at(pfd: int, folder: str, name: str) -> tuple[str, dict]:
    """How to name an entry of the folder: through its handle, or by its full path when there is no handle."""
    return (os.path.join(folder, name), {}) if pfd == NO_HANDLE else (name, {"dir_fd": pfd})


def _shut(pfd: int) -> None:
    if pfd != NO_HANDLE:
        os.close(pfd)


def publish_file(data: bytes, folder: str, expected_folder: str, name: str, identity: tuple[int, int] | None = None) -> None:
    """Writes a new file into the folder the person was asked about, through the folder's own handle: never a link,
    never over an existing file, and only if the folder is still the one resolved after the person's answer."""
    pfd = _parent_fd(folder, expected_folder, identity)
    try:
        entry, at = _at(pfd, folder, name)
        try:
            fd = os.open(entry, os.O_WRONLY | os.O_CREAT | os.O_EXCL | NOFOLLOW | CLOEXEC | BINARY, 0o644, **at)
        except FileExistsError:
            raise PathRefused(f"{os.path.join(folder, name)} already exists; formsculpt does not replace a file for an agent.") from None
        except OSError as err:
            raise PathRefused(f"{os.path.join(folder, name)} could not be written ({err.strerror}).") from None
        with os.fdopen(fd, "wb") as out:
            out.write(data)
    finally:
        _shut(pfd)


def folder_pictures(t: Target, limit: int, max_bytes: int) -> list[tuple[str, bytes]]:
    """The PNG files directly in a folder the person was asked about, read through the folder's own handle: links,
    other entries, files with other names and oversized files are skipped."""
    pfd = _parent_fd(t.given, t.real, t.identity)
    try:
        found = []
        for name in sorted(n for n in os.listdir(t.given if pfd == NO_HANDLE else pfd) if n.lower().endswith(".png"))[:limit]:
            entry, at = _at(pfd, t.given, name)
            try:
                fd = os.open(entry, os.O_RDONLY | NOFOLLOW | CLOEXEC | BINARY, **at)
            except OSError:
                continue
            try:
                st = os.fstat(fd)
                if not stat.S_ISREG(st.st_mode) or st.st_nlink > 1 or st.st_size > max_bytes:
                    continue
                chunks = []
                while chunk := os.read(fd, 1 << 20):
                    chunks.append(chunk)
                found.append((name, b"".join(chunks)))
            finally:
                os.close(fd)
        return found
    finally:
        _shut(pfd)


def outputs(staged: Path, t: Target) -> list[str]:
    """The final paths of what the engine wrote into the staging place, before anything is published."""
    if t.kind == "write":
        return [os.path.join(os.path.dirname(t.given), p.name) for p in sorted(staged.iterdir()) if p.is_file()]
    return [os.path.join(t.given, str(p.relative_to(staged))) for p in sorted(staged.rglob("*")) if p.is_file()]


def publish(staged: Path, t: Target, allowed: set[str] | None = None) -> list[str]:
    """Moves what the engine wrote into the staging place out to the asked-about place. Returns the files written.
    For a file argument only the names in allowed (the file and the siblings the question named) are published."""
    if t.kind == "write":
        parent = os.path.dirname(t.given)
        files = sorted(p for p in staged.iterdir() if p.is_file())
        stray = [p.name for p in files if allowed is not None and p.name not in allowed]
        if stray:
            raise PathRefused(f"the engine also wrote {', '.join(stray)}, which the question did not name; nothing was written.")
        taken = [p.name for p in files if os.path.lexists(os.path.join(parent, p.name))]
        if taken:
            raise PathRefused(f"{', '.join(taken)} already exist in {parent}; formsculpt does not replace a file for an agent.")
        for item in files:
            publish_file(item.read_bytes(), parent, os.path.dirname(t.real), item.name, t.identity)
        return [os.path.join(parent, p.name) for p in files]
    taken = [str(p.relative_to(staged)) for p in staged.rglob("*") if p.is_file() and os.path.lexists(os.path.join(t.given, str(p.relative_to(staged))))]
    if taken:
        raise PathRefused(f"{', '.join(taken)} already exist in {t.given}; formsculpt does not replace a file for an agent.")
    existed = os.path.lexists(t.given)
    if not existed:
        parent, name = os.path.split(t.given)
        pfd = _parent_fd(parent, os.path.dirname(t.real), t.identity)
        entry, at = _at(pfd, parent, name)
        try:
            os.mkdir(entry, 0o755, **at)
        finally:
            _shut(pfd)
    written = []
    for item in sorted(staged.rglob("*")):
        rel = item.relative_to(staged)
        if item.is_dir():
            sub = os.path.join(t.given, str(rel))
            if not os.path.isdir(sub):
                pfd = _parent_fd(os.path.dirname(sub), os.path.dirname(os.path.join(t.real, str(rel))))
                entry, at = _at(pfd, os.path.dirname(sub), os.path.basename(sub))
                try:
                    os.mkdir(entry, 0o755, **at)
                finally:
                    _shut(pfd)
            continue
        folder = os.path.join(t.given, str(rel.parent)) if str(rel.parent) != "." else t.given
        expected = os.path.join(t.real, str(rel.parent)) if str(rel.parent) != "." else t.real
        publish_file(item.read_bytes(), folder, expected, item.name, t.identity if existed and folder == t.given else None)
        written.append(os.path.join(folder, item.name))
    return written


def staging() -> Path:
    base = config.data_dir() / ".agent-staging"
    base.mkdir(parents=True, exist_ok=True)
    if os.name != "nt":
        os.chmod(base, 0o700)
    return Path(tempfile.mkdtemp(dir=base))


def drop(folder: Path) -> None:
    shutil.rmtree(folder, ignore_errors=True)
