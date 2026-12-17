# Manual: masks, face groups and topology

Protecting parts of a model, dividing it into regions, and rebuilding its mesh. The descriptions follow the command registry in `native/crates/fsc-commands/`.

## Masks

A masked vertex is held still by sculpting (partly masked vertices move in proportion).

- **Tools** (Mask menu, the rail): Mask (paint a mask), Box mask, Lasso mask, Topo mask (mask outward from a point by distance measured along the surface, so a finger is masked without the finger beside it) and Mask group (one face group at a click).
- **Commands**: **Invert Mask** (Ctrl+I), **Clear Mask** (Shift+Ctrl+A), **Blur Mask** (soften the edge), **Sharpen Mask** (harden it), **Grow or Shrink Mask** and **Shrink Mask** (by rings of edges), **Mask by Cavity** (creases and hollows), **Mask Peaks** (ridges and peaks), **Mask by Color** (vertices painted near a colour; needs vertex paint).
- **From the mask**: **Extract** (a new closed object from the masked part, thickened outward: clothing, armour, straps), **Extrude** (push the masked faces out or in, with new side faces), **Inset** (a rim of new faces inside the mask's border, optionally pushed in: a panel or socket).

## Face groups

Face groups divide a mesh into named regions to mask, hide or isolate in one step.

- **Group from Mask**, **Auto Groups** (by angle, so a cube gets six, or by parts), **Groups by Paint**, **Groups by UV**.
- The **Group brush** paints faces into one group; **Slice curve** puts the faces inside an outline you draw into a group.
- View, **Show Face Groups** colours them.

## Hiding faces

**Hide Masked Faces**, **Invert Hidden Faces**, **Show All Faces**, and the **Hide group** tool. Hidden faces are not drawn and cannot be hit by a stroke. Topology, **Delete Faces** deletes the hidden or fully masked faces, opening the mesh there.

## Selection sets

Mask, **Selection Sets**: **Save Selection Set**, **Restore Selection Set**, **Delete Selection Set** keep a mask or a set of faces to come back to.

## Remeshing and repair (Topology menu)

| Command | What it does |
|---|---|
| Subdivide | Each level multiplies the triangles by four and rounds the shape |
| Voxel Remesh (Ctrl+R) | Rebuilds the object as an even, closed mesh on a voxel grid; fixes stretched triangles and merges overlapping parts |
| Decimate | Fewer triangles, the same shape, borders kept by default |
| Fill Holes | Closes every open boundary loop |
| Quad Remesh | An even, quad-dominant mesh near a target face count |
| Field Remesh | All quads whose edge loops follow the form |
| Delete Faces | Deletes the hidden or fully masked faces |
| Bridge | Joins two open borders with a band of quads |
| Bevel Edges | Rounds every edge sharper than a radius while flat faces stay |
| Project Detail | Carries detail from one object onto another along the normals, for example onto a quad remesh |
| Check Mesh | Counts, open edges, non-manifold edges, and whether it is watertight (needed for printing and booleans) |

## Multiresolution

Topology, **Multires**: **Divide** (Ctrl+D) adds subdivision levels and keeps the lower ones; **Multires Higher Level** and **Multires Lower Level** (D and Shift+D, Set Level) move between them, and changes on a lower level carry up with their detail. **Delete Lower**, **Delete Higher** and **Reconstruct Lower**. While an object has sculpt layers, topology changes, dyntopo and level changes are refused until the layers are applied.

## Retopology and hard-surface cutting

- **Retopo quad** and **Retopo patch**: lay quads or ready-made quad patches onto the sculpt's surface by hand.
- **Edge loop** inserts an edge loop into a quad mesh; **ZModeler** works a quad mesh by point, edge and face (inset, extrude, slide); **Bevel edge** chamfers or rounds a run of sharp edges.
- **Clip** cuts an object flat along a plane; **Lasso cut** and **Lasso trim** cut an outline straight through the object; **Trim curve** cuts along a curve.
- **Add joint** builds a skeleton of spheres (Skeleton Mesh) to grow a base mesh from.

Related: [[User-Manual]] · [[Manual-Sculpting]] · [[Manual-Objects-and-Building]]
