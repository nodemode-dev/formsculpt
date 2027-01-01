# src-tauri HASHOUT_LOG

Living log for the desktop shell and its engine start, _v0.1.0. Entries are anchored by file and symbol, and removed code is quoted in full.

## Org-navi-map

```text
src-tauri/
  src/main.rs            the shell: splash, engine start, main window, exit gate
  src/packaged.rs        `formsculpt worker`, handed to the engine with no window
  src/reveal.rs          splash and window reveal
  src/system_wayland.rs  Linux AppImage: start again with the system's Wayland libraries
  src/text_edit.rs       native text edit menu
  src/traffic_lights.rs  macOS title bar buttons
  Cargo.toml             crates; Cargo.lock beside it
  tauri.conf.json        windows, bundle, sidecar
```

## formsculpt 1.23.0 · the window key

### src/main.rs · the key line is read and handed to the main window only
- refers-to: src/main.rs :: read_port, open_main, setup
- kind: rationale
- logged: v1.23.0 · 2026-11-20
The engine is started with `FSC_WINDOW_KEY_STDOUT=1` beside `FSC_PORT` and `FSC_PARENT_PID`, so it prints `formsculpt-window-key: <key>` before its address. `read_port` takes `key: &mut Option<String>` and fills it from the first line that matches `formsculpt-window-key: ([A-Za-z0-9_-]{32,})`; the key lives in the setup task across a "Keep Waiting" round. `open_main` takes `key: Option<&str>` and, when there is one, adds `initialization_script` that sets `window.__FORMSCULPT_WINDOW_KEY` only when `window.location.origin` is the engine's own `http://127.0.0.1:<port>` (Rust's `{:?}` quoting makes both values JavaScript string literals). Nothing writes the engine's standard output to a file. Removed code, quoted in full: `async fn read_port(rx: &mut tauri::async_runtime::Receiver<CommandEvent>) -> EngineStart {`, `fn open_main(handle: &tauri::AppHandle, port: u16) {`, `let url: tauri::Url = format!("http://127.0.0.1:{port}").parse().expect("loopback url");`, `match read_port(&mut rx).await {`, `open_main(&handle, port);`. Not compiled here; the shape follows FormTools `src/main.rs` (`read_port`, `open_main`), and `initialization_script(impl Into<String>)` is the signature of tauri 2.11.6, the version in `Cargo.lock`.

## formsculpt 1.24.0 · the engine is held, and a failed start says why

### src/main.rs, src/engine_start.rs, src/win_job.rs · job object, 90 second wait, the failure dialog before the splash closes
- refers-to: src/main.rs :: kill_backend, limit, read_port, engine_failed, open_main, setup; src/engine_start.rs; src/win_job.rs; Cargo.toml; Cargo.lock
- kind: rationale
- logged: v1.24.0 · 2026-11-20
The engine is still started through tauri-plugin-shell's `sidecar`, as before (FormVis's and FormFabric's way, not FormTools's standard-library start), so on Windows `win_job::hold_pid(child.pid())` puts it in a job object right after the spawn; the job ends the engine, and everything it started, when the app ends however it ends, and `kill_backend` also ends the job. `win_job.rs` is FormVis's file at origin/main, unchanged (its `hold` for a standard-library child is not used here). `windows-sys` 0.61 is a Windows-only dependency (already in `Cargo.lock` through Tauri at 0.61.2; the lock gains only the name in formsculpt's own list). `engine_start.rs` holds the plain parts, FormFabric's and FormTools's file with formsculpt's names: `ADDRESS_WAIT` 90 seconds with no way to extend it (the owner's limit for every app; the old "Keep Waiting" dialog after 60 seconds is gone), the sentence for each failure, the last 12 lines the engine printed (never the window key line), and the log's path, `<data>/Logs/formsculpt-engine.log` with the data folder found as the engine finds it (`FSC_DATA_DIR`, `~` read as home, else `~/Formsculpt`). `read_port` feeds every line to the tail, and after the engine ends it reads for `EXIT_WAIT` (1 second) more, so lines that arrive after the end are still shown. `engine_failed` shows the dialog first and closes the splash, the only window at that point, after the person has closed the dialog: closing the last window first could end the app before the dialog appeared. A main window that cannot be built now gives its own sentence instead of closing the splash without a word. The shell gives the engine its process id in `engine_start::SHELL_ENV`, `FSC_PARENT_PID`, the name the engine watches. Removed code, quoted in full: `const PORT_WAIT: std::time::Duration = std::time::Duration::from_secs(60);`; `enum EngineStart { Port(u16), Exited(Option<i32>), Silent }` with its doc line "How the wait for the engine's address ended."; `quit_launch`, which called `close_splash(handle)` first and then showed "The formsculpt engine failed to start: {reason}\n\nPlease relaunch the app. If it keeps happening, install formsculpt again." titled "formsculpt", then `kill_backend` and `exit(1)`, with its doc line "Ends a launch whose engine never came up. Runs off the main thread: the dialog blocks."; `keep_waiting`, a warning "The formsculpt engine has not answered for a minute. A first start on a slow or busy computer can take longer." with the buttons "Keep Waiting" and "Quit", doc line "The engine has been silent for PORT_WAIT: true when the person chooses to go on waiting."; `read_port`'s doc line "Reads the engine's output until it names its address, it ends, or PORT_WAIT passes without an address."; the reasons "it could not be run ({err}). It may be missing from the installation or blocked by security software.", "it ended before it was ready (exit code {code}).", "it ended before it was ready."; and in `open_main` the `else { close_splash(handle); }` branch.

