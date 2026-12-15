---
name: android-providers-menus
description: "Covers formsculpt for Android (android/, setup/build_android, setup/android_wheels.py, backend/formsculpt_android.py), the model providers and the Assistant (backend/app/services/providers.py, keys.py, routers/providers.py, frontend/src/ui/providers.ts, assistant.ts), the agent dock's OpenCode, Ollama and Grok Build entries, and the titlebar and menus per platform (src-tauri/src/titlebar.rs, frontend/src/ui/titlebar.ts, native-menu.ts). Load for any Android, provider, key storage, dock program or titlebar change."
---

# Android, providers and menus

## Purpose

Keep the suite contracts (C2 providers, C3 dock, C4 menus, C5 Android and key storage, C9 engine discovery) true in formsculpt. Hands back a change that builds on the desktop and keeps the Android shell, the providers and the menus in step.

## Preconditions

Read `android/README.md`, `android/HASHOUT_LOG.md` and `backend/HASHOUT_LOG.md` first.

- Android: FormPDF's Kotlin and Chaquopy shell. Chaquopy runs the engine service with `fsc_engine` built for `aarch64-linux-android` by `setup/android_wheels.py` (always rebuilt from the tree); the WebView loads the window from `127.0.0.1`. `minSdk` 34, `arm64-v8a`, application id `ai.nodemode.formsculpt`. `Termux.kt`, `EngineProvider.kt` and `SecretKey.kt` are the suite's shared files: change only their package line, never their body.
- Keys: `backend/app/core/form_secrets.py` is the suite's shared store, copied unchanged. `services/keys.py` configures it (desktop at engine start; Android with the data key `FormSecretKey.load` unwrapped, passed to `formsculpt_android.start`). Never write a key store of your own, never put a key in `os.environ`, a log or a child process.
- Providers: nine presets and any number of your own, stored as `providers` and `assistant` in `preferences.json`. OpenCode at `https://opencode.ai/inference/openai/v1`, its model list at `https://opencode.ai/inference/v1/models`; `gpt-` models use `/responses`, models listed as Anthropic use `https://opencode.ai/inference/anthropic/v1/messages`, the rest `/chat/completions`. A stored `https://opencode.ai/zen/v1` keeps working.
- The Assistant (`POST /api/assistant`) is off until Preferences, Providers turns it on; it reaches the scene only through `list_commands`, `describe_command` and `run_command`, which call the MCP tools as an in-app caller.
- Dock: the shared module in `frontend/src/dock` is hash-locked. OpenCode and Ollama are registered at run time in `agent_programs.py` (`agent_lookup.register`), Grok is relabelled Grok Build, and the adapter lists them. On Android the dock offers the Assistant, Ollama by address and Termux agents only.
- Menus: one command list feeds the menus, shortcuts, palette, Assistant and native menu. macOS: global menu bar only, decided in `index.html` before first paint (`has-native-menus`). Linux and Windows: the window is built without decorations and the app bar is the titlebar in every layout, with `CaptionButtons`; Linux keeps "Use the desktop's titlebar" in `titlebar.json`, read when the window is built. Android: the app bar with every top-level menu on every form factor, scrolling sideways.

## Procedure

1. A new provider field: extend `providers.normalised`, the Providers dialog and the i18n tables in one change.
2. A new Android file type: the manifest's VIEW and SEND filters, `Files.known` and `byType`, and `ui/android.ts` MIME table.
3. A Rust change in `fsc-commands` reaches Android through `setup/android_wheels.py`; check it with `cargo check -p fsc-py --target aarch64-linux-android` and a PyO3 config file.
4. A new window command: add it to the command list and a menu in `ui/menus.ts`; never draw a menu bar inside a macOS window.

## Gate

`npm run build`, `cargo check` in `src-tauri`, the engine started from source, `formsculpt_android.start` run on Linux with a 32-byte key, and `cd android && ./gradlew --no-daemon -q help`. The APK itself is built by formcompiler.

## Hands back

What changed per contract, what ran, and what only a device can prove.
