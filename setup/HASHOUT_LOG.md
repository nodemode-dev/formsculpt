# setup HASHOUT_LOG

Living log for the launcher's packaging scripts. Entries are anchored by file and symbol, and removed code is quoted in full.

## formsculpt 1.24.0 · a Windows engine with no console window

### freeze_backend, ../formsculpt.bat :freeze · `--noconsole` on Windows unless FSC_ENGINE_WINDOWED=0
- refers-to: setup/freeze_backend :: pyinstaller; formsculpt.bat :: :freeze
- kind: rationale
- logged: v1.24.0 · 2026-11-20
The owner's decision for every app: a Windows engine is packaged with no console window. `freeze_backend` gives PyInstaller `--noconsole` when `fs_os` says windows and `FSC_ENGINE_WINDOWED` is not `0`; the release build runs this bash script in Git Bash, so this is the path that makes the shipped engine. Its twin, the `:freeze` section of `formsculpt.bat`, does the same through `FSC_CONSOLE` (empty when `FSC_ENGINE_WINDOWED=0`; `setlocal` keeps it inside the script). The engine's entry file replaces missing standard streams before anything else (backend log, 1.23.0), so a windowed engine and its `--selfcheck` still run. Checked here with `bash -n` and by reading the `.bat`; no Windows build has shown it.

## formsculpt 1.25.0 · the shared panel 2.2.1

### agents.py · the check names the panel version it expects
- refers-to: setup/agents.py :: DOCK_VERSION, check
- kind: rationale
- logged: v1.25.0 · 2026-11-20
`./formsculpt agents check` already compared every file of `frontend/src/dock` with the hashes in its `MANIFEST.json`; a folder copied whole from an older or newer release passed that, since its manifest matches its own files. It now also says when the manifest's version is not `DOCK_VERSION` (2.2.1, FormFabric's shape), so the app and the module it was built for cannot drift apart unseen. The CI's engine job runs this check (workflow, same version).

## formsculpt 1.38.0 · the dock's own English in strings.json, Grok in agents install

### i18n.py · the dock is read from its STRINGS table
- refers-to: setup/i18n.py :: DOCK, DOCK_TABLE, DOCK_ENTRY, dock_strings, extract
- kind: rationale
- logged: v1.38.0 · 2026-12-11
`./formsculpt i18n extract` ran its patterns over `frontend/src/dock` like any other folder. There `title:` and `label:` hold key names (`tour.ts` steps name `tourAskTitle`, `chat.ts` modes `modeAsk`), so eleven key names went into `strings.json` as interface text, while the dock's sentences, which it passes to the app's `t()` as `STRINGS` values, were missed. Since the shared dock arrived (1.22.0) `strings.json` had been kept by hand around that, and it held four strings no code shows any longer (Small and Large from the old panel size, and two dock sentences with `{noun}` already filled in). The extractor now skips every file under `src/dock` and adds the values of `export const STRINGS = { ... } as const;` in `dock/strings.ts`, as written, `{placeholders}` included, which is the English the adapter's `t: (_key, english) => t(english)` looks up. It stops with a message when that table is not found, since a silent miss would drop the dock's 98 entries. `strings.json` was then written by the extractor; a second run changes nothing. 77 of those sentences have no row in the language tables yet, so `i18n check` shows 1513 of 1590.

### agents.py · Grok Build as the fifth install target
- refers-to: setup/agents.py :: grok_spans, install_grok, install (targets), main (usage)
- kind: rationale
- logged: v1.38.0 · 2026-12-11
Grok Build reads its user-level MCP servers from `~/.grok/config.toml` (`$GROK_HOME/config.toml` when GROK_HOME is set), one `[mcp_servers.<name>]` table each with `command`, `args`, `env` and `enabled` (xai-org/grok-build, `07-mcp-servers.md`). `install_grok` reads the file with `tomllib`, writes nothing when it cannot be read or `mcp_servers` is not a table, when formsculpt's entry is already the one it would write, or when a `formsculpt` server runs something other than the launcher with `mcp` (`ours`). Otherwise it cuts out only formsculpt's own table and its sub-tables (`[mcp_servers.formsculpt.env]`) by their header lines and puts its four lines where the first one stood, or appends them; every other line stays byte for byte. Before writing it parses the result and compares it with the file's data plus the new entry, so an entry kept as an inline table under `[mcp_servers]`, or a header the line scan misreads, leaves the file alone with a message instead of breaking it. The file is backed up to `config.toml.bak` and written through a `.part` file and `os.replace`, as `write_json` does for Cursor and Antigravity. Like the other four, there is no uninstall or status. Shape taken from formlit's 0.59.0 `install_grok`. Checked by hand on scratch homes: a new file, a second run, a file with other tables and an old formsculpt entry with an env table, a foreign formsculpt server, the inline form, unreadable TOML, GROK_HOME and `--dry-run`.

