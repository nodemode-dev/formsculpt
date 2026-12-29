# Third-party notices

formsculpt is licensed under the Apache License 2.0 (see `LICENSE`). Copyright 2026 NodeAgentc, Inc.

This file is the human list: what each component is and why it is there. The full licence texts (copyright lines, conditions and disclaimers) of everything the app ships are in `THIRD-PARTY-NOTICES.txt`, written by `setup/notices.py` from the installed Python packages, `frontend/package-lock.json`, `src-tauri/Cargo.lock`, `native/Cargo.lock` and the cargo registry, and checked in CI with `setup/notices.py --check`. It ships in every installer beside this file, is frozen into the engine, and is shown in Help > About formsculpt under Third-party notices.

## Included in this repository

| Work | License | Where |
| --- | --- | --- |
| formvis desktop shell and setup scripts (nodemode-ai) | Apache-2.0 | `src-tauri/src/main.rs`, `setup/`, `.github/workflows/` (adapted) |
| NodeMode design system tokens | MIT | `frontend/src/styles/tokens.css` (values) |
| formlit and formsurface terminal dock, chat pane, markdown, Claude Code and chat services, build_app (nodemode-ai) | Apache-2.0 | `frontend/src/ui/{terminal-dock,chat-pane,markdown}.ts`, `frontend/src/io/`, `frontend/src/styles/dock.css`, `backend/app/services/{terminal,cmd_terminal,claude_code,cmd_chat,commands,events}.py`, `build_app` (adapted) |
| formvis command registry, menus, palette and interface languages (nodemode-ai) | Apache-2.0 | `frontend/src/ui/{commands,menu,command-palette,i18n}.ts`, `frontend/src/ui/i18n/langs.ts` (adapted) |
| form3d 0.17.2 pack record (nodemode-ai, from formai-binaries) | Apache-2.0 | `native/form3d.json`, copied unchanged; `setup/form3d.py` fetches the archive it names |
| form3d-bodies 0.3.0 pack record (nodemode-ai, from formai-binaries) | Apache-2.0 | `native/form3d-bodies.json`, copied unchanged; the engine carries it, `backend/app/services/packs.py` and `setup/form3d_data.py` fetch the archive it names |
| form3d-anatomy 0.1.0 and form3d-vision 0.1.0 pack records (nodemode-ai, from formai-binaries) | Apache-2.0 | `native/form3d-anatomy.json`, `native/form3d-vision.json`, copied unchanged; the engine carries them and the service fetches the archives they name |
| form3d-groom 0.2.1 pack record (nodemode-ai, from formai-binaries) | Apache-2.0 | `native/form3d-groom.json`, copied unchanged; the engine carries it, `backend/app/services/packs.py` and `setup/form3d_data.py` fetch the archive it names |
| form3d-basemeshes 0.1.1, form3d-poses 0.1.0, form3d-gnm 0.1.1 and form3d-ellie 0.1.0 pack records (nodemode-ai, from formai-binaries) | Apache-2.0 | `native/form3d-basemeshes.json`, `native/form3d-poses.json`, `native/form3d-gnm.json`, `native/form3d-ellie.json`, copied unchanged; the engine carries them and the service fetches the archives they name |

## Built from the form3d pack

The rig, skin, body, look, hair and export crates come from form3d 0.17.2 (Apache-2.0, Copyright 2026 NodeAgentc, Inc., FormRig's own crates as published from nodemode-dev/formai-binaries, origin FormRig `native/crates` at ed87c64, with form3d's own body and look crates). The archive is downloaded by `setup/form3d.py`, checked against the SHA-256 in `native/form3d.json` and unpacked to `vendor/form3d-0.17.2/`, which git ignores; its `LICENSE`, `NOTICE.md` and `THIRD-PARTY-NOTICES.txt` travel inside it. The engine links these crates unedited through Cargo path dependencies:

| Crate | License | Why it is there |
| --- | --- | --- |
| frg-body 0.17.0 | Apache-2.0 | the parametric body: MHR and MPFB2 evaluated from the 30 body sliders, the height pin, the skeleton and skin weights a character starts with |
| frg-basemesh 0.17.0 | Apache-2.0 | the reader of the Human Base Meshes pack: each mesh's levels, joints, weights and markers, and carrying a sculpt between levels |
| frg-gnm 0.17.0 | Apache-2.0 | the GNM head: identity, expression, the sampler and the hold to adult proportions; parts are ported from Google's GNM code (below) |
| frg-pose 0.17.0 | Apache-2.0 | library poses on a body with an amount and mirroring, joint limits, and the pose correctives, off until the person turns them on |
| frg-facesolve 0.17.0 (with frg-face 0.17.1) | Apache-2.0 | face markers, marker sculpting over the base's face basis, the precision layer, fairing, and the face rig's expressions and jaw edits |
| frg-face 0.17.1 | Apache-2.0 | the seeded eye motion generator (fixations, saccades, micro-saccades, drift, blinks, pupil, following a point) and its twelve channels an eye |
| frg-look 0.16.0 | Apache-2.0 | the eye material (iris palette, procedural iris atlas, sclera vessels, the eye texture), the spectral skin pigment with its regional modifiers and subsurface colour, makeup masks on the face chart, and the look record FormShot renders. Its methods and their published sources (Donner and Jensen 2006, Wyman, Sloan and Shirley 2013, and others) are listed in the crate's README and HASHOUT log; no measured spectral table is used or shipped |
| frg-mouth 0.16.0 | Apache-2.0 | the mouth: procedural teeth from form3d's own crown templates, gums, the occlusion contact, crown shadow and tints, the tongue, the lip strips and contour, and the placement in the head |
| frg-groom 0.16.0 | Apache-2.0 | hairstyles grown from recipes on the head with their followers and every grooming edit as a replayable record, brows and lashes as single fibres, from the form3d-groom styles, and the `.fgroom` reader |
| frg-hairsim 0.17.1 | Apache-2.0 | hair dynamics: implicit mass-spring guides at 1/120 s with head, body and capsule contact, hair-to-hair contact, wind, balance pins and the shake test (not position-based dynamics; the crate's HASHOUT log holds its patent record) |
| form3d-export 0.16.0 (with frg-motion, which it links) | Apache-2.0 | the Alembic (Ogawa) writer and hair curves from fibres and guides, written with form3d's own code; the Alembic layout was learned from ogawa-rs (MIT OR Apache-2.0) and the Alembic library's source (BSD-3-Clause) read as format documentation, and neither is copied or linked |
| frg-photofit 0.17.0 | Apache-2.0 | photo fitting: its own TensorFlow Lite reader runs the form3d-vision face models; the head pose and face basis fit to their landmarks |
| frg-tissue 0.15.0 | Apache-2.0 | facial tissue (a two-layer cage between the skin and the registered form3d-anatomy skull, driven by muscle cables) and body tissue (soft tissue of nine regions by an implicit Neo-Hookean solve) |
| frg-toon 0.16.0 | Apache-2.0 | the stylised head: proportions in head heights, eye apertures with eyeballs, nose, ears, neck and a painted mouth |
| frg-dna 0.15.0 | Apache-2.0 | bring-your-own MetaHuman: a reader and writer for DNA files the person chooses, behind a warning accepted each time; form3d's own code written from the format as Epic Games' MIT-licensed OpenRigLogic describes it, with none of its code and no MetaHuman data inside |
| frg-layers 0.15.0 | Apache-2.0 | edit layers on a body (proportions, contours, arm section, shin, back, foot, breasts, glutes) and the moved joints they imply |
| frg-measure 0.17.1 | Apache-2.0 | the fourteen tape measures, the staged solve to pinned measurements and the fat adjustment with tapes held |
| frg-core 0.17.1 | Apache-2.0 | the skeleton, joint and skin set types the rig adapter builds |
| frg-drive 0.17.1 (with frg-anim 0.17.1) | Apache-2.0 | linear blend and dual quaternion skinning |
| frg-skin 0.17.1 (with frg-analyze 0.17.1) | Apache-2.0 | auto weights |
| frg-weights 0.17.1 | Apache-2.0 | weight strokes, smoothing, mirroring, normalising and limits |

`frg-pose` carries the Momentum Human Rig joint limits and `frg-gnm` carries code ported from GNM; both are compiled in and their notices are carried here, as form3d's notice asks:

| Work | License | What it is |
| --- | --- | --- |
| Momentum Human Rig v1.2.2 joint limits and twist shares, Copyright (c) Meta Platforms, Inc. and affiliates, https://github.com/facebookresearch/MHR | Apache-2.0 | `vendor/form3d-0.17.2/crates/frg-pose/data/mhr.json`, compiled into the engine. Changes (made in form3d): the per-model-parameter limits (`limit_min`, `limit_max`, `limit_parameter_index`) and the `parameter_transform` of the release's `rig.npz` were converted to per-joint Euler ranges in degrees and to twist shares for the `*_proc` joints; nothing else of the rig is included. The licence text travels in the pack's `LICENSE` |
| GNM code, Copyright 2026 Google LLC, https://github.com/google/GNM, commit 84f17b668ce1dc41722fe9ab3ee6a7be75dd7ff7 | Apache-2.0 | `eval.rs`, `mesh.rs`, `openxr.rs`, `sampler.rs` and the decoder in `pack.rs` of `vendor/form3d-0.17.2/crates/frg-gnm/src/`, compiled into the engine. Changes (made in form3d): ported from Python to Rust, the evaluation without the pose correctives, and every identity held to adult facial proportions. GNM has no NOTICE file; the licence text travels in the pack's `LICENSE` |

frg-pose's stance library and MPFB2 joint ranges and form3d-export's game skeleton table are form3d's own (Apache-2.0). frg-facefit is not linked, so the ICT-FaceKit Light face template (MIT) in the pack is neither built nor shipped; a release that links it adds its notice and change list here and in `THIRD-PARTY-NOTICES.txt`. form3d-view is not linked, so none of wgpu's crates are built. The linked crates' crates.io dependencies (glam, serde, serde_json) are already in `native/Cargo.lock` and listed below.

## Downloaded on request: the character packs

No pack is in the app. Each is downloaded once, only when the person asks, checked against the SHA-256 in its record, and can be removed again in Character Packs or with `./formsculpt packs remove`. When the person adds an MHR or MPFB2 character (or runs `character_pack` with `download`, or `./formsculpt packs bodies`), the service downloads form3d-bodies 0.3.0 from nodemode-dev/formai-binaries, checks it against the SHA-256 in `native/form3d-bodies.json` and unpacks it to `packs/form3d-bodies-0.3.0/` in the data folder; the pack's own `LICENSE`, `NOTICE.md` and `licences/` travel with it.

| Work | License | What it is |
| --- | --- | --- |
| Momentum Human Rig v1.2.2 (Copyright (c) Meta Platforms, Inc. and affiliates), converted by NodeAgentc, Inc. | Apache-2.0 | `bodies/mhr-lod1.f3body` and `bodies/mhr-lod0.f3body`: the MHR Character bases. The conversion and its change list are in the pack's `NOTICE.md`; the licence is the pack's `licences/MHR-LICENSE.txt` |
| MakeHuman and MPFB2 assets (Data Collection AB, Joel Palmius and Jonas Hauquier), converted by NodeAgentc, Inc. | CC0-1.0 | `bodies/mpfb2.f3body`: the MPFB2 Character base. MPFB2's GPL-3.0 add-on code is not in the pack and was never used; credited although CC0 asks for nothing |
| form3d-bodies text files and slider table (NodeAgentc, Inc.) | Apache-2.0 | `sliders.json` (the 30 body sliders and their mapping), `bodies.json`, `README.md`, `NOTICE.md` |

The brow, lash and hairstyle library is downloaded the same way when the person asks for it (Download Groom Library, `character_pack` with `library` groom, or `./formsculpt packs groom`): form3d-groom 0.2.1, checked against `native/form3d-groom.json` and unpacked to `packs/form3d-groom-0.2.1/`. The other packs work alike.

| Work | License | What it is |
| --- | --- | --- |
| BodyParts3D 4.0 skull, © The Database Center for Life Science, converted by NodeAgentc, Inc. | CC-BY-4.0 | `anatomy/skull.f3anat` of form3d-anatomy 0.1.0 (downloaded with Download Skull, `character_pack` library anatomy, or `./formsculpt packs anatomy`): the skull facial tissue is built on. Credit line, shown in Help, About while the pack is on the computer: "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International". The pack's `NOTICE.md` lists the changes; its landmarks, depths and cables are NodeAgentc, Inc.'s (Apache-2.0) |
| MediaPipe 0.10.21 face detection (short range) and face landmark models, Copyright Google LLC | Apache-2.0 | `models/*.tflite` of form3d-vision 0.1.0 (downloaded with Download Face Models, `character_pack` library vision, or `./formsculpt packs vision`), unchanged; run by frg-photofit's own reader, which contains no TensorFlow or MediaPipe code. The licence travels in the pack's `licences/MediaPipe-LICENSE` |
| form3d-groom styles (NodeAgentc, Inc.) | Apache-2.0 | 24 hairstyles, 12 brow and 8 lash styles as `.fgroom` recipes, `library.json`, `groom.json`, `README.md`, `NOTICE.md`; every style is the publisher's own |
| Human Base Meshes 1.4.1 by Blender Studio and the Blender community (Dan Ulrich, Julien Kaspar, Paul Kotelevets, Tonatiuh de San Julián), converted by NodeAgentc, Inc. | CC0-1.0 | form3d-basemeshes 0.1.1: the four Blender Studio bodies a Character can start from, the first of them the default, and the heads, hands, feet, eyes, teeth, skulls and skeletons in Base Meshes. The stylized female bodies were given a base layer in place of the surface the original has there. The child heads are single heads and are named as such. Credited although CC0 asks for nothing; the change list is in the pack's `NOTICE.md` |
| Ellie Pose Library v2.0.0 by Blender Studio, copyright Blender Foundation, https://studio.blender.org/projects/sprite-fright/ellie/ | CC-BY (the source names no version; https://creativecommons.org/licenses/by/4.0/) | form3d-poses 0.1.0: the pose library, retargeted onto the adult bodies by NodeAgentc, Inc. The credit line is shown in Help, About; the change list is in the pack's `NOTICE.md` |
| Ellie from Sprite Fright, (c) Blender Foundation / Blender Studio, https://studio.blender.org/projects/sprite-fright/ellie/ | CC-BY (the source names no version; https://creativecommons.org/licenses/by/4.0/) | form3d-ellie 0.1.0: Ellie with her clothes, rig and poses, converted to glTF by NodeAgentc, Inc. The credit line is shown in Help, About; the change list is in the pack's `NOTICE.md`. Neither Blender Studio nor the Blender Foundation endorses the pack or this app |
| GNM Head v4.0, Copyright 2026 Google LLC, converted by NodeAgentc, Inc. | Apache-2.0 | `gnm/*.f3gnm` of form3d-gnm 0.1.1: the GNM Head base. The change list is in the pack's `NOTICE.md`, the licence in its `licences/GNM-LICENSE.txt` |
| The tongue of the GNM Head, adapted by Google from tongue animation meshes, Copyright (c) 2022 Salvador Medina | MIT | in the same files; the full text is in the pack's `licences/Medina-tongue-MIT.txt` |

## FormMaterials draws with Patina, downloaded only when asked

Nothing here is in the app or its installers. When the person presses Download FormMaterials, `backend/app/services/form_patina.py` fetches these from their own publishers into the Form apps' shared cache folder and runs Patina as a separate program. Remove FormMaterials deletes them. formsculpt's own code for it, and the 2,978 presets in `backend/app/services/form_presets/`, copy nothing from Patina: the presets are recipes written for the Form apps (Apache-2.0) in Patina's recipe language. A preset a person makes from one of Patina's own 22 names it and its licence in its first lines.

| What | License | Where from, and how it is checked |
| --- | --- | --- |
| Patina 1.1.0 by Kim2091 (https://github.com/Kim2091/patina-toolset, commit 57d4a62) | Apache-2.0, with shape formulas by Inigo Quilez under MIT | its source, with its LICENSE, NOTICE and THIRD_PARTY_NOTICES.md, from GitHub, compared with a pinned SHA-256 over the files kept. Its Blender worker (GPL-3.0-or-later) and its game-engine asset files are left out and never written to disk |
| uv 0.11.32 by Astral | Apache-2.0 OR MIT | its release file from GitHub, compared with the pinned SHA-256; sets up Patina's own Python |
| CPython 3.13 (python-build-standalone) | PSF-2.0 | fetched and checked by uv |
| Patina's Python packages: numpy, scipy, pillow, wgpu (with wgpu-native), rendercanvas, xatlas, pydantic, pydantic-core, annotated-types, typing-extensions, typing-inspection, cffi, pycparser | BSD-3-Clause (numpy, scipy, pycparser), MIT-CMU (pillow), BSD-2-Clause (wgpu, rendercanvas), PSF-2.0 (typing-extensions), MIT-0 (cffi), MIT (the others); each package's licence file is installed with it | PyPI, checked by uv against the hashes in Patina's `uv.lock` |

## Distributed with the app

| Package | License | Notes |
| --- | --- | --- |
| The Female Toon head: `head-generic` of Human Base Meshes 1.4.1 by Blender Studio (author Paul Kotelevets), in its `female_toon` shape, from form3d-basemeshes 0.1.1 | CC0-1.0 | `native/crates/fsc-core/assets/female_toon.bin`, 25 KB compiled into the engine: its first level, 1,266 points and 1,264 quads, scaled to two units tall and centred. The one mesh of a pack that is in the app; credited although CC0 asks for nothing |
| Inter, JetBrains Mono (fontsource) | OFL-1.1 | bundled fonts |
| Tauri 2 crates and plugins | MIT or Apache-2.0 | desktop shell |
| regex, serde, serde_json | MIT or Apache-2.0 | shell and engine |
| zip (deflate only), base64 | MIT; MIT or Apache-2.0 | engine file formats (.fsc, 3MF, embedded glTF) |
| png | MIT or Apache-2.0 | baked texture maps |
| boolmesh (Saki Komikado) | MPL-2.0 | exact mesh booleans; used unmodified from crates.io, its source available there and at github.com/komietty/boolmesh |
| FastAPI, Starlette, uvicorn, python-multipart | MIT (FastAPI), BSD-3-Clause (Starlette, uvicorn), Apache-2.0 (python-multipart) | engine service |
| @xterm/xterm, @xterm/addon-fit | MIT | the terminal dock |
| ptyprocess (Unix), pywinpty (Windows) | ISC; MIT | terminal sessions in the engine service |
| keyring 25.7.0 (with jaraco.classes, jaraco.context, jaraco.functools, more-itertools, SecretStorage, jeepney, pywin32-ctypes) | MIT (keyring, jaraco, more-itertools, jeepney), BSD-3-Clause (SecretStorage, pywin32-ctypes) | provider keys in the system keychain |
| cryptography 51.0.1 (with cffi, pycparser) | Apache-2.0 OR BSD-3-Clause; MIT (cffi); BSD-3-Clause (pycparser) | AES-GCM for the sealed provider keys file where no keychain answers |
| Other Python packages frozen into the engine | MIT: annotated-doc, annotated-types, anyio, h11, httptools, pydantic, pydantic-core, pyyaml, typing-inspection, watchfiles; BSD-3-Clause: click, idna, python-dotenv, websockets; MIT OR Apache-2.0: uvloop; PSF-2.0: typing-extensions and the CPython runtime | read from the installed metadata of `backend/requirements.txt`, 2026-10-23 |
| PyInstaller 6.22.3 bootloader | GPL-2.0-or-later with the Bootloader Exception | starts the frozen engine; the exception allows it in programs under any licence, and the rest of PyInstaller is a build tool |
| pywinpty's bundled winpty and ConPTY (OpenConsole) | MIT | Windows terminal sessions; carried inside the pywinpty wheel |
| Rust standard library | MIT OR Apache-2.0 | compiled into the engine module, the browser engine and the desktop shell |
| pytest 9.1.1 (with iniconfig, packaging, pluggy, pygments) | MIT (pytest, iniconfig, pluggy), Apache-2.0 OR BSD-2-Clause (packaging), BSD-2-Clause (pygments) | runs `backend/tests` in CI (`backend/requirements_test.txt`); never installed in the app |
| Playwright for Python 1.63.0 | Apache-2.0 | drives Chromium in the window smoke, `frontend/tests/window` in CI; never installed in the app |

## MPL-2.0 crates linked

Five crates under the Mozilla Public License 2.0 are linked, all unedited and from crates.io (checked with `cargo metadata --locked` on `native/Cargo.lock` and `src-tauri/Cargo.lock`): boolmesh 0.2.1 in the sculpting engine workspace (listed above), and, through Tauri, cssparser 0.36.0, cssparser-macros 0.6.1, selectors 0.36.1, dtoa-short 0.3.5 and option-ext 0.2.0. Their source is at https://crates.io/crates/<name>/<version>.

## Desktop shell: crates under other licences

Tauri links these crates unedited (no `[patch]` and no vendored copy):

| Crate | Licence | Why it is there |
| --- | --- | --- |
| cssparser, selectors, dtoa-short, option-ext | MPL-2.0 | Tauri's HTML handling (tauri-utils); used unmodified, source at crates.io |
| ring | Apache-2.0 AND ISC | TLS for the updater (rustls) |
| webpki-root-certs | CDLA-Permissive-2.0 | root certificates for the updater's TLS |
| r-efi | MIT OR Apache-2.0 OR LGPL-2.1-or-later | used under MIT |

The Linux AppImage also carries the build machine's WebKitGTK, GTK and GLib (LGPL-2.1-or-later) as separate shared libraries.

## Android app

The Android app's own `THIRD-PARTY-NOTICES.txt` is written by `setup/notices_android.py` on every build from what the APK carries; texts no published copy ships are kept in `setup/licence_texts/android/`.

| Component | Licence | Why it is there |
| --- | --- | --- |
| Chaquopy 17.2.0 and the CPython 3.13 runtime it embeds | MIT; PSF-2.0 | runs the engine service inside the app |
| OpenSSL 3, SQLite 3, bzip2 1.0.8, xz 5.4.6 | Apache-2.0; public domain; bzip2-1.0.6; 0BSD and public domain | linked by the Python runtime |
| AndroidX AppCompat, Activity, Core, WebKit; Kotlin standard library 2.2.21 | Apache-2.0 | the app shell |
| fsc-engine (formsculpt's own engine module) and its crates | Apache-2.0 and the crate licences above | built for `aarch64-linux-android` by `setup/android_wheels.py` |
| FastAPI, Starlette, pydantic, uvicorn, h11, wsproto, python-multipart, ptyprocess, cryptography 42.0.8, cffi 1.17.1 | as above; MIT (wsproto) | the engine service on Android, from `backend/requirements_android.txt` |

No program is downloaded or run beside the app, and FormSculpt for Android carries no GPL code.

## Trademarks

ZBrush, ZRemesher, DynaMesh, ZSpheres, Polypaint and LightBox are trademarks or registered trademarks of Maxon Computer GmbH. Nomad Sculpt is a trademark of its owner. Blender is a registered trademark of the Blender Foundation. Unreal is a trademark of Epic Games, Inc. Unity is a trademark of Unity Technologies. Other names are the property of their owners. They are used only to describe compatibility, file formats and integrations; formsculpt is not affiliated with or endorsed by them. formsculpt's features carry its own names (ZUI Layout, LightCube, Quad Remesh, Voxel Remesh, Armature Spheres, Vertex Paint, Pose Part), and no other product's artwork, brushes, presets or code are included.
