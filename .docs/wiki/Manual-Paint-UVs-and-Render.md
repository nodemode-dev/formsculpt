# Manual: paint, UVs and rendering

Colour and material on the surface, UV layouts and baked maps, and pictures and movies of the model. The descriptions follow the command registry in `native/crates/fsc-commands/`.

## Painting

- The **Paint** brush paints colour, roughness, metalness, opacity and emissive, per vertex by default (the Paint section of the panel picks the channels). **Paint strength** is in the brush settings. The **Eyedropper** picks the paint at a point.
- **Fill Paint** paints a whole object (masked areas are protected); **Clear Paint** resets it to the clay colour.
- **Paint Layers** (Paint menu): **Add Paint Layer**, **Delete Paint Layer**, **Merge Paint Layer Down**, **Flatten Paint Layers**, **Move Paint Layer Up** and **Down**. A layer has its own blend mode (23 of them) and opacity. While an object has paint layers, remeshing, dividing, changing level and Dyntopo are refused; Flatten Paint Layers first.
- **Project Image** paints an image onto the surface from the view, like a slide projector; **Tile Image** repeats it.
- **Spotlight** holds images on a dial over the view for projection painting and sculpting.
- A texture keeps paint per texel in UV space instead of per vertex, once the object has UVs.

## Patina materials

Paint > Patina Materials (also in Object > Layers, and the Patina material button of the Layers panel) opens [Patina](https://github.com/Kim2091/patina-toolset), a material maker by Kim2091 under the Apache License 2.0. It draws bricks, boards, cloth, stone, rust and more from short text recipes.

1. The first time, press **Download Patina** (about 170 MB). It is a separate program that every Form app on the computer shares, and it runs on your graphics card. **Remove Patina** at the bottom of the window takes it away again; your recipes stay.
2. Choose a material. **Edit recipe** opens its text: Check finds mistakes, Preview draws it, and Save keeps it among your own. **From a picture** measures the colours and the layout of a photo and writes a recipe that starts from them.
3. **Put on the active object** covers the object from three sides: the relief goes into a new sculpt layer, and colour, roughness and metalness go into a new paint layer. **Repeats** says how often it fits across the object, **Relief** how deep it is (1 as in reality, 0 for paint only, negative for inside out). Masked areas are left out. Fade the sculpt layer with its strength; one undo takes both away.
4. **Add as a brush alpha** makes the material's height a brush alpha instead, to press it in by hand.

Relief and paint live in the vertices, so a coarse mesh shows a coarse material. The window says so; undo, subdivide and put it on again.

**Add > Patina Shapes** builds one of four detailed models, new or worn, and adds it as one object without its colours. The first build can take a minute or more.

Patina needs macOS, Windows or Linux with the engine service; Windows and Linux need a Vulkan driver. It is not on Android or in the browser without the service.

## UVs

- **Unwrap UVs** (Paint menu) groups faces into charts and lays each flat; **Pack UVs** packs the islands back into the square.
- In the UV view: **Unwrap**, **Turn UV Island 90**, **Scale UV Island Up** and **Down**, **Redraw UV View**, **Relax UVs**, **Even UV Density**, **Show UV Density**, **Sew UV Island to a Neighbour**, **Cut UV Seam Along Path**, **Straighten UV Path**, **Clear UV Pins and Path**.
- UDIM tiles: UV islands can be spread over tiles 1001 and up.
- View, **UV Checker** shows a checker on the model.

## Baking

**Bake Maps** bakes an unwrapped object's maps: colour and roughness-metal from the paint, a tangent-space normal map and a 32-bit displacement map from the detail of its higher subdivision level. **Download Maps** saves them.

## Lighting and look (View menu)

- **Load Matcap**, **Load HDRI**, **Add Light**, **Remove Light**; the Lighting section of the panel sets them. A material can add subsurface scattering for skin, wax, jade or marble.
- **Gradient Background**, **Smooth Preview** levels, **Load Reference Image** and **Clear Reference Image**.

## Pictures and movies

- **Record Turntable**: the scene turning once, as a looping animated PNG.
- **Add Animation Key**, **Record Animation**, **Clear Animation Keys**: keyframed camera moves and sculpt layer strengths (a smile, a blink) rendered as a loop.
- **Record History Movie**: the model at every undo step, one frame per step.
- **Path Render**: a path-traced still of the scene.

Related: [[User-Manual]] · [[Manual-Files-and-Bridges]]
