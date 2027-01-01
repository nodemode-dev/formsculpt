# formsculpt tools

Generated from the engine's command registry (formsculpt 1.61.1) by `./formsculpt agents sync`; do not edit by hand.

## Contents

- Engine: `get_engine_info`
- Scene: `get_scene`, `new_scene`, `edit_primitive`, `add_group`, `set_parent`, `delete_group`
- Viewing: `get_view`, `record_turntable`, `record_animation`, `record_history`, `save_view`, `list_views`, `delete_view`, `pick`
- Objects: `set_visibility`, `set_folder`, `arrange_objects`, `add_primitive`, `skeleton_mesh`, `shadow_box`, `triplanar_solid`, `edit_build`, `text_mesh`, `extrude_shape`, `curve_tube`, `sample_curve`, `curve_ik`, `curve_from_border`, `curve_bridge`, `lathe`, `select_object`, `delete_object`, `cloth_drape`, `pose`, `grow_fibers`, `pose_joint`, `groom_fibers`, `duplicate_object`, `rename_object`, `transform_object`, `deform_object`, `warp_along_curve`, `lattice_deform`, `merge_objects`, `split_parts`, `array_object`, `instance_object`, `uninstance_object`, `sync_instance_children`, `repeat_object`, `scatter_on_surface`, `insert_mesh`, `insert_along`, `boolean`, `selection_set_save`, `selection_set_restore`, `selection_set_delete`, `selection_set_list`, `channel_copy`, `channel_paste`, `channel_clear`
- History: `get_history`, `history_go_to`, `set_history_limits`, `set_history_camera`, `undo`, `redo`
- Painting: `set_material`, `paint_fill`, `texture_create`, `texture_clear`, `get_texture`, `pick_paint`, `spotlight_add`, `spotlight_set`, `spotlight_list`, `spotlight_image`, `spotlight_remove`, `spotlight_apply`, `paint_project`, `paint_layer_add`, `paint_layer_set`, `paint_layer_select`, `paint_layer_delete`, `paint_layer_merge`, `paint_layer_flatten`, `paint_clear`, `uv_unwrap`, `uv_move_point`, `get_uv_layout`, `uv_pick`, `get_uvs`, `uv_path`, `uv_transform`, `uv_relax`, `uv_straighten`, `uv_pack`, `uv_density`, `uv_equalize`, `uv_sew`, `uv_cut`, `uv_tiles`, `uv_to_tile`, `uv_pack_udim`, `bake_maps`
- Topology: `bevel_edges`, `cut_shape`, `retopo_face`, `retopo_patch`, `get_wire`, `insert_edge_loop`, `delete_edge_loop`, `delete_faces`, `bridge`, `poly_pick`, `get_creases`, `zmodel_edge`, `zmodel_face`, `zmodel_point`, `clip_plane`, `bevel_edge`, `split_shape`, `subdivide`, `remesh_voxel`, `decimate`, `fill_holes`, `mesh_check`, `quad_remesh`, `field_remesh`, `project_detail`, `multires_divide`, `multires_set_level`, `multires_delete_higher`, `multires_delete_lower`, `multires_reconstruct`, `repair_mesh`
- Sculpting: `sculpt_stroke`, `brush_reach`, `alpha_load`, `vdm_stamp`, `vdm_capture`
- Files: `send_to_substance`, `substance_sync`, `save_project`, `open_project`, `import_mesh`, `export_mesh`, `bridge_send`, `bridge_sync`, `gof_send`, `link_pull`, `link_push`, `print_check`, `set_real_size`
- Rigging: `create_rig`, `get_rig`, `delete_rig`, `auto_weights`, `paint_weights`, `smooth_weights`, `mirror_weights`, `normalize_weights`, `set_skinning`, `reset_pose`, `joint_weights`
- Characters: `character_pack`, `list_body_controls`, `add_character`, `set_body_shape`, `get_character`, `detach_character`, `set_character_level`, `list_base_meshes`, `add_base_mesh`, `set_head_identity`, `show_garment`, `list_poses`, `apply_pose`, `rest_pose`, `pose_correctives`, `body_measurements`, `pin_measurement`, `adjust_fat`, `export_measurements`, `edit_body_layers`, `blend_bodies`, `list_face_markers`, `drag_face_marker`, `face_precision`, `fair_face`, `set_expression`, `edit_jaw`, `reset_face`, `add_eyes`, `set_eye_material`, `iris_palette`, `set_gaze`, `generate_eye_motion`, `set_mouth`, `set_lips`, `export_lip_maps`, `set_brows`, `set_lashes`, `list_groom_styles`, `set_hairstyle`, `groom_hair`, `simulate_hair`, `export_hair`, `fit_photo`, `set_face_muscles`, `list_face_muscles`, `settle_body_tissue`, `add_stylised_head`, `dna_warning`, `inspect_dna`, `import_dna`, `export_dna`, `set_skin`, `set_makeup`, `export_look`
- Masking: `mask_invert`, `mask_clear`, `mask_blur`, `mask_sharpen`, `mask_cavity`, `mask_by_color`, `mask_grow`, `mask_topology`, `mask_shape`, `mask_by_group`, `extract_mask`, `extrude_mask`, `inset_mask`
- Face groups: `group_from_mask`, `group_from_outline`, `group_paint`, `group_auto`, `group_clear`, `hide_faces`, `hide_shape`
- Layers: `layer_add`, `surface_noise`, `surface_material`, `formmaterials_info`, `formmaterials_preview`, `formmaterials_apply`, `formmaterials_shape`, `layer_select`, `layer_set_strength`, `layer_delete`, `layer_apply`, `layer_set`, `layer_offset`, `layer_bake`, `layer_extract`

## get_engine_info

The engine's name and version. Use it to confirm the engine is reachable before other calls.

- no parameters

Note: read-only.

## get_scene

Every object in the scene with its id, name, visibility, vertex and triangle counts and bounds, which object is active, and the names of the saved camera views. Call it first to learn object ids.

- no parameters

Note: read-only.

## get_view

Render the scene to a PNG and return it, so you can see the model: drawn on the CPU with the window's shading (clay matcap by default, paint shown, masked areas darkened), framed to fit, with or without the window open. Check your work with it after each step that changes shape, from more than one view (front, right and top read proportions; three_quarter reads form).

- `aperture`: number; default 0; range 0 to 1; Path render: depth of field lens size as a fraction of the framed size; 0 keeps everything sharp, 0.05 is a gentle blur.
- `background`: string (dark | light | transparent); default "dark"
- `bounces`: integer; default 4; range 1 to 8; Path render: how many times light may bounce.
- `contrast`: number; default 1; range 0.25 to 2.5; Path render grade: contrast about mid grey (1 as rendered).
- `denoise`: boolean; default false; Path render: smooth the noise with an edge-aware filter guided by the surfaces' normals, depth and colour, keeping edges and painted detail sharp; away from edges 32 samples denoised are about as clean as 128 without it. The beauty pass only.
- `distance`: number; range 0 to inf; With target: the eye's distance from it.
- `exposure`: number; default 1; range 0 to 16; Path render grade: a multiplier on the light (2 is a stop brighter).
- `focus`: number; range 0 to inf; Path render: distance from the camera that stays sharp, in world units; the framed centre when omitted.
- `fov_deg`: number; default 40; range 5 to 120; With target: the window's vertical field of view; the picture shows what that view shows at that distance.
- `frame`: string (all | active); default "all"; Fit the camera to all drawn objects or to the active one (others still drawn).
- `height`: integer; default 640; range 64 to 4096
- `ids`: array of integer; Only these objects; every visible object when omitted.
- `lights`: array of object; Path render: directional and spot lights added to the key light (a rim, fill or a pool of light).
- `pass`: string (beauty | depth | normal | ao); default "beauty"; Path render: the lit image, or a compositing pass (depth near white to far black, world normal as colour, ambient occlusion).
- `pitch`: number; range -90 to 90; Degrees above the horizon; overrides view.
- `render`: string (preview | path); default "preview"; preview draws as the window does (fast); path is a path-traced production render: sky and sun light with soft shadows, light bouncing between surfaces, glossy metal and smooth paint, glowing and see-through paint (seconds to minutes; samples and bounces trade time for noise).
- `samples`: integer; default 32; range 1 to 1024; Path render: paths per pixel; 32 is a quick look, 256 a clean final image.
- `saturation`: number; default 1; range 0 to 2; Path render grade: 0 grey, 1 as rendered, 2 doubled.
- `saved`: string; Look from a saved view's direction (save_view, list_views); overrides view.
- `shading`: string (clay | wax | pearl | bronze | gray | pbr | groups); default "clay"; The window's matcaps, or pbr for painted roughness and metalness under three lights.
- `smooth`: integer; default 0; range 0 to 3; Dynamic subdivision: draw each object Loop-subdivided this many levels (the window's Smooth preview); the meshes are not changed.
- `smooth_shading`: boolean; default true; Shade smooth (normals blended across faces) or, when false, faceted, so the topology shows; an object's own smooth_shading (set_material) wins over this unless it is auto.
- `sun`: boolean; default true; Path render: keep the window's key light.
- `target`: array of number; With distance: look at this point from yaw and pitch, as the window's camera does, instead of fitting a frame.
- `temperature`: number; default 0; range -1 to 1; Path render grade: white balance, negative cooler, positive warmer.
- `tone`: string (reinhard | aces | none | agx | neutral); default "reinhard"; Path render: how light is brought to the screen. reinhard is soft; aces filmic and contrasty; agx keeps hot colours from skewing, fading them toward white as film does; neutral keeps base colours almost exact and only compresses highlights; none clips.
- `view`: string (three_quarter | front | back | right | left | top | bottom); default "three_quarter"; Camera direction; three_quarter is front-right and a little above, as the window opens. Front looks along -z.
- `width`: integer; default 640; range 64 to 4096; Up to 4096, so 4K (3840 by 2160) renders; a path render that large takes minutes.
- `yaw`: number; range -360 to 360; Degrees around the vertical axis from the front; overrides view.

Note: read-only.

## record_turntable

Render the scene turning once around the vertical axis and write it as a looping animated PNG (plays in browsers like a GIF, in full colour): a presentation of the model from every side. Rendered headless with get_view's shading; the window's View section downloads one.

- `background`: string (dark | light | transparent); default "dark"
- `fps`: integer; default 24; range 1 to 60
- `frames`: integer; default 48; range 8 to 180; Frames for one full turn.
- `ids`: array of integer; Only these objects; every visible object when omitted.
- `path`: string; required; Where to write the animation, ending in .png (an animated PNG that browsers play in a loop).
- `pitch`: number; default 15; range -89 to 89; Degrees above the horizon.
- `shading`: string (clay | wax | pearl | bronze | gray | pbr | groups); default "clay"
- `size`: integer; default 384; range 64 to 1024; Width and height in pixels.

Note: removes or replaces (undoable).

## record_animation

Timeline: render keyframed camera moves (yaw, pitch, zoom) and sculpt layer strengths (morphs such as a smile or a blink) to a looping animated PNG, eased between keys. Keys are {time in seconds, yaw, pitch, zoom, layers: [{id, layer, strength}]}; a value a key leaves out carries on from the keys around it. The scene is left as it was. Use it for a camera fly-around, a reveal or a before-and-after morph.

- `background`: string (dark | light | transparent); default "dark"
- `ease`: string (smooth | linear); default "smooth"
- `fps`: integer; default 24; range 1 to 60
- `ids`: array of integer; Only these objects; every visible object when omitted.
- `keys`: array of object; required; Keyframes. Each value holds from its key to the next key that sets it, eased between them; values a key leaves out carry on from the keys around it.
- `path`: string; required; Where to write the animation, ending in .png (an animated PNG that browsers play in a loop).
- `shading`: string (clay | wax | pearl | bronze | gray | pbr | groups); default "clay"
- `size`: integer; default 384; range 64 to 1024; Width and height in pixels.

Note: removes or replaces (undoable).

## record_history

Undo history movie: render the model at every step of the undo history from the start to now, one frame per step, to a looping animated PNG (optionally turning the camera across it), then leave the scene and history where they were. Shows how a sculpt was built up.

- `background`: string (dark | light | transparent); default "dark"
- `camera`: string (fixed | steps); default "fixed"; fixed uses view and turn; steps looks at each step from the direction it was made from (recorded by set_history_camera), falling back to view and turn where a step has none.
- `fps`: integer; default 4; range 1 to 30; Undo steps shown per second.
- `path`: string; required; Where to write the movie, ending in .png (an animated PNG).
- `shading`: string (clay | wax | pearl | bronze | gray | pbr | groups); default "clay"
- `size`: integer; default 384; range 64 to 1024
- `turn`: number; default 0; range -720 to 720; Degrees the camera turns over the whole movie, so the build is seen from around it.
- `view`: string (front | back | left | right | top | bottom | three_quarter); default "three_quarter"

Note: removes or replaces (undoable).

## save_view

Keep a camera view by name with the scene (orbit target, distance, yaw and pitch in degrees, orthographic): saved in projects, listed by list_views, looked through with get_view's saved argument, and recalled in the window. Saving under a name already used replaces that view. Not an undo step.

- `distance`: number; required; range 0 to inf; The eye's distance from the target.
- `name`: string; required; The view's name; saving under a name already used replaces that view.
- `ortho`: boolean; default false
- `pitch`: number; required; range -90 to 90; Degrees above the horizon.
- `target`: array of number; required; The orbit target in world space.
- `yaw`: number; required; Degrees around the vertical axis from the front.

## list_views

The scene's saved camera views, in the order they were saved, each with its name, target, distance, yaw, pitch and orthographic.

- no parameters

Note: read-only.

## delete_view

Remove a saved camera view by name. Not an undo step.

- `name`: string; required; The saved view to delete.

Note: removes or replaces (undoable).

## pick

Cast a ray (origin and direction in world space) and report the nearest visible object hit: its id, the point, the face normal, the distance and the mask there (0 unmasked to 1 masked, read across the triangle). The window uses it to pivot the camera on a double-clicked point and for the one-tap mask shortcuts.

- `direction`: array of number; required
- `origin`: array of number; required

Note: read-only.

## set_visibility

Hide or show objects, isolate some (hiding the rest) or show all. Hidden objects are not drawn, picked, rendered by get_view or exported by default; they stay in the scene and in saved projects.

- `action`: string (hide | show | isolate | show_all); required; hide or show the ids; isolate shows only the ids (or the active object) and hides the rest; show_all shows everything.
- `folder`: string; Instead of ids: every object in this folder.
- `ids`: array of integer; The objects or groups; the active object when omitted. Everything under each in the hierarchy goes with it.

## set_folder

File objects under a named folder in the scene list (one level), or take them out with an empty name, so a scene of many parts stays readable; set_visibility can then hide, show or isolate a whole folder. Saved in projects. One undo step.

- `folder`: string; required; The folder name; an empty string takes them out of any folder.
- `ids`: array of integer; The objects to file; the active object when omitted.

## arrange_objects

Line objects up on an axis by their bounds' min, centre or max (at the first object's), or distribute them with equal gaps between the outermost two. Objects with subdivision levels move with all their levels. One undo step.

- `axis`: string (x | y | z); default "x"
- `ids`: array of integer; The objects to arrange; every object when omitted.
- `mode`: string (min | center | max | distribute); default "center"; min, center and max line the objects' bounds up on the axis (at the first object's); distribute spaces them evenly between the outermost two, with equal gaps between their bounds.

## get_history

Every undo step, oldest first, by name, and how many of them are done; the rest are undone and can be redone. Also the memory each step keeps (bytes) and their total, the camera each step was made from (null where none was recorded) and the limits set with set_history_limits.

- no parameters

Note: read-only.

## history_go_to

Undo or redo until exactly `done` steps of get_history's list are done: jump back to any earlier state, or forward again. Returns the camera of the step reached (the last done step, or the first step at 0) when one was recorded, so a viewer can show it from where it was made.

- `done`: integer; required; range 0 to inf; How many steps of get_history's list should be done; earlier numbers undo, later ones redo.

## set_history_limits

How many undo steps the history keeps (1 to 10000, 200 by default) and how much memory they may keep together (max_memory_mb, 0 for no limit). Over either limit the oldest steps are dropped, now and as new steps come; the newest step is always kept. Not saved in projects.

- `max_memory_mb`: integer; range 0 to 65536; Memory the steps may keep together, in MB; 0 is no limit; the current limit when omitted.
- `max_steps`: integer; range 1 to 10000; Undo steps kept; the current limit when omitted.

## set_history_camera

The camera the next undo steps record: orbit target, distance, yaw and pitch in degrees (get_view's convention) and orthographic. The window sends its view as it settles, so going to a step or replaying the history shows each step from where it was made; clear stops recording. Changes no model state.

- `clear`: boolean; default false; Stop recording a camera with the next steps.
- `distance`: number; range 0 to inf; The eye's distance from the target.
- `ortho`: boolean; default false
- `pitch`: number; range -90 to 90; Degrees above the horizon.
- `target`: array of number; The orbit target in world space.
- `yaw`: number; Degrees around the vertical axis from the front.

Note: read-only.

## new_scene

Remove every object and start an empty scene.

- no parameters

Note: removes or replaces (undoable); in the window: Mod+Alt+N.

## add_primitive

Add a primitive mesh centred at the origin and make it active. Kinds: sphere (an icosphere; subdivisions 0 to 9, each level four times the triangles; 6 gives 81,920), uv_sphere, cube (divisions per edge), cylinder, cone, torus, plane, icosahedron (20 flat faces, split by detail, or round with project) and quad_sphere (a cube of quads pushed onto a sphere: no poles, even quads, good for sculpting), female_toon (a cartoon woman's head without a neck, Blender Studio's generic head in its female cartoon shape, CC0; facing +z, 2 tall at size 1, all quads; detail 0 to 5 subdivisions, default 2 gives 40,448 triangles), and triplanar (three crossing planes of detail cells a side, default 64, each with a masked disc; mask shapes on them and triplanar_solid turns them into a solid). Returns the new object's summary.

- `detail`: integer; range 0 to 2048; Subdivisions for sphere (0 to 9, default 5), icosahedron (0 to 9, default 0: the 20 faces) and female_toon (0 to 5, default 2), divisions per side for cube, plane and quad_sphere (default 16), segments for the round kinds (default 64).
- `height`: number; default 2; range -inf to 1000; Cylinder and cone height.
- `kind`: string (sphere | uv_sphere | cube | cylinder | cone | torus | plane | icosahedron | quad_sphere | female_toon | triplanar); required
- `name`: string
- `project`: boolean; default false; Icosahedron: push every point out onto the sphere (round, as sphere is) instead of keeping the faces flat.
- `size`: number; default 1; range -inf to 1000; Radius for sphere, uv_sphere, icosahedron, quad_sphere, cylinder, cone and the torus ring; edge length for cube and plane; half the height for female_toon.
- `thickness`: number; default 0.3; range -inf to 1000; Torus tube radius.

## set_material

Set how light passes into and through an object in lit shading: subsurface scattering (skin, wax, jade, marble: light enters, picks up subsurface_color and glows through thin parts within subsurface_radius) and transmission with refraction (glass, water, resin, at an ior); and its blend, opaque, dithered (see-through by a fine pattern at an opacity) or additive (adds its light, hides nothing). Given values change; the rest stay. Lit shading and the path render both show them. Saved in projects; one undo step.

- `blend`: string (opaque | dithered | additive); How the surface covers what is behind it: opaque; dithered (see-through by a fine pattern, a share 1 - opacity left out, no sorting needed, keeps shadows); additive (adds its light, hides nothing, casts no shadow: glows, holograms, beams). For glass or water use transmission instead.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `ior`: number; range 1 to 2.5; Index of refraction: water 1.33, glass 1.5, diamond 2.4.
- `opacity`: number; range 0 to 1; Dithered: the share of the surface drawn. Additive: how much light it adds. Opaque ignores it.
- `smooth_shading`: string (auto | on | off); on shades smooth (normals blended across faces), off faceted (each face shaded on its own, so the topology shows: a flat icosahedron, hard-surface pieces), auto follows the view's Smooth shading setting (get_view's smooth_shading).
- `subsurface`: number; range 0 to 1; How much light enters and comes back out tinted: skin 0.3 to 0.6, wax and jade 0.8.
- `subsurface_color`: array of number; The tint light picks up inside, linear RGB (skin is a warm red).
- `subsurface_radius`: number; range -inf to 1000; How far light travels inside, in world units; thin parts such as ears glow when lit from behind.
- `transmission`: number; range 0 to 1; How much light passes through, refracted: 1 for clear glass or water.

## edit_primitive

Change a primitive's size, detail, height or thickness after making it, as long as nothing else has changed it since (no stroke, transform, remesh or level): get_scene shows primitive with its settings while it is still editable. Use it to settle proportions and resolution before sculpting. One undo step.

- `detail`: integer; range 0 to 2048; Subdivisions for sphere (0 to 9, default 5), icosahedron (0 to 9, default 0: the 20 faces) and female_toon (0 to 5, default 2), divisions per side for cube, plane and quad_sphere (default 16), segments for the round kinds (default 64).
- `height`: number; default 2; range -inf to 1000; Cylinder and cone height.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `project`: boolean; default false; Icosahedron: push every point out onto the sphere (round, as sphere is) instead of keeping the faces flat.
- `size`: number; default 1; range -inf to 1000; Radius for sphere, uv_sphere, icosahedron, quad_sphere, cylinder, cone and the torus ring; edge length for cube and plane; half the height for female_toon.
- `thickness`: number; default 0.3; range -inf to 1000; Torus tube radius.

## skeleton_mesh

Build a base mesh from a skeleton of spheres ([x, y, z, radius]) joined by tapered limbs (links are index pairs), merged smoothly into one watertight, even mesh and made active: the quick way to block out a figure, animal or hand before sculpting. Unlinked spheres stay round. Raise resolution for thin limbs.

- `blend`: number; default 0.3; range 0 to 1; How softly limbs merge where they meet, as a fraction of the mean radius.
- `links`: array of array; Pairs of sphere indices joined by a tapered limb.
- `name`: string; Name for the new object; a default when omitted.
- `resolution`: integer; default 96; range 32 to 256; Voxel cells along the longest side.
- `spheres`: array of array; required; Joints as [x, y, z, radius].

## shadow_box

Build a base mesh from two or three outlines: the solid whose silhouette from the front is `front` (x, y), from the side `side` (z, y) and from above `top` (x, z), each extruded and intersected, with rounded edges. Fast blocking for props, heads in profile, vehicles, furniture: draw the side profile and the front shape and sculpt from there. A new watertight object.

- `blend`: number; default 0.05; range 0 to 0.5; Rounds the edges where the outlines meet, as a fraction of the solid's size.
- `front`: array of array; The outline seen from the front, as [x, y] points in world units (a closed polygon).
- `name`: string; Name for the new object; a default when omitted.
- `resolution`: integer; default 128; range 32 to 256; Voxel cells along the longest side.
- `side`: array of array; The outline seen from the side (the right view), as [z, y] points.
- `top`: array of array; The outline seen from above, as [x, z] points.

## triplanar_solid

Turn a triplanar's masks into a solid: add_primitive kind triplanar makes three crossing planes (front x, y; side z, y; top x, z), each starting with a masked disc; mask a shape on each (mask brush, mask_shape and the rest, mask 1 is solid), then this keeps every point whose projections lie in the masked part of all three, rounded where they meet and polygonized into a watertight quad mesh. The planes become the solid (one undo step), or with keep_planes the solid is added beside them to preview.

- `blend`: number; default 0.04; range 0 to 0.5; Rounds the edges where the three masks meet, as a fraction of the solid's size.
- `id`: integer; range 1 to inf; A triplanar object (add_primitive kind triplanar); the active object when omitted.
- `keep_planes`: boolean; default false; Add the solid as a new object and keep the planes to paint further (a preview); otherwise the planes become the solid (Validate).
- `resolution`: integer; default 128; range 32 to 256; Voxel cells along the longest side.

## edit_build

Remake a tube (curve_tube), lathe or skeleton from changed settings while it has not been sculpted or otherwise changed since: a new curve or profile, single points moved by index (move) or given sharp, round, radius or twist (set_points), and for tubes the interp, radius_mode, sides, profile, twist, spiral, spiral_offset, cap and hole as well as the radius, segments, smoothing or closure. For a skeleton, add grows a new sphere linked to the nearest joint and drag moves the joint nearest a point (the Armature Spheres workflow), then the base mesh is remade. get_scene shows editable_build on objects that can still be edited. One undo step.

- `add`: object; Skeleton: add a sphere at point, linked to the nearest sphere (Armature Spheres: click beside a joint to grow a limb).; fields point, radius
- `blend`: number; range 0 to 1; Skeleton: how softly limbs merge.
- `cap`: string (flat | round | none); Tube: the end caps.
- `closed`: boolean; Tube: close the curve into a ring.
- `drag`: object; Skeleton: move the sphere nearest from to to.; fields from, to
- `hole`: number; range 0 to 1000000; Tube: wall thickness of a hollow pipe; 0 for solid.
- `id`: integer; range 1 to inf; A tube, lathe or skeleton; the active object when omitted.
- `interp`: string (catmull_rom | bspline | linear); Tube or lathe: how the path runs between points.
- `links`: array of array; Skeleton: new links.
- `move`: array of object; Tube: move single curve points by index (to [x, y, z] or [x, y, z, radius]); lathe: move profile points (to [radius, y]); skeleton: replace spheres (to [x, y, z, radius]).
- `points`: array of value; Tube: a new curve, as [x, y, z], [x, y, z, radius] or objects {p, radius, twist, sharp, round}.
- `profile`: value; Lathe: a new outline, as [radius, y] or {p, sharp, round}. Tube: a cross-section preset or a closed polygon of [x, y] points.
- `radius`: number; range -inf to 1000000; Tube: the radius for points without their own.
- `radius_end`: number; range 0 to inf; Tube: the far-end radius for start_end.
- `radius_mode`: string (per_point | uniform | start_end); Tube: how radii are chosen.
- `resolution`: integer; range 32 to 256; Skeleton: voxel cells along the longest side.
- `segments`: integer; range 3 to 256; Steps around the tube or the lathe's axis.
- `set_points`: array of object; Tube or lathe: change flags of single points by index without touching their positions: sharp (corner), round (fillet radius on a sharp point), radius and twist in degrees (tube only). null clears a field.
- `sides`: integer; range 3 to 128; Tube: sides around the circle profile.
- `smooth`: integer; range 1 to 32; Tube: curve steps between points.
- `spheres`: array of array; Skeleton: new joints as [x, y, z, radius].
- `spiral`: number; range -1000 to 1000; Tube: turns of the cross-section around the path.
- `spiral_offset`: number; range -1000000 to 1000000; Tube: distance of the cross-section from the path.
- `twist`: number; range -36000 to 36000; Tube: total roll along the path in degrees.

