# Changelog

Versions follow `v*.*.*` with dots. Dates are UTC.

## 1.62.0 · 2027-01-01

FormSculpt can work for another program with no window.

### Added

- `./formsculpt worker --data FOLDER`, and `formsculpt-engine worker` in the installed app, run the engine with no window. Another program on your computer, such as FormCharacter, can start one, give it sculpt jobs and stop it. It has its own folder, port and key, so a FormSculpt you have open is never touched.
- A worker repairs, remeshes, simplifies, smooths, unwraps and exports as the app does, with 250 of the 256 commands. The six that need you or a window say so in one sentence.
- It reads and writes only in the folders it was started with, answers only on your computer and only with its key, and stops when the program that started it goes away or after 15 quiet minutes.

### Fixed

- On Windows, a file an agent opened could be read wrongly, because it was read as text. It is read byte for byte now.

### Checked

- On Linux, from source and as the packaged engine: a mesh with holes opened, closed, remeshed, smoothed, simplified, unwrapped and saved as GLB, OBJ and `.fsc`, with a second FormSculpt running beside it whose sculpt and files did not change. Not run: Windows and macOS.

## 1.61.1 · 2027-01-01

Bringing a model in part by part no longer fills the memory.

### Fixed

- Importing a file, or getting a new object from Blender over the link, keeps only that object for undo. Before, every import kept a copy of the whole scene as well, so a character brought in as 21 files left almost 3 GB of undo behind. On a computer with 8 GB that could end the engine in the middle of a render, and with the 2 GB undo limit it pushed earlier steps out of the history.

## 1.61.0 · 2026-12-29

FormMaterials: 3,000 material presets, each a surface of its own.

### Added

- 1,987 new presets, for 3,000 in all, on 25 shelves: star tiles and mosaics, minerals and gems, figured woods and parquet, brick bonds and roofs of the world, dunes, ice and planets, barks, leaves and flowers, fur, feathers and shells, weaves and lace, wallpaper and quilts, cables, rugs and basketry, machined and corroded metal, paint, food, glass, pottery, and stylised worlds.
- Six new shelves: Minerals and gems, Planets and space, Animals and shells, Prints and wallpaper, Basketry and rope, and Glass and ceramics. Every shelf shows how many presets it has.

### Changed

- 256 of the first presets were another one in a different colour. Each has a build of its own now: another bond, weave, profile or finish.
- Agents: `formmaterials_info` answers the shelves and their numbers, and the presets that have the words you give it.

### Checked

- Every new and changed preset drawn, its edges compared, every slider tried at both ends, and its picture compared with all the others, on Linux with a software Vulkan driver. Not run: macOS, Windows, a graphics card, the installed app. The names of the presets are in English.

## 1.60.0 · 2026-12-29

FormMaterials: 1,013 material presets as real relief and paint, and a maker for your own.

### Added

- 991 new presets, for 1,013 in all, on 19 shelves: tiles, stone, wood, roofs, brick, plaster, streets, ground, plants, cloth, knitwear, leather, metal, paint, art, plastic, food, sci-fi and the 22 classics. Each has its real size and repeats without a seam. Find one by shelf or by a few words.
- Make your own. Every preset has sliders for what it is made of (rust, moss, depth of the joints), a swatch for each colour, hue, colour strength, lightness, depth and width, and Shuffle the pattern. Save it under a name, and it is in every Form app on the computer. Rename, delete or share yours: Share saves one file, and Add a file takes one from someone else.

### Changed

- Patina Materials is now FormMaterials, in the menus, the window, the messages and the manual. The program that draws is still Patina by Kim2091 (Apache License 2.0), as the line at the bottom of the window says.
- The four agent tools are `formmaterials_info`, `formmaterials_preview`, `formmaterials_apply` and `formmaterials_shape`. The first finds presets by words.

### Fixed

- A preset you saved after its last preview now has its picture in the list.

### Checked

- Every preset drawn, its edges compared and every slider tried at both ends, on Linux with a software Vulkan driver. In Chrome: a preset changed, saved and put on an object. Not run: macOS, Windows, a graphics card, the installed app. No native speaker has read the new texts; the names of the presets are in English.

## 1.59.0 · 2026-12-28

Patina materials: brick, boards, cloth, stone, rust and more, as real relief and paint. And a new head to start from.

### Added

- Patina Materials, in the Paint menu and in Object > Layers. Patina, by Kim2091 under the Apache License 2.0, draws seamless materials from short recipes. FormSculpt downloads it when you press its button, about 170 MB once for every Form app on the computer.
- Put a material on the active object: its height becomes real relief in a sculpt layer you can fade, and its colour, roughness and metalness go into a paint layer. Masked areas are left out, and one undo takes both away.
- Add a material's height as a brush alpha instead, and press it in by hand.
- Change a recipe, check it, draw it and keep it among your own; or start one from a photo or an old texture.
- Add > Patina Shapes builds one of four detailed models, new or worn.
- Female Toon, in the Add menu and Home's templates: a cartoon woman's head in even quads, from Blender Studio's Human Base Meshes (CC0). It needs no download.
- Agents: `surface_material` covers an object with any tiled material from PNG maps, and `patina_info`, `patina_preview`, `patina_apply` and `patina_shape` reach Patina. An agent can write a recipe; only you can download Patina.

### Removed

- The plain Head, in the Add menu, Home's templates and `add_primitive`, with its Feminine layer. Female Toon takes its place. Sculpts you started from the old head open as they were.

## 1.58.2 · 2026-12-25

Your sculpt survives saving, reopening and leaving for another app with everything it had.

### Fixed

- Recover Autosave and LightCube's projects ask about unsaved work before they replace the scene. Both used to replace it at once, with no way back.
- A reopened project is still a quad mesh where it was one, on every subdivision level, so ZModeler works on it and OBJ writes quads. Linked copies still follow their original.
- UVs, face groups, hidden faces and creases of the subdivision levels you are not looking at are saved with the project. They were lost before.
- Paint layers are no longer lost to a remesh, a decimate, a divide, a level change or a Boolean. FormSculpt now asks you to flatten them first, as it does for sculpt layers, and Dyntopo is greyed out while an object has them.
- Mirroring with a negative scale no longer turns an object inside out. An object with subdivision levels has to stand at its highest level, and a Character has to be detached first.
- A 3MF comes in at the size its unit gives, inches and metres included, and with every part of a slicer's plate in its place. A scene with a real size keeps that size.
- With a real size set, an STL or 3MF that comes back over Bridge to App has the size it left with.
- Send with GoF for FormSurface loads the object there. FormSurface refused it every time before.
- The app keeps answering while a live Boolean, a smooth preview or a large import or export runs.
- When the edit in a bridged file cannot be taken, because the object has levels or layers by now, the window says why once for each save. It used to read the file again every three seconds and say nothing.
- An import that leaves a rig out, because the file was turned upright or joined into one object, says so.
- A .gltf opens when the name of its buffer file holds any escaped character, not only a space.
- LightCube refuses project names that Windows keeps for devices, such as con and aux, as Home does.
- A cube, plane or quad sphere of more than 8 million triangles is refused with the highest detail that fits, instead of filling the memory.

### Changed

- GLB and glTF files hold colours in linear light, as the format asks, so a painted object no longer looks washed out in Blender and other apps. Files from earlier versions of FormSculpt open with the colours they had. Vertex colours in files from other apps come in lighter than before.
- Undo keeps at most 2 GB of steps and drops the oldest first; the newest step always stays. It had no limit before and could fill the memory on a heavy scene. The Memory limit field changes it and 0 means no limit. If you have changed an undo setting before, yours stay as they are.

## 1.58.1 · 2026-12-23

### Fixed

- Right-clicking the window no longer opens the browser's menu (Back, Refresh, Save as, Print). Text fields and the terminal keep Cut, Copy and Paste, and FormSculpt's own right-click menus work as before.

## 1.58.0 · 2026-12-23

One command for agents in every install, a safer start on Windows, and a new Preferences window.

### Added

- `formsculpt run mcp` starts the tools for an AI agent from the installed app, from its engine and from the source folder alike; `mcp` and `--mcp` still work, and `run mcp --check` says whether everything is in place.
- Preferences is a window with a list of sections on the left, joined by a wire to the settings on the right. Every change applies at once.
- Nine more themes in the list, so all 26 of the family are there, with FormSculpt's own under More looks.
- Long lists open as a glass card you can search.
- Show agent dock tour again, in Preferences, Agents.
- Home's side panel can be resized with the keyboard, and a double-click on its edge puts it back.

### Changed

- The settings buttons show a gear.
- On Windows the engine is installed as a folder beside the app instead of unpacking itself at every start.
- Preferences says which keys are kept without opening your computer's password store.

### Fixed

- On Windows, two ways a start could hang are closed. The engine no longer asks a system service (WMI) that may never answer, and nothing it loads or starts can wait on the pipe to its window, which stopped FormWav on one PC. Neither was reported for FormSculpt.
- The installed engine had no MCP server; it has one now.
- The agent dock's tour shows once. It no longer comes back after you skip it, restart or update.
- The theme, the layout and other window settings are kept when the engine starts on another port.

## 1.57.2 · 2026-12-23

### Fixed

- On a computer without the hair library, the window no longer asks the engine for the whole scene again and again while nothing happens, and automatic saving no longer takes those questions for changes. Both came in with 1.57.0.

## 1.57.1 · 2026-12-22

The stylized female wears a base layer.

### Changed

- Female, stylized, as a Character and as primitives in Base Meshes, wears a plain grey base layer from the neck to mid thigh. It is part of her body, with nothing under it, and it is coloured everywhere: in the window, renders, pictures, painted textures and exports with colours, at every subdivision level and after sculpting. You can paint over it; Clear Paint brings its grey back.
- The base mesh library is form3d-basemeshes 0.1.1. A copy of 0.1.0 on this computer is deleted when FormSculpt starts.
- The stylized child head in Base Meshes is named as one.

### Fixed

- Make Paint Texture on a Blender Studio body no longer replaces most of its colours with blank: it asks for Pack UVs first, since those UVs lie in several tiles. `bake_maps` bakes all tiles when none is named.
- The manual said every Blender Studio body has detail levels; the two stylized ones have one level.

## 1.57.0 · 2026-12-22

New characters to start from, a pose library, and hair, brows and lashes drawn as strands.

### Added

- A Character can start from Blender Studio's Human Base Meshes: a realistic female (the default), a realistic male and two stylized bodies, each with a rig, eyes, brows, lashes and hair. The realistic ones have three finer detail levels. Changing the level keeps your sculpt, paint and mask.
- Base Meshes opens a gallery of all 25 meshes in that library: bodies, heads, hands, feet, eyes, teeth, skulls and skeletons.
- The GNM Head, Google's head model, with identity sliders, a sampler for new faces and its own expressions. Its faces, and what you sculpt on them, are kept within adult proportions, and the status line says so when something is held back.
- Ellie from Blender Studio's film Sprite Fright, with long or short hair, her clothes on or off one by one, and her poses.
- A pose library from Blender Studio: whole body, hands, face, eyes and mouth, each with an amount and a mirrored version, on every base that can take it. Pose correctives for the Momentum Human Rig are off until you turn them on and accept their warning.
- Character Packs lists every data pack with its size, and downloads or removes it. Nothing is downloaded before you ask.
- `./formsculpt packs remove <name>` removes a pack, and `./formsculpt packs` lists them.
- For agents and scripts: `set_character_level`, `list_base_meshes`, `add_base_mesh`, `set_head_identity`, `show_garment`, `list_poses`, `apply_pose`, `rest_pose` and `pose_correctives`; `character_pack` also lists and removes packs.

### Fixed

- Hair, brows and lashes are drawn strand by strand in the window and in renders, and no longer as flat cards. Lashes start on the lid margin of every base.
- Brows and lashes take the hair's colour, a little darker, instead of black.
- The eyes and mouth of the Momentum Human Rig bodies are open: the surface that closed them is left out when drawn, the teeth sit inside the lips, and the mouth has an inside.
- The skin shows the same colours in clay shading, lit shading and renders. Projects from before keep their look.
- A new Character appears whole, with its eyes and hair, and framed on the face.
- More fat no longer makes the chest smaller at some settings, and freckles stay off the scalp.
- A photo fit is described as a starting point, not a likeness, and says when a calibration was not used and why.

### Changed

- The engine builds on form3d 0.17.2, and the hair library is version 0.2.1 with 24 hairstyles.
- The adult bodies come without clothes.
- The code of conduct says what may be made with the app's human figures.

## 1.56.0 · 2026-12-21

Fixes from the character round's review.

### Fixed

- Eyes show their iris, pupil and glossy cornea in the viewport whichever object is selected, in the preview render and in the path render; the lash cards show as lashes instead of dark wedges, and the stylised head's painted mouth shows in renders. Every object with a painted texture now draws it everywhere.
- Eyes on the Momentum Human Rig look through the middle of the lids' opening, with an iris and cornea of an eye's own size; Look left and Look up turn up to 30 and 25 degrees, where the cornea stays behind the lids (it passed over the lid at 40). At the inner corner that body's own closed surface still shows beside the eyeball.
- Path render renders what the window shows, from its own camera.
- Preview Eye Motion no longer freezes the window: each pose sends only the eyes that moved, their textures stay on the GPU, and the next pose waits until the last is drawn, so a slow computer plays fewer poses.
- Add Character and Add Stylised Head frame what they add; the stylised head stands beside the scene instead of inside a Character.
- Show tapes draws the tapes at once; precision handles are drawn as small squares with the face markers.
- Labels and button names in the Character section fit their rows and buttons in every language, the MetaHuman DNA buttons no longer cover the DNA mesh row, the face hint shows whole, the blank band under the lashes is gone, and the panel no longer scrolls sideways in German.
- A grooming step pressed while another runs waits its turn, and its button shows it is busy.
- Fit Photo says how well the face fitted, or why it could not; a refused MetaHuman DNA file is reported next to the DNA rows, in the window's language.
- The face muscle list shows the muscles' anatomical names and sides.
- The lip colour fades out at the lip border instead of stopping at the mesh's edges.
- The README and manual call the body blend's pad a triangle, as it is.

### Changed

- `get_view` takes `target`, `distance` and `fov_deg` to render from a camera; `set_gaze` takes yaw up to 30 and pitch up to 25; `list_face_markers` lists the precision handles; the scene summary gives `texture_revision`.

## 1.55.1 · 2026-12-21

A fix release for the character round's checks.

### Fixed

- The browser engine builds again: the round's character commands (Add Character, Add Eyes, eye material, mouth, brows, lashes, hairstyles, hair dynamics, Fit Photo, skin, body tissue and the stylised head) time themselves with the engine's own clock, which works in the browser, instead of one that does not exist there.
- `character_pack` is declared like every other engine command: the engine never reaches the network itself; the engine service downloads a pack only when it is asked to.
- Agents can now write `export_lip_maps` to files instead of being refused: the call goes through the file question and the private staging copy, and the question names both strips (`<path>_upper.png` and `<path>_lower.png`).
- The `export_hair` format choice no longer reads as a file argument, and the base64 picture and DNA arguments of `fit_photo`, `inspect_dna` and `import_dna` are declared as not file paths in the service's path check.

## 1.55.0 · 2026-12-21

Bring your own MetaHuman.

### Added

- Import MetaHuman DNA brings a mesh of a DNA file you choose into the scene as an ordinary object to sculpt; Export MetaHuman DNA writes your shape into a DNA template you pick, joints and blend shapes left as the template has them.
- Before every import and every export a warning pop-out says the files are made with Epic Games' MetaHuman, their use is governed by Epic's licence, you are responsible for having the right to use them and for what you make or share with them, and nothing from them is included in or sent by the app. Nothing happens unless you accept it, each time. The warning is in all 23 languages.
- FormSculpt ships, downloads and links no MetaHuman files.
- For agents and scripts: `dna_warning`, `inspect_dna`, `import_dna` and `export_dna`, each DNA call taking the accepted warning word for word.

### Fixed

- Agent calls to `export_hair`, `export_look`, `fit_photo` and the DNA commands now go through the file question and the private staging copy like the other file commands; `export_lip_maps` with a path is refused for agents (the strips come back without it).

### Changed

- The engine links frg-dna from form3d 0.14.0.

## 1.54.0 · 2026-12-21

Photo fitting, facial and body tissue, and the stylised head.

### Added

- Fit Photo fits a Character's face to a front photo of a neutral face. The face is found and its landmarks read on this computer by MediaPipe's models (downloaded once, 1.5 MB); nothing is uploaded.
- Facial tissue: 27 face muscles contract on tissue between the skin and a real skull (BodyParts3D, downloaded once, 620 KB) registered to this head; the skull's credit shows in Help, About while it is on the computer.
- Settle Tissue lets the soft tissue of the breasts, glutes, belly, thighs and upper arms settle under gravity in the current pose, kept as sculpted detail.
- Add Stylised Head adds a cartoon-style head with eyes in its apertures and a painted mouth.
- For agents and scripts: `fit_photo`, `set_face_muscles`, `list_face_muscles`, `settle_body_tissue` and `add_stylised_head`; `character_pack` takes `anatomy` and `vision`.

### Changed

- The engine links frg-photofit, frg-tissue and frg-toon from form3d 0.14.0.

## 1.53.0 · 2026-12-21

Hair dynamics, and hair to Alembic and .fgroom.

### Added

- Hair dynamics: Settle Hair lets the groomed hair fall into place under gravity and wind, touching the head, shoulders and back instead of passing through them; Shake Test shakes the head and lets the hair come to rest. Hair stiffness, damping and wind set it; the result is kept and worked out again after a reshape or a grooming step, and Clear Dynamics returns the groomed shape.
- Export Alembic writes every strand (or the guides) as curves with width, colour, lock and root coordinates; Export .fgroom writes the whole groom with its style, every step and the solved guides.
- For agents and scripts: `simulate_hair` (with its stretch, penetration and tip measures) and `export_hair`.

### Changed

- form3d is pinned at 0.14.0; the engine links frg-hairsim and form3d-export from it, and carries the Momentum Human Rig joint limits notice that comes with form3d-export.

## 1.52.0 · 2026-12-21

Hair: the 26 hairstyles of the groom library grown on every Character's own head, and grooming tools.

### Added

- Hairstyle: buzz cut to long curls, locs, ponytails, buns and updos, grown from recipes on this head, with hair colour and density.
- Grooming tools: Curl, Trim Ends, Gather, Soften and Lighten Tips, each one step; Undo Groom Edit takes the last back. Every step is kept as a record, so reshaping the body grows the same groomed hair again.
- For agents and scripts: `set_hairstyle` and `groom_hair`, which takes any grooming record (sculpt, part, shape, cut, scissors, trim, curl, tint, pin, hold, root length, refine, blend, fit, lock groups, followers, colour).

## 1.51.0 · 2026-12-21

Skin and makeup on every Character, previewed in the app's own path tracer and handed to FormShot as a look record.

### Added

- Skin: a preset from fair to deep, then melanin, blood, flush, sun, freckles, skin oil and subsurface. The colour comes from a spectral model of skin pigment, with regional flush on the cheeks, nose and ears, redness at the elbows and knees, darker under-eyes, mottling and an oilier T-zone.
- Makeup: foundation, concealer, blush, contour, highlight, bronzer, eyeshadow, eyeliner, brow tint, lipstick and lip gloss as layers with a colour and opacity, each mask fitted to the face; layers stack in order.
- The body is painted with the skin, the lips and the makeup, and takes the skin's subsurface colour, so the viewport and the path render show it.
- Export Look saves the look record (skin, eye material, face chart, makeup) FormShot renders; GoF entries carry it too.
- For agents and scripts: `set_skin`, `set_makeup` and `export_look`.

## 1.50.0 · 2026-12-21

