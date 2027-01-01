# Desktop

`src-tauri/` is the Tauri 2 shell around the same window and a frozen engine service. formcompiler builds it for macOS (arm64 and x64), Windows x64 and Linux x64.

## Layout

| Path | What lives there |
|---|---|
| `src-tauri/src/main.rs` | The shell: the splash, the engine start, the main window, the files the system asked to open (a double-clicked `.fsc`, a second launch) and the exit gate |
| `src-tauri/src/engine_start.rs` | Starting the frozen engine and the reasons a start can fail |
| `src-tauri/src/reveal.rs` | The splash and the main window's reveal |
| `src-tauri/src/system_wayland.rs` | Linux AppImage: start again with the system's Wayland libraries |
| `src-tauri/src/desktop_entry.rs` | Linux AppImage: the applications menu entry |
| `src-tauri/src/packaged.rs` | `formsculpt worker ...`: hands over to the engine with no window; see [[Worker]] |
| `src-tauri/src/text_edit.rs` | The native text edit menu |
| `src-tauri/tauri.conf.json` | Windows, bundle and sidecar; the `version` formcompiler reads |
| `backend/formsculpt_engine.py`, `setup/freeze_backend` | The engine's frozen entry and its PyInstaller build |
| `src-tauri/HASHOUT_LOG.md` | Decisions for the shell |

## How it works

1. The shell shows the Form family splash and starts the frozen engine on a free loopback port.
2. The engine hands its window key on its output; the shell gives it to the main window only.
3. The main window loads the window from the engine. On Windows and Linux it draws its own title bar with the menus; on macOS the menus are in the native menu bar.
4. A `.fsc` double-clicked while formsculpt runs is handed to the one running window.
5. On exit the shell stops the engine.

## Building

```shell
./formsculpt install-desktop   # the Tauri tooling and the system packages hint
./formsculpt freeze            # the engine with PyInstaller
./formsculpt desktop dev       # the desktop window against the dev servers
./formsculpt desktop build     # the bundles; ./formsculpt app (./build_app) builds and installs
```

Linux needs the WebKitGTK 4.1 development packages and their friends (CI installs them in the `desktop-shell` job before `cargo check --locked`). Heavy builds on a shared machine go under `flock`.

Related: [[Architecture]] · [[Releasing]] · [[Manual-Desktop-and-Android]]
