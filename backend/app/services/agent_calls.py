"""How a tool call from an agent touches files: which arguments are paths, the files they mean, and the call the engine
runs instead, reading from a checked private copy and writing into a private staging folder that is then published
to the asked-about place without following a link or replacing a file."""

import base64
import json
import os
from dataclasses import dataclass, field
from pathlib import Path
from urllib.parse import unquote

from app.services import agent_paths
from app.services.agent_paths import PathRefused, Target

PATH_ARGS: dict[str, dict[str, str]] = {
    "open_project": {"path": "read"},
    "import_mesh": {"path": "read"},
    "paint_project": {"path": "png"},
    "alpha_load": {"path": "png"},
    "surface_material": {"height": "read", "color": "read", "roughness": "read", "metalness": "read"},
    "spotlight_add": {"path": "png"},
    "save_project": {"path": "write"},
    "export_mesh": {"path": "write"},
    "record_turntable": {"path": "write"},
    "record_animation": {"path": "write"},
    "record_history": {"path": "write"},
    "export_measurements": {"path": "write"},
    "generate_eye_motion": {"path": "write"},
    "export_hair": {"path": "write"},
    "export_look": {"path": "write"},
    "export_lip_maps": {"path": "write"},
    "fit_photo": {"path": "png"},
    "inspect_dna": {"path": "read"},
    "import_dna": {"path": "read"},
    "export_dna": {"template_path": "read", "path": "write"},
    "bake_maps": {"path": "folder"},
    "send_to_substance": {"folder": "folder"},
    "substance_sync": {"folder": "pictures", "color": "read"},
}

WINDOW_ONLY: dict[str, str] = {
    "bridge_send": "bridge_send keeps the file it writes and reads it back later, so only the formsculpt window can start one. "
                   "To hand a mesh over, export_mesh into formsculpt's Agent folder instead.",
    "gof_send": "gof_send keeps the files it writes in the GoF folder and updates them later, so only the formsculpt window "
                "can send with GoF. To hand a mesh over, export_mesh into formsculpt's Agent folder instead.",
}

STORED_PATHS: dict[str, str] = {
    "bridge_sync": "the files linked earlier with bridge_send, read again wherever they are",
}

WRITES_BESIDE = {"export_mesh": {".gltf": ".bin"}}
WRITES_INSTEAD = {"export_lip_maps": ("_upper.png", "_lower.png")}
PICTURES_MAX = 64
PICTURE_BYTES_MAX = 256 << 20


@dataclass
class Plan:
    targets: list[Target] = field(default_factory=list)
    beside: list[Target] = field(default_factory=list)
    stored: list[str] = field(default_factory=list)


RESOLVE_KIND = {"png": "read", "pictures": "folder_read"}


@dataclass
class Question:
    """What the person is asked about, worked out from metadata only, and what each path argument named then."""
    files: list[str] = field(default_factory=list)
    seen: dict[str, tuple[str, tuple[int, int] | None, tuple[int, int, int] | None]] = field(default_factory=dict)
    outside: set[str] = field(default_factory=set)
    granted: list[Path] = field(default_factory=list)


def asked(tool: str, args: dict, granted: list[Path]) -> Question:
    """Before the answer: the final paths of the call's path arguments that lie outside the granted folders (with the
    files a write puts beside them), any stored paths the tool uses, and what each argument names now. Nothing is
    opened or read, so nothing about a file reaches the agent unasked. Raises PathRefused for an argument that is not
    a full, exact path."""
    out = Question([STORED_PATHS[tool]] if tool in STORED_PATHS else [], granted=list(granted))
    for arg, kind in PATH_ARGS.get(tool, {}).items():
        if arg not in args:
            continue
        why = agent_paths.exact_error(args[arg])
        if why:
            raise PathRefused(f"{arg} {why}.")
        given = args[arg]
        out.seen[arg] = agent_paths.sighting(given, RESOLVE_KIND.get(kind, kind))
        if agent_paths.inside(out.seen[arg][0], granted):
            continue
        out.outside.add(arg)
        written = _written(tool, given) if kind == "write" else [given]
        out.files.extend(out.seen[arg][0] if f == given else agent_paths.real(f) for f in written)
    return out


