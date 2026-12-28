# Manual: objects and building

Making objects, combining them and arranging a scene. The descriptions follow the command registry in `native/crates/fsc-commands/`.

## Adding (Add menu)

- **Primitives**: Add Sphere, Add Quad Sphere, Add UV Sphere, Add Icosahedron, Add Female Toon (a cartoon woman's head in even quads), Add Triplanar, Add Cube, Add Cylinder, Add Cone, Add Torus, Add Plane. **Apply to Primitive** changes a primitive's size and detail after you made it, as long as nothing else has changed it since.
- **Build**: **Skeleton Mesh** (a base mesh from spheres joined by tapered limbs), **Lathe** (spin an outline around the vertical axis: vases, bottles, columns), **3D Text**, **Shadow Box** (a solid from two or three outlines seen from the front, side and top), **Clear Outlines**, **Extrude Outline** (a solid from flat outlines), **Capture VDM**.
- **Array**: **Array in Line**, **Array Radial**, **Mirror Copy**, **Array on Curve**.
- **Tools**: **Tube** (sweep a cross-section along a curve: hair strands, horns, cables), **Insert** (place a primitive or a copy of another object on a surface), **Insert brush** (string copies along a stroke), **VDM stamp**.
- **Add Triplanar** makes three crossing planes; Object, **Validate Triplanar** turns them into a solid.

## Objects (Object menu)

- **Duplicate** (copies the current mesh and mask; levels and layers are not copied), **Instance** (modelling changes to the original reach every instance), **Un-instance**, **Sync Instances**, **Split Parts** (one object per connected part or per face group), **Merge** (joins meshes as separate shells), **Rename**.
- **Booleans**: **Boolean Union**, **Boolean Subtract**, **Boolean Intersect** give one watertight object.
- **Align Objects** and **Distribute Objects**; **Folder** files objects under a named folder in the scene list, and **Isolate Folder** shows just one.
- **Hide Object**, **Isolate Object**, **Show All Objects**, **Delete Object** (Delete). In the scene list, **Group** (Ctrl+G) makes an empty group in the hierarchy and **Clear Parent** takes an object out.

## Transforming (Edit, Transform)

- The **Transform** tool shows a gizmo; Edit, Transform has its modes, **Pin Gizmo**, **Pivot to View** and **Apply Typed Transform** (move, turn and scale by typed values). Masked vertices stay put in proportion to the mask.
- The **Lattice** tool reshapes an object with a box of control points around it.
- **Bend**, **Twist** and **Taper** deform an object along an axis of its bounds.
- Edit, **Channels** copies, pastes and clears the mask, the face groups or the paint from one object to another.

## Sculpt layers (Object, Layers)

**Add Layer** records the strokes made while it is active as offsets, so its strength can fade them later (0 hides it, 1 as sculpted, up to 2, negative inverts). **Apply Layer** bakes it into the mesh; **Delete Layer** removes it. **Surface Noise** covers the object with noise along its normals (skin pores, stone, bark, hammered metal). While an object has layers, remeshing, dyntopo and level changes are refused.

## Posing, cloth and fibers

- **Pose**: mask what must stay, and the unmasked part turns about a joint pivot.
- **Pose joint** (tool): turns a joint of a skeleton mesh, and every bone beyond it follows. On an object with a rig the mesh follows the rig's weights and the pose is saved.
- **Drape Cloth**: simulates an object as cloth falling onto the other objects until it settles.
- **Grow Fibers**: hair, fur or grass as thin tapered tubes from the masked area; **Comb fibers** and **Cut fibers** groom them.

## Rig (the Rig section)

A rig is a skeleton saved with the object, with each vertex's weights (up to eight joints a vertex), a skinning mode and a pose. It is saved in the `.fsc` project and written to GLB, glTF and FBX as a skin; a GLB or glTF with a skin opens with its rig.

- **Create Rig**: one joint per sphere of an Armature Spheres skeleton (Build Skeleton), with mirrored spheres named `_l` and `_r`, weighted at once with Auto Weights. Agents and scripts can also give a joint list (`create_rig` with `joints`).
- **Auto Weights**: weights the mesh to the rig again (voxel by default; heat, closest bone or hierarchy from the palette, MCP or scripts). It needs the engine service; the browser engine refuses it.
- **Smooth Weights**, **Mirror Weights** (left to right, by joint names), **Normalize Weights**.
- **Reset Pose**: every joint back to rest and the mesh to its rest shape.
- **Delete Rig**: removes the rig and keeps the posed shape.
- **Joint**: the joint the Weight brush paints, the heat view shows and Pose Joint turns. With **Show skeleton** on, the bones and joints are drawn over the viewport; press a joint there to pick it. Add Character turns it off, so the face is clear.
- **Skinning**: linear blend, or dual quaternion, which keeps volume at bending and twisting joints.
- **Weight heat**: the picked joint's weights on the surface, from blue (none) through green and yellow to red (all).
- **Weight** (brush): paints the picked joint's weights with the brush's radius, strength, falloff, pressure and symmetry, in the **Weight mode** chosen (add, subtract, replace, smooth, scale, sharpen; invert swaps add and subtract). Mirror X paints the mirror joint (`_l` and `_r`, or left and right) on the other side. One stroke is one undo step.
- **Pose axis**, **Pose angle** and **Pose Joint**: turn the picked joint about a world axis by the angle.

Sculpting works at rest and while posed: a stroke made in a pose is carried back to the rest shape, so it stays through the next pose, Reset Pose and export. On an object with subdivision levels the weights belong to the lowest level and every level follows them, posed or not. A change of vertex count (remesh, dynamic topology, booleans) makes the rig stale until Auto Weights runs again. GLB, glTF and FBX files with a skin open with their rig at its bind pose.

## Character (the Character section)

A Character is a rigged person to start sculpting from, on the **Base** you pick:

- **Female, realistic** (the default), **Male, realistic**, **Female, stylized** and **Male, stylized**: Blender Studio's Human Base Meshes, with a skeleton and weights. The stylized female wears a plain grey base layer that is part of her body, with nothing under it; sculpt it and paint over it like the rest of her.
- **MHR** (the Momentum Human Rig), **MHR LOD 0** (the same body with four times the vertices) and **MPFB2** (the MakeHuman base): the bodies with the 30 sliders.
- **GNM Head**: Google's head model, with its own identity and expression controls.
- **Ellie** and **Ellie, short hair**: Ellie from Blender Studio's film Sprite Fright, dressed and rigged, with her own hair and poses.

It comes with eyes, a mouth, brows, lashes and hair, stands on the floor at the origin, and the view frames its face. A scene unit is a metre unless the scene has a real size. The Character section shows only the rows this base has, so the sliders and tapes appear for MHR and MPFB2 and the expressions for the bases that have them. The other adult bodies have no clothes.

- **Add Character**: adds the chosen base. The line under the buttons names what has to be downloaded first and how large it is; nothing is downloaded before you ask.
- **Base Meshes...**: a gallery of all 25 meshes in the Human Base Meshes pack: bodies, heads, hands, feet, eyes, teeth, skulls and skeletons. A body is added as a Character with a rig, everything else as an object to sculpt. The child heads are single heads, named as such.
- **Character Packs...**: every pack with its size, whether it is on this computer, and a button to download or remove it. `./formsculpt packs` does the same from a terminal. Characters already in your scene stay as they are when a pack is removed.
- **Detail level**: the realistic Blender Studio bodies start at level 2 of 3; the stylized ones have one level. A finer level carries your sculpt, paint and mask with it; a coarser one keeps what its vertices can hold.
- **Pose Library**: pick a **Pose kind** (whole body, hands, face, eyes, mouth) and a **Library pose**, set the **Pose amount** and **Mirrored**, for hands which hand, and press **Apply Pose**. Moving the amount changes the same pose; 0 takes it off. **Rest Pose** returns to the rest pose. Face poses show only on bases with expressions.
- **Pose correctives** (MHR): off by default. Turning them on first shows a warning: "MHR pose correctives may be covered by third-party patents. Turn them on only if you have the right to use them."
- **Head Identity** (GNM Head): the first identity values as sliders, **Draw Face** for a new face from the model's own sampler (its class and group are rough labels), **Next Face** and **Mean Face**. Every identity, and what you sculpt on this head, is kept within adult proportions; when something is held back the status line says **Held to adult proportions**.
- **Ellie's Garments**: a box for each of her clothes, on or off. Nothing of her is limited or checked.
- **The sliders** (Body, Torso, Legs, Arms, Head and neck; 30 in all): height in centimetres (145 to 210), age in years (18 to 90; no body is ever younger than 18), and the rest from -100 to 100 with 0 the average. Hover a slider for what it changes. Releasing a slider changes the body as one undo step; what you sculpted on it is kept, and a posed rig keeps its pose.
- **Reset Sliders**: every slider back to its default.
- **Measurements**: fourteen tape measures (height, shoulder width, inseam, shoulder height, arm length, and the neck, chest, waist, hip, upper arm, thigh, calf, wrist and head girths) in centimetres, read on the body the sliders make. Type a value, or tick a tape's box, to pin it: the body is fitted so the pinned tapes reach their values, framework first (height, shoulders, inseam), then the torso, the limbs and the hands and head, and they keep their values while you move the sliders. **Clear Pins** unpins them all; **Show tapes** draws them over the viewport; **Export CSV** saves them.
- **Fat adjustment**: adds or takes away soft tissue over the whole body while the height, the shoulder height, the neck and every pinned tape stay where they are.
- **Body layers**: edits on top of the sliders that survive posing and re-shaping: a segment's length, width and depth in percent (a longer segment moves its joints), breast and glute projection and lift, arm widths, the shin crest and calf, the spine groove, shoulder blades and lumbar hollow, and the foot arch, each on both sides. **Keep height** scales the edited body back to its height; **Reset Layers** removes them. Agents reach every layer value (contours, landmark shifts, one side at a time) through `edit_body_layers`. Tape measures read the body before its layers.
- **Body blend**: mixes other Characters on the same base into this one. Pick **Donor A** and **Donor B**, choose a **Region** (or the whole body), and drag the dot in the triangle between **This body** and the two donors. The donors' slider values are taken when you blend, so changing or deleting them later does not change this body; its own sliders keep working on its share. **Clear Blend** removes it.
- **Face**: tick **Edit face** to show the 23 face markers over the viewport. Drag a marker to sculpt the face: the face is reshaped through the body's own face shapes so the marker follows while the rest of the face stays as still as it can (Shift-drag moves it in depth). Ctrl-drag on the head adds a precision handle there, which moves exactly the surface under it within its **Precision radius**. **Face fairing** smooths what you sculpted without crossing the creases at the lids, lips and nostrils. **Expression** gives the face one of 18 expressions at an **Expression amount** (on the Momentum Human Rig; MPFB2 has no expression shapes), and the jaw edits open, move and widen the jaw and shape the chin, with expressions acting on the edited jaw. **Reset Face** takes it all back. Everything here is kept as the face's settings, so it follows the sliders, pins, layers and blend; agents reach all 72 face controls through `set_expression`.
- **Eyes**: **Add Eyes** gives the character two eyeballs, seated in its eye openings, with a procedural iris and sclera and a glossy cornea that rises at the iris. They hang under the character and follow its shape, its pose and its head. Click the **Iris palette** (slate blue, sage, hazel to warm brown across, brightness rising upwards) for the iris colour and Shift-click for a second colour, then shape it with **Iris pattern**, **Colour spread**, **Second colour**, **Limbal ring**, **Iris saturation**, **Iris detail**, **Pupil size**, **Cornea size**, **Vessels** and **Iris seed** (a new seed is a new iris of the same colours). **Look left** and **Look up** turn both eyes, up to 30 degrees to either side and 25 up or down, where the cornea stays behind the lids; agents can turn each eye or aim them at a point with `set_gaze`. On the Momentum Human Rig, whose lids close over a surface standing for the eye, the eyeball is grown round that surface and looks through the middle of the opening, with an iris and cornea of an eye's own size. **Preview Eye Motion** plays six seconds of natural looking around (fixations, glances away, small saccades, drift) on the eyes without adding undo steps; `generate_eye_motion` gives the same motion with blinks, lids and pupil as twelve channels an eye, or as a CSV file. The viewport (whichever object is selected), the preview render and the path render show the eye texture; FormShot renders the full eye look.
- **Mouth**: **Add Mouth** gives the character upper and lower teeth with their gums and a tongue, placed inside the head; the lower teeth and tongue ride the jaw, so an open-mouthed expression opens the teeth. **Tooth size**, **Tooth lightness**, **Tooth warmth**, **Gum redness** and **Tongue coating** change them.
- **Lips**: **Paint Lips** paints the lips onto the body in the **Lip colour**, with **Lip lines** and **Lip wetness**; `export_lip_maps` writes the lip detail maps for texturing elsewhere.
- **Brows** and **Lashes**: pick a **Brow style** (12) or **Lash style** (8) from the groom library and set **Brow colour** or **Lash colour** from fair to black; without one they take the hair's colour, a little darker. None or Remove takes them away. The library (100 KB) is downloaded once with **Download Groom Library** (or `./formsculpt packs groom`).
- **Hair**: pick a **Hairstyle** (24, from a buzz cut to long curls, locs, ponytails and buns) from the groom library; it grows on this character's own head. **Hair colour** and **Hair density** change it; the grooming tools **Curl** (by **Curl size**), **Trim Ends** (by **Trim amount**), **Gather**, **Soften** and **Lighten Tips** each add one step, and **Undo Groom Edit** takes the last back. Every step is kept, so reshaping the body grows the same groomed hair again. Agents can sculpt, part, cut, pin and blend hair with `groom_hair`.
- **Hair dynamics**: set **Hair stiffness**, **Hair damping** and **Wind**, then **Settle Hair** (the hair falls into place under gravity and touches the head, shoulders and back instead of passing through them) or **Shake Test** (the head shakes, then the hair comes to rest). The result stays until **Clear Dynamics**, and is worked out again when you reshape or groom. **Export Alembic** writes the strands as curves for other 3D tools and renderers; **Export .fgroom** keeps the whole groom (style, every step and the solved guides) for FormSculpt and the other form apps.
- **Photo and tissue**: **Fit Photo** fits the face to a front photo (PNG) of a neutral face and says under the buttons how many markers it fitted and how far off they were before and after, or why it could not. The result is a starting point, not a likeness; the face finder runs on this computer and nothing is uploaded (the models, 1.5 MB, come once with **Download Face Models**). **Face muscle** and **Muscle amount** contract the face's 27 muscles on tissue over a real skull registered to this head (the skull, 620 KB, comes once with **Download Skull**; Help, About then shows its credit). **Settle Tissue** lets the soft tissue of the breasts, glutes, belly, thighs and upper arms settle under gravity in the current pose and keeps it as sculpted detail. **Add Stylised Head** adds a cartoon-style head with eyes and a painted mouth, an ordinary object to sculpt, beside what is already in the scene, and frames it.
- **MetaHuman DNA** (bring your own): **Import MetaHuman DNA** brings one mesh of a DNA file you choose (the **DNA mesh** number, 0 first) in as an ordinary object to sculpt; keep its vertex count (no remesh or subdivision) and **Export MetaHuman DNA** writes your shape into a DNA template you pick and saves the new `.dna`, joints and blend shapes left as the template has them. Each time, first a warning: the files are made with Epic Games' MetaHuman, their use is governed by Epic's licence, you are responsible for having the right to use them and for what you make or share with them, and nothing from them is included in or sent by FormSculpt. Nothing happens unless you press **Accept**. FormSculpt ships, downloads and links no MetaHuman files.
- **Skin**: a **Skin preset** from fair to deep, then **Melanin**, **Blood**, **Flush** (cheeks, nose, ears), **Sun**, **Freckles**, **Skin oil** (the T-zone) and **Subsurface** (how far light travels in the skin). The colour comes from a physical model of skin pigment, so it stays believable at every setting. The viewport and the path render (View, render path) show it; **Export Look** saves the look record FormShot renders.
- **Makeup**: pick a kind (foundation, concealer, blush, contour, highlight, bronzer, eyeshadow, eyeliner, brow tint, lipstick, lip gloss), a **Makeup colour** and **Makeup opacity**, and **Add Layer**; layers stack in order and fit this face. **Clear Makeup** removes them.
- Eyes, mouth, brows and lashes hang under the character as their own objects and follow its pose; they grow again when you reshape the body or the face.
- **Send to FormFabric**: writes the body to the GoF folder as a rigged GLB with four weights a vertex, and its base and slider values in `gof.json`, so FormFabric can dress it.
- **Detach Character**: makes it a plain mesh with its rig, so remeshing, dynamic topology, booleans and other tools that renumber vertices work on it again. Until then they refuse a Character, since its sliders, rig and later face and measurements are bound to its vertex order. Subdivision levels are allowed, but the sliders change the body on its lowest level, so delete the higher levels first.

The bodies come from Blender Studio's Human Base Meshes (CC0), the Momentum Human Rig (Apache-2.0, Meta Platforms, Inc. and affiliates), the MakeHuman MPFB2 assets (CC0), Google's GNM Head (Apache-2.0) and Ellie from Sprite Fright (CC-BY, Blender Studio), and the poses from the Ellie Pose Library (CC-BY, Blender Studio), all converted by NodeAgentc, Inc.; the notices are in Help, About and in the downloaded pack.

Related: [[User-Manual]] · [[Manual-Masks-Groups-and-Topology]] · [[Manual-Paint-UVs-and-Render]]
