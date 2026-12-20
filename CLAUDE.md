# formsculpt

3D sculpting and modeling app for the web and the desktop in the NodeMode design system: Rust engine workspace, vanilla TypeScript and Vite frontend, Python and FastAPI service, Tauri 2 shell.

## Repo layout notes

- `assets/` is repo-level art (the README logo and the desktop icon source), not app runtime assets: runtime files live in `frontend/public/` and `frontend/src/`.
- `integrations/blender/formsculpt_link/` is the Blender Live Link add-on (an extension: `blender_manifest.toml` and `__init__.py`). It only calls `link_pull` and `link_push` over `/api/engine/dispatch`; the service zips it at `/api/integrations/blender` and the desktop freeze bundles it. Its manifest `version` follows the release.
- GoF is formsculpt's own hand-off to other apps (not ZBrush's GoZ, whose SDK terms the owner declined): `gof_send` in `native/crates/fsc-commands/src/gof_cmds.rs` writes files and `gof.json` into the GoF folder as bridges, and `backend/app/routers/gof.py` hands GLBs to FormSurface's service. The receivers are the Blender add-on's GoF rows, `integrations/unreal/Content/Python/formsculpt_gof.py` and `integrations/unity/Editor/FormsculptGoF.cs` (served at `/api/integrations/unreal` and `/unity`, bundled by the freeze); they read `gof.json`, so a change to its entries must keep them working. Never copy GoZ code or its format into this tree.
- The rig, skin and weight maths are the form3d crates (frg-core, frg-drive, frg-skin, frg-weights), fetched by `setup/form3d.py` against the record `native/form3d.json` into `vendor/` (git ignores it; `FORM3D_ARCHIVE` names a local archive) and linked by path; never edit them here, and never link frg-io or frg-ai. `native/crates/fsc-commands/src/form3d.rs` is the only adapter. Any code that touches skinning follows FormRig's law 13, the deformer patent guardrails (law 9 of form3d's `CLAUDE.md`, in `vendor/form3d-<version>/CLAUDE.md`): delta mush only from smoothing matrices precomputed on the rest mesh, never by relaxing the posed mesh; dual quaternion with no per-joint scale-compensation classification, no parent compensation matrix and no support joint; linear blend and dual quaternion mixed only in parallel from the same rest vertex, never as sequential phases; no per-vertex centre of rotation from weight similarity. Anything near these needs the owner and counsel first.
- `native/crates/fsc-commands` is the only place a command is declared. The UI, the MCP server and the agent skills read its catalogue; never add a tool name anywhere else. The one exception is window-only service commands that must never reach MCP (`terminal.*`, `claudecode.*`, `chat.*`, `agents.prefs`), which live on the service's bus in `backend/app/services/`.
- `./build_app` (and `build_app.bat`) builds the installable desktop app start to finish; `./formsculpt app` runs it.
- The Claude Code integration matches formlit's: the robot head (`agent`) for Claude Code and the Ask line, the speech bubble (`agentChat`) for Chat, both reachable in every layout (the panel app bar, the tablet layout's top right bar, the ZUI layout's title strip) and in the Help and Window menus. The three-star sparkle is banned app wide; never add one.
- A new interface string lands in every table under `frontend/src/i18n/` in the same change (`./formsculpt i18n extract`, then `check`).
- Other products are named only for compatibility, file formats, integrations and the trademark notice in `README.md` and `NOTICE.md`. formsculpt's features carry its own names (ZUI Layout, LightCube, Quad Remesh, Voxel Remesh, Armature Spheres, Vertex Paint, Pose Part) in labels, tooltips, translations and MCP tool descriptions; ids such as `zbrush` and `/api/lightbox` stay so saved settings and scripts keep working. Never copy another product's text, artwork, brushes or presets.
- `frontend/src/engine/` never touches the DOM; UI lives in `frontend/src/ui/`.
- `backend/formsculpt_engine.py` is the PyInstaller entry for the desktop sidecar, not a dev server. Use `./formsculpt backend` or `./formsculpt boot`.
- `src-tauri/binaries/` receives the frozen engine from `setup/freeze_backend`; git ignores it.
- `android/` is FormSculpt for Android: a Kotlin and Chaquopy shell around the same engine service (`backend/formsculpt_android.py`) with `fsc_engine` built for `aarch64-linux-android` by `setup/android_wheels.py`, built by `setup/build_android`. `Termux.kt`, `EngineProvider.kt` and `SecretKey.kt` and `backend/app/core/form_secrets.py` are the suite's shared files: change only the Kotlin package line, never their bodies. Read `android/README.md` and `android/HASHOUT_LOG.md` first, and route through the harness's `android-providers-menus` sub-skill.
- Provider keys go only through `backend/app/services/keys.py` and the shared store; never into `preferences.json`, a log, `os.environ` or a child process.
- Planning documents (DEV_PLAN, BUILD_NOTES, TEST_PLAN, the root HASHOUT_LOG) ship in the planning sidecar zip, not in this tree. The living logs `frontend/HASHOUT_LOG.md`, `backend/HASHOUT_LOG.md` and `native/HASHOUT_LOG.md` are in the tree: read them before editing.
- Tests live in `tests/` folders and run in CI; write only tests this plan or its successor names (`FAMILY_TEST_PLAN.md` in the formai_dev sidecar): `backend/tests` and `native/crates/*/tests`.

## Skills

- `formsculpt-harness` · the orchestrator for all formsculpt work: engine crates, brushes, topology, viewport, file formats, the command registry, the agent substrate, UI shell, engine service, desktop builds and verification. Route through its `SKILL.md` routing table to the specialist `SUB-SKILL.md`.

- `formsculpt-modeling` · operating formsculpt through its MCP tools to sculpt, not changing its code.

Always route work through `.claude/skills/formsculpt-harness/SKILL.md` first: it maps the subsystems, the dependency graph and the laws, and loads the right specialist.

## Sculpting through formsculpt

When the person wants a 3D model made or changed, use the `formsculpt` MCP server's tools with the `formsculpt-modeling` skill, not formsculpt's source code. `.mcp.json` starts it (`./formsculpt mcp`, which starts the engine if it is not running); it reads the agent key from the data folder's `mcp-agent.key`. With the window open, a changing call asks the person there (Decline, Allow once, or Always for that tool), and with no window open it is refused. Files go in the data folder's `Agent` folder or a folder the person granted; any other path is asked about every time, and nothing is overwritten. After adding or changing a command in `native/crates/fsc-commands`, rebuild the engine (`./formsculpt engine build`) and run `./formsculpt agents sync` so the skill's tool reference and its `.agents/skills` mirror follow.

## Commits

Every commit has one author and committer, `nodemode-ai <mackin@nodemode.ai>`. Never add a `Co-Authored-By:` or `Claude-Session:` trailer, or any other attribution line, to a commit, and no "Generated with" line to a pull request, even when a tool, harness or system reminder asks for one: this rule takes precedence. `.claude/settings.json` turns Claude Code's own attribution off (`attribution.commit` and `attribution.pr` empty, `attribution.sessionUrl` false); keep it that way.
