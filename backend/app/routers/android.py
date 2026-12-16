import re

from fastapi import APIRouter, HTTPException, Request

from app.core import config

router = APIRouter(prefix="/android", tags=["android"])
NAME = re.compile(r"[^A-Za-z0-9 ._()-]")
LIMIT = 1 << 30


@router.post("/stage")
async def stage(request: Request, name: str) -> dict:
    """Android only: a file the window made (an export, a render, a project) is written into Formsculpt/Exports, so
    the app can hand it to Android's save sheet."""
    if not config.is_android():
        raise HTTPException(404, "only FormSculpt for Android stages files this way")
    safe = NAME.sub("_", name).strip(". ")[:120] or "formsculpt"
    folder = config.data_dir() / "Exports"
    folder.mkdir(parents=True, exist_ok=True)
    target = folder / safe
    size = 0
    try:
        with open(target, "wb") as out:
            async for chunk in request.stream():
                size += len(chunk)
                if size > LIMIT:
                    raise HTTPException(413, "the file is larger than 1 GiB")
                out.write(chunk)
    except BaseException:
        target.unlink(missing_ok=True)
        raise
    return {"path": str(target.resolve()), "size": size}
