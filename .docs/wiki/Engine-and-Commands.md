# Engine and commands

The engine is one Cargo workspace in `native/`: crates for the mesh, sculpting, topology, paint and files, and `fsc-commands`, the registry every caller goes through. The same crates build three ways: a Python module for the engine service (`fsc-py`), a WebAssembly module for the window with no service (`fsc-wasm`), and native test and benchmark binaries.

## Layout

| Path | What lives there |
|---|---|
| `native/Cargo.toml` | The workspace and its `[workspace.package] version` (a version site) |
| `native/crates/fsc-core/` | The scene, meshes, multires levels, sculpt and paint layers, textures, selection, primitives, curves, the BVH |
| `native/crates/fsc-sculpt/` | Brushes (`native/crates/fsc-sculpt/src/brush.rs`), strokes, symmetry, alphas, noise and VDM |
| `native/crates/fsc-topo/` | Dyntopo, voxel, quad and field remeshing, decimation, subdivision, exact cuts, deforms, holes, edge loops, retopology patches, ZModeler, 3D text and sweeps |
| `native/crates/fsc-paint/` | UV charts and unwrapping, map baking, the path renderer with its denoiser and tone mapping, image encoding |
| `native/crates/fsc-io/` | Mesh formats (`native/crates/fsc-io/src/formats.rs`, glTF, FBX, USD) and the `.fsc` project |
| `native/crates/fsc-commands/` | The command registry (`COMMANDS` in `native/crates/fsc-commands/src/lib.rs`, plus one file per area such as `sculpt_cmds.rs`, `topo_cmds.rs`, `uv_relax_cmds.rs`), the undo history and the `Session` |
| `native/crates/fsc-commands/src/bin/` | `catalogue.rs` (prints the catalogue as JSON) and `perf.rs` (the sculpting benchmark) |
| `native/crates/fsc-py/` | The PyO3 module the engine service imports |
| `native/crates/fsc-wasm/` | The WebAssembly engine with a plain C ABI, built by `./formsculpt engine wasm` |
| `native/crates/fsc-commands/tests/` | The engine suites |
| `native/crates/fsc-core/src/rig.rs`, `native/crates/fsc-commands/src/{form3d,skin_cmds}.rs` | The saved rig on an object, the adapter to form3d, and the rig commands |
| `native/form3d.json`, `setup/form3d.py`, `vendor/form3d-<version>/` | The form3d pack's record, the script that fetches and checks it, and where it unpacks (ignored by git) |
| `native/crates/fsc-core/src/character.rs`, `native/crates/fsc-commands/src/character_cmds.rs` | The Character state on an object (base, slider values, evaluated body) and the character commands on frg-body |
| `native/crates/fsc-commands/src/{base_cmds,gnm_cmds,ellie_cmds,pose_cmds}.rs`, `native/form3d-{basemeshes,gnm,ellie,poses}.json` | The other bases: Blender Studio's meshes with their levels, the GNM head and its hold to adult proportions, Ellie read by `fsc-io`'s `actor.rs`; the pose library on frg-pose; and the records of their packs |
| `native/crates/fsc-paint/src/strands.rs` | Hair, brows and lashes turned to the viewer and faded by coverage in renders (the window does it in `gl-renderer.ts`) |
| `native/crates/fsc-commands/src/{face_cmds,eye_cmds}.rs` | The face on frg-facesolve, and the eyes: eyeballs seated in the openings, the eye material and iris palette on frg-look, the gaze and eye motion on frg-face |
| `native/crates/fsc-commands/src/tissue_cmds.rs`, `native/form3d-{anatomy,vision}.json` | Body tissue on frg-tissue and the stylised head on frg-toon (photo fitting and facial tissue are in `face_cmds.rs`), and the records of the two packs they read |
| `native/crates/fsc-commands/src/dna_cmds.rs` | Bring-your-own MetaHuman on frg-dna: DNA files the person chooses inspected and imported as objects, a sculpted mesh written into their DNA template, each behind the warning they accepted that time (`accepted_warning`, the text from `dna_warning`) |
| `native/crates/fsc-commands/src/look_cmds.rs` | The skin look and makeup on frg-look, painted onto the character, and the look record for FormShot |
| `native/crates/fsc-commands/src/parts_cmds.rs`, `native/form3d-groom.json` | The mouth on frg-mouth, the lips, and brows, lashes and hairstyles with their grooming edits on frg-groom from the form3d-groom library (its record; fetched like the bodies) |
| `native/crates/fsc-commands/src/material_cmds.rs` | `surface_material`: a tiled material from PNG maps as relief in a sculpt layer and colour, roughness and metalness in a paint layer |
| `native/crates/fsc-commands/src/patina_cmds.rs`, `backend/app/services/{patina,form_patina,form_patina_routes}.py`, `backend/app/services/form_presets/`, `frontend/src/patina/`, `frontend/src/ui/patina.ts` | FormMaterials: the commands' schemas, what formsculpt does with a material or a shape, and the family's installer, runner, routes, 2,978 presets and window with the preset maker; the files keep the name of the program that draws, Patina by Kim2091 (the same bytes in FormSurface, FormSculpt, FormShot and FormCraft) |
| `native/crates/fsc-core/src/female_toon.rs`, `native/crates/fsc-core/assets/female_toon.bin` | The Female Toon primitive: its cage of 1,266 points (CC0, Blender Studio) and the Catmull and Clark steps over it |
| `native/form3d-bodies.json`, `backend/app/services/packs.py`, `setup/form3d_data.py` | The form3d-bodies record the engine carries, and the fetch the service (character_pack download) and `./formsculpt packs` run into the data folder's `packs/` |
| `native/HASHOUT_LOG.md` | Decisions and removed code for the engine |

