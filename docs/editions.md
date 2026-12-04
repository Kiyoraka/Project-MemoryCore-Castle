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

## The honest limit

Castle's code is public and MIT-licensed, so a room hidden by an edition could be shown again by anyone who rebuilds the code. Hiding is for a clean experience, not for protection. **What a client pays for is protected by the Portfolio**: it refuses the data and the services of a room to any account whose edition does not include it (`403 ROOM_NOT_IN_EDITION`). A feature that must stay private belongs on the server, never in this code.

## Where editions are kept

- The definition (name, identifier, scheme, colours, icon) and the accounts with their rooms: the Portfolio, set by its owner.
- The build: a private repository that checks out this code at a release tag, reads the definition from the Portfolio, builds and signs.
- The installers and each edition's `latest.json`: the Portfolio's file storage, offered to the client on their Library page after sign-in.

`scripts/edition-build.mjs` is the one build script both use.
