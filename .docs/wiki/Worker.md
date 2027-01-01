# The worker

The worker is FormSculpt's engine with no window. Another program on the same computer, such as FormCharacter, starts one for its own work, gives it sculpt jobs over MCP and stops it. It has its own data folder, port, lock and key, so it runs beside an open FormSculpt and never touches it. Since v1.62.0.

## Starting one

```shell
./formsculpt worker --data /full/path/to/a/folder --allow /full/path/to/your/files --parent 1234
```

| Where | The command |
|---|---|
| From source | `./formsculpt worker ...`, or `formsculpt.bat worker ...` on Windows |
| The installed app | `formsculpt-engine worker ...`, the program beside the app |
| The Linux AppImage | `FormSculpt.AppImage worker ...`, which hands over to the engine inside it |

| Word | What it does |
|---|---|
| `--data FOLDER` | Needed. The worker's own folder, a full path; it is made when missing. FormSculpt's own data folder is refused |
| `--allow FOLDER` | A folder whose files the worker may read, and where it may write new ones. Give it again for more folders. Its own `Agent` folder inside the data folder is always allowed |
| `--parent PID` | Stop when this process is gone. The default is the program that started the worker; `0` watches nobody |
| `--idle SECONDS` | Stop after this long with no call. The default is 900; `0` is never |
| `--port N` | The port on 127.0.0.1. The default is any free one; 8260 is refused, since it is FormSculpt's own |
| `--packs FOLDER` | Read the character data packs from this folder, for example FormSculpt's own `packs` folder. The worker never changes it |

Always give `--parent` from Windows, or when a script stands between your program and the worker.

## The answer

The worker writes one line of JSON to its output when it is ready, and nothing else there. From source that is about a second. The packaged engine on Linux and macOS unpacks itself first and takes longer, so wait up to 90 seconds before you give up:

```json
{"ready": true, "app": "formsculpt", "version": "1.62.0", "url": "http://127.0.0.1:41873", "mcp": "http://127.0.0.1:41873/mcp", "port": 41873, "pid": 5120, "data": "/full/path", "key_file": "/full/path/mcp-agent.key", "agent_folder": "/full/path/Agent", "folders": [], "parent": 1234, "idle_seconds": 900}
```

When it cannot start, the line is `{"ready": false, "app": "formsculpt", "error": "one plain sentence"}` and the exit code is 2. The ready line is also in `worker.json` in the data folder while the worker runs. Its messages go to the error output and to `Logs/formsculpt-engine.log` in the data folder; read or discard the error output, so that a full pipe cannot hold it up.

An older FormSculpt does not know the word `worker` and opens its window instead. Ask for the version first: from v1.58.0 on, `formsculpt-engine run mcp --check` prints it as JSON and opens nothing. Inside an AppImage, where only the app's own program can be reached, read the version from the file's name.

## Using it

Every call needs the key from `key_file` as `Authorization: Bearer <key>`. The key is new at every start and only your user account can read the file. The worker listens on 127.0.0.1 only.

| Address | What it does |
|---|---|
| `GET /api/health`, `GET /api/version` | No key needed. Health says `"worker": true` and whether it is `busy` |
| `POST /mcp` | MCP, as in the app: `tools/list` and `tools/call`. One POST is enough, no session is kept |
| `POST /api/engine/import` | A file as a form upload named `file`: a mesh joins the scene, an `.fsc` opens |
| `GET /api/engine/export?format=glb` | The scene as `glb`, `obj`, `stl`, `ply`, `3mf`, `fbx` or `usda`; `ids=1,2` picks objects |
| `GET /api/engine/project` | The scene as an `.fsc` |
| `GET /api/engine/view`, `/mesh/{id}`, `/maps/{id}`, `/catalogue` | A picture, an object's raw mesh, its baked maps as a zip, the command list |
| `POST /api/worker/stop` | Stop now |

A call and its answer:

```shell
curl -s "$MCP" -H "Authorization: Bearer $(cat "$KEY_FILE")" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"fill_holes","arguments":{}}}'
```

The result is in `result.structuredContent`. When `result.isError` is true, its `message` is a sentence you can show a person.

A usual job, in order: `new_scene`, `import_mesh`, `mesh_check`, `fill_holes` or `repair_mesh`, `remesh_voxel`, `quad_remesh` or `field_remesh`, `decimate`, `uv_unwrap`, then `export_mesh` (the path's ending chooses GLB, OBJ and the rest) and `save_project` for an `.fsc`. To smooth a whole object, call `sculpt_stroke` with `brush` `smooth`, one point at its centre and a `radius` of four times its size; `relax` evens the triangles without wearing the shape down.

- A worker holds one scene and runs one call at a time. Start a second worker, with its own folder, to do two jobs at once.
- Paths are full paths inside the allowed folders, links are refused, and an existing file is never replaced. Use a new name for each result, or the upload and download addresses above.
- Nothing is kept when it stops: there is no autosave. Save or export first.

## What needs the window

`bridge_send`, `bridge_sync` and `gof_send` share files with other apps from the window, and `inspect_dna`, `import_dna` and `export_dna` need a person to accept a warning. A worker leaves these six out of its list and answers each with one sentence. `character_pack` does not download or remove packs there. The other 250 commands work as they do in the app, without a question, because the program that started the worker holds its key.

## Stopping

`POST /api/worker/stop`, a SIGTERM, the parent going away or the idle time all end it the same way: it finishes within five seconds, even in the middle of a job, and takes its key, its lock and `worker.json` with it. The exit code is 0. The packaged engine on Linux and macOS then clears the files it unpacked, so its process can stay a little longer; the folder is free for a new worker already. If you kill the process instead of asking, give it a few seconds before you start another worker on the same folder.

## Where it lives

| Path | What lives there |
|---|---|
| `backend/engine_worker.py` | The words, the start, the ready line and the ways to stop |
| `backend/app/worker_app.py` | The worker's small service: its routes and its key guard |
| `backend/app/services/worker.py` | What needs a window, and the folders it may use |
| `src-tauri/src/packaged.rs` | `worker` on the installed app's own program |

The app, `./formsculpt mcp` and the hand-offs to other apps do not change.

Related: [[Engine-Service]] · [[Agents-and-MCP]] · [[Desktop]]
