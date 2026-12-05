# Client editions

A client edition is the same MemoryCore Castle, built under a client's own name ("MemoryCore Castle Izwan") with its own icon, its own update feed and only the rooms that client's accounts may open. This page explains how it works. No client's edition lives in this repository.

## What an edition is

```
            one Castle codebase (this repo, public)
                       |
        +--------------+--------------+
        v              v              v
  Castle Izwan     Castle Cassia     Castle (public)
  own name/icon    own name/icon     the default
  own update feed  own update feed   GitHub releases
```

An edition is built from this code with six values given at build time:

| value | example | what it names |
|---|---|---|
| `CASTLE_EDITION_SLUG` | `izwan` | the edition (empty: the public Castle) |
| `CASTLE_EDITION_NAME` | `MemoryCore Castle Izwan` | the window, the data folders, the start-up and uninstall entries |
| `CASTLE_EDITION_ID` | `com.memorycore.castle.izwan` | the settings folder and the keyring |
| `CASTLE_EDITION_SCHEME` | `memorycore-castle-izwan` | the address a notification opens |
| `CASTLE_EDITION_FEED` | the edition's `latest.json` | its own updates |
| `CASTLE_EDITION_COLOURS` | `#1d2433,#c9a24b` | its sign-in door |

Every name two Castles would otherwise share comes from these values (`src-tauri/src/edition.rs`), so an edition installs beside the public Castle and never reads its settings, keys or data. Without them, the build is the public Castle, unchanged.

## Signing in, and the rooms

An edition opens to its own door: **Sign in with Google**. This is the same Library sign-in members use in the public Castle. The Portfolio then says, on `/api/member/me`, which edition the account belongs to (`edition`) and which rooms it may open (`features`). Castle shows HOME and those rooms, and nothing else. An account of another edition, or of none, is turned away. The last answer keeps the edition open for seven days without the internet (`src-tauri/src/entitlement.rs`).

## Features that are not rooms

The same `features` list may hold ids that are not rooms. Castle reads two today:

- **`research`** - in an edition, the Tech tree shows its technology and prices, but Research, Buy, Install and My tech appear only when the account holds `research`. Without it the Tech tree says *Browsing only in* the edition's name. The Portfolio refuses buying from such an account too (`403 RESEARCH_NOT_IN_EDITION`). The public Castle always researches.
- **a pack's id** - the Portfolio's shelf offers a client's private pack only to an account that holds its id.

More features (finance, for example) are new ids on the account; the edition is not built again.

## Every account is a star

In an edition every account is a star in Space tech, ruler or not. When LIBRARY's Tech tree or Space tech opens, Castle sends the account's star once a session: only the rooms the account holds, and this computer's region as its country when it never chose one. The member's own star is marked **You**.

## An edition's bar

An edition pins its own rooms to the top bar until the member pins one of them themselves.

## An edition's own themes

An edition may bring its own themes. They live in the private build repo, never here: one folder per theme, each with its `theme.json` and pictures.

```
node scripts/edition-build.mjs <edition.json> --themes <folder> [--theme <name>] ...
```

Each folder is copied in as `src/themes/edition-<folder>/` for the build only (ignored by git, taken out again when the build ends), and `--theme` names the default (else the first by name), passed to the page as `VITE_CASTLE_EDITION_THEME`. An edition that brings themes lists only them in THEME. A theme may also say:

| key | what it does |
|---|---|
| `gaugeLook` | how HOME's meters are drawn: `ring` (Castle's own), `speedometer` (a needle dial with a red line from 80%), `energy` (a ring that glows as it fills) or `digital` (a dash dial: CPU blue, RAM red, DISK green, a big number in the middle; `--dial-cpu`, `--dial-ram`, `--dial-disk` change the colours). CPU, RAM, the graphics cards and the drives follow it. |
| `standDials` | `{ right, top }`: CPU, RAM and DISK stand alone down HOME's side as big dials, no card: a speedometer, a tachometer and a fuel gauge (with `gaugeLook: speedometer`), or big glowing rings (`energy`). The GAUGES and DISKS cards rest in that theme. |
| `restWidgets` | widgets that rest on HOME in this theme (`["sentinel", "sweep"]`); Manage widgets says so beside each |
| `orbs` | the look of a sealed pack's HOME orbs: `ring` and `glow` colours, and `images` - a picture per orb, keyed `<pack>.<orb>` |