## text_mesh

Make solid 3D text: the words in a rounded single-stroke font (capitals, digits, common punctuation; newlines for more lines), `size` tall, `weight` thick and `depth` deep, centred on the origin and facing the front. One watertight object, ready to sculpt, boolean into a base (engraved or raised lettering on a plinth) or print.

- `depth`: number; range -inf to 100; How deep the letters are along z; a quarter of the size when omitted.
- `name`: string; Name for the new object; a default when omitted.
- `resolution`: integer; range 48 to 512; Voxel cells along the longest side; chosen so each stroke is about six cells wide when omitted.
- `size`: number; default 1; range -inf to 100; Capital height in world units.
- `text`: string; required; The words; a newline starts another line. Letters are drawn as capitals; the font has A-Z, 0-9, space and . , : - + ! ? ' /.
- `weight`: number; default 0.14; range 0.04 to 0.4; Stroke width as a fraction of the size.

## extrude_shape

Make a solid from flat vector outlines: closed [x, y] outlines seen from the front, outlines inside others cut holes, pushed out to `depth` with edges rounded by `round`. Logos, badges, cookie-cutter shapes, panels and plates. One watertight object.

- `depth`: number; range -inf to 100; Thickness along z; a fifth of the shape's width when omitted.
- `name`: string; Name for the new object; a default when omitted.
- `outlines`: array of array; required; Closed outlines as lists of [x, y] points in world units, seen from the front; an outline inside another cuts a hole (a ring, a letter O, a window).
- `resolution`: integer; range 48 to 512; Voxel cells along the longest side; 160 to 512 by the shape's detail when omitted.
- `round`: number; default 0; range 0 to 50; Rounds the edges by this many world units (at most half the depth).

## bevel_edges

