# Architecture

formsculpt is a Rust engine with three ways in: the engine service imports it as a Python module, the window can run it as WebAssembly with no service, and the desktop and Android shells host the service and the window. Everything that changes a scene goes through one command registry.

## Top-level folders

| Folder | What lives there |
|---|---|
| `native/` | The Cargo workspace: the engine crates and the command registry; see [[Engine-and-Commands]] |
| `frontend/` | The window and the WebGL2 viewport; see [[Window-and-Viewport]] |
| `backend/` | The FastAPI engine service; see [[Engine-Service]] |
| `src-tauri/` | The desktop shell; see [[Desktop]] |
| `android/` | The Android shell; see [[Android]] |
| `integrations/` | The Blender add-on and the Unreal and Unity receivers for the bridges |
| `plugins/` | Python plugins that come with the app (rock, rivets, pedestal) |
| `setup/` | One script per task behind `./formsculpt` and `formsculpt.bat` |
| `agents/manifest.json`, `.claude/skills/` | The MCP manifest and the skill packs; see [[Agents-and-MCP]] |

## The parts

- `native/` is one Cargo workspace. `fsc-core`, `fsc-sculpt`, `fsc-topo`, `fsc-paint` and `fsc-io` hold the engine; `fsc-commands` holds the command registry and `dispatch`. The same crates compile to WebAssembly for the window (`native/crates/fsc-wasm`, built by `./formsculpt engine wasm`) and to a PyO3 module for the service (`native/crates/fsc-py`, built by `./formsculpt engine build`).
- Every command is declared once in `fsc-commands` with a dotted id, an MCP name, a JSON schema, annotations, a label and default keys. `fsc-catalogue` prints the catalogue as JSON; the UI, the MCP server and the agent skills read it.
- `frontend/` is a vanilla TypeScript app on Vite. The engine client never touches the DOM; the shell renders once and patches text and attributes in place.
- `backend/` is the FastAPI engine service. It serves the built frontend, which is how `serve` and the desktop window load the app.
- `src-tauri/` is the Tauri 2 shell: a splash window, the frozen engine started on a free port, the main window opened at the port the engine reports with the window key handed to it alone, the engine stopped on exit.
- `android/` is the Kotlin shell: Chaquopy runs the same service with the engine module built for Android, and a WebView shows the window.

## How an action flows

1. A menu item, panel button, key or palette entry runs a command by id (`frontend/src/ui/commands.ts`, filled from the engine's catalogue).
2. The window sends it to the service's `dispatch` (`backend/app/routers/engine.py`), or to the browser engine in its worker when there is no service.
3. The registry runs it on the `Session`; a change is one undo step. A stroke streams over the `/api/engine/stroke` WebSocket instead.
4. The changed mesh comes back as buffers and the WebGL2 viewport draws it.
5. Save writes the `.fsc` into the library; an export or save on Android is staged and handed to Android's save sheet (ACTION_CREATE_DOCUMENT).
6. An agent's call arrives at `POST /mcp` (`backend/app/routers/mcp.py`), is asked about in the window when the Outside agents setting says so, and runs through the same registry.