The mouth, lips, brows and lashes of every Character.

### Added

- Add Mouth: procedural upper and lower teeth seated by their exact contact, scalloped gums, a crown shadow and tooth, gum and tongue tints, and a tongue behind the teeth, placed inside the head. The lower teeth and tongue ride the jaw, so an open-mouthed expression opens the teeth. Tooth size, lightness and warmth, gum redness and tongue coating change them.
- Paint Lips paints the lips onto the body in a lip colour, with lip lines and wetness from the lip strips; the strips themselves can be exported as PNGs.
- Brows and lashes from the form3d-groom library (12 brow and 8 lash styles), grown on the character's head with a hair colour from fair to black. The library (100 KB) is downloaded once on request, like the bodies.
- The mouth, brows and lashes hang under the character, follow its pose and grow again when the body or face is reshaped.
- For agents and scripts: `set_mouth`, `set_lips`, `export_lip_maps`, `set_brows`, `set_lashes` and `list_groom_styles`; `character_pack` takes `library`.

### Changed

- The engine links frg-mouth and frg-groom from form3d 0.13.0.

## 1.49.0 · 2026-12-21

Eyes: textured eyeballs seated in every Character's eye openings, an iris palette, the eye material, gaze and natural eye motion.

### Added

- Add Eyes gives a Character two eyeballs seated in its eye openings, with a procedural iris and sclera (fibres, crypts, collarette, furrows, vessels) and a glossy cornea that rises at the iris. They hang under the character and follow its shape, pose and head, as part of the same undo step.
- The iris palette: click for the iris colour, Shift-click for a second colour, from slate blue through sage and hazel to warm brown with brightness rising upwards.
- The eye material: iris pattern, colour spread (radial, sectoral, speckled), second colour amount, limbal ring, saturation, detail, pupil size, cornea size, vessels and a seed for a new iris of the same colours.
- Gaze: Look left and Look up turn both eyes; agents turn each eye or aim them at a point, near points converging.
- Preview Eye Motion plays seeded natural eye motion (fixations, glances away, saccades, micro-saccades, drift) on the eyes without undo steps; the same motion with blinks, lids and pupil comes as twelve channels an eye, or as a CSV file.
- For agents and scripts: `add_eyes`, `set_eye_material`, `iris_palette`, `set_gaze` and `generate_eye_motion`.

### Changed

- form3d is pinned at 0.13.0; the engine links frg-look and frg-face's eye motion from it.

## 1.48.0 · 2026-12-21

The face: markers to drag in the viewport, precision handles, fairing, expressions and jaw edits on every Character.

### Added

- Edit face shows a Character's 23 face markers over the viewport. Dragging one sculpts the face through the body's own face shapes, with pinned markers held and the rest of the face kept as still as it can be; Shift moves it in depth.
- Precision handles: Ctrl-drag on the head adds one; up to 256 handles move exactly the surface under them within their reach, solved together.
- Face fairing smooths what was sculpted along the creases at the lids, lips and nostrils, never across them.
- Expressions: 18 built-in expressions at any amount and 72 face controls on the Momentum Human Rig's expression shapes; jaw edits (opening, protrusion, sideways, width at the angles, angle height and the chin's projection, height and width), with expressions acting on the edited jaw.
- The face is kept as settings on the Character, so it follows the sliders, pins, layers and blend and opens with the project.
- For agents and scripts: `list_face_markers`, `drag_face_marker`, `face_precision`, `fair_face`, `set_expression`, `edit_jaw` and `reset_face`.

### Changed

- The engine links frg-facesolve (with frg-face) from form3d 0.9.0.

## 1.47.0 · 2026-12-21

Body layers and body blend: edits on top of the sliders that survive posing, and bodies mixed by region on a radial pad.

### Added

- Body layers on a Character: segment length, width and depth (a longer segment moves its joints), landmark shifts, contours, arm section, shin relief, back surface, foot profile, and breasts and glutes, all in bind space so they survive posing and moving the sliders, with Keep height. The Character section has the common ones; `edit_body_layers` reaches all of them.
- Body blend: mix up to two other Characters on the same base into one by region (head, torso, arms, legs) on a radial pad; the mix is projected back onto the body's own values, and the character's own sliders keep working on its share.
- For agents and scripts: `edit_body_layers` and `blend_bodies`; `get_character` now also gives pins, fat, layers and the blend.

### Changed

- A Character's skeleton now comes from its own evaluation (moved by any layers), so joints and body always agree.
- The engine links frg-layers from form3d 0.9.0.

## 1.46.0 · 2026-12-21

Measurements: tape measures on every Character, pins that hold while you shape, a fat adjustment and CSV.

### Added

- Fourteen tape measures on a Character in centimetres: height, shoulder width, inseam, shoulder height, arm length, and the neck, chest, waist, hip, upper arm, thigh, calf, wrist and head girths.
- Pins: type a value or tick a tape to pin it. The body is fitted to the pinned tapes in stages (the frame, the torso, the limbs, then the hands and head) with the height held exactly, and pinned tapes keep their values while the sliders move.
- Fat adjustment: soft tissue over the whole body, added or taken away with the height, the shoulder height, the neck and every pinned tape held.
- Show tapes draws the tapes over the viewport; Export CSV saves them.
- For agents and scripts: `body_measurements` (with CSV text and, with `lines`, the tape polylines), `pin_measurement`, `adjust_fat` and `export_measurements`.

### Changed

- The engine links frg-measure from form3d 0.9.0.

## 1.45.0 · 2026-12-21

Characters: adult human bodies made from the Momentum Human Rig or the MakeHuman base, shaped with 30 body sliders and handed to FormFabric to dress.

### Added

- Add Character makes a body on the Momentum Human Rig (the default, or its dense LOD 0) or the MakeHuman MPFB2 base, with UVs and a rig of the body's own skeleton and weights, standing on the floor at the origin.
- The Character section: the 30 body sliders in five groups (Body, Torso, Legs, Arms, Head and neck), height in centimetres, age in years from 18 (no body is ever younger), the rest from -100 to 100; each release is one undo step, and what you sculpted on the body is kept. Reset Sliders, Send to FormFabric and Detach Character beside them, in the panel, the Tablet Layout's Scene sheet and the ZUI Layout's Tool palette.
- The bodies (144 MB) are downloaded only when you ask, with Download Bodies or your first Add Character, checked against a SHA-256 FormSculpt carries, into `packs/` in your data folder; `./formsculpt packs bodies` does it from a terminal.
- GoF has a FormFabric target: a rigged GLB with four weights a vertex, and for a Character its base and slider values in `gof.json`.
- For agents and scripts: `character_pack`, `list_body_controls`, `add_character`, `set_body_shape`, `get_character` and `detach_character`.

### Changed

- The engine builds on form3d 0.9.0 (the rig crates keep their behaviour) and links frg-body.
- Tools that renumber vertices (remeshes, dynamic topology, Booleans, decimate, zmodel tools and the others) refuse a Character until it is detached, since its sliders and rig are bound to its vertex order.

## 1.44.0 · 2026-12-20

The rig tools: a Weight brush, the skeleton over your sculpt, a heat view of each joint's weights, sculpting while posed, and rigs on subdivided objects.

### Added

- The Weight brush paints the picked joint's weights like a sculpt brush: radius, strength, falloff, pressure, the mask and the stroke filters all apply, with Add, Subtract, Replace, Smooth, Scale and Sharpen. Mirror X paints the mirror joint (`_l` and `_r`, or left and right) on the other side. One stroke is one undo step.
- Under the Rig buttons: Joint, Skinning (linear blend or dual quaternion), Weight mode, Show skeleton, Weight heat, and Pose axis, Pose angle and Pose Joint, in the panel, the Tablet Layout's Scene sheet and the ZUI Layout's Tool palette.
- Show skeleton draws the bones and joints over the viewport; press a joint to pick it.
- Weight heat shows the picked joint's weights on the surface, from blue (none) to red (all).
- FBX files with a skin open with their rig (clusters, limb nodes and bind pose), as GLB and glTF files already do.
- For agents and scripts: `sculpt_stroke` takes brush `weight` with `joint` and `weight_mode`, and `paint_weights` takes a `falloff` and a pressure on each point.

### Changed

- Strokes made while posed are kept: they are carried back to the rest shape, so they stay through the next pose, Reset Pose, Delete Rig and export.
- On an object with subdivision levels the rig's weights belong to the lowest level and every level follows them; changing, adding or removing levels no longer makes the rig stale, posed or not.
- paint_weights spaces its dabs along the stroke as a sculpt stroke does and uses the brush falloff.

### Fixed

- A project whose rig was saved at another subdivision level, or saved stale, opens instead of being refused.

## 1.43.0 · 2026-12-20

A saved rig on your sculpts, built on form3d, the Form family's shared 3D engine.

### Added

- Rigs that stay with the object: a skeleton, each vertex's weights (up to eight joints a vertex), linear blend or dual quaternion skinning and the pose are saved in the `.fsc` project. Older projects open as before.
- Create Rig makes a rig from an Armature Spheres skeleton (mirrored joints named `_l` and `_r`) and weights it at once; agents and scripts can also give a joint list.
- Auto Weights (voxel, heat, closest bone or hierarchy), Smooth Weights, Mirror Weights, Normalize Weights, Reset Pose and Delete Rig in a new Rig section of the panel, the Tablet Layout's Scene sheet and the ZUI Layout's Tool palette.
- For agents and scripts: `create_rig`, `get_rig`, `delete_rig`, `auto_weights`, `paint_weights`, `smooth_weights`, `mirror_weights`, `normalize_weights`, `set_skinning`, `reset_pose` and `joint_weights` (196 commands in all).
- GLB and glTF export a rig as a skin with its joints, inverse bind matrices and up to eight weights a vertex; a GLB or glTF with a skin opens with its rig.
- FBX export writes the rig as a skin with a cluster per joint, the joints as limb nodes and a bind pose.

### Changed

- Pose Joint on an object with a rig turns the rig's joint, the mesh follows the saved weights, and the pose is kept; on a skeleton-built object with no rig it works as before.
- Building the engine first fetches the form3d pack and checks it against its record (`FORM3D_ARCHIVE` names a local copy).

## 1.42.1 · 2026-12-16

A small fix release.

### Fixed

- The Android app builds again: the build fetches Python's Android runtime from Google's mirror when Maven Central turns it away, and checks it against a pinned fingerprint.
- The Android build uses the maturin version that pydantic-core needs to build its Android wheel.

## 1.42.0 · 2026-12-15

FormSculpt for Android, your own language model provider with an Assistant that sculpts through FormSculpt's commands, OpenCode and Ollama in the dock, and FormSculpt's own titlebar on Linux and Windows.

### Added

- FormSculpt for Android (Android 14 and newer, arm64): the same engine and window on the device, the desktop layout on DeX and Chromebooks, the Tablet Layout on tablets and phones, every menu in the window's own row. `.fsc` projects and GLB, glTF, OBJ, STL, 3MF, PLY and USDA meshes open from other apps, and saves and exports go through Android's save sheet. The viewport draws with WebGL2; heavy steps such as remeshing, booleans, baking and path renders take longer on a phone or tablet.
- Providers (Edit, Providers..., also from Preferences): OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama and LM Studio, or any OpenAI-compatible provider of your own, with its address, model list and key. Keys stay in the system keychain, or encrypted where there is none.
- The Assistant (Window, Assistant): the model you chose changes the scene through FormSculpt's own commands, each change one undo step. Off until you turn it on in Providers.
- OpenCode and Ollama in the dock, with Install buttons; an OpenCode tab is connected to FormSculpt's tools, and an Ollama tab runs the model chosen for the Ollama provider.
- On Android the dock has the Assistant, Ollama by its address, and Claude Code, Codex, OpenCode and Grok Build when Termux has them.
- Linux and Windows: FormSculpt's own titlebar in every layout, with the menus, minimise, maximise or restore, close and resize edges. On Linux, Use the Desktop's Titlebar (View, and Preferences) switches to the desktop's own titlebar.

### Changed

- Grok is now named Grok Build everywhere.
- macOS: the menus are only in the menu bar at the top of the screen; Menus in Window is gone.

## 1.41.0 · 2026-12-13

The sculpting guides with no limits left: the brush reach shows exactly what a stroke will move, Radial guides work at any count, Mirror Y and Z have switches, and Accumulate off mirrors exactly.

### Added

- Mirror Y and Mirror Z switches beside Mirror X, also in the Sculpt menu and the palette. Their planes show as a green (Y) and a blue (Z) symmetry line.
- Mirrored cursors: turn off the dots and rings on the symmetry copies while keeping your own cursor on the surface. On by default, beside Surface cursor, and Show Mirrored Cursors in the Sculpt menu and the palette. Symmetry line, Surface cursor, Mirrored cursors and Brush reach can each be turned off on its own.
- `brush_reach` (MCP and the command registry): where one dab would land, every symmetry copy's centre, and each vertex it would move with its weight, without changing anything.

### Changed

- Brush reach now shows the engine's own weights, so it follows Front faces only, Connected only, Same group only, Keep sharp edges, Depth mask, Focal shift, hidden faces and the mask exactly as a stroke does, and updates as soon as you change any of them.
- Radial guides work at any count up to 150: every copy gets its dot and ring, and the sector lines thin out instead of covering the model when they get very close together.

### Fixed

- With Accumulate off and symmetry on, strokes on the mirror line are now exact mirror images too.
- No stray marks between neighbouring symmetry copies' rings.
- In Keyboard Shortcuts, the row you were changing no longer keeps saying "Press the new keys" while a conflict is offered.

## 1.40.0 · 2026-12-13

Hold Shift to smooth, and bind Shift, Ctrl, Alt or Cmd on its own to any command (issue 27).

### Added

- Hold to Smooth: hold Shift while using a sculpting brush (Draw, Clay Strips, Inflate and the others) and it becomes Smooth; let go and your brush comes back, as in Blender. Shift chords such as Shift+W work as before and never flash the Smooth tool. Mask, Paint, Smudge and the shape and click tools keep Shift's own meanings. Change or remove the key in Keyboard Shortcuts; from the palette or the menu, Hold to Smooth switches on until you choose it again.
- Keyboard Shortcuts accepts a modifier key on its own: press and let go Shift, Ctrl, Alt or Cmd (Mac) to bind it, and a conflict is reported as for any other key.

### Changed

- Shift with a press on the model now smooths instead of moving the view. A Shift drag that starts off the model still moves the view, and the middle and right buttons move it as always. Remove the Shift binding from Hold to Smooth to have the old behaviour back.

### Fixed

- Holding Shift and pressing in the viewport no longer selects the text of the surrounding panels.
- With the ZBrush layout's own Shift smoothing and a held key at once, letting go no longer leaves you on the wrong brush.
- The three new phrases are translated in all 23 full languages (machine-written).

## 1.39.0 · 2026-12-13

See where symmetry mirrors and what the brush will touch: a symmetry line, a cursor that lies on the surface, and a preview of the brush's reach (issue 26).

### Added

- Symmetry line: where Mirror X's plane crosses the model, a thin red line is drawn on its surface, and with Radial (up to 8) a gold line along each sector's edge. It follows Local symmetry, hides behind the model like the surface does and keeps the same width at any zoom. On by default.
- Surface cursor: a dot where the brush will land and a ring at the brush's size lying on the surface, with a matching dot and ring for every symmetry copy, so you can see each place a stroke will reach before you press. Over empty space the flat ring is shown as before. On by default.
- Brush reach: the part of the surface the brush will move is tinted, strongest where the brush pulls hardest, following the falloff you chose (the drawn curve too) and fading where the model is masked. Off by default.
- All three are switches beside Mirror X, commands in the palette and the Sculpt menu (Show Symmetry Line, Show Surface Cursor, Show Brush Reach) that can take a shortcut, and are remembered in this browser.
- The six new words are translated in all 23 full languages (machine-written, not yet reviewed by native speakers).

## 1.38.1 · 2026-12-13

Symmetry sculpts both sides alike: Grab with Mirror X no longer tears the side you grab.

### Fixed

- Grab and Elastic with Mirror X (or any symmetry) moved the mesh near the mirror plane unevenly: the side you grabbed tore into thin spikes while the other side moved smoothly, because each mirror copy's pull overwrote the other where they overlap. The copies' pulls are now blended, so both sides move as mirror images and the middle stays on the plane (issue 26).
- The other sculpting brushes with symmetry now work out every mirror copy from the same surface, so strokes on or near the plane come out exactly mirrored instead of slightly different on each side.

## 1.38.0 · 2026-12-11

Grok Build gets FormSculpt from `./formsculpt agents install`, and the string extractor reads the terminal dock's own English.

### Added

- `./formsculpt agents install` registers FormSculpt with Grok Build too, as `[mcp_servers.formsculpt]` in `~/.grok/config.toml` (`$GROK_HOME/config.toml` when GROK_HOME is set), so Grok started outside this folder and outside FormSculpt's dock has FormSculpt's tools. Only FormSculpt's own table is replaced; every other line of the file stays as written, the old file is kept as `config.toml.bak`, and a `formsculpt` server that FormSculpt did not write is left alone. `agents install grok` sets up Grok alone.

### Fixed

- `./formsculpt i18n extract` no longer takes the terminal dock's key names (`tourAskTitle`, `modeAsk` and others) for interface text, and now collects the dock's own sentences ("Close this tab", the guide, the Install and Outside agents wording) from its string table, so translators are asked for the words the window shows. `strings.json` is what extract writes, and running it again changes nothing.
- The terminal dock's first-run guide, Install and More agents rows, the Outside agents question, Chat's modes and its error messages are now translated in all 23 full languages (machine-written, not yet reviewed by native speakers).

## 1.37.0 · 2026-12-11

The Form suite release: Grok as the fifth agent program, Install buttons, Windows starts that no longer fail through cmd.exe, the AppImage in the applications menu, the family interface size, and 26 themes with FORM-DARK.

### Added