## formsculpt 1.43.0 · the form3d pack

### form3d.py, lib.sh fs_form3d · fetched, checked, unpacked before cargo
- refers-to: setup/form3d.py :: main, unpack, installed; setup/lib.sh :: fs_form3d; setup/{engine_build,engine_check,engine_wasm,engine_wasm64,engine_pgo,bench,run_tests}; setup/android_wheels.py :: build; formsculpt.bat :: :engine, :enginecheck, :enginewasm; .github/workflows/ci.yml :: engine, test
- kind: rationale
- logged: v1.43.0 · 2026-12-20
The rig crates come from form3d, which formai-binaries publishes as an uncompressed, reproducible tar plus a record. `native/form3d.json` is that record copied unchanged; `form3d.py` reads its `version`, `asset`, `url` and `sha256`, downloads the asset (or takes `FORM3D_ARCHIVE`, a local copy for a version not yet published, still hashed), refuses any SHA-256 that differs, refuses any tar entry outside the one top folder `form3d-<version>/` or that is not a plain file or folder, extracts with the `data` filter into a staging folder under `vendor/` and moves it to `vendor/form3d-<version>/`, so a broken run never leaves half a pack. `.form3d-sha256` in that folder makes a second run a no-op until the record changes. `vendor/` sits beside `native/`, so cargo never folds the pack's own workspace into the engine's (the `exclude` entry says so too). Every script that runs cargo on `native/` calls `fs_form3d` first, the `.bat` runs the same script, the Android wheel build runs it before maturin, and CI's engine and test jobs run it as a step of their own. Checked here with the archive from formai-binaries: one run unpacked 125 files, a second did nothing.

## formsculpt 1.45.0 · form3d 0.9.0 and the bodies pack

### native/form3d.json, native/Cargo.toml · the pin moves to 0.9.0 in one step
- refers-to: native/form3d.json; native/Cargo.toml :: workspace.dependencies; native/crates/fsc-commands/Cargo.toml
- kind: rationale
- logged: v1.45.0 · 2026-12-20
The character round pins the newest form3d pack that has every crate a version needs. 0.9.0 is the newest packed now and carries frg-body, frg-measure, frg-layers and frg-facesolve, which 1.45.0 to 1.48.0 need, so the pin moves once here and stays until a version needs a later pack (1.49.0's eye materials are frg-look, form3d 0.11.0). The record is the packed one byte for byte (compared with `cmp`); the four crates already linked keep their versions (0.17.1) and their behaviour, and only the path folder changes. Crates are added to the workspace table in the version that first links them, so a build links only what it uses: form3d-view (and with it wgpu) and frg-pose stay out, and with them the MHR limits file.

### form3d_data.py, backend/app/services/packs.py · data packs fetched on request into the data folder
- refers-to: setup/form3d_data.py :: main, RECORDS; backend/app/services/packs.py :: fetch, installed, folder, archive_env; formsculpt :: packs; formsculpt.bat :: :packs
- kind: rationale
- logged: v1.45.0 · 2026-12-20
The bodies are 144 MB and only a person who makes a character needs them, so unlike the form3d source pack they are not fetched before cargo and never sit in `vendor/`: they go to `packs/<library>-<version>/` in the data folder (`FSC_PACKS`, else `FSC_DATA_DIR` or `~/Formsculpt`), which is where the engine looks. The fetch is the same as form3d.py's (record's URL or `<LIBRARY>_ARCHIVE` for a local copy, SHA-256 refused when it differs, entries outside the one top folder refused, the `data` filter, a staging folder then one rename), written once in the service's `packs.py` so the frozen engine has it; `form3d_data.py` is the command line's way in and imports it. The stamp is `.pack-sha256`. Checked here with the packed archive through `FORM3D_BODIES_ARCHIVE`: one run unpacked the pack into a scratch data folder, a second did nothing.