## A client's private pack

Work a client pays for that should not be public goes in a **pack sealed by Kiyo** and reaches the client through the Portfolio's shelf. Castle gives such a pack two doors no other pack has, each listed in Settings beside it:

- `library.topics` - the titles and shelves of the member's books, never a page
- `library.book` - one book the member picks, read only after Castle asks in its own window (*Let the pack read "<title>"?*), at most 150,000 characters
- `companion.search` - one run of the member's own CLI (Claude Code or Codex) with web search as its only tool, or no tool at all; the pack's words go in as data, never as orders; 40 runs a day

Every pack with HOME orbs starts hidden as HOME starts and stays awake while Castle is open, so a pack may keep its own schedule; it hears `wake` when Castle opens, `orb` when an orb opens it, and `theme` with the theme's orb colours. Like every pack, it keeps a small store of its own (`store.get` / `store.set`, at most 1 MB, emptied by Settings' **Clear its settings**). An edition installs, at sign-in and at each half-hourly re-read, the packs on the shelf that its account holds (free or owned): its HOME orbs appear by themselves, and a newer version on the shelf replaces the one installed. Its `pack.json` may place up to four orbs along the bottom of HOME (`"home": { "orbs": [ { "id": "...", "label": "..." } ] }`). A press opens the pack's room over HOME, and the pack may set its orb's badge.

## Trying an edition before it is built

```
node scripts/edition-try.mjs editions.local/<slug>.json [--themes <folder> [--theme <name>]] [--features theme,library,...]
```

This runs the developer Castle as the edition: its own name, settings folder, data folder and keyring, so it sits beside your own Castle and never touches its memory or settings. Its rooms come from `--features` (the edition's basic rooms when none are named), standing in for the account's answer, so no Portfolio account is needed. That stand-in (`CASTLE_EDITION_PREVIEW`) works only in a developer build: an installed edition ignores it. The edition's themes are copied in while it runs and taken out when it ends, and its Rust is built in `src-tauri/target-try`. A pack that needs Kiyo's seal opens in a try only once it is sealed. `--pack <folder>` (as many as wanted) installs a pack at the try's start, with the full check, so its HOME orbs are there when it opens. `--dev` walks straight in: the try's own settings borrow your Castle's memory folder, companion app and names where they are missing, and its setup is skipped. Your own Castle's settings are only read, and keys are never copied. `--dev` skips the setup, which is where the edition's own database is made: press **Set up** on its DATABASE card to give LIBRARY its database.

## Problem reports

Every Castle keeps the problems it meets on the PC (Settings > About > Problem reports, the last 200): a page error, a pack that will not start, a core stop. Only an edition sends them, while its switch is on, to `POST /api/member/castle/problems` on the Portfolio: at most 20 a day, each problem once a day, every message scrubbed of user folders, emails, keys, tokens and long numbers first. The member is told in Settings what goes and what never goes.

## The honest limit

Castle's code is public and MIT-licensed, so a room hidden by an edition could be shown again by anyone who rebuilds the code. Hiding is for a clean experience, not for protection. **What a client pays for is protected by the Portfolio**: it refuses the data and the services of a room to any account whose edition does not include it (`403 ROOM_NOT_IN_EDITION`). A feature that must stay private belongs on the server, never in this code.

## Where editions are kept

- The definition (name, identifier, scheme, colours, icon) and the accounts with their rooms: the Portfolio, set by its owner.
- The build: a private repository that checks out this code at a release tag, reads the definition from the Portfolio, builds and signs.
- The installers and each edition's `latest.json`: the Portfolio's file storage, offered to the client on their Library page after sign-in.

`scripts/edition-build.mjs` is the one build script both use.
