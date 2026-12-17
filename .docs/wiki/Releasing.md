# Releasing

formsculpt builds nothing for release in its own repository. formcompiler (nodemode-dev/formcompiler) builds and drafts every release from its entry for formsculpt; this repository's job is to land a version bump on `main` with CI green.

## The release flow

1. **The work.** Work branches land on `main` through pull requests merged with a merge commit, never squashed.
2. **The release commit.** The last commit of a series is `chore(release): X.Y.Z`. It changes every version site at once and adds the CHANGELOG section.
3. **The pull request.** The owner's `fpush` (or `formpr`) signs the commits, pushes, opens the pull request and merges it when CI passes.
4. **The build.** The owner runs `formai-build`. It offers formsculpt when the version on `main` is new and, once confirmed, creates or moves `compile_vX.Y.Z` to main's head and starts formcompiler. Nobody pushes a `compile_v*` branch by hand.
5. **The gate.** formcompiler checks the branch name against the version in `src-tauri/tauri.conf.json` and waits for `ci.yml` to pass on that exact commit.
6. **The builds.** macOS arm64 and x64, Linux x64 and Windows x64, plus the experimental `android` extra, `setup/build_android "$FORMCOMPILER_VERSION"` (see [[Android]]). A failed experimental extra does not block the release.
7. **Publish.** formcompiler drafts `formsculpt-vX.Y.Z` on its release page; the owner reviews and publishes it, and formcompiler tags the built commit `vX.Y.Z`. The app reads updates from `https://dl.formai.studio/formsculpt/updates/latest.json`.

formcompiler holds the signing identities and the Android release key (`FORMAI_ANDROID_*`); none of them live here.

## Version sites

The v1.42.1 release commit (`git show --stat e111b99`) changed these:

| File | What changes |
|---|---|
| `src-tauri/tauri.conf.json` | `version` (formcompiler and `setup/build_android` read it here) |
| `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` | The shell crate |
| `native/Cargo.toml`, `native/Cargo.lock` | `[workspace.package] version` and every engine crate in the lock |
| `frontend/package.json`, `frontend/package-lock.json` | `version` (two fields in the lock) |
| `frontend/src/version.ts` | `VERSION` |
| `backend/app/__init__.py` | The service's version |
| `backend/requirements_android.txt` | The engine module's pinned version for the Android build |
| `integrations/blender/formsculpt_link/blender_manifest.toml` | The Blender add-on's version |
| `.claude/skills/formsculpt-modeling/references/tools.md` and its `.agents/skills` mirror | The version line `./formsculpt agents sync` writes |
| `README.md` | The version badge and the `Status: Live - vX.Y.Z` badge |
| `CHANGELOG.md` | The release's section, `## X.Y.Z · YYYY-MM-DD` (US Eastern), with Added, Changed and Fixed written for the person using the app |

Related: [[Development-Workflow]] · [[Desktop]] · [[Android]]