def _written(tool: str, given: str) -> list[str]:
    """The files a write argument creates: the path itself with any sibling, or the files the engine names from it."""
    if tool in WRITES_INSTEAD:
        stem = given.removesuffix(".png")
        return [stem + suffix for suffix in WRITES_INSTEAD[tool]]
    stem, ext = os.path.splitext(given)
    sibling = WRITES_BESIDE.get(tool, {}).get(ext.lower())
    return [given, stem + sibling] if sibling else [given]


def unshown(p: Plan, q: Question, granted: list[Path]) -> list[str]:
    """Files the call will read that the question did not name and that lie outside the granted folders, such as the
    buffers and images a glTF names beside it."""
    return [t.real for t in p.beside if t.kind == "read" and t.real not in q.files and not agent_paths.inside(t.real, granted)]


def _gltf_beside(t: Target) -> list[Target]:
    if not t.given.lower().endswith(".gltf"):
        return []
    try:
        doc = json.loads(agent_paths.read_checked(t))
    except (ValueError, UnicodeDecodeError):
        return []
    if not isinstance(doc, dict):
        return []
    folder = os.path.dirname(t.given)
    found = []
    for key in ("buffers", "images"):
        for item in doc.get(key) or []:
            uri = item.get("uri") if isinstance(item, dict) else None
            if not isinstance(uri, str) or uri.startswith("data:"):
                continue
            name = unquote(uri).replace("\\", "/")
            parts = name.split("/")
            if ":" in name or name.startswith("/") or any(p in ("", ".", "..") for p in parts):
                raise PathRefused("the glTF names a buffer or image that is not a file beside it, so formsculpt did not open it.")
            found.append(agent_paths.resolve("path", os.path.join(folder, *parts), "read"))
    return found


def _written_beside(tool: str, t: Target) -> list[Target]:
    return [agent_paths.resolve(t.arg, f, "write") for f in _written(tool, t.given) if f != t.given]


def plan(tool: str, args: dict, q: Question | None = None) -> Plan:
    """After the person's answer: resolves every path argument, recording what each one is, and refuses if any of them
    no longer names what the question saw. Raises PathRefused."""
    out = Plan(stored=[STORED_PATHS[tool]] if tool in STORED_PATHS else [])
    for arg, kind in PATH_ARGS.get(tool, {}).items():
        if arg not in args:
            continue
        t = agent_paths.resolve(arg, args[arg], RESOLVE_KIND.get(kind, kind))
        if q is not None and (q.seen.get(arg) != (t.real, t.identity, t.stamp) or agent_paths.inside(t.real, q.granted) == (arg in q.outside)):
            raise PathRefused(f"{arg}: {args[arg]} changed after the question; formsculpt did not use it.")
        out.targets.append(t)
        if kind == "read" and tool == "import_mesh":
            out.beside.extend(_gltf_beside(t))
        if kind == "write":
            out.beside.extend(_written_beside(tool, t))
    return out


def _mapped(value, swaps: list[tuple[str, str]]):
    if isinstance(value, str):
        for old, new in swaps:
            if value == old or value.startswith(old + os.sep):
                return new + value[len(old):]
        return value
    if isinstance(value, list):
        return [_mapped(v, swaps) for v in value]
    if isinstance(value, dict):
        return {k: _mapped(v, swaps) for k, v in value.items()}
    return value


def _private_write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | agent_paths.NOFOLLOW, 0o600)
    with os.fdopen(fd, "wb") as out:
        out.write(data)


