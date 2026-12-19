# Castle node

A small program that lets Castle's COMMAND room run the companion on another computer: Castle starts a CLI
session there (Claude Code, Codex, Antigravity or Grok), watches its terminal, and the member steers it from
COMMAND as if it were a DEV tab. One program for Linux (x86_64, static) and Windows.

How it gets onto a computer:

- **Linux:** COMMAND > Add a node > *Set it up for me*. Castle signs in with the member's own SSH key, copies the
  program over and makes a `castle-node` user (no sudo, locked password), a systemd service and a key for itself.
  On a computer Castle has not met, it first shows the computer's SSH key fingerprint and goes on only on the
  member's yes; from then on ssh runs with strict host key checking.
- **Windows, the computer Castle is on:** COMMAND > *This computer is a node*. Castle runs the node as its own
  child while Castle is open. Nothing starts with Windows.
- **Windows, another computer:** run `castle-node-windows-x64.msi`. It installs for this user only, with no admin
  rights, into `%LOCALAPPDATA%\Programs\Castle node`; makes a Task Scheduler task, *Castle node (<user>)*, that
  starts the windowless `castle-node-agent.exe` at this user's sign-in with normal rights; starts it; and shows a
  pairing code for COMMAND > Add a node > *I have a pairing code*. The Start menu gets *Castle node - pairing
  code*, *Start Castle node* and *Stop Castle node*. An upgrade keeps the pairings. Uninstall (Settings > Apps)
  stops the node and removes the task and the programs; the data stays in `%LOCALAPPDATA%\CastleNode`.
  Without the installer, a double-click on `castle-node.exe` installs it to run until sign-out, with no start at
  sign-in.
- The installer and *This computer is a node* share the data folder and port, so a computer uses one of them:
  turning the switch on stops a node the installer started.

The program comes from this repository's `castle-node-v*` releases (`.github/workflows/castle-node.yml`);
Castle pins one release per platform in `src-tauri/src/node_release.rs`.

## Keys and pairing

- Every call carries a rig key: `Authorization: Bearer <key>` (the stream also takes `?access_token=`). The node
  keeps only the key's SHA-256. Castle keeps the key in the system's credential store.
- Without a valid key, every path answers 401 with an empty body, an unknown path too. Two things need no key: the
  node's own page files (they hold no data) and `POST /pair`.
- A pairing code is `XXXX-XXXX`. It is good for 10 minutes and 5 tries, and works once. `castle-node pair` makes
  one. The first rig to pair becomes the **approver**: the node's main Castle.
- Only an approver may add or remove projects and see or revoke rigs. Every paired rig may start a
  conversation in any mode, Skip permissions included, send memory and push a look: each paired Castle is the
  same member, so a second Castle is not held back. A rig the member no longer trusts is revoked, and a
  revoked rig is cut off within 30 seconds, even while it only watches.
- Every request's `Host` must be one of the node's own addresses or `allowedHosts`, else 400.

## Routes

| Route | What it does |
|---|---|
| `GET /status` | version, runtime, machine, running sessions, memory state |
| `GET /vitals` | processor, memory, swap, disk, uptime, the node's own memory |
| `GET /projects` | the projects and the CLI each one uses |
| `POST /projects` | approver: `{name, folder?, cli?}`. No folder = `~/projects/<name>`, made when missing. 201 |
| `DELETE /projects/{name}` | approver: takes it off the list; the folder stays. 204 |
| `GET /sessions` | the conversations, running or ended, with tool and mode |
| `POST /sessions` | `{project, resume?, mode?}`, mode `manual`, `auto` or `bypass`. 201 + `Location` |
| `GET /sessions/{id}` | one conversation, with `asking` (a numbered question on its screen) and `recordFound` |
| `POST /sessions/{id}/answer` | `{choice}`: picks that number on the screen's question. 204, or 409 when none is asked |
| `DELETE /sessions/{id}` | ends it. 204 |
| `GET /sessions/{id}/transcript?offset=N` | the CLI's own record as raw bytes, 4 MB at most per answer; `X-Transcript-Size` is the whole size |
| `GET /hub` | the session stream: a WebSocket, see [STREAM.md](STREAM.md) |
| `PUT /memory/import[?replaceAll=true]` | the companion's memory as Castle sends it (files, traits, sections), 64 MB at most |
| `GET /memory/status` | what was imported and when, and what waits in the outbox |
| `GET /memory/outbox?take=N` | what the companion saved on this node, for Castle to bring home |
| `POST /memory/outbox/ack` | `{upTo}`: Castle has those; the node lets them go |
| `GET /look`, `GET /look/face`, `PUT /look` | her name and face, from a Castle on the same machine or pushed by one |
| `GET /theme`, `GET /theme/wallpaper` | the Castle theme the page wears |
| `GET /rigs` | approver: the rigs, never their keys |
| `DELETE /rigs/{name}` | approver: revokes another rig. 204 |
| `POST /rigs/{name}/approver` | approver: raises another rig to approver. 204 |
| `POST /pair` | no key: `{code, name}` gives `{name, key, approver}` once. 201 |