- Grok (xAI's Grok Build, the `grok` program) is the fifth agent program beside Claude Code, Codex, Cursor and Antigravity: a button and a More agents row in the terminal dock, a tab already connected to FormSculpt's tools (its entry goes into a `.mcp.json` in Grok's own tab folder, only while the tab is open), and `FSC_GROK_BIN` to point at a copy of your choice.
- Install buttons: a program that is not on the computer gets an Install button in the dock's More agents menu (and Claude Code's not-installed note gets one too). One click runs the maker's own installer in a new terminal tab, PowerShell on Windows and your login shell elsewhere, with the command shown; when it is done the program opens. The command palette has Install Claude Code, Codex, Cursor, Antigravity and Grok.
- The shared dock is module 2.3.1, and it opens on Claude Code when it has no tab and Chat was not the last one shown.
- Linux AppImage: FormSculpt adds itself to your applications menu, with its icon, the first time it starts, and keeps the entry pointing at the AppImage when the file moves. A notice says so once with a Remove button, and Preferences > "Add to the applications menu (AppImage)" turns it off or on at any time. The deb and rpm are not affected.
- Interface size for the whole window: 75, 90, 100, 110, 125 or 150%, or any value from 50 to 200%, in Preferences and in the settings panel, and View > Interface Size with Zoom In, Zoom Out and Actual Size on Ctrl/Cmd `=`, `-` and `0`. In the desktop app it is the window's own page zoom, so text stays sharp, and it is applied before the window first paints.
- Themes: 26 in all. FormSculpt's own five stay (Follow NodeMode, Form family theme, Dark, Light and High contrast) and the Form family's are added: FORM-DARK, AMOLED Black, Studio Dark, NodeMode Dark, GitHub Dark, Midnight Blue, Forest, Ember, Violet Haze, Slate, Mono Ink, Deep Ocean, Rose Noir, Terminal Green, Graphite and Dusk, and the light Sand, Paper, Mist, Sage and Blossom.

### Changed

- New users start on FORM-DARK with FormSculpt's gold accent (`#f7d08a`). If you have already chosen a theme or an accent, it stays exactly as it was; the new themes are there to switch to.
- Text on the accent colour (primary buttons, the ZUI layout's pressed Lightbox buttons) turns black or white by contrast, so it stays readable on any accent.
- AMOLED Black is black on every surface, panels and fields included.
- The old Interface size (Small, Normal, Large), which zoomed only the side panel, is replaced by the interface size above. A kept Small becomes 90% and Large 110% once, on the first start of this version.
- Chat sends your message to Claude Code on standard input instead of as a command-line word, so any message (with `%`, `&`, quotes or line breaks, and of any length) reaches it as written.

### Fixed

- Windows: Claude Code installed as a `.cmd` starts in the dock and in Chat. Its connection settings and FormSculpt's instructions go in private files instead of the command line, paths with spaces use their short names, and a first prompt that cmd.exe would change is typed into the tab when it is ready instead of being refused. Codex's settings are written so cmd.exe passes them unchanged.
- Windows: the Terminal tab starts your shell when `COMSPEC` is quoted or points at a file that is gone (cmd.exe from PATH, then PowerShell), and in a folder with spaces.
- Windows: the installer ends a running FormSculpt engine before it replaces or removes its files, so updating while the app is open no longer stops with a file-in-use error.
- A prompt sent to a Claude Code tab that is already running arrives whole even when it has several lines.
- The agent finder is the family's 1.2.0: it knows Grok and each maker's install line (Cursor's for Windows too), and on Windows it gives a program or file whose path has a space by its short name before refusing to start it.

## 1.36.2 · 2026-12-10

A fix release for the Linux AppImage on Wayland desktops.

### Fixed

- Linux AppImage: FormSculpt no longer crashes at start on Wayland desktops (issue #22). The AppImage carried its own, older copies of the Wayland libraries; it now uses the system's copies when there are some, so starting it with `LD_PRELOAD=/lib/x86_64-linux-gnu/libwayland-client.so.0` is no longer needed. `FORMSCULPT_BUNDLED_WAYLAND=1` keeps the AppImage's own copies. The deb, rpm and Flatpak do not carry these libraries and are not affected.

## 1.36.1 · 2026-12-10

The agent surface brought to the family MCP standard: the window and agents each need their own key, and every change an agent asks for is put to the person first.

### Changed

- The window claims its key with a one-time code the launcher prints to the terminal (or the desktop shell passes), not by being first to ask; a second claim is refused and the claim survives a reload.
- Every service route and `/mcp` needs a key except health, version, capabilities and the claim itself. Pictures and the event stream use short-lived signed tickets bound to one address.
- Agents use a per-launch agent key (`mcp-agent.key`) that opens `/mcp` and nothing else; `./formsculpt mcp` sends it.
- Each changing agent call is asked about in the window, showing the agent's name and every argument, with deny, once, or always for that tool (never offered for tools that run code or change settings). At most four questions wait, for 90 seconds; with no window open the call is refused.
- Paths an agent gives are used exactly as given. Files in the Agent folder or a folder you granted need no path question; anything else is asked about every time, and nothing outside is opened before you answer. A file or folder that changes between the question and the call, including one deleted and replaced under the same name, is refused.
- Reads go through private copies; writes are staged and published without replacing anything, and every file a call would write is named in the question.
- `bridge_send` and `gof_send` are window-only for agents.
- Every tool declares a title and its four hints, and refuses unknown or mistyped arguments with an error naming what it takes.

## 1.36.0 · 2026-12-09

Faster drawing with face groups, the UV checker and shadows on, and a first measurement of brushes on the GPU.

### Changed

- With face groups or the UV checker shown, strokes no longer redo the whole mesh's display copy every frame, only the part the brush changed: on a 1.3 million triangle mesh that work went from about 300 ms to under 40 ms over a stroke.
- With shadows, the ground shadow or subsurface on, the shadow map is drawn again only when the light or a mesh changes, so orbiting with the light fixed in the scene draws each frame with one pass less.

### Added

- A WebGPU prototype of the Smooth brush and a benchmark that checks it against the engine's maths and times both (`frontend/e2e/gpu_smooth_bench.py`). It is not used by strokes yet.

## 1.35.0 · 2026-12-09

Faster smoothing, faster desktop builds on Intel and AMD, browser strokes that keep every sample, and a 64-bit browser engine for very large scenes.

### Changed

- Smooth and Relax are faster in the app and the browser (a fifth on the test mesh), with exactly the same result.
- The desktop engine on Intel and AMD processors uses instructions every supported machine has: rendered views are up to a third faster, subdivision and dynamic topology about a tenth.
- In the browser, a fast stroke no longer drops pen samples while the engine is busy: they are processed together, so the stroke matches the desktop app's.

### Added

- `./formsculpt engine pgo` builds the desktop engine with profile-guided optimisation (`FSC_PGO=1 ./build_app` for the desktop app).
- `./formsculpt engine wasm64` builds a 64-bit browser engine that can use more than 4 GB, loaded with `?engine=wasm64` (Chrome and Firefox; single thread and a little slower than the default engine).

## 1.34.0 · 2026-12-09

The pause when you lift the pen after a dynamic topology stroke is gone, and the desktop app keeps up with a fast pen.

### Changed

- Lifting the pen after a dynamic topology stroke no longer rebuilds the mesh's search structures: on a 1.3 million triangle mesh the pause went from about 290 ms to 44 ms, with exactly the same result.
- A long dynamic topology stroke no longer has an occasional 100 ms hitch partway through; it is now under 50 ms.
- In the desktop app, pen samples that arrive while the engine is busy are processed together and sent back as one update: a burst of 120 draw samples finished in 149 ms instead of 356 ms.
- The desktop app's engine service stays responsive while the engine works: during a voxel remesh it used to stop answering for over a second; now it answers within a few milliseconds.

## 1.33.0 · 2026-12-09

Brushes on subdivided and remeshed meshes are two to five times faster, in the desktop app and in the browser.

### Changed

- Subdivide, Voxel Remesh, Decimate, Quad Remesh and Field Remesh now number the new mesh's vertices by where they are, so the vertices under the brush sit together in memory. On a 1.3 million triangle sphere, a 60-sample draw stroke went from 197 ms to 91 ms in the app and from 315 ms to 130 ms in the browser; smooth from 1.2 s to 0.23 s and from 1.5 s to 0.38 s. Dynamic topology strokes and rendered views are about a third faster. The shape, mask and paint are unchanged; only the numbering differs.
- The viewport uploads only the parts of the mesh a stroke changed. On a subdivided mesh it used to send most of the mesh to the GPU on every frame of a stroke: over one test stroke, 2.9 MB instead of 103 MB.

## 1.32.0 · 2026-12-09

A permanent sculpting benchmark for the app and the browser, and the viewport uploads a stroke's changes once per frame.

### Added

- `./formsculpt bench perf [small|full] [runs]` times one fixed sculpting sequence (subdivide, draw, clay and smooth strokes, a dynamic topology stroke with its pen down and pen up, the mesh payload, a rendered view and a voxel remesh) in the desktop engine and in both browser engine builds, and prints them side by side.
- CI runs the benchmark on Linux and macOS and shows the timings in the job summary.

### Changed

- When several stroke updates arrive between two frames, the viewport now sends them to the GPU once instead of once each. With face groups or the UV checker shown, this also saves a whole-mesh refresh per extra update.

## 1.31.0 · 2026-12-09

Brushes and dynamic topology are faster again in the desktop app and in the browser, and the browser now runs most work within about 1.2 to 1.6 times the app's time.

### Changed

- Brush strokes do less bookkeeping per dab: draw and clay samples on a 1.3 million triangle mesh take about a fifth to a third less time in the app and in the browser than in 1.30.0, with exactly the same result.
- Dynamic topology no longer rebuilds the mesh's connectivity or searches the whole mesh on every dab, only the part around the brush. A 30-sample stroke on the mesh above takes about 60 ms in the app (190 ms in 1.30.0, 970 ms in 1.29.0) and about 100 ms in the browser (270 ms in 1.30.0).
- Dynamic topology gives the same result every time for the same stroke.
- The browser engine is built with whole-program optimisation.

## 1.30.0 · 2026-12-09

Dynamic topology, remeshing and big meshes are much faster in the desktop app and in the browser, and the browser now sits close to the app.

### Changed

- Dynamic topology strokes are about five times faster. On a 1.3 million triangle mesh, a 30-sample stroke went from 0.97 s to 0.19 s in the desktop engine and from 1.4 s to 0.27 s in the browser. Each dab used to rebuild the mesh's search structure and normals for the whole mesh; now it updates only what the brush changed.
- The window no longer fetches and re-uploads the whole mesh after every dynamic topology dab. The engine sends only the triangles and vertices that changed (170 KB on average in testing, where the mesh above is about 66 MB), and the viewport patches them in place. During a dynamic topology stroke on a 327,000 triangle mesh in the browser, the window's own work fell from 10.4 s to 0.15 s.
- Voxel remesh is faster: 2.9 s to 1.4 s in the desktop engine and 3.6 s to 2.3 s in the browser on the mesh above, with exactly the same result.
- The mesh's search structure, used by every brush, pick and remesh, is built on every core.
- The browser engine uses WebAssembly SIMD.

### Fixed

- After a stroke that changed the topology, the window could keep the stroke's mesh numbering while the engine had renumbered it, so the next stroke's changes could land on the wrong vertices. The window now fetches the mesh once when such a stroke ends.

## 1.29.0 · 2026-12-09

FormSculpt in a browser, with no engine service behind it, stays responsive while it sculpts and uses every core.

### Changed

- The browser engine now runs in its own worker instead of on the page's main thread. Remeshing, booleans, subdividing and every brush dab no longer freeze the window: in the same scene, a voxel remesh that held the page for 2.2 s now leaves it answering input within 0.13 s.
- When the page is served cross-origin isolated (the headers `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`), the browser engine runs its parallel work on every core, as the desktop engine does: rendering views, bakes, voxel remeshing, face normals and stepping between subdivision levels. Without those headers it uses one core, still off the main thread.
- While a brush dab is still being worked out, newer pointer moves replace one another instead of queuing behind it, so a slow dab never leaves the brush trailing the pen.

### For developers

- `./formsculpt engine wasm` also builds the threaded browser engine, `frontend/public/engine/fsc_engine_mt.wasm`, which needs `rustup component add rust-src` (now in `rust-toolchain.toml`). Without it the threaded build is skipped and the window uses the single-thread one.

## 1.28.0 · 2026-11-30

Menus stay under the menu bar, are never taller than three quarters of the window, and show when there is more below.

### Added

- A menu with more rows than fit now fades its bottom rows and shows a small pill with a down arrow at its bottom edge. Both go away when you reach the last row and come back when you scroll up. This holds for the bar menus, their submenus, the right-click menus and the Home screen's sculpt card menu.
- About formsculpt (Help menu) has a Third-party notices section with the full licence texts of everything bundled into the app. The same text ships beside the app as `THIRD-PARTY-NOTICES.txt`.

### Fixed

- A long menu from the menu bar (Sculpt, Mask, Object, View and others in a small window) no longer jumps up over the bar to the top of the window. It opens under its title and is at most three quarters of the window tall, and you scroll it for the rest. The ZUI layout's all-menus button does the same.
- Submenus no longer climb above the menu bar, and take the same height limit.
- Right-click menus (viewport, object list, panel buttons and toolbars) still open at the pointer, but no longer cover the menu bar, and a long one is at most three quarters of the window tall.
- On Windows, agent programs installed through npm, pnpm or bun are found whatever the letter case of their launcher, and start directly.

## 1.27.1 · 2026-11-29

Safer saves, a kept autosave from the last session, and stricter checks when FormSculpt opens files and starts agent programs.

### Fixed

- The first autosave of a new session no longer replaces the one the last session left: it is kept as `autosave.previous.fsc`, and Recover Autosave opens it. Recover Autosave also works when that earlier file cannot be kept.
- With `FSC_DATA_DIR` set, the autosave folder lives in that data folder, so two data folders no longer share one autosave.
- Saving a sculpt, exporting a mesh and saving a LightCube shelf now write the whole file first and then put it in place, so a failed save keeps the earlier file.
- Importing a glTF reads its side files only from the glTF's own folder, and refuses side file names it cannot place there safely.
- Chat now uses a token of its own for each answer, which ends when the answer does, as the agent tabs already do. The window's own token stays inside FormSculpt.
- On Windows, agent programs installed through npm start directly instead of through the command interpreter. Other `.cmd` and `.bat` programs still run through it, and any argument holding a character the interpreter would treat specially is refused, with a message that points to standard input or a file for long text.

## 1.27.0 · 2026-11-21

A true-black theme for OLED screens, AMOLED Black, as in the other Form apps.

### Added

- New theme, AMOLED Black (Theme menu, Preferences and the View section): a true-black window for OLED screens, with panels told apart by their borders and the window's own accent. Every layout follows it: the panel layout's bar, rail and inspector, the ZUI layout's shelves and title bar, the tablet layout's floating bars, menus, dialogs, the agent panel and its terminal, and the viewport's background. It is black from the window's first frame. Form family theme also follows it when the family's shared theme is AMOLED Black.

### Fixed

- The viewport's background now follows a theme's black: the bottom of High Contrast's gradient did not turn black.
- The Show Terminal command's description now says the panel is under the viewport or at its right, in every language.

## 1.26.0 · 2026-11-21

The agent panel can move to the right, as in the other Form apps.

### Added

- The side button in the agent panel's header now moves it from the bottom to a column directly to the right of the viewport, and back, in the panel, ZUI and tablet layouts. The viewport narrows once; the rail, the inspector and the ZUI shelves only get taller when the bottom row empties. The side is remembered and is in place from the window's first paint.

### Fixed

- In the tablet layout the two top corner bars no longer overlap when the viewport is narrow (a window about 1000 px wide, or the agent panel on the right): the right bar moves to a second row under the left one, and the views, view cube and tool palette under it start one row lower.

## 1.25.0 · 2026-11-20

The agent panel's guide and the start page name all four agent programs: Claude Code, Codex, Cursor and Antigravity.

### Changed

- The agent panel's first-run guide now says that Codex, Cursor and Antigravity each get a button of their own in the panel when they are on this computer. The panel is the same as in the other Form apps (version 2.2.1).
- The start page's Agents entry now reads "Claude Code, Codex, Cursor, Antigravity".

### For developers

- The backend tests use stand-ins for Claude Code, Codex, Cursor and Antigravity, and refuse to run if a real one would be found instead.
- `./formsculpt agents check` also says when the agent panel's files are not the version this app expects, and the pull request checks now run it.
- The pull request checks' shell syntax step no longer reads the setup folder's markdown log as a script.

## 1.24.0 · 2026-11-20

Chat replies and pictures reach FormSculpt's own window only, and on Windows the app holds its engine and says why a start failed.

### Changed

- Chat replies as they stream, and the pictures Claude looked at in Chat, are now given only to FormSculpt's own window; anything else is told "Only the formsculpt window can do this".
- On Windows the engine runs together with the app and ends with it, however the app ends, along with anything the engine started.
- The app waits up to 90 seconds for its engine. If the engine cannot start, a message says why, shows the engine's last lines, its exit code and where its log is, and it appears before the loading window closes.
- On Windows the engine runs without a console window. Building with `FSC_ENGINE_WINDOWED=0` keeps the console.
- The README's status now says that FormSculpt is released, and built and tested on macOS, Windows and Linux.

## 1.23.0 · 2026-11-20

Only FormSculpt's own window can change things, and the engine starts and stops cleanly.

### Changed

- Only FormSculpt's own window can change your scene, settings and files, open or type into a terminal, start Chat or answer the prompt that lets outside agents work. The engine gives a key to its own window when it starts and asks for it on every such request; anything else is told "Only the formsculpt window can do this". Outside agents still come in through FormSculpt's MCP server and still need your yes in the window.
- A second FormSculpt engine on the same data folder is refused with a sentence that names the one already running, and an engine left running after its app was gone is ended and replaced when the app starts again.
- The engine stops when the app that started it is gone, however the app ended.

### Added

- The engine keeps a log in its data folder, `Logs/formsculpt-engine.log`, and keeps its error output there too when it runs without a console.

## 1.22.0 · 2026-11-20

The terminal dock is now the Form family's shared agent dock 2.2.0, with Codex, Cursor and Antigravity beside the shell, Chat and Claude Code.

### Added

- Codex, Cursor and Antigravity open in dock tabs, each with FormSculpt's MCP server already connected. The dock's More agents menu says which of the four programs are installed and gives the install line of each that is not.
- Each agent tab gets its own token for FormSculpt's MCP server, from its environment (Claude Code, Codex, Cursor) or from `.agents/mcp_config.json` in its working folder, mode 0600 (Antigravity); the token ends, and Antigravity's entry is removed, when the tab closes.
- The agent programs are found however the app was started: the Claude Code path setting, the `FSC_CLAUDE_BIN`, `FSC_CODEX_BIN`, `FSC_CURSOR_BIN` and `FSC_ANTIGRAVITY_BIN` overrides, the engine's PATH, the known install folders, then your shell's PATH.
- `./formsculpt agents check` validates the agents kit, `agents sync` also writes `agents/manifest.json`, and `agents install` registers FormSculpt with Antigravity too.

### Changed

- The dock can dock right in other Form apps; here it stays under the viewport in all three layouts. Its height and open state carry over from the old dock.
- A Claude Code tab now gets a token of its own instead of the window's, and no token travels on a program's command line.
- `agents install` leaves alone a `formsculpt` server in Cursor's or Antigravity's settings that it did not write, and does not copy the modeling skill again when it is already there.

### Removed

- The old terminal dock (`frontend/src/ui/terminal.ts`, `frontend/src/ui/terminal-dock.ts`); its stylesheet keeps only the Chat pane's styles, as `frontend/src/styles/chat.css`.

## 1.21.1 · 2026-11-18

- Mac builds are signed with the new Developer ID and notarized by Apple, so macOS opens the downloaded app without asking first. Nothing in the app changed.

## 1.21.0 · 2026-11-16

The window gains Save As, Rename, Open Recent, Close Sculpt and a full Preferences dialog, asks before an open replaces unsaved work, and the desktop app now says why when its engine does not start.

### Added

- File > Save As saves the sculpt into the library under the name you type, and refuses a name another sculpt already has. Home's card menu gains Rename, with the same rule.
- File > Open Recent lists the library's recent sculpts, and File > Close Sculpt returns to Home after asking about unsaved changes.
- Preferences is one dialog for the settings the app already has: theme, layout, language, Menus in Window, the two Home preferences and the keyboard shortcuts.
- The tablet and ZUI layouts have a Menu button on Windows and Linux that opens the full menu list.
- When the service does not answer at load, a notice says the window runs on the browser engine and what that means, with Retry. Home on the browser engine offers the ten starting meshes.
- `formsculpt.bat` has the shell launcher's commands: install-desktop, freeze, desktop dev and build, app, doctor, test, bench, mcp, script, i18n, agents, clean, and engine check and wasm.
- CI compiles the desktop shell on Linux (`cargo check --locked`).
- Regression tests for the sculpt library and its Trash, names that could leave the library, the service staying on loopback, bad export and MCP requests, a NodeMode that never answers, crafted and cut-off files in every format, bad command arguments, stroke samples that are not numbers, textures after undo and commands refused under subdivision levels.

### Changed

- File > Open, a dropped file, opening a sculpt from Home and a file handed over by the desktop app now ask first when the sculpt has unsaved changes, as quitting does.
- Dialogs, menus, buttons, text fields and check boxes use the Form family's look.
- A macOS build from source installs the same pinned Python package versions as Linux and Windows.
- CI actions are pinned to the Form family's versions.

### Fixed

- Desktop: the app says why when its engine is missing, blocked or ends during start, asks Keep Waiting or Quit after a silent minute instead of keeping the splash up for ever, and offers Restart or Quit when the engine stops while the window is open.
- Desktop: the engine removes the unpacked folders earlier launches left in the temporary folder, Windows included.
- Desktop: the update feed is the family download store (`https://dl.formai.studio/formsculpt/updates/latest.json`) instead of a GitHub release page on the old organisation that the public cannot read.
- Desktop on Linux: two copies with different data folders (`FSC_DATA_DIR`) run side by side; the same folder still hands its files to the running window.
- Home: undoing New Scene or Close Sculpt always brings back the sculpt's link to its library entry, so the next Save updates it instead of making a new one, even when the window missed a reply from the engine. The quit question no longer reports unsaved work after such an undo.
- Delete and Backspace no longer delete the selected object while a slider or check box has focus.
- On macOS, Option with a letter types its character in text fields again.
- A theme switch restyles open terminals and the viewport backdrop at once.
- In the ZUI layout, Space, Tab and letter keys no longer act while a button has focus.
- Home: a card whose picture failed to load no longer reloads it on every render, and the confirm bar for a destructive action no longer pushes the page down. Folded section headings show a focus ring.
- Service: exporting with an object id of 0, a negative id or one too large for the engine answers 400 with the reason instead of a server error, and an MCP tool call whose arguments are not an object says so instead of claiming the tool does not exist.
- The Blender add-on's Live and Watch GoF toggles work again after a Blender restart without switching them off and on.
- `formsculpt.bat serve` honours `FSC_PORT` and builds only when needed, and `formsculpt mcp` starts the engine on Windows.
- `./formsculpt i18n extract` writes the same file on every run.

### Notes

- Nothing in this release was run on macOS or Windows. The desktop shell was compile-checked on Linux only; the macOS Option key fix, the Windows launcher and the Blender add-on fix were checked by reading, not run. No signing ran.

## 1.20.0 · 2026-11-15

FormSculpt joins the Form family standard for Home, the menu bar and the splash, with a full review of the engine, the window, the service and the desktop app behind it.

### Added

- Home: a start screen over a sculpt library. A side panel carries Start, Recent, Templates and Trash with counts, the open sculpt, Agents, Local only and Preferences; the main column shows your recent sculpts with previews and the templates, with filters and search. It shows at launch and when the sculpt is closed by New Scene (two preferences, both on by default), Esc leaves it while a sculpt is open, and the brand mark, File > Home and Alt+Ctrl+H (Alt+Cmd+H on macOS) bring it back. The tablet and ZUI layouts each get a Home button.
- The sculpt library: sculpts live in the existing LightBox project folder, with no migration. From Home you can open, duplicate, move to Trash, restore, delete for good and empty the Trash, each with an undo toast or a confirm bar.
- Templates: ten starting meshes built from the engine's own primitives, each making a new sculpt in the library.
- The family menu bar: one menu list feeds the bar in the window and the native macOS menu bar, with the application menu first, File starting with Home and ending with Exit, and Edit (Cut, Copy, Paste, Select All) acting on a focused text field. A "Menus in Window" preference keeps the bar in the window on macOS.
- The family splash, with the app's own icon and "Starting formsculpt".
- Double-clicking a `.fsc` file opens it in the one running window; a second launch no longer starts a second app.
- Quit, Cmd+Q and the window's close button ask first when the sculpt has changes that are not saved.
- Home's and the menu bar's strings in every language.

### Changed

- File > Save now saves into the sculpt library. The former download of `scene.fsc` is its own command, Save Project File.
- The desktop app's engine takes port 8260 when it is free, so the Blender add-on, `./formsculpt mcp` and scripts find the open app; it falls back to a free port as before.
- A glTF file whose data has no buffer view (Draco or sparse) is refused with a message instead of importing as zeros, and one entry of a `.fsc` or 3MF archive may unpack to at most 4 GiB.
- The service listens on 127.0.0.1 only; the `FSC_HOST` setting is gone.
- `scene.add_group` no longer shows Ctrl+G, which Group already owns.

### Fixed

- Files: small crafted or cut-off PLY, glTF, USD, FBX, PNG, Radiance HDR and `.fsc` files no longer crash the engine, ask for gigabytes of memory or freeze the window; each is refused with a message.
- Sculpting: a stroke sample that is not a number no longer writes broken vertices into the mesh, and a degenerate face no longer aborts a dynamic topology stroke.
- Undo: a painted texture ended by a topology, UV or level step comes back on undo, and the undo after it no longer fails.
- Levels: retopology, groom and a sculpt returning from another app refuse an object with subdivision levels instead of breaking them.
- Commands: bad arguments (an empty stroke, a repeated id in Merge, a very small Insert size, an id that is not a whole number, paint layer commands after a topology change) are refused instead of aborting the engine or acting on the wrong object. Splitting an object keeps its UVs.
- Viewport: the scene comes back after a lost WebGL context instead of staying a white canvas; a resize no longer shows a blank frame; painted textures are freed when a mesh is replaced; a textured object no longer flashes untextured on every edit.
- Window: an older, slower refresh can no longer put an older scene back; View > Export Layout really saves in the desktop app; locks and other per-object state no longer land on the next project's objects.
- Interface: a drag in the object list released outside the list no longer re-parents the next object you click; layout keys no longer run behind an open dialog; folded panel sections are remembered in every language; the tablet layout's menu sheet no longer covers the bar that opens it.
- Service: Send to NodeMode no longer freezes the service while the other side answers; bad export ids and malformed MCP requests answer with the reason instead of an error 500; Chat's Claude Code process ends with the service.
- Desktop: the app carries the example plugins; the engine is asked to stop on quit and removes what it unpacked into the temp folder (Windows still leaves part of it).
- Windows from source: `formsculpt.bat install` builds the engine's Python module, so the service no longer answers 503 on every engine route.
- The Blender add-on's website link names the right organisation.
- Home: undoing a New Scene brings the sculpt back still linked to its library entry, so Save updates it instead of making a second entry.
- Home: after Undo of a delete the cards come back at once without pushing their neighbours, and Home leaves only when the workspace shows the new sculpt, never the previous one's mesh and rows.
- Browser engine: Home's library no longer acts on the service's scene while the window runs its own engine; New sculpt there makes a blank scene with a sphere.
- Home's sub line, section titles and hero button sit where formdeck's do.
- The open sculpt's name shows in the title row and in the window title.
- Preferences is a command: Edit > Preferences and Ctrl+, (Cmd+, on macOS, where it also sits in the application menu) open the dialog.

### Notes

- Nothing in this release was run on macOS or Windows. The desktop shell was compile-checked on Linux only, and the native macOS menu bar, Alt+Cmd+H beside the system's Hide Others, and the signed app were not run.
- There is no autosave per sculpt; the single autosave slot and Recover are unchanged.

## 1.19.6 · 2026-11-04

- The README hero shows the icon bust as white plaster, using a plaster matcap.

## 1.19.5 · 2026-11-03

- The README follows the Form family template, with real screenshots under `docs/images/`.

## 1.19.4 · 2026-11-03

- The app icon is the unified v3 icon on the desktop, the favicon, the splash and in the README, and the favicon is now a PNG.
- The desktop app and its window are named FormSculpt.
- The repo is co-owned by gbarnai (CODEOWNERS).

## 1.19.3 · 2026-10-31

- The Windows desktop app no longer opens to a blank window on PCs where an installer set the `.js` file type to `text/plain` in the registry: the engine now serves scripts and stylesheets with their real types.

## 1.19.2 · 2026-10-30

- The desktop app builds on Windows: the install finds `python` and the Windows venv layout, and the engine freeze hands PyInstaller Windows paths.
- `build_app.bat` bundles the Blender add-on and the Unreal and Unity receivers, as the other builds do.
- Scripts check out with LF line endings and `.bat` files with CRLF on every system.

## 1.19.1 · 2026-10-26

- The window smoke test (the built window and the splash page load under a slow CPU and network with no layout shift, console error or failed request) runs in CI, and the splash logo no longer moves when the line under it arrives.

## 1.19.0 · 2026-10-26

- A test suite: the family layers (guard, consent, MCP, versions, boot, project round trip, release profiles) and formsculpt's own checks (dynamic topology, voxel remesh and smoothing stay finite and manifold, undo restores meshes exactly, every primitive exports to STL, OBJ and glTF and reopens) run in CI.

## 1.18.9 · 2026-10-26

- The desktop release build keeps its symbols, since macOS builds fail on a stripped binary.

## 1.18.8 · 2026-10-25

- With no window open, an outside agent can no longer change the scene unless the person already allowed agents; it is told to open formsculpt and allow them.
- formsculpt's own ports are now 5260 (window), 5261 (preview) and 8260 (engine), no longer shared with another form app.

## 1.18.7 · 2026-10-25

- A web page can no longer reach the engine through an image or a link.

## 1.18.6 · 2026-10-25

- The engine answers only this computer's own window and agents.

## 1.18.5 · 2026-10-25

- Exporting STL no longer crashes the engine. Since 1.18.0 every STL export stopped the formsculpt service; the file is written again.

## 1.18.4 · 2026-10-25

### Changed

- The frontend's vite dev dependency moves from 8.3.0 to 8.3.5, which clears two command-injection advisories in the dev server's launch-editor; `npm audit` reports 0. Dev dependency only, nothing in the shipped app changed.

## 1.18.3 · 2026-10-24

- The copyright holder in LICENSE, NOTICE.md and the README is NodeAgentc, Inc.
- The About box carries the credit "by nodemode.ai".

## 1.18.2 · 2026-10-23

### Changed

- NOTICE.md lists the MPL-2.0 crates linked, the desktop shell's crates under other licences and the Python packages frozen into the engine, with python-multipart's Apache-2.0 licence corrected; the installers carry LICENSE and NOTICE.md.

## 1.18.1 · 2026-10-23

### Changed

- formsculpt's features carry its own names: the third layout is the ZUI Layout and its shelf is LightCube, in every language; the engine's undo labels say Vertex Paint; the MCP tool descriptions name no other product (Armature Spheres, Quad Remesh, Voxel Remesh, Pose Part). Ids, storage keys and `/api/lightbox` are unchanged, so saved choices and projects keep working.
- NOTICE.md and the README carry a trademark notice.

## 1.18.0 · 2026-10-22

### Changed

- The app is formsculpt everywhere, matching its repository `nodemode-ai/formsculpt`: the launchers (`./formsculpt`, `formsculpt.bat`), the desktop app and its identifier `ai.nodemode.formsculpt`, the data folders `~/Formsculpt` and `~/.formsculpt`, the MCP server and skills (`formsculpt-harness`, `formsculpt-modeling`), the Blender add-on `formsculpt_link`, the Unity and Unreal GoF receivers, and every interface string in all 26 languages. Projects keep the `.fsc` extension and open as before.
- Saved preferences and data from earlier builds are not moved to the new folders automatically; move the old data folders to `~/Formsculpt` and `~/.formsculpt` by hand to keep them.
- Send to NodeMode posts to `/api/formsculpt/receive`.

## 1.17.1 · 2026-10-22

### Changed

- Releases are built by formcompiler (`nodemode-ai/formcompiler`) and published on its release page as `formsculpt-vX.Y.Z`. This repo's own GitHub Actions now only run the checks, on main, on pull requests and on `compile_vX.Y.Z` branches. A release starts when a `compile_vX.Y.Z` branch is pushed (steps in `.docs/BRANCHING.md`). The updater looks for new versions in formcompiler's `formsculpt-updates` feed. No change to the app itself.

## 1.14.2 · 2026-10-21

### Changed

- The app icon, cleaned up and updated by the owner, at every size: the desktop icons (macOS, Windows, Linux), the favicon and the splash.

## 1.14.1 · 2026-10-20

### Changed

- A new app icon: the owner's low-poly planar bust in the Form family colours on the dark tile, in place of the orange line head. The desktop icons (macOS, Windows, Linux), the favicon and the splash all use it.

## 1.14.0 · 2026-10-19

### Added

- Claude Code and Chat in every layout, as formlit has them: the tablet layout's top right bar and the ZBrush layout's title bar now carry the robot head (Claude Code) and the speech bubble (Chat), and the ZBrush title bar the Terminal too. Help lists both.
- Chat's From Claude Code... asks which conversation to continue: each one by date and first message, this chat marked, the newest other one chosen.
- 1384 interface strings in every language.

### Changed

- The three-star sparkle is banned app wide. formsculpt never drew one; the rule now stands in its contributor notes so none is added.

## 1.13.0 · 2026-10-19

### Added

- Local symmetry, as Nomad Sculpt has it: tick Local symmetry beside Mirror X and strokes mirror about the object's own centre instead of the world origin, so an object moved aside still sculpts symmetrically. Agents use `symmetry.local`.
- Keep hard edges on Voxel remesh: give an angle (30 suits most hard-surface parts) and edges and corners stay sharp instead of rounding by a voxel. Agents use `remesh_voxel` `keep_sharp`.
- 1377 interface strings in every language.

## 1.12.0 · 2026-10-19

### Added

- Clay strips brush: builds like Clay but over a square footprint turned along the stroke, so it lays flat-edged strips.
- Delete Edge Loop for quad meshes, the opposite of Insert Edge Loop: the loop's points go and the quads on either side join. In the command palette; agents use `delete_edge_loop`.
- Split by face group: `split_parts` with `by` groups makes one object per face group.
- OBJ import reads the file's materials (the .mtl beside it) and keeps their colours as paint.
- 1375 interface strings in every language.

## 1.11.0 · 2026-10-19

### Fixed

- Bounce light no longer fades toward the edges of the view: what the bounce cannot see beyond the frame is no longer counted as darkness.

## 1.10.0 · 2026-10-19

### Changed

- Path renders have cleaner outlines where one surface passes in front of another: samples spread evenly across each pixel, and the denoiser treats the two surfaces of an outline pixel separately. With Path Render's 64 denoised samples the error on outlines drops by about a quarter; the rest of the image is unchanged.

## 1.9.0 · 2026-10-19

### Added

- Live Triplanar: while you mask a triplanar's planes, the solid they make is drawn with them, see-through, and follows every stroke, fill and undo. Validate still builds the finished, finer solid.
- A stroke on a triplanar stays on the plane it starts on, so masking near where the planes cross no longer spills onto the other planes.

## 1.8.0 · 2026-10-19

### Fixed

- The head primitive's neck ends in an even, smooth rim: the points below the jaw are spread evenly over the neck, so the streaks and lumps where it ends are gone. The face, and the Feminine layer's blend, are unchanged.

## 1.7.0 · 2026-10-19

### Added

- Instances, as Nomad Sculpt has them: Instance, Un-instance and Sync Instances in the object row's menu and the Object menu. An instance follows its original's shape (sculpt, paint, remesh, divide) and keeps its own place. Sync Instances gives every instance the children of the one you chose, as linked copies placed the same way. Agents use `instance_object`, `uninstance_object` and `sync_instance_children`.
- 1373 interface strings in every language.

### Fixed

- Moving, turning or scaling a linked copy (from an array, a repeater or Instance) no longer unlinks it, and moving the original no longer drags its copies along; undo and redo keep the link. Renaming an instance no longer unlinks it.

## 1.6.0 · 2026-10-19

### Added

- Move, turn and scale a group with the gizmo, as Nomad Sculpt does: click a group's row in Objects to select it, and the gizmo (and the typed transform) works on everything under it, about its centre, as one undo step. Click the selected group again to fold or unfold it; click an object to go back to it.

### Changed

- While dragging the gizmo on an object, the objects hanging under it now preview the move too (they already moved when you let go).

## 1.5.0 · 2026-10-19

### Added

- Reorder objects and groups by dragging their rows: drop on a row's top edge to put it just above, on its bottom edge just below (the middle still hangs it inside). The order is saved in projects and undoes in one step. Agents use `set_parent` with `before`.

## 1.4.0 · 2026-10-19

### Added

- Smooth shading, as Nomad Sculpt has it: Smooth shading in the View section shades every object smooth or, off, faceted, so the topology shows; Object smooth shading (Auto, On, Off) beside Material type overrides it for one object. A new flat icosahedron starts faceted. Agents use `set_material` `smooth_shading`, and `get_view` `smooth_shading` for the view's setting.
- 1370 interface strings in every language.

### Fixed

- The flat icosahedron no longer looks like a rounded ball: its 20 faces shade flat.

## 1.3.0 · 2026-10-19

### Added

- GoF receivers for Unreal Engine and Unity, from File > GoF for Unreal and GoF for Unity. Unreal: a Python script for the project's Content/Python that imports what you send to Unreal into /Game/GoF and re-imports it when you send again. Unity: an editor script that brings what you send to Unity into Assets/GoF, with Import from GoF, Watch GoF and Set GoF Folder under Tools > formsculpt.
- 1366 interface strings in every language.

### Notes

- Neither receiver has been run inside Unreal or Unity yet: both are written against those apps' own API references and their logic was run here against stand-ins. Edits made in Unreal or Unity do not come back to formsculpt yet.

## 1.2.0 · 2026-10-19

### Changed

- GoF files carry real units: one scene unit is a metre (as glTF reads it), or the real size when one is set (File, Set real size). GLB and OBJ are written in metres and FBX in centimetres, so an object arrives at the same size in Blender, Unity and Unreal Engine; gof.json records the units and scale, and edits come back at the right size. Before, an FBX for Unity arrived a hundred times too small.
- An object sent with GoF to several apps now comes back from any of them, not only the last one sent.

## 1.1.0 · 2026-10-19

### Added

- From FormSurface in File: after painting in FormSurface and exporting with its Blender template, the colour, roughness and metalness come back into the object's paint here.
- 1360 interface strings in every language.

### Changed

- Send with GoF for FormSurface needs UVs (FormSurface skips a mesh without them); run UV unwrap first.
- GoF file names keep letters and digits only, as the Substance package does, so maps exported back are found.

## 1.0.0 · 2026-10-19

### Added

- GoF in Blender: the formsculpt add-on's tab has Import from GoF, Watch GoF and Send back to GoF. What formsculpt sends to Blender with GoF comes in through Blender's own glTF importer (a re-send updates the same object), and an edit sent back returns to the same object in formsculpt. The add-on finds the GoF folder by asking formsculpt, or takes one in its preferences. Get the updated add-on from File > Blender add-on.
- 1355 interface strings in every language.

### Fixed

- Send with GoF for FormSurface while FormSurface is closed no longer shows as an error: the file waits in the GoF folder and the note says so.

### Notes

- formsculpt 1.0.0. Receivers for Unreal Engine and Unity, and FormSurface's painted maps coming back, are next.

## 0.99.0 · 2026-10-19

### Added

- GoF, formsculpt's own hand-off to other apps. File's GoF target and Send with GoF (also in the File menu), and the `gof_send` tool for agents: the object goes into one GoF folder (Formsculpt/GoF in the home folder, or `FORMSCULPT_GOF`) as GLB for Blender, Unreal Engine and FormSurface, FBX for Unity, a Substance 3D Painter package, or OBJ for any other app, listed in the folder's `gof.json` manifest. When the other app saves over the file, the edit comes back into the same object.
- FormSurface gets the file straight into its meshes folder, and loaded in its editor when Agent link is on there. `GET /api/gof` shows the folder, the manifest and whether FormSurface is running.
- 1354 interface strings in every language.

### Notes

- Add-ons that pick GoF files up by themselves in Unreal Engine and Unity are not built yet; for now open the file from the GoF folder there. The Blender live link from 0.91.0 still works beside GoF.

## 0.98.0 · 2026-10-19

### Added

- Nomad's one-tap hide shortcuts, as One tap hide shortcuts in the panel's View section (off at first): with Box mask or Lasso mask set to Hide, tap a face group to hide it, or tap empty space to invert what is hidden. Drawn shapes still hide as before. With the option on, the Hide group tool's empty-space tap inverts too.
- 1342 interface strings in every language.

## 0.97.0 · 2026-10-18

### Added

- Nomad's one-tap mask shortcuts, as One tap mask shortcuts in the panel's View section (off at first): with the Mask tool in hand, tap the background to invert the mask, a masked area to blur it, an unmasked area to sharpen it. A drag still paints the mask.
- `pick` also reports the mask at the hit point.
- 1341 interface strings in every language.

### Notes

- Nomad's Hide tool one-tap shortcuts (tap a face group to hide it, empty space to invert) are not built yet.

## 0.96.0 · 2026-10-18

### Added

- The tablet layout's view cube works as Nomad Sculpt's: drag it to turn the view (a tap still jumps to that side), and beside it Frame active object and a new Home view, which goes back to the opening view framing everything shown. Home View is also a command.
- Nomad's gesture options, in the panel's View section:
  - Finger always smooths: a stroke made with a finger smooths, whatever the tool; a pen or mouse keeps the tool.
  - Three fingers up and down, and side to side: drag with three fingers to change the tool radius, the tool intensity, or turn the lighting. Choosing the same for both turns the other off.
- 1340 interface strings in every language.

### Notes

- Nomad's one-tap mask shortcuts are not built yet.

## 0.95.0 · 2026-10-18

### Added

- Textures in the ZBrush layout: a Texture swatch on the left shelf (between Alpha and Material, as in ZBrush) and F5 open a pop-up of the images held in Spotlight, with Load image first; click one to make it the active image. LightBox has a Texture shelf too (double-click to make one active, or Load image).
- 1332 interface strings in every language.

### Changed

- In the ZBrush layout, Z Intensity now stays the sculpting strength while the Paint brush is in hand, so Z Intensity and Rgb Intensity are kept apart as in ZBrush.

## 0.94.0 · 2026-10-18

### Added

- LightBox in the ZBrush layout, as ZBrush has it: press comma (or the LightBox button on the top shelf) and a strip of thumbnails opens over the bottom of the canvas. Click a thumbnail to select it, double-click (or press Enter) to load it; Escape closes it.
  - Projects: type a name and Save to LightBox to keep the scene with a picture of it; double-click one to open it. They are kept in your formsculpt folder, under LightBox/Project.
  - Tool (every primitive, each with its own drawing), Brush, Stroke, Alpha and Material.
- 1330 interface strings in every language.

### Notes

- Projects need the engine service, so they are not on the browser-only build.

## 0.93.0 · 2026-10-18

### Added

- Focal Shift, as ZBrush has it, for every brush: below 0 the brush keeps full strength further out (-100 is a crisp stamp with no falloff), above 0 its strength fades sooner toward a point. It works over any falloff, including a drawn curve. In the panel it sits under Falloff.
- A separate strength for the Paint brush (ZBrush's Rgb Intensity), so painting and sculpting each keep their own. In the panel and tablet layouts the usual Strength slider sets the Paint brush's strength while it is in hand.
- The ZBrush layout's top shelf and QuickMenu now have all four of ZBrush's sliders, Draw Size, Focal Shift, Z Intensity and Rgb Intensity, with O and I opening Focal Shift and Rgb Intensity at the cursor beside S and U.
- For agents: `sculpt_stroke` takes `focal_shift`.
- 1320 interface strings in every language.

### Notes

- In the ZBrush layout, while the Paint brush is in hand, Z Intensity shows the paint strength too.

## 0.92.0 · 2026-10-18

### Added

- Import and export options in the File panel, used both ways:
  - File scale: multiply the size (for example 100 to go from metres to centimetres).
  - File up axis: Z up for apps such as Blender, so a model leaves standing up there and arrives standing up here. It applies to OBJ, STL, PLY and 3MF on export; GLB and glTF are always Y up, and FBX and USD say Y up in the file for the other app to follow.
  - Export triangles: write triangles where OBJ would keep quads.
  - Import as one object: join every part of a file into one object.
- For agents: `import_mesh` takes `scale`, `up_axis` and `merge`; `export_mesh` takes `scale`, `up_axis` and `triangulate`; both say what they applied.
- 1316 interface strings in every language.

### Notes

- The options also work with the browser engine.
- GoZ for ZBrush is still waiting: Maxon's GoZ SDK documentation gives no licence, and its downloads page could not be read from here.

## 0.91.0 · 2026-10-18

### Added

- A live two-way link with Blender. File > Blender add-on saves a Blender extension; install it in Blender (Preferences, Extensions, Install from Disk) and the sidebar's formsculpt tab can:
  - Send to formsculpt (the selected meshes) and Get from formsculpt (the active object), linking each.
  - Live: keep linked objects in step on a timer. Edit or move the object in Blender and it changes here; sculpt it here and it changes in Blender. Undo here comes back too.
  - When only the shape changes, only positions travel, so Blender keeps its quads and UVs and formsculpt keeps its paint, mask and face groups.
- For agents and other apps: `link_pull` (an object's mesh as base64 arrays with its revision, or just "unchanged") and `link_push` (write one back, or make a new object).
- 1310 interface strings in every language.

### Notes

- Tested with Blender 5.2.2. No file sits between the two apps; the file bridge (Bridge to App) still works for every other program.
- GoZ for ZBrush is next: Maxon publishes a GoZ SDK, and its terms are read before anything is built on it.

## 0.90.0 · 2026-10-18

### Added

- Real-world scale for printing. In the File panel, type how big the active object really is (Real size, along its longest side, height, width or depth) and Set real size. Nothing moves; from then on Print check measures at that size and STL and 3MF exports are written in millimetres at it. Leave the field empty to clear it. Saved in projects.
- Render size for Path render: square 768 (as before), 1080p, 1440p, 4K UHD, or square 2048 and 4096. Larger pictures use fewer samples and the denoiser, so 4K takes about a minute; the download is named for its size.
- For agents: `set_real_size`; `get_view` renders up to 4096 a side; `get_scene` reports `mm_per_unit`.
- 1305 interface strings in every language.

### Notes

- Without a real size, exports are in scene units as before.
- The live two-way link with Blender and a GoZ-style socket, the other half of this part of the plan, comes next, researched first.

## 0.89.0 · 2026-10-18

### Added

- A Triplanar primitive (Add > Triplanar), as Nomad Sculpt has: three crossing planes (front, side and top), each starting with a masked disc.
  - Mask a shape on each plane with the Mask tool (picked for you when you add one), then Object > Validate Triplanar. The solid is everything that falls inside the masked part of all three planes, with rounded edges, as a watertight quad mesh. Undo brings the planes back.
  - The planes can be moved, turned and scaled before validating; a triplanar moves whole (its mask is its shape, not a part to hold still).
  - For agents: `add_primitive` with kind `triplanar`, then `triplanar_solid` (with `keep_planes` to add the solid beside the planes as a preview).
- 1288 interface strings in every language.

### Notes

- The solid updates when you validate, not live while you paint.
- A mask stroke near where two planes cross masks both of them.

## 0.88.0 · 2026-10-18

### Added

- A Head primitive (Add > Head), as Nomad Sculpt has: a simple base head with ears and a neck, on even quads, facing front.
  - It comes with a sculpt layer named Feminine at 0 percent. Raise it in the Layers panel to blend from a masculine head (heavier brow, jaw and neck) to a feminine one. Strokes do not record into it.
  - For agents: `add_primitive` with kind `head`, `size` and `detail` (quads a side, 40 by default); `layer_set` on layer 0 blends it.
- 1284 interface strings in every language.

### Notes

- The head is a base to sculpt from, not a finished likeness. The bottom rim of the neck is still a little uneven.

## 0.87.0 · 2026-10-18

### Added

- Two primitives, as Nomad Sculpt has them:
  - Quad Sphere: a cube of quads pushed onto a sphere, with no poles and quads of nearly even size, so it sculpts evenly all over.
  - Icosahedron: twenty flat faces, split into more with Detail. Its edges are creases, so subdivision keeps them sharp, and each face is a face group. For agents, `project` rounds it into a sphere.
- Quad Sphere, UV Sphere (which only agents could add before) and Icosahedron in the Add panel and the Add menu. The Add panel now has two columns, so long names fit.
- 1282 interface strings in every language.

### Fixed

- A UV sphere is named UV sphere, not Uv sphere.

### Notes

- Like every mesh here, the icosahedron shades smoothly across its edges; its outline and creases are flat.

## 0.86.0 · 2026-10-18

### Added

- A scene hierarchy, as in Nomad Sculpt. An object can hang under another object or under a group, an empty node for holding things together.
  - Moving, turning or scaling a parent moves everything under it with it; hiding or showing it does the same.
  - In the object list (in every layout), rows are indented under their parent. A group row folds when clicked, its eye hides everything under it, and its cross deletes it (what was under it moves up).
  - Drag a row onto another row to hang it there, or to the top or bottom edge of a row to put it beside that row. With a mouse the drag starts as you move; on a touch screen, hold the row first.
  - Group (Mod+G) puts the active object in a new group. The row menu adds Delete With Children and Clear Parent.
  - Deleting an object moves what was under it up to its parent; Delete With Children deletes them too.
  - Undo takes back each of these as one step, and projects save the hierarchy (older projects open flat).
- For agents: `add_group`, `set_parent` and `delete_group`; `transform_object` and `set_visibility` take group ids and carry children; `delete_object` takes `children`; `get_scene` reports each object's `parent` and the `groups`.
- 1276 interface strings in every language.

### Changed

- `delete_object` now replies with a list of the removed ids.

## 0.85.0 · 2026-10-18

### Added

- Bounce light: Light > Bounce light. Light bounces once between surfaces in the viewport, so a coloured object tints what is near it and a bright floor lifts an object's shadowed underside. It works in every shading and stops at outlines.
- Bounce strength (0 to 400 percent, 200 by default). 100 percent is the bounce as measured, which is faint; more exaggerates the colour bleeding.
- 1269 interface strings in every language.

### Notes

- Like reflections, bounce light only knows what the viewport shows: light from something off screen or hidden behind another object is missed.

## 0.84.0 · 2026-10-18

### Added

- A denoiser for the path render. It smooths the noise while keeping outlines, creases and painted detail sharp, because it follows each pixel's surface (its direction, distance and colour) and how noisy that pixel's own samples were. Away from edges, 32 samples denoised are about as clean as 128 without it.
  - The window's Path Render uses it, at the same 64 samples and the same time as before.
  - For agents: `get_view` takes `denoise` (off by default, the beauty pass only).

### Fixed

- In the browser engine, the view route passed `aperture` as text, so depth of field was ignored there.

### Notes

- Outlines where two surfaces meet keep some noise: a pixel there sees both, and the filter leaves it as traced rather than blur across the edge.
- Screen-space global illumination in the window moves to the next release.

## 0.83.0 · 2026-10-18

### Changed

- The ZBrush layout now behaves like ZBrush, not just looks like it:
  - Holding a key during a stroke swaps the tool for that stroke: Shift smooths, Ctrl masks, Alt inverts the brush (Zsub while Zadd is on). The tool comes back when you let go.
  - Alt+click on an object selects it. Alt+drag on the background moves the view; let go of Alt mid-drag and it zooms. Shift+drag on the background turns the view and snaps it to the nearest side view when you let go.
  - Ctrl+click on the background inverts the mask, Ctrl+drag on the background clears it, and Ctrl+click on the model blurs the mask.
  - The left shelf shows the current stroke, alpha and material as thumbnails. Each opens a pop-up of thumbnails, also from F3, F4 and F6 (F2 for the brush).
  - B opens the brush pop-up; the next two letters pick a brush by its short code, as in ZBrush (B, S, M for Smooth).
  - Space opens the QuickMenu at the cursor: the four thumbnails, Draw Size, Z Intensity, Zadd and Zsub. [ and ] change Draw Size in steps.
  - The SubTool list keeps a fixed place in the tray, so the window no longer shifts as it opens.
- The Nomad-style layout gains Nomad's own controls:
  - Sub in the side bar, beside Sym, inverts the brush.
  - A Face Group button in the quick bar.
  - K opens the search.
  - On a touch screen, a two-finger tap undoes and a three-finger tap redoes.
- The window opens directly in the chosen layout, without redrawing after the first frame.
- Thumbnails are drawn by formsculpt itself: alpha thumbnails come from the same code as the engine's alphas, and material spheres use the viewport's matcap shading (lit materials are marked as an approximation).
- 1267 interface strings in every language.

### Notes

- Still left out because formsculpt has no counterpart yet, or the behaviour could not be confirmed from two sources: LightBox, Focal Shift, RGB Intensity, the F5 texture pop-up, Nomad's gesture options (the finger that always smooths, the one-tap mask shortcuts, the three-finger radius and intensity drag) and dragging the navigation cube.

## 0.82.0 · 2026-10-18

### Added

- A ZBrush layout, laid out like ZBrush's classic interface: a title bar, the palette menu bar in alphabetical order, top, left and right shelves, and a right tray. Turn it on with View > ZBrush Layout or the layout picker in its title bar.
  - Top shelf: Draw, Move, Scale and Rotate; Mrgb and Rgb; Zadd and Zsub; Draw Size and Z Intensity.
  - Left shelf: the brush (opens a picker of every tool), stroke, alpha, material and colour.
  - Right shelf: Persp, Floor, Sym, Frame, the Move, Zoom3D and Rotate buttons that move the view while you drag them, PolyF, Transp and Solo.
  - The tray shows one palette at a time: Tool by default, with the SubTool list (objects, layers and views) at its top. The divider or Tab opens and closes it.
  - ZBrush's keys while it is on: Q W E R, S and U (a slider at the cursor), X, F, P, Shift+P, Shift+F, B, N, Tab, D and Shift+D, Ctrl+D, Ctrl+I, Shift+Ctrl+A.
- Set as default (in the ZBrush layout's title bar) or View > Open in This Layout by Default (in any layout) chooses which layout the window opens in.
- 1263 interface strings in every language.

### Notes

- Left out because formsculpt has no counterpart yet: LightBox, Projection Master, Quicksketch, Focal Shift, RGB Intensity, M, BPR, the 2.5D canvas buttons, docking several palettes, and building a custom UI.

## 0.81.0 · 2026-10-17

### Added

- Screen-space reflections: Light > Reflections. In lit shading, surfaces mirror what the viewport shows, each by how reflective it is. Smooth metal reflects strongly, polished plastic mostly at grazing angles, and rough or matcap surfaces not at all. Reflections of things outside the view, or hidden behind other things, fade out, as with any screen-space technique.
- 1220 interface strings in every language.

## 0.80.0 · 2026-10-17

### Added

- Material types. Paint > Material type sets how the active object covers what is behind it, saved with the object:
  - Opaque: as before.
  - Dithered: see-through by a fine pattern at Material opacity. It needs no sorting, keeps depth and casts a lighter shadow.
  - Additive: adds its light over what is behind it at Material opacity and hides nothing, for glows, holograms and light beams. It casts no shadow.
  - Refraction: glass and water, as Transmission (it turns on lit shading).
- Dithered and Additive work in every shading.
- The path render now refracts transmissive objects (Fresnel reflection, total internal reflection, a tint by colour). It also follows dithered and additive materials. Shadows pass through dithered, additive and glass surfaces as a lighter shadow.
- For agents: `set_material` takes `blend` (opaque, dithered, additive) and `opacity`, and `get_scene` reports them.

### Fixed

- Path render: looking through see-through paint now shows the backdrop behind it, not the sky's bounce light.

### Notes

- 1219 interface strings in every language.

## 0.79.0 · 2026-10-17

### Added

- Colour temperature for every light: Light > Colour temperature (K) runs from 1700 (candle) through 2700 to 3200 (tungsten) and 6500 (white) to 12000 (blue sky), and sets the light's colour to match. Picking a colour afterwards replaces it.
- Spot lights. An added light's Light type can be Spot: it shines from its direction toward the scene's centre in a cone. Spot distance sets how far out it sits, Cone angle how wide it is, and Cone softness how much its edge fades. It is at full strength on the scene's centre, so moving it out widens the pool without dimming the model. The key light stays directional, since it casts the shadows.
- For agents: `get_view`'s path render lights take `kind` (`directional` or `spot`) and `kelvin`. A spot takes `at`, `to` (the framed centre by default), `cone` and `softness`, and casts soft shadows. `kelvin` multiplies `color`, so the two act as a gel. Lights in the earlier form render as before.
- 1213 interface strings in every language.

## 0.78.0 · 2026-10-17

### Added

- Two new tone maps for Lit (PBR) shading. AgX takes bright, saturated light toward white the way film does, so hot colours keep their hue. Neutral leaves base colours almost exact and softens only the highlights. Find them in Light > Tone mapping, beside Reinhard, ACES filmic and None.
- Colour grading after Tone mapping: Contrast, Saturation and White balance (cooler to warmer). The defaults change nothing, and the environment backdrop is graded with the model.
- For agents: `get_view`'s path render takes `tone` (reinhard, aces, agx, neutral, none), `exposure`, `contrast`, `saturation` and `temperature`. It runs the same curves as the window, so a render matches the viewport.
- 1206 interface strings in every language.

## 0.77.0 · 2026-10-17

### Added

- Saved camera views: a Views tab in the Objects and Layers panel lists them; click one to move there, the cross deletes it, Save view keeps the current view under a name. In the panel layout, Save view, Previous view and Next view sit in the View section, and the View menu has a Saved Views submenu. Views are saved in projects.
- Fly navigation (View > Fly Navigation, Shift+F): walk with W A S D or the arrow keys, Q and E to go down and up, Shift to go faster and Alt slower, drag to look around; Escape leaves. A badge says it is on, and a drag never sculpts while it is.
- For agents: `save_view`, `list_views` and `delete_view`; `get_scene` lists the views' names; `get_view` takes `saved` to look from one.
- 1202 interface strings in every language.

## 0.76.0 · 2026-10-17

### Added

- An Objects and Layers panel beside the left strip, with two tabs.
  - Objects: every object in the scene with its vertex count and the active one marked. Click a row to make it active; its eye shows or hides it, its lock keeps strokes off it. Add Sphere, Duplicate, Rename and Delete below.
  - Layers: the active object's base mesh and sculpt layers. Click a row to choose where strokes go; a layer's eye hides it and shows it again at the strength it had; drag its bar to set its strength (0 to 200 percent). Add layer, Apply and Delete below.
- Every button in the two top bars has a word under its icon (File, Scene, Topology, Paint, Light, View, History, More; Tool, Mirror, Dyntopo, Invert, Search, Layout, All tools).
- The window's notes (what a click did, or why it did nothing) show over the viewport for a few seconds instead of in the hidden side panel.
- 1182 interface strings in every language.

### Fixed

- The terminal is no longer filled with a line for every request the window makes. Failed requests and errors still print; FSC_ACCESS_LOG=1 prints everything again.

## 0.75.1 · 2026-10-17

### Fixed

- The interface rebuilt to the owner's recording (black viewport, corner bars, coloured tool palette, side sliders, options card, quick bar) is now what opens. It had stayed behind Window > Tablet Layout, so a first start showed the older panel layout. A browser that had it switched off from an earlier version opens it once; after that your choice holds.
- The panel layout's tool rail is no longer an empty strip on a first start: it holds Draw, Clay, Smooth, Grab, Inflate, Crease, Flatten, Pinch, Mask and Transform. Right-click any panel button to add it, or a rail button to take it off.

## 0.75.0 · 2026-10-17

### Added

- Gizmo mode (Object section, the tablet's Transform options, Edit > Transform): all handles, or only the move arrows, the turn rings or the scale squares, so the one you want is easy to grab.
- Pin gizmo: the gizmo stays at its point in the world while the object moves under it, and turns and scales about that point. Pivot to view pins it at the surface in the middle of the view.
- Modifier gestures on the gizmo: Alt-drag an arrow or the centre to move the gizmo itself (the object stays put); Ctrl or Cmd for fine control (a tenth of the travel); Shift to snap to 15 degrees and 0.1 when the snap settings are off. The amount shows while dragging.
- Typed values: Move by, Turn by (degrees) and Scale by for x, y and z, applied about the gizmo's pivot as one undo step (Apply transform, or Enter in a field).
- 1173 interface strings in every language.

### Changed

- Alt and Shift presses on a gizmo handle now go to the gizmo; elsewhere in the viewport they still turn and pan the view.

## 0.74.0 · 2026-10-17

### Added

- Darken others (View section, or View > Darken Others): every object but the active one is drawn darker (0 to 90 percent), so the one you are working on stands out.
- Wire on: the wireframe on all objects or only on the active one (View > Wire on Active Object Only).
- Statistics overlay (View > Statistics Overlay): a readout over the viewport's corner with the visible objects and their vertex and triangle counts, the active object's counts and level, and the frame time. The tablet layout keeps its own counts and does not show it.
- These settings are kept in this browser and travel in layout files.
- 1149 interface strings in every language.

## 0.73.0 · 2026-10-17

### Added

- History replay (Edit > Replay History, or Replay in the History section): plays the undo history from the start to the current step at a chosen speed, then leaves it where it was. Stop, Escape or a press in the viewport ends it early, back at the current step, without sculpting.
- Camera per step: each undo step keeps the view it was made from. Choosing a step in the history moves the view there, replays follow it, and the History movie shows each step from where it was made.
- Each step in the history shows the memory it keeps, with the total under the History settings.
- Max steps (1 to 10000, 200 by default) and Memory limit (MB): the oldest steps are dropped beyond either; the newest step is always kept. Kept in this browser.
- For agents: `set_history_limits`, `set_history_camera`; `get_history` reports each step's memory and camera; `history_go_to` returns the step's camera; `record_history` takes `camera: "steps"`.
- 1139 interface strings in every language.

### Fixed

- No console error when the window asks for an object that was removed a moment earlier (the service now answers 204 rather than 404).

## 0.72.0 · 2026-10-17

### Added

- Themes (Window > Theme, or Theme in the View section): Follow NodeMode (as before), Dark theme, Light theme and High contrast (black grounds, white text, strong borders and focus rings). The choice is applied before the window first paints and travels in layout files.
- Translucent panels: the viewport runs under the panel and the tool rail, and the panel, rail, menus, dialogs and floating toolbars are see-through with a blur. The tablet layout's floating panels follow the same switch.
- Tool buttons in the panel carry a colour stripe by family (sculpt blue, mask grey, paint green, cut red, build yellow, move purple, view cyan), the same colours as the tablet palette.
- 1123 interface strings in every language.

### Fixed

- In the tablet layout on shorter screens the options card no longer runs into the quick bar; it and the tool pill sit above the quick bar's row.

## 0.71.0 · 2026-10-17

### Added

- Pen and gamepad bindings with tap against hold (Window > Input Bindings): each input runs one command when tapped and another when held. A held tool is a temporary tool, back to the previous tool on release; an input with nothing bound to hold taps without waiting.
  - Pen: the barrel button held while drawing sculpts with its hold tool (Smooth by default) instead of panning; clicked while hovering it taps (Undo by default). The eraser end draws with its own tool (Mask by default).
  - Gamepads: all 16 buttons of a standard gamepad can be bound (defaults include undo and redo, brush size on the bumpers, strength on the D-pad, Smooth and Mask held on the triggers). The left stick turns the camera; the right stick pans and zooms.
  - Bindings are kept in this browser and travel in layout files.
- Larger Brush and Smaller Brush (] and [), Stronger Brush and Weaker Brush.
- 1117 interface strings in every language.

## 0.70.0 · 2026-10-17

### Changed

- The tablet layout (Window > Tablet Layout) is rebuilt to the arrangement of the owner's recording:
  - The viewport fills the window on black, with no menu bar or status bar.
  - Top left: a floating bar opens the scene menus (File, Scene, Topology, Paint and material, Lighting, View, History, More), with the scene's counts and the active object under it.
  - Top right: a bar with tool settings, Mirror X, dynamic topology, invert, the command palette, the way back to the panel layout and the tool grid toggle. Under it sit Orthographic, Full screen, Grid and Frame, and a view cube that turns with the camera and snaps to a face.
  - Right edge: the tool palette, every tool as a coloured disc by family over its name, in a 4-column grid or the usual tools in one column.
  - Left edge: a strip with Sym, quick Smooth, Mask and Transform swaps, and tall Radius and Intensity bars.
  - Bottom: the tool's pill and an options card (icon-over-label toggles, choices showing their value, values as filled bars), and a quick bar with Undo and Redo and their step counts, Solo, X-ray, Voxel, Grid, Wireframe, Inspector and History.
  - Menus and the Voxel panel (Resolution, Thicken thin parts, Remesh) open as floating panels with a title bar.
- While the tablet layout is on, objects are drawn in the new Orange clay shading on black, every part in the same clay, with the floor grid off. Leaving the layout gives the previous look back.

### Added

- Orange clay in View > Shading.
- 1087 interface strings in every language.

## 0.69.1 · 2026-10-17

Fixes found while Claude Code drove the window over MCP to rebuild the snake head from the owner's Nomad Sculpt recording.

### Fixed

- Voxel remesh unions parts that overlap inside one object (primitives merged before a remesh), as DynaMesh and Nomad do: three overlapping primitives came out with 3200 open edges, 979 non-manifold edges and 4 loose pieces, and now come out as one watertight piece.
- Thicken thin parts no longer leaves rings on curved surfaces (a sphere's surface strayed 70 times more at 50 percent); thin parts still survive. Remeshed vertices now sit on the surface.
- Smooth works on dense meshes: one stroke on a 381k-vertex block rounds an edge 11 times as far as before, in 0.14 s.
- Crease and pinch pull across the stroke and in proportion to spacing: strong, finely spaced strokes along a curve left a torn, hatched groove and now leave one clean fold.
- boolean keeps the name of the object it replaces (cutting nostrils into "Viper head" left it named "Viper head difference").
- Commands accept numbers and true or false sent as text where the argument is a number or a switch ("strength": "1.0" was refused).
- A stroke that changes nothing says which object it went to and that its points missed the surface; edit_build with nothing to change refuses instead of reporting success.
- The modeling skill tells agents to take stroke points from pick on a sculpted surface, and why repeated points give one dab.

### Known

- bevel_edges with concave or both leaves radial streaks in the fillet where a round part meets a flat face.

## 0.69.0 · 2026-10-17

### Added

- Floating toolbars (Window > New Toolbar): named strips of command buttons over the viewport. Add a button from any panel button's right-click menu (Add to Toolbar) or by name from the toolbar's grip menu (Add Command); move a toolbar by its grip, turn it to run down instead of across, rename or delete it. Buttons run their command and show its pressed and disabled state.
- Layout files (Window > Export Layout, Import Layout): the panel's folds, side, size and rail, the tablet layout switch, the floating toolbars, shortcut overrides and the second-press setting in one JSON file; an import applies at once and a damaged file changes nothing.
- Second Press Swaps Tool (Window menu, and in View): choosing the tool already in hand returns to the one before it. Off by default.
- 1074 interface strings in every language.

## 0.68.0 · 2026-10-17

### Added

- `transform_object` takes `pivot`: turn and scale about that point instead of the bounds centre.
- `remesh_voxel` takes `thicken` (0 to 100): thin sheets and strands survive the remesh as closed parts, the rest of the surface moving out by at most half a voxel.
- Window: the transform gizmo turns and scales about the bounds centre, the world origin or a point picked on the surface (Pick pivot), and snaps turns (5, 15, 45 or 90 degrees) and moves (0.01 to 1); these four sit in Object and in the tablet layout's Transform strip.
- Window: each row of the scene list has a visibility eye and a lock (a locked object takes no strokes or tool clicks in this window).
- Window: Thicken thin parts % beside Voxel resolution.
- 1051 interface strings in every language.

## 0.67.0 · 2026-10-17

### Added

- Tablet layout (Window > Tablet Layout): the viewport fills the window; a mini rail of tool icons runs down the left with tall Radius and Intensity sliders beside it; the active tool's name and its options (sculpt toggles, tube and curve settings, paint channels, mask actions, ZModeler settings) float at the bottom; a quick bar holds Undo, Redo, Voxel remesh, Wireframe, X-ray, Floor grid and Solo; icons at the top open the panel's sections as a floating sheet (File, Scene, Tool settings, Topology, Paint and material, Lighting, View, More); Frame, Orthographic and the command palette sit top right. Every control runs the same command or panel control as the panel layout, and the choice is remembered.
- Wireframe (Shift+W): every object's edges over it, quad edges on quad meshes. X-ray (Alt+X): every object drawn see-through. Both in View, the View menu and the quick bar.
- 1038 interface strings in every language.

## 0.66.0 · 2026-10-17

### Added

- `retopo_patch` template `skeleton`: for an object made by `skeleton_mesh` (a figure, animal or hand), all quads over the whole object with edge loops ringing each limb and running along it, from a field remesh held along every bone away from the joints; `faces` sets the count. `field_remesh_steered` in the engine takes the bones.
- Window: Skeleton (whole object) in the Retopo patch list, sized by Target quads.
- 1028 interface strings in every language.

### Changed

- `retopo_patch` finds weld partners through a spatial grid, so large templates lay in linear time.

## 0.65.0 · 2026-10-17

### Added

- Whole-object retopology templates in `retopo_patch`: `sphere` (a closed quad sphere) and `head` (with two eye loops and a mouth loop on the side facing `front`), scaled to the sculpt along up and front, wrapped onto its outer surface and evened out along it; the reply counts `folded` quads where the shape is not seen whole from its middle.
- Window: Head (whole object) and Sphere (whole object) in the Retopo patch list, placed by a click with the face toward the camera; each patch kind sets its own counts when chosen.
- 1027 interface strings in every language.

### Fixed

- The retopology wire and the crease path now appear as soon as their edges arrive, not only at the next camera move.

## 0.64.0 · 2026-10-17

### Added

- ZModeler edge inset (`zmodel_edge` action `inset`): supporting loops on both sides of an edge loop, the same distance from it all along, keeping the loop (`keep` center_and_border) or replacing it (border_only); optionally creased.
- ZModeler point split (`zmodel_point` action `split`): a circular inset round a corner that keeps quads at its centre, on a circle (`equalize`) or along the diagonals, optionally creased.
- ZModeler point stitch (`zmodel_point` action `stitch`): welds a corner to the corner nearest `to`, at the second point, halfway or at the first (`align`); a quad between them collapses, and a weld across one edge is refused since it would leave triangles.
- Window: Inset edge loop, Inset edge loop, border only, Split point and Stitch points (two clicks) in ZModeler; its amount slider, renamed Amount %, also sets the inset's spacing and the split's radius.
- 1024 interface strings in every language.

## 0.63.0 · 2026-10-17

### Added

- `field_remesh` takes `guides` (curves on the surface, as for `quad_remesh`): edge loops run along each one, and the field blends between the guides and the hard edges elsewhere. The reply counts `guided_vertices`.
- Window: Curve as guide, which sends the curve waiting from the Curve stroke tool to Quad remesh and Field remesh.
- 1019 interface strings in every language.

### Fixed

- `field_remesh` no longer leaves open edges at sharp rims (cylinders, cones): faces wound against their neighbours are made consistent or dropped and their holes closed, and pinched gaps are filled. A guide with fewer than two points is refused.

## 0.62.0 · 2026-10-17

### Added

- `field_remesh`: an all-quad remesh whose edge loops follow the form, after Instant Meshes. A smoothed four-way direction field runs along the curvature and along hard edges (`hard_angle`, 40 degrees by default), a position field lays a lattice on it, and the lattice is read off as quads near a target count (`faces`); `density_from_paint` makes red areas finer and blue coarser. Gaps near the field's singular points are closed on watertight objects; the reply counts any left (`open_edges`). One undo step; paint is carried over.
- Window: Field remesh in Topology, with Hard angle and Density from paint (it shares Target quads with Quad remesh).
- 167 engine commands; 1017 interface strings in every language.

### Changed

- `border_loops` walks a pinched border the same way every run.

## 0.61.0 · 2026-10-17

### Added

- Dynamic topology modes on `sculpt_stroke` and live strokes: `dyntopo_mode` (speed, balanced as before, quality), `dyntopo_method` (subdivide only, collapse only, both) and `dyntopo_protect_mask` (masked areas keep their triangles).
- Window: Dyntopo mode, Dyntopo method and Protect masked beside Dyntopo.
- 1013 interface strings in every language.

## 0.60.0 · 2026-10-17

### Added

- `decimate` takes `preserve_paint` (paint carried exactly, colour boundaries collapse last), `preserve_groups` (face groups and their borders kept) and `preserve_uvs` (UVs and a painted texture kept, seam vertices held) and reports the triangles reached; hidden faces now come through decimation.
- Window: Keep paint, Keep groups and Keep UVs for Decimate, on by default.
- 1004 interface strings in every language.

## 0.59.0 · 2026-10-16

### Added

- Retopology patch library: `retopo_patch` lays a grid, strip, eye loop, mouth loop or disc (a quad fan whose centre can be a five-edge pole) onto the sculpt at a point, upright along a given direction, welded into the same retopology object as `retopo_face`. `get_wire`: an object's quad edges for drawing, with their visibility behind another object.
- Window: a Retopo patch tool (Retopo patch, Patch size %, Patch columns, Patch rows), and the retopology object's wire drawn over the sculpt while Retopo quad or Retopo patch is the tool; until now a retopology object could not be seen on the sculpt.
- 166 engine commands; 1001 interface strings in every language.

## 0.58.0 · 2026-10-16

### Added

- `zmodel_edge` align (an open edge loop straightened between its ends, a closed one flattened onto its plane) and slide (the loop moved toward the aimed face's side by amount); both keep UVs. `get_creases`: the creased edges as segments, with their visibility from a camera position.
- Window: creases drawn while ZModeler is the tool, Align edge loop, Slide edge loop with Slide amount %, and Slide point by drag.
- 164 engine commands; 990 interface strings in every language.

## 0.57.0 · 2026-10-16

### Added

- Creased edges: kept sharp by subdivision (`subdivide`, `multires_divide`, the smooth preview), carried through every level, and saved in projects. `zmodel_edge` and `zmodel_point` take `crease` and `uncrease` (an edge, or every edge at a corner); `zmodel_edge` insert and `zmodel_face` inset and extrude take `crease: true` (auto-crease); a loop that splits a creased edge keeps both halves creased; `poly_pick` reports whether the edge is creased.
- Window: Crease and Uncrease for edges and points in ZModeler action, Auto-crease, a corner ring as the hover for point actions and a creased mark on the edge hover.

### Fixed

- The ten ZModeler action labels were not translated (their values held a colon the string extractor skips); they are now in every language. 985 interface strings in every language.

## 0.56.0 · 2026-10-16

### Added

- ZModeler actions on quad meshes, aimed at a picked point: `poly_pick` (the face, edge and corner under a point or ray), `zmodel_edge` (insert an edge loop at any fraction across the ring, extrude an open-border edge, close a hole with quads), `zmodel_face` (inset, extrude, delete) and `zmodel_point` (slide a corner in its tangent plane). Meshes stay all quads.
- Window: a ZModeler click tool with a hover highlight of the edge or face the next click acts on, ZModeler action and Loop position %.
- 163 engine commands; 974 interface strings in every language.

## 0.55.0 · 2026-10-16

### Changed

- Window: a painted texture's roughness and metalness now drive Lit (PBR) shading per texel, and its opacity draws see-through; before, lit shading took them from the vertex paint. Emissive from a texture is not drawn yet.

## 0.54.0 · 2026-10-16

### Added

- Spotlight, after ZBrush: images held over the view with a placement dial. `spotlight_add` (PNG, up to 16 images), `spotlight_set` (centre, size, angle, opacity, tile, flip, active), `spotlight_list`, `spotlight_image`, `spotlight_remove` (one or all) and `spotlight_apply`, which paints the image's colour (into vertex paint or the texture) or sculpts by its brightness through the current camera, onto front-facing, unoccluded surfaces, whole or under one brush dab; one undo step. The images themselves are view state, not undo steps or project data.
- Window: the Spotlight drawn over the viewport, a dial to move, turn and size the active image, Paint through, Sculpt through, a Spotlight brush (paint or sculpt), Spotlight depth %, Spotlight opacity, Flip Spotlight and Clear Spotlight.
- 159 engine commands; 967 interface strings in every language.

## 0.53.0 · 2026-10-16

### Added

- Painting straight into a texture: `texture_create` (blank or baked from vertex paint, 256 to 4096), `texture_clear`, `get_texture`, and `target: "texture"` on `sculpt_stroke` and `paint_fill`, finer than the mesh; GLB export and `bake_maps` use the texture; saved in projects.
- `pick_paint`: the paint at a surface point, from the texture or the vertex paint.
- Window: painted textures drawn in the viewport, Paint into texture, Make texture and Drop texture, an Eyedropper tool and Material presets (clay, gold, silver, copper, chrome, red plastic, rubber, bone, skin, stone).
- 153 engine commands; 948 interface strings in every language.

## 0.52.0 · 2026-10-16

### Added

- Sculpt layers carry paint and mask as well as shape, with per-channel factors: `layer_set` (strength, shape_factor, paint_factor, mask_factor, name), `layer_offset`, `layer_bake` (all three channels into the base) and `layer_extract` (difference, mask or displaced_only); saved in projects.
- Paint layers: 23 blend modes (darken, lighten, colour dodge and burn, linear burn and light, vivid, pin, hard and soft light, difference, exclusion, subtract, divide, hue, saturation, colour, luminosity added to the five) and `channel_blend` per-channel overrides.
- Window: Layer shape %, Layer paint % and Layer mask % under Strength; Offset layer, Bake layer and Extract layer; the full blend list.
- 149 engine commands; 926 interface strings in every language.

## 0.51.0 · 2026-10-16

### Added

- Selection shapes for `mask_shape`, `group_from_outline` and `cut_shape`: polygon, curve (a smooth closed outline), path (a band `stroke_width` wide), line (one side of a line) and `flip` on every shape; `hide_shape` (hide or show by shape) and `split_shape` (faces inside become a new object, closed with `close`).
- `extract_mask` `mode`: shell (as before), balloon, extrude, splat and project; all closed and watertight.
- Window: Selection shape, Selection action (mask, hide, show, new face group, split off), Flip selection and Path width for the Box and Lasso mask tools; Extract as.
- 145 engine commands; 895 interface strings in every language.

## 0.50.0 · 2026-10-16

### Added

- Alpha options in `sculpt_stroke` and live strokes: `alpha_stretch`, `alpha_rotation` (on top of the angle and roll), `alpha_tile`, `alpha_mid` (grey is zero, so draw, stamp, inflate and noise both raise and carve) and `alpha_invert`.
- Window: Alpha stretch, Alpha rotation, Alpha tiles, Alpha mid % and Invert alpha; tool presets (the brush and its settings) saved, chosen and deleted from Tool preset; a brush cursor ring at the brush's real size.
- 877 interface strings in every language.

## 0.49.0 · 2026-10-16

### Added

- Stroke filters in `sculpt_stroke` and live strokes: `front_facing` (with `view_dir`; live strokes use each ray), `connected_only`, `protect_group` and `protect_groups`, `keep_sharp` (degrees), `accumulate` (false caps a stroke at one dab's depth), `area_sample` and `depth` (depth masking for thin parts).
- Window brush fields: Front faces only, Connected only, Same group only, Keep sharp edges, Accumulate, Area sample % and Depth mask.
- 865 interface strings in every language.

## 0.48.0 · 2026-10-16

### Added

- Stroke options in `sculpt_stroke` and live strokes: `spacing_compensation` (the same deposit at any spacing), `offset` (the brush lifted above or into the surface), `jitter` (seeded position, radius and strength variation per dab) and `snap_radius` (radius in fixed steps).
- Window brush fields: Spacing %, Even deposit, Brush offset %, Stroke jitter %, Snap radius, Constant 3D radius (the brush keeps its scene size when zooming) and Shared radius (off: each brush keeps its own radius and strength).
- 858 interface strings in every language.

## 0.47.0 · 2026-10-16

### Added

- Six brushes in `sculpt_stroke` and live strokes: `elastic` (a Kelvinlet grab that reaches past the brush), `polish` (cuts to a fitted plane, keeps creases), `layer` (raises to a `height` cap per stroke), `nudge` (slides along the surface), `stamp` (one dab) and `layer_reset` (erases the active sculpt layer under the brush).
- Window: Elastic, Polish, Layer, Nudge and Layer reset in the brush rail and Sculpt menu, and a Layer height % control.
- 22 brushes; 851 interface strings in every language.

## 0.46.0 · 2026-10-16

### Added

- `repeat_object`: nested repeaters (up to four line, radial, mirror and curve steps, each with seeded randomize) validated as one merged object, separate copies, linked copies or a preview; `scatter_on_surface`: copies spread by area over another object, aligned to the normal or upright, with spacing, scale range, spin, offset and mask-only.
- Build section: Repeater step and Repeater result fields with Add repeater step, Clear steps and Apply repeater; Scatter count and Scatter on surface.
- 143 engine commands; 845 interface strings in every language.

## 0.45.0 · 2026-10-16

### Added

- UDIM in export: a `bake_maps` `udim` bake keeps every tile's maps on the object (saved in projects, no path needed), and GLB and glTF export give a tiled object one primitive and one material per tile, UVs in 0..1. Objects without tile maps export exactly as before.
- `get_uv_layout` `overview` pictures every occupied tile at once.
- UV section: All tiles shows the overview with tile borders, and a click opens a tile; Bake maps bakes every tile when the islands are spread over tiles.
- 141 engine commands; 820 interface strings in every language.

## 0.44.0 · 2026-10-16

### Added

- UDIM tiles: `uv_tiles` (the tiles islands sit in), `uv_to_tile` (move islands by whole tiles), `uv_pack_udim` (one tile per face group, or islands spread over tiles by area, each tile packed); `bake_maps` bakes one `tile` or every occupied tile (`udim`, files named NAME_color.1001.png); `get_uv_layout` pictures any `tile`.
- UV section: a UV tile field, Island to tile, Tiles by group, Tiles by island and List tiles; the UV checker tints each tile past 1001.
- 141 engine commands; 818 interface strings in every language.

## 0.43.0 · 2026-10-16

### Added

- `get_uvs` (an object's per-corner UVs as base64 float32) and `uv_unwrap` `seams: "charts"` with `chart_angle` (automatic disc-shaped charts grown by normal angle, falling back to facing seams when a chart stretches too far).
- View > UV Checker: a 16 by 16 checker drawn from the active object's UVs, red outside the unit square; UV seams gains Automatic charts.
- 138 engine commands; 805 interface strings in every language.

## 0.42.0 · 2026-10-16

### Added

- `uv_pick` (the nearest UV point to a spot in the layout: vertex, UV, island) and `uv_path` (the shortest path along mesh edges between two vertices, kept inside one island when asked).
- UV view: Alt-click pins points for Relax; Ctrl-click points of one island to build a path; Cut along path, Straighten path and Clear points.
- 137 engine commands; 801 interface strings in every language.

## 0.41.0 · 2026-10-16

### Added

- `uv_sew` (move one UV island onto another along their shared edges and weld them), `uv_cut` (cut a UV seam along a vertex path; a closed loop becomes a new island) and `uv_straighten` (lay a vertex chain on a straight UV line or an axis, spaced by 3D length, and relax the rest).
- UV section: Sew to neighbour.
- 135 engine commands; 785 interface strings in every language.

## 0.40.0 · 2026-10-16

### Added

- `uv_density` (texel density per UV island at a texture size, with mean, min, max and spread), `uv_equalize` (every island to one density, repacked, one undo step) and `uv_relax` (conformal or plain relaxing of UVs with borders and chosen vertices pinned, stretch reported before and after).
- UV section: Relax, Even density and Density.
- 132 engine commands; 778 interface strings in every language.

## 0.39.0 · 2026-10-16

### Added

- `curve_bridge`: a loft between two face-set borders (a group's or the mask's) along a path, or (Snake Curve) a tapering extrusion out of one border; a new open tube object in one undo step.
- Live stroke re-edit: Edit Last Stroke as Curve re-applies the stroke as its handles move (Live re-edit, on by default), as one replaced step.
- Snake from mask and Bridge two groups in the panel and the Sculpt menu, with Snake end size %.
- 129 engine commands; 768 interface strings in every language.

## 0.38.0 · 2026-10-16

### Added

- `group_from_outline`: the faces inside a screen outline (lasso or box, in a named view or the window's own camera), optionally only those facing the camera, into a new or given face group as one undo step.
- Slice curve and Trim curve tools: drag a line across the object; Slice puts the faces on one side into a new face group, Trim cuts that side away (Ctrl for the other side).
- 128 engine commands; 757 interface strings in every language.

## 0.37.0 · 2026-10-16

### Added

- `array_object` gains `scale_start` and `scale_end` (a scale ramp across the copies) and `jitter` {position, rotation, scale, seed} (deterministic random variation), for line, radial and curve arrays, linked copies included. Window: Last copy scale, Array jitter % and Jitter seed.
- The falloff editor's points can be corners or smooth (Alt-click), as on curves; all corners behaves exactly as before.
- 752 interface strings in every language.

## 0.36.0 · 2026-10-16

### Added

- A tube profile editor in the panel: draw a closed cross-section (drag points, click an edge to add one, Alt-click for a corner or a smooth point, Shift-click to remove); Tube profile gains Drawn below and saved profiles (Save profile, Delete saved profile, kept in this browser). An unchanged tube follows the edits.
- Intensity along curve for Apply curve: even, fade in, fade out, fade both ends or pulse, sent as per-point pressure.
- 748 interface strings in every language.

## 0.35.0 · 2026-10-16

### Added

- `curve_from_border`: curve control points along the border of a face group or of the mask, longest border first, evenly spaced, optionally lifted off the surface; read-only.
- Making curves in the window: click with the Curve tool to add points one at a time; Edit Last Stroke as Curve undoes the last brush stroke and brings its path back as handles to move and apply again; Curve from Mask Edge and Curve from Group Border (Sculpt menu and the panel).
- 127 engine commands; 732 interface strings in every language.

## 0.34.0 · 2026-10-16

### Added

- `curve_ik`: drag one control point of a curve and the rest follow as a chain of fixed-length segments (FABRIK), with the first, last, both or neither end pinned; read-only, returns the new points, whether the target was reached and the segment lengths.
- Curves in the window: a radius and a twist per handle (Point radius %, Point twist), Radius along path (Uniform, Start to end with End radius %, Per point) for tubes, Surface offset and Grid snap when placing handles, and Drag as chain (through `curve_ik`).
- A Selection Sets section in the panel: the active object's sets in a list, with Save, Restore and Delete.
- `./formsculpt doctor` checks that every translation table covers the interface strings.
- 126 engine commands; 720 interface strings in every language.

## 0.33.0 · 2026-10-16

### Added

- Selection Sets: `selection_set_save`, `selection_set_restore`, `selection_set_delete`, `selection_set_list` keep and bring back named snapshots of an object's face groups, mask, vertex paint, layer strengths and UVs (all or chosen channels, one undo step, saved in projects). Window: Mask > Selection Sets.
- Channel clipboard: `channel_copy`, `channel_paste`, `channel_clear` move the mask, face groups or paint from one object to another with the same topology. Window: Edit > Channels.
- Viewport backdrop: a gradient with midpoint and vignette or a flat colour, and an infinite anti-aliased floor grid that scales with distance and fades at the horizon. View panel: Background, its colours, midpoint, vignette and Floor grid (kept between sessions); View > Floor Grid (Shift+P) and Gradient Background.
- All 26 languages complete: 703 strings in every table.
- 125 engine commands.

### Changed

- The viewport no longer draws a flat clear colour with a 41-line grid running aliased to the horizon, and the stage no longer shows a dotted pattern behind the canvas.

## 0.32.0 · 2026-10-16

### Added

- Claude in the window: a terminal dock under the viewport (`Mod+J`) with real shells, a Claude Code tab (`Shift+Mod+J`) that runs your own Claude Code connected to formsculpt's MCP tools with no permission prompt, and a Chat tab (`Alt+Mod+J`) where Claude answers in Markdown and sculpts through the same tools, showing each tool call and the views it looked at. Service: `/api/commands/{id}` (window-only commands), `/api/events` (SSE), `WS /api/terminal/{id}`.
- `./build_app` and `build_app.bat`: one command builds the installable desktop app (tools checked, engine, Python module, window, frozen sidecar, Tauri bundle; a disk image and install on macOS, a deb on Linux, msi and nsis on Windows); `./formsculpt app` runs it.
- Commands in the window: every panel button and engine command is a command with label, keys, enabled and checked state; a menu bar (File, Edit, Add, Sculpt, Mask, Topology, Object, Paint, View, Window, Help), right-click menus on the viewport and panel buttons, a `Mod+K` palette and a `Mod+/` shortcut editor with conflict handling.
- Curves: a shared curve model in the engine with smooth or sharp points, fillet rounding of a corner by a radius, Catmull-Rom, B-spline or straight interpolation and closed loops. `sample_curve`; `warp_along_curve` (bend an object along a path); `curve_tube` gains profiles (circle, square, triangle, star, flat or your own outline), round or flat caps, hollow pipes, twist, spirals and start-to-end radius; `lathe` profiles take rounded corners; `edit_build` sets one point's sharp, round, radius or twist. Window: Alt-click a curve handle for a corner, Corner round, Path shape, Closed path, Tube from curve and the tube settings.
- 26 interface languages, English by default (View > Language), switched live; `./formsculpt i18n extract|check`. German seeded; the other tables followed in 0.33.0.
- 118 engine commands.

### Changed

- The frozen engine chooses its own port before starting, so the address handed to Claude Code is real.
- Panel buttons that need an object are disabled with a reason instead of doing nothing; keys work wherever focus is.

## 0.31.0 · 2026-10-12

### Added

- `pose_joint`: a skeleton_mesh object is posed by its own skeleton: one joint turns, the bones beyond it follow, and the mesh moves with automatic weights by distance to each bone, blended across the joint (softness). Works after sculpting; undo brings back the matching skeleton. Window: the Pose joint tool (the Angle field about the Deform axis, Ctrl the other way).
- `groom_fibers`: comb, cut, curl or lengthen fibers from grow_fibers along a stroke; grow_fibers keeps each fiber's guide curve for it. Window: the Comb fibers and Cut fibers tools.
- Desktop: the Linux AppImage, deb and rpm rebuilt at 0.30.0 (the 92.5 of 97 release) and the AppImage launched under Xvfb: window up, service connected, 114 commands in its bundled engine, bevel_edge and clip_plane run through it.
- 116 commands in all. Tests: engine 51, service 18.

## 0.30.0 · 2026-10-12

### Added

- Guided quad remesh: `quad_remesh` takes `guides` (curves as point lists); the grid's edge loops turn to run along their mean direction while flat sides stay square to the world.
- `bevel_edge`: a chamfer or round fillet of a given width on the straight run of sharp edges nearest a point, cut exactly with a prism so the rest of the mesh is untouched. Window: the Bevel edge tool (Ctrl for round).
- `clip_plane`: a flat exact cut along a plane, keeping one side or slicing into two capped objects. Window: the Clip tool (a level cut through the click as seen; Ctrl slices).
- Skeleton editing: `skeleton_mesh` objects stay editable; `edit_build` takes `add` (a joint linked to the nearest) and `drag` (move the nearest joint), and `spheres`, `links`, `blend`, `resolution`. Window: the Add joint tool.
- `uv_move_point`: drag one UV vertex, or every corner within a radius with falloff. Window: Shift-drag in the UV view (Alt for the soft reach).
- `substance_sync`: Painter's exported BaseColor, Roughness and Metallic read back onto the paint and the colour map. Window: From Substance; service: `/api/engine/substance/sync`.
- Path render: added directional `lights`, `sun` off, depth of field (`aperture`, `focus`) and `pass` (depth, normal, ao). Service: `pass` and `aperture` on `/api/engine/view`.
- 114 commands in all. Tests: engine 49, service 18.

## 0.29.0 · 2026-10-12

### Added

- `cloth_drape`: cloth falling under gravity onto the other objects and a floor, edges keeping their length, masked vertices pinned. Window: Drape cloth.
- `pose`: Transpose-style posing; the unmasked part turns about a joint, with falloff. Window: Pose.
- `grow_fibers`: hair, fur and grass as tapered fibers from the masked area, with droop, clumping and colour. Window: Grow fibers.
- Path-traced rendering: `get_view` with `render: "path"` (samples, bounces): sky and sun light, soft shadows, bounced light, glossy paint, glow and see-through paint. Window: Path render; service: `/api/engine/view?render=path`.
- Manual retopology: `retopo_face` adds quads snapped onto the sculpt and joined to their neighbours. Window: the Retopo quad tool.
- Edge tools: `insert_edge_loop` (window: the Edge loop tool), `bridge` and `delete_faces` (window: Bridge borders, Delete masked faces).
- `send_to_substance`: a Substance 3D Painter package (low mesh with UVs, high mesh, baked maps under Painter's names, README). OBJ export writes UVs. Window: To Substance; service: `/api/engine/substance`.
- 110 commands in all. Tests: engine 42, service 18.

## 0.28.0 · 2026-10-12

### Added

- Exact mesh booleans: `boolean` cuts along the true intersection by default (`method: "exact"`), keeping sharp edges, flat faces, sculpted detail and paint; open input falls back to the voxel boolean and says why; `method: "voxel"` and `blend` keep the voxel route. Built on boolmesh (MPL-2.0).
- Live boolean: the window draws the exact union, difference or intersection of two objects in their place and follows as either changes; Union, Subtract or Intersect keeps it. Service route `/api/engine/boolean_preview`; also in the browser engine.
- Tests: exact booleans (notch geometry, coplanar faces, paint, fallback, nothing left), the preview route, the browser engine's preview (engine 34, service 17, browser engine 14 checks).

### Changed

- Minimum Rust is 1.88 (boolmesh needs it).
- The window's note is a fixed three-line box, so a long note no longer moves the sections below it.

## 0.27.0 · 2026-10-12

### Added

- The browser engine: the whole engine (all 102 commands, live strokes, files) built to WebAssembly as `fsc-wasm` (`./formsculpt engine wasm`, 2.4 MB). The window uses it when no engine service answers, or at `?engine=wasm`, and then needs no service at all; agents, plugins, autosave, the bridge and NodeMode still need the service.
- USD as text: `.usda` export (a Mesh prim per object with colour, opacity and UVs) and import, checked against Pixar's own library.
- Tests: the browser engine in Node (`frontend/e2e/wasm_smoke.mjs`, run by `./formsculpt test engine`), its C surface natively, USD (engine 33 and the browser engine's 12 checks, service 16). CI builds the browser engine.

### Changed

- Engine threads are the `parallel` feature of fsc-commands (on for the service and tests, off in the browser).
- Live strokes, the mesh payload and the maps zip moved from the Python module into `fsc_commands::live`, shared by both engines.

## 0.26.0 · 2026-10-12

### Added

- Opacity and emissive paint channels: paint is seven floats per vertex. `paint_fill` and the paint brush take `opacity` and `emissive`; the viewport draws see-through paint as a screen-door and glow in the paint colour; GLB carries colour alpha with blending and the glow, bakes put opacity in the colour map's alpha and write a glow map (`emissive.png`, `emissiveTexture`). Window: Opacity and Emissive in the Paint section.
- UV editing: `uv_unwrap` takes `seams: "groups"` to cut along face groups; `get_uv_layout` pictures the layout and lists its islands; `uv_transform` moves, turns or scales an island; `uv_pack` packs islands back (102 commands in all). Window: a UV section with the layout, click to choose and drag to move islands, Turn 90, Scale up and down, Pack. The scene summary says whether an object has UVs.
- Tests for each of these (engine 32, service 15).

### Changed

- Projects save seven floats of paint; projects from before 0.26.0 open opaque without glow.

## 0.25.0 · 2026-10-12

### Added

- Dynamic subdivision: a smooth preview that draws objects Loop-subdivided 1 to 3 levels for display while every command and stroke works on the sculpted mesh. Window: Smooth preview in the View section; service: `/api/engine/mesh/{id}?smooth=N`; agents: `get_view` takes `smooth`.
- `uv_unwrap` lays each chart flat by least-squares conformal maps by default (`method: "project"` keeps the box projection) and reports `stretch`, the mean and worst angle distortion. Window: Unwrap UVs reports both.
- Tests for each of these (engine 29, service 14).

### Changed

- The modeling skill's "not yet available" list no longer says there is no bevel or turntable; it names edge loops, chosen-edge chamfers and hand-placed seams instead.

## 0.24.0 · 2026-10-12

### Added

- FBX: binary FBX 7.4 export (meshes, normals, vertex colours, sculpt layers as blend shapes) and 7.x import (placement, colours, compressed arrays, welded vertices), checked both ways against assimp. Window: FBX in Export format and the file picker.
- `set_material`: subsurface scattering and transmission per object, saved in projects (99 commands in all). The viewport's lit shading draws subsurface with real thickness from the key light's depth map and refracts the environment through transmissive objects. Window: Subsurface and Transmission in the Paint section.
- 3D mouse: 3Dconnexion devices over WebHID pan, zoom and turn the view (Chrome and Edge). Window: 3D mouse in the View section.
- Tests for FBX and materials (engine 26, service 13).

## 0.23.0 · 2026-10-12

### Added

- `bevel_edges`: a volumetric bevel that rounds convex edges, fills concave ones, or both, faces staying in place. Window: Bevel edges in the Object section.
- `edit_build`: tubes and lathes stay editable (new curve or profile, points moved by index, radius, segments) until sculpted; `get_scene` shows `editable_build`. Window: Tube radius and Lathe profile remake the active one.
- `bridge_send` and `bridge_sync`: a two-way file bridge to any app (98 commands in all). Window: Bridge to app, with a sync every 3 seconds; service route `/api/engine/bridge`.
- Plugins declare `PARAMS` (fields drawn in the Plugins section) and `CLICK` (a surface tool, the Plugin tool); a new example, `rivets`.
- Tests for each of these (engine 24, service 12).

### Changed

- Compiled desktop apps wait until parity reaches 95 percent, by the owner's direction; the Linux build scripts stay in the tree.

## 0.22.0 · 2026-10-12

### Added

- Tests, now that the build is stable: 21 engine tests through the command registry (`native/crates/fsc-commands/tests`), 10 service tests on the FastAPI app (`backend/tests`), and a window smoke test (`frontend/e2e/smoke.py`). `./formsculpt test [all|engine|service|e2e]` runs them; CI runs the engine and service suites.
- Linux desktop bundles (AppImage, deb, rpm) rebuilt at this version and launched on their own bundled engine.

### Fixed

- CI's shell syntax check ran `bash -n` over the Python files in `setup/` and failed; it now skips them.

## 0.21.0 · 2026-10-12

### Added

- `insert_along`: copies of a primitive or another object strung along a surface stroke, spaced and turned to follow it. Window: the Insert brush.
- `group_auto` by `paint` (painted regions, slivers folded away) and by `uv` (UV islands); `group_paint`, a group brush along a stroke. Window: Groups by paint, Groups by UV and the Group brush.
- `record_animation`: a timeline of eased keyframes for the camera's turn, height and zoom and for sculpt layer strengths, rendered to a looping animated PNG; `record_history`, a movie of every undo step from the start (94 commands in all). Window: Add key, Record animation, Clear keys and History movie; service routes `/api/engine/animation` and `/api/engine/history_movie`.
- glTF in its separate form: `export_mesh` to a `.gltf` writes a `.bin` beside it, and `import_mesh` reads a `.gltf` whose buffers are files beside it.

## 0.20.0 · 2026-10-12

### Added

- `vdm_stamp` and `vdm_capture`: vector displacement stamps that can overhang (horn, hook, mushroom built in) and new maps captured from a sculpted plane. Window: the VDM stamp tool, Stamp map and Capture VDM.
- `text_mesh`: solid 3D text in a rounded stroke font. `extrude_shape`: closed outlines (holes by even-odd) extruded with rounded edges. Window: Text with Build text, and Extrude outline from the front Silhouette outline.
- `boolean` `blend`: a filleted seam, so a union fuses two parts and a difference leaves a rounded cut. Window: Boolean blend.
- `cut_shape`: a closed outline extruded through the object along the view, cut away or kept (90 commands in all). Window: Lasso cut and Lasso trim.

### Fixed

- The cube and plane primitives were wound inward since 0.2.0: the cube was inside out and the plane faced down. Both face out now, and every primitive passes the print check.

## 0.19.0 · 2026-10-12

### Added

- `shadow_box`: a closed solid from two or three outlines seen from the front, side and top, with a blend for rounded meeting edges (85 commands in all). Window: the Silhouette tool keeps an outline per view, then Build shadow box and Clear outlines.
- `array_object` modes `mirror` (one reflected copy across an axis) and `curve` (copies spaced along a path, turned to follow it), and `linked` copies that follow every change to their original until edited themselves; `get_scene` shows `instance_of`. Window: Mirror copy, Array on curve (along the Curve stroke's path) and Linked copies.
- Interface customization: every panel section folds under its heading, the panel can sit on the left, it comes in small, normal and large sizes, and any panel button can be pinned to the tool rail by right-clicking it (Clear rail empties it), all kept in the browser.

## 0.18.0 · 2026-10-11

### Added

- `paint_project`: paint an image onto the surface from a view (only what that view sees, fading at grazing angles) or tiled triplanar, into the active paint layer (84 commands in all). Window: Project image and Tile image with Image opacity.
- Reference images on a plane in the scene (front, side or top) as well as over the view.
- Python scripting: `./formsculpt script FILE [JSON]` runs a script with `fsc.call(command, **args)` on the running engine or its own.
- Plugins: Python files in `plugins/` or `~/.formsculpt/plugins` with a `run(fsc, args)`, listed and run from the window's Plugins section (`/api/plugins`); two examples, a rock and a display pedestal.

## 0.17.0 · 2026-10-11

### Added

- `edit_primitive`: change a primitive's size, detail, height or thickness until anything else changes it; `get_scene` shows `primitive` while it is editable (83 commands in all). Window: Primitive size, detail and height with Apply to primitive.
- `surface_noise` noise editor: `pattern` (value, ridged, turbulence, cells, alpha), `octaves`, `gain`, `stretch`, and `alpha` for the tiled alpha pattern. Window: the noise editor fields in the Layers section.
- Lighting: the key light's direction, height, strength and colour, in the view or fixed in the world; shadows from the key light; up to three added lights; a ground shadow catcher.

## 0.16.0 · 2026-10-11

### Added

- `lattice_deform`: free-form deformation by a lattice of 2 to 6 control points per axis around the object, held by the mask (82 commands in all).
- Window: a Transform tool (an on-canvas gizmo: arrows move, rings turn, squares scale along an axis, the centre square scales evenly, previewed live and sent as one transform_object) and a Lattice tool (drag the cage's points).
- Touch: two fingers pan and pinch-zoom; a finger's stroke starts once it moves, so a pinch leaves no dab.
- Pen tilt turns the brush alpha (`tilt` on the stroke socket's samples).

## 0.15.0 · 2026-10-11

### Added

- Image-based lighting in the window: Studio, Sunset, Overcast and Night environments, or a loaded Radiance .hdr or image, lighting lit (PBR) shading with diffuse and roughness-blurred reflections; rotation, exposure, the fixed lights' share, tone mapping (Reinhard, ACES filmic, none), and the environment shown behind the model with a blur.
- Post effects: screen-space ambient occlusion, bloom, depth of field focused at the orbit target, vignette and film grain, each off by default.
- A Lighting section between View and Keys.

## 0.14.0 · 2026-10-11

### Added

- Paint layers: `paint_layer_add`, `paint_layer_set` (name, blend, opacity, visibility, move up or down), `paint_layer_select` (a layer or the base), `paint_layer_delete`, `paint_layer_merge` (down, keeping the look) and `paint_layer_flatten` (81 commands in all). Blend modes: normal, multiply, screen, overlay, add.
- The paint brush, `paint_fill`, `paint_clear` and smudge work on the active paint layer or the base; inverting the paint brush erases a layer. Undo covers both the layer and the composite.
- Projects save the paint base and layers; `get_scene` lists `paint_layers` and `active_paint_layer`.
- Window: Paint into, Blend, Opacity and Visible in the Paint section, with New paint layer, Delete paint layer, Merge down, Flatten paint, Move up and Move down.

## 0.13.0 · 2026-10-11

### Added

- `sculpt_stroke`: `falloff_curve` (a drawn brush profile from centre to rim), `stroke: "spray"` with `spray` (seeded scatter, random turn and strength per dab), `pressure_gamma`, `pressure_strength` and `pressure_size`.
- Window: a falloff curve editor with the Falloff presets, Pressure curve, Pressure strength and Pressure size, a Spray stroke, a Drag dot tool, and the Curve stroke tool (draw on the surface, drag handles, Apply curve with the last brush as often as needed, Clear curve).

### Changed

- Drag stamp now uses the last sculpting brush and all Brush settings, not always Draw.

## 0.12.0 · 2026-10-11

### Added

- Brush alphas: `alpha` on `sculpt_stroke` and in the window shapes every dab with a gray stamp (built-ins square, noise, cracks, rings, star, stripes, dots), turned by `alpha_angle`, upright by `alpha_up` or rolled along the path with `stroke: "roll"`; `alpha_load` adds any PNG by name (75 commands in all).
- `smudge` brush: drags paint colour along the stroke.
- Window: Alpha, Alpha angle and Stroke fields with Load alpha; a Drag stamp tool (one dab sized and turned by the drag); Smudge.
- Image matcaps (Load matcap in the View section) and Shade active only, for a different shading per object.
- Custom hotkeys: a Keys section to bind any tool, view, file action or registry command; the registry's declared keys are now the defaults, and changes are kept in this browser.

## 0.11.0 · 2026-10-11

### Added

- Face groups: `group_auto` (by angle or by parts), `group_from_mask`, `group_clear`, `mask_by_group`; groups carried through subdivision and levels, saved in projects, shown in colour (Face groups in the View section, `shading: "groups"` in get_view).
- `hide_faces`: hide, show or isolate faces by group or mask, invert, show all; hidden faces are not drawn, rendered or hit, and their vertices hold still.
- `array_object` (linear or radial, separate or merged), `insert_mesh` (a primitive or a copy at a point on a surface), `set_folder` with folder visibility, `record_turntable` (an animated PNG), `subdivide` with `sharp_border` (74 commands in all).
- Window: Group from mask, Auto groups, Hide masked, Invert hidden, Show faces; Mask group, Hide group and Insert tools; Array in line and Array radial; Put in folder and Isolate folder; Trackball rotation; a reference image with opacity; a Turntable download.

## 0.10.0 · 2026-10-11

### Added

- Brushes: `relax` (evens triangles without shrinking), `planar`, `trim`, `snake_hook` and `noise`; the lazy stabilizer is now a rope, with a Lazy mouse slider in the Brush panel.
- `surface_noise`: fractal noise over the whole object in a new sculpt layer, adjustable by its strength.
- Masks: `mask_shape` (box, ellipse, lasso, in get_view picture coordinates or the window's camera), `mask_topology` (by distance along the surface), `mask_cavity` (creases or peaks), `mask_by_color`, `mask_grow` (and shrink); Box mask, Lasso mask and Topo mask tools and mask buttons in the window.
- `set_visibility` (hide, show, isolate, show all), `arrange_objects` (align and distribute, levels included), `pick`, `get_history` and `history_go_to` (65 commands in all); `get_scene` reports masked vertices.
- Window: a View section (field of view, Hide, Isolate, Show all), pivot on a double-clicked point (with Orbit, or Alt), Align and Distribute, a Noise layer button and a History list that jumps to any step.

## 0.9.0 · 2026-10-11

### Added

- `get_view`: renders the scene to a PNG on the CPU with the window's shading (matcaps, PBR, paint, masks), from named views or any yaw and pitch, and returns it to agents as an MCP image (54 commands in all). `/api/engine/view` serves the same picture.
- Send to NodeMode: standalone, the engine uploads the scene as GLB with a rendered preview and announces it to NodeMode (formvis's protocol, with a NodeMode address in the File section); embedded in the NodeMode portal, the window hands both to the host page (`host.ts`).
- Desktop: a native save dialog for Save, Export and the maps zip; the AppImage, deb and rpm build on Linux here.

### Fixed

- The frozen engine now carries the compiled engine module (it is rebuilt when missing or out of date), and its self-check fails unless a real command runs.
- The engine exits when the desktop shell that started it is gone, so a crashed or force-quit app no longer leaves it running.
- The desktop build had never run: the Tauri crate (2.12) and npm API (2.11) were mismatched, which the bundler refuses; the shell is pinned to formvis's tested set (tauri 2.11.6).
- Desktop CI on Windows: the scripts now find a Windows venv; the Linux leg installs libxdo.

## 0.8.1 · 2026-10-11

### Added

- `skeleton_mesh`: a watertight, even base mesh from spheres joined by tapered limbs, smoothly merged (biped watertight at every resolution from 48 to 256, 15 to 855 ms).
- `curve_tube`: a tube swept along a smooth curve, tapered by per-point radius, capped or closed into a ring.
- `lathe`: a solid spun from a [radius, y] profile (53 commands in all).
- A Build section in the window: skeleton presets (biped, quadruped, hand, snake), lathe profiles (vase, bottle, goblet, column) and the tube radius; a Tube brush that draws a tube on the plane through the view's centre.

### Fixed

- Implicit meshes go through the non-manifold split, as booleans do: thin limbs within one voxel left 2 to 4 non-manifold edges.

## 0.8.0 · 2026-10-11

### Added

- `quad_remesh`: an even, quad-dominant mesh near a target face count (within 6 percent in the checks), relaxed on the original surface; OBJ export writes the quads.
- `project_detail`: move an object's vertices onto another object's surface, for the remesh, divide and project workflow.
- `extract_mask` (a closed shell from the masked area), `extrude_mask` and `inset_mask` (50 commands in all).
- Quad remesh with a target, Project from, and Extract, Extrude and Inset mask in the window.

### Changed

- Duplicate in the window copies in place, as ZBrush does, instead of one object-width to the side.

## 0.7.1 · 2026-10-11

### Added

- `uv_unwrap`: projection charts packed into the unit square (UVs per corner, cleared by topology changes).
- `bake_maps`: colour and roughness-metal maps from paint, a tangent-space normal map and a 32-bit EXR displacement map from the highest subdivision level or another object (`source_id`), at 256 to 4096 pixels, optionally written to a folder (45 commands in all).
- GLB export with UVs, tangents and embedded colour, roughness-metal and normal textures (Khronos-valid; renders in three.js); `.fsc` keeps UVs and maps; `/api/engine/maps/{id}` downloads the four files as a zip.
- Unwrap UVs, Bake maps (with a size menu) and Download maps in the Paint section.

## 0.7.0 · 2026-10-11

### Added

- Vertex paint: colour, roughness and metalness per vertex. The `paint` brush on `sculpt_stroke` (with `color`, `roughness`, `metalness`), `paint_fill` held by the mask and `paint_clear` (43 commands in all), each with exact undo.
- Paint follows subdivision levels, dyntopo, remesh, decimate, repair, booleans, split and merge, and is saved in `.fsc`, read and written in PLY and OBJ (vertex colours) and GLB (COLOR_0 plus a material with the average roughness and metalness).
- The viewport shows paint live while painting, with a shading menu: five matcaps (clay, red wax, pearl, bronze, gray) and a lit PBR mode that uses the painted roughness and metalness. The Paint panel section and brush.

### Fixed

- Stepping down from a rebuilt lower level (multires_reconstruct) put the mask on the wrong vertices; levels now record which upper vertex each lower vertex is.

## 0.6.0 · 2026-10-11

### Added

- `.fsc` projects: `save_project` and `open_project` keep objects, masks, subdivision levels and sculpt layers and reopen identical; the service autosaves every minute after a change and can recover it.
- `import_mesh` for OBJ, STL, PLY, glTF/GLB (embedded buffers) and 3MF; `export_mesh` to OBJ, STL, PLY, GLB (sculpt layers as morph targets; passes the Khronos glTF validator) and 3MF.
- `print_check`: watertight, non-manifold, inside-out, size, volume and area in millimetres, sampled wall thickness, and a printable verdict. `repair_mesh` splits touching surfaces, fills holes and drops degenerate triangles (41 commands in all).
- The File section (Open, Save, Export with a format menu, Print check, Repair, Recover) and Mod+S, Mod+O, Mod+E; the service routes `/api/engine/import`, `/export`, `/project`, `/autosave`.

### Fixed

- After opening a project the window could keep drawing a cached mesh from the previous scene with the same object id and revision; loaded objects now get fresh revisions and ids never go back.

## 0.5.0 · 2026-10-11

### Added

- `boolean`: union, difference and intersection of two objects through a voxel grid, watertight, with exact whole-scene undo. Non-manifold edges that surface nets leave along thin rims are split away.
- Object commands `duplicate_object`, `rename_object`, `merge_objects`, `split_parts`, `transform_object` (move, rotate, scale around the bounds centre) and `deform_object` (bend, twist, taper); the mask holds vertices in place for transforms and deformers.
- Sculpt layers: `layer_add`, `layer_select`, `layer_set_strength`, `layer_delete`, `layer_apply`; strokes record into the active layer and undo exactly. `get_scene` lists each object's layers and active layer (35 commands in all).
- The Object and Layers panel sections.

### Changed

- The voxel remesh is now split into a distance-field stage and a surface stage shared with booleans; its output is unchanged.
- Remesh resolution in the panel is now Voxel resolution and also sets boolean resolution.

## 0.4.1 · 2026-10-11

### Added

- Multiresolution levels: `multires_divide`, `multires_set_level` (a level number, or one step up or down), `multires_delete_higher`, `multires_delete_lower`, and `multires_reconstruct`, which rebuilds a lower level for a mesh with subdivision structure (23 commands in all). Edits on a lower level carry up with the higher detail kept in a tangent frame; each is one undo step. The Multiresolution panel section, the Level readout and the keys Mod+D, D and Shift+D.
- Dynamic topology collapses edges shorter than 0.4 of the detail size, and `dyntopo_size` sets a fixed edge length; the panel's Detail mode offers brush, constant and screen detail.
- `get_scene` reports each object's `level` and `levels`.

### Changed

- Strokes refit only the BVH nodes they touched: a sample costs 0.21 ms on 327,680 triangles and 0.70 ms on 1,310,720 (3.6 and 14.6 ms in 0.4.0).
- Mod+D now divides; `subdivide` keeps its one-step behaviour without a key.
- While an object has levels, `subdivide`, `remesh_voxel`, `decimate`, `fill_holes` and dyntopo strokes refuse with `has_levels`.

## 0.4.0 · 2026-10-11

### Added

- Topology in `fsc-topo`: Loop subdivision, voxel remesh (narrow-band distance field, pseudo-normal signs, surface nets), quadric decimation, hole filling and edge utilities.
- Dynamic topology for strokes (`dyntopo` on `sculpt_stroke` and in the Brush panel): edges under the brush split to the detail size, with curved midpoints and tangential relaxation.
- Commands `subdivide`, `remesh_voxel`, `decimate`, `fill_holes`, `mesh_check` (18 in all), each topology change one undo step.
- The Topology panel section, and live mesh refetch during dyntopo strokes.

## 0.3.0 · 2026-10-11

### Added

- Sculpting in `fsc-sculpt`: strokes with dab spacing, pressure, lazy smoothing and four falloffs; brushes draw, clay, inflate, pinch, crease, flatten, smooth, grab and mask; mirror x, y, z and radial symmetry.
- Vertex topology tables, per-object masks and BVH refit in `fsc-core`.
- Undo and redo for strokes, mask changes, adding and deleting objects and new scenes.
- Commands `sculpt_stroke`, `mask_invert`, `mask_clear`, `mask_blur`, `mask_sharpen`, `undo`, `redo` (13 in all).
- Live strokes from the viewport over `/api/engine/stroke` with partial buffer uploads; masks shown in the viewport; the Brush and Edit panels and the undo keys.
- The MCP server at `/mcp` over the engine's catalogue, the `sculpt_strategy` prompt, the consent dialog, live window refresh after an agent's change, `./formsculpt mcp`, `./formsculpt agents sync|install`, `.mcp.json`, `.codex/config.toml`, `.cursor/mcp.json` and the `formsculpt-modeling` skill.

## 0.2.0 · 2026-10-11

### Added

- The mesh core in `fsc-core`: contiguous mesh buffers with area-weighted normals, seven primitives (icosphere, uv sphere, welded cube, cylinder, cone, torus, plane), a binned-SAH triangle BVH with raycasts and brush-radius vertex queries, and a revisioned scene.
- `./formsculpt bench`, timing mesh build, normals, the BVH, raycasts and radius queries into `bench-results/`.
- Five registry commands: `get_scene`, `new_scene`, `add_primitive`, `select_object`, `delete_object`; commands now run against an engine session.
- The `fsc_engine` PyO3 module (`native/crates/fsc-py`), built by maturin into the backend; `./formsculpt engine build` and `install` build it.
- Engine routes: `/api/engine/catalogue`, `/api/engine/dispatch` and `/api/engine/mesh/{id}` (binary); capabilities report the engine module.
- The WebGL2 viewport: clay matcap shading, ground grid, orbit, pan, zoom, snap views, orthographic toggle, frame; the panel adds primitives and lists the scene.

### Not yet

- The WASM build of the engine for the window (the wasm32 target could not be fetched on the build machine) and the WebGPU renderer.

## 0.1.0 · 2026-10-11

### Added

- The scaffold: the `./formsculpt` dispatcher with one script per command in `setup/`, and Windows twins for install and boot.
- The Rust engine workspace in `native/` with six crates, and `fsc-commands`, the single command registry, with its first command (`system.info`, MCP name `get_engine_info`) and the `fsc-catalogue` exporter.
- The FastAPI engine service on 127.0.0.1:8196 with health, version and capabilities, cross-origin isolation headers, and the built frontend served from `/`.
- The frontend shell on Vite (port 5196, loopback only): tokens, the stacking scale, inline icons, theme applied before first paint, a live service status.
- The Tauri 2 desktop shell in formvis's shape, with a content security policy and the `.fsc` file association.
- CI for the frontend build, the engine check, the backend self-check and probe, and the script and text hygiene scans; the desktop release workflow; the wiki workflow.
- The `formsculpt-harness` project skill pack.
