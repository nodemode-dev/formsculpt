# formsculpt for Android

The Android app is the same window and the same engine as the desktop app. A small Kotlin shell starts Chaquopy, which runs formsculpt's engine service (`backend/app`, entered through `backend/formsculpt_android.py`) on `127.0.0.1` with formsculpt's Rust engine built as a Python module for Android (`native/crates/fsc-py`, module `fsc_engine`), and an Android WebView shows the window.

## Build

```bash
export ANDROID_SDK_ROOT=/path/to/android-sdk
setup/build_android            # release-dist/formsculpt-<version>-android-arm64.apk
```

`setup/build_android` builds the window, builds `pydantic-core` and `fsc-engine` for `aarch64-linux-android` with `setup/android_wheels.py`, stages the engine, the window and the notices under `android/staged/` (never committed), writes the APK's `THIRD-PARTY-NOTICES.txt` with `setup/notices_android.py`, and runs Gradle. It needs Java 17, Node 22, Python 3.13 as `python3.13`, Rust with the `aarch64-linux-android` target, and the NDK 28.2.13676358 (installed by the script when `NDK_HOME` is unset).

| Item | Value |
| --- | --- |
| Application id | `ai.nodemode.formsculpt` |
| Android | 14 (API 34) and newer, `targetSdk` 35, `arm64-v8a` |
| Toolchain | AGP 8.13.2, Kotlin 2.2.21, Chaquopy 17.2.0 with Python 3.13, Gradle 8.14.3, Java 17 |
| Signing | `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD` (or the `FORMSCULPT_ANDROID_*` names); Android's debug key otherwise |

## What works, and what does not

- Sculpting, painting, topology, files and every command run on the device in the Rust engine, with the engine's threads on the device's cores. A phone or tablet has fewer and slower cores than a computer, so remeshing, booleans, baking and the path renderer take longer there.
- The viewport draws with WebGL2 (OpenGL ES 3.0, required to install). formsculpt has no WebGPU renderer yet, so on Android the window says whether the WebView offers WebGPU and draws with WebGL2 either way. Without WebGL2 the viewport does not start and says so.
- Not available on Android: the terminal, and Claude Code, Codex, Cursor, Antigravity, Grok Build, OpenCode and Ollama in the dock's tabs (they are programs for a computer). The dock has the Assistant (any provider, Ollama by its address) and Termux agents instead.
- Files: `.fsc` projects and GLB, glTF, OBJ, STL, 3MF, PLY and USDA meshes open from other apps (VIEW and SEND, `content:` addresses only, copied into `Formsculpt/Inbox` up to 1 GiB). Save and exports are written in the app's data folder and offered to Android's save sheet.

## Layouts

The window reads `window.__FORM_PLATFORM__` before its first paint: the desktop layout on a window at least 1024dp wide with a mouse or touchpad (DeX, Chromebooks), the Tablet Layout touch-sized on a window at least 600dp wide, and the Tablet Layout on a phone, its menu row scrolling sideways. Every top-level menu shows in the window's own menu row on every form factor.

## Termux agents

Claude Code, Codex, OpenCode and Grok Build run inside Termux. The dock's Termux agents tab lists the ones Termux reports on its PATH, and starts them through Termux's `RUN_COMMAND` service. It needs the app to hold Termux's "Run commands in Termux environment" permission and `allow-external-apps=true` in `~/.termux/termux.properties`; until both are in place the tab shows those two steps instead.

## Engine discovery

`EngineProvider` (authority `ai.nodemode.formsculpt.engine`) answers formMCP, FormPortal and form.ext with the engine's address, window key and MCP path while the engine runs, only to apps signed with the same key.
