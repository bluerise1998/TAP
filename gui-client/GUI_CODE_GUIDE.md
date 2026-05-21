# GUI Code Guide (Rust + eframe)

This guide explains the minimum knowledge needed to read and modify the `gui-client` code.

---

## 1. What you need to know first

## Rust basics (minimum)

1. `struct` = data container.
2. `impl` = methods for a struct.
3. `Option<T>` = value can be present (`Some`) or absent (`None`).
4. `Result<T, E>` = success or error.
5. `match` and `if let` = pattern-based control flow.
6. `std::sync::mpsc` channels = thread-safe message passing.

If you know these, you can already follow the GUI logic.

## eframe / egui basics

- `eframe` runs the desktop app window.
- `egui` is immediate-mode UI:
  - every frame, you **draw UI from current state**
  - button clicks mutate state
  - next frame redraws with updated state

Main trait:

- `impl eframe::App for TapGui { fn ui(...) { ... } }`

This `ui` function is the heart of the GUI.

---

## 2. Important design decision in this project

The GUI does **not** implement TCP protocol manually.
It uses `client-core` for TAP protocol I/O:

- `tap_client_core::Session::connect(...)`
- `session.send_command(...)`
- `session.read_message_nonblocking(...)`

So protocol framing/parsing entry points are centralized in shared `client-core`.

---

## 3. File structure and responsibilities

```text
gui-client/
  src/
    main.rs                # tiny entrypoint: app::run()
    app/
      mod.rs               # app state (TapGui, RoomSnapshot) + run()
      connection.rs        # connection thread, command send, incoming message polling
      parsing.rs           # parse LOOK and INVENTORY JSON payloads
      ui.rs                # all egui rendering (screens/panels/buttons)
```

### `main.rs`

Only starts the app. No business logic.

### `app/mod.rs`

Contains core state:

- connection fields (server, username, channels)
- latest room snapshot
- latest inventory list
- UI input text fields

### `app/connection.rs`

Contains runtime/network flow:

1. Connect with `Session` (`client-core`)
2. Spawn a background thread for network I/O
3. Send commands via channel to that thread
4. Receive server lines back via channel
5. Update GUI state from incoming lines

Also contains the TAKE/DROP auto-refresh rule:

- after `TAKE ...` or `DROP ...`, it auto-sends `LOOK` and `INVENTORY`.

### `app/parsing.rs`

Parses server responses:

- `OK { ... }` from `LOOK` -> `RoomSnapshot`
- `OK [ ... ]` from `INVENTORY` -> `Vec<String>`

No UI code here, only data conversion.

### `app/ui.rs`

Renders:

- connection screen
- action buttons
- room + inventory panels
- server log + raw command input

UI methods are split by concern (`draw_connection_screen`, `draw_room_and_inventory`, etc.).

---

## 4. Data flow (simple mental model)

1. User clicks button (`TAKE`, `MOVE`, etc.) in `ui.rs`.
2. `submit_command(...)` sends command to network thread.
3. Network thread uses `client-core::Session` to send/read protocol lines.
4. Incoming lines come back on message channel.
5. `poll_server_messages()` updates state (`room`, `inventory_items`, `message_log`).
6. Next egui frame renders updated state.

That’s the complete loop.

---

## 5. How to safely modify this GUI

If you add a feature:

1. **UI interaction** -> in `ui.rs`
2. **Command send logic / side effects** -> in `connection.rs`
3. **Parsing new response shape** -> in `parsing.rs`
4. **New persistent state field** -> in `mod.rs`

This keeps code understandable and avoids giant mixed functions.

---

## 6. Quick reading order (recommended)

1. `main.rs`
2. `app/mod.rs` (state)
3. `app/connection.rs` (runtime behavior)
4. `app/parsing.rs` (payload mapping)
5. `app/ui.rs` (screen rendering)

---

## 7. Common confusion points

- **“Where is TCP?”** -> in `client-core`, not GUI.
- **“Why channels?”** -> keep UI thread responsive while network waits.
- **“Why parse LOOK/INVENTORY in GUI?”** -> GUI needs typed data to render panels.
- **“Why many small functions?”** -> easier to learn and modify safely.

---

## 8. Next learning step

If you want to get comfortable fast:

1. Add one new button in `ui.rs` (example: `LOOK` duplicate test button).
2. Trace it through `submit_command`.
3. Print/log incoming line in `poll_server_messages`.
4. Add one small parsed field in `RoomSnapshot`.

This gives you practical understanding of Rust + egui flow in less than an hour.