## formsculpt 1.49.0 · form3d 0.13.0

### native/form3d.json, native/Cargo.toml · the pin moves to 0.13.0
- refers-to: native/form3d.json; native/Cargo.toml :: workspace.dependencies; native/crates/fsc-commands/Cargo.toml; NOTICE.md
- kind: rationale
- logged: v1.49.0 · 2026-12-20
The eyes need frg-look (form3d 0.11.0) and frg-face's eye motion; 1.50.0 to 1.54.0 need frg-mouth, frg-groom, frg-hairsim, frg-tissue, frg-photofit and frg-toon, which 0.13.0 carries, so the pin moves once more to the newest packed version and stays there until 1.55.0, which the brief pins to 0.14.0. The record is the packed one byte for byte (compared with `cmp`). The crates already linked keep their versions and behaviour (frg-body 0.5.0, frg-measure 0.5.0, frg-layers 0.6.0, frg-facesolve 0.8.0, FormRig's 0.17.1); frg-face (already built under frg-facesolve) and frg-look are added to the workspace table and to fsc-commands now. Neither brings a crates.io dependency the lock did not already have (glam, serde, serde_json), so `THIRD-PARTY-NOTICES.txt` does not change; `setup/notices.py --check` agrees.

## formsculpt 1.50.0 · the groom library

### form3d_data.py, engine.py _fetch_pack, character_cmds.rs record_of · a second data pack fetched on request
- refers-to: native/form3d-groom.json; setup/form3d_data.py :: RECORDS; backend/app/services/engine.py :: _fetch_pack, dispatch; native/crates/fsc-commands/src/character_cmds.rs :: record_of, read_groom, pack; formsculpt :: usage; formsculpt.bat :: usage
- kind: rationale
- logged: v1.50.0 · 2026-12-20
Brows and lashes (and, from 1.52.0, hairstyles) are styles in form3d-groom, a 100 KB data pack of `.fgroom` recipes, so they are fetched exactly like the bodies: the record is the packed one byte for byte (`cmp`), the engine carries it, `character_pack` takes `library` (bodies by default, or groom) and the service downloads the one named, `./formsculpt packs groom` does the same from a terminal and `FORM3D_GROOM_ARCHIVE` installs a local copy. Nothing is fetched before someone asks. Checked here with the packed archive through `FORM3D_GROOM_ARCHIVE` into a scratch data folder.

## formsculpt 1.53.0 · form3d 0.14.0

### native/form3d.json, native/Cargo.toml · the pin moves to 0.14.0 for the Alembic writer
- refers-to: native/form3d.json; native/Cargo.toml :: workspace.dependencies; native/crates/fsc-commands/Cargo.toml; NOTICE.md
- kind: rationale
- logged: v1.53.0 · 2026-12-20
The hair exports of 1.53.0 need form3d-export's Alembic (Ogawa) writer and its hair curves, which arrived in form3d 0.14.0, now packed; it is also the pin the round ends on, so the pin moves here rather than at 1.55.0 (the 1.49.0 entry expected 1.55.0). The record is the packed one byte for byte (`cmp`; it differs from 0.13.0's only in version, archive, form3d-export and form3d-view versions, source commit and the pack's NOTICE hash), and every crate already linked keeps its version. frg-hairsim and form3d-export are added; form3d-export brings frg-pose and frg-motion, so frg-pose's MHR joint limits are now compiled in and NOTICE.md carries their notice and change list as form3d's notice asks. No crates.io dependency is new (the lock adds only the four path crates), so `THIRD-PARTY-NOTICES.txt` is unchanged and `setup/notices.py --check` passes.

## formsculpt 1.54.0 · the anatomy and vision packs

