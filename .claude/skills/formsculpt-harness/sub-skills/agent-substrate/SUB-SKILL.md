---
name: agent-substrate
description: "Covers the formsculpt agent substrate: the MCP server (Streamable HTTP at /mcp), the shared PyO3 engine session, the window's change epoch and consent dialog, the stdio shim, and agent configs. Load when changing MCP behaviour, protocol versions, consent, live window refresh or agents install and sync."
---

# Agent Substrate

## Purpose

Own how agents drive formsculpt. Hands back an MCP change that behaves the same with a window open or closed.

## Preconditions

State: built at 0.3.0. The tool list always comes from the engine's catalogue (`fsc_engine.catalogue()`, the same JSON `fsc-catalogue` prints; see `sub-skills/command-registry/SUB-SKILL.md`). At 0.9.0, a result carrying `png_base64` (get_view) is returned as an MCP image content block plus the other fields as text and structuredContent, so agents see the model.

## Procedure

1. Server: `backend/app/routers/mcp.py`, Streamable HTTP via POST `/mcp`, stateless JSON, Origin limited to this computer. Protocol versions 2026-07-28 (server/discover, cache hints) and 2025-11-25 (initialize). Methods: server/discover, initialize, ping, tools/list, tools/call, prompts/list, prompts/get (`sculpt_strategy`). Tool results carry the engine's JSON as text and as structuredContent; engine errors come back with isError and the code and message.
2. Stdio shim: `./formsculpt run mcp` (`mcp` is the same) runs `setup/mcp_stdio.py`, which forwards each line to `FSC_MCP_URL` (default `http://127.0.0.1:8260/mcp`) and starts `./formsculpt serve` or `backend` once if nothing answers. The packaged engine answers `formsculpt-engine run mcp` itself (`backend/engine_mcp.py`): the running app when there is one, else the lists from the route in its own process, and it opens the app for a tool call. `run mcp --check` prints the name, version and tool count as one line of JSON.
3. One engine: the window and MCP drive the same `fsc_engine.Engine` session in the backend. The window learns of outside changes through `GET /api/mcp/window?since=epoch` (polled about once a second; the epoch rises on every mutating dispatch and stroke) and refreshes the scene.
4. Keys: every `/api/` and `/mcp` request passes `WindowKeyGuard` (`backend/app/core/window_key.py`), deny by default; only `/api/window/key`, `/api/health`, `/api/version` and `/api/capabilities` are open. The window holds the window key (claimed once with the launcher's `#claim=` code, or read by the desktop shell from stdout); its writes carry an Origin. Pictures and the event stream use short signed tickets bound to one path (`POST /api/window/ticket`). Agents send `Authorization: Bearer` with the key in `[data]/mcp-agent.key` (0600, `backend/app/core/agent_key.py`), which opens `/mcp` and `/api/mcp/status` only.
5. Consent (`backend/app/services/agents.py`): with a window open (it polled in the last 4 s) every changing tool call waits up to 90 s while the window shows the tool, the agent's self-reported name as "Outside agent", and every argument in full (`frontend/src/ui/agent-link.ts`). Answers are Decline, Allow once, and Always for this tool (per tool, held in memory, never offered for tools that run code, install or change settings, and re-checked on every call). Decline refuses that tool for 120 s. With no window open a changing call is refused. Read-only tools never ask; the in-app token skips the change question but not the path rules. The WASM engine, when it lands, keeps this contract: the service stays the authority agents talk to.
6. Paths (`backend/app/services/agent_paths.py`, `agent_calls.py`): a path argument is checked exactly as given (absolute, no padding, no `.` or `..`, already normal). Inside the `Agent` folder or a granted folder (`agentFolders` in prefs, set by the window) it runs without a path question; anywhere else it is asked every time with Decline or Allow once. Before the answer only the argument strings are checked; files are resolved after it. Reads go through a private snapshot and writes through a private staging folder, published with no-follow, create-only opens into a parent whose identity is checked, so nothing is overwritten and no link is followed. A folder outside is asked about again with every file before publishing. bridge_send and gof_send keep their paths for later, so they are window-only (`agent_calls.WINDOW_ONLY`); bridge_sync is asked about every time (`STORED_PATHS`).
7. Every mutating command is one undo step on either path.
8. Agent configs and skills: `./formsculpt agents install` and `agents sync`. The operator skill `formsculpt-modeling` is generated; never hand-edit its tools.md.
9. Treat all tool arguments as untrusted input: `mcp.bad_args` refuses unknown, missing, mistyped and out-of-enum arguments as a tool error before anything runs, and `mcp.tool` refuses at load any tool without a title, four boolean hints, read-only and destructive both set, or `additionalProperties` other than false.
10. In a worker (`services/worker.py`, `on()` true only after its `start()`) nobody can be asked: the key holder's changes run, a path outside the `Agent` folder and the folders it was started with is refused, and the commands in `NEEDS_WINDOW` are left out of `tools/list` and answer one sentence. A new command that needs a person's answer goes there too.

## The dock

The window's terminal dock (Mod+J) holds shells, a Claude Code tab and a Chat tab. Its commands live on the service's small bus (`backend/app/services/commands.py`, `POST /api/commands/{id}`), not in the Rust registry, because they must never reach MCP: `terminal.*`, `claudecode.*`, `chat.*`, `agents.prefs`. Bytes travel over `WS /api/terminal/{id}` (local origins only); chat and terminal events over `GET /api/events`. Claude Code and Chat get `--mcp-config` for this service's `/mcp` with the `x-formsculpt-inapp` header and a per-run token, so they skip the outside-agent prompt; a recent decline still refuses them. Children lose `CLAUDE*` variables except the sign-in ones. A new window-only command is an `@command` in a `backend/app/services/cmd_*.py` imported by `app.main`, and its module is a hidden import in `setup/freeze_backend`.

## Gate

Done when the same call succeeds over HTTP and stdio, with and without a window, and consent denial blocks window execution.

## Hands back

The change plus the transcript of calls made on each path.

## Owned resources

None bundled. Related: `sub-skills/engine-service/SUB-SKILL.md`.
