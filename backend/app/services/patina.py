import base64
from pathlib import Path
from typing import Callable

from app.core import config
from app.services import form_patina

COMMANDS = {f"formmaterials{mark}{name}" for mark in "._" for name in ("info", "preview", "apply", "shape")}
Dispatch = Callable[[str, dict], dict]


def unavailable() -> str:
    return "FormMaterials cannot be downloaded on Android." if config.is_android() else ""


def _info(args: dict, _: Dispatch) -> dict:
    return {"ok": True, "result": {"topic": args.get("topic"), "text": form_patina.told(str(args.get("topic")), args.get("name"))}}


def _preview(args: dict, _: Dispatch) -> dict:
    made = form_patina.preview(args.get("material"), args.get("text"), bool(args.get("sheet")))
    picture = base64.b64encode(Path(made["path"]).read_bytes()).decode("ascii")
    return {"ok": True, "result": {"png_base64": picture, "material": made["id"], "warnings": made["warnings"], "seconds": made["seconds"]}}


def cover(made: dict, args: dict, dispatch: Dispatch) -> dict:
    """Puts maps that FormMaterials made on an object. A picture that is not square keeps its width as the tile."""
    wide = made["size_m"][0] if isinstance(made["size_m"], (list, tuple)) else made["size_m"]
    maps, folder = made["maps"], Path(made["folder"])
    call: dict = {"name": made["title"]}
    if args.get("id") is not None:
        call["id"] = args["id"]
    if args.get("tile") is not None:
        call["tile"] = args["tile"]
    if wide:
        call["size_mm"] = float(wide) * 1000.0
    much = 1.0 if args.get("relief") is None else float(args["relief"])
    if much and "height" in maps and made["relief_m"]:
        call["height"] = str(folder / maps["height"])
        call["relief"] = max(-1.0, min(1.0, made["relief_m"] / float(wide or 1.0) * much))
    if args.get("paint") is not False:
        call.update({ours: str(folder / maps[theirs]) for ours, theirs in (("color", "albedo"), ("roughness", "roughness"), ("metalness", "metallic")) if theirs in maps})
    reply = dispatch("surface_material", call)
    if reply.get("ok"):
        reply["result"].update(material=made["recipe"], size_m=made["size_m"])
    return reply


def _apply(args: dict, dispatch: Dispatch) -> dict:
    return cover(form_patina.make(args.get("material"), args.get("text"), args.get("name"), int(args.get("size") or 1024)), args, dispatch)


def _shape(args: dict, dispatch: Dispatch) -> dict:
    return bring(form_patina.build_shape(str(args.get("shape")), float(args.get("wear") or 0.0)), dispatch)


def bring(made: dict, dispatch: Dispatch) -> dict:
    scene = dispatch("get_scene", {})
    mm = (scene.get("result") or {}).get("mm_per_unit")
    reply = dispatch("import_mesh", {"path": made["path"], "name": made["title"], **({"scale": 1000.0 / mm} if mm else {})})
    if reply.get("ok"):
        reply["result"].update(name=made["title"], size_m=made["size_m"])
    return reply


ANSWERS = {"info": _info, "preview": _preview, "apply": _apply, "shape": _shape}


def run(name: str, args: dict, dispatch: Dispatch) -> dict:
    why = unavailable()
    if why:
        return {"ok": False, "error": {"code": "unavailable", "message": why}}
    try:
        return ANSWERS[name.replace(".", "_").removeprefix("formmaterials_")](args, dispatch)
    except form_patina.PatinaError as error:
        hint = next((d["hint"] for d in error.diagnostics if d["severity"] == "error" and d.get("hint")), "")
        return {"ok": False, "error": {"code": "formmaterials", "message": f"{error} {hint}".strip()}}
