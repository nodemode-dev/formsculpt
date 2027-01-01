# Getting Started

## Download the app

Most people should install the app. Every build is compiled and released by formcompiler; this repository holds the source.

| Platform | Get it |
|---|---|
| macOS | https://formai.tools/get/formsculpt/macos |
| Windows | https://formai.tools/get/formsculpt/windows |
| Linux | https://formai.tools/get/formsculpt/linux (AppImage, `.deb` or `.rpm`) |
| Android | The formsculpt-X.Y.Z-android-arm64.apk on the release, when formcompiler's experimental Android extra built one: Android 14 or later, arm64 only, with WebGL2. Allow installs from your browser or file manager, then open the APK. Not tested on a device by this repository's checks; see [[Android]]. |

Every release is listed at https://github.com/nodemode-dev/formcompiler/releases?q=formsculpt-v (look for `formsculpt-vX.Y.Z`).

## Run it from source

Requirements: Rust 1.99.1 (pinned in `rust-toolchain.toml`, so `rustup` installs it), Node 20.19 or 22.12 or newer, Python 3.12 or newer.

```bash
./formsculpt_oc_install
./formsculpt doctor
./formsculpt
```

The frontend opens on http://localhost:5260 and the engine service on http://127.0.0.1:8260. Both bind to the loopback address only.

On Windows use `formsculpt_oc_install.bat` and `formsculpt.bat`, with the same commands as below.

To run with no service, build the browser engine with `./formsculpt engine wasm`, start `./formsculpt frontend`, and open `http://localhost:5260/?engine=wasm`.

For the desktop app: `./formsculpt install-desktop`, then `./formsculpt desktop build` (or `./formsculpt desktop dev` against the dev servers). On Linux this needs the WebKitGTK 4.1 packages; `./formsculpt install-desktop` prints the line for your system (on Debian and Ubuntu, `libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf`).

## Commands

| Command | What it does |
|---|---|
| `./formsculpt` (or `./formsculpt boot`) | The engine service on 8260 and the window on 5260 |
| `./formsculpt install`, `./formsculpt install-desktop` | Installs the service and the window; the desktop tooling |
| `./formsculpt backend`, `./formsculpt frontend` | One of the two alone |
| `./formsculpt engine build`, `./formsculpt engine check`, `./formsculpt engine wasm`, `./formsculpt engine pgo` | The engine module for the service, the engine checks, the browser engine, a profile-guided build |
| `./formsculpt build`, `./formsculpt serve` | Builds the window; serves it from the service alone |
| `./formsculpt freeze`, `./formsculpt desktop dev`, `./formsculpt desktop build`, `./formsculpt app` | The frozen engine, the desktop window, its bundles, and build-and-install |
| `./formsculpt test [engine, service or window]` | The test suites |
| `./formsculpt bench perf small 3` | The sculpting benchmark |
| `./formsculpt mcp`, `./formsculpt agents install`, `./formsculpt agents sync`, `./formsculpt agents check` | MCP over stdio and the agent setup (see [[Agents-and-MCP]]) |
| `./formsculpt worker --data FOLDER` | The engine with no window, for another program (see [[Worker]]) |
| `./formsculpt script FILE` | Runs a Python script against the engine |
| `./formsculpt i18n extract` | Collects the interface strings |
| `./formsculpt doctor`, `./formsculpt clean` | Checks the toolchain and ports; removes build output |
| `setup/build_android` | The Android APK; see [[Android]] |

Heavy builds (the engine, the browser engine, the desktop bundles, Android) go under `flock` on a shared machine.
