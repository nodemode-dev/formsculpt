# Manual: desktop, Android and touch

formsculpt is the same window and engine everywhere. This page says what differs. The developer side is on [[Desktop]] and [[Android]].

## macOS, Windows and Linux

| | macOS | Windows | Linux |
|---|---|---|---|
| Menus | In the menu bar at the top of the screen | In formsculpt's own title bar, in every layout | In formsculpt's own title bar, or View, Use the Desktop's Titlebar |
| Install | `.dmg` | MSI or setup `.exe` | AppImage, `.deb` or `.rpm` |

- The desktop app starts its own engine and stops it on exit.
- A double-clicked `.fsc` opens in the one running window (macOS).
- The AppImage can add itself to the applications menu (Preferences).

## In a browser, from source

`./formsculpt` serves the window on http://localhost:5260 with the engine service on 127.0.0.1:8260. Built with `./formsculpt engine wasm`, the engine also runs in the browser itself (open `http://localhost:5260/?engine=wasm`), in its own worker, using every core when the page is cross-origin isolated (as the dev server serves it) and one core otherwise.

## Android

formsculpt for Android runs on Android 14 or later, arm64, and needs WebGL2 (OpenGL ES 3.0). It is built by formcompiler as an experimental extra and is not tested on a device by this repository's checks.

- **Layout.** At least 1024 dp wide with a mouse or touchpad (DeX, Chromebooks): the desktop layout. On tablets and phones: the Tablet Layout, touch-sized, with every menu in the window's own row, which scrolls sideways on a phone.
- **Speed.** Sculpting, painting, topology and every command run on the device in the Rust engine. A phone or tablet has fewer and slower cores, so remeshing, booleans, baking and the path renderer take longer.
- **Drawing.** The viewport draws with WebGL2; the window says whether the WebView offers WebGPU, but formsculpt has no WebGPU renderer yet. Without WebGL2 the viewport does not start and says so.
- **Opening files.** `.fsc` projects and GLB, glTF, OBJ, STL, 3MF, PLY and USDA meshes open from other apps (Open with or Share), up to 1 GiB.
- **Saving.** Save and every export are written in the app's data folder and handed to Android's save sheet (ACTION_CREATE_DOCUMENT), where you pick the folder and name.
- **Agents.** The dock has the Assistant, Ollama by its address, and Termux agents. Shell tabs and the desktop agent programs are not on Android.
- **FormMaterials.** FormMaterials and FormMaterials Shapes say that they are not on Android, which does not let an app run a program it downloads.

## Touch and pens

The Tablet Layout puts the brushes on large tiles. Window, **Input Bindings** maps the pen's buttons with a tap and a hold each (the barrel button held while drawing can smooth). Pen pressure feeds **Pressure strength** and **Pressure size** in the brush settings.

Related: [[User-Manual]] · [[Android]] · [[Desktop]]
