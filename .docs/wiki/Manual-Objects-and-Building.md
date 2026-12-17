# Manual: objects and building

Making objects, combining them and arranging a scene. The descriptions follow the command registry in `native/crates/fsc-commands/`.

## Adding (Add menu)

- **Primitives**: Add Sphere, Add Quad Sphere, Add UV Sphere, Add Icosahedron, Add Head, Add Triplanar, Add Cube, Add Cylinder, Add Cone, Add Torus, Add Plane. **Apply to Primitive** changes a primitive's size and detail after you made it, as long as nothing else has changed it since.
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
- **Pose joint** (tool): turns a joint of a skeleton mesh, and every bone beyond it follows.
- **Drape Cloth**: simulates an object as cloth falling onto the other objects until it settles.
- **Grow Fibers**: hair, fur or grass as thin tapered tubes from the masked area; **Comb fibers** and **Cut fibers** groom them.

Related: [[User-Manual]] · [[Manual-Masks-Groups-and-Topology]] · [[Manual-Paint-UVs-and-Render]]
