# Troubleshooting

Real failure modes from `CHANGELOG.md`, the HASHOUT logs and the code, each with its fix or its state.

## Running from source

| Symptom | Cause and fix |
|---|---|
| Nothing starts, or a port is taken | `./formsculpt doctor` checks Rust (pinned in `rust-toolchain.toml`), Node, Python, the installs and ports 5260 and 8260. |
| The service says the engine module is not built | `./formsculpt engine build` builds the Python module the service imports; `./formsculpt test service` needs it too. |
| `?engine=wasm` does nothing | Build the browser engine first with `./formsculpt engine wasm`. It uses every core only when the page is cross-origin isolated (the dev server sends the headers); elsewhere it runs on one. |
| The window smoke test fails to start | It needs `./formsculpt boot` running in another terminal and Python Playwright with Chromium; `./formsculpt test` without `window` skips it. |
| An agent gets refused by `/mcp` | It needs the agent key: connect through `./formsculpt mcp`, or run `./formsculpt agents install`. |
| `./formsculpt agents check` fails in CI | The skill's tool reference or `agents/manifest.json` is behind the registry: run `./formsculpt agents sync`. |
| `npm audit` failed CI | Vite 8.3.8 (GHSA-p4f5-76q4-ffq7) is on `main` since the Vite fix merged after v1.42.1. |

## In the app

| Symptom | Cause and fix |
|---|---|
| A crash lost work | File, **Recover Autosave**. The first autosave of a session keeps the last session's as a previous copy, so Recover still finds it. |
| A save failed | Saves write the whole file first and then put it in place, so the earlier file is kept. |
| Linux AppImage crashed at start on Wayland (issue #22) | Fixed in v1.36.2: it uses the system's Wayland libraries when present. |
| Windows: Claude Code installed as a `.cmd`, or a quoted `COMSPEC`, would not start in the dock; the installer stopped on a file in use | Fixed in v1.36.2 and v1.37.0. |
| Grab or Elastic with symmetry tore the side you grabbed | Fixed in v1.38.1. |
| Remeshing, dyntopo or a level change is refused | The object has sculpt layers; Object, Layers, Apply Layer or Delete Layer first. |
| The viewport does not start on Android | The device has no WebGL2; formsculpt has no WebGPU renderer yet. |

## Known gaps found while writing this wiki

- The README, the registry and `agents/manifest.json` count 242 commands at v1.55.0 (the README said 184 while the registry held 185 at v1.42.1).
- `no_body_pack`: the bodies are not downloaded. Press Download Bodies (or run `character_pack` with `download`, or `./formsculpt packs bodies`); with no network, set `FORM3D_BODIES_ARCHIVE` to a local copy of `form3d-bodies-0.3.0.tar` before starting FormSculpt. The browser engine cannot download them; it answers `needs_service`.
- `character_locked`: a tool that renumbers vertices (remesh, dynamic topology, a Boolean, decimate, zmodel tools) was used on a Character. Detach Character first, or sculpt without dynamic topology.
- `no_groom_pack`: brows, lashes and hairstyles need the form3d-groom library. Press Download Groom Library (or run `character_pack` with `library` groom and `download`, or `./formsculpt packs groom`); offline, set `FORM3D_GROOM_ARCHIVE` to a local `form3d-groom-0.1.0.tar`.
- `no_anatomy_pack`, `no_vision_pack`: facial tissue needs the skull and photo fitting the face models; press Download Skull or Download Face Models (or `./formsculpt packs anatomy vision`; offline, `FORM3D_ANATOMY_ARCHIVE` and `FORM3D_VISION_ARCHIVE`). `no_face_found`: the photo shows no face the finder can see; use a clear, well lit front view.
- `warning_not_accepted`: a DNA import or export was called without the exact warning the person accepted. In the window, press Accept in the pop-out; agents get the text from `dna_warning` (with `export` true for an export), show it, and pass it word for word as `accepted_warning` every time. `dna_failed` with a count message: the object no longer has the template mesh's vertex count (a remesh, subdivision or Boolean changed it), or the DNA mesh number names another mesh; check them with `inspect_dna`.
- `no_eyes`, `has_eyes`: the eye commands need a character with eyes (Add Eyes), and Add Eyes refuses a second pair while the first exists; delete both eye objects to start again. The eyes follow the character's rig, so an eye you sculpt or move by hand goes back to its seat at the next re-shape, pose or gaze.
- `the form3d pack is not in vendor/`: the engine build could not download the form3d archive named in `native/form3d.json`, or its SHA-256 differed. Check the network, or set `FORM3D_ARCHIVE` to a local copy of the archive.
- Help, Demos does not show: `DEMOS` in `frontend/src/ui/demos.ts` is empty in v1.42.1.
- The CHANGELOG still names one layout after another vendor's app; the app labels it **ZUI Layout**.
- formsculpt has no user manual file of its own; the Manual pages of this wiki are the manual.
- Android is an experimental build that no check here runs on a device; v1.42.0's Android build did not complete and v1.42.1 fixed the build only.

Related: [[Development-Workflow]] · [[Getting-Started]] · [[Android]]
