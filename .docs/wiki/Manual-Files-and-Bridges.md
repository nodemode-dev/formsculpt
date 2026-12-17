# Manual: files, export and bridges

Saving sculpts, bringing meshes in and out, and handing models to other apps.

## Projects and the library

- A formsculpt project is a `.fsc` file: objects, masks, subdivision levels and sculpt layers, everything editable.
- File, **Save Project** (Ctrl+S) saves into the sculpt library that Home shows; **Save As...** (Shift+Ctrl+S) names a copy; **Save Project File...** hands you the `.fsc` file itself. File, **Open Project** (Ctrl+O) replaces the scene with a project and clears the undo history, so save first. **Open Recent**, **Close Sculpt**, **Exit**.
- The library is a folder on your disk: Project under LightBox in the data folder (the data folder is Formsculpt in your home folder, or the folder `FSC_DATA_DIR` names). Each sculpt is a `.fsc` with a picture beside it; Home's thumbnails, pins and trash are in hidden folders there.
- **Autosave** writes the open scene every 60 seconds (`FSC_AUTOSAVE_SECONDS` changes it) to an autosave folder; File, **Recover Autosave** brings it back after a crash.

## Importing and exporting

- **Import**: drop a file on the window or open it. OBJ, STL, PLY, glTF and GLB, FBX (binary 7.x), USD (text `.usda`) and 3MF come in as new objects, one per object or node in the file.
- **Export Mesh** (Ctrl+E) and File, **Export As**: GLB, OBJ, FBX, USDA, STL, PLY and 3MF. A quad remesh is written as quads in OBJ.
- On Android every save and export goes through Android's save sheet (ACTION_CREATE_DOCUMENT); see [[Manual-Desktop-and-Android]].

## 3D printing

- File, **Print Check**: watertight, non-manifold edges, inside-out, size, volume and area in millimetres, and wall thickness.
- File, **Repair Mesh**: makes an object closed and manifold (splits touching vertices, fills holes, drops degenerate triangles).
- Export STL or 3MF. Topology, **Check Mesh** gives the counts too.

## Bridges to other apps (File menu)

| Command | What it does |
|---|---|
| Send to NodeMode | Sends the model to a NodeMode canvas |
| Bridge to App | Writes an object to a file (OBJ, GLB, PLY, STL or 3MF) and remembers it; when the other app saves it, bridge sync brings the changed mesh back into the same object |
| Get Blender Add-on | The add-on in `integrations/blender/` that links Blender to formsculpt live |
| Send with GoF | formsculpt's own hand-off: writes an object into the GoF folder for Blender, Unreal, FormSurface or Unity |
| Paint from FormSurface | Brings the paint back from FormSurface |
| Get GoF for Unreal, Get GoF for Unity | The receivers in `integrations/unreal/` and `integrations/unity/` |
| Send to Substance Painter, Sync from Substance Painter | Writes a package (the mesh with UVs) for Substance 3D Painter, and brings its exported textures back |

These need the other app installed; formsculpt does not check them by itself.

Related: [[User-Manual]] · [[Manual-Paint-UVs-and-Render]] · [[Engine-Service]]
