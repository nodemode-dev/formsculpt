"""What a worker, the engine with no window, allows the program that started it. Every answer here is None until
start() is called, so the app's own engine is not changed by it."""

from pathlib import Path

_STATE: dict = {"on": False, "folders": []}

INSTRUCTIONS = (
    "This is a formsculpt worker: the sculpting engine with no window, started by another program for its own work, with a "
    "scene of its own that is empty at the start and gone at the end. Call get_scene for object ids, sizes and bounds. Every "
    "change is one undoable step (undo). Paths are full paths, given exactly, inside the worker's Agent folder or a folder it "
    "was started with, and an existing file is never replaced. Save or export before you stop it."
)

NEEDS_WINDOW: dict[str, str] = {
    "bridge_send": "bridge_send keeps a file in step with another app, and only the FormSculpt window does that. This is a worker with no window: write the object with export_mesh instead.",
    "bridge_sync": "bridge_sync reads back files that the FormSculpt window shared with bridge_send. This is a worker with no window: read a file with import_mesh instead.",
    "gof_send": "gof_send hands an object to another app from the FormSculpt window. This is a worker with no window: write the object with export_mesh instead.",
    "inspect_dna": "A DNA file is opened only after a person accepts its warning in the FormSculpt window, and this worker has no window.",
    "import_dna": "A DNA file is opened only after a person accepts its warning in the FormSculpt window, and this worker has no window.",
    "export_dna": "A DNA file is written only after a person accepts its warning in the FormSculpt window, and this worker has no window.",
}

PACK_CHANGES = ("download", "remove")
PACK_REFUSED = (
    "A worker does not download or remove data packs, because a person decides that in the FormSculpt window. "
    "Download the pack there, then start the worker with --packs and the folder that holds it."
)


def start(folders: list[Path]) -> None:
    _STATE.update(on=True, folders=list(folders))


def on() -> bool:
    return _STATE["on"]


def folders() -> list[Path]:
    return list(_STATE["folders"])


def hidden(tool: str) -> bool:
    return on() and tool in NEEDS_WINDOW


def refusal(tool, args) -> str | None:
    """Why this tool call cannot run without a window, as one sentence for a person, or None."""
    if not on() or not isinstance(tool, str):
        return None
    if tool == "character_pack" and isinstance(args, dict) and args.get("action") in PACK_CHANGES:
        return PACK_REFUSED
    return NEEDS_WINDOW.get(tool)


def outside(tool: str, files: list[str]) -> str | None:
    """The answer to a call whose files lie outside the worker's folders: nobody is there to ask, so it is no."""
    if not files:
        return None
    return f"{tool} would use {', '.join(files)}, which is outside this worker's folders. Use its Agent folder, or start the worker with --allow and that folder."
