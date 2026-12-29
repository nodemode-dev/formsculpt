# frontend HASHOUT_LOG

Living log for the frontend side, _v0.1.0. Read the map and the TOC first; entries are anchored by file and symbol, and removed code is quoted in full.

## Org-navi-map

```text
frontend/
  index.html              critical style, pre-paint theme boot, #app and #overlay-root
  vite.config.ts          port 5260, host false, strictPort, isolation headers, /api proxy
  package.json            scripts dev, build, preview, typecheck, tauri
  public/favicon.svg      tab icon
  public/splash.html      the desktop splash window's page
  src/main.ts             stylesheet imports, start()
  src/app.ts              builds the shell once, polls the service, patches text in place
  src/version.ts          VERSION, a version site
  src/engine/service.ts   the only HTTP client: fetchVersion, dispatch, fetchMesh (FSCM binary)
  src/viewport/math.ts    Vec3 helpers, lookAt, perspective, ortho, multiply
  src/viewport/camera.ts  OrbitCamera: orbit, pan, zoom, frame, snap views, orthographic
  src/viewport/gl-renderer.ts  WebGL2 renderer: procedural matcap shading, ground grid, per-object buffers
  src/viewport/kelvin.ts  kelvinColor (a light's colour from a colour temperature), linearToHex
  src/viewport/viewport.ts     canvas, DPR resize, render on demand, pointer and wheel navigation
  src/ui/dom.ts           el, setText, setAttr (write only on change)
  src/ui/icons.ts         inline currentColor SVG icons
  src/styles/tokens.css   colour, spacing, size tokens and the stacking scale
  src/styles/fonts.css    fontsource imports
  src/styles/shell.css    grid shell, bars, rail, stage, panel, status
  src/styles/home.css     the Home screen, its cards, chips, badges, toasts and the Home layers
  src/engine/library.ts   the HTTP client of the sculpt library (/api/sculpts and its Trash, templates, settings)
  src/ui/home.ts          the Home screen, the open sculpt, save to the library, the Home commands
  src/ui/toast.ts         toast, pushToast, dismissToast (#toast-root made on first use)
  src/ui/brand.ts         brandMark
  src/ui/demos.ts         DEMOS, empty this release
  src/ui/preferences.ts   PreferencesDialog: theme, layout, language, Menus in Window, Home, key map
  src/ui/engine-notice.ts the browser-engine notice with Retry
  src/ui/browser-menu.ts  hideBrowserMenu, the family's file: no browser menu on a right-click outside text
```

## Contents

- [index.html](#indexhtml)
- [vite.config.ts](#viteconfigts)
- [src/app.ts](#srcappts)
- [src/styles/tokens.css](#srcstylestokenscss)
- [The desktop shell: the family splash, the native menu bar, the quit gate](#the-desktop-shell-the-family-splash-the-native-menu-bar-the-quit-gate)
- [The Home screen](#the-home-screen)
- [Home and the title row after the 1.20.0 verification](#home-and-the-title-row-after-the-1200-verification)
- [formsculpt 1.21.0 · the window and Home](#formsculpt-1210--the-window-and-home)
- [formsculpt 1.22.0 · the agent dock 2.2.0](#formsculpt-1220--the-agent-dock-220)
- [formsculpt 1.28.0 · menus under the bar](#formsculpt-1280--menus-under-the-bar)

## index.html

### index.html · theme boot script
- refers-to: index.html :: inline script in head
- kind: rationale
- logged: v0.1.0 · 2026-10-11
Runs before the body exists, so the saved accent and the light profile are on the root element before first paint; no theme flash on hard reload. It reads the shared `nodemode_ui_settings` key so a NodeMode host and formsculpt agree. `#app` stays hidden until `body.app-ready`, which `start()` adds after the shell is built in one pass.

## vite.config.ts

### vite.config.ts · ISOLATION headers
- refers-to: vite.config.ts :: ISOLATION
- kind: rationale
- logged: v0.1.0 · 2026-10-11
Cross-origin isolation (COOP same-origin, COEP require-corp) is set from day one because the WASM engine planned for 0.2.0 runs threads over SharedArrayBuffer, which browsers only allow on isolated pages. The engine service sends the same headers (backend `CrossOriginIsolation`).

## src/app.ts

### src/app.ts · buildShell and poll
- refers-to: src/app.ts :: buildShell, poll
- kind: rationale
- logged: v0.1.0 · 2026-10-11
The shell is built once. `poll` only writes the status dot's `data-state` and two text nodes through `setAttr` and `setText`, which skip unchanged values, so a 5 second poll never rebuilds or reflows. The status text has a reserved `min-width` (22ch) and the version cell 9ch with tabular numerals, so the change from "connecting" to "service connected" moves nothing.

## src/styles/tokens.css

### src/styles/tokens.css · stacking scale
- refers-to: src/styles/tokens.css :: --z-* tokens
- kind: explainer
- logged: v0.1.0 · 2026-10-11
Every z-index is a `var(--z-*)`. The bands mirror formvis and NodeMode so an embedded formsculpt never collides with its host.

| Token | Value | Use |
| --- | --- | --- |
| --z-base | 0 | stage |
| --z-raised | 8 | hovered items |
| --z-selected | 9 | selected items |
| --z-rail | 10 | tool rail |
| --z-chrome | 100 | app bar, status bar |
| --z-menu | 200 | menus anchored to chrome |
| --z-temp | 500 | drag artifacts |
| --z-companion | 800 | floating panels |
| --z-taskbar | 900 | floating taskbar |
| --z-modal | 1000 | modals |
| --z-settings | 1500 | settings popout |
| --z-context | 2000 | context menus, dialogs |
| --z-portal | 4000 | extension panels |
| --z-overlay | 50000 | full-screen editors |
| --z-overlay-modal | 60000 | modals over an overlay |
| --z-debug | 100000 | development only |

Anything that must escape its container renders into `#overlay-root`, a direct child of `body`.

## src/engine/service.ts

### src/engine/service.ts · whole file
- refers-to: src/engine/service.ts
- kind: warning-context
- logged: v0.2.0 · 2026-10-11
In 0.2.0 this file was replaced whole instead of extended by edits (a SEDO slip, declared in the turn ledger). `fetchVersion` is unchanged; the 0.1.0 `Health` interface, never used, went with it:

```ts
export interface Health {
  ok: boolean;
}
```

## src/viewport/gl-renderer.ts

### src/viewport/gl-renderer.ts · MESH_FS
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS
- kind: rationale
- logged: v0.2.0 · 2026-10-11
A procedural clay matcap (key, fill, rim, a highlight placed by the matcap coordinate of the reflected view vector) so the viewport needs no texture asset. WebGL2 comes first because the Linux desktop webview (WebKitGTK) has no WebGPU; the WebGPU path is the next renderer behind the same `upload`, `remove`, `render` surface. Back faces flip their normal so open meshes (the plane) shade on both sides.

## src/viewport/viewport.ts

### src/viewport/viewport.ts · invalidate
- refers-to: src/viewport/viewport.ts :: invalidate, draw
- kind: rationale
- logged: v0.2.0 · 2026-10-11
Renders on demand: one requestAnimationFrame per change, none while idle. Left drag orbits, right or middle drag (or Shift) pans, Ctrl drag or the wheel zooms. Keys on the focused canvas (in app.ts): 1, 3, 7 for front, right and top, Ctrl for the opposite side, 5 toggles orthographic, F frames the active object, Delete removes it.

## src/app.ts

### src/app.ts · SceneView and panel order
- refers-to: src/app.ts :: SceneView.apply, SceneView.patchList, buildShell
- kind: rationale
- logged: v0.2.0 · 2026-10-11
The object list is patched by id: rows are added or removed only when objects are, and names, counts and `aria-current` are written through `setText` and `setAttr`. Meshes are fetched only when an object's revision differs from the uploaded one. The Scene list sits last in the panel: a throttled run with it above the stats measured a layout shift of 0.0012 as the list grew; at the bottom it pushes nothing and the shift is 0.

## src/engine/stroke-client.ts

### src/engine/stroke-client.ts · StrokeClient
- refers-to: src/engine/stroke-client.ts :: StrokeClient.begin, move, end, missed
- kind: rationale
- logged: v0.3.0 · 2026-10-11
One WebSocket, opened early (`warm`) so the first stroke does not wait on a handshake. The brush radius is set in screen pixels and converted to world units at the stroke's start from the camera distance. If the server says the first sample missed the mesh, the viewport ends the stroke and turns the drag into an orbit, the way Nomad treats a drag that starts off the model. Vite proxies the socket (`ws: true`).

## src/viewport/gl-renderer.ts

### src/viewport/gl-renderer.ts · patch
- refers-to: src/viewport/gl-renderer.ts :: GlRenderer.patch, setRevision
- kind: rationale
- logged: v0.3.0 · 2026-10-11
The renderer keeps a CPU copy of each mesh, writes changed vertices into it and uploads the span from the lowest to the highest changed index with `bufferSubData`; the mask is a third vertex attribute that darkens masked areas in the shader. At stroke end the mesh's revision is set from the server so the next scene refresh does not refetch the whole mesh.

### src/viewport/gl-renderer.ts · import line
- refers-to: src/viewport/gl-renderer.ts :: first line
- kind: warning-context
- logged: v0.3.0 · 2026-10-11
In 0.3.0 the import line (adding `VertexUpdate`) was changed with `sed -i` instead of a hand edit, against SEDO. The result is the intended one-line change; it is declared here and in the turn ledger.

## src/app.ts

### src/app.ts · brush panel
- refers-to: src/app.ts :: BRUSHES, ACTIONS, SceneView constructor, brushState
- kind: explainer
- logged: v0.3.0 · 2026-10-11
Brushes: Orbit (no brush), Draw, Clay, Inflate, Pinch, Crease, Flatten, Smooth, Grab, Mask. Radius (pixels), strength, invert (or hold Ctrl), mirror X and radial count. Edit buttons dispatch undo, redo and the mask commands; Ctrl+Z, Ctrl+Shift+Z and Ctrl+Y on the canvas. Alt or Shift held at pointer-down navigates instead of sculpting.

## src/ui/agent-link.ts

### src/ui/agent-link.ts · AgentLink
- refers-to: src/ui/agent-link.ts :: AgentLink.tick, show, answer
- kind: rationale
- logged: v0.3.0 · 2026-10-11
Polls `/api/mcp/window` about once a second, which also tells the service a window is live. When the engine's epoch moved and no stroke of the window's own is in flight, the scene is refreshed (only meshes whose revision changed are fetched). A pending consent request shows a dialog in `#overlay-root` at `--z-modal`, built once at start and toggled with `hidden`; an answered request is remembered by its time so a poll already in flight cannot reopen it.

### src/styles/shell.css · .consent[hidden]
- refers-to: src/styles/shell.css :: .consent
- kind: warning-context
- logged: v0.3.0 · 2026-10-11
`.consent` sets `display: grid`, which beats the browser's own `[hidden] { display: none }`; without `.consent[hidden] { display: none; }` the dialog never hides. Found by the consent check: the dialog stayed on screen after Allow.

### src/app.ts · topology controls and refetch
- refers-to: src/app.ts :: TOPOLOGY, SceneView.refetch, brushState (dyntopo)
- kind: rationale
- logged: v0.4.0 · 2026-10-11
The Topology section runs subdivide, remesh_voxel (with the resolution field), decimate at 50 percent and fill_holes; the Brush section gains Dyntopo and Detail size (a fraction of the radius). During a dyntopo stroke each topology change schedules a full mesh fetch; at most one fetch per object is in flight and one more is queued, so a fast stroke does not pile up requests.

### src/app.ts · multiresolution controls, constant detail
- refers-to: src/app.ts :: MULTIRES, buildShell (statLevel, constant), SceneView.apply, brushState, constantSize, key
- kind: rationale
- logged: v0.4.1 · 2026-10-11
The Multiresolution section reuses the topology button wiring (action plus JSON args) for Divide, Lower, Higher, Delete lower and Delete higher; the Active mesh list gains Level ("2 of 2", or "none"), set in place, and the Dyntopo checkbox is disabled while the object has levels (the engine would ignore it). Constant detail sends `dyntopo_size` as the detail fraction times 5 percent of the object's diagonal, so the slider means the same on any object size. Verified under 4x CPU throttling: two divides, a stroke, Shift+D, D and both deletes with layout shift 0 and no console errors.

### src/app.ts, src/engine/stroke-client.ts · detail mode
- refers-to: src/app.ts :: buildShell (detailMode), brushState (dyntopoScreenPx); src/engine/stroke-client.ts :: StrokeClient.begin
- kind: rationale
- logged: v0.4.1 · 2026-10-11
Detail mode replaces the Constant detail checkbox: Brush sends the fraction of the radius, Constant a world size from the object's diagonal, Screen a pixel size (detail times 0.2 px) that the stroke client turns into world units with the same world-per-pixel it uses for the radius, fixed for the stroke. Rebuild lower joins the Multiresolution buttons. Verified under 4x throttling: a screen-detail stroke took a 1,280-triangle sphere to 9,316, and Rebuild lower then Shift+D on a subdivided sphere showed level 0 of 1 at 1,280 triangles, layout shift 0, no console errors.

### src/app.ts · Object and Layers sections
- refers-to: src/app.ts :: OBJECT_ACTIONS, LAYER_ACTIONS, SceneView.objectAction, layerAction, patchLayers, previous
- kind: rationale
- logged: v0.5.0 · 2026-10-11
Booleans act on the active object and the one active before it (or the only other object), so the order is: click the object to combine with, then the one to keep or cut from. Duplicate offsets the copy by 1.1 times the object's width. Bend, twist and taper take the Deform axis and the Angle field (the taper reads it as a percentage). The Layers section has a Record into menu whose options are patched in place, and a strength slider that sends on change, not on every input, and is not overwritten while it has focus. The Dyntopo checkbox is disabled while the object has levels or layers. Verified under 4x throttling: duplicate, union at resolution 96, bend, add layer, two strokes and the slider to 50 percent, layout shift 0, no console errors. There is no on-canvas transform gizmo yet; transform_object covers it for agents.

### src/app.ts, src/engine/service.ts, src/ui/dom.ts · File section
- refers-to: src/app.ts :: FILE_ACTIONS, SceneView.fileAction, download, uploadChosen, key (Mod+S, Mod+O, Mod+E); src/engine/service.ts :: uploadFile, fetchFile, postJson; src/ui/dom.ts :: saveBlob
- kind: rationale
- logged: v0.6.0 · 2026-10-11
One hidden file input serves Open: a .fsc replaces the scene, any mesh format imports. Save and Export fetch the file and save it through a temporary object URL (in ui/, since engine/ never touches the DOM). Print check writes its verdict into the panel note. The buttons sit in two columns so "Print check" fits on one line. Verified under 4x throttling: STL import, print check, save, Ctrl+E export as 3MF, and opening a .fsc with levels and layers, layout shift 0, no console errors.

### src/viewport/gl-renderer.ts, src/app.ts · paint and shading
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS, SHADINGS, paintBuffer, patch, setShading; src/app.ts :: Paint section, paintArgs, BRUSHES; src/engine/service.ts :: parseUpdate, fetchMesh
- kind: rationale
- logged: v0.7.0 · 2026-10-11
Paint arrives as one five-float buffer bound to two attributes; a mesh first painted mid-stroke gets its buffer created in the patch path, filled with the default for the vertices the update does not cover. Matcap presets stay procedural (key, specular strength and sharpness, rim, tint) so there are no image assets to ship; Lit (PBR) uses roughness and metalness per vertex with GGX, Smith and Schlick terms, three lights and a hemisphere ambient, then Reinhard and gamma. Paint material too adds roughness and metalness to the brush; otherwise only colour is painted. Verified under 4x throttling: a red stroke, a metallic stroke in PBR, the bronze matcap and undo, layout shift 0, no console errors.

### src/app.ts · unwrap, bake and maps
- refers-to: src/app.ts :: Paint section (Unwrap UVs, Bake maps, Download maps, bakeSize), SceneView.bake
- kind: rationale
- logged: v0.7.1 · 2026-10-11
The bake reports its size, source and time in the panel note and points at the two ways out (GLB export, which embeds the maps, and Download maps, a zip of the four files from /api/engine/maps). Verified under 4x throttling: the refusal before unwrapping, unwrap, a 512 bake, the maps zip and a GLB download that validates, layout shift 0, no console errors.

### src/app.ts · modeling controls
- refers-to: src/app.ts :: TOPOLOGY (quad_remesh, quadTarget), OBJECT_ACTIONS (project), ACTIONS (extract_mask, extrude_mask, inset_mask), SceneView.objectAction
- kind: rationale
- logged: v0.8.0 · 2026-10-11
Project from follows the boolean convention: the object selected before the active one is the source. The mask operations sit with the other mask buttons under Edit. Duplicate now copies in place, as ZBrush does, because the remesh-divide-project workflow needs the copy on top of the source (the first browser run, with the old one-width offset, projected almost nothing). Verified under 4x throttling: duplicate, quad remesh to 1,500, two divides, Project from, a mask stroke, Extrude mask and Extract mask, layout shift 0, no console errors.

### src/app.ts, src/ui/presets.ts · Build section and the Tube brush
- refers-to: src/app.ts :: Build section (skeleton, lathe, tubeRadius, buildButtons), BRUSHES (tube), SceneView.build, tubeBegin, tubeMove, tubeEnd, onPlane, stage-overlay; src/ui/presets.ts :: SKELETONS, LATHES; src/styles/shell.css :: .stage-overlay, .add-grid.after-fields; src/viewport/math.ts :: distance3
- kind: rationale
- logged: v0.8.1 · 2026-10-11
Presets live in their own module as data (sphere lists and profiles), so the same shapes are easy to hand to an agent. Build skeleton uses the Voxel resolution field, clamped to the command's 32 to 256. Tube is a pseudo-brush: it hooks the viewport's stroke handler, puts each drag ray onto the plane through the orbit target facing the camera, keeps a point every 8 pixels' worth of world distance, and calls curve_tube on release; a click without a drag says what to do instead. The preview is an SVG polyline in an absolutely positioned overlay inside the stage with pointer events off, so drawing it never moves layout. Verified under 4x throttling: all four skeletons and all four lathe profiles from the panel (each watertight), a tube drawn beside the biped, the click-only message, undo, and a Draw stroke on the skeleton; layout shift 0, no console errors.

### src/host.ts, src/ui/desktop.ts, src/app.ts · embedding, Send to NodeMode, desktop saves
- refers-to: src/host.ts :: HostLink, dataUrl; src/ui/desktop.ts :: inDesktop, saveNative; src/app.ts :: FILE_ACTIONS (nodemode), NODEMODE_KEY, SceneView.sendToNodeMode, SceneView.download, host; src/engine/service.ts :: postBody; src/styles/shell.css :: .field[hidden], .field input[type="url"], .add-grid .btn.wide
- kind: rationale
- logged: v0.9.0 · 2026-10-11
host.ts is formvis's host link with the default plugin id changed: in an iframe it answers the portal's init with ready and hands files over as plugin:<id>:assign. Embedded, Send to NodeMode becomes Send to canvas and hands over the GLB and a 768 pixel transparent render as data URLs; the address row is hidden in the constructor, before the first paint (it needed `.field[hidden]`, as `.field` sets display). Standalone, it posts the address and the active object's name to /api/nodemode/send and shows NodeMode's answer; the address is remembered in localStorage inside try/catch. In the desktop window (where Tauri injects its IPC) Save, Export and Download maps send the fetched bytes to the shell's save_file command as the raw IPC body, with the name percent-encoded in a header; the browser keeps blob downloads. postBody turns a FastAPI detail into the note's message. Verified under 4x throttling: the five standalone cases against a stand-in NodeMode, the embedded handoff from a host page (layout shift 0 in the frame), the remembered address after reload; layout shift 0, and the only console lines are the 502 and 422 responses of the deliberate failure cases.

### src/app.ts, src/viewport/viewport.ts, src/viewport/camera.ts · mask tools, view controls, history
- refers-to: src/app.ts :: BRUSHES (relax, planar, trim, snake_hook, noise, mask_box, mask_lasso, mask_topo), SHAPE_TOOLS, ACTIONS and ACTION_CALLS, OBJECT_ACTIONS (align, distribute), LAYER_ACTIONS (surface_noise), View section (fov, viewButtons), History section (historyList, patchHistory), SceneView.shapeEnd, topoMask, pivot, apply (hidden objects); src/viewport/viewport.ts :: rayAtClient, pivotAt, setFov; src/viewport/camera.ts :: OrbitCamera.pivotAt; src/styles/shell.css :: .history
- kind: rationale
- logged: v0.10.0 · 2026-10-11
Box and lasso masks are window tools on the stroke hook: the outline is drawn in the existing stage overlay from the canvas's pointer events, and on release the points (as fractions of the canvas) go to mask_shape with the camera's view-projection matrix, so the engine masks exactly what was drawn; Ctrl subtracts. The topology mask picks the clicked point (the new pick command) and masks outward by twice the brush radius in world units. Double-click pivots only with Orbit or with Alt held, as a double-click with a sculpting brush would also lay down dabs; pivotAt keeps the eye where it is and re-derives yaw, pitch and distance, so the view does not jump. Hidden objects are dropped from the renderer and refetched when shown. The History list has a fixed height and scrolls, rows are reused, and it sits above the Scene list: below it, the first run measured a layout shift of 0.0009 when the scene lost an object. Verified under 4x throttling: each new brush, both shape masks (491 masked, 353 after a Ctrl box), the topology mask and its refusal off the object, grow, shrink, cavity, peaks, mask colour's refusal without paint, field of view, the pivot, align, hide and show all, a history jump to Start and back, and the Noise layer; layout shift 0, no console errors.

### src/viewport/gl-renderer.ts, camera.ts, src/app.ts · face group display, hidden faces, click tools, trackball, reference
- refers-to: src/viewport/gl-renderer.ts :: GpuMesh.drawn, drawnTris, expanded, groupColor, setShowGroups, expand, fillExpanded, refreshExpanded, dropExpanded; src/engine/service.ts :: fetchMesh (flags 4 and 8), MeshBuffers.groups, hidden; src/viewport/camera.ts :: OrbitCamera.trackball, setTrackball, axes, rotate; src/app.ts :: CLICK_TOOLS, clickTool, View section (showGroups, trackball, reference, turntable), Build section (insert, array), Object section (folder)
- kind: rationale
- logged: v0.11.0 · 2026-10-11
An indexed mesh cannot give each triangle its own colour (WebGL2 has no primitive id), so with Face groups on each mesh with groups gets a de-indexed copy, built lazily, with a colour per corner from the group (pastel hues spaced by the golden ratio, the same formula as get_view's groups shading); a stroke patch refills its positions, normals and mask from the indexed copy, so sculpting shows live in group colours. Hidden triangles are left out of the index buffer at upload. Click tools (Topo mask, Mask group, Hide group with Ctrl to isolate, Insert) pick the point and send one command. Trackball keeps a direction and a free up vector turned about the view's own axes (Rodrigues), so it rolls and passes over the poles; switching back re-derives yaw and pitch, and a snapped view drops the roll. The reference image is an absolutely placed image over the canvas with pointer events off, see-through by its opacity slider; nothing reflows when it appears. Verified under 4x throttling: auto groups on a cube (6) and their display, a stroke in group view, hide group, invert, show faces, mask group, hide masked, group from a box mask, insert a cone, radial and linear arrays and one undo for an array, trackball over the pole, the reference at 60 percent, the turntable download (48 frames), folders; layout shift 0, no console errors.

### src/app.ts, src/ui/hotkeys.ts, src/viewport/gl-renderer.ts, camera.ts, src/engine/stroke-client.ts · alphas, drag stamp, smudge, image matcaps, custom keys
- refers-to: src/ui/hotkeys.ts :: Hotkeys, comboOf, commandActions, WINDOW_ACTIONS, WINDOW_KEYS, KEY_ARGS; src/app.ts :: BRUSHES (smudge, stamp), ALPHAS, Brush section (alpha, alphaAngle, strokeMode, alphaLoad), View section (shadeActive, matcap), Keys section (keyAction, keyCombo, keyButtons), SceneView.stampEnd, applyShading, loadAlpha, loadMatcap, loadCatalogue, showKeys, keyButton, runAction, key, brushState.alpha; src/viewport/gl-renderer.ts :: uImage, uMatcap, blank, setShading(name, id), shadingOf, addMatcap; src/viewport/camera.ts :: screenUp; src/engine/stroke-client.ts :: BrushState.alpha
- kind: rationale
- logged: v0.12.0 · 2026-10-11
Every key the canvas answers now goes through one map of shortcut to action: the defaults are the keys the registry declares (the catalogue's keys field, which nothing read before) plus the window's own views and file actions, and the person's changes are stored as overrides in localStorage (wrapped in try/catch) and laid over them, so Reset brings the registry's keys back and a cleared key stays cleared. A command is bindable when it changes something and needs nothing beyond the active object's id. The drag stamp is a shape tool: the overlay draws a circle through the pointer, and on release one point goes to sculpt_stroke with the drag's length as radius and its direction as the alpha's turn (straight up keeps it upright). Image matcaps are textures looked up by the view-space normal and tinted by paint; a 1 by 1 blank stays bound when none is in use, so the sampler is never incomplete. Shading can be set for the active object only; the choice lives in the window. Verified under 4x throttling: star and roll stripes strokes, a loaded triangle alpha and its drag stamp, paint then smudge (Smudge Stroke in history), an image matcap with a bronze cube beside it, Shift+S bound to Smudge, Ctrl+I from the registry masking 1,538 vertices, a cleared Ctrl+Z doing nothing, the binding kept through a reload, and Reset; layout shift 0, no console errors. Process slip declared: the renderer changes were applied by a Python string replace instead of hand edits.

### src/app.ts, src/engine/stroke-client.ts, src/styles/shell.css · falloff editor, pressure, spray, drag dot, curve strokes
- refers-to: src/app.ts :: FALLOFFS, FALLOFF_POINTS, BRUSHES (dragdot, curve), Brush section (falloff, falloffCurve, pressureGamma, pressureStrength, pressureSize, curveButtons), overlay (curveLine, curveHandles), SceneView.lastBrush, curve, brushArgs, curveScreen, spline, drawCurve, curveEnd, applyCurve, clearCurve, drawFalloff, falloffWeights, stampEnd (now the last brush); src/engine/stroke-client.ts :: BrushState.stroke, falloffCurve, pressure; src/styles/shell.css :: .falloff-editor, .stage-overlay path
- kind: rationale
- logged: v0.13.0 · 2026-10-11
The falloff editor is a fixed-height SVG of five weights dragged up and down; it always shows, drawing the chosen preset exactly, and a drag switches the Falloff field to Drawn curve, so the panel never changes height. A curve stroke is drawn on screen, resampled to a handle about every 40 pixels and picked onto the active object, so it stays on the surface as the view turns (redrawn on every frame through Viewport.onFrame); pressing near a handle moves and re-picks it; Apply curve sends one sculpt_stroke along a Catmull-Rom spline through the handles with the last sculpting brush and every Brush setting (brushArgs, shared with the stamps), and the curve stays for another pass. Drag dot is a dab of the brush's size that follows the pointer and lands on release. Verified under 4x throttling: a drawn ring falloff stroke, a spray stroke, a pressure-size stroke at curve 2, a clay drag dot (one step), an 8-handle curve drawn, a handle dragged, Apply curve with crease (one step) and again after orbiting, Clear curve, and the refusal with no curve; layout shift 0, no console errors. The first run's drag on the falloff editor missed because the editor was below the panel's fold; the test now scrolls it into view.

### src/app.ts, src/engine/service.ts, src/styles/shell.css · paint layer controls
- refers-to: src/app.ts :: Paint section (paintLayer, paintBlend, paintOpacity, paintVisible, paintLayerButtons), SceneView.patchPaintLayers, paintLayerAction; src/engine/service.ts :: ObjectSummary.paint_layers, active_paint_layer; src/styles/shell.css :: .btn:disabled
- kind: rationale
- logged: v0.14.0 · 2026-10-11
The Paint section gained a Paint into select (Base and the layers, listed top first as a stack reads, valued by the engine's bottom-first index), Blend, Opacity and Visible for the chosen layer, and New paint layer, Delete paint layer, Merge down, Flatten paint, Move up and Move down; controls that need a layer are disabled until one exists, with a disabled button style added. The labels say paint because the Layers section already has Add layer and Delete for sculpt layers (the first test run hit exactly that ambiguity). Options are reused in place, so the panel keeps its height. Verified under 4x throttling: fill, a new layer, a paint stroke into it, multiply at 50 percent, hide and show, a second layer listed on top, move down, base selected (layer controls off), merge down and its undo, delete and flatten; layout shift 0, no console errors.

### src/viewport/environment.ts, post.ts, gl-renderer.ts, src/app.ts · HDRI lighting and post-processing
- refers-to: src/viewport/environment.ts :: ENV_PRESETS, presetEnvironment, parseHdr, imageEnvironment, mipChain; src/viewport/post.ts :: PostFx (begin, finish, SSAO_FS, BRIGHT_FS, BLUR_FS, COMPOSITE_FS), PostSettings, NO_POST; src/viewport/gl-renderer.ts :: MESH_FS (envAt, tonemap, uEnvOn, uEnvRot, uEnvMaxLod, uExposure, uLightScale, uTone), BG_VS, BG_FS, setEnvironment, setPost, lighting, Lighting, TONES; src/app.ts :: Lighting section (envSelect, envRotate, exposure, fixedLights, tone, envBackground, envBlur, envLoad, postSsao, postBloom, postDof, postVignette, postGrain), SceneView.chooseEnvironment, applyLighting, loadEnvironment
- kind: rationale
- logged: v0.15.0 · 2026-10-11
Environments are equirectangular float images: four made in code (a photo studio with three soft lights, sunset, overcast, night), Radiance .hdr files (flat and run-length scanlines, any orientation) or ordinary images taken as sRGB. The mip chain is built on the CPU by box filtering and uploaded as RGB16F level by level, because WebGL2 cannot generate mips for half-float textures without a colour-buffer extension; TEXTURE_MAX_LEVEL bounds the chain. Lit shading adds diffuse from the next-to-smallest mip along the world normal and reflections from a mip chosen by roughness along the reflected ray, weighted by Karis's analytic split-sum fit (no lookup texture), with the three fixed lights kept at an adjustable share, then exposure and a choice of Reinhard, ACES filmic or no tone mapping. Choosing an environment switches the view to lit shading, since matcaps ignore it. The background is a fullscreen triangle at the far plane that looks up each pixel's view ray, blurred by mip level; it is drawn with the depth test off, because at the far plane it ties the cleared depth and failed the test in the first run. Post effects draw the scene into a 4x multisampled target, resolve colour and depth separately, then run SSAO at half size from depth alone (16 samples, a 4 by 4 interleaved kernel turn that the composite's 4 by 4 blur cancels; per-pixel noise left the first version mottled), a quarter-size bright pass blurred twice for bloom, and a composite with depth of field focused at the orbit target, the occlusion, bloom, a vignette and grain. With every effect off the renderer draws to the canvas as before. Verified under 4x throttling: studio lighting on a metal sphere and a torus, sunset with the background shown and turned, a loaded .hdr, each effect alone changing the picture (occlusion 0.5, bloom 3.95, depth of field 1.05, vignette 3.59, grain 2.79 per channel on average) and all together, a stroke with effects on, and the environment off again; layout shift 0, no console errors or GL warnings.

### src/ui/gizmo.ts, src/app.ts, src/viewport/gl-renderer.ts, viewport.ts, src/styles · transform gizmo, lattice tool, touch gestures, pen tilt
- refers-to: src/ui/gizmo.ts :: Gizmo (paths, ring, hit, update, matrix), GizmoDrag, GizmoHandle; src/app.ts :: BRUSHES (gizmo, lattice), LATTICE_DIV, SceneView.projector, activeObject, gizmoFrame, latticePoints, handleTool, gizmoEnd, latticeEnd, drawTools, shape.miss; src/viewport/gl-renderer.ts :: MESH_VS uModel, setPreview, previews, IDENTITY; src/viewport/viewport.ts :: StrokeHandler (tilt), tilt, touches, gesture, gestureFrame, pendingStart, beginStroke; src/engine/stroke-client.ts :: begin and move (tilt); src/styles/tokens.css :: --axis-x, --axis-y, --axis-z; src/styles/shell.css :: gizmo and lattice paths
- kind: rationale
- logged: v0.16.0 · 2026-10-11
The Transform tool draws three arrows, three rings and three squares in the axis colours plus a centre square, at a constant size on screen around the bounds centre that transform_object turns and scales about. Where handles cross on screen the nearest wins (the first version took the first ring in order and turned about x when a y-ring point was pressed). A drag previews on the GPU through a per-object model matrix (normals by its inverse transpose) built exactly as the engine applies the change, and the release sends one transform_object; the preview stays until the new geometry is uploaded and upload clears it in the same frame, so the object never jumps back: the preview and the result differed by 0.0 per channel. A press that misses every handle turns the view instead, through the stroke hook's missed signal. The Lattice tool shows the 3 by 3 by 3 cage lattice_deform uses; dragging a point moves it in the plane facing the camera, the cage follows live, and the release sends one lattice_deform. Two fingers pan and pinch-zoom, and a second finger arriving ends nothing because a finger's stroke now waits until it has moved 6 pixels (the first version left a one-dab stroke behind every pinch); a tap still lays one dab. A pen's lean turns the brush alpha. Verified under 4x throttling: move along x, scale along y, turn about y (y size kept), uniform scale, a missed press orbiting with no new step, undo, a lattice drag raising a sphere, a two-finger pinch and pan with no stroke, a one-finger stroke, upright and tilted pen stamps; layout shift 0, no console errors.

### src/viewport/gl-renderer.ts, src/app.ts · movable key light, shadows, shadow catcher, noise editor, primitive fields
- refers-to: src/viewport/gl-renderer.ts :: MESH_VS vWorld, MESH_FS (uKeyDir, uKeyColor, keyShadow, uShadowVP, uShadowMap), renderShadow, drawGround, SHADOW_VS, SHADOW_FS, GROUND_VS, GROUND_FS, GpuMesh.lo/hi, Lighting (keyAzimuth, keyElevation, keyIntensity, keyColor, keyFollowsView, shadows, ground); src/app.ts :: hexToLinear, Lighting section (key light fields, Shadows, Ground shadow), Add section (primSize, primDetail, primHeight, primApply), Layers section (noise editor fields), SceneView.patchPrimitive, applyPrimitive, noiseArgs; src/engine/service.ts :: ObjectSummary.primitive
- kind: rationale
- logged: v0.17.0 · 2026-10-11
The key light is no longer fixed: azimuth, height, strength and colour, either turning with the view (as before, and the default) or fixed in the world, in every shading mode. Shadows come from a 2048 square depth map rendered from the key light with an orthographic camera fitted around every mesh's bounds (taken at upload) and the floor area, sampled with a 3 by 3 filter so edges are soft and shadowed areas keep a quarter of the key light. The ground shadow is a shadow catcher: an invisible floor just under the scene that draws only the shadow falling on it (blended, fading at its edge), so models read as standing on something without adding a mesh. The noise editor drives surface_noise with sizes as percentages of the object's size; the alpha pattern uses the Brush section's alpha. The primitive fields show a new primitive's settings and stay disabled for anything else. Verified under 4x throttling: a cylinder remade at height 0.6 and 24 segments, a moved sphere no longer editable, turning the key light, shadows from a sphere and a torus onto a plane with the light following the view and then fixed in the world at 120 degrees, the ground shadow, studio lighting with shadows, cells and stretched alpha noise layers; layout shift 0, no console errors or GL warnings.

### src/viewport/gl-renderer.ts, src/app.ts · added lights
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS (uExtraCount, uExtraDir, uExtraColor), Lighting.extra, LightSpec; src/app.ts :: Lighting section (lightPick, lightAdd, lightRemove), SceneView.lightSpecs, patchLightList, showLight
- kind: rationale
- logged: v0.17.0 · 2026-10-11
Up to three lights can be added beside the key; the Light choice picks which one the direction, height, strength, colour and follows-the-view fields edit (the fields keep their aria labels from the key-only version). A new light starts opposite the key, dimmer and cool. Added lights cast no shadows; in lit (PBR) shading they light in colour through the same GGX term as the key, and in the matcap modes they add to the fill as brightness only, as the key does there. Verified: adding a light, moving it, returning to the key's settings with Remove disabled, removing it; a strong added light from the right brightened the scene in the matcap mode.

### src/app.ts, src/viewport/gl-renderer.ts · projection painting, reference planes, plugins
- refers-to: src/app.ts :: Paint section (project_view, project_tile, projectOpacity, projectInput), SceneView.projectImage, View section (referencePlace), applyReference, Plugins section (pluginPick, pluginButtons), loadPlugins, runPlugin; src/viewport/gl-renderer.ts :: setReferenceImage, setReferencePlane, drawReference, REFERENCE_VS, REFERENCE_FS
- kind: rationale
- logged: v0.18.0 · 2026-10-11
Project image paints the chosen picture onto the active object from the current camera (as it would sit over the canvas), Tile image tiles it triplanar; any image the browser reads is re-encoded as PNG (at most 2048 on its long side) before it goes to the engine. The reference image can now sit on an image plane in the scene instead of over the view: front, side or top, just behind the scene's bounds and sized to them, drawn with blending and without writing depth, so it reads as a board behind the model from that view and the model passes in front of it when the camera turns. A Plugins section lists the service's plugins and runs the chosen one; its last printed line or its error shows in the note. Verified under 4x throttling: a view projection and a 50 percent tiled checker, the reference over the view and on the front and side planes, clearing it, the pedestal plugin adding an object, and its refusal with nothing selected; layout shift 0, no console errors.

### src/app.ts · silhouette tool, mirror and curve arrays, linked copies
- refers-to: src/app.ts :: BRUSHES (silhouette), SHAPE_TOOLS, shape enabled, silhouetteEnd, silhouettes, Build section (array_mirror, array_curve, shadow_box, clear_outlines, arrayLinked), runBuild; src/engine/service.ts :: ObjectSummary.instance_of
- kind: rationale
- logged: v0.19.0 · 2026-10-12
The Silhouette tool draws an outline over the view, works with nothing selected, and keeps it as the front, side or top outline by whichever axis the camera looks along most; each point is taken onto the plane through the orbit target facing that axis, thinned to at most about 256 points. Build shadow box sends the kept outlines (it asks for a second one until there are two) at the Remesh resolution, and Clear outlines forgets them. Mirror copy reflects the active object across x; Array on curve spaces copies along the waiting Curve stroke's spline, and says so when there is none. The Linked copies box makes any array linked, so strokes and commands on the original reach the copies. Verified under 4x throttling: front and side outlines built a 38,668-vertex shadow box, three linked copies went from revision 1 to 2 after a stroke on the original, a mirror copy, and the curve array's message without a curve; layout shift 0, no console errors.

### src/ui/layout.ts, src/app.ts, src/styles/shell.css · interface customization
- refers-to: src/ui/layout.ts :: PanelLayout (apply, fold, setSide, setSize, attachRail, drawRail, clearRail), load, save, short; src/app.ts :: buildShell (panelLeft, uiSize, clearRail, layout); src/styles/shell.css :: h2.fold, .fold-hidden, .panel-small, .panel-large, #app.panel-left, .rail, .rail-btn, .panel-hint
- kind: rationale
- logged: v0.19.0 · 2026-10-12
Every panel heading folds its section away (click, Enter or Space; aria-expanded follows), the panel can move to the left of the viewport with the tool rail to the right, and the panel can be drawn small, normal or large through CSS zoom inside its fixed column, so the viewport never resizes when the size changes. The tool rail, empty until now, is a toolbar the person builds: the context menu on any panel button (right button or the keyboard's menu key) pins it to the rail or takes it off, a rail button carries two letters with the full name as its accessible name and tooltip, presses the panel button it stands for (so it can never drift from what that button does), and mirrors its pressed and disabled state through a MutationObserver; Clear rail empties it. Fold headings are named "<section> section" because the first run named them like the tool buttons (Paint, Build) and broke exact-name lookups in the p14 regression. The choices are kept in this browser under formsculpt.layout (wrapped, so blocked storage only loses them at reload) and are layout only, so they never reach the engine or projects. A fold is the person's own input, so it is not counted as layout shift. Verified: 18 fold headings, folding File hid its two blocks, Enter unfolded it, the panel moved left of the stage with the rail on the right, large size applied, and all three choices came back after a reload; under 4x throttling, four buttons pinned (Sp, Cl, Sm, Un), the rail Sphere added a sphere, the rail Clay pressed the panel's Clay and the pressed state followed a panel click, unpinning by right-click, the rail kept over a reload and moved right with the panel on the left, Clear rail; layout shift 0, no console errors.

### src/app.ts · VDM stamp, lasso cut and trim, 3D text, extruded outlines, boolean blend
- refers-to: src/app.ts :: BRUSHES (vdm, cut, trim_shape), SHAPE_TOOLS, CLICK_TOOLS, clickTool (vdm), cutEnd, Build section (vdmPick, textInput, extrude_outline, vdm_capture, text), Object section (fuseBlend), boolean action
- kind: rationale
- logged: v0.20.0 · 2026-10-12
VDM stamp is a click tool: the picked point and normal, the brush radius in world units at that depth, the alpha angle as its turn and Ctrl to press it in. Capture VDM names maps Map 1, Map 2 and adds them to Stamp map. Lasso cut and Lasso trim draw like the lasso mask; on release the outline is taken onto the plane through the orbit centre facing the view and cut straight through along the view at the Remesh resolution (in a perspective view the cut is the outline as seen at that depth). Build text makes the Text field's words; Extrude outline turns the front outline drawn with the Silhouette tool into a flat solid. Boolean blend sets the fillet for Union, Subtract and Intersect. Verified under 4x throttling: text built, a horn stamped on a divided sphere (front from 1.0 to 1.419), a lasso cut through a cube (a ray through the middle hits nothing afterwards), a blended union of a sphere and a rod, and the refusals for capturing a non-plane and extruding with no outline; layout shift 0, no console errors.

### src/app.ts · insert brush, group brush, grouping by paint and UV, animation keys
- refers-to: src/app.ts :: BRUSHES (insert_brush, group_brush), SHAPE_TOOLS, strokeTool, ACTION_CALLS (group_by_paint, group_by_uv), ACTIONS, View section (anim_key, anim_record, anim_clear), animKeys, animationAction
- kind: rationale
- logged: v0.21.0 · 2026-10-12
Insert brush and Group brush draw a stroke like the lasso; on release the stroke is sampled every 6 pixels (at most 256 points), each sample picked on the surface, and the whole stroke goes as one insert_along (Insert shape and Insert size, or the previous object) or one group_paint (the brush radius at that depth). Add key stores the camera's turn and height and the active object's layer strengths every 1.5 s, unwinding the turn so the camera goes the short way round; Record animation downloads the render from the service's animation route, and History movie downloads the undo history as a movie turning 90 degrees across it. Verified under 4x throttling: cones strung across a sphere, a group painted across it, six UV groups on a cube, the paint-grouping refusal on an unpainted cube, a two-key animation downloaded as a 36-frame 384 pixel APNG, and the refusal with no keys; layout shift 0, no console errors.

### e2e/smoke.py · the window smoke test
- refers-to: e2e/smoke.py :: main, check, call, objects
- kind: rationale
- logged: v0.22.0 · 2026-10-12
The per-release scratch checks condensed into one in-tree run: in Chromium on SwiftShader under 4x CPU throttling, with a layout-shift observer from the first paint, it checks that the service answers, a sphere is added, a stroke changes the mesh and undo takes it back, a lasso cut goes through (a ray passes), text builds, a section folds, and the history movie downloads as a PNG, then that layout shift is 0 and the console has no errors. It prints one line per check and exits 1 on any failure. It needs a booted window (./formsculpt test e2e), so CI does not run it yet. All ten checks passed on its first run.

### src/app.ts, src/engine/service.ts · plugin fields and the Plugin tool, bevel, the bridge, editable tubes and lathes
- refers-to: src/app.ts :: PluginInfo, Plugins section (pluginParams), drawPluginParams, pluginArgs, loadPlugins, runPlugin (click plugins arm the Plugin tool), clickTool (plugin), BRUSHES (plugin), OBJECT_ACTIONS (bevel, bridge), bridgeOut, bridgeSync, bridgeTimer, tubeRadius and lathe listeners; src/engine/service.ts :: ObjectSummary.editable_build
- kind: rationale
- logged: v0.23.0 · 2026-10-12
The Plugins section draws the chosen plugin's fields and sends their values as args. Run plugin on a click plugin presses the Plugin tool instead and says to click a surface; the click sends point, normal and object id with the fields. Bevel edges rounds both convex and concave edges with the Angle or taper % field as the radius in percent of the object's size (1 to 25, 5 by default). Bridge to app writes the object as OBJ to the bridge folder, shows the path, and syncs every 3 seconds while any bridge is open, refreshing when something comes back. Changing Tube radius or Lathe profile remakes the active tube or lathe while it is still editable. Verified under 4x throttling: rock's Size and Seed fields with a run at size 0.5, the rivets fields and a six-rivet ring from a click, a cube bevelled, a torus saved over a bridged cube's file coming back into the cube, and a tube going from 0.1 to 0.4 deep when the radius field changed; layout shift 0, no console errors.

### src/viewport/gl-renderer.ts, src/app.ts · subsurface and transmission in lit shading
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS (uDepthOn, uShadowRange, uSss, uSssColor, uSssRadius, uTrans, uIor, thickness), ObjectMaterial, setMaterial, materials, shadowRange, render (depth map drawn for subsurface); src/app.ts :: Paint section (subsurface, transmission), refresh (materials to the renderer); src/engine/service.ts :: ObjectSummary.material
- kind: rationale
- logged: v0.24.0 · 2026-10-12
Subsurface wraps the key light past the terminator tinted by the subsurface colour and lets it through parts thinner than the radius when lit from behind. The thickness is real: the key light's orthographic depth map (drawn whenever an object has subsurface, even with shadows off) is linear over three scene radii, so the depth difference times that range is the material between a point and the light. The through-light fades in on surfaces turned away from the light; the first version switched it on at the terminator and left a hard seam. Transmission refracts the environment (or the sky gradient without one) through the surface at the index of refraction, tinted by its colour, with Schlick Fresnel reflection on top; it does not see other objects behind it. The Paint section's Subsurface and Transmission sliders set the active object's material and switch to lit shading. Verified: a back-lit sphere and a thin plate with subsurface 1 tinted and glowing (mean change 6.2, 2.2, 1.2 per channel against off), the same as glass in the first environment preset, set, undone and saved.

### src/ui/spacemouse.ts, src/app.ts · 3D mouse
- refers-to: src/ui/spacemouse.ts :: SpaceMouse (connect, feed, tick), readReport, motionOf, SixAxis, ViewMotion; src/app.ts :: View section (spacemouse), connectSpaceMouse
- kind: rationale
- logged: v0.24.0 · 2026-10-12
3Dconnexion devices over WebHID (vendors 0x256F and the older Logitech 0x046D): report 1 is translation, or all six axes on newer devices (12 bytes), report 2 rotation, each a signed 16-bit value about plus or minus 350. Each frame while the cap is off centre (a dead zone of 12 keeps a resting cap still), twist turns the view, tilt raises or lowers it, push pans and the depth axis zooms, scaled by the frame time. Verified with a stand-in WebHID device in Chromium that emitted real input reports: the 3Dconnexion filters were asked for, a twist and a depth push each changed the view, and a small report inside the dead zone did not; no physical device was available, so it has not been tried on hardware. WebHID exists in Chrome and Edge, not in Firefox, Safari or the Linux desktop shell's WebKitGTK, and the button says so.

### src/app.ts · an open issue: the 0.12.0 window check under software GPU
- refers-to: src/app.ts :: refresh (material redraw only on change); scratch p12ui
- kind: bug
- logged: v0.24.0 · 2026-10-12
The 0.12.0 window check (two alpha strokes on a 163,842-vertex sphere at 4x CPU throttling, then a canvas screenshot) now times out every run, where before it timed out only under load. Measured: at that step the page's main thread is idle (a CPU profile over 6 s was almost all idle, no draw calls in 4 s) yet only one animation frame arrives in 4 s, so the time goes in Chromium's software GPU (SwiftShader here) working through the frames the strokes queued; at 0.23.0 the same screenshot took 29.6 s against a 30 s limit inside the screenshot call, and this release's larger fragment shader tipped it over. It is the software renderer in this sandbox rather than the window, but it is logged open until it is measured on a hardware GPU and the per-frame cost of the mesh shader is reduced. A first fix in this release stopped the scene refresh redrawing when no material changed. The in-tree smoke test's undo check assumed new_scene empties the history; new_scene is an undo step itself, so on a service with earlier work the check failed; it now compares against the step count before the stroke.

### src/app.ts, src/engine/service.ts · smooth preview and the unwrap report
- refers-to: src/app.ts :: Shell.smoothPick, View section (Smooth preview), smoothPreview, setSmoothPreview, refetch and apply (smooth), strokes.onUpdate and onEnd (no patching under the preview), unwrapUvs; src/engine/service.ts :: fetchMesh (smooth)
- kind: rationale
- logged: v0.25.0 · 2026-10-12
The View section's Smooth preview (Off, 1, 2 or 3 levels) refetches every visible object as the engine's smoothed copy and says the sculpted mesh is unchanged. A live stroke's updates name the sculpted mesh's vertices, which are not the drawn ones under the preview, so they are not patched in; the stroke shows when it ends, because the renderer's revision is left behind and the refresh fetches the smoothed result (one fetch; the first version also refetched directly and fetched twice). Unwrap UVs now says how many charts it made and the mean and worst angle distortion. Verified: a cube at 2 levels fetched mesh/2?smooth=2 with engine triangles and revision unchanged, a Draw stroke under the preview refetched once and showed, Off fetched the plain mesh, and a sphere unwrapped into 6 charts at 1.01; layout shift 0, no console errors.

### src/app.ts, src/styles/shell.css · the UV section
- refers-to: src/app.ts :: UV section (uvSeams, uvView, uvImage, uvEmpty, uvButtons), uvIsland, uvShown, drawUv, uvAt, wireUvView, uvRun, unwrapUvs (seams), refresh (drawUv); src/styles/shell.css :: .uv-view; src/engine/service.ts :: ObjectSummary.uvs
- kind: rationale
- logged: v0.26.0 · 2026-10-12
A UV section under Paint: Seams (by facing, or along face groups), the active object's layout as a square picture from get_uv_layout, and Unwrap, Pack, Turn 90, Scale up, Scale down and Redraw. A click on the picture chooses the island under it (drawn brighter, kept by number); a drag of more than 3 pixels moves the island it started on by the drag in UV units. The picture is redrawn when the active object, its revision or the chosen island changes. The square is reserved whether or not there is a layout, so nothing moves; an image and a "No UVs yet" line take turns in it. The first run showed both at once: the hidden attribute lost to the CSS display rules, so .uv-view [hidden] hides them, and the image starts hidden. Verified under the window: groups refused without groups, a cube grouped by angle unwrapped into 6, a sphere's island chosen by a click, scaled from width 0.322 to 0.402, dragged 40 pixels for a 0.162 move against 0.162 expected, packed to 56 percent and undone; layout shift 0, no console errors.

### src/engine/wasm.ts, src/engine/service.ts, src/engine/stroke-client.ts, src/app.ts, e2e/wasm_smoke.mjs · the window on the browser engine
- refers-to: src/engine/wasm.ts :: WasmEngine (load, with, dispatch, mesh, strokeBegin, strokeSample, strokeEnd, save, open, importFile, exportFile, maps, catalogue, version); src/engine/service.ts :: useBrowserEngine, browserEngine, NEEDS_SERVICE, localFile, fetchVersion, dispatch, uploadFile, fetchFile, postJson, postBody, fetchMesh, parseMesh, fetchCatalogue; src/engine/stroke-client.ts :: sendLocal, send, warm; src/app.ts :: chooseEngine, start, boot, poll, loadCatalogue, loadPlugins; e2e/wasm_smoke.mjs
- kind: rationale
- logged: v0.27.0 · 2026-10-12
Before anything asks the engine, the window picks one: the engine service when /api/version answers, otherwise the browser engine at /engine/fsc_engine.wasm (?engine=wasm or ?engine=service forces either). service.ts stays the one place engine calls go: with the browser engine set, dispatch, meshes, uploads (projects open, other files import), the project, export, maps and view downloads run in the page, and routes that only the service has (autosave recovery, NodeMode, the bridge, plugins, turntable and animation movies) answer with a message saying so. Live strokes call the module directly instead of the socket, with the same callbacks. The agent link and the five-second service poll are off with the browser engine, since agents reach the engine through the service; the status reads "browser engine" and its version. Module output is copied out of wasm memory on every call, since the next call replaces it and memory may grow. A trap marks the engine stopped and later calls say to reload, with the panic message when there is one. Verified at ?engine=wasm with the service running: a sphere added, a clay stroke as one step, the smooth preview, a UV unwrap with its picture, undo, a 133,547-byte project saved and a GLB exported, with no request to /api at all; layout shift 0, no console errors.

### src/app.ts, src/engine/service.ts, src/engine/wasm.ts, src/styles/shell.css · Live boolean, and a fixed note box
- refers-to: src/app.ts :: Object section (liveBoolean), live, liveKey, setLive, updateLive, apply (objects replaced by the preview, renderer id 0), objectAction (a boolean button keeps the live pair); src/engine/service.ts :: fetchBooleanPreview; src/engine/wasm.ts :: booleanPreview; src/styles/shell.css :: .panel-note
- kind: rationale
- logged: v0.28.0 · 2026-10-12
Live boolean (Off, Union, Difference, Intersection) in the Object section takes the active object as a and the one chosen before it as b, stops drawing both and draws their exact result instead (renderer id 0), recomputed whenever either object's revision changes, so moving or sculpting either updates it; pressing Union, Subtract or Intersect keeps the result with that operation, and Off draws the two again. If an object goes or the input cannot be cut exactly, it stops and says why. The result follows on each change rather than during a gizmo drag. Measuring it showed a layout shift of 0.0027: the note above Active mesh had only a minimum height, so a note that wrapped to two lines pushed every section below it down 34 pixels (earlier window checks did not catch it because their notes changed right after a click). The note is now a fixed three-line box that scrolls a longer message inside it. Verified with the service and on the browser engine: a sphere minus an offset cube drawn live, switched to union after the cube moved, kept with Subtract leaving one object; layout shift 0, no console errors.

A slip against the hand-edit rule: the import line at the top of src/app.ts (adding fetchBooleanPreview) was changed with sed -i rather than an edit. It changed only that line, read back afterwards.

### src/app.ts, src/engine/service.ts · retopology and edge loop tools, cloth, pose, fibers, path render, Substance
- refers-to: src/app.ts :: BRUSHES (retopo, edge_loop), CLICK_TOOLS, TOPOLOGY (delete_faces, bridge), OBJECT_ACTIONS (cloth, pose, fibers, render, substance), clickTool (retopo, edge_loop), retopoPoints, retopoInto, objectAction, substanceOut; src/engine/service.ts :: localFile (samples, bounces)
- kind: rationale
- logged: v0.29.0 · 2026-10-12
Retopo quad is a click tool: four clicks on the sculpt (or on retopology already over it) make a quad that joins its neighbours; the sculpt stays active and the note counts corners. Edge loop is a click tool that inserts a loop across the clicked edge of a quad mesh. The Topology section gains Delete masked faces and Bridge borders; the Object section gains Drape cloth (the active object falls onto the others), Pose (the unmasked part turns about the view's pivot by the angle field around the deform axis), Grow fibers (in the paint colour), Path render (a 768-pixel, 64-sample path-traced PNG download) and To Substance (the package in ~/.formsculpt/substance, through the service). Verified under the window: two retopology quads sharing an edge (6 vertices), an edge loop adding 96 triangles to a quad-remeshed sphere, a 216 KB path render, a plane draped over the sphere as one step, fibers as a new object, and the Substance button refusing an object without UVs in words; layout shift 0, no console errors.

### src/app.ts · bevel edge, clip and add joint tools, UV point drag, From Substance
- refers-to: src/app.ts :: BRUSHES (bevel_edge, clip, zsphere), CLICK_TOOLS, clickTool (bevel_edge, clip, zsphere), OBJECT_ACTIONS (substance_sync), objectAction, substanceIn, wireUvView (Shift, Alt)
- kind: rationale
- logged: v0.30.0 · 2026-10-12
Bevel edge is a click tool: a click on or beside an edge chamfers its straight run (Ctrl rounds it). Clip is a click tool: a level cut through the clicked point as seen (the plane's normal is the camera's screen up, so everything above the click on screen goes); Ctrl slices into two objects. Add joint is a click tool on a skeleton base mesh: a joint just off the clicked surface, linked to the nearest joint, and the mesh remade. In the UV view, Shift-drag moves the nearest UV point and Shift-Alt-drag moves the points around it with falloff; a plain drag still moves the island. From Substance reads Painter's export from the object's package folder through the service and redraws.

### src/app.ts · Pose joint, Comb fibers and Cut fibers tools
- refers-to: src/app.ts :: BRUSHES (pose_joint, groom_comb, groom_cut), CLICK_TOOLS, clickTool (pose_joint, groom_comb, groom_cut); import cross
- kind: rationale
- logged: v0.31.0 · 2026-10-12
Pose joint is a click tool: the joint nearest the click turns by the Angle field about the Deform axis (Ctrl the other way). Comb fibers and Cut fibers are click tools on a fibers object: a short stroke through the click, as wide as the brush radius on screen, combs toward the screen's right (Ctrl left) or cuts there. Verified under the window: a click on a skeleton arm made a Pose Joint step, a click over a crown of fibers a Groom (comb) step; layout shift 0, no console errors.

### src/viewport/gl-renderer.ts, src/engine/service.ts, src/app.ts · opacity and emissive in the viewport
- refers-to: src/viewport/gl-renderer.ts :: MESH_VS (aFx, location 5), MESH_FS (vFx: screen-door opacity, emissive), PAINT_DEFAULT, PF, paintBuffer (28-byte stride), patch, render (vertexAttrib2f 5); src/engine/service.ts :: PAINT_FLOATS, parseUpdate, fetchMesh; src/app.ts :: Paint section (Opacity, Emissive), paintArgs
- kind: rationale
- logged: v0.26.0 · 2026-10-12
Paint is seven floats in the payloads and the GPU buffer, the new pair at attribute location 5. Opacity draws as a screen-door: interleaved gradient noise on the pixel position decides which fragments of a see-through surface are kept, so it needs no sorting and keeps depth where drawn (what lies behind shows through the gaps); the shadow and depth passes still treat it as solid. Emissive mixes the shaded colour toward the paint colour, unlit. Unpainted meshes and the face-group view set location 5 to solid, no glow. The Paint section's Opacity and Emissive sliders join roughness and metalness under Paint material too, for the brush and Fill object. Verified: a sphere filled at opacity 0.35 showed a torus through it, and at emissive 0.9 glowed whole; live paint strokes, paint layers and the smoke test unchanged; layout shift 0, no console errors.

### src/ui/commands.ts, menu.ts, menus.ts, command-palette.ts, app-dialogs.ts, chrome.ts, command-map.ts, prefs.ts, src/app.ts, src/ui/hotkeys.ts, src/ui/layout.ts · command registry, menu bar, palette, shortcuts dialog
- refers-to: src/ui/commands.ts :: Commands, commands, comboOf, normalizeCombo; src/ui/menus.ts :: menuDefs, tidy; src/ui/chrome.ts :: syncChrome, scheduleChrome; src/ui/command-map.ts :: PANEL_CMDS; src/app.ts :: SceneView.on, registerCommands, registerCatalogue, wireContextMenus, wireChrome; src/ui/layout.ts :: attachRail, togglePin; src/ui/hotkeys.ts :: legacyTarget; src/ui/prefs.ts :: takeLegacyKeys, persistShortcuts
- kind: rationale
- logged: v0.31.0 · 2026-10-16
Every action is now a command with a dotted id in one registry (src/ui/commands.ts), ported from FormVis: the menu bar, the Mod+K palette, the shortcuts dialog, the context menus, the rail pins and the panel buttons all read it, so a command added later (the terminal dock's) shows in all of them through onChange. Key combos are stored Alt, Shift, Mod, key; the engine catalogue's Mod, Shift order is normalised on the way in. Panel buttons keep their place, class and text and gain data-cmd; one delegated click listener on #app runs the command, and the old per-button handlers were kept as the commands' run bodies by changing only their registration (SceneView.on files the closure under the button's command id instead of adding a listener), so no behaviour was copied. A requestAnimationFrame-batched syncChrome writes each data-cmd node's title ("Label (Keys)", or the reason it is off), disabled and aria-pressed only when they differ, replacing the rail's MutationObserver mirroring and the three places that set disabled by hand (paint layer buttons, Apply to primitive, Remove light), whose rules are now the commands' enabled tests. Where a window command and a catalogue entry share an id (file.open, history.undo, topo.subdivide and the like) the window command is registered first and the catalogue only fills its group and description; every other catalogue entry becomes a command that adds the active object's id when its schema takes one. Menus are rebuilt from tidy(), which drops ids not registered and stray separators, each time one opens, so Window shows view.terminal, view.newTerminal, agent.claude and agent.chat as soon as they exist. Shortcuts live in localStorage formsculpt.prefs as {shortcuts: {id: [combos]}}; the old formsculpt.keys form (combo to action) is read once after the catalogue loads, mapped to command ids (legacyTarget), saved and removed. Rail pins were "Section/Label"; attachRail now keys them by command id and rewrites old ones on load. The Keys section's select and key box became one Keyboard shortcuts button. The single window keydown dispatcher runs commands.forEvent and skips while a dialog or menu is open, inside .xterm or .dock, and while typing in a field (Mod combos still run, except Mod+Z, Y, X, C, V and A in a text field). Behaviour changed: keys now work wherever focus is, not only with the canvas focused; buttons that need an object are disabled with "Select an object first" instead of doing nothing; there were no built-in tool letters, so brush keys are the commands tool.brush.<name> and carry over through the migration. Verified on the browser engine: eleven menus, the palette listing twelve rows, the shortcuts dialog, a pin menu on a panel button, the viewport menu, aria-pressed following the chosen brush; no console errors.

A slip against the hand-edit rule: app-dialogs.ts, a file made this turn, had an unused import and a stray export removed with a one-off node replace, and a keydown line removed the same way; both read back afterwards. A stray empty python3 call was also made and did nothing.

### ui/terminal-dock.ts, ui/chat-pane.ts, ui/terminal.ts · the dock
- refers-to: ui/terminal-dock.ts, ui/chat-pane.ts, ui/markdown.ts, ui/terminal.ts, io/api.ts, io/events.ts, styles/dock.css
- kind: rationale
- logged: v0.32.0 · 2026-10-16
Ported from FormSurface's shell (itself FormLit's, same owner, Apache-2.0). The family's fl-dock and fl-chat class names are kept so the shared files stay comparable; dock.css maps their surface, line and danger tokens onto ours inside .fl-dock. The dock is a grid row ("dock") between the stage and the status bar, 0 px until opened, then --dock-open-h (280 px, 140 px to 70 percent, saved in formsculpt.dock_h). Terminals mount once and are shown or hidden, tabs are appended one node at a time, chat is append-only; nothing rebuilds. Keys inside the dock stop propagating except Mod+J, so Ctrl+C reaches the shell rather than the app. The commands are only enabled with a service behind the window (the browser engine has no PTY). Verified under 4x CPU throttling: a typed echo came back, Chat and Claude Code tabs opened, layout shift 0, no console errors.

### Curve tool · corners, rounding and the engine's samples
- refers-to: app.ts :: SceneView.curve, drawCurve, resample, setCorners, tubeFromCurve, tubeArgs, curveEnd
- kind: rationale
- logged: v0.32.0 · 2026-10-16
The waiting curve keeps sharp and round per handle. A click on a handle (moved under 3 px) picks it; Alt-click toggles a corner. Corner round is a share of the mean span (half a span at 100) so the slider means the same at any scale; the engine clamps a fillet to half of either neighbouring span. The drawn line is sample_curve's output, re-asked after each change with one call in flight and one queued; while a handle is dragged the old screen spline shows so the drag stays live. Apply curve and Tube from curve send the same points, so what is built is what was drawn. When the engine lacks sample_curve (an older browser engine) the window falls back to its own spline.

### ui/i18n.ts · 26 languages
- refers-to: ui/i18n.ts, ui/i18n/langs.ts, i18n/*.json, main.ts, ui/chrome.ts
- kind: rationale
- logged: v0.32.0 · 2026-10-16
FormVis's live model with FormLit's {name} templates: JSON tables keyed by the English, loaded with import.meta.glob only when chosen, regional variants falling back to their parent. The page translator runs from a MutationObserver (before paint) and keeps each node's English in a WeakMap, so a switch back is exact; it skips the terminal, chat, object names and history. The saved language (formsculpt.language) loads before the shell is built, so the first paint is already translated. The menus and data-cmd titles re-label through onLanguage. Changing language measured a layout shift of 0.003 as label widths change; that is the text itself, not a rebuild.

### Viewport backdrop · studio gradient and infinite floor grid
- refers-to: viewport/gl-renderer.ts :: GRADIENT_FS, FLOOR_FS, Backdrop, drawGradient, drawFloor; viewport/viewport.ts; app.ts :: SceneView.wireBackdrop; styles/tokens.css --viewport-*
- kind: rationale
- logged: v0.33.0 · 2026-10-16
Replaces the flat clear colour, the 41-line GL_LINES grid that ran aliased to the horizon, and the CSS dot pattern behind the canvas. Modelled on the two references: Nomad's Background (Gradient with a midpoint factor, or a flat Color) and ZBrush's document gradient with a floor grid toggled from the canvas. The gradient is a full-screen pass with a soft vignette and a one-step noise dither so an 8-bit ramp never bands. The floor is one full-screen pass that intersects each pixel's view ray with y = 0 and draws anti-aliased lines from screen-space derivatives; the cell size steps by tens with the camera distance and the two scales cross-fade, so the grid never pops while zooming. It fades with distance and at grazing angles, so a front or side view shows a clean horizon and the ortho top view a crisp blueprint. Depth writes are off, so meshes always cover it. The theme's tokens seed the colours; the View panel's Background controls and Shift+P (Floor Grid) override them and persist in formsculpt.backdrop. The stage's CSS gradient matches the GL one, so the frame before the first draw shows no seam.

### Selection Sets and channel clipboard in the window
- refers-to: app.ts :: registerCommands (selection.*, channel.*), SceneView.selectionSet; ui/menus.ts MASK and EDIT
- kind: rationale
- logged: v0.33.0 · 2026-10-16
Mask > Selection Sets saves, restores and deletes by name through the PromptDialog: saving offers the next free "Set n", restoring and deleting offer the newest set and refuse a name the object does not have. Edit > Channels copies, pastes and clears the mask, groups or paint through the engine's one-channel clipboard, so they go from one object to another with matching topology. The labels sit in a [id, label, ...] table so setup/i18n.py extracts them.

### Curves round two in the window · per-point shape, snapping, chain drag; the Selection Sets list
- refers-to: app.ts :: curvePoints, tubeArgs, snapHandle, chainDrag, setPointShape, curveEnd, patchSets
- kind: rationale
- logged: v0.34.0 · 2026-10-16
Each handle carries a radius factor and a twist; curvePoints sends radius as Tube radius times the factor, so changing Tube radius rescales every handle together. Radius along path maps straight onto curve_tube's radius_mode (uniform, start_end with End radius % of Tube radius, per_point); setting a handle's Point radius % or Point twist switches the mode to Per point so the change shows. Picked handle points pass through snapHandle: lifted along the surface normal by Surface offset, then rounded per axis to Grid snap's step when it is above 0. Drag as chain sends the handles to curve_ik with the first handle pinned (or nothing pinned when the first is dragged), so the spacing holds and the rest follow; chained handles leave the surface, which suits tubes more than surface strokes. The Selection Sets list reuses its option elements and is refreshed after every scene refresh with one selection_set_list call; Restore and Delete use the chosen set.

### Making curves: clicked points, the last stroke, borders
- refers-to: app.ts :: curveEnd (the click branch), lastStroke, editLastStroke, curveFromBorder, adoptCurve; ui/menus.ts SCULPT
- kind: rationale
- logged: v0.35.0 · 2026-10-16
With the Curve tool, a press that moves under 8 px adds a handle where it lands (through snapHandle) instead of only explaining itself, so a curve can be built point by point; a curve of one handle waits undrawn until the second. Every brush stroke keeps its rays (up to 4000) in lastStroke; Edit last stroke as curve runs the engine's undo, re-picks up to 24 evenly chosen rays on the restored surface, and waits on them as a curve with the stroke's own brush as the one Apply curve uses. That is the re-edit of 11.3 without its live part: the stroke is not re-applied while handles move, only on Apply curve. Curve from mask edge and Curve from group border call curve_from_border (16 points, Surface offset as its offset; the group number asked through the prompt dialog) and set Closed path from the reply. Hint and note strings that already had translations were kept and new sentences added beside them, so no table carries a stale key.

### Tube profile editor, saved profiles, intensity along a curve
- refers-to: app.ts :: profilePts, drawProfile, wireProfile, profileAction, savedProfiles, listProfiles, tubeArgs, applyCurve; styles/shell.css .profile-editor; ui/command-map.ts curve.profile_save, curve.profile_delete
- kind: rationale
- logged: v0.36.0 · 2026-10-16
The editor is a fixed 160 px square SVG (viewBox 200, 76 units per radius, so a point can sit up to 1.2 radii out) that is always in the panel, so choosing a profile never moves anything below it. It shows the outline as straight segments with square corner marks and round smooth marks; the engine does the real rounding of smooth points when it builds the tube, so the editor is a control cage, not a preview of the curve. A press near a point drags it, Alt toggles corner or smooth, Shift removes it (never below three), and a press anywhere else inserts a smooth point after the nearest edge and drags it. Any change sets Tube profile to Drawn below (or keeps the saved profile chosen) and, on release, re-sends the profile to an unchanged tube through edit_build. Saved profiles live in this browser under formsculpt.profiles and appear in Tube profile as saved:Name after the presets; choosing one loads its points into the editor. Intensity along curve turns Apply curve's points into [x, y, z, pressure] with fade in, fade out, both, or an 8-cycle pulse (0.1 to 1), and forces pressure_strength on for that stroke so the shape counts even with Pressure strength off.

### The falloff on the curve model; the repeater's ramp and jitter
- refers-to: app.ts :: falloffAt, falloffSent, falloffSharp, drawFalloff, brushState, buildAction (array_*)
- kind: rationale
- logged: v0.37.0 · 2026-10-16
The falloff editor's five points are corners by default, which is exactly the straight-line curve sent before, and then only the five weights are sent, so existing strokes are unchanged. Alt-click makes a point smooth (round mark): the window evaluates Hermite spans, with a corner's tangents along its span and a smooth point's along its neighbours (the curve model's sharp and smooth, in one dimension), clamps to 0..1, and sends 33 samples, which the engine's falloff_curve accepts (2 to 64 weights) and interpolates linearly. Last copy scale, Array jitter % and Jitter seed map onto array_object's scale ramp and jitter for line, radial and curve arrays (never mirror, which refuses them); one jitter share sets turn up to 45 degrees, scale up to half and offset up to a quarter of the object's largest side, so one slider reads as how messy the repeat is.

### Slice curve and Trim curve
- refers-to: app.ts :: curveSideEnd, shapeEnd, BRUSHES (slice_curve, trim_curve), SHAPE_TOOLS; ui/menus.ts MASK and TOPOLOGY
- kind: rationale
- logged: v0.38.0 · 2026-10-16
ZBrush's Slice Curve and Trim Curve, from an open stroke. The stroke (thinned to 3 px steps) becomes the edge of a half-plane on screen: its ends are carried on along their last direction and the outline closes on the stroke's left, or its right with Ctrl. The carry-on distance is only as far as the object's projected box from either end plus 24 px, not a fixed multiple of the view: cut_shape builds its result over the outline's extent, and a first version that reached four view diagonals out returned a 116-triangle lump from a 20480-triangle sphere (3244 after the change, the true cap). Slice sends the outline to group_from_outline with the camera's view-projection, as the lasso mask does, and turns on the face-group view; Trim sends it to cut_shape keeping the outside, as the lasso cut does.

### Live stroke re-edit; Snake from mask and Bridge two groups
- refers-to: app.ts :: editLastStroke, reapplyLive, historyDone, liveCurve, liveDone, curveEnd (handle move), curveBridge; ui/menus.ts SCULPT
- kind: rationale
- logged: v0.39.0 · 2026-10-16
With Live re-edit on (the default), Edit last stroke as curve undoes the stroke, applies the curve at once (so nothing visibly changes) and remembers that curve and the history position after it. Each handle move then undoes that application and applies again, so the stroke follows its handles and the history does not grow (measured: 9 steps after the stroke, 9 after the conversion, 9 after a move). Before undoing, the history position is compared with the one remembered; if anything else happened in between, the live link ends with a note instead of undoing someone else's step. Off, it behaves as in 0.35.0. Snake from mask and Bridge two groups call curve_bridge (Snake: the mask border scaled to Snake end size % at the far end; Bridge: two group numbers through the prompt dialog), along the waiting curve's handles when there is one, lifted by Surface offset.

### UV section: Relax, Even density, Density
- refers-to: app.ts :: uvMeasure, the UV buttons; ui/command-map.ts uv.relax_view, uv.equalize_view, uv.density_view; ui/menus.ts PAINT
- kind: rationale
- logged: v0.40.0 · 2026-10-16
Three buttons over the engine's new UV commands. Relax runs uv_relax conformally for 60 passes with island borders held, and reports the stretch before and after. Even density runs uv_equalize (which repacks) and reports the spread before and after. Density reads uv_density at the Bake size, so the number matches the maps that will be baked. Notes are {name} templates through t(), filled after translation. Both changing actions refresh the scene and redraw the layout picture in place.

### UV section: Sew to neighbour
- refers-to: app.ts :: uvSew, the UV buttons; ui/command-map.ts uv.sew_view; ui/menus.ts PAINT
- kind: rationale
- logged: v0.41.0 · 2026-10-16
The window has no way yet to name a second island or a vertex path, so cut and straighten stay agent and palette commands for now, and sewing takes the chosen island and tries uv_sew against each other island in turn (the chosen one moves), stopping at the first that shares mesh edges; any refusal other than no_shared_edges is shown and stops the search. Island numbers come from uv_density's list, which uses the same island numbering. The choice is cleared after a sew because the numbering changes.

### UV view: pins and vertex paths
- refers-to: app.ts :: uvMark, drawUvMarks, uvPathAction, uvPins, uvPath, uvMarksFor, drawUv, wireUvView; styles/shell.css .uv-marks
- kind: rationale
- logged: v0.42.0 · 2026-10-16
Alt-click in the UV view pins the nearest UV point (uv_pick, radius 0.03; a second Alt-click unpins), and Relax sends the pins as uv_relax's pinned list. Ctrl-click starts a path at the nearest point and each further Ctrl-click in the same island extends it by uv_path's shortest edge path, so a few clicks give a long chain; a click in another island starts a new path. Cut along path and Straighten path send the chain to uv_cut and uv_straighten (clicking the first point again closes a loop for a cut). The marks are an SVG over the picture in UV space (0 to 100, v up) with pointer events off, drawn through the clicked points and pins only, not every vertex of the path. Pins and the path name vertices of the layout as it stood, so they are dropped whenever the active object or its revision changes.

### UV checker in the viewport; Automatic charts
- refers-to: viewport/gl-renderer.ts :: setChecker, dropChecker, expand (given colours), refreshExpanded, uChecker in the mesh shader; app.ts :: syncChecker, checkerFor, refresh; UV seams choices
- kind: rationale
- logged: v0.43.0 · 2026-10-16
UVs are per triangle corner and the viewport draws indexed vertices, so the checker reuses the per-corner copy the face-group view already builds (expand), with the corner's UV in the colour attribute instead of a group colour; the fragment shader turns it into a 16 by 16 checker and paints anything outside 0..1 red. The copy follows sculpting through refreshExpanded like the group copy, is dropped with the mesh on any re-upload, and the window refetches get_uvs only when the active object or its revision changes (checkerFor). It draws for the active object only and wins over the group colours while on. UV seams gains Automatic charts (uv_unwrap seams charts at its default 45 degrees).

### UDIM tiles in the UV section and the checker
- refers-to: app.ts :: uvTileNumber, uvTileOffset, uvAt, drawUv, drawUvMarks, wireUvView, uvTiles; ui/command-map.ts :: uv to_tile, tiles_group, tiles_island, tiles; viewport/gl-renderer.ts :: the uChecker branch
- kind: rationale
- logged: v0.44.0 · 2026-10-16
The UV view shows one tile at a time (the UV tile field, 1001 to 1100) through get_uv_layout's tile, so the picture and its square stay the same size and nothing below moves. uvAt returns real UV space (the tile's corner added), so island drags, point drags, pins and paths all work unchanged in any tile; only the island pick, which asks get_uv_layout, sends the point inside the tile, and the marks overlay subtracts the corner. Tiles by group and Tiles by island run uv_pack_udim starting at the shown tile, Island to tile moves the chosen island into it, and List tiles reports each tile's island count. The checker tints every tile past 1001 with its own hue so tiles can be told apart on the model, and red now means outside the UDIM range (u below 0 or from 10, v below 0) instead of outside the unit square.

### All tiles overview; UDIM bake from the Paint section
- refers-to: app.ts :: uvOverview, drawTileGrid, drawUv, drawUvMarks, wireUvView (overview click), bake; styles/shell.css :: .uv-tile-grid
- kind: rationale
- logged: v0.45.0 · 2026-10-16
All tiles asks get_uv_layout for its overview (the smallest square of tiles holding every occupied one) and draws the tile borders as one dashed path in the marks overlay, rewritten in place, so the picture keeps its square. In the overview a click opens the tile under it (sets UV tile and turns All tiles off) and nothing is dragged, pinned or picked, and pins and the path are hidden because their positions belong to one tile. Bake maps asks uv_tiles first and bakes with udim whenever islands sit anywhere but tile 1001 alone, so a tiled object always gets one map set per tile and GLB export one material per tile, with no extra control.

### Repeater stack and Scatter on surface in Build
- refers-to: app.ts :: repeatSteps, repeater, build (repeat_add, repeat_clear, repeat_apply, scatter), the Repeater step, Repeater result and Scatter count fields, repeatList; ui/command-map.ts :: build repeat_add, repeat_clear, repeat_apply, scatter
- kind: rationale
- logged: v0.46.0 · 2026-10-16
Add repeater step reads the existing Array copies, Array jitter % and Jitter seed fields rather than new ones, so a step is set up exactly like a plain array; the stack lives in the window until Apply repeater sends it to repeat_object, innermost first, and Repeater result picks merge, separate or linked. A line step's gap grows with each earlier line step so a second line step lays rows out rather than stacking on the first. The stack is shown in one hint line that is always present and rewritten in place only when its text changes. Scatter on surface follows the Live boolean convention: the object chosen before is scattered over the active one; spacing is 0.9 of the source's size, the offset a quarter of it so copies sit on the surface rather than half sunk, and the jitter share widens the scale range.

### Elastic, Polish, Layer, Nudge and Layer reset in the brush rail
- refers-to: app.ts :: BRUSHES, brushState (layerHeight), brushArgs (height), strokes.onEnd; engine/stroke-client.ts :: BrushState.layerHeight, StrokeResult.no_active_layer, begin; ui/menus.ts :: SCULPT
- kind: rationale
- logged: v0.47.0 · 2026-10-16
The five join BRUSHES, so they get buttons, tool.brush commands, palette entries and the Sculpt menu the same way the others do. The engine's stamp brush is left out of the rail: the window already has Drag stamp, which turns and scales the alpha with the drag and so does more than the engine's one-dab stamp; agents can still call stamp. Layer height % is a share of the brush radius, turned into world units where the radius is (stroke-client for live strokes, brushArgs for sent ones), so the cap follows the brush size as the view zooms; it is only sent with the Layer brush. A Layer reset stroke with no active sculpt layer says so on the status line instead of silently doing nothing.

### Stroke options in the brush fields
- refers-to: app.ts :: strokeOptions, worldRadius, strokeSeed, perBrush, brushState (options, worldRadius), brushArgs, the brush button handler, holdRadius; engine/stroke-client.ts :: BrushState.options, BrushState.worldRadius, begin
- kind: rationale
- logged: v0.48.0 · 2026-10-16
Spacing %, Even deposit, Brush offset %, Stroke jitter % and Snap radius become sculpt_stroke arguments in one place (strokeOptions), left out at their defaults so a plain stroke sends exactly what it did before; both the live path (stroke-client) and sent strokes (brushArgs) spread the same object. One jitter share drives position (up to one radius) and half as much radius and strength variation, so a single slider does what most people want; the seed advances after every stroke so jittered strokes differ yet each is reproducible from its seed. Constant 3D radius takes the world radius from the Radius slider at the zoom when it is turned on or the slider moves, and the stroke uses it instead of pixels times world per pixel, so zooming no longer resizes the brush in the scene. Shared radius on (the default) keeps today's single radius; off, each brush keeps the radius and strength it was last used with, saved on switching away and restored on switching back through the sliders' own input events so their readouts follow.

### Stroke filters in the brush fields
- refers-to: app.ts :: strokeOptions (front_facing, connected_only, protect_group, keep_sharp, accumulate, area_sample, depth), the Front faces only, Connected only, Same group only, Keep sharp edges, Accumulate, Area sample % and Depth mask fields
- kind: rationale
- logged: v0.49.0 · 2026-10-16
The filters join strokeOptions, so live and sent strokes carry them alike and each is left out at its default (Accumulate is sent only when turned off). Front faces only sends the switch alone: the engine takes the view from each live sample's ray, and a sent stroke falls back to the first point's vertex normal, which is right for strokes drawn on what the camera sees. Same group only maps to protect_group (the group under the stroke's start); protect_groups, a fixed list of groups to keep, is left to agents and the palette for now.

### Alpha options, tool presets and the brush ring
- refers-to: app.ts :: strokeOptions (alpha_stretch, alpha_rotation, alpha_tile, alpha_mid, alpha_invert), PRESET_FIELDS, savedPresets, listPresets, wirePresets, PRESETS_KEY, the brush ring (brushRing, ring); ui/command-map.ts :: preset; styles/shell.css :: circle.brush-ring
- kind: rationale
- logged: v0.50.0 · 2026-10-16
The alpha options are sent only while an alpha is chosen and only away from their defaults, through the same strokeOptions as everything else. A tool preset is the brush plus the values of the brush fields named in PRESET_FIELDS, kept in the browser like saved tube profiles (formsculpt.toolPresets, every read and write guarded); choosing one writes each control and fires its own input and change events so readouts and dependent state (Constant 3D radius, per-brush memory) follow, then clicks the preset's brush. Constant 3D radius and Shared radius are left out of presets on purpose: they are ways of working, not part of a tool. The brush ring is one circle in the stage overlay, shown for sculpting brushes only and moved by setting cx, cy and r through setAttr (which skips unchanged values), so hovering never adds, removes or rebuilds anything; with Constant 3D radius it is the held world radius over the current world per pixel, so it grows and shrinks with zoom as the brush really does.

### Selection shape and action for the mask tools; Extract as
- refers-to: app.ts :: the Selection shape, Selection action, Flip selection, Path width and Extract as fields, the mask shape end (shape kind, points, routing), the extract_mask action
- kind: rationale
- logged: v0.51.0 · 2026-10-16
The Box and Lasso mask tools keep how they are drawn and gain what they do: Selection action sends the same outline to mask_shape, hide_shape (Hide and Show), group_from_outline or split_shape (closed, so both pieces stay watertight), so every action shares one projection and one inside test in the engine. Selection shape reads the lasso's freehand line as drawn, as about a dozen control points of a smooth curve, as a band Path width pixels across, or by its two ends as a line keeping one side; the picture size is sent so the band's pixels mean screen pixels. Flip selection inverts any of them. Extract mask sends Extract as only when it is not Shell, so the default extraction is the same call as before.

### Sculpt layer channels and the full blend list
- refers-to: app.ts :: LAYER_ACTIONS (layer_offset, layer_bake, layer_extract), layerAction, the Layer shape %, Layer paint %, Layer mask %, Layer offset %, Masked only and Layer extract fields, their change listeners, the layer patch (factors), the Paint layer blend choices; engine/service.ts :: ObjectSummary.layers; ui/command-map.ts :: layer
- kind: rationale
- logged: v0.52.0 · 2026-10-16
The three factor sliders sit under Strength and follow the active layer the same way it does: enabled with a layer, written only when the value differs and never while the slider has focus, and sent through layer_set on change, so dragging never fights the refresh. Offset layer raises by a share of the object's size so the field reads the same on any model. Bake layer and Extract layer pass the layer as layer (the new commands' name) while the older buttons keep index. The paint layer Blend list now offers all 23 modes; per-channel overrides (channel_blend) stay with agents and the palette.

### Painted textures in the viewport; Paint into texture; Eyedropper; Material preset
- refers-to: viewport/gl-renderer.ts :: GpuMesh.paintTexture, setPaintTexture, uPaintTex, the uChecker 2 branch; app.ts :: syncChecker (textured), syncTexture, textureShown, eyedrop, MATERIALS, the Paint into texture and Material preset fields, Make texture and Drop texture, strokeOptions (target), refresh; engine/service.ts :: texture_size; ui/command-map.ts :: paint texture_create, texture_clear
- kind: rationale
- logged: v0.53.0 · 2026-10-16
A painted texture is drawn through the per-corner UV copy the UV checker already builds, with uChecker 2 sampling the texture on unit 3 at the corner's UV instead of drawing squares, so no new vertex layout was needed; the texture wins over the checker while it exists. Texel row 0 is v = 0 in the engine and the PNG keeps that order, and an Image uploads its first row at t = 0, so the shader samples at the UV as it is (a flipped v drew the charts in the wrong places). The window asks get_texture (at most 1024 px) on every refresh while the active object has one and re-uploads only when the texture's revision moved, into the same GL texture. Paint into texture adds target texture to Paint brush strokes and to Fill object; Make texture bakes the vertex paint at the Bake size. The Eyedropper is a click tool that writes pick_paint's colour, roughness and metalness into the Paint fields through their own events; Material preset writes all three and turns on Paint material too, since a material is meaningless as a colour alone.

### Spotlight over the viewport
- refers-to: ui/spotlight.ts :: SpotlightDial (sync, place, startDrag, pointerMove, pointerUp, set, brushDown, queueDab, drain, apply); app.ts :: the Spotlight, Spotlight brush, Spotlight depth %, Spotlight opacity and Flip Spotlight fields, the four Spotlight buttons, loadSpotlight, the SpotlightDial host, refresh (spotlight.sync); styles/shell.css :: .spotlight and its children; ui/command-map.ts :: paint spotlight_*
- kind: rationale
- logged: v0.54.0 · 2026-10-16
The engine owns the Spotlight's images and placement; the window draws what spotlight_list reports and fetches pixels (spotlight_image) once per new image id, so images an agent loads appear too. Each image is one absolutely placed img made after decode() and only its width, height, transform and opacity are written afterwards, and the dial (a dashed ring, a turn knob at the top and a size knob at the corner) is one SVG whose attributes move, so nothing is rebuilt and nothing reflows (CLS 0 under 4x CPU and network throttling). A drag moves the image locally and sends spotlight_set once on release. The images show at a capped opacity so the model stays visible under them. The Spotlight brush listens on the stage in the capture phase and takes only an unmodified primary press, so orbit, pan and Alt keep working; each pointer position becomes a pending dab and only the newest pending one is sent when the previous reply arrives, so a slow engine never queues a backlog. Tile stays agent and palette only.

### Texture roughness, metalness and opacity in shading
- refers-to: viewport/gl-renderer.ts :: GpuMesh.paintMr, setPaintTexture (mr on unit 4), uPaintMr, uPaintMrOn, the opacity gate and the lit branch; app.ts :: syncTexture
- kind: rationale
- logged: v0.55.0 · 2026-10-16
Until 0.55.0 the textured draw took colour from the texture but roughness and metalness from the per-corner copy of the vertex paint, so a material filled into the texture alone did not show in lit shading (a roughness fill into the texture changed nothing on screen). The window now fetches get_texture's roughness_metal channel whenever it refetches the colour (only when the texture's revision moved) and uploads it to a second GL texture on unit 4; the lit branch reads roughness from green and metalness from blue at the corner's UV. The colour texture's alpha is the painted opacity, so the screen-door gate reads it instead of the copy's constant 1. Emissive from the texture is still not drawn (it would need a third map).

### ZModeler tool and hover highlight
- refers-to: app.ts :: BRUSHES and CLICK_TOOLS (zmodeler), the ZModeler action and Loop position % fields, zmodel, zmodelHit, zmodelHoverAt, drawZmodelHover, the canvas pointermove and pointerleave listeners; styles/shell.css :: path.zmodel-hover
- kind: rationale
- logged: v0.56.0 · 2026-10-16
ZModeler is a click tool: the panel's ZModeler action (edge insert, extrude, close; face inset, extrude, delete) picks the command and a click sends the picked point. The hover asks poly_pick with the pointer's ray, one request at a time for the newest position (as the Spotlight brush does), and writes one SVG path that exists from the start: the edge for edge actions (dashed when it is an open border, which is what extrude and close need) or the face's outline for face actions; only d, its class and visibility change. It hides for every other tool and when the pointer leaves. Point slide is agent and palette only, since it needs a drag target.

### ZModeler creases and the point hover
- refers-to: app.ts :: the ZModeler action list (crease and uncrease for edges and points), the Auto-crease field, zmodel (target point, crease), zmodelHit (vertex_point, creased), drawZmodelHover (the point ring, the creased class); styles/shell.css :: path.zmodel-hover.creased
- kind: rationale
- logged: v0.57.0 · 2026-10-16
Point actions aim at a corner, so the hover becomes a 6 px ring around poly_pick's vertex_point, drawn with two arcs in the same path element; edges already creased draw thicker in the text colour so creasing twice is visible before the click. Auto-crease rides only on the actions the engine takes it for (a new loop, a face inset or extrude). Creases themselves are not drawn in the viewport yet; they show in their effect after subdivision.

### Creases drawn, loop align and slide, point slide by drag
- refers-to: app.ts :: the Align edge loop, Slide edge loop and Slide point actions, the Slide amount % field, zslide, zslidePoint, zslideEnd, the strokes begin, move and end hooks, drawZmodel, fetchCreases, zmodelCreaseSegs and zmodelCreaseKey, the brush change and onFrame calls; styles/shell.css :: path.zmodel-creases
- kind: rationale
- logged: v0.58.0 · 2026-10-16
While ZModeler is the tool, creases are one dashed SVG path reprojected every frame from segments that get_creases returned; the list (with visibility from the camera's eye) is refetched 150 ms after the object's revision or the camera last changed, so hidden creases drop out once the view settles rather than per frame. A tool change draws no frame, so the brush handler calls drawZmodel itself; without that the creases stayed on screen after leaving the tool. Slide point is a drag: the press runs the click tool's pick (which records the corner instead of acting), moves keep the latest ray, and release sends zmodel_point slide with `to` where that ray meets the plane through the corner facing the camera; the engine then keeps the corner in its tangent plane. Slide edge loop sends Slide amount % as amount.

### Retopo patch tool and the retopology wire
- refers-to: app.ts :: BRUSHES and CLICK_TOOLS (retopo_patch), the Retopo patch, Patch size %, Patch columns and Patch rows fields and their per-kind defaults, the retopo_patch click branch, drawRetopoWire, fetchRetopoWire, the brush change and onFrame calls; styles/shell.css :: path.retopo-wire
- kind: rationale
- logged: v0.59.0 · 2026-10-16
Retopo patch is a click tool beside Retopo quad and shares its object (retopoInto), so patches and hand-placed quads join into one retopology object; each click sends the clicked point, the screen's up (the patch stands upright on screen), Patch size % of the sculpt's bounding diagonal and the two counts, which switch to 12 around by 3 rings for loops and the disc and 4 by 4 for grids and strips when the kind changes. The retopology object lies on the sculpt and could not be seen, for either tool; while either is on, its wire is drawn over the sculpt as one path from get_wire, hidden edges left out, refetched 150 ms after either object or the camera settles and reprojected every frame, as the crease path is.

### Decimate keeps paint, groups and UVs
- refers-to: app.ts :: the Keep paint, Keep groups and Keep UVs fields (decimatePaint, decimateGroups, decimateUvs), the topology button handler (decimate)
- kind: rationale
- logged: v0.60.0 · 2026-10-17
The engine's decimate options default off so agents' existing calls behave as before; the window turns all three on by default, since a person pressing Decimate 50% expects the paint, groups and texture they made to still be there. Unchecking Keep UVs is the way to reach the exact target when seams would hold too many vertices.

### Dyntopo mode, method and Protect masked
- refers-to: app.ts :: the Dyntopo mode, Dyntopo method and Protect masked fields (dyntopoMode, dyntopoMethod, dyntopoProtect), strokeOptions
- kind: rationale
- logged: v0.61.0 · 2026-10-17
The three ride in strokeOptions, the bag every live stroke and replayed stroke already carries, and only while Dyntopo is on and only when they differ from the engine's defaults (balanced, both, off), so a stroke made with the defaults sends exactly what it sent before.

### Field remesh in the Topology section
- refers-to: app.ts :: TOPOLOGY (field_remesh), fieldHardAngle, fieldDensity, the topoButtons handler; ui/command-map.ts; ui/menus.ts
- kind: rationale
- logged: v0.62.0 · 2026-10-17
Field remesh shares Target quads with Quad remesh rather than adding a second count, clamped to the field's own range (100 to 200000, against 400000 for the voxel one, since the field works on an upsampled copy). Its two own fields sit with the other topology options: Hard angle (40 like the engine) and Density from paint (off). The registry entry reaches the Topology menu and the palette through the command map like every other button.

### Curve as guide
- refers-to: app.ts :: remeshGuide, the topoButtons handler (guides from curvePoints)
- kind: rationale
- logged: v0.63.0 · 2026-10-17
The guide is the curve already waiting on the surface from the Curve stroke tool, sent as its handles (with corners and rounds) so the engine smooths it the same way a stroke along it would; no second curve editor was added. It steers both Quad remesh and Field remesh, which until now had a guides argument no window control could reach. With the box on and no curve, the button notes what is missing and runs nothing, rather than quietly remeshing unguided.

### ZModeler inset, split and stitch
- refers-to: app.ts :: zmodelAction options (edge.inset, edge.inset_border, point.split, point.stitch), zmodel (amount per action, the stitch's two clicks), zstitch, zmodelAmount (now Amount %)
- kind: rationale
- logged: v0.64.0 · 2026-10-17
Border only is its own action (edge.inset_border) mapped to inset with keep border_only, so it needs no extra control. The one slider that was Slide amount % now sets the slide's distance, the inset's spacing (capped at 45) and the split's radius, so it is renamed Amount % (the old string is replaced in every table, not left behind). Stitch takes two clicks on the same object: the first is kept with a note, the second runs the weld; changing the action forgets a pending first click. The weld uses the engine's default alignment (at the second point).

### Head and sphere templates in Retopo patch; wire drawn on arrival
- refers-to: app.ts :: patchKind (head, sphere), its change listener (defaults per kind), the retopo_patch click (front toward the camera, a new object), fetchRetopoWire, fetchCreases
- kind: rationale
- logged: v0.65.0 · 2026-10-17
The whole-object templates sit in the same Retopo patch list and tool, since a click is still how they are placed; for them the click sends front as the direction from the sculpt's middle to the camera and up as the screen's up, so the face goes where the person is looking, and they start a new retopology object that later patches join. Choosing a kind now sets its own counts (head 10 and 2, sphere 8 and 2). The retopology wire and the crease path were drawn only on rendered frames, and their edges are fetched 150 ms after a change; when the viewport had gone idle before they arrived (a large template), nothing drew them until the camera moved. Both fetches now draw on arrival.

### Skeleton template in Retopo patch
- refers-to: app.ts :: patchKind (skeleton), the retopo_patch click (faces from Target quads)
- kind: rationale
- logged: v0.66.0 · 2026-10-17
The skeleton template is a field remesh underneath, so its count is the remesh's Target quads rather than the patch columns; like the other whole-object kinds it starts a new retopology object.

### Tablet layout, Wireframe and X-ray
- refers-to: ui/tablet.ts :: TabletLayout (rail, sliders, sheets, strip, quick bar, corner), RAIL_TOOLS, SHEETS, QUICK; app.ts :: buildShell (wireframe, xray, the TabletLayout and its per-tool options), the wireframe and xray listeners, view.wireframe, view.xray, view.tablet_layout; ui/menus.ts; viewport/gl-renderer.ts :: uAlpha, setWireframe, setXray, ensureLines, drawWire, LINE_VS, LINE_FS, GpuMesh.lines; styles/shell.css (the tl- rules)
- kind: rationale
- logged: v0.67.0 · 2026-10-17
Asked for by the owner with a recording of a tablet sculpting app: a layout where the viewport fills the window, a mini rail of tool icons runs down the left with tall Radius and Intensity sliders beside it, the active tool's name and options float above a quick bar, and the panel opens as a floating sheet from a cluster of icons. It is built entirely over what exists, so no feature lives only in it: rail, quick-bar and corner buttons carry data-cmd, so the root click handler runs their registry command and syncChrome keeps their pressed and disabled state; the sliders and the strip's chips, selects and inputs are stand-ins that write the panel control as a person would (value, then input and change events) and read it back four times a second, writing only on a change so nothing redraws while nothing changes. Sheets are the panel itself, floated and filtered to a sheet's sections; the sections are recorded from the headings when the layout is built, before the page translator rewrites them, so sheets work in every language (checked in German). The strip's controls come from buildShell by reference for the same reason (aria-labels are translated too). Shift+Tab was rejected as the toggle's key (it is the browser's reverse focus move), so the layout has no default key and sits at the top of the Window menu. Wireframe and X-ray came with it because the recording's quick bar has them and the renderer had neither: the wire is a line index buffer per mesh, built on first use over the mesh's own position buffer (so it follows live strokes), quad edges only when every triangle pair is a quad's two halves, drawn after the surfaces with a small depth pull; X-ray sets the mesh shader's new uAlpha to 0.42 with blending on and depth writes off. The sheet first rendered off screen: an absolutely positioned grid child is placed in its own grid area (here zero wide), so the floating panel takes grid-area auto. Switching layouts shifts the stage, which counts as a layout shift only without input; with a real click or menu choice it is input, measured 0 outside input and 0 at idle.

### Gizmo pivot and snaps, scene list toggles, Thicken thin parts
- refers-to: app.ts :: gizmoPivot, pickPivot, angleSnap, moveSnap (Object section), gizmoFrame (pivot), pickGizmoPivot, gizmoPivotPoint, pivotPicking, handleTool (pivot pick, snapping), gizmoEnd (pivot sent), patchList (row toggles), the objectList click handler, locked, viewport.strokes.enabled, thicken (Topology section), the remesh_voxel button; the tablet layout's gizmo strip; styles/shell.css (.row-toggle)
- kind: rationale
- logged: v0.68.0 · 2026-10-17
From the owner's recording. The gizmo turns and scales about the bounds centre, the world origin or a picked point; Pick pivot arms the next press with the Transform tool to set the point from a pick (a miss keeps it armed), and switches the pivot to Picked point. The gizmo is drawn at the pivot, its preview matrix uses it, and the release sends it to transform_object, so the preview and the result agree. Angle snap and Move snap round the drag itself (degrees to the step, each axis of the move to the step) before the preview, so what is shown is what is applied; the steps are plain numbers so they need no translation. The scene list's rows gained a visibility eye (through set_visibility, so it is one undo step and agents see it) and a lock. The lock is this window's own: a locked active object takes no strokes or tool clicks (a press turns the view, as on empty space), while agents and menu commands can still change it; it is not saved with the project. Thicken thin parts sits beside Voxel resolution and goes with the remesh button, and so with the quick bar's Voxel button, which presses it. Checked under throttling: scaling 1.4 about the origin moved a cube's centre from 0.8 to 1.12; Pick pivot armed, set the point and switched the select; the eye hid and showed the object; a stroke on the locked object added no history step and one did after unlocking; layout shift 0, no console errors.

### Floating toolbars, layout files, second press swaps
- refers-to: ui/toolbars.ts :: Toolbars (load, create, add, removeItem, rename, turn, remove, draw, build, onGripMenu, onItemMenu, onDraw), parseToolbars, TOOLBARS_STORE; ui/layout-file.ts :: exportLayout, importLayout, LAYOUT_KEYS, TOOL_SWAP_STORE; ui/layout.ts :: PanelLayout.reload; ui/menus.ts :: WINDOW, PIN_MENU (toolbar.add), TOOLBAR_MENU; app.ts :: buildShell (toolSwap, toolbars), previousTool and the brush handler, the guarded programmatic brush clicks (adoptCurve, presets, plugin), view.tool_swap, view.toolbar_new, view.layout_export, view.layout_import, toolbar.*, wireContextMenus (toolbar menus), newToolbar, addToToolbar, addCommandToToolbar, renameToolbar, exportLayoutFile, importLayoutFile, applyLayoutText; styles/shell.css (the ftb rules)
- kind: rationale
- logged: v0.69.0 · 2026-10-17
DEV_PLAN 11.8. A floating toolbar is a named strip of registry commands over the viewport; its buttons carry data-cmd like the rail's, so they run through the root click handler and syncChrome gives them their pressed and disabled state, and nothing about a command is copied. Buttons go on from the right-click menu of any panel button (Add to Toolbar, next to Pin to tool rail) or by name from the grip's menu (Add Command, best fuzzy match over every command's label in both the shown language and English), so engine commands without a panel button can be placed too. The grip moves the toolbar and the place is kept as a share of the stage, so it survives a resize. Toolbars are drawn in buildShell, before the registry is filled, so they draw again after the window's commands and after the engine's arrive; until then a button would show its id. A layout file carries only the interface keys (panel folds, side, size and rail; tablet layout; toolbars; shortcut overrides; second press), each checked to be the JSON or the switch it should be before anything is written, so a damaged file changes nothing; importing applies at once (PanelLayout.reload re-reads folds, side, size and rail without new listeners). Second press swaps is off by default: when on, choosing the tool already in hand returns to the one before. The three places that press a brush button from code (adopting a curve, presets, plugins) now press only when the brush differs, so they never trigger the swap. Checked under throttling: a toolbar made from the Window menu, Clay added from the panel's menu and Wireframe by name, Wireframe's button toggling its pressed state, a drag kept as 0.163 and 0.301, Turn kept as vertical; draw, clay, clay returned to draw; export, delete, import restored the toolbar and the switch; a damaged file was refused with the toolbar left alone; after a reload the toolbar showed its labels at its place; layout shift 0, no console errors.

### Tablet layout rebuilt to the owner's recording
- refers-to: ui/tablet-layout.ts (new; replaces ui/tablet.ts, removed) :: TabletLayout, DragValue, LEFT_MENUS, RIGHT_MENUS, COLUMN, FAMILY, GLYPHS, optionGlyph; styles/tablet.css (new; the tl- rules left shell.css); main.ts (import); app.ts :: buildShell (voxelResolution, voxelThicken, history parts; Orange clay in Shading), wireTablet, applyBackdrop, gridBeforeTablet, wireBackdrop (black while the layout is on); viewport/gl-renderer.ts :: SHADINGS.terracotta, oneClay
- kind: rationale
- logged: v0.70.0 · 2026-10-17
The owner said the 0.67.0 layout was nothing like their recording, and it was not: it kept the app's menu bar and status bar, a grey gradient with a floor grid, an unlabelled icon rail and text chips, and the panel as plain sheets. The recording was read again at full resolution (two frames a second from the video, the landscape frames 128 to 144 in particular) and the layout rebuilt to its arrangement, with the app's own icons and names rather than the other app's artwork. Viewport on black edge to edge with no app chrome; a floating bar top left for the scene menus (files, scene, topology, paint and material, lighting, view, history, more) with the scene's counts and the active object under it; a bar top right (tool settings, Mirror X, dyntopo, invert, command palette, back to the panel layout, the palette's grid) with ortho, full screen, grid and frame under it and a view cube that turns with the camera and snaps the view from a face; the tool palette down the right edge, every tool as a coloured disc by family (sculpt blue, mask grey, paint green, cut red, build yellow, move purple, view cyan) over its name, as a 4-column grid or the usual 15 in a column; a strip on the left with Sym, Smooth, Mask and Transform swaps and tall Radius and Intensity bars dragged up and down; the tool's pill and an options card at the bottom with a fold arrow, its name and a menu button, each option an icon over its name (yellow when on), choices showing their value, values as filled bars; a quick bar bottom left with undo and redo and their step counts, Solo, X-ray, Voxel, Grid, Wireframe, Inspector and History; the Voxel panel (resolution, a yellow Thicken thin parts bar, Remesh) and the menus as floating panels with a grey title bar, a yellow rule and a close button, the panel's own controls restyled inside them. Every control still runs a registry command or writes the panel control, as before. The look goes with the layout: black backdrop (the backdrop controls are kept and come back), a new Orange clay shading, every object in the active object's clay (the renderer otherwise greys inactive objects), the floor grid off while it is on (given back when it is left). Two faults found on the way: at start-up the layout switches on before the Shading select's listener exists, so the shading is applied directly as well; and filled bars with a dark label could not be read at zero, so the label is drawn twice, light on the bar and dark clipped to the fill. Labels passed through the helpers were invisible to the string extractor, so the literals are wrapped in t() at their call sites (the helper's own t() then returns them unchanged); three strings the old layout used are reused for the same buttons rather than dropped. Checked at iPad landscape size (1366 by 1024) with the snake head open, under 4x CPU and network throttling, side by side with frame 141: layout shift 0 and no console errors; tool tiles press and follow the active tool; a click half way along Thicken thin parts set 50; dragging Radius wrote the panel's radius; the Lighting menu opened with its title and closed; the panel layout came back with its menu bar and the clay shading; German showed every label translated and the Scene menu found its sections. Keep sharp edges and Build multiresolution from the recording's Voxel panel are not shown, since the remesh has neither.

### Pen and gamepad bindings, tap against hold
- refers-to: ui/bindings.ts (new) :: InputBindings (press, release, poll), BindingsDialog, INPUTS, DEFAULT_BINDINGS, parseBindings, HOLD_MS, BINDINGS_STORE; viewport/viewport.ts :: down (pen barrel and eraser, guarded pointer capture), move (barrel while hovering), up, penHold, penHover, penButtonAt; app.ts :: wireInputs, the step helper, view.bindings, brush.radius_up and down ([ and ]), brush.strength_up and down, wireContextMenus (a pen button's context menu ignored), applyLayoutText (bindings reloaded); ui/menus.ts :: WINDOW; ui/layout-file.ts :: LAYOUT_KEYS; styles/shell.css (bind- rules)
- kind: rationale
- logged: v0.71.0 · 2026-10-17
DEV_PLAN 11.8's second box. Every input has a tap command and a hold command. A hold bound to a tool is a temporary tool: chosen when the hold starts, the tool before it given back on release (only if the held tool is still the active one, so a tool picked meanwhile is kept); any other held command runs once when the hold is recognised (300 ms). With nothing bound to hold, the tap runs on the press itself, so a button that only taps never waits. The pen: touching down with the barrel button held, or with the eraser end, starts that input's hold at once (default Smooth and Mask), and the viewport sculpts with it instead of panning as a right button would; the barrel pressed and let go while hovering is a tap (default Undo), and the context menu a barrel press can raise is ignored for 0.7 s. Gamepads (the standard mapping) are read once a frame only while one is connected: 16 buttons through the same press and release, the left stick orbits, the right stick pans and zooms. Brush size and strength gained step commands so bumpers and the D-pad can carry them; size steps by 15 percent ([ and ] on the keyboard). Bindings are chosen in Window > Input Bindings from every tool and the actions worth a button, kept in this browser and carried in layout files. Pointer capture is now guarded: a pointer that is gone by the time the handler runs threw and aborted the press. Checked under 4x CPU throttling with a real pen barrel press sent through the DevTools protocol, a synthesised eraser, and a scripted standard gamepad: the barrel-held stroke was a Smooth stroke and Draw came back; the eraser stroke masked 33 vertices; a hover barrel click undid one step with no menu; the right bumper took the radius from 60 to 69; B redid; X held made Smooth temporary while a quick X toggled Invert; half a second of left stick changed 91 percent of the viewport; the dialog named the pad and kept a changed binding; layout shift 0, no console errors. No real pen or gamepad was available here.

### Themes, translucent panels, tool colour by family
- refers-to: ui/theme.ts (new) :: THEME_STORE, ThemeName, ThemePrefs, parseTheme, loadTheme, saveTheme, applyTheme; ui/tool-family.ts (new) :: Family, familyOf (the FAMILY map moved out of ui/tablet-layout.ts, which imports it); index.html :: theme boot script (formsculpt.theme over the NodeMode theme); app.ts :: buildShell (themePick, translucent, the brush buttons' fam- class), view.theme_nodemode, view.theme_dark, view.theme_light, view.theme_contrast, view.translucent, applyLayoutText (theme reapplied); ui/menus.ts :: WINDOW (Theme submenu, Translucent Panels); ui/layout-file.ts :: LAYOUT_KEYS; styles/tokens.css (body.theme-contrast); styles/shell.css (tool-btn stripes, contrast focus, panels-translucent); styles/tablet.css (translucent and contrast tablet panels; the options card and the tool pill lifted above the quick bar)
- kind: rationale
- logged: v0.72.0 · 2026-10-17
DEV_PLAN 11.8's third box. The theme was NodeMode's only (dark or light, read from the portal's key); the window now has its own choice, Follow NodeMode (the default, unchanged behaviour), Dark theme, Light theme and High contrast, kept under its own key, read by the boot script before the first paint so a reload never flashes the other theme, and carried in layout files. High contrast is a token set only: black grounds, white text, muted text at 212 grey (above 7:1 on black), borders that read, a brighter accent wash, a ring on focus; the axes keep their colours. The labels say Dark theme and Light theme because Light alone is already the key light's string, and translations of it name the lamp. Translucent panels lets the viewport run under the panel and the rail (the stage spans every grid column), with the panel, rail, menus, dialogs and toolbars at 68 percent of their ground and a background blur, so the model shows through; the tablet layout's floating panels take the same switch. Tool buttons in the panel carry a coloured stripe by family, the same families and colours as the tablet palette's discs, so both layouts colour a tool alike. In the tablet layout at 1366 by 900 the options card ran into the quick bar (a 0.70.0 fault seen in this release's screenshots); the card and the pill now sit above the quick bar's row, as in the recording, checked at 1366 by 900, 1366 by 1024 and 1024 by 768 with no overlap. Checked under 4x CPU throttling: each theme set its class; the contrast panel was black with 212 grey headings; translucent gave a full-width stage and a 16 px blur; stripes showed the family colours; after a reload the choice and the switch were kept with layout shift 0; the tablet layout read well in high contrast; no console errors. A first bindings rerun logged six 404s while the build replaced the served files; rerun after the build, it was clean.

### History depth and replay
- refers-to: ui/history-replay.ts (new) :: HISTORY_STORE, HistoryPrefs, DEFAULT_HISTORY, REPLAY_RATES, parseHistoryPrefs, loadHistoryPrefs, saveHistoryPrefs, formatBytes, blendPose, samePose, ReplayHooks, HistoryReplay (play, stop, ease, glide); viewport/camera.ts :: CameraPose, OrbitCamera.pose, setPose; app.ts :: HistoryReply, buildShell (historyReplay, replayRate, cameraPerStep, maxSteps, maxMemory, historyMemory), historyPrefs, sentPose, seenPose, limitsSent, replay, goToStep, toggleReplay, wireHistory, sendPose, sendLimits, syncHistoryEngine, patchHistory (step sizes; was `setText(row, label)` on the row itself), refresh, the history list click, history.replay, the history movie download (camera); engine/service.ts :: fetchMesh (204); ui/menus.ts :: EDIT; styles/shell.css (.history .step flex, step-name, step-size, history-memory)
- kind: rationale
- logged: v0.73.0 · 2026-10-17
DEV_PLAN 11.8's fourth box. The History section gained Replay, Replay speed, Camera per step, Max steps and Memory limit (MB), a line with the memory the steps keep against the limits, and each step's memory beside its name. With Camera per step on (the default) the window sends its view to the engine once it has held still for one 400 ms tick, and at once on a press in the viewport, so a stroke records where it was drawn from; the send is a read-only command, so it is not a change. Choosing a step eases the view to that step's camera. Replay walks from Start to the current step at the chosen speed, easing to each step's camera, and then leaves the history where it was; stopping (Stop, Escape or a press in the viewport) also returns there and restores the view, and the press does nothing else, because a stroke on a half-replayed history would drop every step after it. The limits live in this browser (formsculpt.history) and are given to the engine once per page and on a change; after that the fields show the engine's values, so a limit an agent sets is shown rather than fought over. The history movie uses each step's camera when Camera per step is on. Checked under 4x CPU throttling at 1366 by 900: steps from the right, front and top recorded yaw and pitch 90 and 0, 0 and 0, 0 and 90; going to the step made from the right gave an image 0.2 percent different from the one taken when it was made (6.7 percent from the view before); a replay ran to the end and stopped at the current step; a press during a replay stopped it with no new step; Max steps 2 dropped two steps with a note; after a reload the field and the engine both held 2 and the camera was recording; layout shift 0, no console errors; the tablet layout's History panel showed the new controls, in German too. Replay pacing in headless Chromium is slower than its setting (about 2 s a step at 4x throttling) because every eased frame is drawn by the software renderer; the timing is wall-clock, so on a GPU it keeps to the speed chosen. Correction to the entry above: those six 404s were mesh fetches for objects removed between a scene listing and the fetch (see backend/HASHOUT_LOG.md, 0.73.0), not the build.

### Display overlays: darken others, wire on the active object, statistics
- refers-to: ui/overlays.ts (new) :: OVERLAYS_STORE, WireScope, OverlayPrefs, DEFAULT_OVERLAYS, DIM_ON, parseOverlays, loadOverlays, saveOverlays, StatsScene, StatsOverlay (show, update, frameTime); viewport/gl-renderer.ts :: MESH_FS (uDim; `outColor = vec4(col, uAlpha);` became `vec4(col * uDim, uAlpha)`), draw (uDim per object), wireActiveOnly, dimOthers, setWireActiveOnly, setDimOthers, drawWire (active only); app.ts :: buildShell (wireScope, dimOthers, statsOverlay, statsReadout in the stage, the View fields), wireOverlays, loadOverlayControls, applyOverlays, apply (readout counts), onFrame (readout frame time), view.wire_active, view.dim_others, view.stats, applyLayoutText (overlays reloaded); ui/menus.ts :: VIEW; ui/layout-file.ts :: LAYOUT_KEYS; styles/shell.css (.stats-overlay)
- kind: rationale
- logged: v0.74.0 · 2026-10-17
DEV_PLAN 11.8's last box, its first part. Darken others (0 to 90 percent, 50 from the View menu's toggle) multiplies every object but the active one by a factor in the mesh shader, after shading, so painted and matcap objects darken alike; it does nothing with no active object, and never touches the Live boolean result (id 0). Wire on (All objects or Active object) limits the existing wireframe to the target being worked on; the wire itself is unchanged. The statistics readout sits over the viewport's top-left corner: visible and total objects with their vertex and triangle sums, the active object's name, counts and level, and the frame time written at most four times a second; it is absolutely placed with no pointer events, so it never moves anything, and the tablet layout hides it because its top-left bar already carries the counts. All three are kept in this browser (formsculpt.overlays) and travel in layout files. Checked under 4x CPU throttling with a sphere left and a cube right (the cube active): Darken others changed 0.84 percent of the view on the sphere's side and 0.05 on the cube's, every changed pixel darker; the wire limited to the active object removed 0.49 percent of the view on the sphere's side and nothing on the cube's, and the cube kept its wire; the readout read Objects 2/2 · Vertices 4,100 · Triangles 8,192 and Cube · 1,538 / 3,072, dropped to 1/2 when the sphere was hidden, sat 8 px in from the corner with no pointer events and was hidden in the tablet layout; a reload kept all three; layout shift 0, no console errors; the earlier theme, tablet, bindings and history checks passed again.

### Gizmo modes, pin, typed values, pivot to view, modifier gestures
- refers-to: ui/gizmo.ts :: GizmoMode, shows, GizmoDrag.pivotOnly, Gizmo.paths (mode; the stems in scale mode; the smaller centre), Gizmo.hit (mode); viewport/viewport.ts :: down (`!e.altKey && !e.shiftKey` became the modified check), grabsModified; app.ts :: buildShell (gizmoMode, gizmoPin, pivotView, the triple rows moveFields, turnFields, scaleFields, applyTransform, resetTransform; the tablet gizmo options), gizmoFrame (pinned), gizmoPinned, pinGizmo, pivotToView, applyTypedTransform, the trace call (event passed), handleTool (mods: Alt pivot drag, Ctrl fine, Shift snap; note readout), gizmoEnd (pivot only), dragReadout, drawTools (mode), the gizmo listeners and grabsModified, gizmo.mode_all, mode_move, mode_rotate, mode_scale, gizmo.pin, gizmo.pivot_view, gizmo.apply; ui/menus.ts :: EDIT (Transform); styles/shell.css (.triple)
- kind: rationale
- logged: v0.75.0 · 2026-10-17
DEV_PLAN 11.8's last box, its second part. Gizmo mode shows all handles or only the arrows, the rings or the scale squares (with stems from the centre, so they read as handles); a handle not shown cannot be grabbed, and a plain press on the centre outside the scale modes is a miss that turns the view. Pin gizmo holds the gizmo at its world point whatever the object does, and it turns and scales about that point; choosing a Gizmo pivot gives the pin up. Pivot to view pins it at the surface under the middle of the view (or the orbit target when nothing is there). Modifier gestures on a handle: Alt with an arrow moves the gizmo along it, Alt with the centre moves it in the plane facing the camera, both without touching the object and leaving it pinned; Ctrl or Cmd gives a tenth of the pointer's travel; Shift snaps to 15 degrees and 0.1 when Angle snap and Move snap are off. Alt and Shift presses turned and panned the view before reaching any tool, so the viewport now asks the window whether a modified press lands on a handle that takes the modifier (grabsModified); anywhere else they still turn and pan. While dragging, the note line shows the amount (Move by 0.421, 0, 0). Move by, Turn by (degrees) and Scale by take x, y and z and apply about the gizmo's pivot as one step (the button, Enter in a field, or Edit > Transform > Apply Typed Transform); the values stay for applying again until Reset values. The pin is this window's state and is not saved. Checked under 4x CPU throttling on a cube seen from the front: the x path held 67 line segments with all handles, 3 for the arrow alone, 64 for the ring alone and 1 stem for scale; a 120 px drag moved 0.421 and the same drag with Ctrl 0.042 (a tenth); Shift landed on 0.3; an Alt-drag of the centre 80 px up left the cube where it was and pinned the gizmo 80 px higher; a typed 90 degree turn about z around that pin moved the centre from 0.763, 0 to 1.044, 0.281 (a quarter turn about a point 0.281 above it); a typed move of 0.5 on x with a scale of 2 on y moved the centre 0.5 and doubled the height; Pivot to view pinned the gizmo; the Edit > Transform menu listed the seven new entries; layout shift 0, no console errors; the earlier theme, tablet, bindings, history and overlay checks passed again. The mode labels in the menu are written as id and label pairs so the string extractor sees them.

### The rebuilt layout is the default; the panel layout's rail starts with tools
- refers-to: ui/tablet-layout.ts :: DEFAULT_SEEN, the constructor's start (`saved = localStorage.getItem(STORE) === 'on'` became the default-on read); app.ts :: applyLayoutText (`=== 'on'` became `!== 'off'`); ui/layout.ts :: DEFAULT_RAIL, load (rail); e2e/smoke.py (the panel layout chosen before load)
- kind: fix
- logged: v0.75.1 · 2026-10-17
The owner opened 0.75.0 and saw the old interface, looking broken. Two causes, both found by loading the window in a clean browser: the layout rebuilt to the owner's recording in 0.70.0 had stayed opt-in (Window > Tablet Layout), so a first start opened the panel layout; and that layout's tool rail starts empty, because it holds only buttons the person pins, so a first start showed a bare grey strip down the left. The rebuilt layout now opens unless the person has switched it off. A browser that ran an earlier version may hold "off" from before the rebuild (any check or session that toggled it), so the first start of 0.75.1 opens it once regardless and marks that (formsculpt.tablet.default); after that the person's choice holds. A layout file without the key now means the rebuilt layout too. The panel layout's rail, when nothing has been kept, holds Draw, Clay, Smooth, Grab, Inflate, Crease, Flatten, Pinch, Mask and Transform; a rail the person changed, even emptied, is kept. The window smoke test drives the panel layout's controls, so it now chooses that layout the way a person's choice is kept. Checked in clean browsers at 1440 by 900: the rebuilt layout opened with layout shift 0 and no console errors; switching to the panel layout showed the ten rail tools; the switch held over a reload; a browser holding "off" and an empty rail from an earlier version opened the rebuilt layout once and kept its empty rail; the smoke test and the theme, tablet, bindings, history, overlay and gizmo checks passed.

### Objects and Layers dock, worded corner bars, the note over the viewport
- refers-to: ui/scene-dock.ts (new) :: SceneDock (show, update, patchObjects, patchLayers, setStrength, toggleLayer, layerAction), StrengthBar, DockHooks; ui/tablet-layout.ts :: GLYPHS (eye, lock, plus, duplicate, rename, trash, base), glyph, labelled and iconOnly exported, LEFT_MENUS and RIGHT_MENUS (a word each), the corner bars' labelled buttons and worded(), TabletParts.message, toast, toastText, toastAt, sync (the note); app.ts :: toggleLock (from the scene list's handler), dock, wireTablet (the dock built and placed), apply (dock update), the TabletLayout parts (message); styles/tablet.css (--tb-under and the tops built on it, .tb-worded, .tb-stat, the tb-dock rules, .tb-toast)
- kind: rationale
- logged: v0.76.0 · 2026-10-17
The owner asked for the interface to be clearer and easier, with an active objects panel and a layers panel. The tablet layout had neither on screen: the scene list and the layer controls lived in the side panel, reached through the Scene and Paint menus. A dock now sits beside the left strip with two tabs. Objects lists the scene in order with each object's vertex count, the active one marked; a row makes its object active, its eye shows or hides it (set_visibility), its lock keeps strokes off it (the window's lock, shared with the scene list); Add Sphere, Duplicate, Rename and Delete under it are the registry's commands. Layers names the active object and lists the base mesh then each sculpt layer; a row chooses where strokes record (layer_select), a layer's eye hides it at strength 0 and shows it again at the strength it had, a bar drags its strength from 0 to 200 percent with the 100 percent mark in the middle (sent on release, so one step), and Add layer, Apply and Delete act on the chosen layer (disabled on the base mesh). Rows are patched in place from each scene summary and the lists keep a fixed height, so nothing moves when rows come and go; the first run measured layout shift 0.0008 from the action row moving as the lists grew and from the active-object line under the top bar growing when first written, both fixed (fixed list height, an overlaid empty hint, fixed-height count lines). Clearer: every button in the two top bars now carries a word under its icon (File, Scene, Topology, Paint, Light, View, History, More; Tool, Mirror, Dyntopo, Invert, Search, Layout, All tools), with the full name in the tooltip and to screen readers; and the window's notes, which went to the hidden side panel, show over the viewport for five seconds, so a click that did nothing says why. The words are wrapped in t() where they pass through a helper, so the string extractor keeps them. Checked under 4x CPU throttling at 1440 by 900: the empty scene showed its hint; rows followed the scene and a click made the sphere active; the eye hid the cube; the lock pressed and its note showed over the viewport; a layer added was chosen, dragged to a quarter of the bar it held 0.5, hidden and shown again at 0.5; the base mesh row cleared the layer and disabled Apply; Delete removed the layer; Duplicate and Delete changed the object count by one each; no overlap between the dock and the strip, the counts, the options card or the quick bar; layout shift 0, no console errors; in German the labels wrap inside their buttons. The theme, tablet, bindings, history, overlay and gizmo checks and the smoke test passed again.

### Saved views and fly navigation
- refers-to: ui/fly.ts (new) :: FlyNav (set, toggle, key, step), FlyHooks, KEYS; viewport/camera.ts :: OrbitCamera.look, walk; viewport/viewport.ts :: flying, down (no stroke while flying), move (look while flying); ui/scene-dock.ts :: DockHooks (recallView, saveView, deleteView), the Views tab (viewList, viewRows, emptyViews, lastView, recall, patchViews); engine/service.ts :: SceneSummary.views; app.ts :: the dock hooks, lastSavedView, recallView, saveViewAs, cycleView, fly, buildShell (flyBadge; the panel's Save view, Previous view, Next view and Fly buttons), view.fly (Shift+F), view.save_current, view.next_saved, view.prev_saved; ui/menus.ts :: VIEW (Saved Views submenu, Fly Navigation); styles/shell.css (.fly-badge, the brush ring hidden while flying); styles/tablet.css (.tb-dock-glyph)
- kind: rationale
- logged: v0.77.0 · 2026-10-17
DEV_PLAN 11.8's last box, its last part. The dock gains a Views tab: the scene's saved views by name, a row easing the view there (the same easing history steps use) and marking it, a cross deleting it, and Save view asking a name (View 1, View 2 and on by default; a name in use is replaced). The panel layout has Save view, Previous view, Next view and Fly buttons in its View section, and the View menu a Saved Views submenu and Fly Navigation. Next and Previous step through the views in order from the one last gone to, wrapping round. Fly navigation (Shift+F) is first person: W A S D or the arrows walk along the view and across it, Q and E go down and up the world's vertical, Shift is three times faster and Alt a quarter, at a speed tied to the view's distance so it suits any scene's scale; a drag looks round from the eye (the target swings round it) and never sculpts; Escape or the command leaves. The walking keys are taken in the capture phase, before any shortcut sees them, and are left alone while a field has focus. A badge at the top of the viewport says it is on and how to leave, and the brush ring is hidden. Checked under 4x CPU throttling with a cone and a cube (the views had to differ: a lone cube looks alike from the front and the top, so the first comparison measured nothing): views saved from the front and the right were stored at yaw 0 and 90; from the top view, the Front row brought the view back to within 0.94 percent of the image taken when it was saved (20.3 percent away before), marked the row and showed a note; Next went to the right side within 0.41 percent; Shift+F showed the badge; holding W for 0.7 s changed 16.6 percent of the view and a drag 48 percent, with the tool unchanged and no history step; Escape hid the badge; a row's cross deleted its view; the panel layout's four buttons were there; layout shift 0, no console errors. Every earlier window check and the smoke test passed again.

### AgX and Neutral tone maps and a colour grade in lit shading
- refers-to: viewport/gl-renderer.ts :: TONE_GLSL (new: uTone, uContrast, uSaturation, uTemperature, gradeLight, agxCurve, neutralCurve, tonemap), MESH_FS and BG_FS (both now include TONE_GLSL), GlRenderer.toneUniforms (new), Lighting (contrast, saturation, temperature), GlRenderer.lighting (default contrast 1, saturation 1, temperature 0), TONES; app.ts :: Shell (toneContrast, toneSaturation, toneTemperature), buildShell (the Tone mapping choices, three ranges after Tone mapping in the Lighting fields, the return list), the lighting input listeners, applyLighting
- kind: rationale
- logged: v0.78.0 · 2026-10-17
DEV_PLAN 11.9's first box. Lit (PBR) shading's Tone mapping gains AgX and Neutral beside Reinhard, ACES filmic and None, and Contrast, Saturation and White balance sliders follow it (25 to 250 %, 0 to 200 %, -100 to 100; the defaults change nothing). One GLSL block, TONE_GLSL, carries the grade and all five curves, and both the mesh and the environment background programs include it, so the backdrop and the model are always graded alike; it mirrors the engine's fsc-paint tone.rs line for line, so the path render (get_view tone, contrast, saturation, temperature) matches the viewport. Uniforms are set in one place, toneUniforms, which replaced the two separate uTone setters. The window has no path render control of its own; agents reach it through get_view.
Removed from MESH_FS: `uniform float uTone;` and
```glsl
vec3 tonemap(vec3 c) {
  if (uTone > 1.5) return pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
  if (uTone > 0.5) {
    // ACES filmic (Narkowicz's fit).
    c = clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0);
    return pow(c, vec3(1.0 / 2.2));
  }
  return pow(c / (c + vec3(1.0)), vec3(1.0 / 2.2));
}
```
Removed from BG_FS: `uniform float uTone;` and
```glsl
  if (uTone > 1.5) c = clamp(c, 0.0, 1.0);
  else if (uTone > 0.5) c = clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0);
  else c = c / (c + vec3(1.0));
  outColor = vec4(pow(c, vec3(1.0 / 2.2)), 1.0);
```
Removed setters: `gl.uniform1f(gl.getUniformLocation(this.bgProgram, 'uTone'), TONES.indexOf(this.lighting.tone));` and `gl.uniform1f(gl.getUniformLocation(this.meshProgram, 'uTone'), TONES.indexOf(this.lighting.tone));`. Removed: `export const TONES = ['reinhard', 'aces', 'none'];` (now five, in TONE_GLSL's index order), `lighting: Lighting = { environment: false, background: false, rotation: 0, exposure: 1, lights: 0.35, tone: 'reinhard', blur: 0.35, keyAzimuth: -36.9, keyElevation: 40.9, keyIntensity: 1, keyColor: [1, 0.94, 0.87], keyFollowsView: true, shadows: false, ground: false, extra: [] };`, `const tone = choices('Tone mapping', [['reinhard', 'Reinhard'], ['aces', 'ACES filmic'], ['none', 'None']]);` and `for (const c of [shell.envRotate, shell.exposure, shell.fixedLights, shell.envBlur]) c.addEventListener('input', () => this.applyLighting());`. The Lighting fields and the shell's return list only gained entries.
Checked in a fresh profile under 4x CPU throttling (cone and cube, lit, Sunset environment): the menu lists all five; each curve gave an image distinct from Reinhard's (mean colour ACES 198/178/179, AgX 168/152/153, Neutral 170/142/143, None 177/152/152); under AgX contrast 200 brightened to 204/177/178, saturation 0 gave grey 156/156/156, white balance -100 gave 159/151/162 and +100 176/153/142, and returning every slider matched the first frame exactly; layout shift 0, no console errors. Every earlier window check and the smoke test passed again.

### Spot lights and colour temperature in lit shading
- refers-to: viewport/kelvin.ts (new) :: kelvinColor, linearToHex, KELVIN_MIN, KELVIN_MAX; viewport/gl-renderer.ts :: LightSpec (kind, distance, cone, softness), MESH_FS (uExtraSpot, uExtraAim, extraLight; the lit and matcap added-light loops), GlRenderer.render (the added lights' uniforms), GlRenderer.sceneBox (new); app.ts :: Shell (lightKelvin, lightKind, lightDistance, lightCone, lightSoftness), buildShell (the five fields after Light colour), the editLight wiring, lightSpecs (kelvin), Add light's new light, showLight, showSpotFields (new)
- kind: rationale
- logged: v0.79.0 · 2026-10-17
DEV_PLAN 11.9's first box, its second part, matching the engine's path render. Light gains Colour temperature (K) (1700 to 12000) for every light: moving it sets the light's exact black-body colour and shows it in Light colour; picking a colour afterwards replaces it and the slider shows 6500 again. An added light can be a Spot: it sits in its direction and height from the scene's centre (the bounds of every mesh) at Spot distance (0.5 to 10 scene radii) and aims at the centre, with Cone angle (5 to 150 degrees, full) and Cone softness. Its light falls off with distance and is at full strength at the centre, the same sum as the engine's spot_reach, so moving it out widens the pool without dimming the model. The key light stays directional, because its shadow map has one direction; Light type is disabled while the key is picked and the spot fields while the light is directional, disabled rather than hidden so the panel never shifts. Spots, like the other added lights, cast no shadows in the window (the path render's do). The matcap shading's added-light fill uses the same direction and reach.
Removed from MESH_FS: `// Added lights beyond the key (view-space directions, linear colours times strength); they cast no shadows.` (rewritten), `for (int i = 0; i < 3; i++) if (i < uExtraCount) col += light(n, v, uExtraDir[i], uExtraColor[i], albedo, rough, metal);` and `for (int i = 0; i < 3; i++) if (i < uExtraCount) fill += clamp(dot(n, uExtraDir[i]), 0.0, 1.0) * dot(uExtraColor[i], vec3(0.1282)) * uCap.x;`. Removed from render: `dirs.set(x.followsView ? d : toView(d), i * 3);`. Removed from app.ts: `const editLight = (): void => {`, `const spec = this.lightSpecs[Number(shell.lightPick.value)] ?? this.lightSpecs[0];`, `spec.color = hexToLinear(shell.keyColor.value);`, `spec.hex = shell.keyColor.value;` (now only when the colour is picked), `for (const c of [shell.keyAzimuth, shell.keyElevation, shell.keyIntensity, shell.keyColor]) c.addEventListener('input', editLight);`, `shell.keyFollows.addEventListener('change', editLight);`, `this.lightSpecs.push({ azimuth: key.azimuth > 0 ? key.azimuth - 180 : key.azimuth + 180, elevation: 25, intensity: 0.4, color: hexToLinear('#dfe8ff'), hex: '#dfe8ff', followsView: key.followsView });` and `private lightSpecs: (LightSpec & { hex: string })[] = [{ azimuth: -37, elevation: 41, intensity: 1, color: hexToLinear('#fff8ef'), hex: '#fff8ef', followsView: true }];`. The Light fields and the shell's return list only gained entries.
Checked in a fresh profile under 4x CPU throttling (a sphere over a floor, lit shading): with the key picked, Light type and the spot fields were disabled; the key at 2700 K showed #ffab5a and warmed the image (166/147/134 against 166/160/156), at 10000 K #ccd8ff and cooled it (157/154/158); a picked colour reset the slider to 6500. An added light enabled Light type only; as a Spot all four fields were enabled and the image changed by 24 percent from the directional light; a 15 degree cone lit only a cap on the sphere's top, a closer spot (1 radius) narrowed the pool (43 percent changed), softness 0 against 100 at 15 degrees changed the edge (5 percent), and resetting the sliders matched the 45 degree image exactly; at 2000 K the spot warmed the image. Layout shift 0, no console errors; every earlier window check, the tone check and the smoke test passed again.

### Material types: Dithered, Additive, Refraction
- refers-to: viewport/gl-renderer.ts :: ObjectMaterial (blend, opacity), setMaterial (keeps a material with a blend), MESH_FS (uBlend, uOpacity; the screen-door now also for a dithered material; the additive output scale), SHADOW_FS (dithered leaves its pattern out of the shadow map), renderShadow (additive objects skipped, uOpacity), render (meshes ordered with additive last, additive blending and no depth writes for them, uBlend and uOpacity per mesh); engine/service.ts :: SceneObject.material (blend, opacity); app.ts :: Shell (materialType, materialOpacity), buildShell (Material type and Material opacity after Shading), the material type and opacity listeners, the scene refresh (setMaterial with blend and opacity, the type shown from blend and transmission)
- kind: rationale
- logged: v0.80.0 · 2026-10-17
DEV_PLAN 11.9's first box, its third part. Paint > Material type chooses Opaque, Dithered, Additive or Refraction for the active object, with Material opacity for the two that use it (disabled otherwise, so the panel never shifts). The type is one choice over the engine's blend and transmission: Dithered and Additive set the blend and clear transmission, Refraction sets the blend opaque and keeps a transmission already set or makes it 1 (and turns on lit shading, which refraction needs), Opaque clears both; the field shows Refraction for an opaque blend with transmission. Dithered reuses the screen-door painted opacity already used (the same per-pixel noise), so it needs no sorting and keeps depth; it multiplies painted opacity, and its shadow-map pass leaves the same pattern out, which the shadow filter turns into a lighter shadow. Additive objects are drawn after all others with ONE, ONE blending and no depth writes, their colour scaled by the opacity; they cast no shadow. In X-ray everything already blends, so additive objects blend as the rest do there. Both blends work in every shading; refraction stays lit-only as transmission was. The path render follows the same three (see native's 0.80.0 entry).
Removed from MESH_FS: `float opacity = uChecker > 1.5 ? texture(uPaintTex, vCol.xy).a : vFx.x;`, `if (uPainted > 0.5 && opacity < 0.999) {` and `outColor = vec4(col * uDim, uAlpha);`. Removed SHADOW_FS's body `void main() { outColor = vec4(1.0); }`. Removed from render: the loop head `for (const [id, m] of this.meshes) {` (now over the ordered list) and `if (this.xray) {` after it (now also when additive objects were drawn). Removed setMaterial's doc `/** An object's subsurface and transmission, as the engine stores them (null clears it to opaque). Returns whether` / ` * the drawing changes, so the caller redraws only then. */` and its test `if (m && (m.subsurface > 0 || m.transmission > 0)) {`. Removed from app.ts: `restyled = this.viewport.renderer.setMaterial(o.id, m ? { subsurface: m.subsurface, subsurfaceColor: m.subsurface_color, subsurfaceRadius: m.subsurface_radius, transmission: m.transmission, ior: m.ior } : null) || restyled;`. Removed from service.ts: `material?: { subsurface: number; subsurface_color: [number, number, number]; subsurface_radius: number; transmission: number; ior: number };`. The paint fields and the shell's return list only gained entries.
Checked in a fresh profile under 4x CPU throttling (four spheres over a floor, lit shading, Studio environment, shadows): the type showed Opaque with opacity disabled; Dithered enabled opacity and the engine stored dithered; at 40 percent the sphere showed the pattern with the floor and background through it and a lighter shadow; Additive at 70 percent added its light, white where it lies over the bright floor, and cast no shadow; Refraction set transmission 1 and disabled opacity; going back to the dithered sphere showed Dithered at 40. In clay shading the dithered and additive spheres looked the same way. Undoing the five material steps matched the first frame exactly. The check's first run measured a frame cropped to the two middle spheres (so the glass sphere was out of it) and undid one step too many (the floor's scale); both were fixed in the script. Layout shift 0, no console errors.

### Screen-space reflections
- refers-to: viewport/post.ts :: PostSettings (ssr), NO_POST, anyPost (new), SSR_FS (new: viewPos, toUv, normalAt, the march), COMPOSITE_FS (uSsr, uSsrOn, the reflection gather), PostFx (ssr, reflections, the SSR pass in finish, its composite binding); viewport/gl-renderer.ts :: MESH_FS (uReflectOut, reflectivity from Fresnel and smoothness, alpha carrying it), render (post from anyPost, uReflectOut, alpha kept by colorMask while wire, ground shadow and reference draw), setPost (anyPost); app.ts :: Shell (postSsr), buildShell (Reflections after Ambient occlusion), the post listeners, applyLighting's setPost (ssr)
- kind: rationale
- logged: v0.81.0 · 2026-10-17
DEV_PLAN 11.9's first box, its fourth part. Light > Reflections turns on screen-space reflections: lit surfaces mirror what the frame shows, each by its reflectivity, which lit shading writes into the offscreen target's alpha while reflections are on (Schlick Fresnel at the view angle from 4 percent for a dielectric to full for a metal, times smoothness squared; matcap shading, additive surfaces and X-ray write none, and the canvas never sees this alpha, since it is drawn only offscreen). Overlays drawn after the meshes (wire, ground shadow, reference image) blend into colour only, by colorMask, so they do not change it. The SSR pass runs at half size: the normal comes from depth over 4 texels each way, taking on each axis the side whose depth stays closer; the ray goes 64 even steps out to the camera's distance with a 4 by 4 per-pixel offset; a hit counts only where the ray crosses from in front of the frame's depth to behind it, refined by six halvings and kept only within a shell of 3.5 percent of the camera distance, then faded at the frame's edges and toward the end of the ray. The composite gathers the half-size result over 2 by 2 (premultiplied) and mixes it in by each pixel's own reflectivity. A dielectric floor seen from above reflects only a few percent, so a mirror look needs metalness or a grazing view, as it should.
Removed: `export const NO_POST: PostSettings = { ssao: false, bloom: false, dof: false, vignette: false, grain: false };` (now with ssr), `import { NO_POST, PostFx, type PostSettings } from './post';`, `const post = this.post && (p.ssao || p.bloom || p.dof || p.vignette || p.grain) ? this.post : null;` and `if (!this.post && (settings.ssao || settings.bloom || settings.dof || settings.vignette || settings.grain)) this.post = new PostFx(this.gl);` (both now anyPost), `outColor = vec4(col * uDim * (uBlend > 1.5 ? uOpacity : 1.0), uAlpha);` (now with the reflectivity alpha), `r.setPost({ ssao: s.postSsao.checked, bloom: s.postBloom.checked, dof: s.postDof.checked, vignette: s.postVignette.checked, grain: s.postGrain.checked });` and `for (const c of [shell.tone, shell.envBackground, shell.postSsao, shell.postBloom, shell.postDof, shell.postVignette, shell.postGrain]) c.addEventListener('change', () => this.applyLighting());` (both now with postSsr). The Lighting fields and the shell's return list only gained entries.
How it got there: the first build named its Fresnel f0, which the lit branch already declares; the mesh shader failed to compile, the viewport caught it and showed "The viewport could not start" in the window's notes, which is not a console error, so the checks counted no errors while the scene never drew. Window checks now also look for that note. Reflections then showed in horizontal bands: first the thickness was blamed (wider shell: still bands, and objects smeared behind themselves; a front-to-behind crossing test: no change), then the cause turned out to be normals from neighbouring texels, which on a floor seen at a slant follow the depth buffer's quantised steps; the 4-texel normal removed the bands, and the shell went back to thin.
Checked in a fresh profile under 4x CPU throttling (a red sphere and a blue cube over a floor, lit shading): with the floor at the default paint, reflections changed 0.02 percent; painted as polished metal, the floor showed the sphere's round mirror image and the cube's below them; in clay shading reflections changed nothing; turning them off matched the earlier frame exactly; the idle frame rate stayed at 60. Small teeth show along an object's contact line with the floor. Layout shift 0, no console errors, the viewport started.

### The ZBrush layout
- refers-to: ui/zbrush-layout.ts (new) :: ZBrushLayout (set, toggle, stored, showPalette, setTray, togglePopup, mode, paintMode, openQuick, closeQuick, key, syncDefault, sync), ZBrushParts, ZBrushStats, PALETTES, shelfButton; styles/zbrush.css (new); main.ts (import); ui/tablet-layout.ts :: write and DragValue (now exported); styles/tablet.css (the dock's hide rule split so the ZBrush layout can show it); app.ts :: Shell (zbrush), buildShell (the ZBrushLayout over the same controls), wireTablet (SubTool list, counts, drag buttons, one layout at a time, the start-up choice), useLayout, layoutName, DEFAULT_LAYOUT_KEY, defaultLayout, setDefaultLayout, view.zbrush_layout, view.default_layout
- kind: rationale
- logged: v0.82.0 · 2026-10-18
At the owner's request (2026-10-18): beside the tablet layout, which follows Nomad Sculpt, a layout with ZBrush's interface that can be set as the default, researched first under the verified-sourcing rules (the sidecar's PARITY_RESEARCH 2026-10-18 addendum: Pixologic's Starting Guide for the layout, cross-checked with a UCLA course page; Maxon's shortcut sheet with Domestika for the keys). It is ZBrush's classic arrangement over the window's own controls, in neutral greys with the window's orange for what is on and its own line glyphs, no ZBrush artwork. Title bar: name and version, the scene's counts and the active object, the window's notes, a layout picker (ZBrush, tablet, panel) and Set as default. Palette menu bar, alphabetical as ZBrush's: Brush, Edit (the undo history, as ZBrush's Edit palette holds), File, Layer, Light, Material, Preferences, Texture (UVs), Tool, Transform (the view), Zplugin (plugins); a palette shows in the right tray, one at a time, Tool by default with the SubTool list (the Objects, Layers and Views dock) at its top. Top shelf: Draw, Move, Scale and Rotate (Draw returns to the last sculpting brush; the others pick the gizmo in that mode), Mrgb and Rgb (the Paint tool with or without roughness and metalness), Zadd and Zsub (the brush's invert), Draw Size and Z Intensity. Left shelf: the brush (opens a picker of every tool), stroke, alpha, material (the shading matcaps) and colour. Right shelf: Persp, Floor, Sym, Frame, the Move, Zoom3D and Rotate buttons that move the view while dragged, PolyF (wireframe), Transp (X-ray) and Solo. The tray's divider (and Tab) opens and closes it. ZBrush's keys while the layout is on: Q W E R, S and U (a slider at the cursor), X, F, P, Shift+P, Shift+F, B, N, Tab, D and Shift+D (higher and lower level), Ctrl+D (divide), Ctrl+I and Shift+Ctrl+A (invert and clear the mask); taken in the capture phase and only when no field has the keyboard. Only one of the tablet and ZBrush layouts is on at a time. Which opens: the layout set as the default (formsculpt.layout.default, through the title bar's button or View > Open in This Layout by Default, which works in any layout), else the one last used. Left out, as formsculpt has no counterpart: Edit (the window is always in 3D edit), LightBox, Projection Master, Quicksketch, Focal Shift (the falloff is a curve, not one number), Rgb Intensity, M (material without colour), BPR, the 2.5D canvas buttons, Local, Xpose, docking several palettes or tearing them off, and custom UI building.
Removed: `function write(control: HTMLInputElement | HTMLSelectElement, value: string): void {` and `/** A value dragged along a bar, its share filled: horizontal (a field with its name inside) or vertical (a tall slider). */` / `class DragValue {` (now exported with a line on the new user), `#app:not(.tablet) :is(.tb-dock, .tb-toast) { display: none; }` (split in two so the dock shows in the ZBrush layout), and wireTablet's last line `if (tablet.enabled) tablet.onToggle(true);` (now the fallback when no layout is set or stored). The shell's return list only gained zbrush.
Checked in a fresh profile under 4x CPU throttling with the ZBrush layout as the default: it opened with the eleven palettes in order, the Tool tray with the SubTool list (Sphere, Cube) and the counts in the title bar; W, E and R picked the gizmo with Move, Scale and Rotate lit, Q returned to Draw; X turned on symmetry; S showed the Draw Size slider at the cursor and Escape closed it; B opened the picker of 54 tools and a click chose Clay and closed it; Zsub set the invert and Zadd cleared it; the Light palette showed only Lighting in the tray, without the SubTool list; Tab closed the tray and the viewport grew from 988 to 1288 pixels; dragging Rotate turned the view (24 percent of the frame changed); the picker switched to the tablet layout (the dock back over the viewport) and to the panel layout; a reload with the default set opened ZBrush, and without it the layout last used. The first look showed the brush picker open at start, its display rule beating the hidden attribute; fixed. Layout shift 0, no console errors. Afterwards: the shelf words and tooltips reached shelfButton through variables, out of the string extractor's sight, and were wrapped in t() at their call sites (43 strings in all); in German, Verschieben broke mid-word in the 52-pixel mode buttons, now 66 pixels wide with the right shelf at 70, and no shelf, swatch or menu item overflows.

### The layouts behave like the apps they follow (pointer schemes, ZBrush pop-ups and keys, Nomad's buttons and taps)
- refers-to: viewport/viewport.ts :: drag (alt, shift, ctrl, moved, pick, free), scheme, holdTool, pickAt, ctrlClick, command, holding, tap, down, move, up; ui/previews.ts (new) :: materialPreview, alphaPreview, strokePreview, alphaAt, hash, image; ui/zbrush-layout.ts :: swatch, openPicker, controlOf, previewOf, brushLetter, toggleQuickMenu, stepSize, togglePopup, key, sync, picker, letters, pickerAnchors, qmenu, qBrushIcon, qmodes, subSlot; ui/tablet-layout.ts :: GLYPHS.nudge, the left strip's Sub, the quick bar's Face Group, the K key; styles/zbrush.css (thumbnails, key badges, the QuickMenu, the SubTool slot); app.ts :: buildShell (the starting layout chosen before the first paint), wireTablet (scheme, holdTool, pickAt, ctrlClick, command)
- kind: rationale
- logged: v0.83.0 · 2026-10-18
At the owner's request (2026-10-18: each layout should work like the app it emulates, with the right icons and capabilities). Sources, in the sidecar's PARITY_RESEARCH 2026-10-18 second addendum: Pixologic's ZBrush Starting Guide (Shift smooths, Ctrl masks, Alt reverses Zadd and Zsub; preview icons open pop-ups of thumbnails; Space or right-click opens the brush settings), Maxon's shortcut sheet (Alt+click selects a SubTool, Ctrl+click blurs the mask on the model and Ctrl+Alt+click sharpens it, Ctrl+click on the background inverts it and Ctrl+drag there clears it, background drag rotates with Shift for 90 degrees and Alt to move and Alt released to scale, B then letters picks a brush, [ and ] step the size, F2 to F6 pop-ups) with Novedge for Shift, and Nomad's own manual (its Getting Started and Interface pages: the left toolbar's Sub button, the bottom bar's Face Group, one finger in empty space rotates, Alt+drag pans and releasing Alt zooms, two-finger tap undoes and three-finger tap redoes, Search on K).
The viewport takes a scheme from the layout: panel (unchanged), nomad (the tablet layout) or zbrush. In zbrush, a main-button press reads Alt, Shift and Ctrl as sculpting modifiers: Shift holds the Smooth tool and Ctrl the Mask tool for the stroke (given back on release), Alt inverts; an Alt or Ctrl press waits to see whether it moves, so a click picks the object under the pointer (Alt) or blurs, sharpens or inverts the mask (Ctrl, by whether the engine's pick hits the model); a drag that misses the model rotates (Shift snaps yaw and pitch to 90 degree steps from the unsnapped turn), moves with Alt, zooms once Alt is let go, and with Ctrl inverts or clears the mask on release. In nomad, Alt+drag moves and releasing Alt zooms, and finger taps of two and three under 300 ms without movement undo and redo. The ZBrush layout's stroke, alpha and material are now preview icons opening pop-ups of thumbnails, as ZBrush's are, each computed from what the window uses (the mesh shader's matcap sum for materials, the engine's alpha generator ported line for line, dabs along a curve for strokes; lit shading's sphere is an approximation and says so); the brush pop-up narrows by letter and badges each brush with its second key (B, S, M picked Smooth); Space opens a QuickMenu with the four icons, both sliders and Zadd and Zsub; F2, F3, F4 and F6 open the pop-ups; [ and ] step the draw size by a twentieth of its range. The tablet layout gains Sub (the invert), Face Group (view.groups) and K for Search. Nudge, the one tool drawn as a letter, has a glyph. The starting layout is now chosen while the shell is built, before the first paint (it was applied after the engine connected, which moved the whole window once: a layout shift of 0.08), and the SubTool list's place in the tray is held from the first paint (a shift of 0.03 when it arrived).
Removed from viewport.ts: the drag type `private drag: { button: number; x: number; y: number; mode: 'camera' | 'stroke' | 'pending' } | null = null;`, `const modified = e.altKey || e.shiftKey;`, `const pending = sculpt && e.pointerType === 'touch';`, `this.drag = { button: e.button, x: e.clientX, y: e.clientY, mode: pending ? 'pending' : sculpt ? 'stroke' : 'camera' };`, `this.pendingStart = pending ? { ray: this.rayAt(e), pressure: this.pressure(e), ctrl: e.ctrlKey || e.metaKey } : null;`, `if (sculpt && !pending) this.beginStroke(this.rayAt(e), this.pressure(e), e.ctrlKey || e.metaKey, this.tilt(e));`, and the release's `if (this.drag?.mode === 'pending' && this.pendingStart) {` / `// A tap: one dab where the finger touched.` / `this.beginStroke(this.pendingStart.ray, this.pendingStart.pressure, this.pendingStart.ctrl, 0);` / `} else if (this.drag?.mode === 'stroke') this.strokes?.end();` (all rewritten around the schemes; the panel scheme behaves as before). Removed from zbrush-layout.ts: the left shelf's `choice` helper (a transparent select over each of stroke, alpha and material, with its three calls `choice(parts.stroke, t('Stroke'));`, `choice(parts.alpha, t('Alpha'));`, `choice(parts.shading, t('Material'));`), the constructor-built brush picker loop (`for (const b of parts.brushButtons) {` ... `this.popup.append(tile);`), `brush.addEventListener('click', () => this.togglePopup());`, `parts.root.append(this.title, this.menu, this.top, this.left, this.right, this.divider, this.popup, this.quick);`, `if (!this.popup.hidden && !this.popup.contains(target) && !brush.contains(target)) this.togglePopup(false);`, `if (inTool && sub.parentElement !== this.parts.panel) {` / `this.trayHead.after(sub);` and `if (e.key === 'Escape' && (!this.popup.hidden || !this.quick.hidden)) {`. Removed from zbrush.css: `.zb-choice-value`, `.zb-choice select`, `#app.zb .tb-dock.zb-in-tray { position: static; width: auto; max-height: 340px; margin-bottom: var(--space-3); box-shadow: none; }` and `.zb-pop[hidden], .zb-quick[hidden] { display: none; }`.
Checked in fresh profiles under 4x CPU throttling (parity.mjs): ZBrush: three thumbnails on the shelf; the material pop-up's seven spheres, Red wax picked; F4's eight alphas, Star picked; B then S narrowed to Smooth, Snake hook, Smudge, Silhouette and Slice curve with keys M, N, U, I and L, and M picked Smooth; Space showed the QuickMenu with its thumbnails; ] ] [ took the draw size from 60 to 75; on a sphere, Shift made a Smooth Stroke, Ctrl a Mask Stroke and Alt an inverted Draw Stroke, the tool given back each time; Alt+click picked the sphere over the active cube; Ctrl+click on the background made Invert Mask and on the sphere Blur Mask; Alt+drag on the background moved then zoomed the view. Nomad: Sub toggled the invert, Face Group the overlay, K opened the command palette; after a stroke the history stood at 27, a two-finger tap (sent through the DevTools touch protocol) took it to 26 and a three-finger tap back to 27. Layout shift 0 in both after the two fixes above, no console errors. The first run's strokes missed because F framed the small cube instead of the sphere (the script's mistake), and its Nomad half hovered where the dock sits.

### Path Render asks for the denoiser
- refers-to: src/app.ts :: the render action (denoise=true); src/engine/service.ts :: the browser engine's /api/engine/view (denoise as a boolean, aperture as a number)
- kind: rationale
- logged: v0.84.0 · 2026-10-18
The engine's path render gained an edge-aware denoiser (native side log, 0.84.0). The window's Path Render keeps 64 samples, so it takes as long as before, and now asks for it: measured against a 512-sample render, 64 samples denoised are closer away from edges than 128 without. The browser engine's view route had passed every query value but the four sizes as a string, so denoise=true reached get_view as "true" and was ignored (as aperture would have been); it now passes denoise as a boolean and aperture as a number. The note keeps its wording, so its 23 translations still hold.
Removed from service.ts: `for (const [k, v] of q) args[k] = ['width', 'height', 'samples', 'bounces'].includes(k) ? Number(v) : v;`; from app.ts: the render URL without `&denoise=true`.

### Bounce light: screen-space global illumination
- refers-to: src/viewport/post.ts :: PostSettings (ssgi, ssgiStrength), NO_POST, anyPost, GI_FS (new), PostFx (gi, bounce, the pass in finish), COMPOSITE_FS (uGi, uGiOn, uGiStrength, the bounce block); src/app.ts :: postGi, postGiStrength (Light panel, Shell, the lighting listeners, setPost); src/i18n/*.json
- kind: rationale
- logged: v0.85.0 · 2026-10-18
DEV_PLAN 11.9's first box, its last part. Light > Bounce light adds one diffuse bounce gathered from the frame, in every shading. The gather follows Mara, McGuire, Nowrouzezahrai and Luebke, "Deep G-Buffers for Stable Global Illumination Approximation" (HPG 2016, section 3.2, read from the Eurographics library's PDF): 16 samples on a 7-turn spiral around the pixel (the paper picks turns from a table by sample count; 7 is our choice), each sample Y lighting the receiver X by its colour times the cosine at X, kept only where w.nX > 0 and w.nY < 0, E = 2/N times the sum. Ritschel, Grosch and Seidel's screen-space directional occlusion (I3D 2009) is the earlier form of the same idea; its dissertation's text of the formula could not be read, so the formula rests on the one paper. Differences from the paper, which uses two depth layers, a G-buffer albedo, a light probe and temporal reuse: one depth layer, so a sample farther than the gather radius (0.3 of the view distance) in view space fades out instead of being trusted; no albedo in the frame, so the receiver's own hue at 0.8 stands in; no probe, so the share of samples that found nothing counts as no light (the confidence M/N folded in), which makes the estimate faint; and no history. The pass runs at half size with the spiral turned by the 4 by 4 interleaved pattern SSAO uses, and the composite gathers 4 by 4 weighted by depth (exp(-|dz| / 0.02 z)) so the bounce stops at outlines. Bounce strength (0 to 400 percent, 200 by default) scales it, as the paper's boost control exaggerates bleeding; at 100 percent the bleed was a few levels, which is right for the estimate but hard to see. The bounce is added in linear light (2.2) before reflections.
Checked in a fresh profile under 4x CPU throttling (gi.mjs): a red sphere and a blue cube on a white floor; in pbr the left half gained r/g/b 8.7/5.1/3.9 at 100 percent, 11.0/6.2/4.6 at 200 and 16.2/8.9/6.6 at 400 on the changed pixels, the right half bluer; in clay the sphere's dark underside took a warm rim from the floor; idle 60 frames a second; CLS 0, no errors, the viewport started. A first run zoomed the camera out (the SSR check's wheel), so the objects were too small to show it; an 8 times debug build showed where the bounce landed before the strength control was added.

### The scene hierarchy in both object lists
- refers-to: src/ui/scene-tree.ts (new) :: treeOrder, folded, objectsUnder, wireTreeDrag; src/ui/scene-dock.ts :: objectRows (kind), collapsed, the Group action, the list's click handler (group rows), patchObjects; src/app.ts :: patchList, objectRow (new), collapsedGroups, the object list's click handler and wireTreeDrag, object.group, object.delete_children, object.unparent; src/ui/menus.ts :: OBJECT_ROW_MENU; src/ui/tablet-layout.ts :: GLYPHS.group_node; src/engine/service.ts :: ObjectSummary.parent, SceneSummary.groups, GroupSummary; src/styles/tablet.css, src/styles/shell.css (depth, hidden rows, group rows, drag marks); src/i18n/*.json
- kind: rationale
- logged: v0.86.0 · 2026-10-18
The engine's new hierarchy (native side log, 0.86.0) in the dock (tablet and ZBrush layouts) and the panel layout's list, the way Nomad Sculpt's manual describes its scene tree. Rows come in tree order, each node's groups then its objects, indented 14 px a level by a --depth custom property; a group row has its own glyph (a dashed empty box, drawn here), its name, how many objects are under it, an eye for all of them and a cross that deletes the group (its children move up). Clicking a group row folds it. Dragging a row onto another row's middle hangs it there; onto a row's top or bottom quarter puts it beside that row, under the same parent, which is how a row comes back to the top in a list with no empty space below it; onto the list's empty space puts it at the top. A mouse drag starts after 6 px; on touch a hold of 420 ms starts it, so a swipe still scrolls, and the list stops scrolling while a drag runs. The release's click is swallowed for one turn so the row is not also selected (a release over another element makes no click, so the swallower does not wait for the next real one). Mod+G groups the active object, Delete With Children and Clear Parent sit in the row menu. Rows stay keyed by id and are only moved, written or hidden where something changed, so nothing redraws.
Removed from app.ts patchList: the loop over next.objects that built each row inline (`row = el('li', 'object', '');` through `this.rows.set(o.id, row);`), now objectRow plus the tree walk; from scene-dock.ts patchObjects: the loop over this.scene.objects; the dock's objectRows type without kind.
Checked in a fresh profile under 4x CPU throttling (tree.mjs), in the dock and then in the panel layout: Mod+G put Hat in a new group (rows Group, Hat indented); Feather dragged onto Body hung under it (into marked), and moving Body moved Feather; clicking the group folded Hat's row and clicking again unfolded it; the group's eye hid Hat; Feather dragged to Body's top quarter came back to the top (beside marked); the group's cross deleted it and Hat moved up; the active object stayed Hat throughout. CLS 0, no errors, the viewport started. The panel run first missed its drags because the rows sit about 12,600 px down the scrolled panel, and its first CLS of 0.0333 came from switching layouts by a scripted click: the .spotlight element moves when the stage changes size, the same before this change, and a real click (input) counts none. The touch long press is not driven by the check.

### The new primitives in the Add panel and menu
- refers-to: src/app.ts :: PRIMITIVES (quad_sphere, uv_sphere, icosahedron), buildShell (the Add grid's classes); src/ui/command-map.ts :: add (quad_sphere, uv_sphere, icosahedron); src/ui/menus.ts :: the Add menu's list; src/styles/shell.css :: .add-grid.shapes; src/i18n/*.json
- kind: rationale
- logged: v0.87.0 · 2026-10-18
Quad Sphere, UV Sphere (in the engine since early on but never in the window) and Icosahedron join the panel layout's Add buttons and the Add menu, beside Sphere. With nine shapes at three a row, Quad Sphere and UV Sphere wrapped and were clipped and Icosahedron overflowed its button, so the grid went to two columns (each 120 px wide at the default size) and its buttons may wrap onto a second line and grow rather than clip, for longer names in other languages.
Removed from app.ts: `const grid = el('div', 'add-grid');` (now with two and shapes).
Checked in a fresh profile under 4x CPU throttling (prims.mjs): each new button made its shape (Quad sphere 3072 triangles, UV sphere 3968, Icosahedron 20 with 20 groups); the Add menu listed Add Sphere, Add Quad Sphere, Add UV Sphere and Add Icosahedron and its Add Icosahedron made one; CLS 0, no errors, the viewport started. addgrid.mjs measured all nine buttons at 120 by 30 px, none overflowing.

### Add Head
- refers-to: src/app.ts :: PRIMITIVES (head); src/ui/command-map.ts :: add.head; src/ui/menus.ts :: the Add menu's list; src/i18n/*.json
- kind: rationale
- logged: v0.88.0 · 2026-10-18
The engine's head primitive (native side log, 0.88.0) joins the Add panel and menu. Its Feminine layer shows in the Layers panel like any sculpt layer, so the blend is that layer's strength; nothing new was needed in the window for it.
Checked in a fresh profile under 4x CPU throttling (headw.mjs): Add Head made a head of 9602 points with the layer Feminine at 0 and no active layer; the Layers panel listed Feminine at 0 percent; layer_set to 1 changed the head in the viewport; a clay stroke on it left the layer's strength at 0 and no layer active; CLS 0, no errors, the viewport started.

### Add Triplanar and Validate Triplanar
- refers-to: src/app.ts :: PRIMITIVES (triplanar), add (the Mask tool and a note after a triplanar), object.triplanar_validate; src/ui/command-map.ts :: add.triplanar; src/ui/menus.ts :: the Add menu, OBJECT, OBJECT_ROW_MENU; src/engine/service.ts :: ObjectSummary.triplanar; src/i18n/*.json
- kind: rationale
- logged: v0.89.0 · 2026-10-18
The engine's triplanar (native side log, 0.89.0) joins the Add panel and menu. After adding one the window picks the Mask tool and says to mask a shape on each plane and then Validate, since Nomad's manual has the Masking tool shape it. Validate Triplanar sits in the Object menu and the object row's menu and is enabled only while the active object reports triplanar (made as one and still three plane grids). Triplanar stays untranslated as Nomad's term, as Zadd and Zsub do.
Checked in a fresh profile under 4x CPU throttling (tri.mjs): Add Triplanar made 12675 points in 3 groups, reported triplanar, showed the note and pressed the Mask tool; a mask stroke up the middle and Object > Validate Triplanar gave a 24096-point solid 1.5 tall (the bump the stroke added) that no longer reports triplanar; undo brought the planes back; on a sphere the item was disabled; CLS 0, no errors, the viewport started.

### Real size and Render size in the File panel
- refers-to: src/app.ts :: FILE_ACTIONS (real_size), buildShell (realSize, realAxis, renderSize and their fields), Shell, the file action handler (real_size), the render action (size and samples); src/ui/command-map.ts :: file.real_size; src/i18n/*.json (the Path rendering note now carries {samples} and {size})
- kind: rationale
- logged: v0.90.0 · 2026-10-18
The engine's real-world scale and 4K renders (native side log, 0.90.0) in the panel layout's File section. Real size (mm) with Real size axis (longest side, height, width, depth) and Set real size: the active object's real size sets the scene's scale, an empty field clears it, and the note says the size and that Print check and STL and 3MF use it. Render size picks Path render's picture: square 768 (as before), 1080p, 1440p, 4K UHD, square 2048 or 4096; larger pictures take fewer samples (64 up to 1.5 megapixels, 32 up to 4, 16 beyond, all denoised) so a 4K render stays near a minute, and the download is named for its size. The Path rendering note's string changed to carry the sample count and size, so its old entry was replaced in place in every table and in fr-CA's overrides.
Removed from app.ts: the render URL with `samples=64` and `width=768&height=768` and the note `this.note('Path rendering 64 samples per pixel; the picture downloads when it is done');`.
Checked in a fresh profile under 4x CPU throttling (realsize.mjs): 120 mm tall on a 2-unit cube set 60 mm per unit and said 120.0 x 120.0 x 120.0 mm; Print check then reported 120.0 mm; an empty field cleared it; 1080p started a path render at 32 samples whose download was render-1920x1080.png; CLS 0, no errors, the viewport started. The check first read the wrong element for the note and was corrected to .panel-note.

### Blender add-on in the File panel and menu
- refers-to: src/app.ts :: FILE_ACTIONS (blender), the file action handler (blender), download (now returns whether it saved); src/ui/command-map.ts :: file.blender_addon; src/ui/menus.ts :: the File menu; src/i18n/*.json
- kind: rationale
- logged: v0.91.0 · 2026-10-18
The live link (native side log, 0.91.0) needs its Blender half installed, so the File panel and menu get Blender add-on, which saves the service's zip (backend side log, 0.91.0) and, once saved, says where Blender installs it (Preferences, Extensions, Install from Disk: the operator's label in Blender 5.2.2's bl_pkg) and that linked objects update here. It needs no object. download returns true once the file is saved, false on an error or a cancelled desktop save dialog, so the note only follows a saved file; the other callers ignore it. Nothing else in the window changes: a push from Blender goes through the dispatch route, bumps the epoch, and the window refreshes as it does for agents. Live Link Read and Live Link Write are the commands' catalogue labels.
Checked in a fresh profile under 4x CPU throttling (blender.mjs): the button saved formsculpt_link-<version>.zip (a zip) and showed the note; a link_push of a tetrahedron appeared in the Objects list as Tetra; a positions-only push moved one vertex as no topology change; a pull at the same revision carried no arrays; CLS 0, no errors, the viewport started.

### File scale, File up axis, Export triangles and Import as one object
- refers-to: src/app.ts :: Shell (fileScale, fileUp, exportTriangles, importMerge), buildShell (the File fields), the export action, uploadChosen, exchangeScale (new); src/engine/service.ts :: ImportOptions (new), uploadFile (options), localFile (export options); src/engine/wasm.ts :: WasmExports.fsc_import_with (new, optional), importFile, exportFile (options); src/i18n/*.json
- kind: rationale
- logged: v0.92.0 · 2026-10-18
The engine's import and export options (native side log, 0.92.0) in the File panel, one set for both ways since they describe the other app: File scale (1 by default; empty or out of range counts as 1), File up axis (Y up for formsculpt and glTF, Z up for Blender), Export triangles and Import as one object. Export adds them to the export route's query; a picked file is uploaded with them. With the browser engine, the same options go to fsc_export as an object and to fsc_import_with; a browser engine built before this release has no fsc_import_with, so importFile falls back to fsc_import without options rather than failing. The up-axis labels name only apps whose axis is sourced (Blender from its own glTF exporter, glTF from its specification).
Removed from app.ts: ``await this.download(`/api/engine/export?format=${encodeURIComponent(format)}`, `formsculpt.${format}`);`` and `const reply = await uploadFile<unknown>(file, file.name);`; from service.ts `export async function uploadFile<T>(file: Blob, name: string): Promise<Reply<T>> {` and the bare `/api/engine/import` fetch; from wasm.ts the two-argument importFile and exportFile.
Checked in a fresh profile under 4x CPU throttling (exchange.mjs): a 2 by 6 by 2 box exported as OBJ at File scale 2, Z up and triangles came out 4 by 4 by 12; that file imported at 0.5, Z up, as one object, stood 2 by 6 by 2 again; CLS 0, no errors, the viewport started. The browser engine was checked in Node with the same options.

### Focal Shift and Rgb Intensity
- refers-to: src/app.ts :: Shell (paintStrength, focalShift), buildShell (Paint strength and Focal shift fields), strokeOptions (focal_shift), brushState (the Paint brush's strength), the brush buttons (the Paint brush takes over Strength), mirror (new), sculptStrength, switchingBrush; src/ui/zbrush-layout.ts :: ZBrushParts (paintStrength, focalShift), the top shelf and QuickMenu sliders, key (O and I), openQuick's doc; src/styles/zbrush.css :: .zb-sliders (two by two), .zb-field .tb-num, the narrow-window rule; src/i18n/*.json
- kind: rationale
- logged: v0.93.0 · 2026-10-18
ZBrush's top shelf has Draw Size, Focal Shift, Z Intensity and Rgb Intensity (the ZBrush Starting Guide's list) with S, O, U and I to open each at the cursor (Maxon's shortcut sheet, cross-checked with Domestika's list, from the 0.82.0 research). Both are now there and work: Focal Shift (-100 to 100) goes to every stroke as focal_shift (native side log, 0.93.0) and sits under Falloff in the panel layout; Rgb Intensity is the Paint brush's own strength (Maxon's MRGB page: Intensity "defines intensity for selected MRGB channels"), a Paint strength field in the panel layout. So the other layouts' single Strength slider still paints, it shows and sets the paint strength while the Paint brush is in hand and gives the sculpting strength back when another brush is picked (or that brush's own when Shared radius is off); a flag set during the brush change keeps the two sliders from mirroring the swap. One difference from ZBrush remains: in the ZBrush layout with the Paint brush in hand, Z Intensity shows the paint strength too, since it is the same slider underneath. The shelf's sliders now sit two by two with narrower value boxes, and under 1280 pixels the mode buttons narrow to 52 so all four names show; a first one-column version clipped two of them and a narrower name padding misaligned the name's second copy inside the fill, both seen in screenshots and undone.
Removed: in zbrush.css `.zb-sliders { flex-direction: column; align-items: stretch; gap: 4px; width: 230px; }`; in app.ts `strength: Number(s.strength.value) / 100,`; in zbrush-layout.ts the two-slider shelf and QuickMenu (`this.sliders.push(size, intensity); sliders.append(size.node, intensity.node);`, `this.sliders.push(qSize, qIntensity);`, `this.qmenu.append(qRow, qSize.node, qIntensity.node, qZ);`).
Checked in a fresh profile under 4x CPU throttling (zbfocal.mjs): the shelf and the QuickMenu list Draw Size, Focal Shift, Z Intensity and Rgb Intensity; O and I open Focal Shift and Rgb Intensity at the cursor and arrow keys move them; with Focal shift -100, Strength 80 and Paint strength 20 a sculpt stroke sent strength 0.8 and focal_shift -100 and a Rgb stroke strength 0.2; with the Paint brush in hand Strength showed 20 and moving it to 35 moved Paint strength; Q back to Draw gave Strength 80 and a stroke at 0.8; CLS 0, no errors, the viewport started. Screenshots of the shelf at 1440 and 1100 pixels: no overflow, all four names whole.

### LightBox
- refers-to: src/ui/zbrush-layout.ts :: LightBoxShelf, LightBoxProjects, PRIMITIVE_ICONS, primitiveIcon (new), ZBrushParts.addButtons, ZBrushLayout.projects, buildLightBox, toggleLightBox, lbTile, showShelf, fillProjects (new), the top shelf's utilities group, key (comma, Escape); src/engine/service.ts :: LightBoxProject, lightboxCall, lightboxProjects, lightboxSave, lightboxOpen, lightboxPreview (new); src/app.ts :: the ZBrush layout's parts (addButtons) and projects wiring; src/styles/zbrush.css :: .zb-lightbox and its parts; src/i18n/*.json
- kind: rationale
- logged: v0.94.0 · 2026-10-18
ZBrush's LightBox in the ZBrush layout, from Pixologic and Maxon's own documents (one vendor line, flagged): the Starting Guide calls it "your content library", lists it among the top shelf's utilities with Projection Master and Quicksketch, and opens items with a double click (DefaultSphere.ZBP from its Project section, alphas from its Alpha section); Maxon's shortcut sheet gives comma to show or hide it and a double click on a thumbnail to load the selected item. Here it lies over the bottom of the canvas, in the canvas's own grid cell, so opening it moves nothing. Its shelves are Projects (saved projects with pictures, through the service's new routes, backend side log 0.94.0, with a name field and Save to LightBox), Tool (the primitives, each with its own line drawing), Brush, Stroke, Alpha and Material (the same thumbnails as the shelf pop-ups). A click selects a tile, a double click or Enter loads it: a project opens and is framed, a primitive is added, a brush is picked, a stroke, alpha or material is set. Comma or the LightBox button on the top shelf toggles it; Escape closes it. The tab reads Projects, not ZBrush's Project, because the window already has Project as a verb, translated as one. The browser engine has no service, so the Projects shelf says it needs one.
Checked in a fresh profile under 4x CPU throttling (lightbox.mjs): comma opened it on Projects with the button pressed and the canvas the same height; a torus saved as "LightBox torus" listed with its 160-pixel picture; after a new scene a click selected the tile without opening it and a double click opened the torus with the note; Tool 11, Brush 54, Stroke 3, Alpha 8 and Material 7 tiles; a double click on the third alpha set Noise; Enter on Clay picked Clay; a double click on Sphere added one; Escape and the button closed and opened it; CLS 0, no errors, the viewport started. The Tool shelf first showed one fallback icon on every tile and was given a drawing per primitive after the screenshot.

### Textures in the ZBrush layout, and Z Intensity kept apart while painting
- refers-to: src/ui/zbrush-layout.ts :: ZBrushTextures (new), ZBrushLayout.textures, textureSwatch, texturePicture (new), openPicker (texture), showShelf (texture), the LightBox shelves (Texture), key (F5), ZBrushParts.strength (now Z Intensity); src/ui/spotlight.ts :: SpotlightDial.pictures (new); src/app.ts :: Shell.sculptStrength (new, not shown in the panel), the ZBrush parts (strength is sculptStrength), the strength mirrors and the brush change, zb.textures; src/styles/zbrush.css :: img.zb-tex; src/i18n/*.json
- kind: rationale
- logged: v0.95.0 · 2026-10-18
The Starting Guide lists the left shelf as brush, stroke, alpha, texture, material and colour, Maxon's shortcut sheet gives F5 for textures (single source) and says LightBox loads textures and alphas into Spotlight. formsculpt's textures are the images Spotlight holds, so the left shelf gains a Texture swatch between Alpha and Material showing the active one (an empty frame before any), F5 or a click opens its pop-up (Load image, then every image; a click makes one active), and LightBox gains a Texture shelf (Load image, then every image; a double click makes one active). Load image opens the panel's Spotlight file picker, so a loaded image lands in Spotlight as it would from the panel. An open Texture shelf follows images loaded or removed elsewhere through the layout's 250 ms sync. SpotlightDial.pictures gives the held images with their already-decoded pictures, so nothing is fetched twice; it is not called images because the dial already has an images getter.
The 0.93.0 gap is closed: Z Intensity is now its own input (sculptStrength, kept by the app and not shown in the panel) that follows Strength while a sculpting brush is in hand and keeps its value while the Paint brush is, so in the ZBrush layout Z Intensity and Rgb Intensity stay apart; leaving the Paint brush gives Strength the Z Intensity value back (or the next brush's own, with Shared radius off, which then becomes Z Intensity). Removed from app.ts: `private sculptStrength = '50';`, `this.sculptStrength = shell.strength.value;` and `shell.strength.value = this.sculptStrength;` with its dispatch; the ZBrush parts' `strength,`.
Checked in a fresh profile under 4x CPU throttling (zbtex.mjs): the left shelf reads Draw, Stroke, Alpha, Texture, Material, Colour; two images loaded by an agent showed in the swatch (Blue, the last, active); F5 listed Load image, Red, Blue (active); a click on Red made it active in the engine and the swatch; LightBox's Texture shelf listed the same and a double click made Blue active; its Load image opened the file chooser and a third image arrived in Spotlight and on the shelf; with Strength 80 on Draw, Z Intensity read 80; on Rgb, Strength showed the paint value 50 and Z Intensity stayed 80; Strength 30 moved Rgb Intensity only; U and six steps down set Z Intensity 74 while painting with Rgb Intensity still 30; back on Draw, Strength read 74; CLS 0, no errors, the viewport started. The Load image tiles first drew the fallback icon (the tablet glyphs have no open) and were given the folder glyph after the screenshot. The check moves the pointer to a free corner because the Spotlight images it loads sit over the canvas.

### Nomad's nav cube drag and home view, and its gesture options
- refers-to: src/ui/tablet-layout.ts :: GLYPHS.frame (new), TabletLayout.orbit (new), the view icons (frame, home), the cube's drag; src/viewport/viewport.ts :: three, fingerSmooths, threeFinger, threeMid (new), down (a third finger, Finger always smooths), move (the three-finger drag), up (release of a held tool when a pinch or tap took over), home, orbit (new); src/viewport/camera.ts :: OrbitCamera.home (new); src/app.ts :: Shell (fingerSmooths, threeVertical, threeHorizontal), the View fields, view.home, homeView (new), the gesture wiring (nudge, three); src/styles/tablet.css :: .tb-cube (touch-action, cursor); src/i18n/*.json
- kind: rationale
- logged: v0.96.0 · 2026-10-18
Nomad Sculpt's manual (its own pages, one publisher): the cube "will jump the view to the tapped side", "Dragging the cube will rotate", and small icons beside it "frame the current object, or reset to the default home view" (Getting started); its Interface page lists "Finger always smooths" and three-finger shortcuts, Rotate lighting, Tool Radius and Tool Intensity, on vertical and horizontal drags, one turned off when the same is chosen twice. The tablet layout's cube already jumped to a tapped side; it now turns the view when dragged (past four pixels, the pointer captured only then, since a capture taken on the press sends a tap's click to the cube instead of the side, which the first check caught), and the click a drag ends in is swallowed. Its frame icon gets a frame glyph and a new Home view icon runs view.home: the camera's opening turn and tilt, upright, framing every shown object. The panel's View fields gain Finger always smooths (a finger's stroke holds Smooth like ZBrush's Shift, released once every finger is up, also when a pinch or a two-finger tap took over) and Three fingers up and down / side to side (Nothing, Tool radius, Tool intensity, Rotate lighting, which turns the environment and the key light together); choosing one for both turns the other to Nothing. The third finger ends a pinch and starts the drag; a three-finger tap still redoes. Nomad's one-tap mask shortcuts (tap the background to invert, a masked area to blur, an unmasked one to sharpen) need a hit test against the mask and are left for later.
Removed from tablet-layout.ts: `cmd('home', t('Frame active object'), 'view.frame', this.views, 'tb-small');` (the frame icon drew the home glyph).
Checked with touch emulation in a fresh profile under 4x CPU throttling (nomadnav.mjs): the cube sat with Frame active object and Home view beside it; a tap on Front gave rotateX(0) rotateY(0); a drag turned it to about (-9, 28) degrees; Home view went back to (-20, 30); three fingers up 80 pixels took Radius 60 to 108, right 80 took Strength 50 to 74, and with Rotate lighting side to side, 60 pixels turned the environment 0 to 24; choosing Rotate lighting for up and down set side to side to Nothing; with Finger always smooths a one-finger drag sent a smooth stroke and the tool was Draw again after; CLS 0, no errors, the viewport started.

### Nomad's one-tap mask shortcuts
- refers-to: src/viewport/viewport.ts :: tapsMask, maskTap (new), down (a press held pending while they apply), up (a tap goes to maskTap); src/app.ts :: Shell.oneTapMask (new), the View fields (One tap mask shortcuts), the viewport's tapsMask and maskTap wiring; src/i18n/*.json
- kind: rationale
- logged: v0.97.0 · 2026-10-18
Nomad Sculpt's manual (its own Interface and Tools pages, one publisher, flagged): under Mask, "One tap shortcuts - Enable the following one tap shortcuts without having to hold the mask button": tap the background to invert the mask, a masked area to blur it, an unmasked area to sharpen it; the Tools page gives the same three gestures for holding the quick-mask button. The page does not say whether the option starts on, so here it starts off. The panel's View fields gain One tap mask shortcuts; with it on and the Mask tool in hand, a press is held pending as a touch press is, and if it ends as a tap (no drag) the app picks under it (pick now reports the mask there, native side log 0.97.0): no hit runs mask.invert on the active object, a hit at mask 0.5 or more runs mask_blur on the tapped object, below that mask_sharpen. A drag still paints the mask, with pen, mouse or finger. The label says mask shortcuts because Nomad's Hide tool has its own One tap shortcuts (tap a face group to hide it, empty space to invert), which are not built; this is the 0.96.0 gap closed.
Checked with touch emulation in a fresh profile under 4x CPU throttling (onetap.mjs): the option was there and off; a sphere masked on its right half, Front view, Mask tool, option on; a tap on the background inverted it (left 1, right 0); a tap on the masked left blurred it (samples partly masked across the edge 3 to 9, no stroke sent); a tap on the unmasked right sharpened it (9 to 3, no stroke sent); a finger drag then sent a mask stroke; CLS 0, no errors, the viewport started.

### Nomad's one-tap hide shortcuts
- refers-to: src/app.ts :: Shell.oneTapHide (new), the View fields (One tap hide shortcuts), the shape tools' begin (the press's ray kept on the shape), shapeEnd (a tap with Selection action Hide), hideTap (new), clickTool (Hide group's empty-space tap); src/i18n/*.json
- kind: rationale
- logged: v0.98.0 · 2026-10-19
Nomad Sculpt's manual (its own Interface and Tools pages, one publisher, flagged): the Interface page's Hide section says "One tap shortcuts will enable the following shortcuts with the hide tool": tap on a face group to hide it, tap in empty space to invert the hidden polygons; the Tools page says Nomad's Hide tool hides "with shapes instead of a brush, via Lasso, Polygon, Line, Rect and Ellipse", that "tapping on a facegroup will hide the entire facegroup", and that its Invert swaps the hidden and unhidden parts (the empty-space invert is on the Interface page only). formsculpt's counterpart of that shape tool is a selection tool (Box mask, Lasso mask) with Selection action Hide, so the panel's View fields gain One tap hide shortcuts (off at first, as the manual does not say): with it on and such a tool set to Hide, a press that ends without moving four pixels from its first point is a tap; it picks under the press (hidden faces cannot be picked, so a tap goes through a hidden face to what is behind): a hit hides that face group of the tapped object, no hit inverts what the active object hides. The Hide group click tool already hid a tapped group; with the option on its empty-space tap inverts too, where it used to say to click on the active object. Drawn shapes still hide as before.
Checked with touch emulation in a fresh profile under 4x CPU throttling (hidetap.mjs): a cube of 3072 triangles in 6 face groups, Front view, Lasso mask set to Hide; the option was there and off, and a tap hid nothing; with it on, a tap on the cube hid the front group (512); a tap on empty space inverted (2560 of 3072); with Hide group, a tap on empty space inverted back (512); a drawn lasso hid its shape (79); CLS 0, no errors, the viewport started. A first run with a cube of size 2 tapped what it took for empty space but was the cube's back face seen through the hidden front, which hid a second group: the check uses the default size.

### GoF in the File panel
- refers-to: src/app.ts :: FILE_ACTIONS (gof), Shell.gofTarget (new), the File fields (GoF target), fileAction (gof), gofOut (new); src/ui/command-map.ts :: PANEL_CMDS.file.gof (file.gof, Send with GoF); src/ui/menus.ts :: the File menu (file.gof); src/i18n/*.json
- kind: rationale
- logged: v0.99.0 · 2026-10-19
The File panel gains GoF target (Blender, Unreal Engine, Unity, FormSurface, Substance 3D Painter, Any app (OBJ)) and Send with GoF, also in the File menu. It runs gof_send (native side log, 0.99.0) for the active object; for FormSurface it then asks the service to hand the GLB over (backend side log, 0.99.0) and says whether FormSurface loaded it or needs Agent link turned on there. A file that returns starts the same three-second bridge sync Bridge to app uses. The panel command is file.gof, not the engine's file.gof_send, because the engine command needs a target the panel supplies.
Checked in a fresh profile under 4x CPU throttling with FormSurface 0.56.1's own service running from the owner's zip (gof.mjs): six targets listed; Unity wrote Sphere.fbx and said where; FormSurface wrote Sphere.glb, copied it into FormSurface's meshes folder and said to turn on Agent link (no editor was linked); /api/gof listed both and FormSurface 0.56.1 unlinked; a cube saved over Sphere.glb came back into the sphere's object on its own (10,242 to 1,538 vertices); CLS 0, no errors, the viewport started. The first run found no send: the panel's buttons are wired through PANEL_CMDS, which had no file.gof yet.
Revised at v1.0.0 · 2026-10-19: gofOut reads the route's new running flag (backend side log, 1.0.0) and with FormSurface stopped says "Sent with GoF; FormSurface is not running, so the file waits in the GoF folder" instead of an error, which had shown as a console error and a wrapped note (CLS 0.0041) in 1.0.0's first suite; one string in 23 tables (1355).

### From FormSurface
- refers-to: src/app.ts :: FILE_ACTIONS (gof_back), fileAction (gof_back), gofBack (new); src/ui/command-map.ts :: PANEL_CMDS.file.gof_back (file.gof_back, Paint from FormSurface); src/ui/menus.ts :: the File menu; src/i18n/*.json
- kind: rationale
- logged: v1.1.0 · 2026-10-19
File gains From FormSurface (Paint from FormSurface in the menu and palette): it asks the service to bring FormSurface's exported maps for the active object into its paint (backend side log, 1.1.0) and says what happened: paint brought back (the view refreshed), nothing exported yet (export with the Blender template in FormSurface), or FormSurface not running. 5 strings in 23 tables (1360).
Checked in a fresh profile under 4x CPU throttling with FormSurface 0.56.1's service running (fsback.mjs): a box-projected plane named Window plane; before any export the note said to export with the Blender template; with an orange Window_plane_BaseColor.png where FormSurface writes it, the note said the paint came back; CLS 0, no errors, the viewport started. A first run read only .message and saw no note; the check reads the page's text as gof.mjs does.

### GoF for Unreal and GoF for Unity
- refers-to: src/app.ts :: FILE_ACTIONS (gof_unreal, gof_unity), fileAction (their downloads); src/ui/command-map.ts :: PANEL_CMDS.file (Get GoF for Unreal, Get GoF for Unity); src/ui/menus.ts :: the File menu; src/i18n/*.json
- kind: rationale
- logged: v1.3.0 · 2026-10-19
File gains GoF for Unreal and GoF for Unity, beside Blender add-on: each downloads its receiver's zip from the service (backend side log, 1.3.0) and says where it goes (Content/Python into the Unreal project then a restart; the Editor folder into the Unity project). 6 strings in 23 tables (1366).
Checked in a fresh profile under 4x CPU throttling (gofrecv.mjs): GoF for Unreal saved formsculpt_gof_unreal-1.2.0.zip (3068 bytes) and GoF for Unity formsculpt_gof_unity-1.2.0.zip (2766 bytes), each with its note; CLS 0, no errors, the viewport started.

### Smooth shading in the viewport
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS (uFlat, the faceted normal), GlRenderer.smoothShading, smoothOf, setSmooth, flat (new), the mesh draw loop (uFlat per object); src/app.ts :: Shell (smoothShading, objectSmooth), the View fields (Smooth shading), the paint fields (Object smooth shading), their change handlers, the scene patch (setSmooth per object, the active object's setting shown); src/engine/service.ts :: the object material (smooth_shading); src/i18n/*.json
- kind: rationale
- logged: v1.4.0 · 2026-10-19
The window side of the engine's smooth shading (native side log, 1.4.0), after Nomad's two settings. The View section gains Smooth shading (on), the global one; the paint section, beside Material type, gains Object smooth shading (Auto, On, Off), which sets the active object's through set_material. The mesh shader takes uFlat per object and, where set, shades with the normal of the face the pixel lies on, from the screen-space change of its view position (normalize(cross(dFdx(vViewPos), dFdy(vViewPos)))), then faces it to the viewer as it already did, so no vertex data changes and faceted costs nothing to switch.
Checked in a fresh profile under 4x CPU throttling (smoothshade.mjs, counted by smoothcount.py): a new icosahedron showed Object smooth shading Off and drew faceted (10 distinct colours in the middle of the shape), On drew smooth (340), Auto followed the view (340), and Smooth shading off in View made it faceted again (10); the engine held auto after; CLS 0, no errors, the viewport started. 3 strings in 23 tables, plus Auto and On (1370).

### Reordering rows by drag
- refers-to: src/ui/scene-tree.ts :: siblingBefore (new), wireTreeDrag (above or below, before passed to drop); src/ui/scene-dock.ts :: the dock's drop (before); src/app.ts :: the panel list's drop (before); src/styles/shell.css, src/styles/tablet.css :: data-drop above and below (were beside)
- kind: rationale
- logged: v1.5.0 · 2026-10-19
The window side of set_parent's before (native side log, 1.5.0) in both object lists. A row dropped on another row's top quarter now goes just above it and on its bottom quarter just below it (the mark is a line at the row's top or bottom), under that row's parent as before; the middle still hangs it inside. siblingBefore works the before out from the rows themselves (they carry id, kind and parent and sit in tree order): the next sibling of the same kind, or last; beside a row of the other kind an object goes first among the objects and a group last among the groups, as groups always list first. A drop into a row or onto empty space sends no before, so parenting alone leaves the order. No strings changed.
Checked in a fresh profile under 4x CPU throttling (reorder.mjs), in the dock and then in the panel layout's list: Charlie dropped on Alpha's top quarter (marked above) gave Charlie, Alpha, Bravo in the engine and the rows; on Bravo's bottom quarter (marked below) Alpha, Bravo, Charlie; Ctrl+Z and Ctrl+Shift+Z over the canvas went back and forth with the rows following; nobody was parented; CLS 0, no errors, the viewport started. A first version undid through the API, which moves rows with no input, and the layout-shift measure counted 0.0019 against it; a person undoes from the keyboard or a button, so the check does too.

### The gizmo on a group
- refers-to: src/app.ts :: groupPick, selectedGroup, selectGroup, gizmoSubject (new), selectObject (hands the gizmo back), the panel list's click (group rows select first, then fold), patchList (aria-current on group rows; object rows only with no group selected), handleTool, gizmoEnd, drawTools, applyTypedTransform, grabsModified, the Pin gizmo change (all take gizmoSubject in place of activeObject), the SceneDock hooks; src/ui/scene-dock.ts :: DockHooks (selectedGroup, selectGroup), the row click, the patch (aria-current)
- kind: rationale
- logged: v1.6.0 · 2026-10-19
Nomad Sculpt's scene page has many objects placed under a group and the group then moved, turned and scaled with the gizmo. The engine already moved everything under a group when transform_object is given its id; the window had no way to aim the gizmo at one. A click on a group's row in either list now selects the group (the row is marked current and no object row is); a second click on the selected group folds or unfolds it, as one click did before. While a group is selected the gizmo, the typed transform and Pin gizmo work on a stand-in for it, gizmoSubject: bounds that hold every visible object under the group, the group's id, and the objects that move, each of which gets the live preview matrix during a drag. A group always sends the pivot the gizmo showed, because the engine's own group centre counts hidden objects, which the gizmo leaves out. With an object active, members now include the objects hanging under it, which the engine was already moving, so their preview follows too. Choosing an object (its row, a click in the view, an outline row) clears the group; undo does not, though it can change the active object. The lattice stays on the active object. No strings changed.
Checked in a fresh profile under 4x CPU throttling (groupgizmo.mjs), in the dock and then the panel layout's list: Alpha and Bravo under the group Pair, Charlie outside; a click on Pair marked it current and Charlie not; a drag along the gizmo's x arrow moved Alpha and Bravo by the same amount (0.432 in the dock, 0.467 in the panel) and Charlie not at all, as one Transform step; Ctrl+Z over the canvas put both back and Pair stayed selected; a second click folded Pair and a third unfolded it; a click on Charlie handed the gizmo back; CLS 0, no errors, the viewport started. A first version cleared the group whenever the active object changed, and undo changes it, so the selection went after Ctrl+Z; tree.mjs's fold step now clicks once more to select first.

### Instance, Un-instance and Sync Instances in the menus
- refers-to: src/app.ts :: the window commands object.instance, object.uninstance (enabled for a linked copy), object.sync_instances (enabled when the active object has other instances and children), the object list's contextmenu (selectObject, so a selected group is handed back); src/ui/menus.ts :: OBJECT_ROW_MENU, OBJECT; src/i18n/*.json
- kind: rationale
- logged: v1.7.0 · 2026-10-19
The window side of the engine's instances (native side log, 1.7.0). The three commands sit after Duplicate in the object row's menu and the Object menu, named as Nomad's Scene page names them. Un-instance and Sync are greyed when they would be refused, from instance_of and parent in the scene summary. The row menu now selects through selectObject, which also clears a group the gizmo was on. 3 strings in 23 tables (1373).
Checked in a fresh profile under 4x CPU throttling (instances.mjs, panel layout, real right clicks on the rows): Instance on Pot made Pot 2 linked to it; moved aside it stayed linked; Sync Instances (now in the menu) put Lid 2 under Pot 2, linked to Lid and offset from Pot 2 as Lid is from Pot, with its row shown; Ctrl+Z and Ctrl+Shift+Z took it away and back; Un-instance (now in the menu) unlinked Pot 2, after which Pot's menu showed Un-instance and Sync greyed; CLS 0, no errors, the viewport started. The first reading of the menu found nothing because it opens after the select round trip; the check now waits for it.

### Live Triplanar and the plane lock
- refers-to: src/app.ts :: TRIPLANAR_PREVIEW (new), updateTriplanar, onTriplanar, triplanarKey, triplanarShown (new), apply (keeps the preview's mesh), the stroke options (protect_group on a triplanar); src/engine/service.ts :: fetchTriplanarPreview (new); src/engine/wasm.ts :: fsc_triplanar_preview, triplanarPreview (new)
- kind: rationale
- logged: v1.9.0 · 2026-10-19
Both of 0.89.0's open items. While the active object is a shown triplanar, apply asks for its solid at 64 cells (native and backend side logs, 1.9.0) whenever its revision changes, so after every mask stroke, fill, clear or undo, and draws it under renderer id -1 (Live boolean's result is 0) see-through (the dithered blend at 0.45) so the masks on the planes inside stay in view. Each revision is asked for once: a refusal (a plane with nothing masked) is remembered until the masks change, and the preview goes as soon as another object is active. The browser engine has the same call. Nomad's manual says "For now there is no option to 'lock' the painting on a single plane"; here a stroke on a triplanar always sends protect_group, which keeps it to the face group, so the plane, under its first dab, so masking near where the planes cross no longer spills onto the others. No strings changed: the existing note after Add Triplanar still reads right.
Checked in a fresh profile under 4x CPU throttling (trilive.mjs, panel layout): the starting discs drew a preview on load (200); mask_clear gave 204 and nothing drawn; a mouse mask stroke in the front view across the middle masked 229 points and the side plane stayed empty; masking the side and top drew the solid again (200); Ctrl+Z redrew it (204, the top plane empty again); with a sphere active no preview was asked for; CLS 0, no errors, the viewport started. The first version asked again on every refresh after a refusal (two 204s for one undo); it now asks once per revision.

### Bounce light at the frame's edges
- refers-to: src/viewport/post.ts :: GI_FS (outside, the renormalisation after the gather)
- kind: rationale
- logged: v1.11.0 · 2026-10-19
Left open at 0.85.0: the gather had no probe, so a sample that found nothing counted as no light and the estimate was faint, worst at the frame's edges, where much of the spiral falls outside the frame. Mara et al. (HPG 2016, section 3.2, the Eurographics PDF read again) normalise the gather by the samples it accepted (E = 2 pi / M times the sum, eq. 4) and blend toward static probes or a coarser solution by the confidence M/N during final shading. formsculpt's base shading already carries the environment's light everywhere, which is what that blend falls back to, so adding probe light again would count it twice; what was missing is the normalisation for samples that could not be read at all. The sum is now taken over the samples inside the frame (scaled by N over their count), so a pixel near an edge is no longer judged on samples it never looked at; under 4 inside, nothing is filled. Samples on the backdrop and samples the facing tests reject still count as no light, as before, so the bounce in the middle of the frame is unchanged.
A first try filled outside samples with the frame's average colour at an average sample's share, as a probe; the edges then took 3.3 times the middle's bounce (floor pixels, whose samples on their own plane are rejected, were given light no in-frame sample gave them), so it was dropped. Checked in a fresh profile under 4x CPU throttling (giedge.mjs, gi.mjs's red sphere, blue cube and white floor, Bounce light on against off): the bounce added on the outer twelfth of the frame went from 0.61 to 0.93 levels (r+g+b) while the middle half stayed at 3.04; CLS 0, no errors.

### Clay strips in the tool lists
- refers-to: src/app.ts :: BRUSHES (clay_strips); src/ui/menus.ts :: the Tool menu; src/ui/tablet-layout.ts :: the brush icons (clay_strips); src/i18n/*.json
- kind: rationale
- logged: v1.12.0 · 2026-10-19
The engine's Clay Strips brush (native side log, 1.12.0) after Clay in the tool lists and the Tool menu, with an icon of flat strips in the tablet layout's set. Delete Edge Loop reaches the command palette from the catalogue as every engine command does. 2 strings in 23 tables (1375).
Checked in a fresh profile under 4x CPU throttling (claystrips.mjs, panel layout): the Clay strips button was shown and pressed, a mouse stroke across a sphere changed it (revision 1 to 2), Delete Edge Loop is in the catalogue the palette reads; CLS 0, no errors.

### Local symmetry and Keep hard edges
- refers-to: src/app.ts :: Shell (symLocal, voxelSharp), the brush fields (Local symmetry after Mirror X), the topology fields (Keep hard edges (degrees) after Thicken thin parts), brushState's symmetry (local), the remesh_voxel call (keep_sharp), the command sculpt.symmetry_local, PRESET_FIELDS (symLocal); src/i18n/*.json
- kind: rationale
- logged: v1.13.0 · 2026-10-19
The window side of the engine's local symmetry and keep-sharp remesh (native side log, 1.13.0). Local symmetry is a checkbox after Mirror X and a palette toggle, kept in tool presets; the brush settings send symmetry.local only when it is on, so live strokes and sculpt_stroke alike mirror about the object's centre. Keep hard edges (degrees) sits with Voxel resolution and Thicken thin parts; 0 sends nothing. 2 strings in 23 tables (1377).
Checked in a fresh profile under 4x CPU throttling (symlocal.mjs, panel layout): a sphere moved to x 3 (made before the page loads), front view, F to frame, Draw, Mirror X and Local symmetry ticked by clicks; a mouse stroke on its right moved 52 points right of x 3 (mean 3.265) and 52 left of it (mean 2.735); a cube remeshed from the Voxel button with Keep hard edges 30 kept its corners (0.0000); CLS 0, no errors.

### Claude Code as formlit has it, in every layout
- refers-to: src/ui/tablet-layout.ts :: glyph (falls back to glyphBody), the top right bar (Claude, Chat); src/ui/zbrush-layout.ts :: the title strip (zb-title-tools); src/ui/icons.ts :: glyphBody (new); src/ui/app-dialogs.ts :: ChoiceDialog (new); src/ui/chat-pane.ts :: adopt (the picker); src/ui/menus.ts :: HELP; src/styles/zbrush.css :: zb-title-tool
- kind: rationale
- logged: v1.14.0 · 2026-10-19
The owner asked for the integration to match formlit's (its v0.18.0 changelog: the three-star sparkle is gone, Claude Code and the Ask line use a robot head, Chat a speech bubble with the same eyes) and banned the sparkle app wide. formsculpt never had one: no tracked file, no glyph among the 156 inline icons, the favicon or the desktop icons, and no commit in its history drew it, and the dock already used formlit's two shapes. What differed was reach and the picker. formlit's title bar always shows Claude Code; here the app bar is hidden in the tablet and ZBrush layouts, so neither showed a way in but the shortcut. The tablet layout's top right bar now carries Claude and Chat after Invert (its glyph set falls back to icons.ts, so the shapes are formlit's, drawn at the bar's stroke), and the ZBrush layout's title strip carries Claude Code, Chat and Terminal before the layout presets, as formlit's title bar does. Help lists Chat and Claude Code as formlit's Help does. Chat's From Claude Code... took the newest other conversation without asking; it now opens formlit's picker: each conversation by date and first message (Untitled when there is none), this chat marked, the newest other one chosen, Continue Here or Cancel. Claude Code keeps conversations per working folder as JSONL under ~/.claude/projects, the folder named by the path with every non-alphanumeric character turned into a hyphen, and its own picker lists them by title and time since last activity (Claude Code docs, Manage sessions; How Claude Code works); chat.sessions already reads them that way. The docs add that a converted name over 200 characters is cut and hashed, which chat.sessions does not do; the default agent folder is far shorter, so it is left as a note. formlit's chat bar buttons are a small size (24 px); formsculpt's are already 22 px, so they are unchanged.
Checked in a fresh profile per layout under 4x CPU throttling (agentbtns.mjs, panel, tablet and ZBrush layouts, the conversation list stubbed in the page so no real history is read): one visible Claude Code and one Chat button in each (the app bar, the tablet's top right bar, the ZBrush title strip), robot head and speech bubble, enabled, titled Claude Code (Shift+Ctrl+J); no sparkle path or star character in any page; Help lists Chat with Claude and Claude Code; each layout's Chat button opened the Chat tab, From Claude Code... showed three conversations (this chat marked, Untitled for the one without a first message, the newest other chosen, focused), choosing the oldest and Continue Here sent that id, Escape sent nothing; each layout's Claude Code button opened a Claude Code tab; the tablet's two top bars stay apart at 1024 px (31 px); CLS 0, no errors.

### App icon: the owner's planar bust in the family colours
- refers-to: public/favicon.svg; public/splash.html :: the box's image; public/splash-icon.png (new); ../src-tauri/icons/*; ../assets/formsculpt_icon.png, formsculpt_icon_macos.png, formsculpt_folder_icon.png; ../assets/icon_src/ (new)
- kind: rationale
- logged: v1.14.1 · 2026-10-20
The orange line head became the owner's own low-poly planar female bust render (assets/icon_src/formsculpt_bust_source.png), used as is at their request after several generated heads were rejected. It is cut from its grey studio background (rembg, isnet-general-use), recoloured as a gradient map in the family paint (blue, violet, pink, amber running diagonally from the base to the crown) with the render's own light and shadow kept on every plane, and set on the family tile at about 84 percent of its height, centred vertically and a little left of centre at the owner's request, with bloom, rim and a drop shadow. A version with sculpting tools on the floor beside it was tried and dropped at the owner's request. The macOS .icns uses the 824 px tile inside a 1024 canvas with a 100 px margin; .ico, the PNGs and the Square*Logo set stay full bleed. The favicon carries a 192 px PNG of the same icon as a data URI. The splash shows public/splash-icon.png (144 px, drawn at 72 with width and height set so nothing shifts) beside it in the dist, and its svg rule went with the svg; the pack inlined that PNG as a 35 KB data URI line, which could not be landed as a hand edit, so it ships as the file it decodes to, byte for byte. assets/icon_src/ holds the source, the cutout and the four scripts that made them (color.py, tile.py, compose.py, render.mjs). The assets arrived as the owner's icon pack and a git bundle of the same work; the bundle was read as a description only, the pack's files matched its tip byte for byte, and the text changes were made by hand.
Checked under 4x CPU and a 150 ms, 200 KB/s network (splashcheck.py, headless Chromium, public/ served as the dist serves it): splash.html drew the bust at one box (72 x 72, sampled every 5 ms) from first paint to 3 s, naturalWidth 144, CLS 0. No desktop build was run, so the .icns, .ico and dock icon were not seen in place; every pack file matched the bundle's tip by git object hash.

### App icon: the owner's cleaned-up master
- refers-to: public/favicon.svg; public/splash-icon.png; ../src-tauri/icons/*; ../assets/formsculpt_icon.png, formsculpt_icon_macos.png, formsculpt_folder_icon.png; ../assets/icon_src/derive.py (new)
- kind: rationale
- logged: v1.14.2 · 2026-10-21
The owner cleaned up and updated the bust icon and sent one 1024 px master in the macOS layout (the 824 px tile with a 100 px margin and a soft shadow, transparent outside). That master is now assets/formsculpt_icon_macos.png byte for byte and the source of the .icns. Its tile lies exactly on tile.py's squircle (no tile pixel outside the 824 px curve at offset 0, the only non-opaque pixels inside are its one-pixel rim), so the full-bleed master is that tile cut along the curve, its rim filled from the nearest solid pixel so no shadow darkens the edge, scaled to 1024 and masked with the 1024 px squircle. Every other size comes from it: the PNGs, the Square*Logo set, the .ico (16 to 256), assets/formsculpt_icon.png and formsculpt_folder_icon.png, the 192 px favicon data URI and the 144 px splash-icon.png. derive.py does all of it from the master (python derive.py master.png repo-root) and writes the .icns itself, since Pillow's writer leaves out the 16, 32 and 64 px 1x entries the set had; the .icns keeps all eleven.
Checked: a contact sheet of the full-bleed set on light and dark grounds at 512 down to 16 px (no fringe at the curve); splash.html again under 4x CPU and a throttled network, one fixed 72 x 72 box, CLS 0. No desktop build.

### Desktop startup as formvis: splash card and concealed reveal
- refers-to: public/splash.html; public/formsculpt-logo.png (new); index.html :: critical style; src/ui/dom.ts :: revealApp (new); src/app.ts :: start; ../src-tauri/src/reveal.rs (new), traffic_lights.rs (new), main.rs :: open_main, main; ../src-tauri/tauri.conf.json, Cargo.toml, build.rs, capabilities/engine-page.json
- kind: rationale
- logged: v1.15.0 · 2026-10-22
The owner asked for formvis's startup in every app, so the splash is now the 360 by 200 rounded card (formsculpt-logo.png at 72 by 72, "Starting formsculpt", the formvis gradient bar) and the old splash.html was replaced wholesale. The main window is built hidden with the dark background and shown by `app_ready` once the page has painted and 2.6 s have passed since launch; the splash is closed there and no longer when the window is built, only on engine or build failure. `start` used to add `app-ready` straight away; it now waits for the fonts or 2.5 s and calls `revealApp`, so the existing gate is extended rather than doubled. index.html's ground is #0a0a0a to match the window's background. reveal.rs and traffic_lights.rs are formtxt's files with the hook named formsculptSplashDone. The macOS overlay title bar is on, but the app bar is not yet a 38 px title row, so the traffic lights sit over the brand until the bar is reworked. splash-icon.png stays in public because assets/icon_src/derive.py still writes it; the splash no longer loads it. Checked: tsc clean; cargo check as recorded in the commit. No desktop run.

### The app icon in the page
- refers-to: src/app.ts :: buildShell (brand); src/ui/app-dialogs.ts :: AboutDialog; src/styles/shell.css :: .brand img; src/styles/menu.css :: .fs-about-title img; index.html :: preload
- kind: rationale
- logged: v1.15.0 · 2026-10-22
The app bar brand and the About title drew a generic line head that is not the owner's bust icon. Both are now `<img src="/formsculpt-logo.png">` at the old sizes (18 and 28 px, width and height set) so nothing shifts, and the logo is preloaded in index.html. ICONS.mark is left in icons.ts, now unused by the page.

### The credit in About
- refers-to: src/ui/app-dialogs.ts :: AboutDialog
- kind: rationale
- logged: v1.18.3 · 2026-10-24
formsculpt's Home has no credit line, so by the owner's choice the credit "by nodemode.ai" is in About, as an `fs-note` line under the title. It is built in the constructor with the rest of the dialog, so nothing moves when About opens. It is marked translate="no" and not passed through `t()`, since the owner's domain is the same in every language; `setup/i18n.py check` still reports 1385 of 1385 in every table. The About box's copyright line keeps its text by the owner's choice (the holder change is limited to the licence files and the README).

### Page side of the macOS overlay title bar
- refers-to: index.html :: inline script; src/styles/shell.css :: has-overlay-titlebar, .mac-drag; src/styles/tablet.css; src/styles/zbrush.css; src/app.ts :: buildShell; src/ui/zbrush-layout.ts :: title; ../src-tauri/capabilities/engine-page.json
- kind: rationale
- logged: v1.16.0 · 2026-10-22
The desktop shell asks macOS for an overlay title bar with the lights centred in a 38 px row (traffic_lights.rs), so the page's own top row has to be that row. index.html adds `has-overlay-titlebar` to the root before the theme boot (macOS inside the desktop app only; the page is served by the engine with no CSP header, so an inline script runs) and `--bar-h` is 38 px from first paint. Panel layout: the app bar is 38 px with 78 px of left padding. ZBrush layout: the title strip row goes from 26 to 38 px with the same padding and the LightBox pop-up moves down the 12 px with it. Tablet layout has no top row (its bars float over the stage, which would put the first bar under the lights), so under the class it gets a 38 px black `.mac-drag` row above the stage; the floating bars sit in the stage and keep their offsets inside it. Drag regions (`data-tauri-drag-region`) are set only under the class, on the bars and their empty parts, never on buttons; the brand's children take no pointer events so a press on the logo or name reaches the brand. Tauri toggles maximize on a double click of a drag region, so there is no page handler; engine-page.json gains `core:window:allow-start-dragging` and `core:window:allow-toggle-maximize` because the main window shows the remote page.

### The Form family theme as a theme option
- refers-to: src/ui/family-themes.ts; src/ui/theme.ts :: ThemeName, applyTheme; index.html :: theme boot (FAMILY table); src/app.ts :: themePick, view.theme_family; src/ui/menus.ts :: View > Theme; src/i18n/*.json :: Form family theme
- kind: rationale
- logged: v1.17.0 · 2026-10-22

The owner's rule for formsculpt: its interface is meant to emulate a ZBrush or Nomad style sculpting app and is not restyled to the Form family shell; only the family theme is offered, as an option. View > Theme and Preferences gain Form family theme beside Follow NodeMode, Dark, Light and High contrast. It reads the theme shared across the family (`nodemode_ui_settings`, 28 themes with formvis's values in `family-themes.ts` and in the boot table, which must stay equal) and sets the ten surface and text tokens inline on `body`, so they win over `body.theme-light` and `body.theme-contrast`; light family themes also turn `theme-light` on. The boot script applies it before first paint, so nothing flashes. The default stays Follow NodeMode and nothing else changes: layouts, the tablet layout's own palette and the ZBrush skin keep their colours. Checked in headless Chromium: with no choice stored the tokens are the old ones (#111); with Form family theme and pro-dark or soft-light stored, `--bg-primary` is #1f1f1f or #e8ebef already at DOMContentLoaded and after start; with Dark stored the family theme is ignored. `./formsculpt i18n check` reports 100 percent in every table.

### ZUI Layout and LightCube: formsculpt's own names
- refers-to: src/ui/zbrush-layout.ts :: header, layout picker, LightCube button, shelf, Save to LightCube; src/app.ts :: view.zbrush_layout label; src/i18n/strings.json and every table :: ZUI Layout, ZUI layout, LightCube, LightCube (,), LightCube items: double-click to load, Save to LightCube
- kind: rationale
- logged: v1.18.1 · 2026-10-23

The owner's approval of the IP audit plans: the third layout is the ZUI Layout and its shelf is LightCube, and no label, tooltip or translation names another product. Labels only: the `zbrush` layout id, the `view.zbrush_layout` command, `formsculpt.zbrush` storage keys, the `zb-` classes, the file names and `/api/lightbox` with its `LightBox/Project` folder stay, so saved choices and projects keep working. The six keys were renamed in place in strings.json and in each of the 23 tables by hand (`i18n extract` re-sorts about 55 unrelated rows here, so it was not used). Copyright check C4: the file header and its tooltips were in formsculpt's own words already, with palette names and key bindings as facts; the header no longer cites the other product's guides. The engine's undo labels are Paste and Clear Vertex Paint.

### vite 8.3.5 clears the dev server's launch-editor advisories
- refers-to: package.json :: devDependencies.vite; package-lock.json :: node_modules/vite
- kind: dependency
- logged: v1.18.4 · 2026-10-25

Family rule from `FAMILY_DEV_PLAN.md` v0.4.x Phase 2b (formai_dev sidecar): every frontend installs with zero `npm audit` findings. Vite 8.3.0 carries a `launch-editor` with two command-injection advisories in the dev server (ledger FB-004); 8.3.5 clears them. Dev dependency only, nothing in the shipped bundle changed. The pin stays exact. Checked: `npm install` then `npm audit` reports 0 vulnerabilities; `npm run typecheck` passes; `vite build` succeeds into an outDir outside the repo; `vite` dev starts as v8.3.5 on localhost:5196 only (no Network address) and answers 200.

### public/splash.html · the logo no longer depends on the lines under it
- refers-to: public/splash.html :: body, p
- kind: bugfix
- logged: v1.19.1 · 2026-10-26

Ledger FB-146. The body centred the logo, the line and the bar together, so a paint that landed after the logo but before the rest centred the logo alone and moved it when the rest arrived (layout shift 1.05e-4 when the page is sent up to the line, held 1 s and sent on; about 1 load in 10 in the window smoke at 4x CPU). The body now starts from a fixed top padding (50vh less 64 px, the place the three-part stack sat) and the line has a fixed 16 px height, so the logo's place no longer depends on later siblings. Checked with a server that sends the page up to the line, waits 1 s and sends the rest: shift 1.05e-4 before, 0 after.

### Pre-release audit of the window core: refreshes in order, Export Layout in the desktop app, state kept by object id
- refers-to: src/app.ts :: SceneView.refresh, refreshNow, refreshQueue, exportLayoutFile, forgetScene, uploadChosen, fileAction (recover), wireTablet (zb.projects.open), eyedrop; src/engine/service.ts :: fetchMesh
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Five defects found by reading app.ts, the engine clients and the locale tables end to end and by driving the window on a private service.

1. Refreshes overlapped. `refresh` ran unqueued from every command, stroke end and agent tick, and `apply` awaits one mesh fetch per changed object, so an older refresh whose fetch was slow could finish after a newer one: it removed the meshes its older summary did not list, drew the older list and left `this.scene` on the older summary. Reproduced with the first mesh fetch held 6 s: Sphere, then Cube 300 ms later; the list showed both and then went back to the sphere alone and stayed there, while the engine held both. `refresh` is now a queue (`refreshQueue`): each call runs `refreshNow` (the old body) after the one before it, so the newest summary is always applied last. Nothing inside a refresh awaits another refresh (`updateLive` and `syncHistoryEngine` call it without waiting), so the queue cannot wait on itself; a refresh that throws does not stop the queue.
2. `fetchMesh` let a network failure or an unreadable body throw. In `refetch` that skipped `fetching.delete(id)`, so that object was never fetched again by the stroke path, and in `apply` it ended the refresh halfway. It now answers null, as it already did for a refused or missing mesh, and the next refresh fetches the object again (the renderer does not hold its revision).
3. View > Export Layout saved nothing in the desktop app: it was the one file still written with `saveBlob` alone, and the desktop window has no download handling (Save, Export and Download maps go through `saveNative` for that reason, see the NodeMode and desktop entry). It now uses `saveNative` there and says Layout exported only once a path was chosen. Not run: the desktop shell cannot be built on the audit machine.
4. A project that replaces the scene (Open of a .fsc, Recover, a LightCube project) starts its object ids over, and the window kept several things by id: the row locks, the object chosen before, the selected group, the retopology target and its pending corners, the last stroke, the live curve, the waiting curve and the pending stitch corner. A lock set on object 1 landed on object 1 of the opened project (seen in a run: Sphere locked, cube.fsc opened, Cube shown locked), and a Retopo click could add faces to an unrelated object. `forgetScene` drops them on those three paths. Mesh buffers need no reset: the engine puts its load count in the high bits of each revision (file_cmds.rs), which was checked in a run.
5. The eyedropper's note used `t('texture')`, a key that is in no table and that `setup/i18n.py` cannot extract (it drops single lower-case words), so every language showed the English word inside a translated sentence. It now uses the existing `Texture` key outside English.

Checked: `tsc --noEmit`; the bundle rebuilt; `frontend/tests/window` 2 passed; `frontend/e2e/smoke.py` against a private service on 47311, 10 of 10; `wasm_smoke.mjs` passed; `./formsculpt i18n check` 1385 of 1385 in every table; the 6 s reproduction ends with both objects listed; the lock reproduction ends with the cube unlocked.

Two more, handed over by the UI and viewport audit (its entries follow):

6. `viewport.onRestore` was not wired (refers-to: src/app.ts :: SceneView constructor, restoreImages, matcapFiles, loadMatcap), so after a WebGL context came back image matcaps drew as clay, the environment was the built-in sky, the reference plane was gone and a painted texture or UV checker stayed off until the next revision. `restoreImages` gives them again: each loaded matcap from the file kept in `matcapFiles` (the bitmap is closed after upload, so the file is what is kept), the chosen environment through `setEnvironment` (not `chooseEnvironment`, which would also switch the shading to lit), the reference from the picture element already on the stage, and the UV copy and texture by clearing `checkerFor` and `textureShown` and running `syncChecker`. Checked on SwiftShader with WEBGL_lose_context: a textured cube under a loaded matcap with a reference plane looks the same before the loss and after the restore, no console error.
7. A textured object was drawn untextured for a few frames at every new mesh revision (undo, redo, a move): `apply` uploaded the new mesh, which drops the UV copy and the texture with the old buffers, and `syncChecker` put them back only after the refresh's later round trips. For an object already drawn through its UV copy (`checkerFor` names it), `apply` now fetches the new revision's UVs and texture pictures first (`fetchSkin`) and sets mesh, UV copy and texture in one task, so no frame is drawn between them; the old mesh stays on screen while they load. `syncChecker` then finds its key current and does nothing more. Checked by the request order after a revision: get_scene, mesh, get_uvs, get_texture twice, then the rest.

Checked again after 6 and 7: `tsc --noEmit`, the bundle rebuilt, `frontend/tests/window` 2 passed, `smoke.py` on 47311 all passed.

### src/viewport/viewport.ts, gl-renderer.ts · a lost WebGL context comes back
- refers-to: src/viewport/viewport.ts :: constructor (webglcontextlost, webglcontextrestored), onRestore (new); src/viewport/gl-renderer.ts :: restore (new), render
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Nothing listened for the context events, so after a GPU reset or a driver restart the canvas stayed blank until the app was restarted (with WEBGL_lose_context: "context restoration not allowed", a white box). The canvas now prevents the default on loss, which is what lets the browser restore it. On restore the renderer compiles its four base programs again, remakes the two 1 by 1 textures, forgets everything built on first use (wire, shadow, ground, reference, post, environment, matcaps) and uploads every mesh again from the copies it keeps; hidden faces come back from drawnTris, since the copy holds no hidden array. render does nothing while the context is lost, so a program built on first use is not compiled against a dead context. Images the app handed in are not kept on the CPU here: onRestore is the app's cue to send matcaps, the environment, painted textures, the UV checker and the reference again (wired in app.ts, point 6 of the entry above). Checked on SwiftShader: lose, restore, the sphere, grid and gradient draw again.

### src/viewport/viewport.ts · resize draws in the same frame, the pixel ratio is watched, a cancelled touch is not a tap
- refers-to: src/viewport/viewport.ts :: resize, constructor (watchRatio), up
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Setting canvas.width clears the buffer, and resize runs in a ResizeObserver callback, after the frame's animation callbacks, so the redraw it asked for came one frame late and the blank canvas was shown once per resize step. When the size changed the frame is now drawn in the callback. devicePixelRatio was read only when the CSS size changed; a matchMedia resolution listener (re-armed after each change) covers a move between a 2x and a 1x display. pointercancel still goes through up(), but it now only ends a stroke in progress: a waiting tap (a dab, a mask shortcut, a pick, the ZUI Ctrl click) and the two and three finger undo and redo taps are skipped.

### src/viewport/gl-renderer.ts · Face groups off keeps the UV copy, textures are freed
- refers-to: src/viewport/gl-renderer.ts :: dropExpanded, remove
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

dropExpanded also dropped the per-corner UV copy, so switching Face groups off took the painted texture and the UV checker out of view, and the app did not put them back because its checkerFor key had not changed. It now drops the face group copy only; remove drops the UV copy itself. remove also deletes paintTexture and paintMr, which were left to the garbage collector on every re-upload of a textured object.

### src/viewport/environment.ts · a cut-off .hdr no longer hangs
- refers-to: src/viewport/environment.ts :: parseHdr (run-length branch)
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Past the end of the file the run-length loop read undefined, copied nothing and never advanced x, so while (x < width) never ended and Load HDRI froze the window. The loop now throws "the HDR file is cut short"; loadEnvironment already shows parse errors in the note line.

### src/ui/scene-tree.ts · a drag released outside the list ends
- refers-to: src/ui/scene-tree.ts :: wireTreeDrag (start, pointerdown)
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

The list never captured the pointer, so a mouse released outside it never reached the list's pointerup: dragging stayed true with the last row still marked, and the next plain click on a row sent set_parent with that stale row. The list now captures the pointer when the drag starts (the release outside does nothing, as the comment always said), and every press on the list first clears whatever an undelivered release left.

### src/ui/zbrush-layout.ts, tablet-layout.ts · the layouts' keys stand down while a dialog or menu is open
- refers-to: src/ui/zbrush-layout.ts :: key; src/ui/tablet-layout.ts :: constructor (the K listener)
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Both are window capture listeners made in buildShell, before the shortcut editor's, and both stop the event, so with a dialog open and a button focused the ZUI map still ran (Q, Tab, Space, Ctrl+D and the rest, behind the modal) and the tablet layout's K opened Search over the dialog; neither key could be bound in Keyboard Shortcuts. Both now return when overlayOpen() is true, the test wireChrome's handler already uses.

### src/ui/zbrush-layout.ts · a LightCube pick marks its tile in place
- refers-to: src/ui/zbrush-layout.ts :: showShelf (stroke, alpha, material)
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

The load handler re-ran showShelf, replacing every tile to move one mark, which dropped keyboard focus and the strip's scroll position. It now toggles `current` on the tiles it already has.

### src/ui/layout.ts · folds are kept by the heading's English name
- refers-to: src/ui/layout.ts :: PanelLayout.names (new), apply, fold, reload
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

apply() reads the headings before the page translator runs, fold() stored textContent after it had, so in any other language the stored name never matched and folds were lost on the next start. The English name is kept per heading and used for storing and reloading.

### src/ui/spotlight.ts, tablet-layout.ts · a cancelled press ends the drag
- refers-to: src/ui/spotlight.ts :: constructor (pointercancel); src/ui/tablet-layout.ts :: draggable
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

Spotlight cleared `painting` and `drag` on pointerup only, so after a pointercancel every pointer move over the window queued another spotlight_apply dab with nothing pressed. The Voxel panel's title bar drag removed its move listener on pointerup only. Both now end on pointercancel as every other drag here does.

### src/styles/tablet.css, shell.css, zbrush.css · the sheet under its bar, the UV marks in their own layer, tokens
- refers-to: src/styles/tablet.css :: --tb-row (new), .panel.tl-sheet, .tb-sheet-head, .tb-field .tb-fill, .tb-field .tb-num; src/styles/shell.css :: .uv-view; src/styles/zbrush.css :: --zb-on
- kind: bugfix
- logged: v1.20.0 · 2026-11-15

The sheet kept top 56 px from before the bars' buttons carried words (bar bottom at 70 px), so it clipped the bar's labels, and under the macOS overlay title bar, where the bars sit 38 px lower inside the stage, it covered six of the eight buttons that open it. Its top and height are now built on --tb-under and --tb-row (0, or --bar-h under has-overlay-titlebar); the bottom edge is where it was. .uv-view made no stacking context, so .uv-marks (--z-raised) painted over the sheet's sticky head and the ZUI tray head when scrolled under them: .uv-view now has isolation: isolate. The three raw z-index numbers in tablet.css are tokens (--z-raised, --z-selected, --z-raised), same order. --zb-on read var(--accent), a token that does not exist, so the ZUI layout never followed the accent colour; it reads --accent-color.

## The desktop shell: the family splash, the native menu bar, the quit gate

Map additions: `public/favicon.ico` (the app icon as an .ico, a byte copy of `src-tauri/icons/icon.ico`), `src/ui/native-menu.ts` (the macOS menu bar built from the window's menu list), `src/ui/desktop-shell.ts` (the Edit commands for text fields, Menus in Window, Exit, the quit gate, files the system opens). The Rust side is logged in `backend/HASHOUT_LOG.md`.

### public/splash.html, public/favicon.ico · the splash is formvis's, with the name changed
- refers-to: public/splash.html :: title, img rule, p rule, the img tag; public/favicon.ico (new)
- kind: rationale
- logged: v1.20.0 · 2026-11-15

Four lines differed from the family template (CANON-shell.md 1a): the title is `FormSculpt`, `img` loses `user-select: none`, `p` has formvis's property order, and the image is `favicon.png` with no `draggable` attribute. `favicon.png`, `formsculpt-logo.png` and `src-tauri/icons/128x128@2x.png` were already the same bytes, so the picture did not change. The file's sha256 is the canon's `7b3ae24f...0f3c`. A browser that opens `/splash.html` asks for `/favicon.ico`, which was a 404; formvis ships its `icon.ico` as `public/favicon.ico`, and so does formsculpt now.
Checked: both pages served statically and shot at 360 by 200 in headless Chrome, at rest and after `SplashDone`: with formvis's file renamed, 0 pixels differ outside the 72 px icon box; the window tests pass with the splash under throttling.

### src/ui/menu.ts · the menu bar answers the keyboard
- refers-to: src/ui/menu.ts :: PopupMenu.items, deepest, openSubAt, leave (new); MenuBar.key, altUp, leaveBar, shown, shut (new), open, close
- kind: rationale
- logged: v1.20.0 · 2026-11-15

Ported from formvis's menu.ts: F10 opens the first menu with a row focused, Alt with a menu's first letter opens that menu (not on macOS), Alt alone puts focus on the bar, the arrows move through a menu and across the bar, Home and End jump, Enter and Space run a row or open its submenu, Escape steps back one level and returns focus to where it was, letters jump to the next row that starts with them. Three differences from formvis, all guards: nothing happens while the bar is not drawn (the tablet and ZUI layouts, native menus) or while Home covers the window, and keys typed in the terminal are left to it. Opening a menu still only unhides a panel in `#overlay-root`: no node under `#app` is added, removed or moved.
Removed: the bar's own Escape listener, which closed the menu without stopping the key.

```ts
    document.addEventListener(
      'keydown',
      (e) => {
        if (this.openIndex >= 0 && e.key === 'Escape') this.close();
      },
      true,
    );
```

### src/ui/menus.ts · the family's standard items
- refers-to: src/ui/menus.ts :: FILE, EDIT, VIEW, HELP, menuDefs
- kind: rationale
- logged: v1.20.0 · 2026-11-15

File starts with `app.home` (the Home builder's command, Alt+Mod+H as in formdeck) and ends with `app.exit`; `file.save_file` follows `file.save`. Edit gains Cut, Copy, Paste and Select All after Undo and Redo. View ends with `view.menus_in_window`. Help is built per open: a Demos submenu from `DEMOS.map((d) => d.command)` comes first only while `ui/demos.ts` lists any, so this release shows none. `tidy` drops an id that is not registered, so Exit shows only in the desktop app and Menus in Window only on macOS there. No Preferences row: formsculpt has no preferences dialog; the application menu shows `app.preferences` by itself once a command with that id exists.

### src/ui/native-menu.ts · the macOS menu bar
- refers-to: src/ui/native-menu.ts :: wantsNativeMenus, menusInWindow, accelerator, TEXT_EDITS, textFieldFocused, textEditReady, NativeMenus.build, NativeMenus.refresh
- kind: rationale
- logged: v1.20.0 · 2026-11-15

One menu list and one registry feed both renderers: `wireChrome` makes `menuDefs()` once and hands it to `MenuBar` and to `NativeMenus`. The file follows formdeck's newer form for the embedding (application menu with About, Services, Hide, Hide Others, Show All, Quit; the predefined Minimize, Maximize, Fullscreen and Bring All to Front appended to the app's own Window menu, which is registered as the system's windows menu; Help registered as the help menu; a rebuild when the item lists change; a failed first build takes `has-native-menus` off again) and formvis's way for text fields: while a field has focus, Undo, Redo, Cut, Copy, Paste and Select All call the shell's `text_edit` and are enabled whatever the command says. Copy also goes that way while text is selected outside a field (the chat, a dialog).
`accelerator` is formdeck's: a key with no Mod, Ctrl or Alt gets none unless it is F1 to F12, so tool keys stay with the page's one key listener and typing is never swallowed. formsculpt's own arrow names (Up, Down, Left, Right) are in the table.
Own to formsculpt: an accelerator is given to the first item that asks for it only (the same command sits in two menus here, for example Keyboard Shortcuts in Edit and Help), and no item may take Cmd+Q, Cmd+H or Cmd+M from the system's items. Alt+Cmd+H goes to Home as formdeck does it, beside the system's Hide Others; which of the two macOS runs was not tried (no Mac here).
Not done on a language change by `refresh`: labels are native text, so `onLanguage` rebuilds the menu.
Checked without a Mac: the built window in headless Chrome with a stand-in for Tauri's IPC and a Mac platform string; the recorded tree had the application menu first, the family order, File > Home first with Alt+CmdOrCtrl+H, 23 accelerators with none repeated and none bare, no item without a label, no Demos. Never run on macOS.

### src/ui/desktop-shell.ts · text-field edits, Menus in Window, Exit, the quit gate, opened files
- refers-to: src/ui/desktop-shell.ts :: DesktopShell, startDesktopShell, noteScene, sceneEpoch, sceneSettled, sceneSaved, unsavedWork, editField, ExitDialog; src/app.ts :: wireChrome (menus, startDesktopShell), boot (listen), SceneView.refreshNow (sceneEpoch, noteScene), SceneView.forgetScene (sceneSettled), SceneView.openPaths (new)
- kind: rationale
- logged: v1.20.0 · 2026-11-15

Commands: `edit.cut`, `edit.copy`, `edit.paste`, `edit.select_all` (Mod+X, C, V, A), enabled only for a text field or selected text. From the in-window menu a click moves focus to the row, so the last field is remembered and focused again before the edit. The page's key listener already leaves these keys alone while typing. `view.menus_in_window` exists only on macOS in the desktop app, is ticked from `localStorage['formsculpt.menusInWindow']` and takes effect at the next start, which the status line says; nothing in the title bar changes in the session. `app.exit` exists only in the desktop app (Mod+Q off macOS; on macOS the system's Quit owns Cmd+Q).
`has-native-menus` is put on `<html>` in the constructor, before the page is revealed, so the in-window bar is never painted and then taken away; it comes back only if the first native build fails.
Quit gate, the page's half of formvis's: the shell sends `formsculpt://exit-requested` for Cmd+Q, the native Quit and the close button; the page answers `confirm_exit`. With nothing unsaved it answers at once. Otherwise "Save Changes?" offers Don't Save, Cancel and Save; Save runs `file.save` and waits up to 15 s for the save to land before it lets the app quit, and a save that fails leaves the app open.
What counts as unsaved: formsculpt had no such notion. `noteScene` keeps a key of the scene at every refresh (each object's id, name, revision and vertex count, the history's length and position) and `unsavedWork` compares it with the key at the last settle or save. `forgetScene` settles (a project or sculpt replaced the scene); a refresh that began before the settle is ignored, by `sceneEpoch`, because the first refresh after launch otherwise took the settle meant for the file the system opened. A save is seen by wrapping `library.save` and `library.keepScene` (engine/library.ts) in the constructor, since `saveSculpt` reports nothing: a direct `sceneSaved()` call in `saveSculpt` would be the plain form (asked of the Home builder in shell-contract.md). Save Project File (`file.save_file`) does not count as a save, so a quit after it still asks.
Opened files: `listen` registers the two listeners, then asks `take_pending_opens`; `SceneView.openPaths` opens a `.fsc` with `open_project` and imports anything else with `import_mesh` and the panel's import options.
Checked in headless Chrome with the stand-in IPC: a waiting `.fsc` opened; a clean scene quit at once; a changed one asked, and Cancel, Don't Save and Save each answered as written above; after File > Save the next quit did not ask; Edit > Select All and Cut acted on a panel field in the window, and Paste and Undo called `text_edit` with the field focused.

### src/styles/menu.css · focus, mnemonics, the bar hidden under native menus
- refers-to: src/styles/menu.css :: .fs-menu-btn:focus-visible, .is-menu-mnemonics .fs-menu-btn::first-letter, .has-native-menus .fs-menubar, .fs-menu-item:focus
- kind: rationale
- logged: v1.20.0 · 2026-11-15

A focused bar button and a focused row are drawn like a hovered one; Alt held underlines the menus' first letters (a text decoration, nothing moves); `.has-native-menus .fs-menubar { display: none; }` as in formvis. The brand keeps its place either way: it sits before the bar in the row, after the 78 px traffic light inset. No z-index was added.
Checked under 4x CPU and slow network throttling: with every menu opened in turn the boxes of the title bar, brand, menu bar, tools, rail, stage, panel and status line stayed the same, no node under `#app` was added or removed, and the layout shift was 0.

## The Home screen

Home as formdeck builds it (formdeck `frontend/src/ui/home.ts`), under this app's `fs-` prefix, with formvis's Esc rule and its two "show Home" preferences. The service side is in `backend/HASHOUT_LOG.md` § The Home screen's library.

### src/ui/home.ts · one template, built once
- refers-to: src/ui/home.ts :: Home (constructor), show, setOpenSculpts, renderSculpts, renderTemplates, renderTrash
- kind: rationale
- logged: v1.20.0 · 2026-11-15
`section.fs-home` is one template string appended to `#app` once and never rebuilt: side nav (brand, Start, Recent sculpts, Templates, Trash with count badges, the open sculpt, Agents, the foot with Back to sculpt, Local only, Preferences), the resizer, the two edge buttons, and the main column (narrow nav, confirm bar, the Start, Recent, Trash and Templates pages). Pages switch by the `hidden` attribute. Lists go through `patchList` keyed by sculpt id, trash entry, template id and category; counts, names and meta lines through a write-on-change helper. The Start page's Recent grid holds a skeleton card and a hidden empty card from the first paint, so the row has its height before the library answers. The Demos section is in the template only while `DEMOS` (src/ui/demos.ts) is not empty, between Recent and Templates.

### src/ui/home.ts · previews load into reserved boxes
- refers-to: src/ui/home.ts :: showPicture, setPreview, previewHtml; src/styles/home.css :: .fs-card-preview
- kind: rationale
- logged: v1.20.0 · 2026-11-15
Every preview box is 16:9 by `aspect-ratio` with the `--surface-1` ground before any picture exists. A picture is fetched by a detached `Image`, then set on the card's `img` and shown once it has decoded; a sculpt with no picture shows the cube glyph in the same box. `object-fit: contain`, so a square picture LightBox saved before 1.20.0 sits whole in the box and the card never changes size. The picture's address carries the thumbnail's own time (`thumbAt`), so a save shows the new capture without a reload.

### src/ui/home.ts · when Home is up
- refers-to: src/ui/home.ts :: Home.sync, request, leave, homeScene, homeSceneReplaced, setCurrent, homeReady
- kind: rationale
- logged: v1.20.0 · 2026-11-15
One rule, formvis's: shown while forced (the Home command, the brand mark) or, with no sculpt open, by "Show Home Screen at Launch" before any sculpt has been open and by "Show Home Screen When the Last Document Closes" afterwards (`autoShowHome`, `homeOnLastClose` in `formsculpt.prefs`, both on by default so the default is formdeck's). A sculpt opens when the scene first holds an object, or with Blank scene; `SceneView.refreshNow` reports the object count through `homeScene`, so a scene an agent fills counts too. It closes only by New Scene: after the history is read, `refreshNow` tells `homeSceneEnded` whether the scene is empty and the last step done is `New Scene`. Deleting the last object is an edit like any other and leaves the sculpt open, so delete, undo and redo never bring Home up; undoing a New Scene reopens the scene as an unsaved sculpt, and redoing it closes it again. The window is not revealed until the first report (`homeReady`, 8 s at most), so Home is already up, or already known to stay down, at the first paint and never flashes. The open sculpt's library id is kept for this tab in `sessionStorage['formsculpt.home.current']`, and dropped whenever a project replaces the scene (`forgetScene` calls `homeSceneReplaced`), so Save cannot write one sculpt over another. With the browser engine (no service, so no library) Home does not show by itself; the command still opens it.

### src/ui/home.ts · keys
- refers-to: src/ui/home.ts :: Home.wire (keydown), escape; src/app.ts :: wireChrome (keydown)
- kind: rationale
- logged: v1.20.0 · 2026-11-15
Esc closes the card menu, else the confirm bar, else clears the selection, else leaves Home when a sculpt is open; with none open it does nothing. Delete on a focused card moves it, or the selection, to the Trash. Home takes focus when it opens and stops keys without Ctrl or Cmd from bubbling, and `wireChrome` skips them too, so the tool keys of the layouts behind it stay quiet while Mod shortcuts (Save, Undo, the palette, Home) still run.

### src/ui/home.ts · Save goes to the library
- refers-to: src/ui/home.ts :: saveSculpt, thumbnail, homeCommands; src/app.ts :: SceneView.fileAction, homeHost
- kind: rationale
- logged: v1.20.0 · 2026-11-15
`file.save` (Mod+S) writes the scene back to the open sculpt, or into the library under a new name when the scene did not come from it, and sends a 480 by 270 capture of the viewport as its thumbnail: the viewport is asked for a frame and the canvas is copied in the next animation frame, while the drawing buffer is still whole. The download of `scene.fsc` that Save used to do is `file.save_file` (Save Project File...); with the browser engine Save still downloads.

Removed from `SceneView.fileAction`:

```ts
    } else if (action === 'save') {
      await this.download('/api/engine/project', 'scene.fsc');
```

### src/ui/home.ts · replacing unsaved work asks first
- refers-to: src/ui/home.ts :: guarded
- kind: rationale
- logged: v1.20.0 · 2026-11-15
Opening a sculpt, a template, a file or a blank scene from Home replaces the scene. When the shell's `unsavedWork()` (src/ui/desktop-shell.ts) says the open sculpt has changes, the inline confirm bar asks "Discard them?" first.

### src/styles/home.css · family components inside Home only
- refers-to: src/styles/home.css :: .fs-home .fs-btn, .fs-menu.fs-home-menu, #toast-root, body.nm-home #overlay-root
- kind: rationale
- logged: v1.20.0 · 2026-11-15
The app already has `.fs-btn`, `.fs-menu` and `.fs-note` with its own metrics (src/styles/menu.css). Home keeps formdeck's class suffixes, so the family metrics (30 px buttons, the white call to action, the danger outline, the glass menu) are written scoped to `.fs-home`, `.fs-toast` and `.fs-home-menu`, and the app's own dialogs and menus are untouched. Layers: Home is `--z-home`; while `body.nm-home`, `#overlay-root` becomes a `--z-home-modal` layer and `#toast-root` `--z-home-preview`; inside Home only `--z-raised`. No raw number. `#toast-root` is made by src/ui/toast.ts on first use, beside `#app` and `#overlay-root`.

### src/styles/tokens.css · the family's token names
- refers-to: src/styles/tokens.css :: the block after body.theme-light
- kind: rationale
- logged: v1.20.0 · 2026-11-15
Added beside the app's own: `--surface-0..2`, `--surface-field`, `--surface-raised`, `--group-head`, `--line-0..3`, `--cta-*`, `--accent-soft`, `-line`, `-glow`, `-ink`, `-wash`, `-tint`, `--bg-node`, `--bg-input`, `--glass-*`, `--radius-xs`, `--radius`, `-lg`, `-xl`, `-pill`, `--space-6..8`, `--ctl-*`, `--fs-9..18`, `--font-ui`, `--shadow-sm`, `-md`, `-window`, `--ok`, `--warn`, `--danger` and their soft, text and fill forms, and the layers `--z-toast`, `--z-home`, `--z-home-modal`, `--z-home-preview`, `--z-account-panel`. The derived ones are declared on `:root` and on `body`, because this app's themes set their base colours on `body` and a value derived on `:root` would not follow them. Left as they were, and different from the family: `--space-5` (24 px here, 20 px in the family), `--text-muted`, `--font-sans`.

### src/app.ts · the brand mark is the Home button
- refers-to: src/app.ts :: buildShell (brand), wireChrome (app.home)
- kind: rationale
- logged: v1.20.0 · 2026-11-15
`.brand` has `role="button"`, `tabindex="0"`, `title` and `aria-label` "Home" and `data-cmd="app.home"`; Enter and Space open Home; it no longer carries the macOS drag region. `app.home` (Alt+Mod+H) is registered beside `app.about`.

### src/ui/tablet-layout.ts, src/ui/zbrush-layout.ts · a Home button in the layouts without the app bar
- refers-to: src/ui/tablet-layout.ts :: TabletLayout (constructor, top left bar); src/ui/zbrush-layout.ts :: ZBrushLayout (constructor, .zb-title-tools)
- kind: rationale
- logged: v1.20.0 · 2026-11-15
Both layouts hide the app bar and its brand mark. The tablet layout's top left bar gets a first button, Home, made by the bar's own `labelled('home', ...)` with the classes of its neighbours (`tb-icon tb-worded`); the ZUI title strip gets a first `zb-title-tool`, before Claude Code, Chat and Terminal, from the same loop. Both carry `data-cmd="app.home"`, so the window's click handler runs the command; the glyph is the `home` both layouts already draw. No new style rule.

### src/ui/home.ts, src/ui/desktop-shell.ts · one save path reports to the quit gate
- refers-to: src/ui/home.ts :: saveSculpt; src/ui/desktop-shell.ts :: DesktopShell (constructor), sceneSaved
- kind: removed-code
- logged: v1.20.0 · 2026-11-15
`saveSculpt` calls `sceneSaved()` once the library has the scene, so the shell no longer wraps the library client to learn of a save. Removed from `DesktopShell`'s constructor, with the `library` import it needed (its `['save', 'keepScene']` literal was also read by the i18n extract as an interface string):

```ts
    for (const name of ['save', 'keepScene'] as const) {
      const call = library[name] as (...args: never[]) => Promise<unknown>;
      (library as Record<string, unknown>)[name] = async (...args: never[]): Promise<unknown> => {
        const out = await call(...args);
        sceneSaved();
        return out;
      };
    }
```

Checked: type check, production build, the two window tests (Home is up at launch there, layout shift 0 under 4x CPU and a slow network), the smoke run (frontend/e2e/smoke.py now starts with both Home preferences off, since it drives the workspace), the i18n check (every table 1470/1470), and a Playwright script kept outside the repo that drives every Home path: with and without 4x CPU plus slow network throttling, 84 checks, among them delete the last object, undo, redo with Home never appearing, and both layouts' Home buttons. Under throttling the window was revealed with Home already shown, Home was never shown and hidden again, no list node was rebuilt, and no layout shift came from data arriving. Two shifts were recorded and are not load shifts: cards moving over when two restored sculpts re-enter the list after Undo, and the tablet layout's object rows when another sculpt replaces the scene. Not run: macOS (the traffic light inset on Home, key precedence of Alt+Cmd+H), the desktop shell.

## Home and the title row after the 1.20.0 verification

Found by walking the built app as a first-time user and by putting formdeck's own Home (run from its source) beside this one. Each entry says what was seen and what changed.

### src/ui/home.ts, src/app.ts · an undone New Scene is the same sculpt again
- refers-to: src/ui/home.ts :: closed, setCurrent (keepClosed), homeScene, homeSceneEnded (trail, undone), homeSceneReplaced, mountHome (closeSculpt); src/app.ts :: SceneView.refreshNow
- kind: fix
- logged: v1.20.0 · 2026-11-15
New Scene closes the open sculpt, and undoing it brought the objects back as an unsaved, untitled sculpt: its link to the library entry was gone, so Save then made a second entry (seen in the running app: "First Sphere" saved, New Scene, Ctrl+Z, Ctrl+S, and the library held "Sphere" beside "First Sphere"). `homeSceneEnded` now keeps what it closed in `closed`, with the labels of the history steps done before that New Scene. When a later refresh finds the scene back with no sculpt attached, the next step to redo is New Scene and the done steps are that same list, the sculpt is attached again with its id and title. The list of labels is what ties the scene on screen to the one that was closed: a New Scene made later, over another scene, has another list. `closed` is dropped whenever a sculpt is set by any other path (open, template, blank scene, a file, Save), when a project replaces the scene (`homeSceneReplaced`) and when its sculpt is moved to the Trash. A scene with neither id nor title that ends does not overwrite an earlier `closed`, so New Scene, Add Sphere, undo, undo still ends on the saved sculpt.

### src/ui/home.ts · the window changes when the person acts, not when the service answers
- refers-to: src/ui/home.ts :: Home.trashSculpts, undoToast, restore; openSculpt, blankScene
- kind: fix + removed
- logged: v1.20.0 · 2026-11-15
Two things were late under a 4x slower CPU and a slow network. Undo in the "Moved to the Trash" toast waited for the restore requests and the library list before the cards came back, 589 ms after the click, so the cards beside them moved with no input near (layout shift 0.034): `restore` now puts the summaries it removed back at once, in their old order, and the service's list is patched over them when it arrives (82 ms, no late shift). And Home left before the workspace had the new scene: opening Beta while Alpha was open showed Alpha's mesh, object rows and counts until the refresh landed, and Blank scene showed the old scene the same way. Home now leaves after the refresh. Removed order, quoted:
```ts
    setCurrent({ id: reply.sculpt.id, title: reply.sculpt.title, blank: false });
    home?.leave();
    await host.refresh();
    host.frame();
```
```ts
  setCurrent({ id: null, title: '', blank: true });
  home?.leave();
  await host.refresh();
```
When no sculpt was open before, Home still closes as soon as the scene holds an object (the rule in "when Home is up"), and the empty viewport fills when the mesh arrives; nothing stale is shown there.

### src/engine/library.ts, src/ui/home.ts · the library belongs to the service
- refers-to: src/engine/library.ts :: call; src/ui/home.ts :: createSculpt
- kind: fix
- logged: v1.20.0 · 2026-11-15
With the window on the browser engine and a service answering (`?engine=wasm`), Home listed the service's sculpts and templates. A card "opened" there set the title and left Home while the window's own scene stayed empty and the service's scene was replaced; New sculpt made a library entry and showed nothing. `call` now refuses on the browser engine, so Home lists nothing it cannot open, and New sculpt there makes a blank scene with a sphere in the window's own engine. Open file, Choose a file and Blank scene worked already. Templates are not offered on the browser engine: they are built by the service.

### src/styles/home.css · three rules against formdeck's
- refers-to: src/styles/home.css :: .fs-home :where(h1, h2, p), .fs-home-section-head, .fs-home .fs-home-hero-actions .fs-btn-primary
- kind: fix + removed
- logged: v1.20.0 · 2026-11-15
Measured against formdeck's Home at 1440 by 900. The margin reset was `.fs-home :is(h1, h2, p)`, which outranks `.fs-home-sub` and `.fs-home-section-title`, so the line under the page title had lost its 4 px and the section title its 6 px: every page sat 4 px high. It is `:where` now. `.fs-home-section-head` had `min-height: 30px`; formdeck's Recent head is 24 px, and nothing needs the reserve (the head with the search field is 30 px by the field itself), so it is gone. The hero's primary button has formdeck's glow, from `--cta-bg`. After these the head, hero, section heads and card rows sit on formdeck's lines, apart from the side panel's default width (248 against 232 px).

### src/ui/desktop-shell.ts, src/app.ts, src/styles/shell.css, src/ui/home.ts · the open sculpt's name in the title row
- refers-to: src/ui/desktop-shell.ts :: documentTitle (new); src/app.ts :: buildShell (.bar-doc inside .spacer); src/styles/shell.css :: .bar-doc, .appbar .spacer; src/ui/home.ts :: setCurrent
- kind: rationale
- logged: v1.20.0 · 2026-11-15
The family's title row shows the document's name; the page never called `set_window_title` and the bar had no place for it. `setCurrent` now hands the name to `documentTitle`, which writes it into `.bar-doc`, a label inside the bar's spacer (so it takes only space the spacer had, moves nothing, and leaves the spacer a drag region: the label has no pointer events), sets `document.title` to "name · FormSculpt" and, in the desktop app, calls `set_window_title` so the system frame and the task switcher carry it. An unsaved scene reads "Untitled sculpt"; with no sculpt open the title is "FormSculpt" and the label is empty. The tablet and ZUI layouts have no app bar, so there the name is in the window title only.

### src/ui/home.ts, src/ui/menus.ts · Preferences is a command
- refers-to: src/ui/home.ts :: homeCommands (app.preferences); src/ui/menus.ts :: EDIT
- kind: rationale
- logged: v1.20.0 · 2026-11-15
The family's Edit menu ends with Preferences and the macOS application menu carries it under About; the dialog existed (Home's two preferences) but no command opened it, so neither menu had the row. `app.preferences` (Mod+,) opens that dialog; Edit lists it last, `NativeMenus` already adds it to the application menu when the command exists, and Home's own Preferences item runs it.

Checked on the final build: type check, production build, i18n check (1470 of 1470, no new string), and Playwright scripts kept outside the repo: the first-time walk on the service (53 steps: template, strokes, symmetry, remesh, subdivide, paint, undo and redo, Save, New Scene, undo of New Scene then Save leaving one entry, Recent, duplicate, Trash, restore, delete permanently, Empty Trash, OBJ and GLB in, OBJ, STL and GLB out and in again, narrow windows), every row of the panel layout's eleven menus clicked, the palette, Preferences from Edit and by Mod+,, the five themes over a reload, the three layouts' Home buttons, and the same Home paths under 4x CPU and a slow network with no late shift and no stale scene shown. Not run: macOS and Windows, the desktop shell.

## formsculpt 1.21.0 · the window and Home

### src/ui/home.ts · HomePrefsDialog and the confirm-bar discard question
- refers-to: src/ui/home.ts :: HomePrefsDialog (removed), homeCommands (app.preferences removed), preferences, guarded
- kind: removed-code
- logged: v1.21.0 · 2026-11-16
Home's two-checkbox dialog and its `app.preferences` command are gone; `src/ui/preferences.ts` (`PreferencesDialog`, registered in `src/app.ts` `wireChrome`) gathers theme, layout, language, Menus in Window, the two Home preferences and the key map, each through the existing command or setting. `preferences()` now only runs the command. `guarded()` asked on Home's confirm bar; it now asks the quit gate's own question through `askUnsaved()`. Removed code, quoted:

```ts
class HomePrefsDialog extends Dialog {
  private readonly launch: HTMLInputElement;
  private readonly lastClose: HTMLInputElement;
  constructor(changed: () => void) {
    super('Preferences', 440);
    const row = (label: string): HTMLLabelElement => fromHtml<HTMLLabelElement>(`<label class="fs-home-check"><input type="checkbox"><span>${label}</span></label>`);
    const a = row('Show Home Screen at Launch');
    const b = row('Show Home Screen When the Last Document Closes');
    this.launch = a.querySelector('input') as HTMLInputElement;
    this.lastClose = b.querySelector('input') as HTMLInputElement;
    this.body.append(a, b);
    this.launch.addEventListener('change', () => { updatePrefs({ autoShowHome: this.launch.checked }); changed(); });
    this.lastClose.addEventListener('change', () => { updatePrefs({ homeOnLastClose: this.lastClose.checked }); changed(); });
    this.button('Close', 'primary', () => this.close());
  }
  show(): void {
    const p = loadPrefs();
    this.launch.checked = p.autoShowHome;
    this.lastClose.checked = p.homeOnLastClose;
    this.open(this.launch);
  }
}
```

and in `guarded`: `else home?.ask(t('This sculpt has changes that are not saved. Discard them?'), t('Discard'), go);`

### src/ui/home.ts · Save As, Rename, Open Recent, Close Sculpt
- refers-to: src/ui/home.ts :: saveSculptAs, keptInLibrary, closeSculpt, Home.renameSculpt, askName, recentList, recentCommands, homeCommands (file.save_as, file.close, file.recent.N); src/ui/menus.ts :: FILE
- kind: rationale
- logged: v1.21.0 · 2026-11-16
Save As and Rename use the app's own `PromptDialog` (it gained an OK label); a name the service refuses comes back as an error toast and the dialog asks again with what was typed. Save As takes the viewport picture once, before the dialog. Open Recent is ten fixed command slots whose label and enabled state follow `recentList` (the same list Home's Recent row shows, pinned first, hidden left out), so the native menu changes labels in place; it rebuilds only when the number of entries changes (its signature check). `renderSculpts` keeps the list and asks the native menu to refresh. Close Sculpt asks the unsaved question, runs New Scene (undoable, as before) and shows Home.

### src/ui/home.ts · LOCAL_TEMPLATES
- refers-to: src/ui/home.ts :: LOCAL_TEMPLATES, Home.load, createSculpt
- kind: warning-context
- logged: v1.21.0 · 2026-11-16
A copy of the service's `TEMPLATES` kinds and arguments (`backend/app/services/library.py`) for the browser engine, where Home builds the starting mesh in the window's own engine. Keep the two lists in step. On the browser engine Recent, the Recent page and the Trash say the library needs the service.

### src/ui/home.ts · setPreview writes only on a change
- refers-to: src/ui/home.ts :: setPreview (blank, failed url)
- kind: fix
- logged: v1.21.0 · 2026-11-16
A card whose picture failed to load fell back to its glyph and cleared `data-want`; the next render of the same card (any Home load, a pin, a rename) saw `data-want` differ from the URL and set `src` again, unhid the glyph's partner and hid it again when the load failed once more: attribute writes under `#app` with nothing changed. The failed URL is kept on the preview box and not retried until the URL changes (a new `thumbAt`), and `blank` writes `data-want` and `data-failed` only when they differ.

### src/ui/engine-notice.ts · Retry reloads
- refers-to: src/ui/engine-notice.ts :: showEngineNotice; src/app.ts :: chooseEngine (returns whether it fell back)
- kind: rationale
- logged: v1.21.0 · 2026-11-16
Shown only when the service did not answer at load, not for `?engine=wasm`. Retry reloads the page after the unsaved question instead of switching engines live: the terminal, the agent link and the status poll are wired once at boot from the engine chosen then. A browser-engine Save (the download) counts as saved, so the question's Save path can finish.

### src/ui/theme.ts · THEME_EVENT
- refers-to: src/ui/theme.ts :: applyTheme, THEME_EVENT; src/ui/terminal-dock.ts :: token, constructor; src/app.ts :: wireBackdrop
- kind: rationale
- logged: v1.21.0 · 2026-11-16
`applyTheme` fires `formsculpt-theme`. Open terminals take the new colours; their tokens are read from `body`, where the theme classes set them (they were read from `html`, which never changed). The viewport backdrop takes the theme's `--viewport-top`, `--viewport-bottom` and grid colour unless the person saved their own colours.

### src/ui/desktop-shell.ts · what counts as unsaved
- refers-to: src/ui/desktop-shell.ts :: noteScene, sceneSaved, unsavedWork, keepSaved, askUnsaved; src/app.ts :: refreshNow
- kind: rationale
- logged: v1.21.0 · 2026-11-16
The saved mark holds the whole object summaries, the saved views and groups, the history position and the trail of done steps (strict), the same without revisions (loose), and survives a reload of the tab in sessionStorage. A change at the saved position or a history branch below the saved point marks the scene as overwritten even if its values come back; a difference in revisions alone (undo then redo) does not count. `refreshNow` passes the whole scene summary.

### src/app.ts, src/ui/scene-dock.ts · Delete and Backspace
- refers-to: src/app.ts :: wireChrome (window keydown); src/ui/scene-dock.ts :: objectList (tb-dock-objects)
- kind: rationale
- logged: v1.21.0 · 2026-11-16
`object.delete` by key runs only with the keyboard on the page, the viewport canvas, the panel's object list or the dock's object list (the new `tb-dock-objects` class), never on a slider, check box or the dock's layer list.

### src/ui/zbrush-layout.ts · keys on a focused control
- refers-to: src/ui/zbrush-layout.ts :: key
- kind: rationale
- logged: v1.21.0 · 2026-11-16
A printable key, Space or Tab with no Ctrl, Cmd or Alt is left to a focused button, link, check box or ARIA control, so Space presses the button and Tab moves focus instead of opening the QuickMenu or the tray.

### src/styles/menu.css, src/styles/home.css · the family look, the confirm bar
- refers-to: src/styles/menu.css :: .fs-menu, .fs-menu-item, .fs-scrim, .fs-dialog*, .fs-btn*, .fs-input, .fs-engine-notice, .fs-all-menus; src/styles/home.css :: .fs-home-confirm
- kind: rationale
- logged: v1.21.0 · 2026-11-16
The existing rules now carry formdeck's values on the family tokens (glass menus at radius 12 with 30 px rows at 14 px, formdeck's scrim, dialogs at radius 14 on surface-2, 34 px foot buttons, the white-on-dark primary from `--cta-*`, 32 px fields). The confirm bar takes formfabric's negative margins, so its height adds up to zero and the rows under it never move. The Menu button of the tablet and ZUI layouts hides where native menus exist.

### src/ui/home.ts, src/app.ts · the library link after an undone New Scene
- refers-to: src/ui/home.ts :: closed (depth, undone), homeSceneEnded, reopened, homeUndid, saveSculpt; src/app.ts :: run
- kind: fix
- logged: v1.21.0 · 2026-11-16
The link came back only from the refresh right after the undo, and only while New Scene still sat in the redo slot. If that refresh's `get_history` failed, the sculpt stayed "Untitled sculpt": the next Save made a new library entry, and after any edit the redo was gone and the link could never return. Now the window's own undo reply (`undone` "New Scene" at the closed depth) marks the closed record, and any later successful history read relinks while the done trail still starts with the closed trail and does not hold that New Scene again; the old exact-trail rule stays for undos from elsewhere. Save refreshes first, so it decides on a current read. A memory or step limit can drop old steps, so the trail alone (without the undo reply) is never taken as proof: that would let a Save overwrite the closed sculpt.

### src/styles/home.css · check boxes in the accent
- refers-to: src/styles/home.css :: .fs-home-check input
- kind: rationale
- logged: v1.21.0 · 2026-11-16
formdeck's Preferences check boxes use `accent-color: var(--accent-color)`; the formsculpt ones were the browser's blue.

## formsculpt 1.22.0 · the agent dock 2.2.0

### src/dock · the shared module, byte for byte
- refers-to: src/dock/ (16 files), src/dock/MANIFEST.json
- kind: rationale
- logged: v1.22.0 · 2026-11-20
Copied with `cp` from FormVis 9480a07, module version 2.2.0: every file matches its SHA-256 in `MANIFEST.json`, none missing or extra, and `./formsculpt agents check` holds it there. Nothing in the folder is edited here; a change comes only as a whole new module version. The folder compiles with the contract's strict options (`noUnusedLocals`, `noUnusedParameters`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `verbatimModuleSyntax`, `noImplicitOverride`, `noImplicitReturns`).

### src/dock-adapter.ts · the adapter and the commands
- refers-to: src/dock-adapter.ts :: DockHost, registerDock, adapter, socketChannel, legacy; src/app.ts :: boot; src/main.ts; src/ui/i18n.ts :: SKIP
- kind: rationale
- logged: v1.22.0 · 2026-11-20
`registerDock` takes the old `registerTerminal`'s place and host, mounts the module once at boot into `#app` (the `dock` grid area of all three layouts) and keeps the four commands and their ids, keys and toolbar buttons (`view.terminal` Mod+J, `view.newTerminal`, `agent.claude` Shift+Mod+J, `agent.chat` Alt+Mod+J), so menus, the palette, saved shortcuts and the layouts' agent buttons keep working. Tabs: Chat, shell, Claude Code, Codex, Cursor, Antigravity, none on the browser engine. The terminals go through the command bus (`terminal.list`, `terminal.open`, `claudecode.open`, `terminal.agent`, `terminal.restart`, `terminal.close`) and the socket `/api/terminal/{id}`; status through `terminal.agents`, falling back to `claudecode.status` on an engine that does not know it. Chat is formsculpt's own `ChatPane`, given through `chat.pane`: it is shown in the module's host, loads its conversation when shown, and the ask line sends to it on the Chat tab with the scene context and note, and elsewhere opens Claude Code with the text and the context, as the old line did. The pane's "Open in Claude Code" calls the module's `claude(undefined, session)`. `consent` and `storedChoice` are left out: outside agents are asked in the window by `AgentLink`, as before. `canDockRight` is false because each layout gives the dock a row. The old height (`formsculpt.dock_h`, a number) is read once by a legacy reader into `formsculpt.dock`; the page translator now skips `.ft-notranslate` instead of the removed `.fl-dock-tab-title`.

### index.html, src/styles · tokens and the reserved row
- refers-to: index.html (the pre-paint dock script); src/styles/dock-tokens.css (new); src/styles/shell.css :: #app; src/styles/chat.css (was dock.css)
- kind: rationale
- logged: v1.22.0 · 2026-11-20
The module's `--dock-*` tokens map onto formsculpt's in `dock-tokens.css`; `z-index` comes from `--z-raised` and `--z-overlay`. The row the dock takes is `--dock-h` in each layout's grid, set from `:root[data-ft-dock="open"]` and `--ft-dock-size`, and a script in `index.html` sets those before the first paint from `formsculpt.dock` (or the old height), so a dock restored open does not push the viewport after load. The module's stylesheet and the token file load from `main.ts` with the others, before the reveal. `dock.css` moved to `chat.css` and keeps only the Chat pane's rules and the shared `cv-*` controls; the token block now sits on `.fl-chat`. Removed code, quoted in full: `#app.is-dock-open { --dock-h: min(var(--dock-open-h, 280px), 70vh); }` from shell.css; from the old dock.css, the `.fl-dock`, `.fl-dock-rsz`, `.fl-dock-head`, `.fl-dock-tabs`, `.fl-dock-tab`, `.fl-dock-tab-x`, `.fl-dock-head .cv-tt-btn`, `.fl-dock-stage`, `.fl-term`, `.fl-dock-empty`, `.fl-dock-ask`, `.fl-dock-ask-mark`, `.fl-dock-ask-input` and `.fl-dock svg` rules, in full in blob 63af39e (`git show 63af39e`).

### src/ui/terminal.ts, src/ui/terminal-dock.ts · removed
- refers-to: src/ui/terminal.ts (blob 1cc95a4), src/ui/terminal-dock.ts (blob c53d05b)
- kind: rationale
- logged: v1.22.0 · 2026-11-20
The old dock, superseded by the module: `registerTerminal` (the section, its resizer and the four commands) and `TerminalDock` (tabs, xterm, the socket, the Chat tab and the ask line). The two files run to 410 lines, so they are quoted by their blob ids at e86e994 rather than inline (`git show 1cc95a4`, `git show c53d05b`). Checked in headless Chrome at CPU throttling 4 against the booted service serving the built window: the dock opens with Chat, a new shell tab printed `dock-ui-42` for `echo dock-ui-$((6*7))`, the More agents menu listed Codex, Cursor and Antigravity with their install lines, a MutationObserver on `#app`'s children saw no node added or removed across two opens and closes (17 children before and after), and the console had no errors.

## formsculpt 1.23.0 · the window key

### src/io/window-key.ts · the window claims its key before its first request
- refers-to: src/io/window-key.ts :: startWindowKey, keyedFetch, keyMessage; src/main.ts; src/dock-adapter.ts :: socketChannel; src/engine/stroke-client.ts :: open
- kind: rationale
- logged: v1.23.0 · 2026-11-20
The engine now refuses writes, sockets and the window's poll without the window key (backend log, `app/core/window_key.py`). `main.ts` calls `startWindowKey` before the language tables and before `start`, so nothing leaves before the key is held. The key comes from `window.__FORMSCULPT_WINDOW_KEY`, set by the desktop shell's initialization script only on the engine's own origin and deleted at once; from source, the page reuses a key kept in `sessionStorage` when the engine still accepts it (a reload), else claims it once with `POST /api/window/key`. `window.fetch` is wrapped once: a request to the page's own origin waits for the claim and carries `X-Formsculpt-Window-Key`; other origins pass untouched. One wrapper instead of a header at each of the twenty call sites, so a new call site cannot forget it. The two sockets send `{"type": "key", "key": ...}` as their first message: the terminal socket from a `once` open listener registered before any other, the stroke socket in `onopen` before the socket is handed out. With the browser engine and no service the claim fails quietly and requests go out as before.

## formsculpt 1.24.0 · the event stream and chat images

### src/io/window-key.ts · a one-time ticket for the event stream and chat images
- refers-to: src/io/window-key.ts :: streamTicket, ticketed; src/io/events.ts :: Events.start, Events.open; src/ui/chat-pane.ts :: images
- kind: rationale
- logged: v1.24.0 · 2026-11-20
The engine now keys `/api/events` and `/api/chat/image/{name}` (backend log, same version). An `EventSource` and an `img` element cannot send a header, so `ticketed(path)` asks `POST /api/window/ticket` through the keyed fetch and returns the path with `?ticket=`. `Events.open` makes a new `EventSource` with a fresh ticket each time: the browser's own retry reuses the spent address, gets 403 and closes the source, and the `CLOSED` branch of `onerror` opens again with a new ticket after 1.5 seconds (FormPDF's shape); `onopen` and `onerror` still report the connection state. `start` guards with `started`, since `source` is only set once the ticket has come back. Each Chat picture asks for its own ticket and sets `src` when it arrives; the element keeps its width and height, so nothing moves when the picture lands.

## formsculpt 1.25.0 · the shared panel 2.2.1 and four programs named

### src/dock · the shared panel module is 2.2.1
- refers-to: src/dock/CONTRACT.md, src/dock/MANIFEST.json, src/dock/strings.ts :: tourInstalledBody, tourReadyBody
- kind: rationale
- logged: v1.25.0 · 2026-11-20
Every file of the folder copied whole from FormVis commit 23b01889 (the family's 2.2.1), so all 16 files now hash the same as FormVis's and `MANIFEST.json` lists 15 of 15 matching. Only three changed: the first-run guide's two sentences for a computer with Claude Code (`tourInstalledBody`, `tourReadyBody`) now end with "Codex, Cursor and Antigravity each get a button of their own here when they are on this computer.", `CONTRACT.md` says 2.2.1 and has its Module 2.2.1 section, and the manifest carries the version and the two new hashes. The adapter needs no change: 2.2.1 changes no type. The guide's sentences are not in this app's language tables (the adapter passes the English through `t`, which falls back to it), so no table changed for them. `canDockRight` stays false: each of the three layouts gives the panel a row under the viewport (the 1.22.0 entry above), so the panel opens at the bottom only.

### src/ui/home.ts, src/i18n · the start page names all four programs
- refers-to: src/ui/home.ts :: the Agents entry; src/i18n/strings.json and the 23 full language tables :: "Claude Code, Codex, Cursor, Antigravity"
- kind: rationale
- logged: v1.25.0 · 2026-11-20
The start page's Agents entry read "Claude Code, Codex, Cursor"; it now reads "Claude Code, Codex, Cursor, Antigravity", the family's order. The entry is marked `translate="no"` and every table kept the program names as they are, so the key and each of the 23 full tables changed together to the new sentence with the same value; `es-MX` and `fr-CA` are regional overrides without it. `./formsculpt i18n extract` on a scratch copy finds the new key where it now stands (it also lists older differences in `strings.json` that are not part of this change, so the file was edited by hand rather than written again), and `./formsculpt i18n check` reports no placeholder mismatch. A search of every tracked file outside the logs and the changelog for Codex or Cursor found no other sentence that lists the programs without Antigravity. Program names are not translated, so no native speaker had anything to read here.

## formsculpt 1.26.0 · the agent panel at the viewport's right

### src/dock-adapter.ts, index.html, src/styles · the panel moves to the right in all three layouts, and back
- refers-to: src/dock-adapter.ts :: canDockRight (removed); index.html :: dock boot script (side, w); src/styles/dock-tokens.css :: --dock-h, --dock-w, grid area dockr; src/styles/shell.css :: #app, #app.panel-left, the translucent stage; src/styles/zbrush.css :: #app.zb grid; src/styles/tablet.css :: #app.tablet grid, the stage as a size container, @container (max-width: 1239px)
- kind: rationale
- logged: v1.26.0 · 2026-11-20 (written in 1.27.0; the change is commit 4c3c5ac)
What moved. `canDockRight: () => false` is gone from the adapter, so the shared panel's side button works here as in the other Form apps; the entries above that say the panel opens at the bottom only describe 1.22.0 to 1.25.0. The boot script reads `side` and `w` from `formsculpt.dock` and sets `data-ft-dock-side`, `data-ft-dock-w` and `--ft-dock-wsize` on `html` before first paint. In `dock-tokens.css`, `--dock-h` applies only when the side is not right, `--dock-w: min(var(--ft-dock-wsize), 50vw)` when it is, and the panel takes the grid area `dockr`. Each layout's grid (`shell.css` and its panel-left variant, `zbrush.css`, `tablet.css`) gains a column `var(--dock-w, 0px)` directly after the viewport's, every area row one name wider, and the viewport's column became `minmax(0, 1fr)`, so the panel opens beside the viewport and nothing to the right of that column moves; with translucent panels the viewport spans only up to that column while the panel is open on the right.

The 1240 px rule. In the tablet layout the two top corner bars (`.tb-tl` at the left, `.tb-tr` at the right) sit in the viewport, which is narrower with the panel at its right. The viewport (`#app.tablet .stage`) is now a size container, and `@container (max-width: 1239px)` puts `.tb-tr` at top 76 px, a second row under the left bar at its own right edge, and gives the views, cube and tool palette `--tb-under: 144px`, one row lower. The number comes from measuring both bars in all 26 languages at 1440 px: the widest pair is Russian, 591 + 621 = 1212 px, plus the 8 px margin at each side and a gap between them, which is about 1240; English needs 1089 + 16. It is a container query on the viewport, not the window, so it also fixes an overlap the tablet layout already had in a window about 1000 px wide with the panel at the bottom (the right bar started at 1000 - 8 - 516 = 476 px, the left one ended at 581).

What was verified. The frontend built and served by the engine, headless Chromium at 1440 by 900, CPU 4x through CDP, a requestAnimationFrame sampler started 400 ms before each click on the panel's own side button, positions of every child of `#app` and of the viewport before and after, and a reload after moving right. Panel layout: bottom, panel 0,594,1440,280 and viewport 48,44,1112,550; right, panel 720,44,440,830 and viewport 48,44,672,830; rail and inspector changed height only. ZUI: right, panel 618,118,440,782 and viewport 78,118,540,782; the shelves, divider and tray changed height only. Tablet: right, panel 1000,0,440,900 and viewport 0,0,1000,900; the right corner bar went to its second row (476,76) and the views, cube and palette one row lower. In every direction: one change of geometry, the canvas backing store resized once, 0 nodes added or removed under `#app` or the viewport, the same viewport, canvas and panel elements, the corner bars never overlapping, the side kept after a reload, no console error. In the tablet layout at a 1000 px window with the panel at the bottom: left bar 8,8,573,62, right bar 476,76,516,62, no overlap. The window check passed 2 of 2 and the backend suite 287 of 287 on that commit and on the 1.26.0 release.

## formsculpt 1.27.0 · AMOLED Black

### src/ui/theme.ts, src/ui/family-themes.ts · the amoled profile
- refers-to: src/ui/theme.ts :: ThemeName, NAMES, applyTheme; src/ui/family-themes.ts :: FAMILY_OLED, FAMILY_PROFILES['amoled'], applyFamilyColours, familyBackground; src/app.ts :: themePick, view.theme_amoled; src/ui/menus.ts :: Theme; src/ui/preferences.ts :: THEMES
- kind: rationale
- logged: v1.27.0 · 2026-11-20
The family's true-black theme for OLED screens (`/AMOLED_SPEC.md` of the family; FormTxt's is the reference, FormCel's family table carries the same row). It is a row of the family table, `amoled`, with the spec's values: every ground and `--canvas-bg` `#000000`, `--bg-tertiary` `#141414` (inputs, raised buttons and selected rows have no other fill), borders `#262626` and `#3a3a3a`, text `#ededed`, `#a6a6a6`, `#858585` (17.94, 8.63 and 5.69 to 1 on black, measured from the computed tokens), and High Contrast's grid line. The accent stays the window's own. It is reached two ways, both through that one row: the window's own picker gains a sixth entry, AMOLED Black (`view.theme_amoled`, the Theme menu, Preferences and the View section), and Form family theme follows it when the shared setting names `amoled`, which before this fell back to Studio. `applyFamilyColours` now takes the profile's id (or null) instead of a flag, writes the row's colours on `body` as before, and sets `data-oled` on `html` for an id in `FAMILY_OLED`, removing it for every other; the attribute is only touched when it changes. `familyBackground` takes the id too. The label "AMOLED Black" is in `strings.json` and the 23 full tables, with the family's wording (FormSurface's tables); `es-MX` and `fr-CA` keep only what differs from their parent, which here is nothing. No native speaker has read them.

### index.html · theme boot script, the amoled row
- refers-to: index.html :: critical style `html[data-oled]`; inline script :: OLED, FAMILY['amoled'], own.theme === 'amoled'
- kind: rationale
- logged: v1.27.0 · 2026-11-20
The boot script is the second copy of the family table, so the same `amoled` row is added there, with `OLED = { 'amoled': 1 }`. A saved `amoled` choice (or Form family theme with the shared setting on `amoled`) paints the root `#000000`, sets `data-oled` on `html` before anything is drawn, and writes the row on `body` the moment it exists, as Form family theme already did. The critical style paints `html, body` `#0a0a0a` until the stylesheets arrive; `html[data-oled], html[data-oled] body` is `#000000` there, so the first frames are black too. Checked cold with `amoled` saved, in headless Chromium at 1440 by 900, CPU 4x, 150 ms latency and 1.6 Mbit/s, the cache off, every frame captured with the screencast: the five window samples and the corners and centres of the bar, rail, inspector, viewport and Home were `#000000` on every frame from the navigation on (cold load and a reload that ignores the cache).

### src/styles/tokens.css, dock-tokens.css, zbrush.css, tablet.css · the true-black exceptions
- refers-to: tokens.css :: `:root[data-oled], :root[data-oled] body`; dock-tokens.css :: `:root[data-oled]`; zbrush.css :: `:root[data-oled] #app.zb` and three surface rules; tablet.css :: `:root[data-oled] #app.tablet`, its translucent variant
- kind: rationale
- logged: v1.27.0 · 2026-11-20
Every rule hangs on `data-oled`, never on the theme id. The derived tokens are declared on `:root, body` here, so the exceptions are too. `--bg-hover` and `--border-soft` are 10% and 12% white (6% and 8% are too close to black to read); `--bg-node` is the secondary ground (its mix of `--bg-tertiary` gave `#040404`, the fill of menus, dialogs and the glass); `--surface-1` is the primary ground (its mix gave `#090909`); `--line-0` is the border colour (its mix with black vanished on black); the viewport's gradient, `--viewport-top` and `--viewport-bottom`, is black. The terminal reads its colours from `html`, where this app's theme rows do not reach (they are written on `body`), so `dock-tokens.css` gives `html[data-oled]` the black ground and `#ededed` text for the terminal; the shared panel folder is untouched. The ZUI layout and the tablet layout have palettes of their own: under `data-oled` the ZUI's grounds and shelves are black, its raised buttons `#141414`, its lines the border colour, its title bar, divider (outlined by two inset border lines) and viewport black, and the LightBox black at 96%; the tablet's floating bars and panels are black with `#3a3a3a` outlines (they float over the black viewport, so the lighter border marks them), raised controls `#141414`, and 66% black with translucent panels. Its blue labels, yellow choice and tool colours stay, as they do under High Contrast. An audit of every element over 12,000 px² with a non-black background, in all three layouts with a sculpt open and the panel open, found only the panel layout's viewport (a black to black gradient); screenshots in all three were read back.

### src/viewport/gl-renderer.ts · hexColor reads three-digit colours
- refers-to: src/viewport/gl-renderer.ts :: hexColor
- kind: rationale
- logged: v1.27.0 · 2026-11-20
The build minifies `#000000` in a stylesheet to `#000`, and `hexColor` took six digits only, so the viewport kept its default grey gradient (`#27272a` at the top) under a black theme token; High Contrast's black `--viewport-bottom` met the same. A three-digit colour is now read as each digit doubled. After it, the viewport samples at its corners are `#000000` under AMOLED Black.

### src/ui/dom.ts · setText changes the text in place
- refers-to: src/ui/dom.ts :: setText
- kind: rationale
- logged: v1.27.0 · 2026-11-20
`setText` set `textContent`, which swaps the element's text node for a new one. A theme switch redraws the viewport once, which writes the frame time, so every switch replaced one node. When the element holds exactly one text node, its `data` is now changed instead; otherwise `textContent` as before. A live switch between Studio Dark and AMOLED Black, and back, in each of the three layouts under CPU 4x: no element added or removed (3,277 elements under `#app` and the overlay root before, between and after, the same boxes), and the only node changes left are the terminal's own: xterm rewrites the text of its four style blocks and re-renders its cursor span when its colours change (five swaps each way), which is the shared panel module's terminal applying the new colours. With no switch, the same 2.4 seconds saw no node change at all.

## formsculpt 1.27.0 · the Show Terminal text

### src/dock-adapter.ts, src/i18n · Show Terminal says where the panel can be
- refers-to: src/dock-adapter.ts :: view.terminal description; src/i18n/strings.json, the 23 full tables and fr-CA :: the same key
- kind: rationale
- logged: v1.27.0 · 2026-11-20
The command's description read "Shows or hides the terminal dock under the viewport; ...", true only while the panel sits at the bottom; since 1.26.0 its side button moves it to a column at the viewport's right. It now reads "Shows or hides the terminal dock, under the viewport or at its right; programs keep running while it is hidden.", which is true on both sides. The English is the tables' key, so the key and every table changed together, each translation by hand from its own earlier wording with only the place widened (under the viewport or to its right); `fr-CA` carries its own copy (it drops the space before the semicolon), `es-MX` has none and follows `es`. `./formsculpt i18n check` reports no placeholder mismatch and every full table at 1480 of 1480; `./formsculpt i18n extract` on a scratch copy finds the new key and not the old one. No native speaker has read the new sentences.

## formsculpt (next release) · third-party notices in About

### src/ui/notices.ts, src/ui/app-dialogs.ts, src/styles/menu.css, src/i18n · About formsculpt shows the licence texts
- refers-to: src/ui/notices.ts (new) :: thirdPartyNotices; src/ui/app-dialogs.ts :: AboutDialog; src/styles/menu.css :: .fs-notices, .fs-notices-text; src/i18n/strings.json and the 23 full tables :: three new keys
- kind: rationale
- logged: next release · 2026-11-29
About formsculpt (Help menu) gains a closed "Third-party notices" section. The first time it opens it fetches `/api/notices` (THIRD-PARTY-NOTICES.txt, served by the engine) into a scrolling preformatted block; when the fetch fails it says the same text is in THIRD-PARTY-NOTICES.txt beside the app and tries again on the next open. The text itself is not translated (`translate="no"`); the summary, the loading line and the failure line are in every full table. strings.json gained only these three keys: a fresh `./formsculpt i18n extract` on main also adds and drops other keys that are out of date there, which this change leaves alone.

## formsculpt 1.28.0 · menus under the bar

FORM-MENU-OVERLAP-FIX (guide 1.2.0), ported from FormVis 2.8.3 and 2.8.4.

### src/ui/menu.ts, src/app.ts · bar menus open under the bar, at most three quarters of the window
- refers-to: src/ui/menu.ts :: MENU_SHARE, MENU_PAD, menuCap (new), PopupMenu.floor (new), PopupMenu.openUnder (new), PopupMenu.openBeside, MenuBar.open; src/app.ts :: wireChrome (allMenus)
- kind: rationale
- logged: v1.28.0 · 2026-11-30
`MenuBar.open` placed its menus with `openAt`, the right-click routine: a menu taller than the room under the bar was flipped above its point and clamped to 4 px from the window top, over the bar, with only the stylesheet's `calc(100vh - 8px)` as a cap. Submenus clamped their top to 4 px the same way. Now the bar and the ZUI title strip's all-menus button call `openUnder`, which keeps the top at the button's bottom plus 4 and sets an inline `max-height` of `menuCap(top)` (75% of the window, never past its bottom less 4 px) while the panel is still `visibility: hidden`, so it never paints at the wrong size. `openBeside` reads the floor of the menu its row hangs from, takes the same cap before measuring, and never puts a submenu's top above that floor. The bar already closes its menu on `resize`. Removed:

```ts
    b.menu.openAt(r.left, r.bottom + 4);
```

```ts
      allMenus.openAt(r.left, r.bottom + 4);
```

```ts
    const pad = 4;
    const y = Math.max(pad, Math.min(row.top - pad, window.innerHeight - h - pad));
```

### src/ui/menu.ts, src/ui/home.ts, src/styles/menu.css · the more-below hint
- refers-to: src/ui/menu.ts :: MENU_MORE, showMenuMore (new), PopupMenu.list (new), constructor (scroll on the list), setItems, items, showSub (subTop), openAt, openUnder, openBeside, showMore (new); src/ui/home.ts :: Home.menuList (new), constructor, openMenu; src/styles/menu.css :: @property --menu-more, .fs-menu:not([hidden]), .fs-menu-list, .fs-menu-more, .has-more, .no-fade
- kind: rationale
- logged: v1.28.0 · 2026-11-30
A menu cut off by its cap now says so: the bottom rows fade into the menu's own glass and a 56 by 12 px pill with a down chevron sits 6 px above the bottom edge while rows remain below; both go in 160 ms at the last row and come back over 490 ms. The menus are see-through glass, so a gradient over the rows would show as a band and a mask on the panel would fade its border and shadow: the panel is now a card that does not scroll (`.fs-menu:not([hidden])` is a flex column with `overflow: hidden`), holding `.fs-menu-list`, which scrolls and carries the mask, and the pill. `max-height` stays on the panel. Every place that put rows on the panel or read them (`replaceChildren`, `appendChild`, `items`, `subTop`, each `scrollTop = 0`) uses the list. `showMenuMore` sets `has-more` exactly when the list has more than 1 px below; on opening it runs under `no-fade` while the panel is still hidden, so the hint is in its end state on the first painted frame and never fades in; the list's `scroll` runs it again. `scroll-padding-block-end` keeps a row focused with the arrow keys out of the fade. The Home screen's card menu is a menu of its own (`fs-home-menu`, not a `PopupMenu`); it gets the same list and pill through the two exported helpers, since the new flex rule reaches it too. Nothing outside these files read a menu panel's children or `scrollTop`. The pill uses the menu's own `--glass-bg` and `--glass-border`; no colour, blur or spacing changed, and no z-index was added. The `.fs-menu` rule's `overflow-y: auto` and `max-height: calc(100vh - 8px)` stay: the first is overridden on the open card, the second by every inline cap. Removed:

```ts
    this.panel = fromHtml<HTMLElement>(`<div class="fs-menu fs-menu-${layer}" role="menu" hidden></div>`);
    this.panel.addEventListener(
      'scroll',
      () => {
        if (this.panel.scrollTop !== this.subTop) this.closeSub();
      },
```

```ts
    this.menu = fromHtml('<div class="fs-menu fs-home-menu" role="menu" data-no-i18n hidden></div>');
```

### src/ui/menu.ts, src/ui/home.ts · right-click menus keep under the bar, take the cap and the hint
- refers-to: src/ui/menu.ts :: barFloor (new), PopupMenu.openAt; src/ui/home.ts :: Home.openMenu; src/app.ts :: wireContextMenus (callers, unchanged)
- kind: rationale
- logged: v1.28.0 · 2026-11-30
Every menu opened at a point goes through `openAt`: the viewport's, the object rows', the pin menu of a panel button, and the toolbar grip and button menus (`wireContextMenus`). `openAt` still clamped its top to 4 px from the window top with only the stylesheet's cap, so a long one could cover the menu bar. It now takes a floor from `barFloor()`, the bottom of `.fs-menubar` plus 4 px, or the window top plus 4 px when the bar has no height (the ZUI and tablet layouts, and macOS with the system menu bar, where `.has-native-menus` hides it). It sets `max-height: menuCap(floor)` while hidden, before measuring, and never puts the top above the floor; the pointer-corner placement (below and right, flipped above or left when there is no room) is unchanged. Their submenus read that floor through `root()` in `openBeside`. The Home screen's card menu covers the whole window with Home, so its floor is the window top: `menuCap(4)` before measuring, its own placement unchanged. Removed:

```ts
    const top = Math.max(4, Math.min(fitsBelow ? y : y - h, window.innerHeight - h - 4));
```

### src/engine/browser-engine.ts, engine-worker.ts, engine-thread.ts, wasm.ts, service.ts, stroke-client.ts, src/app.ts, vite.config.ts · the browser engine off the main thread
- refers-to: src/engine/browser-engine.ts :: BrowserEngine (new: load, call, stop, the engine calls as promises); src/engine/engine-worker.ts (new: OPS, spawn, load, transferables); src/engine/engine-thread.ts (new); src/engine/wasm.ts :: ThreadStart (new), SHARED_PAGES, MAX_PAGES, THREAD_STACK, WasmEngine.load (threads, spawn), threads, memory; src/engine/service.ts :: local, useBrowserEngine, browserEngine, localFile (async), dispatch, uploadFile, fetchMesh, fetchBooleanPreview, fetchTriplanarPreview, fetchCatalogue; src/engine/stroke-client.ts :: MAX_IN_FLIGHT, inFlight, pending, sendLocal; src/app.ts :: chooseEngine; vite.config.ts :: worker.format
- kind: rationale + removed
- logged: v1.29.0 · 2026-12-09
A Discord report said the app is slow in a browser and blamed WebGL. The renderer was not the cause: the desktop app draws 5.45M triangles through the same WebGL2 renderer. The browser engine (0.27.0 entry above) ran every command and every dab on the page's main thread, on one core. Measured in Chromium at `?engine=wasm` with no service, a sphere subdivided twice: a voxel remesh blocked the page 2.2 s (a hover waited 2.20 s); a 40-move stroke's main-thread profile was the engine itself (`refit_vertices`, `update_normals`, `vertices_in_sphere`, the stroke's dabs).

The engine now lives in a module worker (`engine-worker.ts`) and the page talks to it through `BrowserEngine`, whose calls mirror WasmEngine's but return promises, answered in the order made, byte results transferred. Every service.ts branch was already async and only gained awaits; `localFile` became async. When the page is cross-origin isolated (the dev server, the preview and the service already send COOP and COEP) and `fsc_engine_mt.wasm` loads, the worker runs the threaded build with `hardwareConcurrency` pool threads (at most 16), each an `engine-thread.ts` worker (native side log, 1.29.0); otherwise, or if any thread fails to start, the single-thread build in the same worker. Live strokes keep at most two samples in flight; a newer pointer move replaces the held one, and the stroke's end sends the held one first, so a slow dab never builds a queue behind the pen. `version()` is read once at load.

After, same machine and scene: the remesh blocks the page 0.13 s (a hover answers in 0.13 s, one 190 ms long task, most likely the remeshed mesh's upload, not profiled), and the stroke's main-thread profile holds no engine code at all, only the update patch and `bufferSubData`, tens of milliseconds over the stroke. What remains in both builds' long tasks is "(program)" time from this sandbox's software GPU (SwiftShader) drawing the 327k-triangle mesh, the open item logged at v0.24.0; there is no `readPixels` in the window. Checked in Chromium, isolated and not: the browser engine is chosen, a stroke changes the sphere, Undo restores the same pixels, Export downloads a GLB, no console errors, CLS 0. `tsc --noEmit` clean; the bundle builds the two workers.

Removed from wasm.ts: the `fsc_spawn` import (see the native log) and `const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), imports);`, which instantiated from bytes with the module's own memory. Removed from stroke-client.ts the synchronous body of `sendLocal`, which ran `engine.strokeBegin`, `engine.strokeSample` and `engine.strokeEnd` inline and handled the result before returning. Removed from app.ts `import { WasmEngine } from './engine/wasm';` and `const engine = await WasmEngine.load();`.

### src/viewport/gl-renderer.ts, viewport.ts, src/engine/service.ts, stroke-client.ts, src/app.ts · dynamic topology deltas patched in place
- refers-to: src/viewport/gl-renderer.ts :: GpuMesh.vroom, GpuMesh.troom, roomy, runs, GlRenderer.patchTopology, upload (vroom, troom); src/viewport/viewport.ts :: patchTopology; src/engine/service.ts :: TopologyDelta, parseTopology; src/engine/stroke-client.ts :: onTopology (delta), receive, sendLocal, StrokeResult.topology; src/app.ts :: strokes.onTopology, strokes.onEnd
- kind: rationale + removed
- logged: v1.30.0 · 2026-12-09
Each topology-changing sample made the window fetch, parse and upload the whole mesh, on the desktop and in the browser alike. The engine now sends an FSCT delta instead (native side log, 1.30.0). `patchTopology` applies it: the CPU copies grow through `roomy` (a view over storage with half again as much room, so most deltas allocate nothing), the index array becomes the drawn array (a mesh with hidden faces keeps its filtered copy and refetches), the GPU buffers are reallocated only when their room (`vroom`, `troom`) runs out and otherwise take `bufferSubData` over runs of touched items (closer than 64 apart share a run; past 256 runs, one), and the wireframe lines are dropped to be rebuilt when shown. It returns false, and the app fetches the whole mesh, when the mesh shows face groups or the UV checker, has hidden faces, would shrink, or the delta's paint does not match. Under the smooth preview the app fetches as before. The service's sample message gains `delta`, true when the delta follows as the next binary message; without it a topology change still fetches, so an older engine keeps working.

Found on the way: when a stroke ends the engine compacts the mesh, which renumbers vertices, but `onEnd` set the window's revision to the stroke's, so nothing fetched the renumbered mesh and the next vertex update could land on the wrong vertices. The end result's `topology` now leaves the revision behind, so the refresh fetches the mesh once per topology stroke.

Checked in Chromium at `?engine=wasm`: a dynamic topology stroke held at its end, built only from deltas, then released (the stroke ends and the window fetches the whole mesh): 0 of 885,360 canvas pixels differ, no console errors. Main-thread profile over the same stroke on a 327k-triangle sphere: 1.28.0 ran 10.4 s of script (9.9 s of it the engine, 0.38 s whole-mesh copies and uploads); now 0.15 s (patchTopology 16 ms, bufferSubData 24 ms). The rest of both is this sandbox's software GPU. The stroke, undo, export, CLS and console checks pass isolated and not. Removed from stroke-client.ts `if (msg.type === 'sample' && msg.topology) this.onTopology?.(this.objectId);` and `if (r.topology) this.onTopology?.(this.objectId);`; from app.ts `this.strokes.onTopology = (id) => this.refetch(id);`.

### src/viewport/gl-renderer.ts · stroke updates uploaded once per frame
- refers-to: src/viewport/gl-renderer.ts :: GpuMesh.dirty, GlRenderer.patch, GlRenderer.flush, GlRenderer.render, GlRenderer.patchTopology
- kind: rationale + removed
- logged: v1.32.0 · 2026-12-09
`patch` uploaded each vertex update as it arrived: three or four `bufferSubData` calls, and with face groups or the UV checker shown a whole-mesh refill and upload of the de-indexed copy (`refreshExpanded`). The desktop's stroke socket streams every sample, and the browser keeps several in flight, so a fast pen lands more than one update in a frame and all but the last upload were drawn by no frame. `patch` now copies into the CPU arrays and widens `dirty` (lowest and highest vertex, and whether paint changed); `flush` uploads that range and refreshes the copies once. `render` flushes every mesh first, and `patchTopology` flushes its mesh before it touches the arrays, so a delta still lands after every update before it. A paint array created by an update is still uploaded whole at once. A full upload (`upload`, context restore) makes a new GpuMesh with no `dirty`, so nothing stale is uploaded over it.

Measured in headless Chromium with the software GPU: each frame there takes about 140 ms, so updates never outrun frames and the call count is the same (267 to 270 over a 60-move stroke, before and after). The saving needs updates to outrun frames: k updates in a frame now make one upload instead of k, and one de-indexed refresh instead of k. Removed from `patch`: the per-update `bufferSubData` of paint, positions, normals and mask and `this.refreshExpanded(m);`, now in `flush`.

### src/viewport/gl-renderer.ts · stroke uploads by runs
- refers-to: src/viewport/gl-renderer.ts :: GpuMesh.dirty, GlRenderer.patch, GlRenderer.flush, runs
- kind: rationale + removed
- logged: v1.33.0 · 2026-12-09
One upload from the lowest to the highest changed vertex sent the whole mesh whenever a dab's vertices were spread over the array, which subdivision made the rule (native log, 1.33.0). `dirty` now keeps each update's vertex list; `flush` joins and sorts them and uploads the runs `runs` makes (items closer than 64 apart share one; past 256 runs, one span, as for topology deltas). Over the same 60-move draw stroke on a 327,680 triangle sphere in headless Chromium, the window sent 103 MB through `bufferSubData` in 270 calls before and 2.9 MB in 1,989 calls after. Removed: `dirty`'s `lo` and `hi` and the single-span upload in `flush`.

### src/engine/stroke-client.ts, wasm.ts, browser-engine.ts, engine-worker.ts, src/app.ts · held samples batched, the 64-bit engine
- refers-to: src/engine/stroke-client.ts :: held, sendLocal, sendHeld, applySample; src/engine/wasm.ts :: WasmEngine.strokeSamples, WIDE, widen, WasmEngine.load; src/engine/browser-engine.ts :: strokeSamples, load (wide); src/engine/engine-worker.ts :: OPS; src/app.ts :: chooseEngine
- kind: rationale + removed
- logged: v1.35.0 · 2026-12-09
With two browser engine samples in flight, the client kept only the newest of those that came meanwhile and dropped the rest, so a fast stroke in the browser had fewer dabs than the same stroke on the desktop, where the service runs every sample. It now holds them all (`held`) and, as soon as a slot frees (or at the stroke's end, before `end`), sends them as one `strokeSamples` call (fsc_stroke_samples) with one update back, as the service batches its socket. Driven from Node against a stand-in engine taking 20 ms a call, 100 samples at 250 Hz: 1.34.0 passed 43 of them to the engine in 43 calls, now all 100 in 37. The first sample still goes alone, so a stroke that starts off the mesh is still caught. Removed: `pending` and `if (next) this.sendLocal(engine, next);`.

`?engine=wasm64` loads /engine/fsc_engine64.wasm (native log, 1.35.0) single thread. Its addresses and lengths are i64, which JavaScript passes as BigInt; `widen` wraps the exports that take or return them (`WIDE`: argument positions and whether the result is one) so the rest of WasmEngine is unchanged, and `fsc_log` takes either. Checked in Chromium at ?engine=wasm64: the page fetched fsc_engine64.wasm, and a sphere, a subdivide, a draw stroke and an undo ran with no console errors.

### src/viewport/gl-renderer.ts, e2e/gpu_smooth.mjs, e2e/gpu_smooth_bench.py · de-indexed copies by corner, a cached shadow map, a GPU brush prototype
- refers-to: src/viewport/gl-renderer.ts :: cornerLists, GpuMesh.cornersOf, GpuMesh.serial, GpuMesh.edits, refreshExpanded, flush, patchTopology, render (shadow stamp), shadowStamp, shadowVP, uploads; e2e/gpu_smooth.mjs :: GpuSmooth, smoothCpu, gridProblem; e2e/gpu_smooth_bench.py
- kind: rationale + removed
- logged: v1.36.0 · 2026-12-09
1. With face groups or the UV checker shown, every frame of a stroke refilled the whole de-indexed copy (three corners a triangle) from the CPU arrays and uploaded all of it. `refreshExpanded` now takes the frame's changed vertices and rewrites only their corners, found through `cornersOf` (each vertex's corners in `drawn`, built once per mesh the first time it is needed, cleared when a topology delta replaces `drawn`), and uploads the sorted corners by runs. Over a 20-move stroke on the 1.3M sphere with automatic groups shown, in Chromium's profiler: refreshExpanded 299 to 38 ms, bufferSubData 259 to 15 ms. Checked: after three strokes, turning face groups off and on again (which rebuilds the copy from scratch) changed 0 of 885,360 canvas pixels. `fillExpanded` stays for building a copy.
2. The key light's shadow map (2048 square, every triangle again) was drawn on every frame that had shadows, the ground shadow or subsurface on. It depends only on the light's direction and the meshes, so `render` keeps a stamp of both (each mesh's id, `serial` for its upload, `edits` for the updates and deltas since, its material's blend and opacity and any gizmo preview) and draws the map again only when the stamp changes; a context restore clears it. Orbiting with shadows on and the light fixed in the world (Follows the view off) now reuses it on every frame: over a 30-step orbit of the 1.3M sphere under Chromium's software GPU, the main thread's long tasks went from 11.5 to 9.6 s. With the light following the view, as by default, an orbit moves the light and the map is drawn as before.
3. GPU brush prototype. gpu_smooth.mjs runs the Smooth brush's passes as WebGPU compute (one dispatch a pass, ping-ponging two buffers, all passes in one submission, one readback), on the same problem the engine builds for a dab (native log, 1.35.0): the dab's vertices then their neighbours outside it, neighbour indices, and each vertex's pull. gpu_smooth_bench.py checks it against the same passes on the CPU in f32 and times both, for one dab (9,500 vertices, 64 passes) and a whole-mesh smooth (916,080 vertices, 16 passes). Under Chromium's software adapter here, the GPU results equal the CPU's exactly (largest difference 0) and the timings are alike (50 and 50 ms, 846 and 1,064 ms), which says nothing of a real GPU: run it on one. It is not wired into strokes: the engine runs a dab synchronously, and a GPU pass is a round trip; wiring it means splitting the smooth dab into prepare, GPU and apply calls in the engine worker, worth doing only if a real GPU shows the dab-sized case coming out ahead.

Removed from `refreshExpanded`: `this.fillExpanded(m, ex);` and the whole-buffer `bufferSubData` of positions, normals and mask; from `render`: `const shadowMap = (L.shadows || L.ground || subsurface) && this.meshes.size > 0 ? this.renderShadow(keyWorld) : null;`.

### io/window-key.ts, ui/agent-link.ts · claim code, path tickets and the per-call question
- refers-to: src/io/window-key.ts :: claimCode, forgetClaim, claim, streamTicket, ticketed, pictureSrc; src/ui/agent-link.ts (SETTLE_MS, answered); src/ui/home.ts :: showPicture, the template dialog; src/ui/zbrush-layout.ts (LightBox strip)
- kind: rationale + removed
- logged: v1.36.1 · 2026-12-10
1. The window claims its key with the launcher's code from the `#claim=` fragment (kept in sessionStorage for a reload, removed from the address at once, forgotten after the claim) instead of a bare POST any local program could make first (backend log).
2. Every /api/ read now needs the key, so `<img>` sources that cannot send headers (sculpt and template thumbs, LightBox previews, chat images) and the event stream go through `pictureSrc`/`ticketed`, which ask for a ticket bound to that one path.
3. The agent question shows who asks ("Outside agent: name"), the tool and every argument, with Decline, Allow, and Always for this tool when the service offers it. Its buttons do nothing for the first second so a click meant for something else cannot answer it. It answers by question id.

Removed from window-key.ts: the bodyless `fetch('/api/window/key', { method: 'POST' })` claim and the pathless `POST /api/window/ticket`; from agent-link.ts: the single `{ allow }` answer.

## formsculpt 1.37.0 · the Form suite

### src/dock · the shared dock module is 2.3.1
- refers-to: src/dock (all files); setup/agents.py :: DOCK, DOCK_VERSION; agents/manifest.json :: dock.tabs; backend app/services/agent_programs.py :: CONTRACT
- kind: feat
- logged: v1.37.0 · 2026-12-11
Every file of the folder copied whole from the family's 2.3.1, so `MANIFEST.json` lists 15 of 15 matching. Over 2.2.1 it adds Grok as a known kind (`agents.ts`, its picture in `icons.ts`), an Install button in a missing program's More agents row and in Claude Code's not-installed note when the adapter gives `install`, Claude Code as the tab the dock opens on when it has no tab and Chat was not the last one shown, and four words (`grok`, `install`, `installing`, `installed`) with `programMissing`, `notInstalled` and the guide's two sentences reworded. 2.3.1 gives both Install buttons `classes.button` too. The module's sentences are still not in this app's language tables (the adapter passes the English through `t`, which falls back to it), so no table changed. `DOCK_VERSION`, the engine's `CONTRACT` and the dock tab list (now with `grok`) follow.

### src/dock-adapter.ts, src/ui/home.ts · Grok in the dock
- refers-to: src/dock-adapter.ts :: Program, tabs; src/ui/home.ts :: the Agents row; src/i18n/*.json
- kind: feat
- logged: v1.37.0 · 2026-12-11
The adapter's kind union is `'antigravity' | 'grok'` and `tabs().builtin` lists `grok`, so the dock shows Grok's head button and More agents row when `terminal.agents` reports it; `terminal.open('grok')` goes to `terminal.agent` like the other programs. The home side panel's Agents row names the five programs; the string is product names, so every table keeps it as written.

### src/dock-adapter.ts · install and the Install commands
- refers-to: src/dock-adapter.ts :: adapter().install, registerDock (agent.install.*); src/i18n/*.json
- kind: feat
- logged: v1.37.0 · 2026-12-11
The adapter's `install(kind, {cols, rows})` calls `terminal.install` and returns the tab record, so the dock shows its Install buttons (More agents rows and Claude Code's not-installed note), attaches the tab, and opens the program once the tab ends and the program is found. The command catalogue gets Install Claude Code, Codex, Cursor, Antigravity and Grok (`agent.install.<kind>`, group Window), which call `dock.install`; the five share one description. Six new strings, translated in all 23 tables; product names stay as written.

### src/ui/desktop-entry.ts, src/app.ts, src/ui/preferences.ts · the applications menu notice and its switch
- refers-to: src/ui/desktop-entry.ts (new) :: announceEntry, entryKnown, setEntry; src/app.ts :: boot (announceEntry); src/ui/preferences.ts :: entry, sync
- kind: feat
- logged: v1.37.0 · 2026-12-11
In the desktop shell the window asks `desktop_entry_status` once after start. When the shell has just added the AppImage to the applications menu (`added`), one toast says so with a Remove button (the app's own toast with an action, 12 s), which calls `desktop_entry_set(false)`; `updated`, `kept`, `off` and `none` say nothing. Preferences has "Add to the applications menu (AppImage)", hidden unless the shell reports an AppImage; it shows the stored answer and turning it off or on calls `desktop_entry_set`. The row's visibility is set from the answer kept since start, before the dialog opens, so nothing moves while it is shown. Two strings, translated in all 23 tables.

### src/ui/theme.ts, family-themes.ts, index.html, app.ts, preferences.ts, menus.ts, styles · 26 themes, FORM-DARK and the FormSculpt accent for new users
- refers-to: src/ui/theme.ts :: THEME_CHOICES, DEFAULT_THEME, BUILT_IN, parseTheme, accentInk, applyTheme; src/ui/family-themes.ts :: FAMILY_LIGHT, FAMILY_OLED, FAMILY_PROFILES, familyThemeId; index.html (first-paint script); src/app.ts :: themePick, view.theme_*; src/ui/preferences.ts; src/ui/menus.ts :: WINDOW (Theme); src/styles/tokens.css, shell.css, zbrush.css
- kind: feat
- logged: v1.37.0 · 2026-12-11
The theme pickers (the settings panel, Preferences, View > Theme and the palette's `view.theme_*`) now read one list, `THEME_CHOICES`, of exactly 26. FormSculpt's own five stay first: Follow NodeMode, Form family theme, Dark theme, Light theme and High contrast (its built-in stylesheet themes and modes). The family set fills the rest: FORM-DARK, AMOLED Black, Studio Dark, NodeMode Dark, GitHub Dark, Midnight Blue, Forest, Ember, Violet Haze, Slate, Mono Ink, Sand, Deep Ocean, Rose Noir, Terminal Green, Paper, Mist, Sage, Blossom, Graphite and Dusk. The family's own Light and High Contrast are FormSculpt's Light theme and High contrast here, and Fjord, Aurora and Cocoa (the last family dark themes) are left out to make 26; six of the 26 are light. A family theme is applied as before, its ten values written onto the body's `--bg-*`, `--border-*`, `--text-*`, `--canvas-bg` and `--grid-color`, so the family variables map onto the app's own; the seven new profiles are added in that order, FORM-DARK and AMOLED Black set `data-oled`, and the four new light ones set `theme-light`. AMOLED Black is now black on every background (`--bg-tertiary` and `--canvas-bg` too; borders stay grey so controls read); FORM-DARK carries the profile AMOLED Black had.

Defaults for new users only: no kept `formsculpt.theme` (or one naming no known theme) means FORM-DARK, and the family mode's fallback, used when NodeMode has no theme, is FORM-DARK instead of Studio. The accent default (no `accentColor` in `nodemode_ui_settings`) is FormSculpt's catalogue hue `#f7d08a` instead of `#f97316`. A kept theme or accent is read as before and nothing is migrated, so existing choices stay. `index.html` mirrors this before first paint (the same list of picked ids, the same profiles), so the first frame is already the final theme.

Text on the accent: `--text-on-accent` was `#fff` and unused, and the two fills that carry text (`.btn.primary` and the ZUI layout's pressed Lightbox buttons, `--zb-on-ink`) had fixed white or dark ink. Both now use `--text-on-accent`, which `accentInk()` (the family's, black or white by WCAG contrast) sets from the accent before first paint and again in `applyTheme`; it writes only when the value changes. `--accent-ink` keeps its meaning here (accent-coloured text). Twenty new theme names, translated in all 23 tables (FORM-DARK and the product names in two of them stay as written). Checked in headless Chromium: a new user gets FORM-DARK with `data-oled` and the gold accent with black ink; a kept Dark theme and orange accent come back unchanged; AMOLED Black reads `#000000` for all four grounds; Paper is light; every theme select offers 26.

### src/ui/ui-scale.ts, src/main.ts, index.html, src/ui/layout.ts, src/app.ts · the family interface scale replaces the panel size
- refers-to: src/ui/ui-scale.ts (new) :: bootScale, syncScale, setScale, readScale, scaleChord; src/main.ts; index.html (first script); src/ui/layout.ts :: carryPanelSize (new), PanelLayout (setSize and size removed); src/app.ts :: uiSize, showScale; src/styles/shell.css (.panel-small, .panel-large removed); src/ui/menus.ts :: WINDOW
- kind: feat + removed
- logged: v1.37.0 · 2026-12-11
`ui-scale.ts` is the family's file, copied whole. In the desktop shell the scale is the web view's zoom, kept by the shell (`ui_scale_get`, `ui_scale_set`) and applied before the page paints; in a browser tab it is CSS `zoom` on the root, which the first script in `index.html` sets from `formai.uiScale` before anything is drawn. `main.ts` calls `bootScale()` before anything else and waits for `syncScale()` (the shell's value, kept in this browser too) with the language before the window starts.

FormSculpt's own Interface size (Small, Normal, Large) zoomed only the side panel (0.9 and 1.12). It is replaced, never applied beside the family scale: `carryPanelSize()` runs once at start before the scale is applied, turns a kept Small into 90% and Large into 110% when no family scale is kept yet, and writes the layout's size back to normal so it is not read again; the `.panel-small` and `.panel-large` rules, `PanelLayout.setSize` and its `size` are gone, and an imported layout's size is ignored. The settings panel's Interface size now offers the family presets (75 to 150%) and follows the scale when it changes elsewhere. The three `view.ui_*` commands and their View submenu are removed here; the next entry gives View its Interface Size submenu with Zoom In, Zoom Out and Actual Size.

### src/ui/preferences.ts, src/app.ts, src/ui/menus.ts, src/styles/menu.css · Interface size in Preferences, View > Interface Size and Ctrl/Cmd + - 0
- refers-to: src/ui/preferences.ts :: scale, scaleCustom, syncScale; src/app.ts :: uiSize, showScale, wireChrome (view.ui_zoom_in, view.ui_zoom_out, view.ui_zoom_reset, the window keydown handler); src/ui/menus.ts :: WINDOW; src/styles/menu.css :: .fs-pref-scale
- kind: feat
- logged: v1.37.0 · 2026-12-11
Preferences has an Interface size row: the presets 75, 90, 100, 110, 125 and 150%, Custom, and a number field (50 to 200%, step 5) that is always shown so nothing moves when Custom is picked; a value that is not a preset shows as Custom with its percent. Both follow `formai:ui-scale`, so a change from the menu or the keys shows at once. The settings panel's Interface size gains Custom, which opens Preferences. View > Interface Size holds Zoom In, Zoom Out and Actual Size (also in the palette), shown with Ctrl/Cmd `=`, `-` and `0`; the window's key handler gives those chords to `scaleChord` before any command, outside the terminal dock. FormSculpt has no Ctrl/Cmd chord for viewport zoom (the viewport zooms with the wheel, the pen and touch), so nothing was taken. Five new strings, translated in all 23 tables. Checked in headless Chromium at 75% and 150% (browser zoom): Home, Preferences and an empty scene in the default layout show no clipped or overlapping controls; a kept Large panel size came back as 110% with the layout's size reset to normal; 130% shows as Custom 130.

## formsculpt 1.38.0 · the dock's own English, translated

### src/i18n/*.json · the 77 dock sentences in the 23 full tables
- refers-to: src/i18n/es.json, pt-BR, fr, de, it, nl, da, fi, nb, sv, ru, pl, cs, hu, uk, tr, zh-CN, zh-TW, ja, ko, id, th, vi :: the rows after "Custom interface size in percent"
- kind: feat
- logged: v1.38.0 · 2026-12-11
Since `./formsculpt i18n extract` reads the shared dock's `STRINGS` table (setup log, same version), `strings.json` holds 77 dock sentences that no table had: the first-run guide, Install and More agents, the Outside agents question, Chat's modes and status words, and the engine and terminal errors. The dock passes the raw English with its placeholders to `t()` and fills them afterwards, so each row is keyed by the template and keeps every `{app}`, `{noun}`, `{program}`, `{agent}`, `{what}`, `{tool}`, `{chord}`, `{example}`, `{start}`, `{n}` and `{total}`; `i18n check` finds no mismatch, and every full table now covers 1590 of 1590. The rows are appended at the end of each table, as earlier releases did. Program names (Codex, Cursor, Antigravity, Grok, Claude Code) stay as written. The button names quoted in the longer sentences (Deny, Allow once, Always allow, Outside agents, More agents, Stop) use the same words as their own rows and as the existing "Stop" row. The quotation marks around `{example}` are each language's own, so no row needs an escaped quote. es-MX and fr-CA fall back to es and fr and needed nothing. The translations were machine-written in this change and no native speaker has reviewed them. One limit stays: the adapter's `noun` is the English word "model", filled in after translation, so sentences with `{noun}` read with that English word in every language (`dock-adapter.ts` words); translating `noun` through `t()` belongs to the adapter, not to these tables.

## formsculpt 1.39.0 · see the symmetry and the brush (issue 26)

### src/viewport/gl-renderer.ts · the guides in the mesh shader
- refers-to: src/viewport/gl-renderer.ts :: MESH_FS (guides, uGuide*, uSym*), Guides, GlRenderer.setGuides, GlRenderer.render (the guide uniforms, uGuide per object)
- kind: feat
- logged: v1.39.0 · 2026-12-12
The symmetry planes, the brush's dot and ring and its reach are drawn by the mesh's own fragment shader on the active object only (`uGuide` is 1 for that object's draw), so they lie on the surface, hide behind it like the surface does, follow sculpting live (the shader reads the surface as drawn) and add no draw call, no buffer and no DOM. A plane is a line where `|dot(world - centre, normal)|` is under a pixel and a half, measured with `fwidth`, so its width stays the same at any zoom; a half-plane (Radial's sector edges) is cut where `dot(world - centre, side)` is negative. Each dab centre gets a ring where the distance to it equals the world radius (again a pixel and a half wide by `fwidth`) and a dot of about 3 pixels; copies draw at 0.6 so the pointer's own stands out. Reach mixes the guide colour in by the falloff weight (17 samples, linear between them, the same curve the engine uses), held back by the mask as the engine holds the stroke back. Rings and the reach are taken as the maximum over copies, not summed, so overlapping copies near a plane show the same weight as one. At most 16 copies and 8 planes; more Radial copies than 8 draw no sector edges (they would cover the model) and only the first 16 dots.

### src/app.ts, src/ui/menus.ts, src/i18n/*.json · Symmetry line, Surface cursor, Brush reach
- refers-to: src/app.ts :: Shell.symLine, surfaceCursor, brushReach, GUIDES_KEY, buildShell (the three fields after Radial), SceneView.guideHover, drawGuides, guidePoint, guideOn (the brush ring handler, the guide listeners after holdRadius, update after `this.scene = next`), commands view.symmetry_line, view.surface_cursor, view.brush_reach; src/ui/menus.ts :: SCULPT
- kind: feat
- logged: v1.39.0 · 2026-12-12
Three switches beside Mirror X, kept in this browser under `formsculpt.guides`: Symmetry line (on), Surface cursor (on) and Brush reach (off). Each is also a command (Show Symmetry Line, Show Surface Cursor, Show Brush Reach) in the palette and the Sculpt menu, so each can take a shortcut. While a sculpting tool is over the canvas, each pointer move asks the engine's `pick` for the surface point, with one call in flight and only the newest place kept waiting, the way ZModeler's hover does; a hit on another object counts as off the model. During a stroke the engine is busy with it, so the point is the pointer's ray at the last picked point's distance from the eye instead of a pick, and picking resumes after the stroke. The copies are made in the window the way `fsc-sculpt` `Symmetry::transforms` makes them (each mirror, then each Radial turn about Y, about the world origin or with Local symmetry the active object's bounds centre), and the radius is the one the stroke will use (`radiusPx` times `worldPerPixel`, or the held Constant 3D radius). The flat screen ring stays for off the model; over it the surface ring takes its place, and only its `visibility` attribute changes. Six new strings, inserted at the top of each of the 23 full tables (order does not matter to `t()` or `i18n check`); machine-written, not reviewed by native speakers. Checked in headless Chrome with the browser engine: Mirror X shows the red line and two rings and dots; Brush reach tints both; Radial 6 shows its sector edges and 12 rings; at 4x CPU and a slow network the flat ring changed from hidden to visible exactly once while the pointer crossed the silhouette, and a Grab stroke kept its ring under the pointer.

## formsculpt 1.40.0 · modifier keys alone, and Hold to Smooth (issue 27)

### src/ui/commands.ts, src/ui/app-dialogs.ts · a modifier alone is a binding
- refers-to: src/ui/commands.ts :: Command.hold, normalizeCombo, soloModifier; src/ui/app-dialogs.ts :: ShortcutsDialog.solo, capture, captureUp, take
- kind: feat + removed
- logged: v1.40.0 · 2026-12-12
`comboOf` gives nothing for a lone modifier, so the editor ignored Shift, Ctrl, Alt and Cmd pressed alone (issue 27). It still does on the way down, since the modifier may begin a chord; the editor now remembers it and, if the same modifier comes up with no other key in between, takes it as the binding (`captureUp`, a keyup listener in the capture phase like the keydown one). The rest of the old `capture` (conflict check, Reassign and Cancel, save) became `take`, unchanged. `normalizeCombo` drops the empty key part, so a lone modifier normalizes to `Shift`, `Alt` or `Mod` instead of `Shift+`. `soloModifier` names the key as combos do: Cmd is `Mod` on a Mac, Ctrl elsewhere; the other of the two is not bindable alone. The capture hint now says a modifier alone works ("Press the new keys, or a modifier key alone (Esc cancels)"); the old string stays in the tables unused.

Removed from capture: `if (!combo) return; const id = this.capturing; this.capturing = null; if (e.key === 'Escape') {` (now `take`'s `if (escape) {` after `if (!id) return;`).

### src/ui/held-keys.ts, src/app.ts, src/viewport/viewport.ts, src/styles/shell.css · Hold to Smooth
- refers-to: src/ui/held-keys.ts :: HeldKeys (down, up, takes, start, releaseAll); src/app.ts :: heldKeys, wireChrome (keydown before forEvent, the keyup listener), command brush.hold_smooth, SceneView.smoothHeld, holdSmooth, shapesSurface, holdTool (heldFrom stack), viewport.takesModifier; src/viewport/viewport.ts :: Viewport.takesModifier, down (modified); src/styles/shell.css :: .stage
- kind: feat + removed
- logged: v1.40.0 · 2026-12-12
`brush.hold_smooth` (Hold to Smooth, Shift by default, any key or modifier in the shortcuts editor) turns a surface brush into Smooth while held and gives it back on release, the way Blender's Shift works; Mask, Paint, Smudge, shape, click and view tools are left alone, so Shift keeps its snapping and add meanings there. A held command gets `hold(true)` and `hold(false)`; from the palette or menu it toggles. HeldKeys starts a lone modifier's hold only after 250 ms or at the next pointer press (a capture-phase window listener, so it runs before the viewport reads the brush), and any other key first cancels it, so Shift+W toggles the wireframe without the tool ever showing Smooth (checked with a mutation observer: only Draw was ever pressed). A normal key bound to a held command starts at once. Window blur releases everything held, so a key let go outside the window does not leave Smooth stuck. The viewport no longer reads Shift (or Alt) as its pan modifier for a press on the model when that key is bound alone and the brush in hand is one it takes over; a press off the model still turns into a camera drag as before, which pans with Shift held. `holdTool` kept one remembered tool, so a held key plus the ZBrush scheme's own Shift stroke lost the tool underneath; it now keeps a stack and the last release gives back the first tool. Holding Shift and pressing on the stage also extended the page's text selection across the panels (it did before this change too, with Shift drags that panned); the stage is now `user-select: none`. Three new strings in all 23 full tables (machine-written). Checked in headless Chrome with the browser engine: the editor shows Hold to Smooth on Shift, pressing Shift alone on Wireframe's Change reports the conflict, holding Shift shows Smooth and a drag smooths a ridge Draw made, release shows Draw.

Removed from app.ts: `let heldFrom: string | null = null;` and its single-slot `holdTool` (`heldFrom = this.brush; ...` and `else if (heldFrom !== null) { commands.run(\`tool.brush.${heldFrom}\`); heldFrom = null; }`). Removed from viewport.ts: `const modified = !zb && (e.altKey || e.shiftKey);`.

## formsculpt 1.41.0 · exact reach, any Radial count, Mirror Y and Z

### src/viewport/gl-renderer.ts · the shader finds the copies, and the engine's reach as a vertex attribute
- refers-to: src/viewport/gl-renderer.ts :: MESH_VS (aReach at location 6, vReach), MESH_FS (axisLine, guides, uGuideOn, uGuidePoint, uMirror, uMirrorLines, uRadial, uReachAttr), Guides, GlRenderer.setReach, dropReach, reach, render (guide uniforms, uReachAttr per object, the vroom guard), remove
- kind: feat + removed
- logged: v1.41.0 · 2026-12-13
The window no longer lists copies or planes. The shader gets the dab's point, the mirror flags and the Radial count, and for each mirror combination finds the Radial turn nearest the fragment by angle about Y (copies of one mirror family share their radius and height, so the nearest angle is the nearest copy) and tests it and its two neighbours, so overlapping rings of many copies all show. That is at most 24 distances per fragment for any Radial count up to 150, against the old cap of 16 copies. Sector edges are measured analytically (`rho * sin` of the angle to the nearest edge) and fade out when neighbouring edges come closer than about 4 to 10 pixels, so Radial 150 does not paint the model gold. Mirror Y (green) and Z (blue) planes join X (red). Pixel width for every mark is `length(fwidth(vWorld))`: a distance's own `fwidth` jumps where the nearest copy changes and drew stray dashes between copies (seen in the first headless run at Radial 12). Brush reach takes the engine's per-vertex weights (`brush_reach`) through a float attribute at location 6, enabled only in the active mesh's vertex array; other arrays read the constant 0. Weights are kept on the CPU, and a new preview zeroes the old set and uploads only the span between the lowest and highest vertex touched. When the mesh grows (dynamic topology raises `vroom`) the buffer would be shorter than the vertices drawn, which WebGL refuses, so `render` drops it first; `remove` drops it with its mesh. A mesh drawn through corner copies (face groups, UV checker) has no per-vertex attribute, so `uReachAttr` stays 0 and the reach falls back to the falloff by distance.

Removed from MESH_FS: the uniforms `uGuideCount`, `uGuideAt[16]`, `uSymCount`, `uSymPlane[8]`, `uSymSide[8]`, `uSymColor[8]`, the plane loop and the 16-centre loop of `guides`; from Guides: `at` and `planes`; from render: their uploads.

### src/app.ts, src/engine/stroke-client.ts, src/ui/app-dialogs.ts, src/ui/menus.ts, src/i18n/*.json · brush_reach under the pointer, Mirror Y and Z, the conflict row
- refers-to: src/engine/stroke-client.ts :: brushArgs (the brush settings `begin` sent, now shared); src/app.ts :: SceneView.guideHover (pick, then brush_reach for the active object), refreshGuides, guideAt, drawGuides, Shell.symY, symZ, commands sculpt.mirror_y, sculpt.mirror_z, PRESET_FIELDS, brushState (symmetry y and z); src/ui/menus.ts :: SCULPT; src/ui/app-dialogs.ts :: ShortcutsDialog.take
- kind: feat + fix + removed
- logged: v1.41.0 · 2026-12-13
Each pointer move with a sculpting tool asks `pick` whether the active object is the one in front (`brush_reach` casts only at the active object), then `brush_reach` with exactly the settings a stroke would begin with (`brushArgs`), one round in flight as before. The reply's point drives the cursor and its weights the tint, so the preview honours Front faces only, Connected only, Same group only, Keep sharp edges, Depth mask, Focal shift, hidden faces and the mask. Changing any of those, the radius, the falloff or the symmetry asks again at the pointer's last place (`refreshGuides`), so the tint follows a slider. During a stroke the weights are dropped (the surface is moving) and the cursor follows the pointer's ray as before. Mirror Y and Mirror Z are switches beside Mirror X, commands, Sculpt menu items and preset fields; the engine always had them. In the shortcuts editor the row being changed kept reading "Press the new keys..." while a conflict was offered; `take` now redraws the rows when it shows the conflict. Three new strings (Mirror Y, Mirror Z, the Brush Reach command) in all 23 tables. Checked in headless Chrome with the browser engine: Radial 12 with Mirror X and Y shows 48 rings with no stray marks, the X, Y and sector lines; a masked stripe gets no tint while the unmasked parts beside it do; Shift held with key repeats stays on Smooth and returns to Draw; Shift+A typed in a field leaves the tool alone; Alt bound alone toggles Wireframe on a tap and not with Alt+drag; in the ZUI layout a held Shift plus its own Shift stroke gives Draw back after both let go.

Removed from app.ts guideHover: the single `dispatch('pick', ...)` that set the point; from drawGuides: the `planes` and `at` lists (the copy loop over mirrors and Radial turns, capped at 16, and the sector planes capped at Radial 8).

### src/app.ts, src/viewport/gl-renderer.ts, src/ui/menus.ts, src/i18n/*.json · Mirrored cursors
- refers-to: src/app.ts :: Shell.mirrorCursors, buildShell (the field after Surface cursor, `mirrors` in `formsculpt.guides`), drawGuides (`copies`), command view.mirror_cursors, the guide listeners; src/viewport/gl-renderer.ts :: Guides.copies, uGuideCopies, guides (the copies' share of `mark`); src/ui/menus.ts :: SCULPT
- kind: feat
- logged: v1.41.0 · 2026-12-13
Surface cursor turned the pointer's own dot and ring and every symmetry copy's off together, so there was no way to keep the cursor and lose the copies. Mirrored cursors (on by default, kept with the other guides) scales the copies' share of the marks by `uGuideCopies`; the pointer's own stays at full strength, and the reach tint and the symmetry lines keep their own switches. Also Show Mirrored Cursors in the palette and the Sculpt menu. Two new strings in all 23 tables. Checked in headless Chrome: Mirror X with the switch on shows both rings, off shows only the pointer's, and off with Symmetry line off shows the pointer's ring alone.

## formsculpt 1.42.0 · Android, providers, the Assistant, the dock's programs, the titlebar

### index.html, src/ui/titlebar.ts, src/ui/desktop-shell.ts, src/ui/native-menu.ts, src/styles/{shell,tablet,zbrush}.css · the window's frame per platform
- refers-to: index.html (first boot script); src/ui/titlebar.ts (new) :: titlebarMode, canChooseTitlebar, CaptionButtons; src/ui/desktop-shell.ts :: DesktopShell (view.desktop_titlebar); src/ui/native-menu.ts :: wantsNativeMenus, NativeMenus.build
- kind: feat
- logged: v1.42.0 · 2026-12-15
The frame is decided before the first paint from what the shell set when it built the window (`__FORMSCULPT_TITLEBAR__`): macOS gets `has-overlay-titlebar` and `has-native-menus` together, so no menu row is ever drawn in a Mac window, and a failed native menu build no longer brings the in-window menus back; Menus in Window is gone. Linux and Windows get `has-caption-buttons` (own titlebar) or `has-desktop-titlebar`. The app bar is the titlebar in every layout: the Tablet Layout and the ZUI Layout gain the bar row in caption mode, as they do for the Mac's traffic lights. The window buttons are one fixed box at the top right on `--z-titlebar` (a new token above Home, so they stay reachable while Home covers the window), and the app bar reserves its width; resize edges are eight fixed grips that call `startResizeDragging`, hidden while maximised. Dragging and double-click maximise use `data-tauri-drag-region` on the bar's empty parts.

### src/ui/providers.ts, src/ui/assistant.ts, src/dock-adapter.ts · Providers and the Assistant tab
- refers-to: src/ui/providers.ts (new) :: ProvidersDialog, loadProviders, saveProviders, setProviderKey, providerModels, askAssistant; src/ui/assistant.ts (new) :: mountAssistant; src/dock-adapter.ts :: adapter (tabs own), registerDock (agent.assistant)
- kind: feat
- logged: v1.42.0 · 2026-12-15
Providers is its own dialog (Edit, Providers..., and a button in Preferences) because Preferences is one short column; it patches the provider list and model list in place. The Assistant is a dock app tab (the shared dock's `own` tabs, so the hash-locked module is untouched) that shows the off state with a way to Providers until it is turned on. OpenCode and Ollama join the builtin programs and Grok is relabelled through the adapter's `strings`.

### src/ui/android.ts, src/ui/termux.ts, src/ui/ollama.ts, src/styles/android.css, src/app.ts · the window on Android
- refers-to: src/ui/android.ts (new) :: onAndroid, formFactor, saveToDevice, startAndroid, gpuNote; src/app.ts :: defaultLayout, SceneView.download, boot
- kind: feat
- logged: v1.42.0 · 2026-12-15
`data-platform` and `data-form` are set in the boot script from `__FORM_PLATFORM__`, before any style applies. A tablet or phone with no layout chosen yet starts in the Tablet Layout; a DeX or Chromebook window with a mouse keeps the panel layout. Every top-level menu stays in the app bar, which scrolls sideways when narrow, and the single Menu button is hidden there. A WebView has no downloads, so `download()` stages the file through `/api/android/stage` into `Formsculpt/Exports` and hands its path to the bridge's save sheet. formsculpt has one renderer, WebGL2; `gpuNote` reports whether the WebView offers WebGPU and says the heavy steps run on the device. Claude Code, Chat, the terminal and the install commands are disabled on Android; the dock toggle opens on the Assistant.

## formsculpt after 1.42.1, no release · Vite 8.3.8

### vite 8.3.8 clears GHSA-p4f5-76q4-ffq7
- refers-to: package.json :: devDependencies.vite; package-lock.json :: node_modules/vite and Vite's own dependencies
- kind: dependency
- logged: after v1.42.1, no release · 2026-12-16

GHSA-p4f5-76q4-ffq7 (critical): Vite 8.3.0 to 8.3.6 lets a dev server exposed to the network run code sent to it, so the 8.3.5 logged at v1.18.4 put CI's `npm audit --audit-level=low` back to failing. The dev server is never exposed (`host: false` in `vite.config.ts`) and Vite does not ship in the app, so no user was at risk; the move keeps the family rule of zero findings. `package.json` pins 8.3.8 exactly, as it pins every dev tool: the fix landed in 8.3.7 and 8.3.8 is the newest 8.3 release, and 8.4.x was left alone so the window stays on the minor it was built and checked with. The lock file is `npm install --save-exact vite@8.3.8`'s output; it also moves Vite's own dependencies (rolldown and its bindings 1.2.15 to 1.2.19, `@rolldown/pluginutils` 1.1.2, `@oxc-project/types` 0.156.0, postcss 8.5.35, source-map-js 1.3.0, and the optional wasm32 binding's entries). Ran `npm ci` on a clean `node_modules`, `npm audit --audit-level=low` (0 vulnerabilities) and `npm run build`: all pass; the build's one INEFFECTIVE_DYNAMIC_IMPORT notice about `@tauri-apps/api/core.js` is the same under 8.3.5.

## formsculpt 1.43.0 · the Rig section

### app.ts buildShell, tablet-layout.ts LEFT_MENUS, zbrush-layout.ts PALETTES · Rig
- refers-to: frontend/src/app.ts :: buildShell (Rig section, rigGrid); frontend/src/ui/tablet-layout.ts :: LEFT_MENUS; frontend/src/ui/zbrush-layout.ts :: PALETTES; frontend/src/i18n/*.json
- kind: rationale
- logged: v1.43.0 · 2026-12-20
The engine's eleven rig commands reach the window through the catalogue like every other (palette, keys, Python, MCP). The panel gains a Rig section after Selection Sets: seven buttons whose `data-cmd` names the registry id (Create Rig, Auto Weights, Smooth Weights, Mirror Weights, Normalize Weights, Reset Pose, Delete Rig), so `syncChrome` gives them their translated titles, keys and enabled state and the shell's one delegated click runs them with the active object; nothing is rebuilt when they run. The Tablet Layout lists the section in its Scene sheet and the ZUI Layout in its Tool palette, both by the English heading as they find every section. Commands that need an argument the buttons cannot give (set_skinning's mode, paint_weights' stroke, joint_weights' joint, pose_joint's angle) are listed in the palette but run with their arguments only from MCP, Python plugins and the Assistant until the 1.44.0 panel gives them controls. The twelve new strings (the heading and the eleven command labels the extractor reads from the registry) are in every language table; the regional tables carry no override. The weight brush on the stroke model, the joint list, the skeleton overlay and the weight heat view on the reach attribute are 1.44.0.

## formsculpt 1.44.0 · joints, the skeleton, the heat view and the Weight brush

### app.ts buildShell Rig controls, syncRig, syncHeat, drawSkeleton, jointAt, pickJoint · the Rig section's controls
- refers-to: frontend/src/app.ts :: buildShell (rigJoint, rigSkinning, rigWeightMode, rigSkeleton, rigHeat, rigAxis, rigAngle, rigPose, rigBones, rigDots, rigPicked), SceneView.syncRig, syncHeat, drawSkeleton, jointAt, pickJoint, brushState, strokes.onEnd; frontend/src/styles/shell.css :: .stage-overlay path.rig-*; frontend/src/engine/service.ts :: ObjectSummary.rig; frontend/src/engine/stroke-client.ts :: StrokeResult.weights
- kind: rationale
- logged: v1.44.0 · 2026-12-20
1. The commands that take arguments now have controls under the Rig buttons, and since the Tablet Layout's Scene sheet and the ZUI Layout's Tool palette take every element after the Rig heading, all three layouts get them from one place: Joint (the weight brush's joint, the heat view's and Pose Joint's), Skinning (set_skinning on change), Weight mode, Show skeleton, Weight heat, Pose axis and Pose angle with a Pose Joint button (pose_joint with the joint, a world axis and the angle).
2. No flash or jump: the joint list keeps one placeholder option while there is no rig, so its row never changes height, and its options are written only when the joint names change (a pose or a weight stroke keeps them, and the choice is kept). The skeleton is three paths in the stage overlay (bones, joints, the picked joint), hidden by attribute and reprojected each frame from get_rig's posed heads, which are fetched once per object revision. Picking a joint (from the list, or a press within 8 pixels of a drawn joint, which starts no stroke) refills the dot and rewrites the heat buffer in place.
3. The heat view is its own vertex attribute (location 7) beside the brush reach's (6), so the reach preview and the heat view never fight over one buffer: joint_weights' bytes become one float a vertex, written with bufferSubData while the object's buffer has room, drawn as a blue, green, yellow, red ramp over the shading. A refetched mesh drops it with the mesh, and the next refresh writes the held weights again without asking the engine.
4. The Weight brush is a brush button (paint family, its own icon in the Tablet palette) and a live stroke; its joint and mode ride in the stroke options, and since a weight stroke on a posed rig moves the mesh through the rig, the window fetches the mesh after it instead of taking the stroke's revision as drawn.
5. Sixteen new strings in every table; the regional tables carry no override.

## formsculpt 1.45.0 · the Character section

### ui/character-panel.ts CharacterPanel; app.ts buildShell, SceneView refresh · base, bodies, 30 sliders, hand-off
- refers-to: frontend/src/ui/character-panel.ts (new) :: CharacterPanel, NAMES, HINTS, GROUPS, ORDER, sync, fetchPack, add, readControls; frontend/src/app.ts :: buildShell (character), Shell.character, SceneView constructor (attach), refresh (sync); frontend/src/engine/service.ts :: ObjectSummary.character; frontend/src/styles/shell.css :: .panel-note.calm, .char-group, .field.char-slider; frontend/src/ui/tablet-layout.ts, zbrush-layout.ts :: section lists
- kind: rationale
- logged: v1.45.0 · 2026-12-20
1. The section lives in its own module, not in app.ts: it is built inside buildShell (so the Tablet Layout's Scene sheet and the ZUI Layout's Tool palette, which take whole sections by heading, get it with one word each) and acts through a host the scene view attaches once it exists (run, note, the active object), so it never reaches into the view's state.
2. No flash or jump: all thirty rows (label, range, value) and the five group captions exist from the first paint at fixed heights; the pack's ranges are written into the range attributes when the table is read, slider values are written only when the active character's revision moves (one get_character per revision), disabled states and the status line (a fixed two-line box) change in place. Dragging updates the number beside the slider; the release sends one set_body_shape, one undo step, as a stroke commits on release.
3. Add Character asks for the bodies first when they are not there (the person asked for a character, which is asking for the pack); Download Bodies does only that. Both go through character_pack, which the service answers, so the browser engine says the service is needed.
4. The names and hints are the pack's own English words kept in the window's tables by lowercased id, so they are extracted and translated like any other string; Frame is shown as Skeletal frame because the window's tables already translate Frame as the view command. Every new string is in every table; MHR, MHR LOD 0 and MPFB2 are kept as they are.

## formsculpt 1.46.0 · measurements in the Character section

### ui/character-panel.ts syncMeasures, draw; app.ts charTapes, onFrame · tapes, pins, fat and the tape overlay
- refers-to: frontend/src/ui/character-panel.ts :: TAPES, syncMeasures, draw, CharacterHost.projector, CharacterHost.save; frontend/src/app.ts :: buildShell (charTapes), attach, viewport.onFrame; frontend/src/styles/shell.css :: .field.char-tape, .stage-overlay path.char-tapes
- kind: rationale
- logged: v1.46.0 · 2026-12-20
1. Fourteen fixed rows (the tape, its centimetres, a pin box), the Fat adjustment slider, Show tapes, Clear Pins and Export CSV sit under the sliders from the first paint. Typing a value pins that tape at it; ticking the box pins it where it is; clearing the box unpins it. Each is one pin_measurement, one undo step. The readings are fetched once per character revision (and when Show tapes changes), and a value is not rewritten while its field has the focus.
2. The tapes over the view are one SVG path in the stage overlay, redrawn each frame from body_measurements' polylines through the view's own projector, hidden by attribute when off: nothing is added or removed.
3. Export CSV saves the reading's CSV text through the window's own download, so it works in the browser engine too; agents use export_measurements with a path.

## formsculpt 1.47.0 · body layers and the blend pad

### ui/character-panel.ts LAYER_FIELDS, paintLayers, sendLayers, paintDonors, the radial pad · layers and blend in the section
- refers-to: frontend/src/ui/character-panel.ts :: SEGMENTS, LAYER_FIELDS, SIDED, REGIONS, CORNERS, barycentric, paintLayers, sendLayers, sendBlend, paintDonors, paintPad, putDot, CharacterHost.objects; frontend/src/styles/shell.css :: .char-pad*; frontend/src/app.ts :: attach (objects)
- kind: rationale
- logged: v1.47.0 · 2026-12-20
1. The window shows the layer values people reach for most (a segment's length, width and depth, breast and glute projection and lift, arm widths, shin crest and calf, spine groove, shoulder blades, lumbar hollow, foot arch, keep height), each a number set on both sides at once; every other layer value is reachable through edit_body_layers. A change sends the whole layer it belongs to, built over the layer as get_character last gave it, so values set elsewhere (spread, a contour) are kept.
2. The radial pad is a fixed 160 by 140 SVG with the character at the top corner and donors A and B below; a press drags the dot, and the release turns its place into barycentric weights for the chosen region (or all four) and sends one blend_bodies. The dot is placed from the stored weights when a character is picked, and the donor lists are rewritten only when the other Characters on that base change.
3. Nothing moves: every row, the pad and its labels exist from the first paint; enabled states and values change in place.

## formsculpt 1.48.0 · the face in the Character section and the viewport

### ui/character-panel.ts pointerDown, endDrag, drawMarkers, syncMarkers, paintFace; app.ts charMarkers, capture listener · marker sculpting in the view
- refers-to: frontend/src/ui/character-panel.ts :: POSES, JAW, RADIUS, onPlane, pointerDown, endDrag, syncMarkers, drawMarkers, paintFace, CharacterHost.ray; frontend/src/app.ts :: buildShell (charMarkers), SceneView constructor (pointerdown capture, attach ray); frontend/src/styles/shell.css :: .stage-overlay path.char-markers
- kind: rationale
- logged: v1.48.0 · 2026-12-20
1. With Edit face on, the 23 markers are dots in the stage overlay (one path, reprojected every frame from list_face_markers, fetched once per revision), and a press within 8 pixels of one is taken before any stroke starts, the same capture-phase rule the skeleton's joints use. The drag draws a line to the pointer; the release turns the screen move into a scene move on the plane through the marker facing the view, and sends one drag_face_marker (Shift: depth only, up is towards the viewer). A Ctrl-press on the head picks the surface and the release adds a precision handle there with that move as its offset and the Precision radius as its reach.
2. Expression (a built-in pose and its amount), the eight jaw edits, Face fairing and Reset Face sit under it as fixed rows; each change is one command and one undo step, and the face state from get_character is written back in place.

## formsculpt 1.49.0 · eyes in the Character section

### ui/character-eyes.ts EyesPanel; ui/character-panel.ts sync · the iris palette pad, eye material, gaze and the motion preview
- refers-to: frontend/src/ui/character-eyes.ts :: EyesPanel, PATTERNS, SPREADS, FIELDS, GAZE, play, sync; frontend/src/ui/character-panel.ts :: eyes, eyesState, attach, sync; frontend/src/styles/shell.css :: .eye-pad
- kind: rationale
- logged: v1.49.0 · 2026-12-20
1. The Eyes rows live in their own class beside the Character panel (it was past 900 lines) and append their nodes to the same section; the panel hands them the host and the eyes part of the get_character reply it already fetches when the character's revision moves, so there is no extra round trip per refresh. Every row exists from the start, disabled until the active character has eyes, and values are patched in place.
2. The palette pad is the engine's own palette (iris_palette, fetched once as a PNG, sRGB encoded from frg-look's linear colours) drawn as an SVG image with two ring markers; a click sets the iris's main colour at that place, a Shift-click the second, so the window never recomputes the palette. Pattern, colour spread, seven sliders (shown as whole numbers, scaled back to the schema's units) and the seed each send one set_eye_material.
3. Preview Eye Motion asks generate_eye_motion for six seconds at 12 frames a second with the iris seed, then turns the eyes frame by frame with preview gaze calls on their timestamps and puts the kept gaze back at the end, so the undo history is untouched; the button reads Playing... meanwhile and the rows stay disabled.

## formsculpt 1.50.0 · mouth, lips, brows and lashes in the Character section

### ui/character-parts.ts PartsPanel · four groups of fixed rows
- refers-to: frontend/src/ui/character-parts.ts :: PartsPanel, BROWS, LASHES, SLIDERS, PICKS, paint, fetchGroom; frontend/src/ui/character-panel.ts :: parts, partsState, sync
- kind: rationale
- logged: v1.50.0 · 2026-12-20
The rows sit in their own class after the Eyes rows and read the parts part of the get_character reply the panel already fetches. Brow and lash styles are listed from tables of the library's ids with English names, so their names go through the translation tables (the library's own names are data); choosing None removes the part. Download Groom Library stays disabled once the library is on the computer; the style lists stay disabled until it is. Sliders and the lip colour send one command each (the colour input shows sRGB, converted to the linear colour the engine keeps), and a slider of a part that does not exist yet stays disabled at its default.

## formsculpt 1.51.0 · Skin and Makeup rows

### ui/character-look.ts LookPanel · preset, skin sliders, makeup layers and the look record
- refers-to: frontend/src/ui/character-look.ts :: LookPanel, PRESETS, KINDS, SKIN, LABELS, exportLook, sync; frontend/src/ui/character-panel.ts :: look, lookState
- kind: rationale
- logged: v1.51.0 · 2026-12-20
Skin preset applies a preset once and then reads Custom, since the sliders after it change the pigment away from it. Seven sliders cover what a person reaches for (melanin, blood, flush, sun, freckles, skin oil, subsurface); agents reach every frg-look field through set_skin. A makeup layer is built from the kind, colour (shown sRGB, sent linear) and opacity rows and added on top with Add Layer; the layers in order show as one translated line under the buttons. Export Look saves the look record as JSON through the window's own save, for FormShot.

## formsculpt 1.52.0 · Hair rows

### ui/character-hair.ts HairPanel · the hairstyle library and grooming tools
- refers-to: frontend/src/ui/character-hair.ts :: HairPanel, STYLES, SLIDERS, TOOLS, tool, sync; frontend/src/ui/character-parts.ts :: groomReady; frontend/src/ui/character-panel.ts :: hair
- kind: rationale
- logged: v1.52.0 · 2026-12-20
The 26 hairstyles are a table of the library's ids with English names, translated like every string; None removes the hair. Hair colour and Hair density send set_hairstyle on release; Curl size and Trim amount only set what the Curl and Trim Ends buttons send. Each tool button sends one groom_hair record, so every tool is one undo step and a reshape replays it; Undo Groom Edit is enabled only while there is an edit to take back. The rows sit after Brows and Lashes and stay disabled until the groom library is on the computer.

## formsculpt 1.53.0 · hair dynamics and exports in the Hair rows

### ui/character-hair.ts RUNS, runKey · settle, shake, clear and the two exports
- refers-to: frontend/src/ui/character-hair.ts :: SLIDERS, RUNS, runKey, HairHost
- kind: rationale
- logged: v1.53.0 · 2026-12-20
Hair stiffness, Hair damping and Wind only set what Settle Hair and Shake Test send (one simulate_hair each, one undo step); Clear Dynamics returns the groomed shape. Export Alembic and Export .fgroom ask the engine for the file as base64 and save it through the window's own save, so the browser engine and the service behave the same; the host now carries note and save for these rows.

## formsculpt 1.54.0 · Photo and tissue rows, the BodyParts3D credit in About

### ui/character-tissue.ts TissuePanel; ui/app-dialogs.ts AboutDialog.show
- refers-to: frontend/src/ui/character-tissue.ts :: TissuePanel, BUTTONS, LABELS, press, fitPhoto, sync; frontend/src/ui/character-panel.ts :: tissue; frontend/src/ui/app-dialogs.ts :: AboutDialog
- kind: rationale
- logged: v1.54.0 · 2026-12-20
1. Fit Photo opens a hidden PNG file input and sends the photo as base64, so the browser engine and the service take the same path. Download Face Models and Download Skull fetch the two packs and stay disabled once they are on the computer; Fit Photo needs the models, the muscle rows the skull.
2. The muscle list is the cables' anatomical identifiers from the anatomy pack (frontalis_medial_l and so on), shown as they are and not translated, like file names: they are the pack's data and the same in every language. The amount slider sends one set_face_muscles for the chosen cable. Settle Tissue settles all nine regions; agents choose regions, time and gravity. Add Stylised Head works with or without a character.
3. About fetches the anatomy pack's status before it opens and shows the BodyParts3D credit line, the licence's required text kept verbatim (not translated), only while the pack is on the computer.

## formsculpt 1.55.0 · MetaHuman DNA rows and the warning pop-out

### ui/character-dna.ts DnaPanel, WarningDialog
- refers-to: frontend/src/ui/character-dna.ts :: WARNINGS, BUTTONS, CHOICES, WarningDialog, DnaPanel, press, picked, sync; frontend/src/ui/character-panel.ts :: dna
- kind: feat
- logged: v1.55.0 · 2026-12-21
1. Import MetaHuman DNA and Export MetaHuman DNA open the warning pop-out every time, before the file is chosen; Cancel, Escape, the close button or a press outside answers no and nothing else happens. Only Accept opens the file chooser, and the call carries the English warning the pop-out stood for, which is what the engine checks; the person reads it in the window's language through the i18n tables (the brief asks for it translated, English as written).
2. Import brings in the mesh named by the DNA mesh number (0 by default) as an ordinary object. Export writes the active object into the template the person picks, at that mesh number, and saves the new .dna through the same save path as the other exports; it is off for a Character, whose topology is the form3d body's and cannot match a template.
3. The rows are fixed nodes at the foot of the Character section and only their disabled state changes, so nothing moves; the pop-out is a Dialog in the overlay root.

## formsculpt 1.56.0 · the round 4 fixes in the window

### app.ts apply, skinOf, syncChecker · every textured object drawn with its texture
- refers-to: frontend/src/app.ts :: apply, showSkin, fetchSkin, syncChecker, restoreImages, forgetScene; frontend/src/viewport/gl-renderer.ts :: upload, hasPaintTexture; frontend/src/engine/service.ts :: ObjectSummary.texture_revision
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-010 and 017 in the viewport: a painted texture was drawn only on the active object (the UV copy and the picture followed the checker), so the eyes, always beside the active Character, showed a plain ball, and the lash cards showed solid black wedges where their coverage map should cut them into lashes (the "black slabs" of shot 32 were the lash cards; the brows' ribbons draw as hairs). Every visible object with UVs and a texture now gets its UV copy and picture in the same frame as its mesh; the checker leaving an object no longer drops a texture of its own.
2. The renderer keeps an object's painted texture when its mesh is replaced, and `fetchSkin` fetches only the UVs while the renderer holds the texture revision the summary names. Fetching and sending both eyes' 1024 px pictures with every moved mesh blocked the page: a CPU profile of the gaze preview spent 22 of 25 s in `texImage2D`. An object that loses its texture has it taken off, a replaced scene forgets what was shown (ids are used again), and a restored WebGL context gives every textured object its texture back, not only the active one.

### app.ts preview; ui/character-eyes.ts play · eye motion without the full refresh
- refers-to: frontend/src/app.ts :: preview; frontend/src/ui/character-eyes.ts :: play; frontend/src/ui/character-panel.ts :: CharacterHost.preview
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-013: each of the 72 preview frames went through `run`, a full refresh (scene, history, selection sets, rig, the whole Character section with get_character), and frames the engine could not reach in time queued behind one another. A preview frame is now dispatched and followed only by get_scene and the meshes that changed, in the refresh queue, and a late frame is skipped for the one due now. 
2. That alone still froze the page (3 poses in 22 s with tasks of 10 s, and with a hairstyle the preview did not end within minutes): the repeated texture uploads (above), then vertex uploads waiting on frames the GPU had not drawn (`bufferData`, 35 of 40 s in the profile with hair). The next pose is now sent only when the last is drawn: `viewport.drawn` waits for the frame and then for a GPU fence, polled so the page stays free, at most 10 s and not at all in a hidden window. Measured on SwiftShader on a loaded two-core machine: no long task without hair (3 poses drawn, the software GPU taking seconds a frame while other builds ran); with shoulder-length waves on a quieter machine, 33 poses in 6.6 s, longest task 63 ms, longest gap between frames 160 ms. Not measured on a real GPU.

### styles/shell.css .field, .add-grid .btn, .char rows, .panel-note.char-hint, .panel-note.char-status · labels and buttons that fit
- refers-to: frontend/src/styles/shell.css :: .field, .field > span:first-child, .field input[type="range"], .add-grid .btn, .char-group, .char.field, .field.char-slider, .field.char-tape, .panel-note.char-hint, .panel-note.char-status, .btn[aria-busy="true"]; frontend/src/ui/character-panel.ts :: constructor (the char class)
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-001 and 002, 003: the Character rows had fixed heights (24 and 26 px) and the button grid's buttons a fixed 30 px, so a label or button text that wrapped was drawn over the row below; the DNA buttons wrap to three lines in English. Rows now have a minimum height and grow, and every `.add-grid` button grows with its text (the rule the Add shapes had), so a row of buttons takes the tallest one's height.
2. S-formsculpt-025: the German panel scrolled sideways because of other sections: a `.field` label column was `1fr` (its minimum the longest word, "Wiederholungsergebnis"), range inputs kept Chrome's 2 px side margin past their column, and tool and three-column button labels ("Alle zusammenfuehren", "Transformieren") ran out of their buttons. The label column is `minmax(0, 1fr)` with labels breaking anywhere, the range margin is zero and buttons wrap; measured afterwards, scrollWidth equals clientWidth in German and Japanese.
3. S-formsculpt-007: static hints (the face hint, the iris palette hint) take their own height (`char-hint`) instead of the two-line scroll box the live notes use. S-formsculpt-016: live notes under the eyes, mouth to lashes, tissue and DNA rows hide while empty (`char-status`) and grow with their text; they change only on a discrete event (a pack arriving, a result), so nothing moves while working.

### ui/character-panel.ts add, syncMeasures, syncMarkers, drawMarkers · framing, tapes and handles
- refers-to: frontend/src/ui/character-panel.ts :: add, syncMeasures, syncMarkers, handles, drawMarkers, CharacterHost.frame, CharacterHost.refresh
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-004: Add Character frames the new Character, as the other Add buttons do (only when the active object changed to a Character). S-formsculpt-005: the tapes are drawn as soon as they arrive; before, only the view's next move drew them. S-formsculpt-009: the precision handles come with the markers and are drawn as small squares beside the round markers.

### ui/character-hair.ts send, pump · grooming steps queue
- refers-to: frontend/src/ui/character-hair.ts :: queue, send, pump, tool, runKey
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-019: a step pressed while another ran was dropped by the busy flag. Steps now queue in order and each pressed button shows busy (`aria-busy`, accent border) until its step is done; the exports still wait for the queue to be empty.

### ui/character-tissue.ts fitPhoto, muscleName, press · photo result, muscle names, the stylised head
- refers-to: frontend/src/ui/character-tissue.ts :: MUSCLES, SIDES, muscleName, fitPhoto, press, constructor (onLanguage)
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-022: Fit Photo is dispatched by the section and its result is told under the buttons: the markers fitted and the error before and after, no face found, or the engine's reason after a translated lead.
2. S-formsculpt-021: the muscle list shows anatomical names with the side (the table's Left and Right) instead of the anatomy pack's ids; the names are the Latin terms anatomy uses everywhere, in every table under the same key so a translator can change them, and an id the table does not know is shown as it is. The names are composed in the window's language, so the list is made again when the language changes.
3. S-formsculpt-023: Add Stylised Head frames the new head (the engine now places it beside the scene).

### ui/character-dna.ts picked · DNA refusals next to the rows
- refers-to: frontend/src/ui/character-dna.ts :: status, picked, DnaHost.refresh
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-024: an import or export the engine refuses is told under the DNA rows, a translated lead with the engine's own reason after it, instead of in the panel's top note.

### app.ts render action; engine/service.ts localFile · Path render from the window's camera
- refers-to: frontend/src/app.ts :: objectAction (render); frontend/src/engine/service.ts :: localFile
- kind: fix
- logged: v1.56.0 · 2026-12-21
1. S-formsculpt-012: Path render sends the window's camera (yaw and pitch from the eye's direction, the target, the distance and the vertical field of view) with the render, through the service's view route or the browser engine's own get_view.

### ui/character-bases.ts, character-pose.ts, character-head.ts, character-panel.ts paintNeeds · nine bases in one section
- refers-to: frontend/src/ui/character-bases.ts; frontend/src/ui/character-pose.ts; frontend/src/ui/character-head.ts; frontend/src/ui/character-panel.ts :: only, paintNeeds, fetchPacks, openMeshes
- kind: rationale
- logged: v1.57.0 · 2026-12-22
1. The section kept every row for every base, disabled. With nine bases most of them would never apply, so a row now shows only when the active character's base has it; the set changes only when another character is picked, never while one is edited.
2. Adding a character downloads what its base needs, after the line under the buttons has named each pack with its size. The other packs are in Character Packs, where they can be removed too.
3. The correctives box stays off until the warning is answered: it shows the engine's own text, untranslated, since the exact wording is what the person agrees to.

### viewport/gl-renderer.ts strands, uLinear · strands and linear paint
- refers-to: frontend/src/viewport/gl-renderer.ts :: strands, strandLight, encoded, decoded, setMaterial
- kind: rationale
- logged: v1.57.0 · 2026-12-22
1. The strand buffers are made from the mesh the window already holds, so the payload stays as it was. The vertex shader widens each strand to at least a pixel, or thin hair would break into dots.
2. Textures arrive display-encoded for every object, so a linear object's texture is decoded for lit shading and shown as it is in clay; its vertex paint is the other way round.
3. Seen close, a head of hair is dozens of strands deep, and each one ran the whole lighting shader. Strands now draw their depth alone first and are shaded where that depth is met. The shaded pass is the same shader built without `discard`, which lets every driver test depth before it shades. A strand thinner than a pixel is drawn on its share of the pixels, each strand on its own ones. Coverage through multisampled alpha was tried and gives every strand of one width the same samples, so hair many strands deep still showed the head through it.

### app.ts apply, style · a character appears whole
- refers-to: frontend/src/app.ts :: apply, style, frameActive; frontend/src/ui/character-panel.ts :: addAndFrame
- kind: fix
- logged: v1.57.0 · 2026-12-22
1. Materials came after the meshes, so a new character drew for a moment in the wrong colours, and then its eyes and hair arrived one by one. The material is now set with the mesh, and a character and its parts are shown together once all are here. A new character is framed on the face.

## formsculpt 1.58.0 · the family's settings window, gear, themes, lists and tour

### src/ui/settings-window.ts, src/ui/preferences.ts, src/ui/providers.ts · Preferences as a window and a rail joined by a wire
- refers-to: src/ui/settings-window.ts (new) :: SettingsWindow; src/styles/settings-window.css (new); src/ui/preferences.ts :: PreferencesDialog; src/ui/providers.ts :: ProvidersPane; src/ui/dialog.ts :: countDialog; src/app.ts :: openPreferences
- kind: feat
- logged: v1.58.0 · 2026-12-21
The shell is FormShot's window with FormTools' dragging. Sections: Theme, Window, Home, Agents, Assistant, Keyboard Shortcuts. The window is built at its first opening, because the engine choice (browser or service) that decides its sections is not known at boot, and only hidden and shown after that. Rail, wire and port are children of the window, so a drag moves all three; one frame computes the path and writes `d` only when it changed. Measured numbers are divided by the page zoom, because the interface size in a browser tab is CSS zoom. Keys: `formsculpt.prefsRailCollapsed`, `formsculpt.dialogSpots`. The Providers dialog is now the Assistant section: its body moved unchanged, `app.providers` opens the window there. Removed: `ProvidersDialog extends Dialog` with its Close button, the theme `<select>`, and the foot's Keyboard Shortcuts, Providers... and Close buttons.

### src/ui/theme.ts, src/ui/family-themes.ts, index.html · the 26 family themes first
- refers-to: src/ui/theme.ts :: FAMILY_THEMES, OWN_THEMES, THEME_CHOICES; src/ui/family-themes.ts :: FAMILY_PROFILES; index.html :: PICKED, FAMILY
- kind: feat
- logged: v1.58.0 · 2026-12-21
Fjord, Aurora and Cocoa are added and Light and High Contrast join the family's list. The id `contrast` was already this app's own high contrast with other colours, so the family's has the id `high-contrast` here and a saved choice keeps its meaning. `light` has the family's colours already. Follow NodeMode, Form family theme, Dark theme and the own High contrast follow under More looks.

### src/dock-tour.ts, src/dock-adapter.ts · the dock's tour shows once
- refers-to: src/dock-tour.ts (new) :: setDockTourSeen, tourAgain, onTourAgain; src/dock-adapter.ts :: tourBlocked, firstRun, registerDock
- kind: fix
- logged: v1.58.0 · 2026-12-21
The shared module sets its flag only when the tour is finished, so closing the dock half way brought it back. `firstRun` is asked last, just before the tour starts, and sets the flag there. A dialog, Home or Android holds the tour back and leaves the flag unset. The flag stays in `formsculpt.dock`; the shell keeps a copy of the window's storage (src-tauri log), so another engine port does not lose it. Nothing in `src/dock` changed.

### src/ui/select-list.ts · every select opens the glass list
- refers-to: src/ui/select-list.ts (new) :: startSelectLists, open, place; src/styles/select-list.css (new)
- kind: feat
- logged: v1.58.0 · 2026-12-21
FormVis puts a button over each `<select>`. Here selects also lie transparent over the tablet and ZUI buttons and are moved between panels, so the select stays as it is and only its list is replaced: a press, Space, Enter, F4 or Alt+Down on any single select opens one shared card in the overlay root, and a choice sets the value and fires `input` and `change`. Enter waits for the select's own listeners first: the choice dialog in `app-dialogs.ts` reads it as OK. Sixteen options or more get a search field. Android keeps the system's list.

### src/ui/icons.ts, src/ui/home.ts, src/app.ts, src/ui/zbrush-layout.ts · FormDeck's gear and Home's seam
- refers-to: src/ui/icons.ts :: GLYPHS.settings; src/app.ts :: buildShell (barTools); src/ui/zbrush-layout.ts :: title tools; src/ui/home.ts :: sidePanel, NAV_MIN, NAV_MAX, NAV_DEFAULT
- kind: feat
- logged: v1.58.0 · 2026-12-21
The settings glyph was sliders. The gear is also the last button of both title bars, with `data-prefs-open` so one function sets `aria-expanded` on every opener. Home's seam takes the arrow keys, Home, End and Enter, a double click resets it to 232 px (it was 248), and hiding the panel by a drag keeps the earlier width.

## formsculpt 1.58.1 · no browser menu on a right-click

### src/ui/browser-menu.ts, src/main.ts, public/splash.html · the browser's menu stays away
- refers-to: src/ui/browser-menu.ts (new) :: hideBrowserMenu, keepsBrowserMenu; src/main.ts; public/splash.html (script)
- kind: fix
- logged: v1.58.1 · 2026-12-23
`browser-menu.ts` is the family's file, copied whole. The window is a web page, so a right-click on the background, a button or a panel opened the browser's own menu (Back, Refresh, Save as, Print). One listener on `document`, in the bubble phase, prevents that; the app's own menus (viewport, object rows, sculpt cards, toolbars, tool rail) run first and are as they were, and so is the right drag that pans. The menu stays only where text is typed: `closest("input")` alone would also keep it on sliders, checkboxes and colour swatches. The terminal keeps it because xterm moves its text box under the pointer, so the menu there is Cut, Copy, Paste. Android is skipped: a long press selects text there and no browser menu exists. The splash is a page of its own with no module, so it has the one line in its script.

## formsculpt 1.58.2 · nothing is replaced or left out without a word

### src/app.ts · questions and reasons
- refers-to: src/app.ts :: fileAction (recover), zb.projects.open, openedNote, bridgeSync, bridgeProblems, apply (dyntopo)
- kind: fix
- logged: v1.58.2 · 2026-12-25
1. Recover Autosave and LightCube's Project shelf replaced the scene and cleared its history at once. Both ask `askUnsaved()` first, as File, Open does. A cancelled project gives the shelf an empty text, since null there means opened.
2. Every sync lists a bridge's problem until it clears, so the list is shown only when it changes. The engine adds the file's time to each problem, so a second save with the same reason is shown again.
3. Dyntopo is greyed out with paint layers and on a Character too, where the engine ignores it.

### src/ui/history-replay.ts DEFAULT_HISTORY · undo has a memory limit from the start
- refers-to: src/ui/history-replay.ts :: DEFAULT_HISTORY
- kind: fix
- logged: v1.58.2 · 2026-12-25
2048 MB, where 0 (no limit) was the default. Steps that change the object list keep a copy of every object, so a session of booleans on a heavy scene could take all the memory. The engine drops the oldest steps and always keeps the newest. The settings are stored together the first time one of them is changed, so whoever has changed one keeps the 0 stored then, and everybody else gets the new limit.

## formsculpt 1.59.0 · Patina materials, and Add Female Toon

### src/patina, src/ui/patina.ts, src/app.ts · the family's window and what its buttons do here
- refers-to: src/patina/patina-window.ts (new) :: PatinaWindow; src/ui/patina.ts (new) :: patinaWindow; src/app.ts :: openPatina, useAlpha; src/ui/command-map.ts :: patina.apply; src/ui/menus.ts
- kind: feat
- logged: v1.59.0 · 2026-12-28
`src/patina/` is the same bytes in four apps and knows no app: `patina.ts` gives it the overlay, a request function, `t`, the two number fields and the actions. Rows, pictures and texts are patched in place, pictures are decoded before they are shown, and places that come and go keep their room. Repeats becomes `tile` from the object's diagonal, as `surface_material` measures it. `useAlpha` was cut out of the alpha file handler so that a material's height can become the brush alpha the same way. Both commands are off in the browser engine, which has no service.

### src/app.ts, src/ui/command-map.ts, src/ui/menus.ts, src/ui/home.ts · Add Head is Add Female Toon
- refers-to: src/app.ts :: PRIMITIVES, the detail's start; src/ui/command-map.ts :: add.female_toon; src/ui/home.ts :: LOCAL_TEMPLATES
- kind: change
- logged: v1.59.0 · 2026-12-28
Removed: `['head', 'Head'],` from PRIMITIVES, `head: c('add.head', 'Add Head', { icon: 'cube' }),` from the command map, `'add.head'` from the Add menu and `['head', 'Head', 'Sculpting bases', {}]` from the templates. The word "Head" stays in the tables, since the Character panel and the retopology patches use it; "Add Head" is no longer asked for.

### src/i18n/more, src/ui/i18n.ts, ../setup/i18n.py · a second table per language
- refers-to: src/i18n/more/*.json (new); src/ui/i18n.ts :: FILES; ../setup/i18n.py :: PATINA, check
- kind: change
- logged: v1.59.0 · 2026-12-28
The main tables are one long file per language, so the new words sit in `more/`, read after the main table; `check` reads both. The translations are ours; no native speaker has read them. es-MX and fr-CA carry their own copies.
Looked at in Chrome at normal speed, with the German window too. Not run: CPU and network throttling, the installed app.

## formsculpt 1.60.0 · FormMaterials and own presets

### src/patina, src/ui/patina.ts, src/ui/menus.ts, src/ui/command-map.ts · the window's maker, shelves and name
- refers-to: src/patina/maker.ts (new) :: knobsOf, coloursOf, applied, Maker; src/patina/patina-window.ts :: tuned, keep, share, take, filter; src/i18n/more2 (new); src/i18n/more (removed); ../setup/i18n.py :: check
- kind: change
- logged: 2026-12-29
The recipe's text stays the one truth: lines such as `rust = 0.3  # how much rust` become sliders, hex colours become swatches, and hue, strength, lightness, depth, width and shuffle are changes to the same text. A control redraws when it is let go, and one drawing waits at most. The list of a thousand has shelves, a search over name, line and shelf, rows of a fixed height with `content-visibility: auto`, and pictures loaded as they come into view.
`more2/` holds the words that `more/` held, with FormMaterials in place of Patina, and the new ones. The translations are ours; no native speaker has read them. The presets' own names and lines are English.
The button in the Layers grid is the last one and two columns wide (`src/styles/shell.css`), because the name broke before its last letter in one column.
In Chrome: search, a preset recoloured and saved, put on a sphere, and the four agent tools with the owner's yes. No layout shift while the controls redraw. Not run: CPU and network throttling, the installed app, macOS, Windows.

## formsculpt 1.61.0 · 3,000 presets in the window

### src/patina/patina-window.ts · shelves with their numbers
- refers-to: src/patina/patina-window.ts :: load
- kind: change
- logged: 2026-12-29
Each shelf in the select box shows how many presets it has. The list is the same plain one: rows off screen are not laid out, and their pictures are not asked for. In Chrome: 3,000 rows, a search, and a new preset put on a sphere. The same window was measured in FormShot with the CPU slowed four times. Not run: a slowed network, the installed app, macOS, Windows.

