# android HASHOUT_LOG

Living log for formsculpt's Android shell. The Kotlin carries no comments; the reasons live here, anchored by file and symbol.

## Org navi map

```
settings.gradle.kts, build.gradle.kts   one app module; AGP 8.13.2, Kotlin 2.2.21, Chaquopy 17.2.0
app/build.gradle.kts                    version from src-tauri/tauri.conf.json or -PformsculptVersion, arm64-v8a, signing, chaquopy block
app/src/main/AndroidManifest.xml        one activity, VIEW and SEND for .fsc and meshes, EngineProvider, loopback-only cleartext
app/src/main/java/ai/nodemode/formsculpt/
  FormsculptApp, Engine                 the engine once per process, Python started off the main thread
  MainActivity, Files                   the WebView, its bridge, files in and out
  EngineProvider, Termux, SecretKey     the suite's shared files, unchanged but for the package line
staged/                                 written by setup/build_android, never committed
```

## 1. FormPDF's shell, with formsculpt's Rust engine as a Python module · _v1.42.0, logged 2026-12-15 (the whole folder)

kind: feat · logged: v1.42.0 · 2026-12-15

formsculpt's engine service already runs every command through `fsc_engine`, the PyO3 module of `native/crates/fsc-py`, so Android runs the same service under Chaquopy and `setup/android_wheels.py` builds the module for `aarch64-linux-android` against Chaquopy's `libpython3.13.so`, as FormPDF builds `pydantic-core`. The engine module is always rebuilt from the tree, never taken from an earlier wheel of the same version. The browser engine (`fsc-wasm`) is not built for the APK: the window always finds the service on the page's own origin, so it uses the native module with its threads.

## 2. The engine's data key comes from the Android Keystore · _v1.42.0 (Engine.whenReady; SecretKey.kt; formsculpt_android.start)

Provider keys are sealed by the suite's `form_secrets.py` in `Formsculpt/secrets.sealed`. `FormSecretKey.load` unwraps the data key with an Android Keystore key before Python starts; the bytes go to `formsculpt_android.start` in the process and are zeroed after, never through an environment variable or to another program, and no key file is written. If the key cannot be unwrapped the engine does not start and the message is shown as it is; nothing is replaced.

## 3. Files in and out · _v1.42.0 (MainActivity.take, hand, Bridge.save; Files.bringIn, copyOut)

A file shared to formsculpt arrives as a `content:` address. Anything else is refused before any copy. `Files.bringIn` copies it into `Formsculpt/Inbox` under its display name (made safe, numbered when taken), stopping at 1 GiB, and hands the path to the window's own openers. Save and exports write into the data folder; the window then offers the file to Android's save sheet (`ACTION_CREATE_DOCUMENT`), and only paths inside `Formsculpt` are ever copied out.

## 4. The window and its notices are extracted · _v1.42.0 (app/build.gradle.kts extractPackages)

The service serves the window with Starlette's `StaticFiles` and the notices from a file path, so `formsculpt_dist` and `formsculpt_notices` are listed in `extractPackages` beside `app`, and Chaquopy puts them on the file system instead of reading them from the APK.

## 5. Engine discovery and Termux · _v1.42.0 (EngineProvider.kt; Termux.kt; AndroidManifest queries)

Copied from `/home/claude/sprint/shared/` per its CHANGES.md: no custom permission, the provider exported and answering only callers signed with the same key, `EngineProvider.clear()` when the engine stops, fails to start or its thread ends. `Termux.probe` calls back on the main thread.

## 6. WebGL2 is required · _v1.42.0 (AndroidManifest uses-feature glEsVersion)

The viewport needs WebGL2, which the WebView provides on OpenGL ES 3.0. The manifest says so, so a device without it is not offered the app. formsculpt has no WebGPU renderer, so WebGPU in the WebView is reported, not used.

## 7. The Chaquopy runtime's second source · _v1.42.1, logged 2026-12-16 (setup/android_wheels.py target)

The family's Android builds all fetch the same Chaquopy runtime zip at once, and Maven Central answered some of them with 429 Too Many Requests and once with 404, so their wheel step stopped. `target()` now tries Maven Central three times, then Google's mirror of Maven Central, which serves the identical file, and refuses any download whose SHA-256 is not `TARGET_SHA256`, the pin for Chaquopy 3.13.16-0.

## 8. maturin 1.16.0 for the Android wheels · _v1.42.1, logged 2026-12-16 (setup/build_android step 2)

pydantic-core 2.50.5's sdist declares `requires = ['maturin>=1.16.0,<2']`, and `build_android` installed `maturin==1.11.5` in its venv, so the pydantic-core wheel build failed. The Android venv now installs `maturin==1.16.0`, as the family's other Android builds do; the desktop requirements keep their own pin.