### form3d_data.py RECORDS, character_cmds.rs record_of, read_pack · two more data packs on request
- refers-to: native/form3d-anatomy.json; native/form3d-vision.json; setup/form3d_data.py :: RECORDS; native/crates/fsc-commands/src/character_cmds.rs :: record_of, read_pack, pack_schema, pack; formsculpt; formsculpt.bat; frontend/src/ui/app-dialogs.ts :: AboutDialog
- kind: rationale
- logged: v1.54.0 · 2026-12-20
Facial tissue needs the form3d-anatomy skull (BodyParts3D, CC BY 4.0, 620 KB) and photo fitting the form3d-vision models (MediaPipe, Apache-2.0, 1.5 MB). Both are fetched exactly like the bodies and the groom library: records copied byte for byte (`cmp`), carried by the engine, downloaded by the service only when the person asks (or `./formsculpt packs anatomy vision`, or `FORM3D_ANATOMY_ARCHIVE` and `FORM3D_VISION_ARCHIVE`), unpacked into the data folder's `packs/`. The skull's licence asks for its credit wherever it is used, so About shows the BodyParts3D credit line while the pack is on the computer; the dialog opens once that is known, so nothing moves after it shows.

### form3d_data.py main, packs.py remove, engine.py _remove_pack · four more packs, listed and removable
- refers-to: native/form3d-basemeshes.json; native/form3d-poses.json; native/form3d-gnm.json; native/form3d-ellie.json; setup/form3d_data.py :: RECORDS, main; backend/app/services/packs.py :: remove; backend/app/services/engine.py :: _remove_pack, dispatch
- kind: rationale
- logged: v1.57.0 · 2026-12-22
1. The base meshes (57 MB), poses (220 KB), GNM Head (104 MB) and Ellie (166 MB) are packs like the others: records copied byte for byte, fetched only when asked, checked by SHA-256.
2. With no name `packs` used to fetch every pack. That was 146 MB and would now be 470, so with no name it lists them and fetches nothing.
3. Packs can be removed (`packs remove NAME`, character_pack with remove): the service deletes every stamped version of the pack, so an older one left by an update goes too. What the engine has read stays in memory until it restarts.
4. 1.57.1: form3d-basemeshes 0.1.0 was withdrawn, because its stylized female has no base layer. `WITHDRAWN` names it, and the service deletes a stamped copy when it starts, as `./formsculpt packs` does. Other older versions are left alone: an older FormSculpt on the same data folder may still read them.

## formsculpt 1.58.0 · a one-folder Windows engine, `run mcp`, and the Linux mirrors

### freeze_backend, desktop_dev, clean, ../formsculpt.bat, ../build_app.bat · the Windows engine is a folder
- refers-to: setup/freeze_backend; setup/desktop_dev; setup/clean; formsculpt.bat :: :freeze, :desktopdev, :clean; build_app.bat; src-tauri/tauri.windows.conf.json (new)
- kind: fix
- logged: v1.58.0 · 2026-12-21
A `--onefile` engine unpacks itself into %TEMP% at every start and antivirus can hold it past the window's 90 seconds. On Windows all three freeze paths (the release build runs the bash one in Git Bash) use `--onedir --contents-directory formsculpt-engine-files`, run `--selfcheck` in the folder, and copy the program and the folder into `src-tauri/binaries`; `tauri.windows.conf.json` packs the folder beside the engine. Linux and macOS stay one file. `setup/mcp_stdio.py` and keyring's backends are packed on every system. No Windows build was made here.

### agents.py, mcp_stdio.py, ../formsculpt, ../.github/workflows/ci.yml · one MCP command, and faster packages in CI
- refers-to: setup/agents.py :: commands_text, launch, manifest_text, sync; setup/mcp_stdio.py :: check; formsculpt; formsculpt.bat :: :runmcp; .github/workflows/ci.yml :: window, desktop-shell
- kind: feat
- logged: v1.58.0 · 2026-12-21
The launchers take `run mcp` beside `mcp` and `--mcp`; `--check` runs the engine's own check. `agents/manifest.json` gains `mcp.launch`, read from `externalBin`, the engine's entry and `engine_start.MCP_WORDS`, and `agents check` fails when they part. The CI's Apt mirror step deleted the fastest mirror and pinned a slow one; formcompiler's `linux-packages` action measures them and keeps packages and Playwright's browser between runs.