## How it works

1. Every command is declared once as a `Command`: a dotted `id` (`topo.remesh_voxel`), an MCP `name` (`remesh_voxel`), a group, a `label`, a `description`, default `keys`, hints (read-only, destructive, idempotent), a JSON `schema` and a `run` function on the `Session`.
2. The service calls `dispatch` through `fsc-py`; the browser engine calls it through `fsc-wasm`'s C ABI; MCP, scripts and plugins reach it through the service. So the menus, the panel, the keyboard, the Assistant and agents all run the same code.
3. A command that changes the scene pushes one undo step onto the `History` (a stroke, a mask change, a topology change). Strokes stream over the service's `/api/engine/stroke` WebSocket, or run in the engine worker in the browser.
4. `fsc-catalogue` prints the catalogue as JSON; the window reads it (`frontend/src/ui/hotkeys.ts`), `./formsculpt agents sync` writes the skill's tool reference and `agents/manifest.json` from it, and CI runs it.

## The contract

1. A new command is declared only in `native/crates/fsc-commands/`, never in the window or the service, with a label, a description written for an agent, and a schema. The window then picks it up from the catalogue.
2. A command that changes the scene is exactly one undo step, and refuses with a named error (for example `has_layers`, `not_instance`) instead of half-doing the work.
3. Masked vertices stay put in proportion to the mask in every command that moves vertices.
4. After changing the registry, run `./formsculpt agents sync` so the skill's tool reference and the manifest follow, and `./formsculpt agents check` passes.
5. The Rust toolchain is pinned in `rust-toolchain.toml`; `./formsculpt engine check` runs the checks CI runs.
6. Skinning, auto weights and weight editing come from the form3d crates (frg-core, frg-drive, frg-skin, frg-weights), linked unedited by path from `vendor/`. FormSculpt's own skinning code is only the inverse that carries a stroke made while posed back to the rest shape (`carried` in `skin_cmds.rs`: the inverse of each vertex's linear map, which `form3d::linear_parts` reads from the pack's deformer); any change near skinning follows FormRig's deformer patent guardrails (form3d's `CLAUDE.md`, law 9 there, FormRig's law 13). A new form3d version arrives by replacing `native/form3d.json` with its record and the version in the workspace's paths, in one pull request.
7. The MHR and MPFB2 Characters are frg-body's bodies (form3d 0.17.2): the slider table, the evaluation and the skeleton are the crate's, read from the form3d-bodies pack; the other bases come from their own packs (`base_cmds.rs`, `gnm_cmds.rs`, `ellie_cmds.rs`). A pack is data, fetched only when someone asks for a body and never in `vendor/`. A Character's vertex order is fixed: everything that renumbers vertices passes `multires_cmds::guard` or `character_cmds::lock_check`, which refuse it with `character_locked` until `detach_character`.

## Gotchas

- While an object has sculpt layers, topology changes, dyntopo and multires level changes are refused; apply or delete the layers first.
- The browser engine uses every core only when the page is cross-origin isolated; otherwise it runs on one.
- `fsc-py` is excluded from `cargo test --workspace` in CI (it builds against Python).

Related: [[Architecture]] · [[Engine-Service]] · [[Window-and-Viewport]] · [[Agents-and-MCP]]
