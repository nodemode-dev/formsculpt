# Android

formsculpt for Android (since v1.42.0; its build fixed in v1.42.1) is the desktop's window and engine in a Kotlin shell. Chaquopy runs the engine service's Python inside the app on 127.0.0.1, with the Rust engine built as a Python module for Android (`native/crates/fsc-py`), and an Android WebView shows the window. It installs on Android 14 (API 34) or later, arm64-v8a only, and needs WebGL2 (OpenGL ES 3.0). formcompiler builds it as an **experimental** extra: a failed Android build does not block a release, and no check in this repository runs the APK on a device or an emulator. v1.42.1 exists because the v1.42.0 Android build did not complete.

## Layout

| Path | What lives there |
|---|---|
| `setup/build_android` | Builds the APK into `release-dist` as formsculpt-VERSION-android-arm64.apk |
| `setup/android_wheels.py` | Builds pydantic-core and the engine module (`fsc-engine`) for `aarch64-linux-android` |
| `setup/notices_android.py` | Notices for what the APK carries |
| `backend/formsculpt_android.py` | The engine service's start inside the app |
| `backend/requirements_android.txt` | The service's packages for Android |
| `backend/app/routers/android.py` | Staging a file for Android's save sheet |
| `android/app/build.gradle.kts` | minSdk 34, targetSdk 35, arm64-v8a, Chaquopy with Python 3.13 |
| `android/app/src/main/java/ai/nodemode/formsculpt/MainActivity.kt` | The WebView, the form factor, opening, saving and sharing files, the Termux bridge |
| `android/app/src/main/java/ai/nodemode/formsculpt/Engine.kt`, `Files.kt`, `SecretKey.kt`, `Termux.kt`, `EngineProvider.kt` | The engine start, files in and out, the family's key, Termux and engine-provider files |
| `frontend/src/ui/android.ts`, `frontend/src/ui/termux.ts` | The window's Android side and the Termux agents tab |
| `android/README.md`, `android/HASHOUT_LOG.md` | The shell's notes and decisions |

## Building

```shell
export ANDROID_SDK_ROOT=/path/to/android-sdk
setup/build_android [VERSION]
```

VERSION defaults to the one in `src-tauri/tauri.conf.json`. It needs Java 17, the Android SDK, Node 22, Python 3.13 as `python3.13`, and Rust with the `aarch64-linux-android` target; it installs the NDK unless `NDK_HOME` names one. Five steps: the window, the Android wheels (pydantic-core and the engine), staging in a staged folder under `android/` (never committed), the notices, and the APK. It signs with the family's release key when `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` are set (the `FORMSCULPT_ANDROID_*` names work too), and with Android's debug key otherwise. It is a heavy build (Rust for Android): run it under `flock` on a shared machine.

In a release, formcompiler runs `setup/build_android "$FORMCOMPILER_VERSION"` as its experimental `android` extra.

## How it works

1. The window reads `window.__FORM_PLATFORM__` before its first paint: the desktop layout at 1024 dp and wider with a mouse or touchpad, the Tablet Layout otherwise.
2. **Opening.** VIEW and SEND bring `content:` addresses only, copied into the app's Inbox up to 1 GiB. `.fsc` projects and GLB, glTF, OBJ, STL, 3MF, PLY and USDA meshes open.
3. **Saving.** Save and every export are written in the app's data folder, then `MainActivity` opens Android's save sheet with ACTION_CREATE_DOCUMENT and writes the chosen document.
4. **Agents.** The Termux agents tab lists Claude Code, Codex, OpenCode and Grok Build that Termux reports on its PATH, and starts them through Termux's `RUN_COMMAND` service. It needs Termux's "Run commands in Termux environment" permission and `allow-external-apps=true` in Termux.
5. `EngineProvider` (authority `ai.nodemode.formsculpt.engine`) answers formMCP, FormPortal and form.ext with the engine's address, window key and MCP path, only to apps signed with the same key.

## What works and what does not

| Area | On Android |
|---|---|
| Sculpting, painting, topology, files, every command | Yes, in the Rust engine on the device; slower than a computer for remeshing, booleans, baking and path renders. Not driven on a device by any check here. |
| Viewport | WebGL2 only; no WebGPU renderer |
| Saving and exporting | Android's save sheet (ACTION_CREATE_DOCUMENT) |
| Assistant, Ollama by address, Termux agents | Yes |
| Shell tabs, and the agent programs inside the app | No |

Related: [[Architecture]] · [[Desktop]] · [[Releasing]] · [[Manual-Desktop-and-Android]]
