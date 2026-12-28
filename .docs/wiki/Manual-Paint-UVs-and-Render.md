# Manual: paint, UVs and rendering

Colour and material on the surface, UV layouts and baked maps, and pictures and movies of the model. The descriptions follow the command registry in `native/crates/fsc-commands/`.

## Painting

- The **Paint** brush paints colour, roughness, metalness, opacity and emissive, per vertex by default (the Paint section of the panel picks the channels). **Paint strength** is in the brush settings. The **Eyedropper** picks the paint at a point.
- **Fill Paint** paints a whole object (masked areas are protected); **Clear Paint** resets it to the clay colour.
- **Paint Layers** (Paint menu): **Add Paint Layer**, **Delete Paint Layer**, **Merge Paint Layer Down**, **Flatten Paint Layers**, **Move Paint Layer Up** and **Down**. A layer has its own blend mode (23 of them) and opacity. While an object has paint layers, remeshing, dividing, changing level and Dyntopo are refused; Flatten Paint Layers first.
- **Project Image** paints an image onto the surface from the view, like a slide projector; **Tile Image** repeats it.
- **Spotlight** holds images on a dial over the view for projection painting and sculpting.
- A texture keeps paint per texel in UV space instead of per vertex, once the object has UVs.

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