Refusals are plain text, written for the member to read. Castle shows them as they come.

## Commands

```
castle-node [--data <folder>] serve
castle-node [--data <folder>] pair                    a pairing code, and the addresses to reach this node
castle-node [--data <folder>] rig add <name> [--approver] | rig list | rig remove <name>
castle-node [--data <folder>] memory boot|list|show|save|status   (inside a session: node-memory)
castle-node [--data <folder>] install | prepare | uninstall         Windows
castle-node [--data <folder>] start | stop                          Windows: the windowless agent, now
castle-node [--data <folder>] autostart on | off | status           Windows: the task at this user's sign-in
castle-node [--data <folder>] pair --wait                           the code, in a window that waits for Enter
castle-node version
castle-node-agent [--data <folder>] [start | stop | autostart on|off]   no window (Windows); no words = serve
```

`prepare` installs without starting and prints `PORT=`, `URLS=` and `PROGRAM=`. Castle uses it for
*This computer is a node*. `autostart on` needs no admin: Windows lets a user make a task whose trigger is their
own sign-in. The agent writes why it stopped to `agent.log` in the data folder, having no console.

The installer is `installer/castle-node.wxs`. WiX Toolset 5.0.2 builds it (pinned: WiX 6 and later carry the Open
Source Maintenance Fee) and is only the build tool: the package holds no WiX extension or helper DLL, just the two
programs (MIT, like Castle) and Windows Installer's own tables. The installer's steps are run by
`castle-node-agent` itself (`start`, `stop`, `autostart on|off`), so nothing shows a console window.

```
dotnet tool install --global wix --version 5.0.2
cargo build --release --manifest-path castle-node/Cargo.toml
wix build -arch x64 -d Version=0.1.0 -d Bin=castle-node/target/release \
  -d Icon=src-tauri/icons/icon.ico castle-node/installer/castle-node.wxs -o castle-node-windows-x64.msi
```

## Settings

`node.json` in the data folder (Linux `~/.local/share/castle-node` or `CASTLE_NODE_DATA`, Windows
`%LOCALAPPDATA%\CastleNode`):

| Setting | Default | |
|---|---|---|
| `urls` | `http://127.0.0.1:5187` | the addresses it listens on, `;` between them; loopback or Tailscale unless `allowLanBind` |
| `allowedHosts` | none | more host names it answers to |
| `defaultCli` | `claude` | the tool for a project that names none |
| `permissionMode` | `auto` | a new conversation's mode when Castle names none |
| `maxSessions` | 6 | conversations awake at once |
| `wakeFiles` | none | memory files that wake; with none, every file Castle sent wakes |
| `castleFolder`, `themeFolder` | none | a Castle settings folder or theme folder on the same machine |

`projects.json` lists `{name, folder, cli?, arguments?, wake?}`. Castle writes it through `POST /projects`, and
the node keeps entries it did not write exactly as they are.

## Tests

```
cargo test                                     # Windows or Linux
docker run --rm -v "$PWD:/src" -w /src rust:alpine cargo test   # the Linux build
```
