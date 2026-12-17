# Manual: the Assistant, agents, scripts and plugins

Every way something other than your hand can change a sculpt: the Assistant, agent programs in the terminal dock, outside agents over MCP, Python scripts and plugins. All of them call the same command registry the menus use, and each change is an undo step. The developer side is on [[Agents-and-MCP]].

## The Assistant

1. Edit, **Providers...**: pick a provider and a model, save its key, and turn the Assistant on (see [[Manual-Preferences-and-Layouts]]).
2. Window, **Assistant** opens its tab in the dock. Say what you want; the model changes the scene through formsculpt's own commands.

## The terminal dock

Window, **Show or Hide Terminal** (Ctrl+J) opens the dock under the viewport; its side button moves it to a column at the viewport's right in every layout, and back. Its tabs:

- **Shell** tabs (Window, **New Terminal**).
- **Claude Code** (Shift+Ctrl+J) and **Chat with Claude** (Alt+Ctrl+J), and Codex, OpenCode, Grok Build, Cursor and Antigravity, each already connected to formsculpt's MCP server with a token made for that tab that ends when the tab closes.
- **Ollama** with the model chosen for the Ollama provider, and the **Assistant**.
- A program that is not installed gets an **Install** button that runs its maker's installer in a tab.

formsculpt never bundles or signs in to these programs.

## Outside agents over MCP

An agent outside formsculpt (Claude Code, Codex, OpenCode, Cursor, Antigravity, Grok Build) sculpts through the MCP server: every command in the registry is a tool.

1. In the formsculpt folder, run `./formsculpt agents install` (`--dry-run` says what it would change). It registers formsculpt with Claude Code, Codex, Cursor, Antigravity and Grok Build, keeps every other entry, and leaves alone a `formsculpt` server it did not write. The repository's own `.mcp.json` (read by Claude Code and Grok Build), `.codex/config.toml` and `.cursor/mcp.json` are already wired.
2. Or point a client at `./formsculpt mcp`, an MCP server on stdio that starts the engine when it is not running.
3. When an agent wants to change your sculpt, the window asks first in a box in the middle: **Deny**, **Allow once** or **Always allow**. The Outside agents setting in the dock decides whether it asks.

## Scripts

`./formsculpt script FILE [JSON]` runs a Python script against formsculpt. The script sees `fsc` (`fsc.call(name, **args)` runs any registry command by its MCP name) and `args` (the JSON after the file). With the engine running, the window updates as the script goes; otherwise the script runs an engine of its own, and a save or export keeps the result. The file is named relative to where you typed the command.

## Plugins

Window, **Run Plugin** runs a plugin, with its parameters in a small form; **Reload Plugins** reads them again. Plugins are Python files in `plugins/` beside the app (rock, rivets and pedestal come with it), or in the plugins folder under `.formsculpt` in your home folder, or the folder `FSC_PLUGIN_DIR` names. The first line of a plugin's docstring is its title, `PARAMS` lists its parameters, and `run(fsc, args)` calls the engine's commands.

## On Android

The dock has the Assistant, Ollama by its address, and **Termux agents**: Claude Code, Codex, OpenCode and Grok Build installed in Termux, started there once formsculpt holds Termux's "Run commands in Termux environment" permission and Termux allows external apps. Shell tabs and the desktop agent programs are not on Android. See [[Manual-Desktop-and-Android]].

Related: [[User-Manual]] · [[Agents-and-MCP]]
