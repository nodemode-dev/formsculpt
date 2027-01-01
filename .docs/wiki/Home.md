# formsculpt

formsculpt is the 3D sculpting and modeling app of the form family. A Rust engine (one Cargo workspace in `native/`) does the sculpting, remeshing, UVs, painting, baking and path rendering, and one registry of commands (256 in `native/crates/fsc-commands/` and `agents/manifest.json` at v1.62.0) drives everything: the menus, the panels, the keyboard, the Assistant and an MCP server for agents. A vanilla TypeScript window draws the scene in a WebGL2 viewport; a FastAPI engine service on 127.0.0.1 runs the engine and keeps the sculpt library, or the engine runs in the browser as WebAssembly with no service at all. A Tauri 2 shell makes it a desktop app, and a Kotlin and Chaquopy shell makes it an Android app. No account, no upload: scenes stay on your machine.

**Current version:** v1.62.0 · **Stack:** Rust (engine, WebAssembly and a Python module), vanilla TypeScript and Vite with WebGL2, Python 3.12 and FastAPI, Tauri 2, Kotlin and Chaquopy on Android · **Platforms:** macOS, Windows, Linux, Android (experimental), web (from source, with or without the service)

## Status at a glance

| Area | State |
|---|---|
| Desktop app on macOS, Windows and Linux | Stable, released through formcompiler |
| Sculpt brushes, masks, face groups, dyntopo, multires, voxel and quad remesh, booleans | Stable, covered by the engine suites |
| UVs, vertex and texture paint, paint layers, map baking, path render | Working |
| Symmetry guides, surface cursor, brush reach (v1.39.0 to v1.41.0) | Working |
| FormMaterials, 3,000 material presets (v1.61.0) | Working; not run on macOS, Windows or a graphics card |
| Browser engine (WebAssembly, `?engine=wasm`) | Working from source; built by `./formsculpt engine wasm` |
| Agents over MCP, terminal dock, Assistant and providers (v1.42.0) | Working on the desktop |
| The worker, the engine with no window for another program to use (v1.62.0) | Working; run on Linux from source and frozen, not on macOS or Windows · see [[Worker]] |
| Android APK (v1.42.0, build fixed in v1.42.1) | **Experimental**: built by formcompiler's extra, not run on a device by any check here · see [[Android]] |
| Bridges to other apps (GoF, Blender, Unity, Unreal, Substance Painter) | Working where the other app is installed; `integrations/` holds the add-ons |
| Tests | Engine suites, a service suite and a browser smoke test, run by `./formsculpt test` and CI |

## Where to go

- **Using the app:** [[User-Manual]], then [[Manual-Workspace]] · [[Manual-Sculpting]] · [[Manual-Masks-Groups-and-Topology]] · [[Manual-Objects-and-Building]] · [[Manual-Paint-UVs-and-Render]] · [[Manual-Files-and-Bridges]] · [[Manual-Menus-and-Shortcuts]] · [[Manual-Preferences-and-Layouts]] · [[Manual-Assistant-and-Agents]] · [[Manual-Desktop-and-Android]]
- **Getting it running:** [[Getting-Started]]
- **How it is built:** [[Architecture]], then [[Engine-and-Commands]], [[Window-and-Viewport]], [[Engine-Service]], [[Agents-and-MCP]], [[Worker]], [[Desktop]] and [[Android]]
- **Changing it:** [[Development-Workflow]], [[Releasing]], `.docs/BRANCHING.md`
- **Something broke:** [[Troubleshooting]]

## Editing this wiki

The source of truth is `.docs/wiki/` in this repository. Edit the pages there on a `docs/*` branch (or with the code they describe) and merge through a pull request. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes the folder to the GitHub wiki on every push to `main` that touches it, and can be run by hand. Direct edits in the GitHub wiki UI are overwritten by the next publish. The GitHub wiki must have one page created by hand once before the first publish; until then the workflow stops and says so.

Formatting rules for every page: no emoji, and no em dash (use the interpunct `·`, a comma, a colon or parentheses). Versions are written `v1.42.1`, times in US Eastern.
