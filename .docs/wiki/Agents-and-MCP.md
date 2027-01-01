# Agents and MCP

Agents sculpt in formsculpt through the same command registry the window uses: every command in `native/crates/fsc-commands/` is an MCP tool by its MCP name. This page maps the parts; the person's guide is [[Manual-Assistant-and-Agents]].

## Layout

| Path | What lives there |
|---|---|
| `backend/app/routers/mcp.py` | `POST /mcp` (MCP over HTTP), the window's consent answers, the sculpting strategy text given to agents |
| `setup/mcp_stdio.py` | `./formsculpt mcp`: MCP over stdio, which starts the engine when none is running |
| `setup/agents.py` | `./formsculpt agents install`, `sync` and `check` |
| `agents/manifest.json` | The tools (256), the transports (stdio and HTTP), the command that starts the installed app's MCP server, the skills and the dock's tabs, for other family programs to read |
| `agents/commands.json` | The engine's command list, from which the service answers `tools/list` when the engine module is not built |
| `.claude/skills/formsculpt-modeling/` | The skill for sculpting through MCP (mirrored to `.agents/skills/`), with its tool reference |
| `.claude/skills/formsculpt-harness/` | The skill for changing formsculpt's code |
| `.mcp.json`, `.codex/config.toml`, `.cursor/mcp.json` | This repository's own client entries, already wired to `./formsculpt mcp` |
| `frontend/src/dock/`, `frontend/src/dock-adapter.ts` | The family's shared dock (terminal, Chat, agent tabs, the Outside agents question) and its adapter |
| `backend/app/services/agent_programs.py`, `backend/app/services/agent_lookup.py`, `backend/app/services/claude_code.py`, `backend/app/services/terminal.py` | Finding and installing agent programs, Claude Code and Chat, terminal processes |
| `backend/app/services/scripting.py`, `setup/run_script.py` | Python scripts and plugins against the registry |

## Connecting a client

- **In this folder**, Claude Code and Grok Build read `.mcp.json`, Codex `.codex/config.toml` and Cursor `.cursor/mcp.json`; each runs `./formsculpt mcp`.
- **Anywhere**: `./formsculpt agents install` registers formsculpt for your user account with Claude Code (`claude mcp add --scope user`, and copies the modeling skill), Codex (the config under `.codex` in your home), Cursor (under `.cursor`), Antigravity (under `.gemini`) and Grok Build (under `.grok`, or `GROK_HOME`). It keeps every other entry, backs up a file it changes, changes nothing on a second run and leaves alone a `formsculpt` server it did not write. `--dry-run` says what it would do.
- **OpenCode** runs in the dock connected to formsculpt's tools; `agents install` does not register it outside the dock.
- **The installed app**: the bundled engine is an MCP server on stdio: `formsculpt-engine run mcp` (`mcp` and `--mcp` do the same). It lists its tools with no window open and opens FormSculpt when a tool is called; `formsculpt-engine run mcp --check` prints its name, version and tool count as one line of JSON. From a checkout the same words are `./formsculpt run mcp` and `./formsculpt run mcp --check`.
- **Another program, with no window**: `./formsculpt worker --data FOLDER` (`formsculpt-engine worker` in the installed app) runs a private engine with its own folder, port and key beside an open formsculpt; see [[Worker]].

## Keys and consent

- `/mcp` needs the agent key; the stdio bridge sends it. Without it the request is refused with a sentence that says how to connect.
- A dock tab gets a token made for that tab, ending when the tab closes.
- The Outside agents setting in the dock decides whether a change from an outside agent asks the person first: Deny, Allow once or Always allow.

## FormMaterials

`formmaterials_info`, `formmaterials_preview`, `formmaterials_apply` and `formmaterials_shape` are in the engine's registry like every command, but the service runs them (`backend/app/services/patina.py`), because they start a separate program; `formmaterials_apply` and `formmaterials_shape` end in `surface_material` and `import_mesh`, which are the engine's. An agent finds one of the 3,000 presets by words, may change its text or write a recipe of its own, and previews it. Only the person can download FormMaterials, from the window; until then the tools say so. `surface_material` works without FormMaterials, from any PNG maps.

## Keeping it in step

After changing the registry: `./formsculpt agents sync` regenerates the modeling skill's tool reference, mirrors `.claude/skills` to `.agents/skills` and writes `agents/manifest.json` and `agents/commands.json`. `./formsculpt agents check` validates the mirror, the skills, the MCP configs, the manifest and the dock module; CI runs it.

## On Android

The stdio bridge and the agent programs inside the app are not on Android. Agents there run inside Termux (Claude Code, Codex, OpenCode, Grok Build); `EngineProvider` gives other Form apps signed with the same key the engine's MCP path. See [[Android]].

Related: [[Architecture]] · [[Engine-and-Commands]] · [[Engine-Service]] · [[Worker]]
