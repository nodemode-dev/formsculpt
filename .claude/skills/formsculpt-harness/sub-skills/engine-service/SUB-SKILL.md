---
name: engine-service
description: "Covers the formsculpt Python backend in backend/app: FastAPI on 127.0.0.1:8260, routers system, io, projects, jobs, assets, mcp and nodemode, the fsc-py PyO3 module built with maturin, and the PyInstaller sidecar entry backend/formsculpt_engine.py. Load for backend, API, job or freeze changes."
---

# Engine Service

## Purpose

Own `backend/app/`. Serves the built frontend, exposes the API and runs the engine headless. Hands back a backend change that boots under the dispatcher and freezes cleanly.

## Preconditions

State at 0.9.0: routers `system`, `engine` (dispatch, mesh, stroke socket, import, export, project, maps, autosave, and `/view`, a PNG from the headless `get_view`), `nodemode` (status and send: the scene as GLB plus a rendered preview uploaded through NodeMode's `/api/upload`, then announced to `/api/formsculpt/receive`; formvis's protocol) and `mcp`. Outbound requests go through `services/outbound.py` (http or https only, as given). `__version__` lives in `backend/app/__init__.py` and is one of the bump sites. At 0.18.0 `services/scripting.py` (`Fsc`, `run_file`, `list_plugins`) serves both `./formsculpt script` (`setup/run_script.py`, HTTP to a running engine or an in-process one) and the `plugins` router (`/api/plugins`, `/api/plugins/run`); scripts and plugins reach the engine only through registry commands, so they never need their own engine API. Keep `Fsc.call`'s command positional-only. At 0.23.0 plugins declare `PARAMS` (window fields) and `CLICK` (a surface tool) as top-level literals, read with `ast.literal_eval` so listing never runs a plugin; keep it that way. `POST /api/engine/bridge` names bridge files in `FSC_BRIDGE_DIR` or `~/.formsculpt/bridge`. Tests live in `backend/tests`; their `call` helper is positional-only for the same reason as `Fsc.call`. At 0.25.0 `/api/engine/mesh/{id}?smooth=1..3` is the engine's `mesh_smooth` (display-only subdivision) in FSCM with the paint flag only; mask, groups and hidden flags stay with the plain mesh.

## Procedure

1. Bind 127.0.0.1:8260 only. Routers: system, io, projects, jobs, assets, mcp, nodemode.
2. Heavy engine work (remesh, bake, import of large files) runs as a job with progress, not inside a request.
3. Headless engine calls go through the `fsc-py` module, built with maturin. Rebuild it after any Rust change you depend on.
4. `backend/formsculpt_engine.py` is the PyInstaller sidecar entry. The desktop shell starts it with port 0 and reads the uvicorn port line from its output; do not change that line format without updating `sub-skills/desktop-shell/SUB-SKILL.md`.
5. The mcp router implements the contract in `sub-skills/agent-substrate/SUB-SKILL.md`.
6. Rationale goes to `backend/HASHOUT_LOG.md`.
7. Tasks run through the root dispatcher: `./formsculpt backend`, `serve`, `worker`, `engine build`, `freeze`, `doctor`.
8. The worker (`./formsculpt worker`, 1.62.0) is the engine with no window for another program: `backend/engine_worker.py` starts it, `app/worker_app.py` is its own small app (never `app.main`), `app/services/worker.py` says what needs a window. A new route reaches a worker only when it is added to `worker_app.ROUTES`. `.docs/wiki/Worker.md` is the contract: add to it, never rename.

## Gate

Done when `./formsculpt doctor` is clean, the backend starts, and the changed route answers on 127.0.0.1:8260.

## Hands back

The change and the route or job evidence.

## Owned resources

None bundled.
