# Manual: menus and shortcuts

The menus as formsculpt v1.42.1 builds them in `frontend/src/ui/menus.ts`, with the labels from the command registry. A menu leaves out commands the platform does not have. Ctrl is Cmd on macOS, Alt is Option. Every command is also in the **Command Palette** (Ctrl+K), and Edit, **Keyboard Shortcuts** (Ctrl+/) changes any key.

## File

Home (Alt+Ctrl+H) · New Scene (Ctrl+Alt+N) · Open Project (Ctrl+O) · Open Recent · Save Project (Ctrl+S) · Save As... (Shift+Ctrl+S) · Save Project File... · **Export As** (GLB, OBJ, FBX, USDA, STL, PLY, 3MF) · Export Mesh (Ctrl+E) · Print Check · Repair Mesh · Recover Autosave · Send to NodeMode · Bridge to App · Get Blender Add-on · Send with GoF · Paint from FormSurface · Get GoF for Unreal · Get GoF for Unity · Send to Substance Painter · Sync from Substance Painter · Close Sculpt · Exit

## Edit

Undo (Ctrl+Z) · Redo (Shift+Ctrl+Z) · Replay History · Cut (Ctrl+X) · Copy (Ctrl+C) · Paste (Ctrl+V) · Select All (Ctrl+A) · Duplicate · Delete Object (Delete) · Rename · **Transform** (the Transform and Lattice tools, the gizmo modes, Pin Gizmo, Pivot to View, Apply Typed Transform, Bend, Twist, Taper, Align Objects, Distribute Objects) · **Channels** (copy, paste and clear the mask, the face groups and the paint) · Command Palette (Ctrl+K) · Keyboard Shortcuts (Ctrl+/) · Preferences (Ctrl+,) · Providers...

## Add

Add Sphere · Add Quad Sphere · Add UV Sphere · Add Icosahedron · Add Female Toon · Add Triplanar · Add Cube · Add Cylinder · Add Cone · Add Torus · Add Plane · Apply to Primitive · FormMaterials Shapes · **Build** (Skeleton Mesh, Lathe, 3D Text, Shadow Box, Clear Outlines, Extrude Outline, Capture VDM) · **Array** (Array in Line, Array Radial, Mirror Copy, Array on Curve) · Tube · Insert · Insert brush · VDM stamp

## Sculpt

Orbit · Draw · Clay · Clay strips · Inflate · Pinch · Crease · Flatten · Smooth · Grab · Relax · Planar · Trim · Snake hook · Noise · Smudge · Elastic · Polish · Layer · Nudge · Layer reset · Drag stamp · Drag dot · Curve stroke · Silhouette · Apply Curve · Clear Curve · Edit Last Stroke as Curve · Curve from Mask Edge · Curve from Group Border · Snake Curve from Mask · Curve Bridge Between Two Groups · Load Alpha · Mirror X · Mirror Y · Mirror Z · Invert Brush · Dynamic Topology · Show Symmetry Line · Show Surface Cursor · Show Mirrored Cursors · Show Brush Reach

## Mask

Mask · Box mask · Lasso mask · Topo mask · Mask group · Invert Mask (Ctrl+I) · Clear Mask (Shift+Ctrl+A) · Blur Mask · Sharpen Mask · Grow or Shrink Mask · Shrink Mask · Mask by Cavity · Mask Peaks · Mask by Color · Group from Mask · Auto Groups · Groups by Paint · Groups by UV · Group brush · Slice curve · Hide Masked Faces · Invert Hidden Faces · Show All Faces · Hide group · Extract · Extrude · Inset · **Selection Sets** (Save, Restore, Delete Selection Set)

## Topology

Subdivide · Voxel Remesh (Ctrl+R) · Decimate · Fill Holes · Quad Remesh · Field Remesh · Delete Faces · Bridge · Bevel Edges · Project Detail · Check Mesh · Retopo quad · Edge loop · Bevel edge · Clip · Lasso cut · Lasso trim · Trim curve · Add joint · **Multires** (Divide Ctrl+D, Multires Higher Level, Multires Lower Level, Delete Lower, Delete Higher, Reconstruct Lower)

## Object

Duplicate · Instance · Un-instance · Sync Instances · Split Parts · Merge · Rename · Validate Triplanar · Boolean Union · Boolean Subtract · Boolean Intersect · Align Objects · Distribute Objects · Folder · Isolate Folder · Drape Cloth · Pose · Grow Fibers · Pose joint · Comb fibers · Cut fibers · **Layers** (Add Layer, Apply Layer, Delete Layer, Surface Noise, FormMaterials) · Hide Object · Isolate Object · Show All Objects · Delete Object

## Paint

Paint · Fill Paint · Clear Paint · Unwrap UVs · Pack UVs · Unwrap · Turn UV Island 90 · Scale UV Island Up · Scale UV Island Down · Redraw UV View · Relax UVs · Even UV Density · Show UV Density · Sew UV Island to a Neighbour · Cut UV Seam Along Path · Straighten UV Path · Clear UV Pins and Path · Bake Maps · Download Maps · Project Image · Tile Image · FormMaterials · **Paint Layers** (Add, Delete, Merge Down, Flatten, Move Up, Move Down)

## View

View Front (1) · View Back (Ctrl+1) · View Right (3) · View Left (Ctrl+3) · View Top (7) · View Bottom (Ctrl+7) · Toggle Orthographic (5) · Frame Active Object (F) · Set Pivot Here · Show Face Groups · UV Checker · Trackball Rotation · Floor Grid (Shift+P) · Wireframe (Shift+W) · Wire on Active Object Only · X-ray (Alt+X) · Darken Others · Statistics Overlay · Gradient Background · **Saved Views** (Save View…, Next Saved View, Previous Saved View) · Fly Navigation (Shift+F) · **Smooth Preview** · Load Reference Image · Clear Reference Image · Load Matcap · Load HDRI · Add Light · Remove Light · Record Turntable · Record History Movie · Path Render · Add Animation Key · Record Animation · Clear Animation Keys · Connect 3D Mouse · Use the Desktop's Titlebar (Linux)

## Window

Tablet Layout · Panel on the Left · **Interface Size** (Zoom In Ctrl+=, Zoom Out Ctrl+-, Actual Size Ctrl+0) · **Theme** · Translucent panels · Clear Tool Rail · Run Plugin · Reload Plugins · New Toolbar… · Second Press Swaps Tool · Input Bindings · Export Layout… · Import Layout… · Show or Hide Terminal (Ctrl+J) · New Terminal · Claude Code (Shift+Ctrl+J) · Chat with Claude (Alt+Ctrl+J) · Assistant

## Help

Keyboard Shortcuts · Command Palette · Chat with Claude · Claude Code · About formsculpt. A Demos submenu shows at the top when the build carries demos; v1.42.1 carries none (`DEMOS` in `frontend/src/ui/demos.ts` is empty).

## Keys outside the menus

| Action | Keys |
|---|---|
| Larger, smaller brush | `]`, `[` |
| Hold to Smooth | hold Shift with a sculpting brush |
| Invert the brush while held | Ctrl |
| Subdivision level up, down (Set Level) | D, Shift+D |

Keyboard Shortcuts also binds a modifier on its own (press and let go Shift, Ctrl, Alt or Cmd), and reports a conflict for any key. Window, **Input Bindings** maps the pen's buttons and gamepads, each with one command on a tap and another on a hold (a held tool is temporary: the pen's barrel button held while drawing can smooth); gamepad sticks turn and move the camera. Bindings travel in layout files.

Related: [[User-Manual]] · [[Manual-Preferences-and-Layouts]]
