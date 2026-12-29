# User Manual

This is the manual for the person who sculpts in formsculpt. formsculpt has no separate manual file; these pages are written from the menus (`frontend/src/ui/menus.ts`), the command registry (`native/crates/fsc-commands/`), the panels in `frontend/src/app.ts` and the Preferences dialog, with the labels the app shows in v1.42.1.

On macOS read Cmd where these pages say Ctrl, and Option where they say Alt. Every command is also in the **Command Palette** (Ctrl+K).

## The pages

| Page | What it covers |
|---|---|
| [[Manual-Workspace]] | Home, the three layouts, the tool rail, the panel and its sections, the viewport and moving around in it, floating toolbars |
| [[Manual-Sculpting]] | Every sculpt brush, the brush settings, symmetry and its guides, alphas, curves, stamps, dyntopo and Hold to Smooth |
| [[Manual-Masks-Groups-and-Topology]] | Masks, face groups, hiding faces, selection sets, remeshing, multires, retopology and the cutting tools |
| [[Manual-Objects-and-Building]] | Adding primitives, Build and Array, objects, instances, booleans, folders, transform, layers, posing, cloth and fibers |
| [[Manual-Paint-UVs-and-Render]] | Vertex and texture paint, paint layers, UVs, baking, lights, matcaps, HDRIs, turntables and the path renderer |
| [[Manual-Files-and-Bridges]] | Projects and the library, opening, exporting, autosave and recovery, and the bridges to other apps |
| [[Manual-Menus-and-Shortcuts]] | Every menu as the app builds it, and the default keys |
| [[Manual-Preferences-and-Layouts]] | Preferences, Providers, Keyboard Shortcuts, Input Bindings, themes and layout files |
| [[Manual-Assistant-and-Agents]] | The Assistant, the terminal dock, outside agents over MCP, scripts and plugins |
| [[Manual-Desktop-and-Android]] | What differs on macOS, Windows, Linux and Android, and touch use |

## Your first sculpt, step by step

1. Start formsculpt. **Home** opens with your recent sculpts and the templates.
2. Pick a template (a sphere, a head, a cube or another sculpting base) with **Use template**, or File, **New Scene** (Ctrl+Alt+N).
3. Choose **Clay strips** on the tool rail and drag on the model. `]` and `[` make the brush larger and smaller.
4. Hold Shift while you drag to smooth (Hold to Smooth); let go and Clay strips comes back.
5. Turn on **Mirror X** in the brush settings to sculpt both sides at once.
6. When the surface gets stretched, Topology, **Voxel Remesh** (Ctrl+R) gives it even detail.
7. File, **Save Project** (Ctrl+S) saves into your sculpt library. File, **Export As** writes GLB, OBJ, FBX, USDA, STL, PLY or 3MF.

## Common tasks

**Sculpt a symmetrical head.** Home, Templates, Female Toon; Mirror X on; Clay strips for forms, Crease for lines, Smooth to blend. See [[Manual-Sculpting]].

**Cut a part away.** Mask it with the Mask brush or Lasso mask, then Mask, **Extract** to make it its own object, or use the Lasso cut tool. See [[Manual-Masks-Groups-and-Topology]].

**Get clean quads for another app.** Topology, **Quad Remesh**, then Paint, **Unwrap UVs** and **Bake Maps** to carry the detail as maps. See [[Manual-Paint-UVs-and-Render]].

**3D print it.** File, **Print Check** and **Repair Mesh**, then export STL or 3MF. See [[Manual-Files-and-Bridges]].

**Let an agent sculpt.** Run `./formsculpt agents install` and open Claude Code, Codex or another client in that folder. See [[Manual-Assistant-and-Agents]].