Round every edge sharper than `radius`: convex edges (a box's corners and rims), concave ones (where parts meet) or both, while flat faces stay in place, as one undo step. A volumetric bevel for hard-surface pieces, booleans and shadow boxes; the object is remeshed watertight at resolution. The radius must span at least a voxel and a half.

- `edges`: string (convex | concave | both); default "convex"; convex rounds outer edges (a box's corners), concave fills inner ones (where a handle meets a cup), both does each.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `radius`: number; range -inf to 1000; The round's radius in world units; a twentieth of the object's largest side when omitted.
- `resolution`: integer; default 192; range 32 to 320; Voxels along the longest side; the object is remeshed at this resolution.

## cut_shape

Hard-surface cut: extrude an outline (shape lasso, polygon, curve, path or line; see shape) straight through the object along `direction` (the way it is seen) and take away what it covers, or with keep inside keep only that, as one undo step. Lasso a notch, a vent, a window or a bevelled slot; trim a block to a profile. round softens the cut edges. The object is remeshed watertight at resolution; points from pick or a view's frame give the outline.

- `direction`: array of number; required; The way the outline is seen, from the eye into the scene; the cut goes all the way through the object along it.
- `flip`: boolean; default false; Invert the shape: swaps what keep outside and keep inside take.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `keep`: string (outside | inside); default "outside"; outside removes what the outline covers (a lasso cut, a hole, a notch); inside keeps only what it covers (trimming a block to a profile).
- `outline`: array of array; required; The shape's points as [x, y, z] world points, drawn as seen along direction (only their positions across the direction count). Three or more for lasso, polygon and curve, two or more for path, exactly two for line.
- `resolution`: integer; default 192; range 32 to 320; Voxels along the longest side; the object is remeshed at this resolution.
- `round`: number; default 0; range 0 to 100; Rounds the cut edges by this many world units; 0 leaves them sharp.
- `shape`: string (lasso | polygon | curve | path | line); default "lasso"; lasso and polygon: the points are the corners of a closed outline. curve: control points of a closed smooth outline (Catmull-Rom, 8 samples per span). path: an open polyline thickened to stroke_width (keep bends gentle; a very sharp turn can overlap itself). line: the half-plane on the left of the direction from point 0 to point 1, in the plane across the view where the first axis runs to the screen's right and the second down for a front view (y down); it is clipped to the object's extent.
- `stroke_width`: number; range -inf to 100000; path only: the stroke's full width in world units; 5 percent of the object's largest side when omitted.

## curve_tube

Sweep a cross-section along a curve through the given points and make it active: hair strands, horns, tails, cables, straps, piping, ropes, springs, pipes. Points can be smooth or sharp corners, and a sharp point with round becomes a circular fillet; interp picks catmull_rom, bspline or linear; radius is per point, uniform or tapered start to end; profile is circle, square, triangle, star, flat or your own polygon; twist and spiral with spiral_offset make helices and rope; cap is flat, round or none; hole makes a hollow pipe. Remembered, so edit_build can change any of it later (set_points flips one point's sharp or round). Use sample_curve to see the exact path first.

- `cap`: string (flat | round | none); default "flat"; The ends of an open tube: flat disc, rounded dome, or left open.
- `closed`: boolean; default false; Join the last point back to the first (a ring) instead of capping the ends.
- `hole`: number; default 0; range 0 to 1000000; Above 0 makes a hollow pipe with this wall thickness (world units); the ends show the wall.
- `interp`: string (catmull_rom | bspline | linear); default "catmull_rom"; How the path runs between points; sharp points split it into sections interpolated on their own.
- `name`: string; Name for the new object; a default when omitted.
- `points`: array of value; required; The curve as [x, y, z] or [x, y, z, radius] points, or objects {p: [x, y, z], radius, twist (degrees), sharp, round}. sharp makes the point a corner; sharp with round above 0 turns the corner into a circular fillet of that world radius. A point's radius overrides radius.
- `profile`: value; default "circle"; The cross-section: a preset, or a closed polygon of [x, y] points (or {p, sharp, round}) in units of the radius; points default to corners, sharp false makes one smooth.
- `radius`: number; default 0.1; range 0 to inf; Tube radius where a point gives none (and the start radius for radius_mode start_end).
- `radius_end`: number; range 0 to inf; start_end: the radius at the far end; radius when omitted.
- `radius_mode`: string (per_point | uniform | start_end); default "per_point"; per_point uses each point's radius; uniform uses radius everywhere; start_end tapers linearly by length from radius to radius_end.
- `segments`: integer; default 16; range 3 to 128; Sides around the tube (the circle profile).
- `sides`: integer; range 3 to 128; Same as segments; wins when both are given.
- `smooth`: integer; default 4; range 1 to 32; Rings per curve span (also the finish of fillet arcs).
- `spiral`: number; default 0; range -1000 to 1000; Turns the cross-section and its spiral_offset make around the path from start to end.
- `spiral_offset`: number; default 0; range -1000000 to 1000000; Distance of the cross-section's centre from the path; with spiral turns it makes a helix, rope strand or spring.
- `twist`: number; default 0; range -36000 to 36000; Total roll of the cross-section along the path, in degrees (adds to each point's twist).

## sample_curve

Evaluate a curve without changing the scene: control points (smooth, or sharp corners with optional round fillet radius) go in, a polyline comes out with positions, unit tangents, radii, twists (degrees), arc-length fractions t, the total length and the indices of crisp corners. interp is catmull_rom (centripetal, through the points), bspline or linear; closed loops the curve; per_span sets samples between points, or spacing resamples evenly by arc length. This is the one place curve corners and fillets are computed: draw the result as the preview, and curve_tube, array curve mode and quad_remesh guides follow the same curve.

- `closed`: boolean; default false; Loop the last point back to the first. The result does not repeat the first sample at the end.
- `interp`: string (catmull_rom | bspline | linear); default "catmull_rom"; catmull_rom passes through every smooth point (centripetal, no cusps); bspline approximates with a smoother curve; linear is a polyline. Sharp points split the curve into sections that are interpolated on their own.
- `per_span`: integer; default 8; range 1 to 64; Samples per span between control points (also sets how finely fillet arcs are cut).
- `points`: array of value; required; The curve's control points: [x, y, z], [x, y, z, radius], or objects {p, radius, twist, sharp, round}. A sharp point is a corner; sharp with round above 0 becomes a circular fillet of that world radius.
- `radius`: number; default 1; range 0 to inf; Radius for points that give none.
- `spacing`: number; range 0 to inf; When given, resample by arc length instead: samples this many world units apart (corners always kept).

Note: read-only.

## curve_ik

Drag one control point of a curve to a target and let the rest follow, without changing the scene: the points are a chain of fixed-length segments (the lengths between neighbours are kept), solved with FABRIK. pin_start keeps the first point fixed (default on), pin_end keeps the last fixed; with neither pinned the chain trails behind the dragged point like a rope. If the target is out of reach the chain stretches straight toward it as far as it can and reached is false. Points use the same formats as sample_curve and come back with new positions and everything else (radius, twist, sharp, round) unchanged, plus error (distance left to the target) and the segment lengths. A closed curve is solved as open. Feed the result to curve_tube, sample_curve or edit_build.

- `index`: integer; required; range 0 to inf; Which point to drag, counting from 0.
- `iterations`: integer; default 32; range 1 to 200; Most FABRIK passes to run.
- `pin_end`: boolean; default false; Keep the last point where it is.
- `pin_start`: boolean; default true; Keep the first point where it is.
- `points`: array of value; required; The chain's control points, in the same formats as sample_curve. They are treated as an open chain of fixed-length segments; a closed curve is solved as open, so give the points without repeating the first at the end.
- `target`: array of number; required; [x, y, z] to drag that point to.

Note: read-only.

## curve_from_border

Turn the border of a set of faces into curve control points, without changing the scene. The set is the faces in one face group (source group, with group giving the id) or the faces whose three vertices have a mean mask of 0.5 or more (source mask). A border edge has exactly one face inside the set, so open mesh edges of the set count too. Border edges are chained into closed loops and open chains, longest first; loop picks one (0 is the longest). The chosen border is cut into points control points (default 16, 3 to 256) evenly spaced by arc length, each optionally lifted along the surface normal by offset. Returns points as [{p: [x, y, z]}, ...], closed, loops (how many borders were found) and length (the arc length of the chosen border). Refuses with no_border when the set is empty or covers a whole closed mesh. Feed the points to sample_curve, curve_tube, curve_ik or edit_build, passing closed when the border is closed.

- `group`: integer; range 0 to inf; The face group id; required when source is group.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `loop`: integer; default 0; range 0 to inf; Which border to take, counting from 0 in order of length (0 is the longest).
- `offset`: number; default 0; Lift each point along the surface normal by this distance, in world units.
- `points`: integer; default 16; range 3 to 256; How many control points to place, evenly spaced by arc length.
- `source`: string (group | mask); default "group"; Which faces make the set: those in one face group, or those whose three vertices have a mean mask of 0.5 or more.

Note: read-only.

## curve_bridge

Loft a cross-section loop along a path into a new object (a curve bridge or snake curve) as one undo step. from is the start loop: the longest border of a face set, either one face group (source group, with group) or the masked faces (source mask). With to (same shape) the bridge ends on that second loop; the path is the straight line between the two loop centres, or the curve through points (same formats as sample_curve). Without to the end section is the start loop scaled about its centre by end_scale (default 0.3), and the path runs along the loop's average normal for length world units (default four times the loop's mean radius) unless points is given: a tapering snake out of a mask or group border. Both loops are cut into samples points (8 to 256, default 48), made to correspond (same winding, start index turned to the nearest fit), and swept along the path on rotation-minimising frames in sections rings (4 to 512, default 48), so the bridge meets each loop exactly at its ends. The result is an open triangle tube with both ends left open. offset lifts the loops along the surface normal. Returns the new object plus sections and samples. Refuses with no_border when a loop is missing and with bad_arguments when the border is open, since a bridge needs closed loops.

- `end_scale`: number; default 0.3; range 0.001 to 100; Without to: the end section is the start loop scaled about its centre by this factor.
- `from`: object; required; The start loop: the longest border of this face set.; fields group, source
- `id`: integer; range 1 to inf; The source object; the active object when omitted.
- `length`: number; range -inf to 1000000; Without to and points: how far to extrude along the normal, in world units. Four times the loop's mean radius when omitted.
- `name`: string; Name for the new object; a default when omitted.
- `offset`: number; default 0; Lift each loop along the surface normal by this distance, in world units.
- `points`: array of value; The path between the loops, in the same point formats as sample_curve. Without it the path is the straight line between the two loop centres, or without to a straight line along the start loop's average normal.
- `samples`: integer; default 48; range 8 to 256; Points around each loop.
- `sections`: integer; default 48; range 4 to 512; Rings along the path.
- `to`: object; The end loop: the longest border of this face set. Without it the end section is the start loop scaled by end_scale (a tapering extrusion).; fields group, source

## lathe

Spin an outline of [radius, y] points around the vertical axis into a closed solid and make it active: vases, bottles, cups, columns, turned legs, chess pieces. Outline points are corners by default; give {p: [radius, y], sharp, round} to round a corner with a fillet of that radius or sharp false to make a point a smooth knot.

- `interp`: string (catmull_rom | bspline | linear); default "catmull_rom"; How the outline runs through smooth points.
- `name`: string; Name for the new object; a default when omitted.
- `profile`: array of value; required; The outline as [radius, y] points from bottom to top, spun around the y axis; or objects {p: [radius, y], sharp, round}. Points are corners by default; sharp false makes one a smooth knot, and a sharp point with round above 0 gets a circular fillet of that radius. A radius of 0 closes to a point; open ends are capped flat.
- `segments`: integer; default 48; range 3 to 256; Steps around the axis.
- `smooth`: integer; default 6; range 1 to 32; Rows per outline span between smooth points and around fillets.

## select_object

Make an object the active one by id.

- `id`: integer; required; range 1 to inf; An object id from get_scene.

Note: safe to repeat.

## delete_object

Remove an object from the scene by id. Objects and groups under it in the hierarchy move up to its parent, or with children go too (Delete+). One undo step.

- `children`: boolean; default false; Also delete every object and group below it in the hierarchy (Delete+); otherwise they move up to its parent.
- `id`: integer; required; range 1 to inf; An object id from get_scene.

Note: removes or replaces (undoable); in the window: Delete.

## add_group

Make an empty group in the scene hierarchy, optionally gathering objects or groups under it (grouping a selection). A group has no mesh; moving it with transform_object moves everything under it. Saved in projects. One undo step.

- `children`: array of integer; Objects or groups to move under the new group (grouping a selection).
- `name`: string; The group's name; Group (numbered if taken) when omitted.
- `parent`: integer; range 1 to inf; An object or group to hang the new group under; where the first child was, or the top, when omitted.

## set_parent

Hang objects or groups under another object or group (moving or hiding the parent then carries them), or at the top with parent null. With before, also set their order among their new siblings (just before that sibling, or last with null), which is the order the scene tree lists them in; parent can be their current one to reorder only. A parent that is one of them or below one is refused. Saved in projects. One undo step.

- `before`: ['integer', 'null']; range 1 to inf; Order among their new siblings: put them, in the order given, just before this sibling (an object for objects, a group for groups, under the same parent); null or omitted puts them last. The scene tree lists a node's groups, then its objects, each in this order.
- `ids`: array of integer; required; Objects or groups to move in the hierarchy.
- `parent`: ['integer', 'null']; required; range 1 to inf; The object or group they hang under from now on (moving it moves them); null puts them at the top.

## delete_group

Remove a group. What was under it moves up to the group's parent, or with children is deleted too. One undo step.

- `children`: boolean; default false; Also delete every object and group below it; otherwise they move up to the group's parent.
- `id`: integer; required; range 1 to inf; A group id from get_scene.

Note: removes or replaces (undoable).

## sculpt_stroke

Run one brush stroke along a path of points on the surface of an object, as one undo step. Brushes: draw (build along the area normal), clay (build up to a plane), inflate (along each vertex normal), pinch, crease, flatten, smooth, grab (move the vertices around the first point by the offset to the last) and mask (paint the mask; masked vertices resist every other brush); also relax, planar, trim, snake_hook, noise, paint and smudge (drag the paint colour along the stroke); elastic (grab with a wide smooth Kelvinlet falloff), polish (hard-surface plane cut plus crease-keeping smoothing), layer (raise by at most height per vertex over the stroke), nudge (slide the surface along the stroke), stamp (one dab at the first point) and layer_reset (erase the active sculpt layer under the brush; the reply says no_active_layer when none is active). alpha shapes every dab with a gray stamp (a built-in or one from alpha_load), turned by alpha_angle; stroke dots keeps the stamp upright (alpha_up), roll turns it along the stroke, and a single point stamps it once. invert carves, deflates or erases. Points closer than radius times spacing are merged into dabs; space points about radius * 0.15 apart for an even stroke. Symmetry mirrors across the object's x, y or z planes through the origin and repeats radially around y.

- `accumulate`: boolean; default true; When false, a vertex's displacement over one stroke is capped at the largest move any single dab gave it, so a long back-and-forth stroke does not pile up. Not used by grab, elastic, snake_hook, nudge, smooth, relax, layer or layer_reset.
- `alpha`: string; A grayscale alpha shaping each dab (white pushes, black does not): none, square, noise, cracks, rings, star, stripes, dots, or a name loaded with alpha_load. A one-point stroke with an alpha is a stamp.
- `alpha_angle`: number; default 0; range -360 to 360; Turns the alpha, in degrees.
- `alpha_invert`: boolean; default false; Inverts the alpha (1 minus its value) before alpha_mid.
- `alpha_mid`: number; default 0; range 0 to 1; Mid value of the alpha: values above it raise and values below it carve (rescaled to -1..1), so a grey-is-zero alpha does both. Carving applies to draw, inflate, noise and stamp; the other brushes treat below-mid as 0. 0 is off.
- `alpha_rotation`: number; default 0; range -360 to 360; Degrees added on top of alpha_angle and, with the roll stroke, on top of the along-stroke direction.
- `alpha_stretch`: number; default 1; range 0.1 to 10; Y stretch: the alpha's v is divided by this, so above 1 the stamp grows longer along its up direction (below 1 shorter).
- `alpha_tile`: integer; default 1; range 1 to 16; The alpha repeats this many times across the dab in each direction.
- `alpha_up`: array of number; The world direction the alpha's top faces (project it onto the surface); +y when omitted. The window sends the view's up.
- `area_sample`: number; default 1; range 0.1 to 2; The radius, as a share of the brush radius, over which each dab takes its area normal and plane (draw, clay, flatten, planar, trim, polish and the other brushes that read them). A small share follows fine detail, a large one a broad average.
- `brush`: string (draw | clay | inflate | pinch | crease | flatten | smooth | grab | mask | paint | relax | planar | trim | snake_hook | noise | smudge | elastic | polish | layer | nudge | stamp | layer_reset | clay_strips | weight); default "draw"; paint colours the surface instead of moving it, using color, roughness and metalness. relax evens the triangles without shrinking the form (smooth also wears it down); planar flattens to the plane under the first dab of the stroke; trim cuts down only what stands above each dab's plane (invert fills hollows instead); snake_hook pulls the area under the first point along the path, so give points that leave the surface (add dyntopo to keep detail along the pull); noise roughens along the normal with value noise of noise_scale; elastic drags like grab but with a smooth Kelvinlet falloff that reaches about 3 radii (ignores falloff); polish cuts what sticks out of the plane under each dab and smooths without rounding creases sharper than 40 degrees (invert fills hollows only); layer builds a raised layer capped at height per vertex over the stroke (invert recesses it); nudge slides the surface along the stroke without changing its height; stamp places one draw dab at the first point and ignores the rest; layer_reset scales down the active sculpt layer under the brush (strength 1 erases it) and reports no_active_layer when there is none; clay_strips builds like clay but over a square footprint turned along the stroke, so it lays flat-edged strips (Blender's Clay Strips); weight moves nothing and paints the rig joint named by joint with weight_mode at strength where the stroke reaches (falloff, mask, filters and symmetry as a sculpt stroke; Mirror X paints the mirror joint on the other side), as one undo step when the stroke ends.
- `color`: ['string', 'array']; Paint brush: #rrggbb or [r, g, b] from 0 to 1.
- `connected_only`: boolean; default false; Only vertices joined by mesh edges to the vertex nearest the dab centre, without leaving the brush sphere, are affected, so a brush on one finger does not touch the next.
- `depth`: number; default 0; range 0 to 10000; World units; 0 is off. Vertices more than this far below the dab's area plane (along minus the area normal) are untouched, easing over the last 20%, so a brush does not reach through a thin part. The plane is taken from the vertices under the dab whose normals agree with the nearest one's (so the far side of a thin part does not tilt it).
- `dyntopo`: ['number', 'boolean']; Dynamic topology: split edges longer than this fraction of the radius (0.05 to 1; true means 0.25) under the brush as it moves, adding detail where you sculpt, and collapse edges under 0.4 of that length. Off when omitted. Not used by grab or mask, nor on objects with subdivision levels.
- `dyntopo_method`: string (subdivide | collapse | both); default "both"; With dyntopo: subdivide only splits long edges (detail is only ever added), collapse only merges short ones (the brush thins out over-dense areas), both does each.
- `dyntopo_mode`: string (speed | balanced | quality); default "balanced"; With dyntopo: speed refines once per dab and does not even out the new triangles (fastest, rougher); balanced refines twice and evens twice; quality four times each (smoothest, slowest).
- `dyntopo_protect_mask`: boolean; default false; With dyntopo: never split an edge with a masked end, so masked areas keep their triangles as well as their shape.
- `dyntopo_size`: number; range -inf to 10000; Constant detail: the target edge length in world units, whatever the radius. Turns dynamic topology on and overrides the dyntopo fraction.
- `emissive`: number; range 0 to 1; Paint brush: paint this glow in the paint colour.
- `falloff`: string (smooth | sphere | linear | sharp); default "smooth"
- `falloff_curve`: array of number; A drawn falloff instead of a named one: weights evenly spaced from the centre (first) to the rim (last), read linearly between. [1, 1, 1, 0] is a flat-topped brush with a hard edge; [0, 1, 0] a ring.
- `focal_shift`: number; default 0; range -100 to 100; Focal Shift over the falloff (or falloff_curve): below 0 full strength reaches further out (-100 a crisp tip with no falloff), above 0 the falloff starts sooner (100 narrows the tip toward a point).
- `front_facing`: boolean; default false; Only vertices whose normal faces the viewer are affected (dot of normal and minus view_dir above 0, easing in over 0 to 0.2), so a brush does not reach through to the back of a thin part. Uses view_dir; when that is absent in sculpt_stroke, the reverse of the surface normal at the stroke's first point (the nearest vertex's normal) stands in for the view (live strokes use each sample's ray direction).
- `height`: number; default 0; range 0 to 10000; Layer brush: the most each vertex may rise (or sink, inverted) over one stroke, in world units; a tenth of the radius when 0.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `invert`: boolean; default false; Carve instead of build, deflate, unpinch, erase mask.
- `jitter`: object; Random variation per dab, deterministic for a seed and usable with any stroke mode including spray. Position is not used by snake_hook and nudge; strength is not used by snake_hook.; fields position, radius, seed, strength
- `joint`: ['integer', 'string']; Weight brush: the rig joint painted, by index or name (get_rig lists them).
- `keep_sharp`: number; default 0; range 0 to 180; Degrees; 0 is off. Vertices on an edge whose dihedral angle exceeds this are held (weight 0), and their neighbours take half weight. The edges are found from the mesh as it was when the stroke began.
- `lazy`: number; default 0; range 0 to 0.95; Lazy rope: the brush trails the path on a rope of lazy times three radii and moves only when it pulls taut, which steadies a line but stops short of the path's end by the rope length.
- `metalness`: number; range 0 to 1; Paint brush: paint this metalness.
- `noise_scale`: number; default 0; range 0 to 10000; Noise brush: feature size in world units; a fifth of the radius when 0.
- `offset`: number; default 0; range -1 to 1; Lifts each dab's centre along its area normal by offset times the radius before vertices are gathered: positive touches only what stands out (peaks first), negative reaches into hollows. Not used by the drag brushes.
- `opacity`: number; range 0 to 1; Paint brush: paint this opacity (1 solid, 0 clear).
- `points`: array of array; required; The stroke path as [x, y, z] or [x, y, z, pressure] points on or near the surface, in object space. Grab moves the vertices around the first point by the offset to the last.
- `pressure_gamma`: number; default 1; range 0.2 to 5; Pen pressure curve: pressure is raised to this power (above 1 needs a firmer press, below 1 a lighter one). Per-point pressure is the fourth number of a point.
- `pressure_size`: boolean; default false; Pressure scales the radius (down to a tenth).
- `pressure_strength`: boolean; default true; Pressure scales strength.
- `protect_group`: boolean; default false; Only faces in the face group under the stroke's first hit are affected (each symmetry copy uses the group under its own first dab): a vertex is affected when any of its faces is in the group, and vertices on its border get half weight. Does nothing on a mesh without face groups.
- `protect_groups`: array of integer; Face group ids that are protected: vertices whose faces all lie in these groups are untouched.
- `radius`: number; default 0.2; range -inf to 10000; World units; compare with the object's bounds from get_scene.
- `roughness`: number; range 0 to 1; Paint brush: paint this roughness (only the channels given are painted).
- `snap_radius`: number; default 0; range 0 to 10000; When above 0, each dab's radius (after pressure and jitter) is rounded to the nearest multiple of this in world units, at least one step.
- `spacing`: number; default 0.15; range 0.02 to 2; Distance between dabs as a fraction of the radius.
- `spacing_compensation`: boolean; default false; Multiplies each dab's strength by spacing over 0.15 (at most 4), so the total effect along a path stays about the same whatever the spacing. Not used by grab, elastic, snake_hook or nudge.
- `spray`: number; default 0.6; range 0.05 to 2; Spray stroke: how far dabs scatter from the path, in radii.
- `strength`: number; default 0.5; range 0 to 1
- `stroke`: string (dots | roll | spray); default "dots"; dots keeps the alpha's orientation; roll turns it along the stroke's direction (chains, stitches, scales along a line); spray scatters each dab up to spray radii off the path, turned at random and at a random share of the strength (pores, gravel, speckle). Spray is seeded, so the same stroke repeats exactly.
- `symmetry`: object; fields local, radial, x, y, z
- `target`: string (vertex | texture); default "vertex"; Paint brush only: vertex paints the mesh's vertex paint; texture paints the object's texture per texel in UV space (texture_create first), so a stroke can be finer than the mesh. Refused with bad_arguments for any other brush. Invert erases toward the default paint in the chosen channels.
- `view_dir`: array of number; The direction the viewer looks along, [x, y, z], for front_facing; mirrored with each symmetry copy. Absent in sculpt_stroke, the first point's normal approximates it.
- `weight_mode`: string (add | subtract | replace | smooth | scale | sharpen); default "add"; Weight brush: add or subtract strength, replace toward strength, smooth or sharpen at strength, or scale by strength; invert swaps add and subtract.

## brush_reach

Preview one dab without changing anything: cast a ray (origin and direction in world space) at an object and report where the dab would land, the centre of every symmetry copy, and each vertex the dab would move with its weight from 0 to 1 (the falloff times what the mask, hidden faces and the stroke filters front_facing, connected_only, protect_group, keep_sharp and depth let through; the alpha and the strength are left out). Takes the same brush settings as sculpt_stroke. The window draws its Brush reach preview from it.

- `accumulate`: boolean; default true; When false, a vertex's displacement over one stroke is capped at the largest move any single dab gave it, so a long back-and-forth stroke does not pile up. Not used by grab, elastic, snake_hook, nudge, smooth, relax, layer or layer_reset.
- `alpha`: string; A grayscale alpha shaping each dab (white pushes, black does not): none, square, noise, cracks, rings, star, stripes, dots, or a name loaded with alpha_load. A one-point stroke with an alpha is a stamp.
- `alpha_angle`: number; default 0; range -360 to 360; Turns the alpha, in degrees.
- `alpha_invert`: boolean; default false; Inverts the alpha (1 minus its value) before alpha_mid.
- `alpha_mid`: number; default 0; range 0 to 1; Mid value of the alpha: values above it raise and values below it carve (rescaled to -1..1), so a grey-is-zero alpha does both. Carving applies to draw, inflate, noise and stamp; the other brushes treat below-mid as 0. 0 is off.
- `alpha_rotation`: number; default 0; range -360 to 360; Degrees added on top of alpha_angle and, with the roll stroke, on top of the along-stroke direction.
- `alpha_stretch`: number; default 1; range 0.1 to 10; Y stretch: the alpha's v is divided by this, so above 1 the stamp grows longer along its up direction (below 1 shorter).
- `alpha_tile`: integer; default 1; range 1 to 16; The alpha repeats this many times across the dab in each direction.
- `alpha_up`: array of number; The world direction the alpha's top faces (project it onto the surface); +y when omitted. The window sends the view's up.
- `area_sample`: number; default 1; range 0.1 to 2; The radius, as a share of the brush radius, over which each dab takes its area normal and plane (draw, clay, flatten, planar, trim, polish and the other brushes that read them). A small share follows fine detail, a large one a broad average.
- `brush`: string (draw | clay | inflate | pinch | crease | flatten | smooth | grab | mask | paint | relax | planar | trim | snake_hook | noise | smudge | elastic | polish | layer | nudge | stamp | layer_reset | clay_strips | weight); default "draw"; paint colours the surface instead of moving it, using color, roughness and metalness. relax evens the triangles without shrinking the form (smooth also wears it down); planar flattens to the plane under the first dab of the stroke; trim cuts down only what stands above each dab's plane (invert fills hollows instead); snake_hook pulls the area under the first point along the path, so give points that leave the surface (add dyntopo to keep detail along the pull); noise roughens along the normal with value noise of noise_scale; elastic drags like grab but with a smooth Kelvinlet falloff that reaches about 3 radii (ignores falloff); polish cuts what sticks out of the plane under each dab and smooths without rounding creases sharper than 40 degrees (invert fills hollows only); layer builds a raised layer capped at height per vertex over the stroke (invert recesses it); nudge slides the surface along the stroke without changing its height; stamp places one draw dab at the first point and ignores the rest; layer_reset scales down the active sculpt layer under the brush (strength 1 erases it) and reports no_active_layer when there is none; clay_strips builds like clay but over a square footprint turned along the stroke, so it lays flat-edged strips (Blender's Clay Strips); weight moves nothing and paints the rig joint named by joint with weight_mode at strength where the stroke reaches (falloff, mask, filters and symmetry as a sculpt stroke; Mirror X paints the mirror joint on the other side), as one undo step when the stroke ends.
- `color`: ['string', 'array']; Paint brush: #rrggbb or [r, g, b] from 0 to 1.
- `connected_only`: boolean; default false; Only vertices joined by mesh edges to the vertex nearest the dab centre, without leaving the brush sphere, are affected, so a brush on one finger does not touch the next.
- `depth`: number; default 0; range 0 to 10000; World units; 0 is off. Vertices more than this far below the dab's area plane (along minus the area normal) are untouched, easing over the last 20%, so a brush does not reach through a thin part. The plane is taken from the vertices under the dab whose normals agree with the nearest one's (so the far side of a thin part does not tilt it).
- `direction`: array of number; required; The ray, in world space, that finds the dab's centre on the object.
- `dyntopo`: ['number', 'boolean']; Dynamic topology: split edges longer than this fraction of the radius (0.05 to 1; true means 0.25) under the brush as it moves, adding detail where you sculpt, and collapse edges under 0.4 of that length. Off when omitted. Not used by grab or mask, nor on objects with subdivision levels.
- `dyntopo_method`: string (subdivide | collapse | both); default "both"; With dyntopo: subdivide only splits long edges (detail is only ever added), collapse only merges short ones (the brush thins out over-dense areas), both does each.
- `dyntopo_mode`: string (speed | balanced | quality); default "balanced"; With dyntopo: speed refines once per dab and does not even out the new triangles (fastest, rougher); balanced refines twice and evens twice; quality four times each (smoothest, slowest).
- `dyntopo_protect_mask`: boolean; default false; With dyntopo: never split an edge with a masked end, so masked areas keep their triangles as well as their shape.
- `dyntopo_size`: number; range -inf to 10000; Constant detail: the target edge length in world units, whatever the radius. Turns dynamic topology on and overrides the dyntopo fraction.
- `emissive`: number; range 0 to 1; Paint brush: paint this glow in the paint colour.
- `falloff`: string (smooth | sphere | linear | sharp); default "smooth"
- `falloff_curve`: array of number; A drawn falloff instead of a named one: weights evenly spaced from the centre (first) to the rim (last), read linearly between. [1, 1, 1, 0] is a flat-topped brush with a hard edge; [0, 1, 0] a ring.
- `focal_shift`: number; default 0; range -100 to 100; Focal Shift over the falloff (or falloff_curve): below 0 full strength reaches further out (-100 a crisp tip with no falloff), above 0 the falloff starts sooner (100 narrows the tip toward a point).
- `front_facing`: boolean; default false; Only vertices whose normal faces the viewer are affected (dot of normal and minus view_dir above 0, easing in over 0 to 0.2), so a brush does not reach through to the back of a thin part. Uses view_dir; when that is absent in sculpt_stroke, the reverse of the surface normal at the stroke's first point (the nearest vertex's normal) stands in for the view (live strokes use each sample's ray direction).
- `height`: number; default 0; range 0 to 10000; Layer brush: the most each vertex may rise (or sink, inverted) over one stroke, in world units; a tenth of the radius when 0.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `invert`: boolean; default false; Carve instead of build, deflate, unpinch, erase mask.
- `jitter`: object; Random variation per dab, deterministic for a seed and usable with any stroke mode including spray. Position is not used by snake_hook and nudge; strength is not used by snake_hook.; fields position, radius, seed, strength
- `joint`: ['integer', 'string']; Weight brush: the rig joint painted, by index or name (get_rig lists them).
- `keep_sharp`: number; default 0; range 0 to 180; Degrees; 0 is off. Vertices on an edge whose dihedral angle exceeds this are held (weight 0), and their neighbours take half weight. The edges are found from the mesh as it was when the stroke began.
- `lazy`: number; default 0; range 0 to 0.95; Lazy rope: the brush trails the path on a rope of lazy times three radii and moves only when it pulls taut, which steadies a line but stops short of the path's end by the rope length.
- `metalness`: number; range 0 to 1; Paint brush: paint this metalness.
- `noise_scale`: number; default 0; range 0 to 10000; Noise brush: feature size in world units; a fifth of the radius when 0.
- `offset`: number; default 0; range -1 to 1; Lifts each dab's centre along its area normal by offset times the radius before vertices are gathered: positive touches only what stands out (peaks first), negative reaches into hollows. Not used by the drag brushes.
- `opacity`: number; range 0 to 1; Paint brush: paint this opacity (1 solid, 0 clear).
- `origin`: array of number; required; The ray, in world space, that finds the dab's centre on the object.
- `pressure_gamma`: number; default 1; range 0.2 to 5; Pen pressure curve: pressure is raised to this power (above 1 needs a firmer press, below 1 a lighter one). Per-point pressure is the fourth number of a point.
- `pressure_size`: boolean; default false; Pressure scales the radius (down to a tenth).
- `pressure_strength`: boolean; default true; Pressure scales strength.
- `protect_group`: boolean; default false; Only faces in the face group under the stroke's first hit are affected (each symmetry copy uses the group under its own first dab): a vertex is affected when any of its faces is in the group, and vertices on its border get half weight. Does nothing on a mesh without face groups.
- `protect_groups`: array of integer; Face group ids that are protected: vertices whose faces all lie in these groups are untouched.
- `radius`: number; default 0.2; range -inf to 10000; World units; compare with the object's bounds from get_scene.
- `roughness`: number; range 0 to 1; Paint brush: paint this roughness (only the channels given are painted).
- `snap_radius`: number; default 0; range 0 to 10000; When above 0, each dab's radius (after pressure and jitter) is rounded to the nearest multiple of this in world units, at least one step.
- `spacing`: number; default 0.15; range 0.02 to 2; Distance between dabs as a fraction of the radius.
- `spacing_compensation`: boolean; default false; Multiplies each dab's strength by spacing over 0.15 (at most 4), so the total effect along a path stays about the same whatever the spacing. Not used by grab, elastic, snake_hook or nudge.
- `spray`: number; default 0.6; range 0.05 to 2; Spray stroke: how far dabs scatter from the path, in radii.
- `strength`: number; default 0.5; range 0 to 1
- `stroke`: string (dots | roll | spray); default "dots"; dots keeps the alpha's orientation; roll turns it along the stroke's direction (chains, stitches, scales along a line); spray scatters each dab up to spray radii off the path, turned at random and at a random share of the strength (pores, gravel, speckle). Spray is seeded, so the same stroke repeats exactly.
- `symmetry`: object; fields local, radial, x, y, z
- `target`: string (vertex | texture); default "vertex"; Paint brush only: vertex paints the mesh's vertex paint; texture paints the object's texture per texel in UV space (texture_create first), so a stroke can be finer than the mesh. Refused with bad_arguments for any other brush. Invert erases toward the default paint in the chosen channels.
- `view_dir`: array of number; The direction the viewer looks along, [x, y, z], for front_facing; mirrored with each symmetry copy. Absent in sculpt_stroke, the first point's normal approximates it.
- `weight_mode`: string (add | subtract | replace | smooth | scale | sharpen); default "add"; Weight brush: add or subtract strength, replace toward strength, smooth or sharpen at strength, or scale by strength; invert swaps add and subtract.

Note: read-only.

## alpha_load

Load a gray PNG as a named brush alpha: white stamps fully and black not at all. Give its name as alpha to sculpt_stroke (or pick it in the window's Brush section) to shape every dab with it, beside the built-in alphas square, noise, cracks, rings, star, stripes and dots. Alphas last for the engine session.

- `name`: string; required; The name brushes use for it in their alpha setting; loading the same name again replaces it.
- `path`: string; A PNG file on the engine's machine, instead of png_base64.
- `png_base64`: string; The alpha as a base64 PNG; white stamps fully, black not at all (colour is averaged to gray).
- `size`: integer; range 16 to 1024; The square resolution the alpha is resampled to (256 by default).

## vdm_stamp

Stamp a vector displacement map onto the surface at a point and normal (from pick), as one undo step. Unlike an alpha, a vector map moves the surface sideways and back over itself, so one stamp makes a curled horn, a hook or a mushroom with an overhanging cap. Built in: horn, hook, mushroom; vdm_capture makes more from a sculpted plane. radius is half the stamp's width, angle turns it about the normal, strength scales it (negative presses it in), and masked vertices are held. The surface needs enough vertices under the stamp for the shape to show: divide or remesh first if it is coarse.

- `angle`: number; default 0; range -360 to 360; Turns the stamp about the normal, in degrees (which way a horn leans).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `normal`: array of number; required; The surface normal there (pick gives it); the stamp rises along it.
- `point`: array of number; required; The stamp's centre on the surface (pick gives one).
- `radius`: number; range -inf to 1000; Half the stamp's width in world units; a tenth of the object's largest side when omitted.
- `strength`: number; default 1; range -3 to 3; Scales every offset; negative presses the shape in.
- `vdm`: string; required; A built-in map (horn, hook, mushroom) or one made with vdm_capture.

## vdm_capture

Capture the sculpting on a plane as a named vector displacement map for vdm_stamp. Make the plane with add_primitive (kind plane, detail 64 or more), sculpt a shape in its middle with the edges left flat (strokes without dynamic topology, so its vertices stay a grid), then capture; the plane's up is the map's out and its x the map's across. Maps last for the engine session.

- `id`: integer; range 1 to inf; A plane made with add_primitive (kind plane) and then sculpted; the active object when omitted.
- `name`: string; required; The name vdm_stamp uses for it; capturing the same name again replaces it.

## paint_fill

Paint a whole object with a colour, roughness or metalness (only the channels given); masked areas are protected in proportion to the mask. For painting by hand use sculpt_stroke with brush paint. Paint follows subdivision levels, dyntopo, remesh, booleans and export (PLY, OBJ, GLB).

- `color`: ['string', 'array']; #rrggbb or [r, g, b] from 0 to 1.
- `emissive`: number; range 0 to 1; How much the surface glows in its own colour, unlit (lamps, lava, eyes).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `metalness`: number; range 0 to 1
- `opacity`: number; range 0 to 1; 1 is solid; lower lets what is behind show through (drawn dithered in the window, as alpha in GLB and baked colour maps).
- `roughness`: number; range 0 to 1
- `target`: string (vertex | texture); default "vertex"; texture fills every texel of the object's texture (texture_create first) instead of the vertex paint; masked and hidden areas are protected as for vertices.

## texture_create

Give an object a texture: paint kept per texel in UV space (colour, roughness, metalness, opacity, emissive) instead of per vertex, so a stroke can be finer than the mesh. Needs UVs (uv_unwrap first; refuses with no_uvs). size is texels per side, 256 to 4096 (default 1024). from vertex (default) bakes the current vertex paint into the texels by rasterising each UV triangle with its corner paint interpolated, with a few texels of padding past the seams; from blank starts from the default grey. Replaces any texture the object has. Paint it with sculpt_stroke brush paint and target texture, or paint_fill with target texture; read it with get_texture and pick_paint. GLB and glTF export and bake_maps then take colour, roughness-metal and glow from the texture, and projects save it. Changing the UVs (unwrap with a different result, uv_transform, uv_pack, relax, topology changes) drops it. One undo step.

- `from`: string (vertex | blank); default "vertex"; vertex bakes the current vertex paint into the texels (each UV triangle rasterised with its corner paint interpolated, with a few texels of padding past the seams); blank starts from the default grey. The UVs must lie in the unit square: uv_pack first when they are in several tiles, as Blender Studio's bodies have them.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `size`: integer; default 1024; range 256 to 4096; Texels per side (square).

## texture_clear

Remove an object's texture; its vertex paint is untouched. Refuses with no_texture when it has none. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## get_texture

The object's texture as a PNG (png_base64): channel color (RGB with opacity as alpha), roughness_metal (roughness in green, metalness in blue) or emissive (glow colour). Give size to reduce it by averaging for a preview. The reply has size, texture_size and revision, which rises on every change, so a viewer fetches again only when it moves. Refuses with no_texture when the object has none. Read-only.

- `channel`: string (color | roughness_metal | emissive); default "color"; color is RGB with opacity as alpha; roughness_metal has roughness in green and metalness in blue; emissive is the glow colour (paint colour times emissive).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `size`: integer; range 1 to 4096; Reduce the picture to this many texels a side by averaging (never above the texture's own size); for previews.

Note: read-only.

## pick_paint

The eyedropper: the paint at a surface point. Give point [x, y, z] (the nearest surface point is used) or ray {origin, dir} (the first hit; hit false on a miss), in object space. Returns color (#rrggbb), rgb, roughness, metalness, opacity and emissive, and source: texture when the object has a texture (sampled at the hit's UV) or vertex (interpolated from the hit triangle's vertex paint by barycentric weights). Read-only.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `point`: array of number; A point [x, y, z] in object space on or near the surface; the nearest surface point is used.
- `ray`: object; A ray in object space instead of point; the first surface it hits is used (hit false when it misses).; fields dir, origin

Note: read-only.

## spotlight_add

Spotlight: load an image (png_base64 or path) onto the Spotlight, an image dial held over the view for projection painting and sculpting from an image. Place it with center ([x, y] fractions of the view, y down), size (its height as a fraction of the view's height), angle (degrees clockwise), opacity, tile and flip; it becomes the active image. Holds up to 16 images. View state: not in the undo history and not saved in projects. Then spotlight_apply paints or sculpts through it.

- `angle`: number; range -360 to 360; Turn in degrees, clockwise on screen.
- `center`: array of number; The image's centre over the view as [x, y] fractions of the view's width and height, y down; [0.5, 0.5] is the middle.
- `flip`: boolean; Mirror the image left to right.
- `name`: string; A name to list it by; Image N when omitted.
- `opacity`: number; range 0 to 1; How strongly the image paints or sculpts (its own alpha multiplies this); the window also draws it at this opacity.
- `path`: string; A PNG file on the engine's machine, instead of png_base64.
- `png_base64`: string; The image as a base64 PNG.
- `size`: number; range 0.01 to 20; The image's height as a fraction of the view's height (its width follows its aspect).
- `tile`: boolean; Repeat the image across the whole view instead of one copy.

## spotlight_set

Spotlight: turn the dial for one image (the active one when image is omitted): move it (center), size it, turn it (angle), fade it (opacity), tile or flip it, or make it the active image (activate). Only the fields given change.

- `activate`: boolean; Make this image the active one (the one spotlight_apply uses by default).
- `angle`: number; range -360 to 360; Turn in degrees, clockwise on screen.
- `center`: array of number; The image's centre over the view as [x, y] fractions of the view's width and height, y down; [0.5, 0.5] is the middle.
- `flip`: boolean; Mirror the image left to right.
- `image`: integer; range 1 to inf; Spotlight image id; the active image when omitted.
- `opacity`: number; range 0 to 1; How strongly the image paints or sculpts (its own alpha multiplies this); the window also draws it at this opacity.
- `size`: number; range 0.01 to 20; The image's height as a fraction of the view's height (its width follows its aspect).
- `tile`: boolean; Repeat the image across the whole view instead of one copy.

## spotlight_list

Spotlight: every image held with its id, name, pixel size, placement and which is active, and a revision that rises on every Spotlight change. Read-only.

- no parameters

Note: read-only.

## spotlight_image

Spotlight: one image's own pixels as a PNG (png_base64) with its placement, so a window can draw an image an agent loaded. Read-only.

- `image`: integer; range 1 to inf; Spotlight image id; the active image when omitted.

Note: read-only.

## spotlight_remove

Spotlight: clear one image (the active one when image is omitted) or every image (all true) from the Spotlight; the last remaining image becomes active. The surface keeps whatever was painted or sculpted through them.

- `all`: boolean; default false; Clear every image from the Spotlight.
- `image`: integer; range 1 to inf; Spotlight image id; the active image when omitted.

## spotlight_apply

Spotlight: paint or sculpt through a Spotlight image as seen from a camera (view_proj, a column-major view-projection matrix, with the view's width and height in pixels). Only surfaces that face the camera and are not hidden behind others take it, fading at grazing angles; masked and hidden areas are protected. mode paint lays the image's colour into vertex paint (the active paint layer when there is one) or, with target texture, into the object's texture per texel so the image is not limited by the mesh's resolution; mode sculpt raises the surface along its normals by the image's brightness (depth at full white as a fraction of the object's size, negative carves; mid is the brightness that stays put), recorded into the active sculpt layer when there is one. brush {center, radius} in view pixels limits it to one soft dab, as the window's Spotlight brush does while dragging; without it the whole image applies. strength and the image's opacity and alpha set the weight. One undo step.

- `brush`: object; Only under this circle of the view, as a brush dab through the image; the whole image when omitted.; fields center, radius
- `depth`: number; default 0.02; range -1 to 1; sculpt: the raise at full white as a fraction of the object's size; negative carves.
- `height`: number; required; range 1 to 16384; The view's height in pixels.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `image`: integer; range 1 to inf; Spotlight image id; the active image when omitted.
- `mid`: number; default 0; range 0 to 1; sculpt: the brightness that stays put; darker carves and brighter raises (0: black stays, everything else raises).
- `mode`: string (paint | sculpt); default "paint"; paint: the image's colour onto the surface; sculpt: the surface raised along its normals by the image's brightness.
- `strength`: number; default 1; range 0 to 1; Multiplies the image's opacity and alpha.
- `target`: string (vertex | texture); default "vertex"; paint: texture paints the object's texture per texel (texture_create first) instead of vertex paint.
- `view_proj`: array of number; required; The camera the image is seen through, as a column-major view-projection matrix (the window sends its own).
- `width`: number; required; range 1 to 16384; The view's width in pixels.

## paint_project

Paint an image onto the surface: from a view like a slide projector (only onto surfaces that face it and are not hidden behind others, fading at grazing angles), or tiled triplanar over the whole object. Goes into the active paint layer when there is one; masked areas are protected; the image's alpha and opacity set how strongly it replaces the paint. Vertex paint, so detail is limited by the mesh's resolution: subdivide first for fine images. One undo step.

- `height`: number; default 640; range 1 to 8192
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (view | triplanar); default "view"; view: projected from a camera like a slide projector, onto the surfaces facing it and not hidden behind others; triplanar: tiled over the whole surface from the three axis planes (fabric, stone, skin texture).
- `opacity`: number; default 1; range 0 to 1; How strongly the image replaces the paint (its own alpha multiplies this).
- `path`: string; A PNG file on the engine's machine, instead of png_base64.
- `pitch`: number
- `png_base64`: string; The image as a base64 PNG.
- `scale`: number; range -inf to 10000; triplanar: the image's size in world units; a quarter of the object's size when omitted.
- `view`: string (front | back | right | left | top | bottom | three_quarter); default "front"; view mode: the named camera, framed as get_view frames it, so the image lands where it would sit over a get_view picture of the same view and aspect.
- `view_proj`: array of number; view mode: a column-major view-projection matrix instead of a named view (the window sends its camera's); the image covers the whole view.
- `width`: number; default 640; range 1 to 8192
- `yaw`: number

## paint_layer_add

Add a paint layer above the active one and paint into it from now on: the paint brush, paint_fill and smudge go to the active paint layer (invert erases it), paint_clear empties it. Each layer has a blend (normal, multiply, screen, overlay, add, darken, lighten, color_dodge, color_burn, linear_burn, linear_light, vivid_light, pin_light, hard_light, soft_light, difference, exclusion, subtract, divide, hue, saturation, color, luminosity; the last four act on colour only) and an opacity, and optionally channel_blend (a blend per channel: color, roughness, metalness, opacity, emissive), and is composited over the base and the layers below, so a pattern, dirt or tint can be changed or removed later without touching the rest. The first layer turns the existing paint into the base. While an object has paint layers, topology changes, dyntopo and level changes refuse with has_paint_layers; paint_layer_flatten first.

- `blend`: string (normal | multiply | screen | overlay | add | darken | lighten | color_dodge | color_burn | linear_burn | linear_light | vivid_light | pin_light | hard_light | soft_light | difference | exclusion | subtract | divide | hue | saturation | color | luminosity); default "normal"; How the layer mixes with what lies below. hue, saturation, color and luminosity work on the colour only; on roughness, metalness, opacity and emissive they act as normal.
- `channel_blend`: ['object', 'null']; Blend per paint channel (color, roughness, metalness, opacity, emissive), replacing the layer's earlier overrides. A named channel uses its mode; color falls back to blend and the rest to normal. null or {} clears the overrides.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string
- `opacity`: number; default 1; range 0 to 1

## paint_layer_set

Change a paint layer: name, blend (any of the 23 modes, see the schema), channel_blend (a blend per paint channel color, roughness, metalness, opacity or emissive; null or {} clears), opacity, visibility, or move it up or down the stack. get_scene lists each object's paint_layers (bottom first) and active_paint_layer (null is the base).

- `blend`: string (normal | multiply | screen | overlay | add | darken | lighten | color_dodge | color_burn | linear_burn | linear_light | vivid_light | pin_light | hard_light | soft_light | difference | exclusion | subtract | divide | hue | saturation | color | luminosity); How the layer mixes with what lies below (colour; the other channels mix normally unless channel_blend names them). hue, saturation, color and luminosity work on the colour only.
- `channel_blend`: ['object', 'null']; Blend per paint channel (color, roughness, metalness, opacity, emissive), replacing the layer's earlier overrides. A named channel uses its mode; color falls back to blend and the rest to normal. null or {} clears the overrides.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: integer; range 0 to inf; Layer number from the bottom (0); the active layer when omitted.
- `move`: string (up | down); Move the layer one place up or down the stack.
- `name`: string
- `opacity`: number; range 0 to 1
- `visible`: boolean

## paint_layer_select

Choose which paint layer brushes and fills paint into; index null paints the base under every layer. Not an undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: ['integer', 'null']; range 0 to inf; Layer number from the bottom (0); for paint_layer_select, null paints the base.

## paint_layer_delete

Remove a paint layer and what was painted in it.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: ['integer', 'null']; range 0 to inf; Layer number from the bottom (0); for paint_layer_select, null paints the base.

Note: removes or replaces (undoable).

## paint_layer_merge

Bake a paint layer, with its blend and opacity, into the layer below it (or the base), keeping how it looks.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: ['integer', 'null']; range 0 to inf; Layer number from the bottom (0); for paint_layer_select, null paints the base.

## paint_layer_flatten

Bake every visible paint layer into plain paint and remove the stack (hidden layers are dropped).

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## paint_clear

Reset an object's paint to the default clay colour, roughness 0.5 and metalness 0. The stylized female keeps the colour of her base layer.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## uv_unwrap

Give an object UV coordinates: faces are grouped into charts by the direction they face, each chart is laid flat (by default with least-squares conformal maps, which keep angles; method project is a straight box projection) and the charts are packed into the unit square keeping their relative sizes. seams groups cuts along face groups and seams charts grows disc-shaped charts automatically (chart_angle, default 45 degrees; tiny charts are merged). Reports stretch, the area-weighted mean and worst angle distortion (1 is none). Needed before bake_maps; topology changes (remesh, dyntopo, subdivide, booleans) clear the UVs. One undo step.

- `chart_angle`: number; default 45; range 5 to 89; With seams charts: a face joins a chart while its normal is within this many degrees of the chart's average normal. Smaller gives more, flatter charts.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `method`: string (conformal | project); default "conformal"; conformal flattens each chart by least-squares conformal maps (angles kept, little stretch); project is the straight box projection (fastest, stretches faces at an angle).
- `seams`: string (direction | groups | charts); default "direction"; Where charts are cut: direction groups faces by the way they face; groups cuts along face group borders, so groups painted with the Group brush or made by group_auto place the seams (a group that is a closed shell is split further by direction); charts grows disc-shaped charts over the faces automatically (see chart_angle), merges tiny ones and cuts along their borders without touching the face groups.

## cloth_drape

Simulate an object as cloth falling under gravity onto the other objects (or chosen colliders, and an optional floor) until it settles: edges keep their length, the cloth cannot pass through what it lands on, and masked vertices stay pinned (hang a curtain by masking its top edge). Typical: add_primitive plane with detail 64 above a model, then cloth_drape. One undo step.

- `colliders`: array of integer; Objects the cloth lands on and cannot pass through; every other visible object when omitted.
- `floor`: number; A floor height the cloth rests on; none when omitted.
- `gravity`: array of number; Direction and strength of the pull in world units per second squared; [0, -9.8, 0] when omitted.
- `id`: integer; range 1 to inf; The cloth: usually a plane (add_primitive kind plane, detail 48 to 96) placed above what it should fall on; the active object when omitted.
- `steps`: integer; default 180; range 1 to 2000; Simulation steps of 1/60 s; more lets it fall further and settle.
- `stiffness`: number; default 0.9; range 0.05 to 1; How firmly edges keep their length (1 is stiff cotton, lower is stretchy).
- `thickness`: number; range -inf to 100; How far the cloth stays off colliders; 1 percent of the cloth's size when omitted.

## pose

Pose a part (Pose Part): mask what must stay (the body), and the unmasked part (an arm) turns about a joint pivot by an angle around an axis; partly masked vertices turn partly, and falloff spreads the bend smoothly near the joint. One undo step.

- `angle`: number; required; range -360 to 360; Degrees to turn, counter-clockwise about the axis.
- `axis`: array of number; The hinge direction; [0, 0, 1] when omitted.
- `falloff`: number; default 0; range 0 to 100; Spread the bend over this distance from the pivot (world units), so the joint bends smoothly instead of hinging.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `pivot`: array of number; required; The joint to turn about (a shoulder, an elbow, a neck), in world space.

## grow_fibers

Grow hair, fur or grass as fibers from an object's masked area (or all of it): a new object of thin tapered tubes placed at random over the surface, leaving along the normal and drooping toward gravity, with optional clumping into locks and a colour. One undo step.

- `clump`: number; default 0; range 0 to 1; How much tips gather toward their neighbours' tips (locks of hair).
- `color`: ['string', 'array']; Paint the fibers this colour (#rrggbb or [r, g, b]).
- `count`: integer; default 1500; range 1 to 50000
- `droop`: number; default 0.4; range 0 to 1; How much fibers bend toward gravity (0 stands straight out, 1 hangs).
- `id`: integer; range 1 to inf; The object to grow from; the active object when omitted. Fibers grow from its masked area, or everywhere without a mask.
- `length`: number; range -inf to 1000; Fiber length; 15 percent of the object's size when omitted.
- `radius`: number; range -inf to 100; Root radius (fibers taper to a third at the tip); a fortieth of the length when omitted.
- `seed`: integer; default 1; range 0 to inf
- `segments`: integer; default 5; range 2 to 16; Points along each fiber.

## retopo_face

Manual retopology: add one quad (four corners) or triangle (three) to a retopology object, the corners snapped onto the sculpt's surface and joined to existing corners within the weld distance, facing out. Build a clean quad mesh over a sculpt face by face (eye loops, mouth loops, joints), then multires_divide it and project_detail from the sculpt. The first call makes the object; pass its id as into after that.

- `into`: integer; range 1 to inf; The retopology object to add to (from an earlier call's id); a new one when omitted.
- `points`: array of array; required; Three or four corners of the new face, in order around it, near the target's surface.
- `target`: integer; required; range 1 to inf; The sculpt to retopologize; the points snap onto its surface.
- `weld`: number; range -inf to 100; Corners within this distance of an existing vertex reuse it, so faces join; 1.5 percent of the target's size when omitted.

## retopo_patch

Retopology patch library: lay a ready-made quad patch onto the sculpt in one step instead of face by face. grid (columns by rows), strip (one row), eye_loop (rings of quads around an almond opening), mouth_loop (rings around a wider, flatter opening) and disc (rings closed by a fan of quads; 10 points around make a five-edge pole); or a whole-object template that wraps the entire sculpt: sphere (a closed quad sphere), head (with eye and mouth loops on the side facing front) and skeleton (for a skeleton_mesh figure, animal or hand: loops ringing every limb). The patch is centred at center, half as wide as size (6 percent of the target's bounding diagonal by default), its top toward up (world up by default; the window sends the screen's up) and turned by angle; each point drops onto the surface along the normal and welds to retopology vertices already within weld, so patches and retopo_face quads join into one object, and every quad faces out. The first call makes the object; pass its id as into after that. One undo step.

- `angle`: number; default 0; range -360 to 360; A further turn about the surface normal, in degrees.
- `center`: array of number; A point on or near the target's surface where the patch's middle goes. Not used by head and sphere.
- `columns`: integer; range 1 to 64; grid and strip: quads across (default 4). Loops and disc: points around (even, default 12). head and sphere: quads along each cube edge (2 to 32, default 8; head default 10, rounded to twice an odd number from 6, so the mouth sits on the middle column).
- `faces`: integer; default 2000; range 100 to 100000; skeleton: about how many quads.
- `front`: array of number; head and sphere: the direction the template's front faces (toward the viewer; the window sends the direction to the camera); +z when omitted.
- `into`: integer; range 1 to inf; The retopology object to add to (from retopo_face or an earlier patch); a new one when omitted.
- `patch`: string (grid | strip | eye_loop | mouth_loop | disc | head | sphere | skeleton); required; grid: columns by rows of quads; strip: a single row; eye_loop: rings of quads around an almond opening (an eye socket); mouth_loop: rings around a wider, flatter opening; disc: rings closed in the middle by a fan of quads (the centre is a pole of points / 2 edges, so 10 points make a five-edge pole). Whole-object templates, which wrap the entire target instead of a patch of it (no center or size): sphere: a closed quad sphere (a cube's faces split columns by columns, eight three-edge poles); head: that sphere with two eye loops and a mouth loop of rows rings each on the side facing front. The template is scaled to the target's extent along up and front, put on its outermost surface by rays from its middle (so it suits heads, blobs and other shapes seen whole from their middle) and relaxed along the surface; folded in the reply counts quads that came out facing in. skeleton: for an object made by skeleton_mesh (a figure, an animal, a hand), all quads over the whole object with edge loops ringing each limb and running along it, from a field remesh held along every bone away from the joints (faces sets the count).
- `rows`: integer; range 1 to 64; grid: quads up (default 4). Loops and disc: rings (default 3). head: rings around each eye and the mouth (1 to 6, default 2).
- `size`: number; range -inf to 1000; Half the patch's width in world units; 6 percent of the target's size (its bounding diagonal) when omitted.
- `target`: integer; required; range 1 to inf; The sculpt to retopologize; the patch is laid onto its surface.
- `up`: array of number; Which way the patch's top points, flattened onto the surface (the window sends the screen's up); world up when omitted.
- `weld`: number; range -inf to 100; Patch points within this distance of an existing retopology vertex reuse it, so patches join; when omitted, 1.5 percent of the target's size or a quarter of the patch's shortest edge, whichever is smaller.

## get_wire

An object's edges as segments (end points a and b) for drawing a wireframe: a quad mesh's quad edges without diagonals, else its triangle edges, at most 20000 (total gives the full count). Given eye (a camera position) each says whether occluder (the sculpt under a retopology object; the object itself by default) hides it from there. The window draws the retopology object's wire with it while a Retopo tool is on. Read-only.

- `eye`: array of number; A camera position; each edge then says whether it is in view from there.
- `id`: integer; range 1 to inf; The object whose edges to list (a retopology object); the active object when omitted.
- `occluder`: integer; range 1 to inf; The object that can hide the edges (the sculpt under a retopology object); the object itself when omitted.

Note: read-only.

## insert_edge_loop

Insert an edge loop into a quad mesh: the ring of quads crossing the edge nearest point is split down the middle all the way around (or to an open border), for more detail where a joint bends or a crease runs. Needs quads (quad_remesh or retopo_face first). One undo step.

- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `point`: array of number; required; A point on or near the edge the new loop crosses (from pick); the loop runs across it, around the ring of quads.

## delete_edge_loop

Delete (dissolve) an edge loop of a quad mesh, the inverse of insert_edge_loop: from the edge nearest point the loop runs on through each vertex to where it closes or meets an open border, its vertices go and the quads on either side join. Refuses with cannot_delete_loop when a loop vertex is a pole (other than four edges inside, three on a border) or the loop runs along a border. Needs quads. One undo step.

- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `point`: array of number; required; A point on or near an edge of the loop to delete (from pick); the loop runs on from it through each vertex.

## delete_faces

Delete the hidden faces (hide_faces) or the fully masked ones, opening the mesh there, and drop vertices left unused: to open holes for bridge, or remove a part. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `which`: string (hidden | masked); default "hidden"; Delete the hidden faces (hide_faces), or the faces whose corners are all masked.

## bridge

Bridge two open borders with a band of quads (segments rows), joining them into one surface: two tube ends into a sleeve, a hole to another hole. The borders need the same number of vertices; with more than two borders, near_a and near_b choose them. One undo step.

- `id`: integer; range 1 to inf; An object with open borders (merge two open objects, or open holes with delete_faces); the active object when omitted.
- `near_a`: array of number; A point near the first border, when the object has more than two.
- `near_b`: array of number; A point near the second border.
- `segments`: integer; default 4; range 1 to 64; Rows of quads along the bridge.

## poly_pick

ZModeler aiming on a quad mesh: the face under a point or ray, its edge nearest the point and its nearest corner, with their positions and whether the edge is an open border (hit false when a ray misses). The window draws its hover highlight from it. Read-only.

- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `point`: array of number; A point on or near the surface, in object space (from pick); the face under it, its nearest edge and nearest corner are the targets.
- `ray`: object; A ray in object space instead of point; the first face it hits.; fields dir, origin

Note: read-only.

## get_creases

The object's creased edges as segments (end points a and b) with the object's revision; given eye (a camera position) each says whether it is in view from there. The window draws them while the ZModeler tool is on. Read-only.

- `eye`: array of number; A camera position; each crease then says whether the object hides its middle from there.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: read-only.

## zmodel_edge

ZModeler edge actions on a quad mesh, aimed by point or ray at the edge nearest it: insert puts an edge loop across the ring of quads through that edge at fraction at (0.5 is the middle; measured from the same side all round); extrude pulls an open-border edge out in its face's plane as a new quad (distance, default the edge's length); close fills the hole that border edge belongs to with quads (one quad for four sides, a fan around a centre for more; an even number of sides); crease and uncrease mark the edge to stay sharp under subdivision (multires_divide, subdivide, the smooth preview) or clear it, keeping UVs; align straightens the edge loop through the edge (an open loop onto the line between its ends, a closed loop onto its best-fit plane) and slide moves that loop toward the aimed face's side by amount (both keep UVs and record into an active sculpt layer; the loop runs through four-edge corners and stops at poles and borders). insert with crease true creases the new loop (auto-crease), and a creased edge the loop splits stays creased. Creases are saved in projects. The mesh stays all quads; UVs and textures are dropped as for any topology change. One undo step.

- `action`: string (insert | inset | extrude | close | crease | uncrease | align | slide); required; insert: an edge loop across the ring of quads through the edge, at fraction at; inset: supporting loops on both sides of the edge loop through the edge, the same distance from it all along (amount of the shortest edge leaving the loop), keeping the loop or not (keep); extrude: an open-border edge pulled out in its face's plane by distance as a new quad; close: the hole the border edge belongs to filled with quads (an even number of sides); crease and uncrease: mark the edge to stay sharp under subdivision, or clear it; align: the edge loop through the edge straightened (open loop, onto the line between its ends) or flattened (closed loop, onto its best-fit plane); slide: that edge loop moved toward the side of the aimed face by amount.
- `amount`: number; range 0 to 0.95; slide: how far each loop vertex moves toward its neighbour on the aimed face's side, as a share of that edge (0.25 when omitted). inset: how far the side loops sit from the loop, as a share of the shortest edge leaving it (0.02 to 0.45, 0.2 when omitted).
- `at`: number; default 0.5; range 0.02 to 0.98; insert: where the loop crosses each quad, from one side of the ring to the other.
- `crease`: boolean; default false; insert and inset: crease the new loops' edges (auto-crease).
- `distance`: number; range -1000 to 1000; extrude: how far, in world units; the edge's own length when omitted.
- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `keep`: string (center_and_border | border_only); default "center_and_border"; inset: keep the original loop between the new ones, or remove it (border only), leaving one row of quads between the side loops.
- `point`: array of number; A point on or near the surface, in object space (from pick); the face under it, its nearest edge and nearest corner are the targets.
- `ray`: object; A ray in object space instead of point; the first face it hits.; fields dir, origin

## zmodel_face

ZModeler face actions on a quad mesh, aimed by point or ray at the face under it: inset (a smaller face inside with a ring of quads; inset 0.25 by default), extrude (the face lifted along its normal with four walls; height defaults to the face's side length, negative pushes in; inset and height can be combined) or delete (opens the mesh there). crease true on inset or extrude creases the inner face's edges and the original outline (auto-crease). One undo step.

- `action`: string (inset | extrude | delete); required; inset: a smaller face inside the face with a ring of quads around it; extrude: the face lifted along its normal with walls; delete: the face removed, opening the mesh.
- `crease`: boolean; default false; inset and extrude: crease the inner face's edges and the original outline (auto-crease).
- `height`: number; range -1000 to 1000; How far the inner face moves along the face normal in world units (0 for inset; the face's mean side length for extrude when omitted); negative pushes in.
- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `inset`: number; range 0 to 0.95; How far the inner face shrinks toward the centre (0.25 for inset, 0 for extrude when omitted).
- `point`: array of number; A point on or near the surface, in object space (from pick); the face under it, its nearest edge and nearest corner are the targets.
- `ray`: object; A ray in object space instead of point; the first face it hits.; fields dir, origin

## zmodel_point

ZModeler point actions on a quad mesh, aimed by point or ray at the nearest corner of the face under it: slide moves that corner toward `to`, kept in its tangent plane so the surface does not lift (recorded into the active sculpt layer when there is one); crease and uncrease mark every quad edge meeting that corner to stay sharp under subdivision, or clear them. One undo step.

- `action`: string (slide | crease | uncrease | split | stitch); required; slide: the nearest corner moved toward `to`, kept in the plane of its normal so the surface around it does not lift; crease and uncrease: every quad edge meeting the corner kept sharp under subdivision, or cleared; split: a circular inset round the corner (each quad meeting it becomes three, the corner keeps quads in the middle) at amount of its shortest edge; stitch: the corner welded to the corner nearest `to` (a quad with both as opposite corners collapses; two corners sharing an edge are refused, as that would leave triangles; two border corners join the borders there).
- `align`: string (end | mid | start); default "end"; stitch: weld at the second corner (end), halfway (mid) or at the first (start).
- `amount`: number; default 0.4; range 0.05 to 0.9; split: the ring's radius as a share of the corner's shortest edge.
- `crease`: boolean; default false; split: crease the new ring.
- `equalize`: boolean; default true; split: put the ring on a circle (ZModeler's equalize radius); false keeps the inner points along the diagonals.
- `id`: integer; range 1 to inf; A quad mesh (quad_remesh, a retopology object or a quad import); the active object when omitted.
- `point`: array of number; A point on or near the surface, in object space (from pick); the face under it, its nearest edge and nearest corner are the targets.
- `ray`: object; A ray in object space instead of point; the first face it hits.; fields dir, origin
- `to`: array of number; slide: where the corner goes, in object space (projected onto its tangent plane). stitch: a point near the second corner.

## send_to_substance

Write a Substance 3D Painter package to a folder: the mesh to texture as OBJ with UVs (level 0 when the object has subdivision levels), the high-resolution mesh to bake detail from, any baked maps under Painter's names, and a README with the steps. The object needs UVs (uv_unwrap).

- `folder`: string; required; Where to write the package (created if missing).
- `id`: integer; range 1 to inf; The object to texture; the active object when omitted. It needs UVs (uv_unwrap).

Note: removes or replaces (undoable).

## pose_joint

Turn one joint (by index or name, or the joint nearest point) about an axis by angle degrees; every joint beyond it follows. On an object with a rig (create_rig) the mesh follows through the rig's saved weights and skinning, and the pose is saved with the project; strokes made while posed are kept through later poses. On an object skeleton_mesh made in this session with no rig, the mesh is bent by distance to each bone (softness), as before. One undo step.

- `angle`: number; required; range -360 to 360; Degrees to turn.
- `axis`: array of number; default [0, 0, 1]; The hinge axis.
- `id`: integer; range 1 to inf; An object with a rig (create_rig), or one made by skeleton_mesh (sculpted or not); the active object when omitted.
- `joint`: ['integer', 'string']; The joint to turn, by index (the sphere index for skeleton_mesh) or, on a rig, by name; everything beyond it follows.
- `point`: array of number; Choose the joint nearest this point instead (a click).
- `softness`: number; default 0.6; range 0.05 to 4; How widely the bend blends across the joint, as a fraction of the joint's radius (skeleton_mesh objects with no rig; a rig follows its weights).

## create_rig

Give an object a saved rig: one joint per sphere of the Armature Spheres skeleton skeleton_mesh built it from (from skeleton; mirrored spheres are named _l and _r), or the joints listed with a name, a parent and a head position (from joints). The mesh is weighted at once with auto weights (weights, max_influences up to 8) unless weights is none. The rig, its weights, skinning mode and pose are saved in the project and exported with glTF and FBX, and a GLB, glTF or FBX with a skin imports with its rig. One undo step.

- `from`: string (skeleton | joints); skeleton: the Armature Spheres skeleton the object was built from in this session (skeleton_mesh), one joint per sphere; joints: the joints list. Default skeleton when the object has one, otherwise joints.
- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `joints`: array of object; The joints for from joints.
- `max_influences`: integer; default 4; range 1 to 8; The most joints one vertex follows.
- `replace`: boolean; default false; Replace a rig the object already has.
- `skinning`: string (lbs | dqs); default "lbs"; Linear blend (lbs) or dual quaternion (dqs) skinning.
- `weights`: string (voxel | heat | closest | hierarchy | none); default "voxel"; Weight the mesh at once with this auto weights method, or none to leave it unweighted.

## get_rig

An object's rig: each joint's index, name, parent and head (as posed and at rest), the skinning mode, whether it is posed or weighted, the most joints any vertex follows, and stale when the mesh's vertex count changed since the weights were made (auto_weights weights it again). Read-only.

- `id`: integer; range 1 to inf; The object; the active object when omitted.

Note: read-only.

## delete_rig

Remove an object's rig with its weights and pose. The mesh keeps its posed shape unless keep_pose is false, which returns it to its rest shape first. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `keep_pose`: boolean; default true; Keep the mesh as posed; false returns it to its rest shape first.

Note: removes or replaces (undoable).

## auto_weights

Weight the mesh to its rig again from scratch: voxel (by distance inside the body, the default), heat (diffusion over the surface), closest bone or hierarchy, with at most max_influences joints a vertex (up to 8). Also refreshes a stale rig after the mesh's vertex count changed. Needs the engine service; the browser engine refuses with needs_service. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `max_influences`: integer; default 4; range 1 to 8; The most joints one vertex follows.
- `method`: string (voxel | heat | closest | hierarchy); default "voxel"; voxel: by distance inside the body, the default; heat: by heat diffusion over the surface; closest: the nearest bone; hierarchy: the nearest bone, blended along the chain.

## paint_weights

Paint one joint's weights along a stroke on the surface (points, radius), with dabs spaced as for a sculpt stroke: add, subtract, replace toward value, scale, smooth or sharpen, with the brush falloff; the other joints give way so each vertex still sums to one. mirror paints the mirror joint on the other side too. sculpt_stroke with brush weight does the same with every stroke option. On an object with subdivision levels the weights live on level 0 and the shown level follows them. One undo step.

- `falloff`: string (smooth | sphere | linear | sharp); default "smooth"; How the brush fades from its centre to its rim, as for the sculpt brushes.
- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `joint`: ['integer', 'string']; required; A joint by index (get_rig lists them) or by name.
- `mirror`: boolean; default false; Paint the mirror side's joint too (joints named with left and right, or _l and _r).
- `mode`: string (add | subtract | replace | smooth | scale | sharpen); default "add"
- `points`: array of array; required; The stroke's path on the surface as [x, y, z] or [x, y, z, pressure], in scene units; dabs are spaced along it as for a sculpt stroke.
- `radius`: number; required; range 0 to inf; The brush radius, in scene units.
- `value`: number; default 0.5; range 0 to 2; The weight to paint toward (replace), add or take away, the factor for scale, or the strength for smooth and sharpen.

## smooth_weights

Smooth the rig's weights across the surface, for one joint or all of them, iterations times at strength. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `iterations`: integer; default 3; range 1 to 50
- `joint`: ['integer', 'string', 'null']; Smooth only this joint's weights; every joint when omitted.
- `strength`: number; default 0.5; range 0 to 1

## mirror_weights

Copy the weights of one side across to the other, swapping joints named left and right (or _l and _r). Refuses with no_mirror when the rig has no such pairs. One undo step.

- `from`: string (left | right); default "left"; The side whose weights are copied across to the other, by joints named with left and right (or _l and _r).
- `id`: integer; range 1 to inf; The object; the active object when omitted.

## normalize_weights

Make every vertex's weights sum to one, after dropping weights below prune and keeping at most max_influences joints a vertex when those are given. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `max_influences`: integer; range 1 to 8; Also keep only this many joints a vertex, the heaviest.
- `prune`: number; range 0 to 0.5; Also drop weights below this.

## set_skinning

How the rig moves the mesh: linear blend (lbs) or dual quaternion (dqs), which keeps volume at twisting and bending joints. A posed mesh is shown again at once. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `mode`: string (lbs | dqs); required; Linear blend (lbs), or dual quaternion (dqs), which keeps volume at twisting and bending joints.

## reset_pose

Return every joint of the rig to its rest pose and the mesh to its rest shape. Changes sculpted while it was posed are kept in the rest shape. One undo step.

- `id`: integer; range 1 to inf; The object; the active object when omitted.

## joint_weights

One joint's weight on every vertex, 0 to 255 a vertex, base64 (weights_u8_base64), with the count of vertices it reaches and the object's revision, for showing the weights on the surface. Read-only.

- `id`: integer; range 1 to inf; The object; the active object when omitted.
- `joint`: ['integer', 'string']; required; A joint by index (get_rig lists them) or by name.

Note: read-only.

## character_pack

The data packs Characters are made from: basemeshes (the default bodies, 57 MB), groom (hair, 100 KB), poses (220 KB), bodies (MHR and MPFB2, 144 MB), gnm (the GNM Head, 104 MB), ellie (166 MB), anatomy and vision. status says whether one is on this computer and where, and list says it of all; download fetches one once through the engine service, checked against the SHA-256 the engine carries; remove deletes one from this computer. Nothing is downloaded until this is asked for.

- `action`: string (status | download | remove | list); default "status"; status says whether the pack is on this computer and where; download fetches it once through the engine service, checked against the SHA-256 the engine carries; remove deletes it from this computer (it can be downloaded again); list gives the status of every pack.
- `library`: string (basemeshes | groom | poses | bodies | gnm | ellie | anatomy | vision); default "bodies"; basemeshes: Blender Studio's Human Base Meshes (57 MB, CC0), the default bodies and the base mesh library; groom: 24 hairstyles, 12 brow and 8 lash styles (100 KB); poses: Blender Studio's pose library (220 KB, CC-BY); bodies: the MHR and MPFB2 bodies the sliders shape (144 MB); gnm: Google's GNM Head (104 MB, Apache-2.0); ellie: Blender Studio's Ellie (166 MB, CC-BY); anatomy: the skull facial tissue is built on (620 KB, BodyParts3D, CC BY 4.0); vision: the face models photo fitting runs (1.5 MB, MediaPipe, Apache-2.0).

Note: safe to repeat.

## list_body_controls

The 30 body sliders in their five groups (Body, Torso, Legs, Arms, Head and neck): id, name, unit, range and default as shown (most -100 to 100 with 0 average, height in cm, age in years from 18), the hint, and whether the slider has left and right sides. Needs the body pack. Read-only.

- no parameters

Note: read-only.

## add_character

Add a Character with UVs, a saved rig and skin weights, standing on the floor at the origin, a scene unit a metre unless the scene has a real size: Blender Studio's realistic female body by default (base female; male and the two stylized ones beside it), MHR or MPFB2 shaped by the body sliders, Google's GNM Head, or Ellie dressed. Unless finish is false it comes with eyes, skin, lips, brows, lashes, hair and, where the base has a mouth, teeth and a tongue. Its vertex order is fixed: topology tools refuse it until detach_character. Every body the sliders make is 18 or older. missing_packs in the reply names packs it could have used. One undo step.

- `base`: string (female | male | female_stylized | male_stylized | mhr | mhr_lod0 | mpfb2 | gnm | ellie); default "female"; female and male: Blender Studio's realistic bodies; female_stylized and male_stylized: its stylized ones; mhr: the Momentum Human Rig (18,439 vertices, 127 joints) and mhr_lod0 its 73,639-vertex level, shaped by body sliders with a full face rig; mpfb2: the MakeHuman base (13,380 vertices, 53 joints), with sliders; gnm: Google's GNM Head, a head with identity and expression controls; ellie: Blender Studio's Ellie, dressed. Each needs its data pack (character_pack).
- `finish`: boolean; default true; Give it eyes, a skin look, lips, brows, lashes, hair and, where the base has a mouth, teeth and a tongue. false adds the bare body.
- `hair`: string; The hairstyle it starts with, an id from list_groom_styles (kind hair); for ellie, short gives her short hair.
- `level`: integer; range 0 to 5; For female and male: the subdivision level to start at (a middle one when omitted; set_character_level changes it).
- `name`: string; The object's name; Character when omitted.
- `sliders`: object; For mhr and mpfb2: slider values to start from, as shown (most -100 to 100 with 0 average, height in cm 145 to 210, age in years 18 to 90); list_body_controls names them. Unset sliders are at their default.

## set_body_shape

Set a Character's body sliders (as shown: most -100 to 100, height in cm, age in years; <id>.left or .right for one side) over its current values, or from the defaults with reset. The body is evaluated again and what was sculpted on it is kept; a posed rig keeps its pose on the new skeleton. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `reset`: boolean; default false; Start from every slider at its default instead of the character's values.
- `sliders`: object; Slider values as shown (most -100 to 100, height in cm, age in years), merged over the character's own; <id>.left or <id>.right sets one side of a slider with sides.

## get_character

A Character's base and what it can do (has_sliders, has_mouth, levels, pose_kinds), its slider values as shown and as stored, its subdivision level, library pose, eyes, parts and look, a GNM head's identity and expression, Ellie's garments, and whether its body still fits the mesh. Read-only.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

Note: read-only.

## detach_character

Make a Character a plain mesh as it stands now, keeping its rig, so topology tools can change it; its sliders stop applying. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

## set_character_level

Put a Character made from a base mesh at another of its subdivision levels (0 the authored cage, up to the finest get_character gives as levels), its sculpt, paint, mask, rig and pose carried: up spreads each move onto the vertices between, down keeps the vertices both levels share. Refuses with has_layers while it has sculpt layers and with has_paint_layers while it has paint layers. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `level`: integer; required; range 0 to 5; 0 the authored cage, higher ones finer, up to the finest the base has (get_character gives it as levels).

## list_base_meshes

Blender Studio's Human Base Meshes (CC0) as the form3d-basemeshes pack lists them: id, name, category (body, head, hand, foot and others), style, authors, height, levels, vertex counts, the shapes a mesh has and whom each shows, and the Character base a body is; with thumbnails, each one's picture as a base64 PNG. Read-only.

- `category`: string (body | head | hand | foot | eye | jaw | skull | skeleton); Only this kind; every base mesh when omitted.
- `thumbnails`: boolean; default false; Give each entry's picture too, as a base64 PNG.

Note: read-only.

## add_base_mesh

Add one of Blender Studio's base meshes as an ordinary object to sculpt, beside what is in the scene, at a subdivision level and with shape amounts for a mesh that has shapes; a head's or body's eyes are an object of their own under it. The child heads (shapes of head-generic) are standalone heads. For a body with a rig, hair and poses use add_character. One undo step.

- `level`: integer; range 0 to 5; Subdivision level: 0 the authored cage, higher ones finer. A middle one when omitted.
- `mesh`: string; required; A base mesh id from list_base_meshes.
- `name`: string
- `shapes`: object; Shape amounts by name, for a mesh that has them (head-generic); together they reach 1 at most.

## set_head_identity

Shape a GNM head: identity components by name (-3 to 3), a whole face drawn from GNM's own sampler by its two class labels and a seed (the labels are GNM's and rough), or back to the mean face. What was sculpted stays on it, and the head is held to adult proportions; held in the reply gives the share of the sculpt that was kept. One undo step.

- `components`: object; Identity components by name (get_character lists them under gnm), -3 to 3, merged over the head's own.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `reset`: boolean; default false; Start from the mean face.
- `sample`: object; Draw a whole identity from GNM's sampler: its two class labels are GNM's own and rough; the same seed gives the same face.; fields ethnicity, gender, seed

## show_garment

Show or hide one of Ellie's garments with all its parts (jacket, shorts, boots, handkerchief, fannypack, watch, earrings); her closed bodysuit is under them. Not an undo step.

- `garment`: string; A garment id from get_character: jacket, shorts, boots, handkerchief, fannypack, watch or earrings.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `worn`: boolean; default true; Show it, or hide it over her bodysuit.

## list_poses

The library poses a Character's base can take, by category (full, hands, face, eyes, mouth), with the last one it took and the library's credit: Blender Studio's Ellie Pose Library (CC-BY) from the form3d-poses pack, or on Ellie her own clips. Bases without face controls list no face, eye or mouth poses. Read-only.

- `category`: string (full | hands | face | eyes | mouth | hair); Only this kind; every kind the base takes when omitted.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

Note: read-only.

## apply_pose

Put a Character in a library pose by an amount 0 to 1, mirrored if asked, a hand pose on the left, right or both hands. A full pose stands the body on the floor; a hand, face, eye or mouth pose changes only its own part, so they layer. The same pose again with another amount starts from what the character was doing before it. Eyes, hair and parts follow. One undo step.

- `amount`: number; default 1; range 0 to 1; How much of the pose; asking for the same pose again with another amount starts from what the character was doing before it.
- `hands`: string (left | right | both); default "both"; For a hand pose: which hands take it.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `mirrored`: boolean; default false; Left and right exchanged.
- `pose`: string; A pose id from list_poses.

## rest_pose

Put a Character back in its rest pose with a neutral face and its eyes ahead. Anything sculpted while it was posed is kept. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

## pose_correctives

MHR's pose correctives (skin shapes that follow the bend of a joint): off until a person turns them on, for this run of the engine only. Turning them on needs accepted_warning with the exact warning text the reply gives, after the person has read it and agreed; never answer for them. Without arguments it says how they are set.

- `accepted_warning`: string; Needed to turn them on: the warning, word for word, once the person has read it and agreed. It says: MHR pose correctives may be covered by third-party patents. Turn them on only if you have the right to use them.
- `on`: boolean; Turn the correctives on or off; the setting as it is when omitted.

Note: safe to repeat.

## body_measurements

A Character's tape measures in centimetres as its sliders, pins and fat adjustment shape it (before anything sculpted on it): height, shoulder width, inseam, shoulder height, and the neck, chest, waist, hip, upper arm, thigh, calf, wrist and head girths and the arm length, each with its group and its pin, plus the same as CSV text; with lines, each tape's points in scene units. Read-only.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `lines`: boolean; default false; Also give each tape's points in scene units, for drawing the tapes.

Note: read-only.

## pin_measurement

Pin tape measures of a Character to targets in centimetres (null unpins one; clear unpins all). The body is fitted by a staged solve (the frame, then the torso girths, then the limbs, then the extremities) with the height held exactly, and pinned tapes hold while the sliders move; the reply gives each pin's target, the value reached and the residual. One undo step.

- `clear`: boolean; default false; Unpin every tape first.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `pins`: object; Tape name to a target in centimetres, or null to unpin it: height, shoulder_width, inseam, shoulder_height, neck, chest, waist, hip, arm_length, upper_arm, thigh, calf, wrist, head. A height pin sets the height exactly; the others are fitted by the staged solve (frame, torso, limbs, extremities) and hold while the sliders move.

## adjust_fat

Add soft tissue to a Character, or take it away (amount, -100 to 100 as the Body fat slider's whole change; or value to set the adjustment), while the height, the shoulder height, the neck girth and every pinned tape stay where they are. One undo step.

- `amount`: number; range -200 to 200; Add this much fat, -100 to 100 being the Body fat slider's whole change from 0 to 100, with the height, shoulder height, neck and every pinned tape held.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `value`: number; range -200 to 200; Or set the fat adjustment to this value (0 takes it away).

## export_measurements

Write a Character's tape measures to a .csv file: tape, label, group, centimetres and the pinned target, one row a tape.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `path`: string; required; The .csv file to write: tape, label, group, centimetres and the pin, one row a tape.

Note: safe to repeat.

## edit_body_layers

Set a Character's edit layers, merged over its own by layer (reset removes them all first): proportions (length, width and depth percent per body segment, landmark shifts in mm), contours along a segment, arm section, shin relief, back surface, foot profile, breasts and glutes, and keep_height. They are in bind space, so they survive posing and moving the sliders; a lengthened segment moves its joints. The reply gives the layers as stored. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `layers`: object; Edit layers merged over the character's own by top-level key, in bind space so they survive posing and re-shaping: proportions {segments: {pelvis|abdomen|chest|neck|head|clavicle_l|clavicle_r|upper_arm_l|upper_arm_r|forearm_l|forearm_r|hand_l|hand_r|thigh_l|thigh_r|shin_l|shin_r|foot_l|foot_r: {length_pct, width_pct, depth_pct}}, landmarks: [{segment, end, shift_mm: [x,y,z], radius_mm}]}; contours [{segment, samples (mm out from the axis every 2 cm), facing: all|front|back|outer|inner}]; arm_section {left, right: {upper_arm, forearm: {width_pct, depth_pct}}}; shin_relief {left, right: {crest_mm, calf_mm, calf_height, calf_balance}}; back_surface {spine_groove_mm, scapula_mm, lumbar_mm, erector_mm}; foot_profile {left, right: {arch_mm, instep_mm, heel_width_pct, ball_width_pct}}; breasts and glutes {left, right: {projection_mm, lift_mm, spread_mm, radius_mm, upper_pole, centre_mm: [u,v], fold_mm}}; keep_height.
- `reset`: boolean; default false; Remove every edit layer first.

## blend_bodies

Mix other Characters of the same base into this one by region (head, torso, arms, legs): each donor and the character itself (self) take a weight, one number or one per region, normalised per region. The mix is projected back onto the body's own values, so the result is still a clean body; the reply gives the fit in mm. Donors' slider values are taken when the blend is made; the character's own sliders keep working on its share. clear removes the blend. One undo step.

- `clear`: boolean; default false; Remove the blend: the body is its own sliders again.
- `donors`: array of object; Other Characters on the same base to mix in, each with a weight (one number, or per region: head, torso, arms, legs). Their slider values are taken now; later changes to them do not follow.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `self`: value

## list_face_markers

A Character's 23 face markers (head top, forehead, nose bridge, tip and base, upper and lower lip, mouth line and corners, chin, eyes, brows, cheeks, nostrils, jaw angles and ears) with their vertex and position on the shown mesh, the face basis (the Momentum Human Rig's identity components on the head, or MPFB2's face targets), the face controls and built-in expressions the base can drive, the jaw edit ranges, and the face as it stands. Read-only.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

Note: read-only.

## drag_face_marker

Sculpt a Character's face by moving one marker by a delta in scene units (depth_only keeps only the front-back part): the face basis is solved so the marker moves, pinned markers hold exactly, and the rest of the face stays as still as the basis allows (lambda weighs that). The result is kept on the face and survives re-shaping, expressions and posing. One undo step.

- `delta`: array of number; How far to move it, in scene units.
- `depth_only`: boolean; default false; Move it only in depth (towards or away from the face front), by the delta's front-back part.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `lambda`: number; range -inf to 10; How strongly the solve keeps the whole head's change small (0.03 by default): higher moves less around the marker.
- `marker`: string; The marker dragged, by name (list_face_markers names the 23: head_top, forehead, nose_bridge, nose_tip, chin, eye_l, brow_r, mouth_l, jaw_l, ear_r and the others).
- `pinned`: array of string; Markers held exactly where they are.

## face_precision

Precision handles on a Character's head: add one at a vertex, a marker or the head vertex nearest a point, with a reach (radius_mm, 4 to 90) and an offset in scene units (up to 20 mm a direction); move, remove or clear them; or set the layer's strength. Up to 256 handles are solved together so each lands exactly on its offset. One undo step.

- `action`: string (add | move | remove | clear | strength); default "add"; add a handle at a head vertex, a marker or the head vertex nearest point; move a handle's offset; remove one; clear all; or set the layer's strength.
- `handle`: integer; range 0 to inf; The handle moved or removed.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `marker`: string
- `offset`: array of number; Where the handle should move the surface, in scene units (at most 20 mm a direction).
- `point`: array of number; A point in scene units; the nearest head vertex takes the handle.
- `radius_mm`: number; default 22; range 4 to 90; The handle's reach.
- `strength`: number; range 0 to 2; The whole precision layer's strength (with action strength).
- `vertex`: integer; range 0 to inf

## fair_face

Smooth the sculpted face (the marker sculpt and precision handles) by strength 0 to 1, with creases at the lids, lips and nostrils smoothed along themselves and never across, by an operator built once from the body's rest mesh. 0 turns it off. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `strength`: number; range 0 to 1; How much of the faired face to use: 0 leaves the sculpted face as it is, 1 fairs it fully (creases at the lids, lips and nostrils are smoothed along themselves, never across).

## set_expression

Give a Character an expression: a built-in pose (smile, frown, surprise and 15 more) at an amount, and face controls 0 to 1 by id merged over it, through the face rig's 72 controls on the Momentum Human Rig's expression shapes (MPFB2 has none). reset goes back to neutral. Expressions act on the sculpted face and the edited jaw. One undo step.

- `amount`: number; default 1; range 0 to 1; How much of the pose.
- `controls`: object; Face controls 0 to 1 by id (list_face_markers lists the 72: brow_inner_up_l, lid_close_r, mouth_corner_up_l, jaw_open and the others), merged over the pose.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `pose`: string; A built-in expression: smile, grin, frown, surprise, fear, anger, disgust, sadness, contempt, kiss, blow, wide_open, squint, blink, wink_left, wink_right, pout, sneer_left.
- `reset`: boolean; default false; Back to a neutral face first.

## edit_jaw

Edit a Character's jaw on the neutral face, merged over its current edit (reset starts from none): open_deg, forward_mm and side_mm about the jaw pivot, width_mm at the angles, angle_height_mm, and chin_forward_mm, chin_height_mm and chin_width_mm, each within its range. Expressions act on the edited jaw. One undo step.

- `angle_height_mm`: number; range -10.0 to 10.0
- `chin_forward_mm`: number; range -10.0 to 10.0
- `chin_height_mm`: number; range -10.0 to 10.0
- `chin_width_mm`: number; range -10.0 to 10.0
- `forward_mm`: number; range -6.0 to 6.0
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `open_deg`: number; range -2.0 to 20.0
- `reset`: boolean; default false; Back to the body's own jaw first.
- `side_mm`: number; range -5.0 to 5.0
- `width_mm`: number; range -16.0 to 16.0

## reset_face

Take a Character's face back to the body's own, all of it or one part (sculpt, precision, expression, jaw or fair). One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `part`: string (all | sculpt | precision | expression | jaw | fair); default "all"

## add_eyes

Give a Character two eyes: eyeballs at its eye joints with the cornea's bulge, textured with the procedural iris and sclera of the eye material, hung under it and moved with its rig, shape and gaze. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `look`: object; fields cornea, iris, pupil, sclera, seed
- `radius_mm`: number; default 12; range 9 to 14; The eyeball's radius; the cornea rises about 1 mm more.
- `resolution`: integer (512 | 1024 | 2048); default 1024; Texture side of each eye.

## set_eye_material

Change a Character's eye material (iris palette colours and blend, limbal ring, saturation, pattern, pupil dilation, cornea size, sclera vessels and tint, seed); both eyes are textured again. One undo step.

- `cornea`: object; fields limbus_softness, size
- `id`: integer; range 1 to inf; Character object id (or one of its eyes); the active object when omitted.
- `iris`: object; primary and secondary are places on the iris palette (iris_palette): u from slate blue through sage and hazel to warm brown, v from dark to light.; fields blend, blend_method, blend_softness, limbal_ring_size, limbal_ring_softness, pattern, primary, rotation_deg, saturation, secondary, shadow_detail
- `pupil`: object; fields dilation, feather
- `reset`: boolean; default false; Start from the default material instead of the eyes' own.
- `resolution`: integer (512 | 1024 | 2048); A new texture side for each eye.
- `sclera`: object; fields coverage, rotation_deg, tint, transmission_spread, vascularity, vessel_tint
- `seed`: integer; range 0 to 4294967295

## iris_palette

The 2D iris palette as a PNG (slate blue, sage, hazel to warm brown across, brightness rising upwards) and the colour at a place on it; eye material colours are places on it.

- `at`: array of number; A place [u, v] on the palette to read the colour of.
- `height`: integer; default 96; range 8 to 512
- `width`: integer; default 160; range 8 to 512

Note: read-only.

## set_gaze

Turn a Character's eyes by yaw and pitch, each eye on its own, or toward a scene point. One undo step, or a preview that keeps none.

- `id`: integer; range 1 to inf; Character object id (or one of its eyes); the active object when omitted.
- `left`: array of number
- `pitch`: number; range -25 to 25; Degrees up, both eyes; within 25.
- `preview`: boolean; default false; Move the eyes for a preview only: no undo step and the kept gaze stays, so a later preview call with it puts them back.
- `right`: array of number
- `target`: array of number; A scene point both eyes turn to (each eye on its own line, so near points converge).
- `yaw`: number; range -30 to 30; Degrees toward the character's left, both eyes; the cornea stays behind the lids within 30.

## generate_eye_motion

Seeded eye motion (fixations, look-aways, saccades, micro-saccades, drift, blinks, pupil, or following a point) framed at a rate: each eye's yaw, pitch, pupil and twelve channels, optionally written to a .csv file.

- `channels`: boolean; default false; Give each frame's twelve channels per eye too.
- `fps`: integer; default 30; range 5 to 120
- `id`: integer; range 1 to inf; Character object id; the active object when omitted. Needed for target; without eyes on it the motion is still made.
- `path`: string; Also write every frame to this .csv file: time, then per eye yaw, pitch, pupil and the twelve channels.
- `seconds`: number; default 8; range 0.5 to 120
- `seed`: integer; default 1; range 0 to inf
- `settings`: object; frg-face's eye motion settings over its defaults: direction [yaw, pitch], range [yaw, up, down], fixation [min, max] s, look_away [min, max] s, look_away_chance, look_away_size [min, max] deg, scatter, micro_interval, micro_size, micro_decay, drift, blink_gap, blink_mean, blink_max, double_blink, partial_blink, gaze_blink, widen, relax, squint, cheek, pupil, hippus.
- `target`: array of number; A scene point to follow instead of idle looking (pursuit with catch-up saccades).

Note: safe to repeat.

## set_mouth

Give a Character its mouth or change it: procedural upper and lower teeth seated by their exact occlusion contact, scalloped gums, a crown shadow and tooth, gum and tongue tints, and a tongue fitted behind the teeth, placed in the head; the lower teeth and tongue ride the jaw. One undo step.

- `gums`: object; Gum look: lightness, redness, pigment, margin, mucosa (0 to 1), seed.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `size`: number; range 0.85 to 1.15; Every tooth's width, height and depth, 1 the average adult.
- `teeth`: object; Tooth look: lightness, yellow, translucency, cervical (warmth at the gum), canine (chroma), variation, shadow_floor (0 to 1), seed.
- `tongue`: object; Tongue look: lightness, redness, coating, mottle (0 to 1), seed.

## set_lips

Paint a Character's lips from the lip strips (lip lines, pigment variation, the pale rim, roughness and the wet band from a seed) inside its lip contour, in a lip colour. One undo step.

- `color`: array of number; The lips' base colour, linear RGB.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `lips`: object; frg-mouth's lip settings over the current ones: seed, furrows (lines across the lips), furrow_depth, furrow_length, furrow_width, irregularity, branching, bumps, pigment_variation, border_light, inner_dark, roughness, dryness, chapping, wetness, wet_extent, gloss.
- `reset`: boolean; default false; Start from the default lip settings.

## export_lip_maps

The Character's lip strips as two RGBA PNGs (R height, G pigment variation, B roughness, A wetness), returned or written to files, for texturing elsewhere.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `path`: string; Write the strips as <path>_upper.png and <path>_lower.png (path without .png) instead of returning them.

Note: safe to repeat.

## set_brows

Grow brows on a Character from a brow style of the form3d-groom library, as strands that ride the head, with a hair colour; or remove them. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `melanin`: ['number', 'null']; range 0 to 1; A colour of their own, from fair (0) to black (1); null takes the hair's, a little darker, and follows it.
- `remove`: boolean; default false; Take the part away (its object is deleted).
- `style`: string; A brow style id from list_groom_styles (kind brow).

## set_lashes

Grow lashes on a Character from a lash style of the form3d-groom library, as strands along the lid lines, with a hair colour; or remove them. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `melanin`: ['number', 'null']; range 0 to 1; A colour of their own, from fair (0) to black (1); null takes the hair's, a little darker, and follows it.
- `remove`: boolean; default false; Take the part away (its object is deleted).
- `style`: string; A lash style id from list_groom_styles (kind lash).

## list_groom_styles

The form3d-groom library's styles (24 hairstyles, 12 brows, 8 lashes): kind, id, name, description and, for hair, length and texture.

- `kind`: string (hair | brow | lash); Only styles of this kind; every style when omitted.

Note: read-only.

## set_hairstyle

Grow a hairstyle from the form3d-groom library (24 styles from buzz cut to long curls, locs and updos) on a Character's own head, set its colour and density, or remove it; the hair rides the head and grows again on a reshaped body. One undo step.

- `density`: number; range 0.05 to 1; How many of the style's followers are drawn, 1 all of them, up to 300,000 points of hair.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `melanin`: ['number', 'null']; range 0 to 1; Hair colour from fair (0) to black (1); null keeps the style's own.
- `remove`: boolean; default false
- `style`: string; A hairstyle id from list_groom_styles (kind hair); a new style starts without the old one's grooming edits.

## groom_hair

Apply one grooming edit to a Character's hair (sculpt, part, shape, cut, scissors, trim, curl, tint, pin, hold, root length, refine, blend, fit, lock groups, followers, colour) as frg-groom's replayable record, or take the last one back. One undo step.

- `edit`: object; One frg-groom edit record, tagged by op: sculpt, part, shape, cut (a sweep path and radius in the head frame, metres), scissors, trim {amount 0 to 1}, curl {curl: {radius, frequency, phase, ramp}, variance, seed}, tint {zone: root|mid|tip|accent|all, colour, amount}, untint, pin, hold, root_length, refine {thickness, gather, soften, stagger}, blend, fit, group, followers, colour {pigment, tip_lighten, grey}. Each takes an optional select (brush, group, section, guides, invert).
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `undo_last`: boolean; default false; Take back the last grooming edit instead.

## simulate_hair

Run hair dynamics on a Character's groomed hair (frg-hairsim: implicit mass-spring guides at 1/120 s with head, body and capsule contact, hair-to-hair contact, wind and balance pins): settle under gravity or the shake test, keeping the end state; or clear it. One undo step, with the last step's stretch, penetration and tip measures.

- `clear`: boolean; default false; Take the dynamics away: the hair goes back to its groomed shape.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `params`: object; frg-hairsim settings: inertia (0 to 2.5), stiffness (0 to 1), damping (0.01 to 0.3), wind (0 to 1.5), wind_direction, wind_frequency (Hz), gravity, balance (0 to 1), friction, contact (0 to 1).
- `seconds`: number; default 2; range 0.1 to 10
- `shake`: object; The shake test: amplitude (degrees), frequency (Hz), duration, axis, sway (m), settle (s).
- `test`: string (settle | shake); default "settle"; settle: the hair falls and comes to rest under gravity (and wind) for seconds; shake: the scripted shake test (the head turns back and forth, then holds), ending at rest.

## export_hair

Export a Character's hair as it stands: an Alembic (.abc) archive of curves (every strand or the guides) with width, colour, lock and root UV, or a .fgroom file with the recipe, every grooming edit and the solved guides.

- `curves`: string (fibres | guides); default "fibres"; For abc: every drawn strand, or the guides only.
- `format`: string (abc | fgroom); default "abc"; abc: an Alembic (Ogawa) archive of linear curves with width, colour, lock and root UV, for other DCC tools and renderers; fgroom: form3d's own groom format with the recipe, every grooming edit and the solved guides.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `path`: string; Write the file here (.abc or .fgroom); returned as base64 when omitted.

Note: safe to repeat.

## fit_photo

Fit a Character's face to a front photograph (PNG) of a neutral face: the face found and its landmarks read by MediaPipe's models from the form3d-vision pack (run by frg-photofit's own reader, nothing leaves the computer), then the head pose and the face's own shapes (or a GNM head's identity, held to adult proportions) fitted to them. It gives a starting point to sculpt from, not a likeness. One undo step, with the reprojection error before and after and whether the landmark calibration was applied or refused, and why.

- `focal_mm`: number; range 10 to 300; The lens's 35 mm equivalent focal length, instead of fov_deg.
- `fov_deg`: number; default 50; range 10 to 120; The camera's vertical field of view.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `path`: string; A PNG file on the engine's machine, instead of png_base64.
- `png_base64`: string; A front photograph of a face with a neutral expression, as a base64 PNG.

## set_face_muscles

Facial tissue: contract a Character's face muscle cables (0 to 1) on frg-tissue's two-layer tissue cage over the BodyParts3D skull from the form3d-anatomy pack, registered to this head; the skin follows the tissue. One undo step.

- `activations`: object; Muscle cable activations by name (list_face_muscles names the 27), merged over the face's own; 0 relaxes one.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `reset`: boolean; default false; Relax every muscle first.

## list_face_muscles

The face muscle cables facial tissue can contract, and a Character's activations now.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.

Note: read-only.

## settle_body_tissue

Let a Character's soft tissue (breasts, glutes, belly, thighs, upper arms) settle under gravity on its current pose, by frg-tissue's implicit soft-tissue solve; the result is kept as sculpted detail. One undo step.

- `gravity`: array of number; World gravity in m/s^2; [0, -9.81, 0] when omitted.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `regions`: array of string; The regions to settle; all nine when omitted.
- `seconds`: number; default 1; range 0.1 to 3; How long the tissue settles under gravity from the body's current pose.

## add_stylised_head

Add a stylised head from frg-toon (proportions in head heights, almond eye apertures, nose, ears and neck, a painted mouth), with textured eyeballs in its apertures. One undo step.

- `eyes`: boolean; default true; Put textured eyeballs in the eye apertures.
- `name`: string
- `params`: object; frg-toon's head settings over its defaults: height_m, width, depth, jaw, chin_forward, cheek, forehead, crown, ears, neck_length, neck_radius, eyes {...}, nose {...}, mouth {...}, rings, segments.
- `skin`: array of number; Skin colour, linear RGB.

## dna_warning

The warning to show the person, word for word, before each bring-your-own MetaHuman import or DNA export. Every DNA command needs the text they accepted, passed as accepted_warning, each time.

- `export`: boolean; default false; The export warning instead of the import warning.

Note: read-only.

## inspect_dna

List what a DNA file the person chose holds (its version, meshes with vertex and face counts, joints), once they accepted the import warning for it. Nothing is kept.

- `accepted_warning`: string; required; The warning the person accepted for this import, word for word: You are importing files made with Epic Games' MetaHuman. Their use is governed by Epic's licence, not ours. You are responsible for having the right to use them, and for anything you make or share with them. Nothing from these files is included in or sent by this app.
- `dna_base64`: string; The DNA file's bytes as base64, instead of path.
- `path`: string; A DNA file the person chose, on the engine's machine.

Note: read-only.

## import_dna

Bring meshes of a DNA file the person chose (made with Epic Games' MetaHuman, theirs to use) into the scene as sculptable objects with their texture coordinates, once they accepted the import warning for it. Nothing of the file is included in or sent by the app. One undo step.

- `accepted_warning`: string; required; The warning the person accepted for this import, word for word: You are importing files made with Epic Games' MetaHuman. Their use is governed by Epic's licence, not ours. You are responsible for having the right to use them, and for anything you make or share with them. Nothing from these files is included in or sent by this app.
- `dna_base64`: string; The DNA file's bytes as base64, instead of path.
- `meshes`: array of ['integer', 'string']; The meshes to bring in, by index or name; the first mesh when omitted.
- `path`: string; A DNA file the person chose, on the engine's machine.

## export_dna

Write an object's shape as the neutral of one mesh of a DNA template the person supplied (same vertex count and order, as a sculpted imported DNA mesh keeps), at the template's version, once they accepted the export warning for it. Joints, weights, blend shapes and the other layers stay as the template has them.

- `accepted_warning`: string; required; The warning the person accepted for this export, word for word: You are exporting with templates made with Epic Games' MetaHuman. Their use is governed by Epic's licence, not ours. You are responsible for having the right to use them, and for anything you make or share with them. Nothing from these files is included in or sent by this app.
- `id`: integer; range 1 to inf; The object whose shape becomes the template mesh's neutral; the active object when omitted.
- `mesh`: integer; range 0 to inf; The index of the template mesh to replace (inspect_dna lists them); when omitted, the mesh the object was imported from in this session, else 0. It must have the object's vertex count.
- `path`: string; Write the new DNA here (.dna); returned as base64 when omitted.
- `template_base64`: string; The template's bytes as base64, instead of template_path.
- `template_path`: string; The DNA template the person supplied, on the engine's machine.

Note: safe to repeat.

## set_skin

Set a Character's skin: the spectral pigment (melanin and its eumelanin share, epidermis, blood, oxygenation; or a preset from fair to deep), the regional modifiers (flush, joint redness, under-eye, mottling, sun, patches, T-zone oil, sweat, fuzz) and the subsurface; the body is painted with it and its lips and makeup over it, for the viewport and the path tracer. One undo step.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `modifiers`: object; Regional strengths 0 to 1: flush, joint_redness, under_eye, mottling, sun, patches (freckle-like), t_zone_oil, sweat, fuzz; mottling_scale_m, patch_scale_m, patch_density, seed.
- `pigment`: object; melanin (0 to 0.5), eumelanin (its share, 0 to 1, the rest pheomelanin), epidermis_um (35 to 160), hemoglobin (0.001 to 0.1), oxygenation (0 to 1).
- `preset`: string (fair | light | medium | olive | brown | deep); Start from a pigment preset of ours, fair to deep.
- `reset`: boolean; default false
- `subsurface`: object; scale (0 to 5) of how far light travels in the skin, spread per channel.

## set_makeup

Add, remove or clear a Character's makeup layers (foundation, concealer, blush, contour, highlight, bronzer, eyeshadow, eyeliner, brow tint, lipstick, lip gloss), each with a colour and opacity on a mask fitted to its face. One undo step.

- `add`: object; A layer on top of the others, with the kind's built-in mask fitted to this face.; fields color, kind, opacity
- `clear`: boolean; default false; Take away every layer.
- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `remove`: integer; range 0 to inf; Take away the layer at this index.

## export_look

A Character's look record (skin, eye material, face chart, makeup) as FormShot renders it, with its OpenPBR mapping; returned, or written as .json or .f3look.

- `id`: integer; range 1 to inf; Character object id; the active object when omitted.
- `path`: string; Write the look record here: .json as JSON, .f3look as bytes. Returned as JSON when omitted.

Note: safe to repeat.

## groom_fibers

Groom fibers made by grow_fibers along a stroke: comb bends them toward the stroke's direction, cut trims them where it passes, curl twists them into spirals, lengthen grows them; strands keep their segment lengths when combed or curled. One undo step.

- `id`: integer; range 1 to inf; A fibers object from grow_fibers; the active object when omitted.
- `mode`: string (comb | cut | curl | lengthen); required; comb bends fibers along the stroke, cut trims them where the stroke passes, curl twists them into spirals, lengthen grows them.
- `points`: array of array; required; The stroke as world points over the fibers (comb follows its direction).
- `radius`: number; range 0 to inf; Reach of the stroke in world units; a third of a fiber's length when omitted.
- `strength`: number; default 0.6; range 0 to 1

## substance_sync

Bring textures exported from Substance 3D Painter back: [name]_BaseColor.png in the package folder (and _Roughness and _Metallic when beside it) is sampled at each vertex's UV into vertex paint, and the colour map replaces the baked colour map for GLB export. The round trip to send_to_substance. One undo step.

- `color`: string; The base colour PNG; [name]_BaseColor.png in folder when omitted.
- `folder`: string; required; The folder send_to_substance wrote and Painter exported back into.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## clip_plane

Cut an object flat along a plane with an exact boolean: keep removes the side the normal points to (a planar clip cut for hard-surface parts), slice keeps both halves as two capped objects. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (keep | slice); default "keep"; keep removes the far side (a clip cut); slice keeps both halves as two capped objects.
- `normal`: array of number; required; The plane's normal: the side it points to is cut away.
- `point`: array of number; A point on the cutting plane; the object's centre when omitted.

## bevel_edge

Bevel the straight run of sharp edges nearest a point: chamfer cuts a flat face and round cuts a fillet of the given width into both faces, exactly (the cut is a boolean with a prism, so the rest of the mesh is untouched). Use round_edges for every edge at once. One undo step.

- `angle`: number; default 30; range 5 to 170; Faces meeting at more than this many degrees count as a sharp edge.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (chamfer | round); default "chamfer"; chamfer cuts one flat face; round cuts a fillet.
- `point`: array of number; required; A point on or near the edge to bevel (a click on the model); the straight run of sharp edges through it is beveled.
- `segments`: integer; default 6; range 2 to 32; Round: steps across the fillet.
- `width`: number; range 0 to inf; How far the bevel reaches into each face, in world units; 4 percent of the object's size when omitted.

## uv_move_point

Drag UV vertices by hand: the UV point nearest at goes to to, or with radius every corner within it follows with a smooth falloff (kept to the island under at). For fixing stretch that uv_transform's whole-island moves cannot. Clears baked maps. One undo step.

- `at`: array of number; required; The UV point [u, v] to grab.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island`: boolean; default true; Keep the grab to the island under at.
- `radius`: number; default 0; range 0 to 1; UV corners within this distance follow with a smooth falloff; 0 moves only the corners at the nearest point (one UV vertex).
- `to`: array of number; required; Where it goes.

## get_uv_layout

Picture an unwrapped object's UV layout (each island in its own colour, v up) and list its islands' bounds, the share of the square in use and the angle distortion. Give at [u, v] to highlight the island there, and tile (a UDIM tile number, default 1001) to picture another tile, with at inside it, or overview true to picture every occupied tile at once. Use it to look before moving islands with uv_transform.

- `at`: array of number; A UV point [u, v] (0 to 1, v up); the island under it is drawn brighter and reported as selected.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island`: integer; range 0 to inf; An island's number to draw brighter, instead of at.
- `overview`: boolean; default false; Draw every occupied UDIM tile at once instead of one tile: the smallest square of tiles holding them all, scaled to the picture. The reply's overview gives its lower left tile corner (u0, v0) and its width in tiles (n); at, island bounds and used are then in that scaled square.
- `size`: integer; default 512; range 64 to 2048; Width and height of the picture in pixels.
- `tile`: integer; default 1001; range 1001 to 1100; The UDIM tile to draw (1001 is the unit square); at is then given inside that tile, 0 to 1.

Note: read-only.

## uv_pick

Find the mesh vertex whose UV point is nearest a spot in the UV view. Give at [u, v] and an optional radius (UV distance, default 0.02). Returns vertex (the mesh vertex index), uv ([u, v] of that corner), island (numbered as get_uv_layout numbers it) and distance, or vertex null when nothing lies within radius. The vertex can go in uv_relax's pinned list or be an end of a uv_path; refuses with no_uvs when the object is not unwrapped. Read-only.

- `at`: array of number; required; A UV point [u, v] (0 to 1, v up) to pick near.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `radius`: number; default 0.02; range 0 to 1; Largest UV distance from at to the picked corner.

Note: read-only.

## get_uvs

Read an unwrapped object's UV coordinates, one pair per triangle corner in index order. Returns object, revision (changes whenever the mesh does), corners (triangle corners, three per triangle) and uvs. With format base64 (default) uvs is a base64 string of little-endian f32 pairs u, v, so corners times 8 bytes; with format array it is a list of [u, v] pairs and is refused with bad_arguments above 200000 corners. The window uses it to draw a UV checker in the viewport. Refuses with no_uvs when the object is not unwrapped. Read-only.

- `format`: string (base64 | array); default "base64"; base64 gives little-endian f32 pairs u, v per triangle corner; array gives a list of [u, v] and is refused above 200000 corners.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: read-only.

## uv_path

Find the shortest chain of mesh edges (by 3D length) from one vertex to another. Give from and to as mesh vertex indices, for instance from uv_pick. With island [a number from get_uv_layout] only edges of that UV island are walked, so the path stays inside one island; without it any mesh edge may be used. Returns path (vertex indices from start to end), length (3D) and edges. The path feeds uv_cut and uv_straighten as their path. Refuses with no_path when the vertices are not joined (inside the island), bad_arguments for an index out of range or from equal to to, and no_uvs when the object is not unwrapped. Read-only.

- `closed`: boolean; default false; Accepted and ignored: from and to must differ, and a loop is made by repeating the first vertex at the end of the path given to uv_cut.
- `from`: integer; required; range 0 to inf; Mesh vertex index where the path starts.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island`: integer; range 0 to inf; An island's number as get_uv_layout numbers it. When given, only mesh edges with a triangle in that island are walked, so the path stays inside the island.
- `to`: integer; required; range 0 to inf; Mesh vertex index where the path ends; not the same as from.

Note: read-only.

## uv_transform

Move, turn or scale one UV island, chosen by a UV point on it (at) or its number from get_uv_layout: scale and rotate about its centre, then translate. Scale an island up to give its part of the model more texture resolution, then uv_pack. Clears baked maps. One undo step.

- `at`: array of number; A UV point [u, v] on the island to move (get_uv_layout lists island bounds).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island`: integer; range 0 to inf; The island's number from get_uv_layout, instead of at.
- `rotate`: number; range -360 to 360; Turn counter-clockwise by degrees about the island's centre.
- `scale`: number; range -inf to 100; Scale about the island's centre.
- `translate`: array of number; Move by [du, dv].

## uv_relax

Smooth an unwrapped object's UVs to reduce stretch. Each point moves toward the average of its neighbours for a number of passes (iterations, strength). Mode conformal weights neighbours by the cotangents of the 3D triangles so UV angles follow the 3D shape; smooth is a plain average. Island borders stay put (keep_border) and so do the vertices in pinned; give island [a vertex index] to relax only the island holding that vertex. Reports the angle distortion before and after (1 is none) and how many vertices moved. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island`: integer; range 0 to inf; A vertex index: relax only the island or islands that vertex belongs to.
- `iterations`: integer; default 30; range 1 to 500; Relaxation passes.
- `keep_border`: boolean; default true; Keep the points on an island's border (seams and open edges) where they are.
- `mode`: string (smooth | conformal); default "conformal"; smooth is a plain average over the mesh connectivity; conformal weights neighbours by the cotangents of the 3D triangles, which brings the UV angles toward the 3D shape.
- `pinned`: array of integer; Vertex indices whose UVs stay put.
- `strength`: number; default 0.5; range 0 to 1; How far each point moves toward the average of its neighbours on each pass.

## uv_straighten

Straighten a chain of mesh vertices (path, two or more vertex indices joined by mesh edges inside one UV island) into a straight line in UV space. Mode line spaces the points evenly by their 3D arc length on the segment from the first to the last point; axis snaps that segment to horizontal or vertical, whichever is closer, keeps the first point fixed and scales the length by the island's mean UV to 3D ratio. Then relax [passes, default 20] conformal passes let the island interior follow while the path and the island border stay put (0 skips it). Reports straightened (point count) and the angle distortion before and after (1 is none). Refuses with no_uvs, or bad_arguments for a path that is not a chain of edges, spans islands or has fewer than 2 points. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (line | axis); default "line"; line puts the path on the straight UV segment from its first to its last point; axis snaps that segment to horizontal or vertical, keeps the first point fixed and scales the length to the island's mean UV to 3D ratio.
- `path`: array of integer; required; Mesh vertex indices forming a chain of mesh edges inside one UV island, in order.
- `relax`: integer; default 20; range 0 to 500; Conformal relax passes afterwards, with the path and the island border held, so the island interior follows the straightened path.

## uv_pack

Pack an object's UV islands back into the unit square keeping their shapes, turns and relative sizes, after islands were moved or scaled. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## uv_density

Read the texel density of each UV island in pixels per world unit for a texture of a given size (texture, default 2048): the island's faces, density, UV area and surface area, plus the area-weighted mean, the lowest, the highest and their ratio (spread). A spread of 1 means every part of the model gets the same texture detail. Read-only; use uv_equalize to even it out.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `texture`: integer; default 2048; range 64 to 16384; Texture width and height in pixels that the density is measured for.

Note: read-only.

## uv_equalize

Scale each UV island about its centre so every island has the same texel density: target in pixels per world unit for a 2048 pixel texture, or the area-weighted mean when omitted. Packs the islands into the unit square afterwards unless pack is false, which keeps their sizes relative to each other but can change all densities by one factor. Returns the density mean, min, max and spread before and after. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `pack`: boolean; default true; Pack the islands into the unit square afterwards so they do not overlap. Packing keeps the islands' sizes relative to each other, so it can change all densities by the same factor.
- `target`: number; range 0 to inf; Density to give every island, in pixels per world unit for a 2048 pixel texture; the area-weighted mean of the islands when omitted.

## uv_sew

Join two UV islands into one along the mesh edges they share. Give island_a (stays put) and island_b (moves), numbered as get_uv_layout numbers them. Island_b is turned, scaled evenly and moved so its shared edges land on island_a's as closely as possible, then the corners on those edges are set exactly equal so the islands count as one. Refuses with no_shared_edges when the islands touch nowhere and with needs_mirror when joining would need one island flipped. Returns welded (corners set equal), shared_edges and the island count before and after. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `island_a`: integer; required; range 0 to inf; The island that stays where it is, by its number from get_uv_layout.
- `island_b`: integer; required; range 0 to inf; The island that is turned, scaled and moved onto island_a, by its number from get_uv_layout.

## uv_cut

Turn a run of mesh edges into a UV seam. Give path as mesh vertex indices where each neighbouring pair is a mesh edge (repeat the first vertex at the end for a closed loop). The corners on the right of the walking direction, seen from outside, come loose from the other side along the path. A closed loop splits the island in two and an open cut leaves the island whole but slit along the path. With separate true each loose piece is moved away from the rest by distance in UV units so the cut can be seen; false leaves it in place with a hairline gap. Refuses a path that is not mesh edges, and a path that separates nothing (an open cut of two vertices). Returns cut_edges and the island count before and after. Clears baked maps. One undo step.

- `distance`: number; default 0.02; range 0.0005 to 0.5; How far a loose piece moves, in UV units, when separate is true.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `path`: array of integer; required; Mesh vertex indices along the cut; each consecutive pair must be a mesh edge. Repeat the first vertex at the end for a closed loop. The side to the right of the walking direction (seen from outside) is the one that comes loose.
- `separate`: boolean; default true; Move each piece that comes loose away from the rest of its island so the cut is visible; false leaves the pieces in place with a hairline gap.

## uv_tiles

List the UDIM tiles an unwrapped object's UV islands sit in. A tile is numbered 1001 + floor(u) + 10 * floor(v) for u from 0 to 10 and v from 0 up, and an island belongs to the tile holding the centre of its UV bounding box. Returns tiles (tile, u, v, the island numbers, faces and coverage, the share of the tile's area covered by UV triangles), crossing (islands whose UVs span more than one tile) and outside (islands with a centre at u below 0, u of 10 or more, or v below 0). Refuses with no_uvs when the object is not unwrapped. Read-only.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: read-only.

## uv_to_tile

Move UV islands into a UDIM tile (tile, 1001 to 1100). Each chosen island (islands, numbered as get_uv_layout and uv_tiles number them; every island when omitted) moves by a whole number of tiles so its centre lands in the tile, keeping its position inside its tile. Returns moved (islands that actually shifted), the island count and the object summary. Refuses with no_uvs when the object is not unwrapped. Clears baked maps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `islands`: array of integer; Island numbers from get_uv_layout or uv_tiles; every island when omitted.
- `tile`: integer; required; range 1001 to 1100; The UDIM tile to move the islands into (1001 is u 0 to 1, v 0 to 1; 1002 is the next tile along u; 1011 starts the next row).

## uv_pack_udim

Spread UV islands over UDIM tiles and pack each tile's islands into its tile, keeping their shapes, turns and relative sizes within a tile. By group (the default) gives each face group one tile, in ascending group order, and an island goes to the group most of its faces belong to; by island shares the islands out over tiles (tiles, or 0 for enough that each holds about the UV area of the largest island) balancing UV area, largest first. Tiles start at start (default 1001), run along u and wrap to the next row after ten. Returns tiles (tile, island count, coverage) and the island total. Refuses with no_uvs, with no_groups for by group on an object without face groups, and with bad_arguments when the tiles would pass 1100. Clears baked maps. One undo step.

- `by`: string (group | island); default "group"; group gives each face group its own tile (an island goes to the group most of its faces belong to; tiles follow ascending group number); island spreads the islands over tiles, balancing UV area.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `start`: integer; default 1001; range 1001 to 1100; The first tile number; tiles go along u and wrap to the next row after ten.
- `tiles`: integer; default 0; range 0 to 100; With by island: how many tiles to use; 0 picks enough that each holds about the UV area of the largest island.

## bake_maps

Bake an unwrapped object's maps: colour and roughness-metal from paint, a tangent-space normal map and a 32-bit displacement map from the detail of its highest subdivision level (or another object with source_id), by casting along each texel's normal. The maps go into GLB export with UVs and tangents, and into PNG and EXR files when path is given. With tile (1001 to 1100) only that UDIM tile is baked, as if it were the unit square. With udim true every tile that holds UV islands (see uv_tiles) is baked and kept on the object, and written in the Mari naming, NAME_color.1001.png and so on, when path is given; the reply lists tiles. GLB and glTF export then writes one primitive and one material per tile, each with that tile's maps and its UVs moved into 0 to 1; triangles in tiles without maps keep the object's ordinary material. The object's own single map set is the maps of tile 1001 (or of the given tile, or of the first tile), and covered and hit describe that tile. A plain or single-tile bake drops the per-tile maps. Typical flow: multires_set_level 0, uv_unwrap, bake_maps, export_mesh to .glb.

- `id`: integer; range 1 to inf; The object to bake onto (it needs UVs from uv_unwrap); the active object when omitted.
- `path`: string; A folder to also write NAME_color.png, NAME_roughness_metal.png, NAME_normal.png and NAME_displacement.exr into (NAME_color.1001.png and so on when tile or udim is set). Optional, also with udim.
- `size`: integer (256 | 512 | 1024 | 2048 | 4096); default 1024; Texture width and height in pixels.
- `source_id`: integer; range 1 to inf; Bake detail from this object (a high-resolution sculpt) instead; by default the object's highest subdivision level, or the object itself.
- `tile`: integer; range 1001 to 1100; Bake only this UDIM tile: the UVs are shifted by minus the tile's offset so the tile fills the texture, and texels outside the tile are left uncovered.
- `udim`: boolean; Bake every UDIM tile that holds UV islands (as uv_tiles lists them; on when omitted and the UVs lie in more tiles than 1001), one set of maps per tile, written as NAME_color.1001.png, NAME_roughness_metal.1001.png, NAME_normal.1001.png, NAME_displacement.1001.exr (and NAME_emissive.1001.png when it glows) when path is given. Every baked tile is also kept on the object, so GLB and glTF export gives one primitive and one material per tile with that tile's maps. Not together with tile.

Note: removes or replaces (undoable).

## mask_invert

Invert the mask of an object (the active one when id is omitted).

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: in the window: Mod+I.

## mask_clear

Remove the mask from an object so every vertex can be sculpted.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: in the window: Mod+Shift+A.

## mask_blur

Soften the mask's edge by averaging each vertex with its neighbours once.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## mask_sharpen

Harden the mask's edge by pushing values away from one half.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## mask_cavity

Mask by curvature: creases and hollows (mode cavity) or ridges and peaks (mode peaks), with thresholds taken from the object's own range, so it suits both soft and detailed sculpts. Use it to paint grime into crevices, hold detail while smoothing, or sharpen ridges. One undo step.

- `contrast`: number; default 0.5; range 0 to 1; 0 masks broad curvature softly, 1 only the sharpest creases or ridges.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (cavity | peaks); default "cavity"; cavity masks creases and hollows; peaks masks ridges and raised edges.
- `op`: string (replace | add | subtract | intersect); default "replace"; How the new mask meets the current one: replace it, add (keep the larger), subtract, or intersect (keep the smaller).

## mask_by_color

Mask the vertices painted near a colour (within tolerance, soft-edged): sculpt or paint just the areas of one colour. Needs vertex paint. One undo step.

- `color`: ['string', 'array']; required; The painted colour to mask: #rrggbb or [r, g, b] from 0 to 1.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `op`: string (replace | add | subtract | intersect); default "replace"; How the new mask meets the current one: replace it, add (keep the larger), subtract, or intersect (keep the smaller).
- `tolerance`: number; default 0.15; range 0.001 to 1; How far a colour may differ (0 to 1 across the colour cube) and still be masked; the edge is soft over the last half.

## mask_grow

Grow the mask outward by rings of edges, or shrink it with negative steps. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `steps`: integer; default 1; range -50 to 50; Rings of edges to grow the mask by; negative shrinks it.

## mask_topology

Mask outward from a point by distance measured along the surface, not through space: a finger is masked without the finger beside it, an eyelid without the eye. Fades out toward the reach unless falloff is false. One undo step.

- `distance`: number; required; range -inf to 10000; How far to reach, measured along the surface's edges (not straight through space), in world units.
- `falloff`: boolean; default true; Fade the mask out toward the reach; false masks the whole reach fully.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `op`: string (replace | add | subtract | intersect); default "replace"; How the new mask meets the current one: replace it, add (keep the larger), subtract, or intersect (keep the smaller).
- `point`: array of number; required; Where to start, in object space; the nearest vertex is used.

## mask_shape

Mask everything inside a box, ellipse, lasso, polygon, curve (closed smooth spline through control points), path (open polyline thickened by stroke_width pixels) or line (left half-plane, y down) drawn on a view, with flip to take the complement, through the whole object (back faces too). Points are in the coordinates of the get_view picture for the same view, width and height, so you can look with get_view and then mask what you see. Adds to the mask by default. One undo step.

- `flip`: boolean; default false; Invert the inside test of any shape: everything the shape does not cover is taken.
- `height`: integer; default 640; range 1 to 8192
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `op`: string (replace | add | subtract | intersect); default "add"; How the new mask meets the current one: replace it, add (keep the larger), subtract, or intersect (keep the smaller).
- `pitch`: number; range -90 to 90; Degrees; overrides view, as in get_view.
- `points`: array of array; required; Picture coordinates as [x, y], x from 0 (left) to 1 (right), y from 0 (top) to 1 (bottom), in the picture get_view returns for the same view, width and height.
- `shape`: string (box | ellipse | lasso | polygon | curve | path | line); default "box"; box and ellipse take two corner points; lasso and polygon take the outline (polygon is clicked corners), three points or more; curve takes three or more control points of a closed smooth outline (a Catmull-Rom spline through them); path takes an open polyline of two points or more and is inside within stroke_width / 2 pixels of it; line takes two points and is inside the half-plane on the left of the direction from point 0 to point 1 in picture coordinates with y down (travelling right, the inside is above the line on screen).
- `stroke_width`: number; default 20; range -inf to 8192; path only: the stroke's full width in screen pixels of the width by height picture.
- `view`: string (three_quarter | front | back | right | left | top | bottom); default "front"; The get_view camera the points refer to (framing every visible object, as get_view does by default).
- `view_proj`: array of number; Instead of a view: a column-major view-projection matrix (the window's camera); the points are then that view's picture coordinates.
- `width`: integer; default 640; range 1 to 8192; The picture's width, for its aspect; as in get_view.
- `yaw`: number; range -360 to 360; Degrees; overrides view, as in get_view.

## group_from_mask

Make the masked faces a new face group. Face groups divide a mesh into named regions (a head's eyes, lips and ears; a robot's panels) to mask, hide or isolate in one step. Groups survive strokes, masks and subdivision levels; remesh, booleans and dynamic topology drop them. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## group_from_outline

Slice Curve: put the faces inside a screen-space outline into a face group (a new one, or `group`), so a face group can be cut along a curve drawn on a view. A face is inside when the middle of the face falls inside the outline; the others keep their groups, and a mesh without groups starts with every face in group 0. Shape is lasso or polygon (the outline, three points or more), curve (a closed smooth spline through three or more control points), path (an open polyline thickened by stroke_width pixels), line (the left half-plane, y down), or box or ellipse (two corners); flip takes the complement. Points are in the coordinates of the get_view picture for the same view, width and height, or give view_proj for the window's camera. With front_only true only faces turned toward the camera are taken, otherwise the outline goes through the whole object. Returns the group number used and how many faces went in; refuses with nothing_inside when no face is inside. One undo step.

- `flip`: boolean; default false; Invert the inside test of any shape.
- `front_only`: boolean; default false; Take only faces that face the camera; false takes every face inside the outline, through the whole object.
- `group`: integer; range 0 to inf; The group number to give the faces; one above the highest existing group when omitted.
- `height`: integer; default 640; range 1 to 8192
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `pitch`: number; range -90 to 90; Degrees; overrides view, as in get_view.
- `points`: array of array; required; The outline in picture coordinates as [x, y], x from 0 (left) to 1 (right), y from 0 (top) to 1 (bottom), in the picture get_view returns for the same view, width and height.
- `shape`: string (box | ellipse | lasso | polygon | curve | path | line); default "lasso"; box and ellipse take two corner points; lasso and polygon take the outline (polygon is clicked corners), three points or more; curve takes three or more control points of a closed smooth outline; path takes an open polyline and is inside within stroke_width / 2 pixels of it; line takes two points and is inside the half-plane on the left of the direction from point 0 to point 1 in picture coordinates with y down (travelling right, the inside is above the line on screen).
- `stroke_width`: number; default 20; range -inf to 8192; path only: the stroke's full width in screen pixels of the width by height picture.
- `view`: string (three_quarter | front | back | right | left | top | bottom); default "front"; The get_view camera the points refer to (framing every visible object, as get_view does by default).
- `view_proj`: array of number; Instead of a view: a column-major view-projection matrix (the window's camera); the points are then that view's picture coordinates.
- `width`: integer; default 640; range 1 to 8192; The picture's width, for its aspect; as in get_view.
- `yaw`: number; range -360 to 360; Degrees; overrides view, as in get_view.

## group_paint

Group brush: paint the faces along a stroke into one face group (a new one, or `group`), as one undo step. points are [x, y, z] on the surface (pick gives them) and radius the brush's reach in world units. Use it to mark an eyelid, a panel or a seam by hand where group_auto's angle, parts, paint and uv rules do not fit.

- `group`: integer; range 0 to inf; Paint this existing group number; a new group when omitted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `points`: array of array; required; The stroke over the surface as [x, y, z] points (pick gives them), in order.
- `radius`: number; required; range -inf to 1000; The brush radius in world units; faces whose middle lies within it of the stroke are painted.

## group_auto

Replace an object's face groups with automatic ones: by angle (a new group wherever neighbouring faces turn by more than the angle, so a cube gets six) or by parts (each loose piece its own group), by paint (connected faces of one painted colour) or by uv (each UV island). One undo step.

- `angle`: number; default 30; range 1 to 179
- `by`: string (angle | parts | paint | uv); default "angle"; angle starts a new group wherever neighbouring faces turn by more than `angle` degrees (the planes of a hard-surface model, the sides of a cube); parts gives each loose piece its own group; paint groups connected faces of one painted colour (within `tolerance`); uv gives each UV island its own group (from the object's UVs, or an automatic unwrap when it has none).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `tolerance`: number; default 0.12; range 0.001 to 1; paint: how far apart two colours (0 to 1 per channel) may be and still share a group.

## group_clear

Remove an object's face groups. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## mask_by_group

Mask one face group, named by number or by a point on it (get_scene reports how many groups an object has). Combines with the current mask by op. One undo step.

- `group`: integer; range 0 to inf; The face group to mask.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `op`: string (replace | add | subtract | intersect); default "replace"
- `point`: array of number; Or: mask the group of the face nearest this point.

## hide_faces

Hide, show or isolate faces chosen by face group or by the mask, invert what is hidden, or show all. Hidden faces are not drawn, cannot be hit by a stroke or a pick, and the vertices inside them do not move, so you can work on what is behind them. One undo step.

- `action`: string (hide | show | isolate | invert | show_all); required; hide or show the chosen faces, isolate them (hide the rest), invert what is hidden, or show every face.
- `by`: string (group | mask); default "group"; Choose faces by face group (group or point) or by the mask (faces whose corners are at least half masked).
- `group`: integer; range 0 to inf
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `point`: array of number; Choose the group of the face nearest this point.

## hide_shape

Hide (or with show true, show) the faces whose centre falls inside a shape drawn on a view, through the whole object. Takes the shape arguments of mask_shape (box, ellipse, lasso, polygon, curve, path, line, flip) and the same projection, but no op. Refuses with nothing_inside when no face is inside and with all_hidden when every face would be hidden. One undo step.

- `flip`: boolean; default false; Invert the inside test of any shape: everything the shape does not cover is taken.
- `height`: integer; default 640; range 1 to 8192
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `pitch`: number; range -90 to 90; Degrees; overrides view, as in get_view.
- `points`: array of array; required; Picture coordinates as [x, y], x from 0 (left) to 1 (right), y from 0 (top) to 1 (bottom), in the picture get_view returns for the same view, width and height.
- `shape`: string (box | ellipse | lasso | polygon | curve | path | line); default "box"; box and ellipse take two corner points; lasso and polygon take the outline (polygon is clicked corners), three points or more; curve takes three or more control points of a closed smooth outline (a Catmull-Rom spline through them); path takes an open polyline of two points or more and is inside within stroke_width / 2 pixels of it; line takes two points and is inside the half-plane on the left of the direction from point 0 to point 1 in picture coordinates with y down (travelling right, the inside is above the line on screen).
- `show`: boolean; default false; Show the faces inside the shape again instead of hiding them.
- `stroke_width`: number; default 20; range -inf to 8192; path only: the stroke's full width in screen pixels of the width by height picture.
- `view`: string (three_quarter | front | back | right | left | top | bottom); default "front"; The get_view camera the points refer to (framing every visible object, as get_view does by default).
- `view_proj`: array of number; Instead of a view: a column-major view-projection matrix (the window's camera); the points are then that view's picture coordinates.
- `width`: integer; default 640; range 1 to 8192; The picture's width, for its aspect; as in get_view.
- `yaw`: number; range -360 to 360; Degrees; overrides view, as in get_view.

## split_shape

Move the faces whose centre falls inside a shape drawn on a view into a new object named after the original plus ' split', leaving the rest in place. No remesh: the cut edge is open on both pieces unless close is true, which fills the holes on both. Takes the shape arguments of mask_shape (box, ellipse, lasso, polygon, curve, path, line, flip) and the same projection, but no op. Refuses when nothing or everything is inside. One undo step.

- `close`: boolean; default false; Fill the holes along the cut on both pieces; false leaves the cut edge open.
- `flip`: boolean; default false; Invert the inside test of any shape: everything the shape does not cover is taken.
- `height`: integer; default 640; range 1 to 8192
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `pitch`: number; range -90 to 90; Degrees; overrides view, as in get_view.
- `points`: array of array; required; Picture coordinates as [x, y], x from 0 (left) to 1 (right), y from 0 (top) to 1 (bottom), in the picture get_view returns for the same view, width and height.
- `shape`: string (box | ellipse | lasso | polygon | curve | path | line); default "box"; box and ellipse take two corner points; lasso and polygon take the outline (polygon is clicked corners), three points or more; curve takes three or more control points of a closed smooth outline (a Catmull-Rom spline through them); path takes an open polyline of two points or more and is inside within stroke_width / 2 pixels of it; line takes two points and is inside the half-plane on the left of the direction from point 0 to point 1 in picture coordinates with y down (travelling right, the inside is above the line on screen).
- `stroke_width`: number; default 20; range -inf to 8192; path only: the stroke's full width in screen pixels of the width by height picture.
- `view`: string (three_quarter | front | back | right | left | top | bottom); default "front"; The get_view camera the points refer to (framing every visible object, as get_view does by default).
- `view_proj`: array of number; Instead of a view: a column-major view-projection matrix (the window's camera); the points are then that view's picture coordinates.
- `width`: integer; default 640; range 1 to 8192; The picture's width, for its aspect; as in get_view.
- `yaw`: number; range -360 to 360; Degrees; overrides view, as in get_view.

## subdivide

Subdivide an object's mesh, each level multiplying the triangles by four (Loop subdivision, which rounds the shape; smooth false splits flat). The mask carries over. This replaces the mesh in one step; multires_divide keeps the lower levels to step back to.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `levels`: integer; default 1; range 1 to 4; Each level multiplies the triangles by four.
- `sharp_border`: boolean; default false; Keep open borders where they are while the rest smooths (a plane keeps its corners, a cut shell its rim).
- `smooth`: boolean; default true; Loop subdivision (smooths the shape); false splits flat.

## remesh_voxel

Rebuild an object as an even, closed mesh by sampling its surface on a voxel grid (Voxel Remesh). Fixes stretched triangles after heavy grab or inflate strokes and merges intersecting parts. resolution is voxels along the longest side. The mask is cleared.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `keep_sharp`: number; default 0; range 0 to 180; Keep hard edges and corners, in degrees; 0 is off. Where the original's faces near a new point turn by more than this, the point moves onto the edge or corner they make (the best fit to their planes), so a cube stays a cube instead of rounding by a voxel. 30 suits most hard-surface parts.
- `resolution`: integer; default 128; range 8 to 320; Voxels along the object's longest side; higher keeps more detail and makes more triangles.
- `thicken`: number; default 0; range 0 to 100; Thicken thin parts, in percent: at 100 every part comes out at least a voxel thick, so sheets and strands thinner than a voxel survive the remesh; the rest of the surface moves out by up to half a voxel.

Note: in the window: Mod+R.

## decimate

Reduce an object's triangle count while keeping its shape (quadric error edge collapse), by ratio or to a target count; borders are kept by default. preserve_paint carries paint exactly and keeps colour boundaries crisp; preserve_groups keeps face groups and their borders; preserve_uvs keeps UVs and a painted texture (seam vertices stay). Hidden faces stay hidden. With groups or seams kept the target may not be reached (triangles gives the count reached). The mask is cleared.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `preserve_borders`: boolean; default true
- `preserve_groups`: boolean; default false; Keep face groups on the faces that remain and hold the borders between groups in place, as open borders are held.
- `preserve_paint`: boolean; default false; Carry each kept vertex's paint exactly and collapse edges across a colour change last, so painted boundaries stay crisp (without it the paint is transferred from the old surface afterwards).
- `preserve_uvs`: boolean; default false; Keep UVs (and so a painted texture): vertices on a UV seam do not move, the rest carry their UV to where they collapse. Without it UVs and textures are dropped.
- `ratio`: number; default 0.5; range -inf to 1; Fraction of triangles to keep.
- `triangles`: integer; range 4 to inf; Target triangle count; overrides ratio.

## fill_holes

Close every open boundary loop of an object with a fan of triangles. Reports how many holes were filled.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## mesh_check

Report an object's vertex, triangle and edge counts, open boundary edges, non-manifold edges and whether it is watertight (needed for printing and booleans).

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: read-only.

## quad_remesh

Rebuild an object as an even, quad-dominant mesh near a target face count: quads from a voxel grid, relaxed along the original surface. OBJ export writes them as quads. The grid makes edge flow follow the axes rather than the form (no guide curves). One undo step; the mask is cleared, paint is carried over.

- `faces`: integer; default 4000; range 100 to 400000; Target number of quads.
- `guides`: array of array; Guide curves as lists of [x, y, z] points or objects {p, sharp, round} (smoothed through catmull_rom, corners respected; drawn with the Curve stroke tool, or along a limb): the quads' edge loops are turned to run along their mean direction, as Quad Remesh guide curves steer it. Without guides the grid follows the world axes.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `relax`: integer; default 6; range 0 to 30; Smoothing passes that even out the quads while staying on the original surface.

## field_remesh

Rebuild an object as all quads whose edge loops follow its form: a smoothed direction field (four-way, like Instant Meshes) runs along the curvature and the hard edges, a position field lays a lattice on it, and the lattice is read off as polygons split into quads. Hard edges above hard_angle keep their loops; guides (curves on the surface) make loops run along them; density_from_paint reads red as finer and blue as coarser. Small gaps near the field's singular points are closed on watertight objects (pinched ones too); open_edges in the reply counts any left. Slower than quad_remesh. One undo step; the mask is cleared, paint is carried over.

- `density_from_paint`: boolean; default false; Read the paint as a density map: red areas get smaller quads (down to half size), blue ones larger (up to double), white stays even.
- `faces`: integer; default 2000; range 100 to 200000; Target number of quads (the result lands near it, more where the form is busy).
- `guides`: array of array; Guide curves on or near the surface, as lists of [x, y, z] points or objects {p, sharp, round} (smoothed through catmull_rom, corners respected; drawn with the Curve stroke tool): edge loops run along each one where it passes, and the field blends between the guides and the hard edges elsewhere, as Quad Remesh guide curves steer it.
- `hard_angle`: number; default 40; range 1 to 180; Edges whose faces meet at more than this many degrees are hard: the edge loops run along them (a cube's edges, a cylinder's rims). 180 turns hard edges off.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `iterations`: integer; default 40; range 4 to 200; Smoothing passes of the direction and position fields; more gives longer, straighter loops and takes longer.

## project_detail

Move an object's vertices along their normals onto another object's surface (within distance), carrying its detail over: for example from an old sculpt onto a quad-remeshed or subdivided copy. Masked vertices are held. One undo step.

- `distance`: number; range 0 to inf; Furthest a vertex may move, in world units; 5 percent of the object's size when omitted.
- `id`: integer; range 1 to inf; The object to move; the active object when omitted.
- `source_id`: integer; required; range 1 to inf; The object whose surface detail is taken.
- `strength`: number; default 1; range 0 to 1

## extract_mask

Make a new closed object from the masked part of an object. mode shell (default) thickens the patch outward along its normals for clothing, armour or straps; balloon pushes a copy of the patch out into a rounded dome (full thickness in the middle, none at the border); extrude moves the patch straight along its average normal with side walls; splat is a shell with a flat back on the patch's average plane; project flattens the patch onto the plane perpendicular to direction and extrudes it, a flat badge in the mask's outline. The original is unchanged.

- `direction`: array of number; project only: the projection direction as [x, y, z], not zero; the patch's average normal when omitted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `mode`: string (shell | balloon | extrude | splat | project); default "shell"; shell: the patch and a copy offset outward along the normals, joined at the border. balloon: a copy of the patch pushed out along the normals by thickness times a dome profile (1 in the middle, 0 at the border, from the distance along the surface to the border), welded to the original border, with the unmoved patch as the back. extrude: the patch moved straight along its area-weighted average normal by thickness, with side walls. splat: like shell, but the back is flat, on the plane perpendicular to the patch's average normal touching its lowest point (shell is already outward-only with its back on the surface), and the front is the surface offset by thickness. project: the patch flattened onto the plane through its centroid perpendicular to direction, then extruded by thickness along it, a flat badge in the mask's outline.
- `thickness`: number; range -10000 to 10000; Thickness in world units (a shell's offset along the surface normal, a balloon's dome height, an extrusion's or badge's depth); 2 percent of the object's size when omitted. Negative grows the other way.

## extrude_mask

Push the masked faces out along their normals (or in, with a negative distance), joining them to the rest with new side faces. The mesh stays closed. One undo step.

- `distance`: number; range -10000 to 10000; How far the masked faces move along their normals, in world units; 3 percent of the object's size when omitted. Negative pushes in.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## inset_mask

Pull the border of the masked faces inward to make a rim of new faces, optionally pushing the inset area by depth (a panel, socket or button). One undo step.

- `amount`: number; default 0.3; range 0 to 1; How far the masked area's border pulls inward, as a fraction of the border faces.
- `depth`: number; default 0; range -10000 to 10000; Also move the inset faces along their normals by this much.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## multires_divide

Add subdivision levels on top of an object (Loop subdivision, each level four times the triangles) and keep the lower levels, so you can block out on a low level and detail on a high one. The object must be at its highest level. Objects with levels refuse dyntopo, remesh, decimate, subdivide and fill holes until the levels are deleted.

- `count`: integer; default 1; range 1 to 4; Levels to add; each multiplies the triangles by four.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `smooth`: boolean; default true; Loop subdivision (smooths the shape); false splits flat.

Note: in the window: Mod+D.

## multires_set_level

Move an object to another subdivision level by number or one step up or down. Changes made on a lower level carry up to the higher levels with their detail kept; the mask carries both ways.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `level`: integer; range 0 to inf; The level to sculpt on, 0 being the lowest; get_scene reports level and levels.
- `step`: string (up | down); One level higher or lower instead of a level number.

Note: in the window: D, Shift+D.

## multires_delete_higher

Delete the subdivision levels above the current one. Undoable.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: removes or replaces (undoable).

## multires_delete_lower

Delete the subdivision levels below the current one, making it the base. Deleting both lower and higher levels leaves a plain mesh that dyntopo and remeshing accept. Undoable.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: removes or replaces (undoable).

## multires_reconstruct

Rebuild one subdivision level below the lowest one, for a mesh with the regular one-to-four structure of a subdivided mesh (one made by subdivide, or left after multires_delete_lower). Repeat to rebuild more. Refuses with not_subdivided for other meshes (remeshed, decimated, sculpted with dyntopo or imported irregular meshes). Undoable.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## duplicate_object

Copy an object's current mesh and mask into a new object, optionally moved by an offset. Subdivision levels and layers are not copied.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `offset`: array of number; Move the copy by this much; default none.

## rename_object

Give an object a new name.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string; required

## transform_object

Move, rotate (degrees about x, y, z) and scale an object's vertices around its bounds centre. Masked vertices stay put in proportion to the mask, so a mask works as topology masking. A negative scale mirrors, the faces still facing out; an object with levels must stand at its highest one, and a Character must be detached first. One undo step.

- `id`: integer; range 1 to inf; Object or group id; the active object when omitted. Everything under it in the hierarchy moves with it, whole; a group turns and scales about the centre of what is under it.
- `pivot`: array of number; Turn and scale about this world point instead of the bounds centre (the transform gizmo's picked pivot or the world origin).
- `rotate`: array of number; Degrees about x, y and z (applied in that order) around the object's bounds centre.
- `scale`: ['number', 'array']; A factor or [x, y, z] factors around the bounds centre.
- `translate`: array of number; World offset.

## deform_object

Bend, twist or taper an object along an axis of its bounds. Masked vertices are held in proportion to the mask. One undo step.

- `amount`: number; range -2 to 2; Taper: change in width from one end to the other (0.5 is half again wider at the positive end).
- `angle`: number; range -720 to 720; Bend and twist: total degrees across the object's length.
- `axis`: string (x | y | z); default "y"; The axis the deformation runs along, over the object's bounds.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `kind`: string (bend | twist | taper); required
- `toward`: string (x | y | z); default "x"; Bend only: the direction the axis curves toward.

## warp_along_curve

Bend an object along a curve: its long axis (or the given axis) is laid onto the curve's arc length and each cross-section is carried along the curve with a twist-free frame, so a straight bar becomes a tail, a horn or a ring. stretch fits the object's length to the whole curve. Curve points use the same formats as sample_curve (sharp corners and fillets respected). Masked vertices are held in proportion to the mask. One undo step.

- `axis`: string (x | y | z); The object's axis that runs along the curve; its longest side when omitted.
- `closed`: boolean; default false
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `interp`: string (catmull_rom | bspline | linear); default "catmull_rom"
- `points`: array of value; required; The curve to follow, in the same point formats as sample_curve (sharp and round respected).
- `stretch`: boolean; default true; Fit the object's length to the curve's full length. Off keeps the object's length (in world units) from the curve's start, running on straight past the end.
- `twist`: number; default 0; range -36000 to 36000; Extra roll about the curve in degrees, spread over its length.

## lattice_deform

Reshape an object with a lattice: a box of control points around its bounds (2 to 6 per axis, 3 by default); move some of them and the surface follows smoothly (free-form deformation), held by the mask. Good for broad proportion changes: widen a jaw, push a skull back, bulge a belly, squash a whole prop. One undo step; the reply gives the lattice's box.

- `divisions`: array of integer; default [3, 3, 3]; Control points along x, y and z. Point [i, j, k] starts at min + (i / (nx - 1), j / (ny - 1), k / (nz - 1)) * size of the object's bounds grown by 2 percent of their largest side.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `moves`: array of object; required

## merge_objects

Join several objects into the first one's mesh (the parts stay separate shells; use boolean union to fuse them).

- `ids`: array of integer; required; Objects to join into the first one, which keeps its name.

## split_parts

Split an object into one object per connected part of its mesh, or with by groups one object per face group (split by groups). One undo step.

- `by`: string (parts | groups); default "parts"; parts: one object per connected part of the mesh. groups: one object per face group (split by groups), each keeping its group, paint and UVs.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## array_object

Repeat an object in a line (offset per copy) or around an axis (radial, evenly over 360 degrees or over an angle): fence posts, teeth, petals, gear teeth, spines. Copies become separate objects, or one merged object with merge. They are copies, not live instances: editing the original later does not change them. Also along a curve (curve mode with points). scale_start and scale_end ramp a uniform scale from the first copy to the last, and jitter adds a repeatable random offset, turn and scale to each copy from a seed (position in world units, rotation in degrees, scale as a fraction); both are refused in mirror mode, and linked copies keep the ramp and jitter.

- `align`: boolean; default true; Curve: turn each copy so the original's +x follows the path.
- `angle`: number; default 360; range -360 to 360; Radial: the total turn in degrees; 360 spaces the copies evenly around the full circle.
- `axis`: string (x | y | z); default "y"; Radial: the axis the copies turn around (through center).
- `center`: array of number; Radial: the point the axis passes through; the world origin when omitted.
- `closed`: boolean; default false; Curve: loop the path back to its first point.
- `count`: integer; default 4; range 2 to 200; Copies in all, the original included.
- `id`: integer; range 1 to inf; The object to repeat; the active object when omitted.
- `interp`: string (catmull_rom | bspline | linear); default "catmull_rom"; Curve: how the path runs between points.
- `jitter`: object; Deterministic random variation per copy (the original is untouched); the same seed gives the same result. Not allowed with mirror.; fields position, rotation, scale, seed
- `linked`: boolean; default false; Linked copies (instances) follow the original: sculpt, paint or remesh it and every copy updates after the change. Moving a copy or the original whole keeps the link; changing a copy's shape directly unlinks it.
- `merge`: boolean; default false; Join the copies with the original into one object instead of adding separate objects.
- `mode`: string (linear | radial | mirror | curve); default "linear"; linear and radial repeat count copies; mirror adds one copy reflected across the plane square to axis through center; curve places count copies evenly along points.
- `offset`: array of number; Linear: the step from one copy to the next, in world units; one bounds width along x when omitted.
- `points`: array of value; Curve: the path, as [x, y, z] points or objects {p, sharp, round} (corners and fillets as in sample_curve); each copy's bounds centre sits on it.
- `scale_end`: number; default 1; range 0.01 to 100; Uniform scale of the last copy; copies in between ramp linearly. Not allowed with mirror.
- `scale_start`: number; default 1; range 0.01 to 100; Uniform scale of the first copy in the ramp (about the original's bounds centre). Not allowed with mirror.

## instance_object

Duplicate an object as an instance: modelling changes to the original (sculpt, paint, remesh, divide) are made to every instance, while each keeps its own place, so moving, turning or scaling one leaves the others. Optionally moved by an offset. Editing an instance itself makes it a unique shape. Made active. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted. The object to make an instance of; an instance of an instance links to the same original.
- `offset`: array of number; Only for instance_object: move the new instance by this much; default none.

## uninstance_object

Make an instance a unique shape (Un-instance): it keeps its mesh and no longer follows the original. Refuses with not_instance for an object that is not one. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted. The linked copy to make a unique shape.
- `offset`: array of number; Only for instance_object: move the new instance by this much; default none.

## sync_instance_children

Give every instance of a shape the same children (Sync Instances): the objects under the chosen instance are the pattern, and each other instance of the same original (the original included) gets a linked copy of each pattern child it lacks, placed as the pattern sits on the chosen one and hung in the same tree. Children an instance already has, or a copy linked to the same original, stay. Refuses with no_instances or no_children. Returns added. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted. Any instance of the shape (or its original): its children are the hierarchy every other instance gets.
- `offset`: array of number; Only for instance_object: move the new instance by this much; default none.

## repeat_object

Nested repeaters on an object, as a repeater stack: 1 to 4 steps, the first innermost, each repeating the whole set the steps before it made, so the copy counts multiply (at most 2048). A step is a line (count, offset between copies), radial (count, axis, total angle, centre), mirror (axis, plane offset; the reflected copy has its winding flipped so normals stay outward) or curve (points, count, align; copies evenly by arc length along the path). Any step can carry randomize (position in units, rotation in degrees, scale as a fraction) for each copy it creates, from a seed. validate merge (default) joins every copy into one new object and removes the source; separate makes one object per copy and keeps the source; linked does the same and the copies follow the source when it changes; preview changes nothing and only returns the transforms. One undo step; the reply gives the copy count, the new object ids, the first 64 transforms (position, rotation in Euler degrees, scale and the matrix) and a scene summary.

- `id`: integer; range 1 to inf; The source object to repeat; the active object when omitted.
- `seed`: integer; default 1; The random seed for every randomize.
- `steps`: array of object; required; The repeaters as an ordered stack, the first innermost: step 2 repeats the whole set step 1 made, and so on, so the copy counts multiply (at most 2048 in all, the source included).
- `validate`: string (merge | separate | linked | preview); default "merge"; merge: all copies, the source included, become one new object and the source is removed. separate: each copy is a new object and the source stays. linked: like separate, and the copies follow the source when it changes. preview: nothing changes; the reply only gives the transforms.

## scatter_on_surface

Scatter copies of an object over the surface of another: pebbles on a hill, scales, thorns, moss, studs. Points are drawn uniformly by triangle area from a seed, with the normal interpolated from the vertex normals; align normal stands each copy's +Y on the surface normal and up keeps it upright, with a random spin about that axis, a random scale between scale_min and scale_max and an offset along the normal. min_distance keeps copies apart by rejection sampling with a bounded number of tries, and the reply says how many were placed against how many were asked for. mask_only places only where the target's mask is set. validate merge (default) makes one new object and leaves the source and target alone; separate makes one object per copy; linked does the same and the copies follow the source; preview changes nothing and only returns the transforms. One undo step; the reply gives placed, requested, the new object ids and the first 64 transforms.

- `align`: string (normal | up); default "normal"; normal turns each copy so its +Y follows the surface normal; up keeps it upright.
- `count`: integer; default 100; range 1 to 2048; Copies to place; fewer are placed when min_distance leaves no room, and the reply says how many.
- `id`: integer; range 1 to inf; The source object to scatter; the active object when omitted.
- `mask_only`: boolean; default false; Place only where the target's mask is set (the mask interpolated at the sample is at least 0.5); refused when the target has no masked vertex.
- `min_distance`: number; default 0; range 0 to inf; The least distance between two copies' surface points, in world units; found by rejection sampling with a bounded number of tries.
- `offset`: number; default 0; How far each copy's bounds centre sits off the surface along the normal, in world units.
- `scale_max`: number; default 1; range 0.01 to 100; Largest uniform scale of a copy; each copy takes a random scale between the two.
- `scale_min`: number; default 1; range 0.01 to 100; Smallest uniform scale of a copy.
- `seed`: integer; default 1; The random seed; the same seed gives the same scatter.
- `spin`: number; default 360; range 0 to 360; Random turn about the aligned axis, up to this many degrees.
- `target`: integer; required; range 1 to inf; The object whose surface the copies land on; it must differ from the source.
- `validate`: string (merge | separate | linked | preview); default "merge"; merge: all copies become one new object, the source and target untouched. separate: one new object per copy. linked: like separate, and the copies follow the source when it changes. preview: nothing changes; the reply only gives the transforms.

## insert_mesh

Place a primitive, or a copy of another object, at a point on a surface, standing along the normal there and sunk in by a fraction of its height: eyes, horns, bolts, buttons. Use pick to get the point and normal under a view direction. The new object becomes active.

- `kind`: string (sphere | cube | cylinder | cone | torus); default "sphere"; A primitive to insert, unless source_id is given.
- `normal`: array of number; The surface normal there; the new mesh stands along it. Up when omitted.
- `point`: array of number; required; Where to place it, usually a point on a surface (pick gives one).
- `sink`: number; default 0.25; range -1 to 1; How far it sinks into the surface, as a fraction of its height (0 sits on top, 0.5 half buried).
- `size`: number; default 0.2; range -inf to 10000; The inserted mesh's largest dimension, in world units.
- `source_id`: integer; range 1 to inf; Insert a copy of this object instead (a horn, a bolt, an eye).

## insert_along

String copies of a primitive or another object along a stroke over a surface, as an insert-mesh brush does: each stands on the surface normal, sunk in, evenly spaced and turned to follow the stroke. Rows of scales, studs and rivets, spikes down a spine, stitches, chain links, teeth along a jaw. path is [x, y, z, nx, ny, nz] points (pick gives the point and normal); merge makes one object (the default).

- `align`: boolean; default true; Turn each copy so its x follows the stroke (a chain, a row of scales).
- `kind`: string (sphere | cube | cylinder | cone | torus); default "sphere"; A primitive to insert, unless source_id is given.
- `merge`: boolean; default true; Make all copies one object; false gives one object per copy.
- `path`: array of array; required; The stroke over the surface as [x, y, z, nx, ny, nz] points with their normals (pick gives both), in order.
- `sink`: number; default 0.25; range -1 to 1; How far each copy sinks into the surface, as a fraction of its height.
- `size`: number; default 0.2; range -inf to 10000; Each copy's largest dimension, in world units.
- `source_id`: integer; range 1 to inf; Insert copies of this object instead (scales, studs, spikes, chain links, teeth).
- `spacing`: number; default 1.2; range 0.1 to 20; Distance between copies along the stroke, as a multiple of size.

## boolean

Union, difference (a minus b) or intersection of two objects, giving one watertight object; the inputs are replaced unless keep_inputs. By default the cut is exact: the surfaces are split along their true intersection, so every detail, sharp edge and flat face is kept and paint follows. Both inputs must be closed (mesh_check; repair_mesh if not), or it falls back to the voxel method and says why in fallback. method voxel (and any blend) rebuilds the result through a grid at resolution, which smooths detail finer than a voxel but mends open input. The result reports the method used.

- `a`: integer; required; range 1 to inf; The object to keep or cut from.
- `b`: integer; required; range 1 to inf; The object to add, cut away or intersect with.
- `blend`: number; default 0; range 0 to 100; Fillets the seam over this many world units: a union fuses the two with a soft web where they meet (an arm into a shoulder, a horn into a head), a difference leaves a rounded cut edge. 0 is a sharp boolean.
- `keep_inputs`: boolean; default false; Keep a and b instead of replacing them with the result.
- `method`: string (exact | voxel); default "exact"; exact cuts the two surfaces along their true intersection, keeping every detail, sharp edges and flat faces (both must be closed; repair_mesh first if not); voxel rebuilds the result through a grid, which also mends open or self-crossing input and is what blend uses. An exact boolean on input that is not closed falls back to voxel and says so.
- `op`: string (union | difference | intersection); default "union"
- `resolution`: integer; default 160; range 16 to 320; Voxel method: voxels along the longest side of both objects together; higher keeps sharper detail.

## layer_add

Add a sculpt layer to an object and make it the one strokes record into. A layer stores the strokes made while it is active as offsets, so its strength can later fade, exaggerate or invert them.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string

## surface_noise

Cover the object with noise along its normals (skin pores, stone, bark, hammered metal): a pattern (value, ridged, turbulence, cells, or an alpha tiled from three sides), octaves, gain and a stretch per axis, held by the mask, in a new sculpt layer: change its strength with layer_set_strength to fade or invert it, layer_apply to bake it, layer_delete to remove it. One undo step.

- `alpha`: string; The alpha pattern's alpha: a built-in name or one loaded with alpha_load.
- `amount`: number; range -10000 to 10000; Height of the bumps along the normals in world units (negative sinks them); 0.4 percent of the object's size when omitted.
- `gain`: number; default 0.5; range 0.1 to 0.9; How strongly each finer layer shows.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string; default "Noise"
- `octaves`: integer; default 3; range 1 to 8; Layers of finer detail on top of the base size.
- `pattern`: string (value | ridged | turbulence | cells | alpha); default "value"; value: soft fractal bumps (skin, stone); ridged: sharp crests (rock, bark, veins); turbulence: creased troughs (wrinkles, erosion); cells: rounded cells (scales, hammered metal, craters with a negative amount); alpha: an alpha tiled over the surface from three sides (fabric, tiles, a pattern loaded with alpha_load).
- `scale`: number; range -inf to 10000; Feature size in world units; 2 percent of the object's size when omitted.
- `seed`: integer; default 0; range 0 to 1000000; Another seed gives another pattern.
- `stretch`: array of number; Feature size multipliers along x, y and z (stretch wood grain or strata along one axis).

## surface_material

Cover the object with a tiled material read from PNG maps on this computer, from three sides: height becomes relief in a new sculpt layer (layer_set_strength fades it, layer_apply bakes it), and colour, roughness and metalness go into a new paint layer above the active one. Masked areas are left out. The reply says how many vertices one tile gets across (vertices_across_tile) and whether the mesh is coarse for it: subdivide first for sharp relief, because both live in the vertices. formmaterials_apply makes the maps and calls this. One undo step.

- `color`: string; A colour PNG file on the engine's machine. With roughness and metalness it goes into a new paint layer.
- `height`: string; A gray PNG file on the engine's machine, 8 or 16 bits: white is high. Goes into a new sculpt layer.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `metalness`: string; A gray PNG file.
- `name`: string; default "Material"; The name of the new layers.
- `relief`: number; default 0.02; range -1 to 1; Height from black to white as a share of the tile's width; negative turns bumps into dents.
- `roughness`: string; A gray PNG file.
- `size_mm`: number; range -inf to 10000000; How wide the material is in reality, in millimetres.
- `tile`: number; range -inf to 100000; How wide one picture is, in world units. When omitted it follows size_mm in a scene with a real size (set_real_size), else it is a third of the object's size.

## formmaterials_info

Read what FormMaterials knows, the material maker that the person can download from the window. topic status: whether it is on this computer; recipes: the shelves and how many presets each has, or with words in name (oak floor, a shelf) the presets that have them; recipe: one recipe's text (name is its id); guide: how to write a recipe, on one page (name layers, materials or checks for the longer pages); nodes: every tool a recipe can use; node: one of them in full; shapes: the models it can build; kinds: the starting materials the person can measure a picture with. Read-only.

- `name`: string; Words to find presets by, the recipe id, the guide page (layers, materials or checks) or the node.
- `topic`: string (status | recipes | recipe | guide | nodes | node | shapes | kinds); required

Note: read-only.

## formmaterials_preview

Draw a FormMaterials preset and answer the picture: a lit ball and the surface in low light, or with sheet true every map. Give material (an id from formmaterials_info's recipes) or text, a recipe you wrote or changed. A mistake in the text comes back with its line and a hint. The scene stays as it is. Look at the picture before you use a material. Read-only.

- `material`: string; Preset id from formmaterials_info's recipes, such as form/oak_plank_oiled, patina/red_brick_wall or yours/my-wall, or the draft/... that formmaterials_preview answered for your text.
- `sheet`: boolean; default false; Every map beside the lit pictures.
- `text`: string; A recipe you wrote or changed, in place of the text of material.

Note: read-only.

## formmaterials_apply

Make a FormMaterials preset's maps and cover the object with them through surface_material: real relief in a new sculpt layer, and colour, roughness and metalness in a new paint layer. Both live in the vertices, so the reply's coarse says when to subdivide first. Masked areas are left out. The first use of a material takes a few seconds on a graphics card and up to a few minutes without one. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `material`: string; Preset id from formmaterials_info's recipes, such as form/oak_plank_oiled, patina/red_brick_wall or yours/my-wall, or the draft/... that formmaterials_preview answered for your text.
- `name`: string; With text or a draft: also keep it under this name among the person's own recipes.
- `paint`: boolean; default true; Also paint colour, roughness and metalness.
- `relief`: number; default 1; range -10 to 10; The height against the material's own: 1 as it is in reality, 2 twice as deep, negative inside out, 0 leaves the shape alone.
- `size`: integer (512 | 1024 | 2048 | 4096); default 1024; Width and height of the maps in pixels.
- `text`: string; A recipe you wrote or changed, in place of the text of material.
- `tile`: number; range -inf to 100000; How wide one picture is, in world units; the material's real width in a scene with a real size (set_real_size), else a third of the object's size.

## formmaterials_shape

Build one of the models of FormMaterials (formmaterials_info with topic shapes lists them) and add it to the scene as one object without its colours, a scene unit a metre unless the scene has a real size. wear ages it. The first build takes from one to several minutes. One undo step.

- `shape`: string; required; A shape id from formmaterials_info's shapes.
- `wear`: number; default 0; range 0 to 1; 0 is new, 1 a wreck.

## layer_select

Choose which layer strokes record into, or null for the base mesh.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: ['integer', 'null']; required; range 0 to inf; The layer strokes record into; null records into the base mesh.

## layer_set_strength

Set a layer's strength (0 hides it, 1 is as sculpted, up to 2, negative inverts).

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.
- `strength`: number; range -1 to 2; 0 hides the layer, 1 is as sculpted, negative inverts it.

## layer_delete

Remove a layer and the shape it adds.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.

Note: removes or replaces (undoable).

## layer_apply

Bake a layer into the mesh at its current strength and remove it. While an object has layers, topology changes, dyntopo and level changes refuse with has_layers.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `index`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.

## layer_set

Change a sculpt layer: strength (-1 to 2), a shape_factor, paint_factor and mask_factor (each -2 to 2, default 1) that multiply the strength per channel, and its name. A layer records the shape, paint and mask changes of strokes and paint fills made while it is active, so paint_factor 0 gives back the base paint and shape_factor -1 inverts the sculpt. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `layer`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.
- `mask_factor`: number; range -2 to 2; Scales the layer's mask on top of strength; 0 gives back the base mask.
- `name`: string
- `paint_factor`: number; range -2 to 2; Scales the layer's paint on top of strength; 0 gives back the base paint.
- `shape_factor`: number; range -2 to 2; Scales the layer's shape on top of strength; 1 is as recorded, -1 inverts the sculpt.
- `strength`: number; range -1 to 2; 0 hides the layer, 1 is as sculpted, negative inverts it; multiplies the three factors.

## layer_offset

Move vertices by distance (world units) along their normals into the active sculpt layer, so the layer's strength can fade it later. All vertices, or with masked_only only the masked ones, each by its mask value. One undo step.

- `distance`: number; required; range -10000 to 10000; How far every vertex moves along its normal, in world units; negative moves inward.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `masked_only`: boolean; default false; Move only the masked vertices, each by its mask value; otherwise every vertex moves and the mask is ignored.

## layer_bake

Bake a sculpt layer's current effect (strength times factors) on shape, paint and mask into the object and delete the layer. One undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `layer`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.

## layer_extract

Make a new object from a sculpt layer. mode difference (default): the base mesh with only this layer applied at full strength; mask: a copy of the mesh whose mask is the layer's mask delta; displaced_only: only the vertices the layer moves, as a shell. The original is unchanged.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `layer`: integer; required; range 0 to inf; Layer position, 0 first; get_scene lists each object's layers.
- `mode`: string (difference | mask | displaced_only); default "difference"; difference: the base mesh (all layers taken off) with only this layer applied at full strength, with its paint and mask. mask: a copy of the current mesh whose mask is the layer's mask delta (positive part). displaced_only: only the vertices this layer moves, thickened into a shell (as extract_mask does) from the current mesh.
- `thickness`: number; range -10000 to 10000; displaced_only: shell thickness in world units; 2 percent of the object's size when omitted.

## save_project

Save the whole scene to a .fsc project file (objects, masks, subdivision levels and sculpt layers), overwriting the path. Opening it again restores the scene exactly.

- `path`: string; required; A file path on this computer.

Note: removes or replaces (undoable); in the window: Mod+S.

## open_project

Replace the scene with a .fsc project. Clears the undo history; save first if the current scene matters.

- `path`: string; required; A file path on this computer.

Note: removes or replaces (undoable); in the window: Mod+O.

## import_mesh

Add the meshes in an OBJ, STL, PLY, glTF/GLB, FBX (binary 7.x), USD (text .usda) or 3MF file as new objects (one per OBJ object, glTF node, FBX model, USD Mesh prim or 3MF object), placed by their transforms (USD prim transforms are not applied) with vertex colours as paint. A .gltf's .bin is read from beside it. A 3MF comes in at the size its unit gives: one scene unit is a millimetre, or the real size when the scene has one (set_real_size). Options: scale multiplies the size; up_axis z stands a file from a z-up app such as Blender upright (not used for glTF, which is y up); merge joins every part into one object. The reply's options say what was applied, and rigs_dropped counts rigs left out because the file was turned upright or joined. One undo step.

- `merge`: boolean; default false; Join every part of the file into one object.
- `name`: string; Name for the new object; the file name when omitted.
- `path`: string; required; A file path on this computer.
- `scale`: number; default 1; range -inf to 100000; Multiply the size by this (100 turns metres into centimetres).
- `up_axis`: string (y | z); default "y"; The file's up axis: z stands a file from a z-up app, such as Blender, upright. Not used for GLB and glTF, which are y up by their specification.

## export_mesh

Write objects to OBJ, STL, PLY, GLB, glTF, FBX, USD (.usda: one Mesh prim per object with displayColor, displayOpacity and st) or 3MF, chosen by the path's extension, overwriting it. GLB, glTF and FBX keep sculpt layers as morph targets (blend shapes in FBX) at their strengths, paint as vertex colours (linear in GLB and glTF, as the format asks) and a material, and baked maps as textures; a .gltf is written with its buffer as a .bin of the same name beside it. STL and PLY join the objects into one mesh. Options: scale multiplies the size (with a real-world scale set, STL and 3MF are in millimetres times it); up_axis z writes OBJ, STL, PLY and 3MF z up for z-up apps such as Blender (GLB and glTF stay y up by their specification, FBX and USD declare y up); triangulate writes triangles where quads would be kept. The reply's options say what was applied.

- `ids`: array of integer; Objects to write; every visible object when omitted. STL and PLY join them into one mesh.
- `path`: string; required; A file path on this computer.
- `scale`: number; default 1; range -inf to 100000; Multiply the size by this (100 turns metres into centimetres).
- `triangulate`: boolean; default false; Write triangles where the mesh has quads (OBJ keeps quads otherwise).
- `up_axis`: string (y | z); default "y"; The up axis to write: z for apps that are z up, such as Blender. Applies to OBJ, STL, PLY and 3MF; GLB and glTF are y up by their specification, and FBX and USD declare y up for their readers.

Note: removes or replaces (undoable); in the window: Mod+E.

## bridge_send

Hand an object to another app through a file (OBJ, GLB, PLY, STL or 3MF): it is written to path and remembered, so when the other app (Blender, Maya, a retopology or UV tool) saves over the file, bridge_sync brings the edit back into the same object. A two-way bridge with any app that opens and saves the format.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `path`: string; required; The file to hand over, by extension: .obj, .glb, .fbx, .ply, .stl or .3mf (OBJ is the most widely read; FBX for Maya and 3ds Max).

Note: removes or replaces (undoable).

## bridge_sync

Bring back every bridged file another app has saved since it was sent or last synced, replacing its object's mesh (same object and name, one undo step each). The window syncs on its own every few seconds while bridges are open; agents call this after the other app saves. Lists the open bridges.

- no parameters

## gof_send

GoF, formsculpt's own hand-off: write an object into the GoF folder for an app (target blender, unreal or formsurface as GLB, unity as FBX, substance as a Substance 3D Painter package, any as OBJ) and record it in the folder's gof.json manifest (name, file, format, target, revision, counts, time; with the scene's up axis y and mm_per_unit), so any app or add-on can watch one folder. FormSurface needs UVs (no_uvs without them; run uv_unwrap), and its maps come back with substance_sync on its export folder (the window's From FormSurface does this). Files other than the Substance package are bridges: when the other app saves over the file, bridge_sync brings the edit back into the same object (the window syncs on its own), and an object sent to several apps returns from each. Units: one scene unit is a metre, or the real size when the scene has one (set_real_size); GLB and OBJ are written in metres (glTF's unit), FBX in centimetres (its declared unit, which Unity converts to metres and Unreal uses as is); the entry records units and scale, and edits are read back at the inverse. The folder is folder, else FORMSCULPT_GOF, else Formsculpt/GoF in the home folder.

- `folder`: string; The GoF folder; FORMSCULPT_GOF when set, otherwise Formsculpt/GoF in the home folder.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `target`: string (blender | unreal | unity | formsurface | substance | any | formfabric); required; The app it is for, which picks the file: blender, unreal and formsurface get GLB, unity FBX, substance a Substance 3D Painter package (OBJ meshes, baked maps, a README; needs UVs), any OBJ, formfabric a rigged GLB with four weights a vertex (needs a rig; a Character's entry also carries its base, height and slider values).

Note: removes or replaces (undoable).

## link_pull

The live link's read side: an object's mesh as raw arrays for another app (the Blender add-on in integrations/blender polls it). Returns id, name, revision, vertices, triangles and changed, plus positions (base64 little-endian f32 x, y, z per vertex, y up) and indices (base64 little-endian u32, three per triangle). Give since (the revision already held) and an unchanged object replies changed false with no arrays, so polling is cheap. Read-only.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `since`: integer; range 0 to inf; The revision the caller already holds; when the object is still at it the reply carries no arrays and changed is false.

Note: read-only.

## link_push

The live link's write side: another app sends a mesh as base64 arrays (the same layout link_pull gives). With id and the same triangles (indices left out, or equal) only the positions move as one undo step, so the object's paint, mask, face groups and UVs stay; with new triangles the mesh is replaced as one undo step (refused with has_levels or a layer error as other topology changes are); without id it becomes a new object. Returns the object, its new revision, created and topology.

- `id`: integer; range 1 to inf; The object to update; a new object is made when omitted.
- `indices`: string; Base64 little-endian u32, three per triangle. May be left out when id is given and only the positions changed.
- `name`: string; Name for a new object (made unique); default Blender.
- `positions`: string; required; Base64 little-endian f32 x, y, z per vertex, in formsculpt's axes (y up).

## print_check

Check an object for 3D printing: watertight, non-manifold edges, inside-out, size, volume and area in millimetres, and wall thickness sampled by casting inward from up to 4000 vertices. Lists the problems and whether it is printable.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `min_wall_mm`: number; default 1.0; range 0 to inf; Thinnest wall the printer can make.
- `units_per_mm`: number; range 0 to inf; Scene units in one millimetre; the scene's real-world scale (set_real_size) when set, else 0.1 (the default 2-unit sphere prints 20 mm across).

Note: read-only.

## set_real_size

Set the scene's real-world scale for printing: say how big one object really is (size_mm along its longest side, or x, y or z), or give mm_per_unit directly (null clears it). Nothing moves; from then on print_check measures in that scale and STL and 3MF exports are written in millimetres at that size (3MF's unit is millimetre; STL has no unit, so slicers read the numbers as given). Saved in projects. Reports every object's size in millimetres.

- `axis`: string (longest | x | y | z); default "longest"; Which of the object's sides size_mm measures.
- `id`: integer; range 1 to inf; The object to measure by; the active object when omitted.
- `mm_per_unit`: ['number', 'null']; range 0 to inf; Or set the scale directly: millimetres in one scene unit; null clears it.
- `size_mm`: number; range -inf to 100000; How big that object is in the real world along axis, in millimetres; sets the scene's scale from it.

## repair_mesh

Make an object closed and manifold: split vertices where surfaces only touch, fill open holes, drop degenerate triangles and unused vertices. One undo step; the mask is cleared.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

## undo

Undo the last step (a stroke, a mask change, adding or deleting an object, a new scene, a topology change, a level change).

- no parameters

Note: in the window: Mod+Z.

## redo

Redo the last undone step.

- no parameters

Note: in the window: Mod+Shift+Z.

## selection_set_save

Keep a named snapshot of an object's face groups, mask, vertex paint, sculpt layer strengths and UVs (all it has, or the channels listed) to bring back later with selection_set_restore. Saving under an existing name replaces that set. Up to 64 sets per object; they are saved in projects. Returns the stored channels and the number of values in each.

- `channels`: array of string; What to keep: face groups, the mask, vertex paint (the composited colour, roughness, metalness, opacity and glow), sculpt layer strengths and UVs. All the channels the object has when omitted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string; required; The set's name; saving under an existing name replaces that set.

## selection_set_restore

Put a saved selection set back on the object: the channels it holds, or the subset listed. Groups and UVs need the same face count as when saved; mask, paint and sculpt layer strengths need the same vertex count (layers also the same number of layers). If any chosen channel no longer fits, nothing is changed and the error says why. Restoring paint flattens the object's paint layers into the saved colours. One undo step.

- `channels`: array of string; Restore only these channels, which the set must hold. Every channel the set holds when omitted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string; required; The set to restore.

Note: removes or replaces (undoable).

## selection_set_delete

Delete a saved selection set from the object. The object itself is untouched, but deleting a set is not an undo step.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.
- `name`: string; required; The set to delete.

Note: removes or replaces (undoable).

## selection_set_list

The object's selection sets: each name, its channels, the number of values in each, the vertex and face counts it was saved with, and whether it can be restored now (restorable) or only some channels (restorable_channels) after the topology changed.

- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: read-only.

## channel_copy

Copy an object's face groups, mask or vertex paint into the engine's clipboard (one channel at a time, replacing what was there) to paste onto another object with channel_paste. Changes no object.

- `channel`: string (groups | mask | paint); required; What to copy: the face groups (per face), the mask or the vertex paint (per vertex, as composited).
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: safe to repeat.

## channel_paste

Paste the copied channel onto an object with the same count: groups need the same face count, mask and paint the same vertex count, otherwise nothing is changed and the error gives both counts. Pasting paint replaces the object's paint and flattens its paint layers. One undo step.

- `channel`: string (groups | mask | paint); The channel the clipboard must hold; whatever was copied when omitted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: removes or replaces (undoable).

## channel_clear

Clear an object's face groups (every face to group 0), mask (every vertex to 0) or vertex paint (back to unpainted, dropping the paint layers). Does nothing, with changed false, when the channel is already clear. One undo step.

- `channel`: string (groups | mask | paint); required; groups puts every face in group 0; mask sets every vertex to 0; paint removes all vertex paint and the paint layer stack, back to unpainted.
- `id`: integer; range 1 to inf; Object id; the active object when omitted.

Note: removes or replaces (undoable).
