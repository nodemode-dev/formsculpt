# Manual: sculpting

The brushes, their settings and the guides that show where a stroke will land. The brushes are in the Sculpt menu, on the tool rail and in the Brush section of the panel.

## Brushes

| Brush | What it does |
|---|---|
| Orbit | Turns the view instead of sculpting |
| Draw, Clay, Clay strips | Build up form; Clay strips lays clay over a square footprint turned along the stroke, so it leaves flat-edged strips |
| Inflate, Pinch, Crease | Swell the surface, pull it together, cut a crease |
| Flatten, Planar, Trim | Work toward a fitted plane |
| Polish | Hard-surface polish: cuts what sticks out of the fitted plane and smooths without crossing creases |
| Smooth, Relax | Smooth the surface; relax the mesh |
| Grab, Snake hook | Drag the vertices under the first point; pull out a long form |
| Elastic | A grab that drags a wide, smooth, volume-like neighbourhood |
| Nudge | Slides vertices along the surface in the stroke direction without changing height |
| Noise | Adds noise at a feature size you set |
| Smudge | Smudges paint; it does not move vertices (with Mask and Paint, the brushes that leave the shape alone) |
| Layer | Builds a raised layer whose height over one stroke is capped |
| Layer reset | Scales down the active sculpt layer's contribution under the brush |
| Drag stamp, Drag dot, Curve stroke, Silhouette | Stamp tools and a stroke along a curve you draw first |
| Tube, Insert, Insert brush, VDM stamp | Add-menu tools: a tube, inserted meshes, a vector displacement map stamp |

Hold **Shift** with a sculpting brush to smooth (**Hold to Smooth**); let go and your brush comes back. Mask, Paint, Smudge and the shape and click tools keep Shift's own meaning. Change or remove the key in Keyboard Shortcuts. Ctrl inverts a brush while held, and Sculpt, **Invert Brush** inverts it for good. `]` and `[` make it larger and smaller.

## Brush settings (Brush section)

- **Radius**, **Strength**, **Paint strength**, **Lazy mouse**, **Invert (Ctrl)**.
- **Symmetry**: **Mirror X**, **Mirror Y**, **Mirror Z** (also Sculpt, Mirror X, Y and Z), **Local symmetry** and **Radial** (up to 150 copies).
- **Guides**: **Symmetry line** (red for X, green for Y, blue for Z, gold for radial sectors), **Surface cursor** (a dot and ring lying on the surface for every copy), **Mirrored cursors**, and **Brush reach** (a tint of exactly what the stroke will move, with the engine's own weights). Each is also a Sculpt menu toggle: Show Symmetry Line, Show Surface Cursor, Show Mirrored Cursors, Show Brush Reach.
- **Dyntopo** (Sculpt, **Dynamic Topology**): **Detail size**, **Detail mode**, **Dyntopo mode**, **Dyntopo method** and **Protect masked**, so the mesh gains detail where you sculpt.
- **Alpha**: the alpha, **Alpha angle**, **Alpha stretch**, **Alpha rotation**, **Alpha tiles**, **Alpha mid %** and **Invert alpha**. Sculpt, **Load Alpha** loads your own.
- **Stroke**: Dots (upright), Roll (along stroke) or Spray (scattered), with **Spacing %**, **Even deposit**, **Brush offset %**, **Stroke jitter %**.
- **Pressure**: **Pressure curve**, **Pressure strength**, **Pressure size**.
- **Falloff** (with a curve you can draw) and **Focal shift**; **Layer height %**.
- **Which vertices**: **Front faces only**, **Connected only**, **Same group only**, **Keep sharp edges**, **Depth mask**, **Area sample %**, **Accumulate**.
- **Radius behaviour**: **Snap radius**, **Constant 3D radius**, **Shared radius**.
- **Tool preset** saves and recalls a set of settings.

## Curves

Sculpt has **Apply Curve**, **Clear Curve**, **Edit Last Stroke as Curve**, **Curve from Mask Edge**, **Curve from Group Border**, **Snake Curve from Mask** and **Curve Bridge Between Two Groups**. The Curve stroke tool draws a curve that waits for Apply Curve, with handles you can move first.

## Capturing detail

Add, Build, **Capture VDM** captures the selected detail as a vector displacement map for the VDM stamp.

## Undo and history

Undo (Ctrl+Z) and Redo (Shift+Ctrl+Z) step back through strokes and commands; each stroke is one step. Edit, **Replay History** plays your steps back, and View, **Record History Movie** records them as a video.

Related: [[User-Manual]] · [[Manual-Masks-Groups-and-Topology]] · [[Engine-and-Commands]]