@dataclass
class Staged:
    """A call the engine has run with its files redirected into a private staging folder, not yet published."""
    reply: dict
    staging: Path
    outputs: list[tuple[Path, Target]]
    swaps: list[tuple[str, str]]
    allowed: set[str]

    def unasked(self, granted: list[Path]) -> list[str]:
        """Files a folder argument would create outside the granted folders: the question only named the folder."""
        if not self.reply.get("ok"):
            return []
        return [f for out, t in self.outputs if t.kind == "folder" and not agent_paths.inside(t.real, granted)
                for f in agent_paths.outputs(out, t)]


def run(tool: str, args: dict, p: Plan, dispatch) -> dict:
    """Runs the call with its files redirected, publishes what it wrote, and gives the reply with the real paths."""
    staged = stage(tool, args, p, dispatch)
    try:
        return finish(staged)
    finally:
        agent_paths.drop(staged.staging)


def finish(staged: Staged) -> dict:
    """Publishes what the engine wrote to the asked-about places and gives the reply with the real paths."""
    try:
        if staged.reply.get("ok"):
            for out, t in staged.outputs:
                agent_paths.publish(out, t, staged.allowed if t.kind == "write" else None)
    except PathRefused:
        raise
    except (OSError, NotImplementedError) as err:
        raise PathRefused(f"formsculpt could not write the files ({err}).") from None
    return _mapped(staged.reply, staged.swaps)


def stage(tool: str, args: dict, p: Plan, dispatch) -> Staged:
    """Runs the call with reads from checked private copies and writes into a private staging folder. The caller
    publishes with finish() and always drops the staging folder."""
    staging = agent_paths.staging()
    try:
        return _stage(tool, args, p, dispatch, staging)
    except PathRefused:
        agent_paths.drop(staging)
        raise
    except (OSError, NotImplementedError) as err:
        agent_paths.drop(staging)
        raise PathRefused(f"formsculpt could not prepare the files ({err}).") from None
    except BaseException:
        agent_paths.drop(staging)
        raise


def _stage(tool: str, args: dict, p: Plan, dispatch, staging: Path) -> Staged:
    given = dict(args)
    swaps: list[tuple[str, str]] = []
    outputs: list[tuple[Path, Target]] = []
    allowed = {os.path.basename(b.given) for b in p.beside if b.kind == "write"}
    kinds = PATH_ARGS.get(tool, {})
    for t in p.targets:
        kind = kinds[t.arg]
        if kind == "png":
            given.pop(t.arg, None)
            given["png_base64"] = base64.b64encode(agent_paths.read_checked(t)).decode("ascii")
        elif kind == "read":
            copy = staging / "in" / os.path.basename(t.given)
            _private_write(copy, agent_paths.read_checked(t))
            for b in (b for b in p.beside if b.kind == "read"):
                rel = os.path.relpath(b.given, os.path.dirname(t.given))
                _private_write(staging / "in" / rel, agent_paths.read_checked(b))
            given[t.arg] = str(copy)
            swaps.append((str(staging / "in"), os.path.dirname(t.given)))
        elif kind in ("write", "folder"):
            out = staging / "out"
            out.mkdir()
            given[t.arg] = str(out / os.path.basename(t.given)) if kind == "write" else str(out)
            outputs.append((out, t))
            swaps.append((str(out), os.path.dirname(t.given) if kind == "write" else t.given))
            if kind == "write":
                allowed.update(os.path.basename(f) for f in _written(tool, t.given))
        elif kind == "pictures":
            folder = staging / "pictures"
            for name, data in agent_paths.folder_pictures(t, PICTURES_MAX, PICTURE_BYTES_MAX):
                _private_write(folder / name, data)
            folder.mkdir(exist_ok=True)
            given[t.arg] = str(folder)
            swaps.append((str(folder), t.given))
        else:
            raise PathRefused(f"{t.arg}: formsculpt has no safe way to hand this path to the engine.")
    reply = dispatch(tool, given)
    return Staged(reply, staging, outputs, swaps, allowed)
