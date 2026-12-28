# Development workflow

How changes are made in formsculpt and what CI checks. The branch model is in `.docs/BRANCHING.md`; releases are on [[Releasing]].

## Conventions

- **HASHOUT logs.** Source files carry no comments that explain decisions; the reasons and removed code live in the log beside the code: `native/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `backend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md`, `android/HASHOUT_LOG.md` and `setup/HASHOUT_LOG.md`. Read the log before editing a layer, and add an entry with the change.
- **Commands in one place.** A command is declared only in `native/crates/fsc-commands/`; see [[Engine-and-Commands]]. After a change there, run `./formsculpt agents sync`.
- **Skills first.** Code work routes through `.claude/skills/formsculpt-harness/SKILL.md`.
- **Surgical edits.** An existing file is changed one region at a time by hand: no patches, `sed`, codemods or scripted rewrites. New files are written whole.
- **Versions** are written with dots, `v1.42.1`; dates and times in the CHANGELOG and logs are US Eastern.
- **Commits** follow Conventional Commits with the version in the summary, with no attribution trailers and no "Generated with" line. nodemode-ai's own work is committed as `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, commits under the contributor's own name and GitHub email, and nobody else's commits are re-authored, re-signed, squashed or rebased.
- **Text.** No emoji and no em dash in tracked text; CI checks it.
- **Tests** are the engine suites (`native/crates/fsc-commands/tests/`), the service suite (`backend/tests/`) and the window smoke (`frontend/tests/window/`, `frontend/e2e/`). New tests are written only when the owner's test plan names them.

## Local checks

```shell
./formsculpt doctor           # the toolchain, installs and ports
./formsculpt engine check     # the engine checks CI runs
./formsculpt engine wasm      # the browser engine
./formsculpt test             # engine and service suites (test engine, test service, test window)
./formsculpt agents check     # the skill mirror, skills, MCP configs, manifest, dock module
./formsculpt bench perf small 3
```

Heavy builds (the engine, the browser engine, Android) on a shared machine go under `flock`.

## What CI runs

`.github/workflows/ci.yml` on every pull request and on pushes to `main` and `compile_v*` (never cancelled there, because formcompiler releases a commit only when this workflow passed on it):

| Job | What it checks |
|---|---|
| `frontend` | `npm ci`, `npm audit --audit-level=low`, `npm run build` |
| `engine` | `./formsculpt engine check`, the browser engine build, `./formsculpt test engine`, the catalogue binary, `./formsculpt agents check` |
| `perf` | The sculpting suite, native and browser, into the job summary |
| `backend` | The service with the engine module: compile, `formsculpt_engine.py --selfcheck`, boot and probe |
| `service-tests` | `./formsculpt test service` |
| `test` | `cargo test --release --locked --workspace --exclude fsc-py`, the family layers and service tests, and `setup/notices.py --check` |
| `window` | Builds the window and the engine module, then the window smoke tests with Playwright |
| `desktop-shell` | `cargo check --locked` of the Tauri shell with the WebKitGTK packages |
| `scripts` | Shell syntax, and no em dash in tracked markdown and no emoji in tracked text |

`.github/workflows/wiki.yml` publishes `.docs/wiki` to the GitHub wiki after a push to `main` that touches it.

## Pull requests

Open a pull request into `main` from a `feat/`, `fix/`, `docs/` or `chore/` branch. The owner's `fpush` (or `formpr`) signs, pushes and merges it with a merge commit when CI passes; never squash. Say in the body what was checked and what was not.

Related: [[Releasing]] · [[Troubleshooting]] · [[Engine-and-Commands]]
