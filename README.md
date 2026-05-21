_This project has been created as part of the 42 curriculum by <>, <>, <>._

# TAP — The Answer Protocol

## Description

TAP is a multiplayer text adventure built around a TCP line-based protocol (RFC 42TAP style).
This repository contains:

- a Rust server (`tap-server`)
- a CLI client (`tap-cli`)
- a GUI client (`tap-gui`)
- static world data in YAML (`server/data/world.yaml`)

Players can connect concurrently, explore rooms, chat, interact with NPCs, use items, and progress quests.

## Instructions

### Prerequisites

- Rust toolchain (stable)
- Cargo

### Build

```bash
cargo build --workspace
```

### Run

```bash
# terminal 1
make run-server

# terminal 2
make run-client

# terminal 3 (optional)
make run-client-gui
```

## Architecture

- **Concurrency model:** Tokio async runtime with one task per client connection.
- **Network model:** line-based TCP protocol (`\n` terminated UTF-8 messages).
- **State model:** shared mutable world/player state via `Arc<RwLock<...>>`.
- **Command routing:** centralized dispatch in `server/src/handler.rs` to per-command handlers in `server/src/commands/`.
- **Events:** broadcast channel (`tokio::sync::broadcast`) for asynchronous room/global/group notifications.

## Protocol Implementation

### Implemented compliance changes

- `LOOK` server response is JSON (`OK <json>`) again.
- Parser now accepts **case-insensitive** command names.
- `MOVE` directions are normalized to lowercase (`north/south/east/west`) before server lookup.
- Unknown/malformed commands now use protocol error format (`ERR 400 MALFORMED_COMMAND`).
- `QUESTS` returns `OK []` when no quests are active.
- Item commands now accept **item canonical IDs or display names**.
- Error tokens are normalized for core commands (`NPC_NOT_FOUND`, `NO_QUEST_AVAILABLE`, `ITEM_NOT_FOUND`, etc.).

### Known deviations / pending work

- Some command payload shapes still differ from strict RFC examples (see `TODO.md`).
- GUI still needs full parity with mandatory feature checklist.

## Combat System

- Players start with `100 HP`.
- Hostile NPC combat is triggered by `ATTACK <npc>`.
- Current implementation applies direct damage using player attack and NPC attack values.
- On player death, player respawns in `square` with reduced HP (`50`).

Current combat behavior is functional but intentionally simple; advanced turn-order mechanics and optional extra commands are tracked in `TODO.md`.

## Quest System

- Quest metadata is loaded from world YAML.
- `QUEST <npc>`:
  - accepts quest from quest giver when available
  - completes active quest when required objective item is present
- `QUESTS` lists active/completed states as JSON.

Reward distribution and richer quest progression rules are tracked in `TODO.md`.

## World Design

- World data is in `server/data/world.yaml`.
- Current map includes 8+ connected rooms, with loops and side branches.
- NPC roles include dialogue, quest giver, and enemy.
- Items include obtainable and non-obtainable objects.
- Server validates world references at startup (room exits, NPC/item locations, quest giver/objective references).

## Server Logging

- Logging uses `tracing` + `tracing-subscriber` JSON formatter.
- Includes connection/disconnection events, incoming commands, all outbound protocol responses (including errors), suspicious command flooding/rapid connection warnings, and world-state transitions (movement/items/quests/combat/NPC interactions).
- Current output destination is standard error stream in JSON lines.

File-based log rotation and more exhaustive event coverage are tracked in `TODO.md`.

## Group Contributions

Replace this section with your actual team split before submission.

- `<login1>`: server core, protocol parser, command handlers
- `<login2>`: CLI/GUI integration, UI behavior, world design iteration

## Building and Running

### Make targets

```bash
make install-deps
make run-server
make run-client
make run-client-gui
make lint
make test
make clean
```

### Direct Cargo commands

```bash
cargo run -p tap-server --bin tap-server
cargo run -p tap-cli --bin tap-cli 127.0.0.1:4242
cargo run -p tap-gui --bin tap-gui
```

## Testing

Manual multiplayer checks:

1. Start server.
2. Connect two CLI clients with different usernames.
3. Validate core flow:
   - `LOOK`, `MOVE north|south|east|west`
   - `CHAT GLOBAL/ROOM/GROUP`
   - `TAKE` + `DROP` with canonical ID and display name
   - `TALK`, `ATTACK`, `STATUS`, `QUEST`, `QUESTS`, `WHO`
4. Verify async events appear on non-sender clients.
5. Verify disconnect cleanup (presence leave event, user removed).

## Resources

- RFC 2119 — <https://www.rfc-editor.org/rfc/rfc2119>
- RFC 5234 (ABNF) — <https://www.rfc-editor.org/rfc/rfc5234>
- Tokio — <https://docs.rs/tokio>
- Tracing — <https://docs.rs/tracing>
- Eframe/egui — <https://docs.rs/eframe>

### AI usage disclosure

AI assistance (Copilot/LLM) was used for:

- protocol compliance gap analysis
- refactoring suggestions for parser/CLI ergonomics
- drafting technical documentation text

All generated changes were reviewed, edited, and validated by the project authors.
