# Window and viewport

`frontend/` is the window: vanilla TypeScript on Vite with no UI framework, a WebGL2 viewport, and an engine client that talks to the engine service or runs the browser engine in a worker. It builds the shell once and patches text and attributes in place.

## Layout

| Path | What lives there |
|---|---|
| `frontend/src/main.ts`, `frontend/src/app.ts` | Start-up and the composition root: the shell (`buildShell`), the panel sections, the brush settings, every window-side command and the handlers the registry's commands call |
| `frontend/src/ui/menus.ts` | The eleven menus, the viewport menu, the object-row menu and the toolbar menus, built from command ids |
| `frontend/src/ui/commands.ts`, `frontend/src/ui/command-map.ts`, `frontend/src/ui/hotkeys.ts` | The window's command registry and keys, the panel buttons' command ids, and the catalogue as the window reads it |
| `frontend/src/ui/command-palette.ts` | The Command Palette (Ctrl+K) |
| `frontend/src/ui/layout.ts`, `frontend/src/ui/tablet-layout.ts`, `frontend/src/ui/zbrush-layout.ts`, `frontend/src/ui/toolbars.ts`, `frontend/src/ui/layout-file.ts` | The Panel layout and the tool rail, the Tablet Layout, the ZUI Layout, floating toolbars, and layout files |
| `frontend/src/ui/home.ts` | Home: Start, Recent, Templates and Trash |
| `frontend/src/ui/preferences.ts`, `frontend/src/ui/providers.ts`, `frontend/src/ui/bindings.ts` | Preferences, Providers and Input Bindings |
| `frontend/src/ui/titlebar.ts`, `frontend/src/ui/native-menu.ts`, `frontend/src/ui/desktop.ts` | The drawn title bar on Windows and Linux, the macOS menu bar, the desktop shell's hooks |
| `frontend/src/ui/android.ts`, `frontend/src/ui/termux.ts` | The Android side and the Termux agents tab |
| `frontend/src/viewport/` | The WebGL2 renderer (`frontend/src/viewport/gl-renderer.ts`), camera, environment and post-processing |
| `frontend/src/engine/` | The engine client: the service (`frontend/src/engine/service.ts`), the browser engine (`frontend/src/engine/wasm.ts` in `frontend/src/engine/engine-worker.ts`, with `frontend/src/engine/engine-thread.ts` for its thread pool), live strokes and the library |
| `frontend/src/io/` | The HTTP client (`frontend/src/io/api.ts`), server events and the window key |
| `frontend/src/dock/`, `frontend/src/dock-adapter.ts` | The family's shared terminal dock and formsculpt's adapter |
| `frontend/src/i18n/`, `frontend/src/ui/i18n/` | Interface languages |
| `frontend/HASHOUT_LOG.md` | Decisions and removed code for the window |

## How it works

1. `buildShell` makes the top bar, the rail, the stage with its canvas and SVG overlay (brush ring, gizmo, lattice, curve, retopology wire, ZModeler hover), and the panel, once.
2. The window reads the engine's catalogue and registers every command with its label and keys; menus, panels, the palette and shortcuts all run commands by id.
3. A stroke streams to the engine (the service's `/api/engine/stroke` WebSocket, or the engine worker), and the changed mesh comes back as buffers the renderer uploads.
4. Without the service (`?engine=wasm`), every engine call goes to the browser engine instead (`useBrowserEngine`).

## The contract

1. No framework and no rebuilds: build once, then patch text, attributes and classes.
2. Commands belong in the Rust registry; the window adds only window-side commands (views, layouts, toggles) and handlers.
3. The engine client never touches the DOM.
4. A new visible string goes through the interface languages (`./formsculpt i18n extract`).

Related: [[Architecture]] · [[Engine-and-Commands]] · [[Manual-Workspace]]