## formsculpt 1.36.2 · the AppImage uses the system's Wayland libraries

### src/system_wayland.rs, src/main.rs · start again once with the system's copies preloaded (issue #22)
- refers-to: src/system_wayland.rs :: use_system_wayland, system_dirs, fits, preloaded; src/main.rs :: main
- kind: rationale
- logged: v1.36.2 · 2026-12-10
The AppImage that linuxdeploy builds carries `libwayland-client.so.0`, `-cursor.so.0`, `-egl.so.1` and `-server.so.0` in `usr/lib` (checked in the released 1.36.1 AppImage), from the Ubuntu runner it was built on. The system's Mesa EGL driver loads libwayland-client too and on newer systems needs the newer copy; with the AppImage's found first the window crashes at start on Wayland desktops, and starting it with `LD_PRELOAD=/lib/x86_64-linux-gnu/libwayland-client.so.0` worked around it (issue #22, the same as FormVis #47). `main` calls `use_system_wayland` right after `reveal::mark_launch`, before Tauri starts. With `APPDIR` set and a Wayland library in `$APPDIR/usr/lib`, it finds the system's copy of each (the multiarch folder of this processor, then /usr/lib64, /usr/lib, /lib64, /lib, NixOS's /run/current-system/sw/lib; `fits` checks ELF, 64-bit, little-endian and the machine number, since /usr/lib holds 32-bit copies on some systems) and execs the same program with the same arguments and those paths ahead of any LD_PRELOAD already set. The loader reads LD_PRELOAD only at start, and WebKit's own processes inherit it. A library LD_PRELOAD already names, under any `.so` suffix, is skipped, so the second start finds nothing to add and goes on; that is the only loop guard, and it also covers an update restart. A system with no Wayland library keeps the AppImage's copies, which is why this is done at start rather than by leaving the libraries out of the AppImage. A failed exec prints one line and the window goes on with the bundled copies. `FORMSCULPT_BUNDLED_WAYLAND=1` turns it off. The deb and rpm use the system's libraries and the Flatpak its runtime's; none of them sets APPDIR. The file is FormVis's `src-tauri/src/system_wayland.rs` (2.10.1) with formsculpt's names. Checked: `cargo check` clean; a throwaway program built from this file, run with a fake APPDIR, started once more with all four system paths in LD_PRELOAD, kept arguments with spaces, did nothing without APPDIR or with the opt-out, kept the person's own preload of libwayland-client and added only the other three, and added only libwayland-client when that was the only one bundled. Not run on a real Wayland desktop here.

## formsculpt 1.37.0 · the Form suite

### windows/hooks.nsh, tauri.conf.json · the installer ends a running engine first
- refers-to: windows/hooks.nsh (new) :: NSIS_HOOK_PREINSTALL, NSIS_HOOK_PREUNINSTALL; tauri.conf.json :: bundle.windows.nsis.installerHooks
- kind: fix
- logged: v1.37.0 · 2026-12-11
The Windows installer replaced `formsculpt-engine.exe` while an engine from the running app (or one left behind) still held it open, and stopped with a file-in-use error. Both hooks now run `"$SYSDIR\taskkill.exe" /F /T /IM formsculpt-engine.exe` (the sidecar's name in `externalBin`, the triple dropped by the bundler), discard the exit code (none running is fine) and wait 800 ms for Windows to release the file, before installing and before uninstalling. Not run on Windows here.

### src/desktop_entry.rs, src/main.rs, build.rs, capabilities/engine-page.json · the AppImage in the applications menu
- refers-to: src/desktop_entry.rs (new) :: Spec, Outcome, DesktopEntry, sync, status, set_enabled; src/main.rs :: DESKTOP, desktop_entry_status, desktop_entry_set, main (manage, setup); build.rs; capabilities/engine-page.json; permissions/autogenerated/desktop_entry_*.toml
- kind: feat
- logged: v1.37.0 · 2026-12-11
`desktop_entry.rs` is the family's file, copied whole. On Linux, in `setup` (after `system_wayland` has restarted the process when it needs to, which happens first in `main`), `sync` writes `~/.local/share/applications/ai.nodemode.formsculpt.desktop` when the app runs as an AppImage (`APPIMAGE` set): Exec and TryExec on the AppImage's path, the AppImage's hicolor icons copied as `ai.nodemode.formsculpt.png`, StartupWMClass from the program's file name, categories `Graphics;3DGraphics;`, and `update-desktop-database` run when present. An unchanged entry is kept; a moved AppImage updates it. The deb, rpm and a run from source set no `APPIMAGE`, so nothing is written there. The outcome is kept for the window, which asks `desktop_entry_status` once at start; `desktop_entry_set(on)` removes the entry and icons and writes `desktop-entry-off` in the config folder, or clears it and writes them again. On macOS and Windows both commands answer `{ outcome: "none", appimage: false, enabled: false, path: "" }`. The commands are declared in `build.rs` and allowed to the engine page. Checked: `cargo check --locked` clean on Linux; not run as a real AppImage here.

### src/ui_scale.rs, src/main.rs, build.rs, capabilities/engine-page.json · the interface scale is the window's page zoom
- refers-to: src/ui_scale.rs (new) :: saved, apply, ui_scale_get, ui_scale_set; src/main.rs :: open_main (on_page_load), invoke_handler; build.rs; capabilities/engine-page.json; permissions/autogenerated/ui_scale_*.toml
- kind: feat
- logged: v1.37.0 · 2026-12-11
`ui_scale.rs` is the family's file, copied whole. The scale (0.5 to 2) is kept in `ui-scale.json` in the app's config folder and set as the web view's own zoom, so text stays sharp and each monitor's system scaling still applies on top. The main window's `on_page_load` handler (the one that places the macOS traffic lights) now calls `ui_scale::apply` first on every load event, so the page starts at the kept zoom and a reload keeps it; the splash is not zoomed. `ui_scale_get` and `ui_scale_set` are declared in `build.rs` and allowed to the engine page with `core:webview:allow-set-webview-zoom`; `ui_scale_set` writes the file and zooms every web view window.

### src/titlebar.rs, src/main.rs, build.rs, capabilities/engine-page.json · formsculpt's own titlebar
- refers-to: src/titlebar.rs (new) :: desktop_titlebar, decorated, mode, titlebar_get, titlebar_set; src/main.rs :: open_main (decorations, initialization_script)
- kind: feat
- logged: v1.42.0 · 2026-12-15
On Linux and Windows the main window is built with `decorations(false)` and the page draws the titlebar; macOS keeps its overlay title bar. The Linux choice "Use the desktop's titlebar" is kept in `titlebar.json` in the app's config folder and read when the window is built, so the first frame already has the right frame; `titlebar_set` writes it and switches decorations on the open window. The initialization script tells the page the mode (`__FORMSCULPT_TITLEBAR__`) on the engine's origin only, beside the window key. The engine page may minimise, close and start a resize drag, besides the two new commands.

### src/window_store.rs, src/main.rs, build.rs, capabilities/engine-page.json · the window's settings survive another engine port
- refers-to: src/window_store.rs (new) :: script, window_store_set; src/main.rs :: open_main, invoke_handler
- kind: fix
- logged: v1.58.0 · 2026-12-21
The web view keeps localStorage per address, port included, so when another program held 8260 the theme, the panel sizes and the dock tour's flag were gone. `window_store.rs` is FormPath's: it keeps a copy in `window-store.json` in the app's config folder and puts it back before any page script. One change: the copy is made when the window is built, so a reload would have put older values over newer ones; it is now put back once per window session. No key or token is in that storage (the window key is in sessionStorage).

### src/packaged.rs, src/main.rs · `formsculpt worker` is handed to the engine
- refers-to: src/packaged.rs (new) :: command_line, hand_over, run; src/main.rs :: main
- kind: feat
- logged: v1.62.0 · 2027-01-01
The worker (backend log, 1.62.0) is a word of the engine program, which another program can start directly in the deb, the macOS bundle and the Windows folder. In an AppImage only the app's own program can be reached, so that one takes the word too, as FormFabric's `packaged.rs` does. It runs before the splash, the single-instance check and the Wayland restart, so an open window never hears of it. On Linux and macOS it becomes the engine (`exec`), keeping the process id and the parent; on Windows it waits for the engine and returns its exit code. Any other first argument goes on as before.
