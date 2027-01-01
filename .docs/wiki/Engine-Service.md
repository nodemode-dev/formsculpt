# Engine service

`backend/` is a FastAPI service on 127.0.0.1:8260 (a free loopback port in the desktop app, a free port inside the Android app). It imports the Rust engine as a Python module (`native/crates/fsc-py`), serves the built window, keeps the sculpt library, autosaves, runs scripts and plugins, serves MCP to agents, owns the terminal dock's processes and talks to language model providers. It is optional when the browser engine is built.

## Layout

| Path | What lives there |
|---|---|
| `backend/app/main.py` | The app, its routers and the window's files |
| `backend/app/routers/engine.py` | `/api/engine`: the catalogue, `dispatch`, meshes, import and export, views, turntables, animations, history movies, maps, bridges, Substance, autosave and the `/api/engine/stroke` WebSocket |
| `backend/app/routers/commands.py` | `/api/commands`: list, describe and run a command by id |
| `backend/app/routers/mcp.py` | `POST /mcp` (the MCP endpoint), its status, the window's side and the consent answers |
| `backend/app/routers/library.py`, `backend/app/routers/lightbox.py` | Home's library (sculpts, Trash, templates) and the project shelf in the same folder |
| `backend/app/routers/events.py` | Server events for the window |
| `backend/app/routers/providers.py` | Providers, keys and model lists |
| `backend/app/routers/plugins.py` | List and run plugins |
| `backend/app/routers/gof.py`, `backend/app/routers/nodemode.py` | GoF's hop to FormSurface, and Send to NodeMode |
| `backend/app/routers/terminal_socket.py` | The dock's terminal sockets |
| `backend/app/routers/android.py` | Android only: staging a file for the save sheet |
| `backend/app/routers/system.py` | Health, version, capabilities, notices and the integration downloads |
| `backend/app/services/` | The work: engine, library, autosave, scripting, agents and agent programs, Claude Code, terminals, providers, keys, events |
| `backend/app/core/` | Config, the window key, the agent key, sealed secrets, the local guard, cross-origin isolation, preferences, startup |
| `backend/engine_worker.py`, `backend/app/worker_app.py` | The worker: the engine with no window, for another program; see [[Worker]] |
| `backend/tests/` | The service suite (pytest) |
| `backend/HASHOUT_LOG.md` | Decisions for the service |

## Configuration

Environment variables, all optional: `FSC_PORT`, `FSC_DATA_DIR` (default the Formsculpt folder in your home), `FSC_DIST`, `FSC_CORS_ORIGINS`, `FSC_PLATFORM`, `FSC_DESKTOP`, `FSC_INTEGRATIONS`, `FSC_NOTICES`, and for autosave and plugins `FSC_AUTOSAVE_SECONDS`, `FSC_AUTOSAVE_DIR` and `FSC_PLUGIN_DIR`.

## The contract

1. The service listens on the loopback address only. Every `/api/` route but the window key claim, health, version and capabilities needs the window key (`backend/app/core/window_key.py`), which only formsculpt's own window holds; streams and pictures use short-lived tickets; `/mcp` needs the agent key.
2. Commands run through the registry's `dispatch`; the service never implements an engine operation itself.
3. A plugin is the person's own file and runs in the service's process, as it would from the command line.
4. Anything that cannot run on Android answers with one sentence there (`not_on_android` in `backend/app/core/config.py`).

Related: [[Architecture]] · [[Engine-and-Commands]] · [[Agents-and-MCP]] · [[Worker]]
