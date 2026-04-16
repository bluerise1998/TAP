# CLI Client Implementation - Detailed Todo

Comprehensive breakdown for building the CLI client (`cli-client/src/main.rs`)

---

## Phase 1: Basic Structure & Dependencies (30 min)

### 1.1 Update Cargo.toml Dependencies

**File:** `cli-client/Cargo.toml`

Add required dependencies:

```toml
[dependencies]
tap-common = { path = "../common" }
tokio = { version = "1", features = ["full"] }
crossterm = "0.27"  # For terminal control
```

**Why crossterm?**

- Non-blocking input
- Terminal control (colors, cursor movement)
- Cross-platform (Windows/Linux/Mac)

---

### 1.2 Create Main Function Structure

**File:** `cli-client/src/main.rs`

Create basic structure:

```rust
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Parse args or prompt for connection
    // 2. Connect to server
    // 3. Send CONNECT command
    // 4. Spawn tasks for input and network I/O
    // 5. Handle shutdown gracefully
}
```

**Tasks:**

- [ ] Remove old `println!` stub
- [ ] Add error type alias: `type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;`
- [ ] Add proper imports from `tap-common`

---

## Phase 2: Connection Logic (45 min)

### 2.1 Implement Connection Parameters

Get server address and username from user.

**Options:**

- **Option A (CLI args):** Parse from command line

  ```bash
  cargo run --bin tap-cli -- 127.0.0.1:4242 username
  ```

- **Option B (Interactive):** Prompt user on startup

  ```rust
  use std::io::{stdin, stdout, Write};

  print!("Server address (default 127.0.0.1:4242): ");
  stdout().flush()?;
  let mut addr = String::new();
  stdin().read_line(&mut addr)?;
  // ... similar for username
  ```

**Tasks:**

- [ ] Decide on approach (recommend Option B for better UX)
- [ ] Implement input validation (non-empty username, valid address format)
- [ ] Handle default values (127.0.0.1:4242 for server)

---

### 2.2 Establish TCP Connection

Connect to server and handle errors gracefully.

```rust
use std::net::TcpStream;
use std::time::Duration;

let stream = match TcpStream::connect_timeout(
    &server_addr.parse()?,
    Duration::from_secs(5)
) {
    Ok(s) => s,
    Err(e) => {
        eprintln!("❌ Failed to connect: {}", e);
        std::process::exit(1);
    }
};

stream.set_nonblocking(false)?; // Important for BufReader
```

**Tasks:**

- [ ] Add connection timeout (5 seconds recommended)
- [ ] Display connection status to user
- [ ] Handle connection errors with helpful messages
- [ ] Consider retry logic (optional)

---

### 2.3 Send CONNECT Command

Authenticate with the server.

```rust
use std::io::Write;

writeln!(stream, "CONNECT {}", username)?;

// Read server response
let mut reader = BufReader::new(stream.try_clone()?);
let mut response = String::new();
reader.read_line(&mut response)?;

if response.starts_with("OK") {
    println!("✅ Connected as {}", username);
} else {
    eprintln!("❌ Connection failed: {}", response.trim());
    std::process::exit(1);
}
```

**Tasks:**

- [ ] Send CONNECT command with username
- [ ] Read and parse server response (OK/ERR)
- [ ] Handle duplicate username error (ERR 409)
- [ ] Exit gracefully if connection rejected

---

## Phase 3: Async I/O Architecture (1.5 hours)

### 3.1 Design Multi-Tasking Architecture

**Three concurrent tasks needed:**

1. **Input Task** - Read user input from terminal
2. **Network Read Task** - Receive server messages/events
3. **Network Write Task** - Send commands to server

**Communication:**

- Use `tokio::sync::mpsc` channels for task communication
- Input → Write task: User commands
- Network Read → Main: Server messages/events

```rust
use tokio::sync::mpsc;

// Create channels
let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<String>();
let (msg_tx, mut msg_rx) = mpsc::unbounded_channel::<String>();
```

**Tasks:**

- [ ] Create command channel (input → network write)
- [ ] Create message channel (network read → display)
- [ ] Plan shutdown coordination (use `tokio::select!` or cancellation token)

---

### 3.2 Implement Network Read Task

Continuously read from server and forward to display.

```rust
use tokio::task;

let reader_handle = task::spawn_blocking(move || {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                // Server closed connection
                msg_tx.send("Server disconnected".to_string()).ok();
                break;
            }
            Ok(_) => {
                let trimmed = line.trim().to_string();
                if !trimmed.is_empty() {
                    if msg_tx.send(trimmed).is_err() {
                        break; // Main task dropped receiver
                    }
                }
            }
            Err(e) => {
                msg_tx.send(format!("Read error: {}", e)).ok();
                break;
            }
        }
    }
});
```

**Tasks:**

- [ ] Use `spawn_blocking` for blocking I/O (BufReader)
- [ ] Handle server disconnect (read returns 0)
- [ ] Forward all messages to display channel
- [ ] Handle read errors gracefully

---

### 3.3 Implement Network Write Task

Send user commands to server.

```rust
let writer_handle = task::spawn_blocking(move || {
    let mut writer = stream;

    while let Some(cmd) = cmd_rx.blocking_recv() {
        if writeln!(writer, "{}", cmd).is_err() {
            break; // Connection lost
        }
        if writer.flush().is_err() {
            break;
        }
    }
});
```

**Tasks:**

- [ ] Use `spawn_blocking` for blocking writes
- [ ] Read commands from channel
- [ ] Send each command as a line (with newline)
- [ ] Flush after each write
- [ ] Exit on write error (connection lost)

---

### 3.4 Implement Input Task

Read user input from terminal without blocking event display.

**Challenge:** Need to read input while displaying server events.

**Solution:** Use crossterm for non-blocking terminal control.

```rust
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent},
    terminal,
};

let input_handle = task::spawn(async move {
    let mut input_buffer = String::new();

    loop {
        // Poll for input events (non-blocking)
        if event::poll(Duration::from_millis(100)).unwrap() {
            if let Event::Key(KeyEvent { code, .. }) = event::read().unwrap() {
                match code {
                    KeyCode::Char(c) => {
                        input_buffer.push(c);
                        print!("{}", c);
                        std::io::stdout().flush().ok();
                    }
                    KeyCode::Enter => {
                        println!(); // New line
                        if !input_buffer.is_empty() {
                            cmd_tx.send(input_buffer.clone()).ok();
                            input_buffer.clear();
                        }
                        print!("> "); // New prompt
                        std::io::stdout().flush().ok();
                    }
                    KeyCode::Backspace => {
                        if input_buffer.pop().is_some() {
                            // Move cursor back, erase char
                            print!("\x08 \x08");
                            std::io::stdout().flush().ok();
                        }
                    }
                    _ => {}
                }
            }
        }
    }
});
```

**Tasks:**

- [ ] Enable raw terminal mode with crossterm
- [ ] Poll for keyboard events (100ms intervals)
- [ ] Handle character input (build buffer)
- [ ] Handle Enter key (send command, clear buffer)
- [ ] Handle Backspace key (remove last char)
- [ ] Display input prompt ("> ")
- [ ] Echo user input to terminal

---

## Phase 4: Message Display Logic (1 hour)

### 4.1 Implement Message Display Task

Display server messages while user is typing.

```rust
use crossterm::{execute, cursor, terminal};

let display_handle = task::spawn(async move {
    while let Some(msg) = msg_rx.recv().await {
        // Save cursor position
        execute!(
            std::io::stdout(),
            cursor::SavePosition,
            cursor::MoveToColumn(0),
            terminal::Clear(terminal::ClearType::CurrentLine)
        ).ok();

        // Print message
        println!("{}", format_message(&msg));

        // Restore cursor and prompt
        execute!(
            std::io::stdout(),
            cursor::RestorePosition
        ).ok();
        print!("> ");
        std::io::stdout().flush().ok();
    }
});
```

**Tasks:**

- [ ] Receive messages from network read task
- [ ] Clear current input line before printing
- [ ] Display message with formatting
- [ ] Restore input line and prompt
- [ ] Flush output immediately

---

### 4.2 Implement Message Formatting

Parse and format different message types for readability.

```rust
fn format_message(msg: &str) -> String {
    if msg.starts_with("OK") {
        format!("✅ {}", &msg[3..])
    } else if msg.starts_with("ERR") {
        format!("❌ Error: {}", &msg[4..])
    } else if msg.starts_with("EVT GLOBAL CHAT") {
        // EVT GLOBAL CHAT username message
        let parts: Vec<&str> = msg.splitn(5, ' ').collect();
        if parts.len() >= 5 {
            format!("🌍 [{}]: {}", parts[3], parts[4])
        } else {
            msg.to_string()
        }
    } else if msg.starts_with("EVT ROOM CHAT") {
        // EVT ROOM CHAT username message
        let parts: Vec<&str> = msg.splitn(5, ' ').collect();
        if parts.len() >= 5 {
            format!("💬 [{}]: {}", parts[3], parts[4])
        } else {
            msg.to_string()
        }
    } else if msg.starts_with("EVT ROOM PRESENCE ENTER") {
        let parts: Vec<&str> = msg.splitn(5, ' ').collect();
        if parts.len() >= 5 {
            format!("➡️  {} entered the room", parts[4])
        } else {
            msg.to_string()
        }
    } else if msg.starts_with("EVT ROOM PRESENCE LEAVE") {
        let parts: Vec<&str> = msg.splitn(5, ' ').collect();
        if parts.len() >= 5 {
            format!("⬅️  {} left the room", parts[4])
        } else {
            msg.to_string()
        }
    } else if msg.starts_with("EVT STATS") {
        format!("📊 {}", &msg[10..])
    } else {
        msg.to_string()
    }
}
```

**Tasks:**

- [ ] Parse OK responses (green checkmark)
- [ ] Parse ERR responses (red X, show error code and message)
- [ ] Parse EVT GLOBAL CHAT (with 🌍 emoji)
- [ ] Parse EVT ROOM CHAT (with 💬 emoji)
- [ ] Parse EVT ROOM PRESENCE ENTER (with ➡️ emoji)
- [ ] Parse EVT ROOM PRESENCE LEAVE (with ⬅️ emoji)
- [ ] Parse EVT STATS (with 📊 emoji)
- [ ] Parse EVT GROUP events (once GROUP is implemented)
- [ ] Add color support (optional, using crossterm::style)

---

## Phase 5: Command Input Enhancements (45 min)

### 5.1 Add Command History

Allow users to scroll through previous commands with arrow keys.

```rust
struct CommandHistory {
    history: Vec<String>,
    position: usize,
}

impl CommandHistory {
    fn new() -> Self {
        Self { history: Vec::new(), position: 0 }
    }

    fn add(&mut self, cmd: String) {
        self.history.push(cmd);
        self.position = self.history.len();
    }

    fn prev(&mut self) -> Option<&String> {
        if self.position > 0 {
            self.position -= 1;
            self.history.get(self.position)
        } else {
            None
        }
    }

    fn next(&mut self) -> Option<&String> {
        if self.position < self.history.len() - 1 {
            self.position += 1;
            Some(&self.history[self.position])
        } else {
            self.position = self.history.len();
            None // Return to empty input
        }
    }
}
```

**Tasks:**

- [ ] Create CommandHistory struct
- [ ] Store sent commands in history
- [ ] Handle Up arrow key (previous command)
- [ ] Handle Down arrow key (next command)
- [ ] Limit history size (e.g., 100 commands max)

---

### 5.2 Add Command Auto-completion

Suggest commands as user types (Tab key).

```rust
const COMMANDS: &[&str] = &[
    "LOOK", "MOVE", "INVENTORY", "STATUS", "QUESTS", "WHO", "QUIT",
    "TAKE ", "DROP ", "TALK ", "ATTACK ", "QUEST ",
    "CHAT GLOBAL ", "CHAT ROOM ", "CHAT GROUP ",
    "GROUP CREATE", "GROUP LEAVE", "GROUP INVITE ", "GROUP JOIN ",
];

fn autocomplete(input: &str) -> Option<String> {
    let upper = input.to_uppercase();
    COMMANDS.iter()
        .find(|cmd| cmd.starts_with(&upper))
        .map(|s| s.to_string())
}
```

**Tasks:**

- [ ] Define list of all commands
- [ ] Handle Tab key press
- [ ] Find matching command prefix
- [ ] Auto-fill if single match found
- [ ] Show suggestions if multiple matches (optional)

---

### 5.3 Add Input Validation

Prevent sending invalid/empty commands.

```rust
fn validate_command(cmd: &str) -> bool {
    let cmd_upper = cmd.trim().to_uppercase();

    // Don't send empty commands
    if cmd_upper.is_empty() {
        return false;
    }

    // Warn about potentially invalid commands
    let valid_starts = ["CONNECT", "LOOK", "MOVE", "QUIT", "CHAT",
                        "WHO", "GROUP", "TAKE", "DROP", "INVENTORY",
                        "TALK", "ATTACK", "STATUS", "QUEST"];

    let is_valid = valid_starts.iter()
        .any(|start| cmd_upper.starts_with(start));

    if !is_valid {
        println!("⚠️  Unknown command. Type 'HELP' for list of commands.");
    }

    true // Send anyway (let server validate)
}
```

**Tasks:**

- [ ] Check for empty input
- [ ] Warn about unknown commands
- [ ] Still send to server (for error handling)
- [ ] Add local HELP command (show command list)

---

## Phase 6: Polish & Error Handling (1 hour)

### 6.1 Handle Special Commands Locally

Implement local-only commands.

```rust
fn handle_local_command(cmd: &str) -> Option<()> {
    match cmd.trim().to_uppercase().as_str() {
        "HELP" => {
            println!("{}", tap_common::HELP_TEXT);
            Some(())
        }
        "CLEAR" => {
            execute!(std::io::stdout(), terminal::Clear(terminal::ClearType::All)).ok();
            execute!(std::io::stdout(), cursor::MoveTo(0, 0)).ok();
            Some(())
        }
        _ => None
    }
}
```

**Tasks:**

- [ ] Add HELP command (show tap_common::HELP_TEXT)
- [ ] Add CLEAR command (clear terminal screen)
- [ ] Add EXIT/QUIT command (send QUIT to server, then exit)

---

### 6.2 Implement Graceful Shutdown

Handle Ctrl+C and QUIT command properly.

```rust
use tokio::signal;

// In main():
tokio::select! {
    _ = signal::ctrl_c() => {
        println!("\n👋 Disconnecting...");
        // Send QUIT command
        cmd_tx.send("QUIT".to_string()).ok();
        // Wait a bit for server response
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    _ = reader_handle => {
        println!("Connection closed by server");
    }
}

// Cleanup
terminal::disable_raw_mode()?;
```

**Tasks:**

- [ ] Catch Ctrl+C signal
- [ ] Send QUIT command to server
- [ ] Wait for server acknowledgment
- [ ] Disable raw terminal mode before exit
- [ ] Join all spawned tasks
- [ ] Print goodbye message

---

### 6.3 Add Error Recovery

Handle network errors and reconnection.

```rust
// Detect connection loss
if msg == "Server disconnected" || msg.starts_with("Read error") {
    println!("❌ Connection lost!");
    println!("Press 'r' to reconnect or 'q' to quit");

    // Wait for user choice
    // ... (implementation depends on input handling)
}
```

**Tasks:**

- [ ] Detect connection loss in read task
- [ ] Notify user of disconnection
- [ ] Offer reconnection option (optional)
- [ ] Clean up resources properly

---

### 6.4 Add Logging (Optional)

Log client activity for debugging.

```rust
use tracing::{info, error, debug};
use tracing_subscriber;

// In main():
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::INFO)
    .init();

info!("Connecting to {}", server_addr);
debug!("Sent command: {}", cmd);
error!("Connection failed: {}", e);
```

**Tasks:**

- [ ] Add tracing dependency to Cargo.toml
- [ ] Initialize tracing subscriber
- [ ] Log connection events
- [ ] Log commands sent (for debugging)
- [ ] Log errors with context

---

## Phase 7: Testing & Refinement (1 hour)

### 7.1 Manual Testing Checklist

Test all functionality thoroughly:

- [ ] **Connection**
  - [ ] Connect successfully
  - [ ] Handle duplicate username (ERR 409)
  - [ ] Handle invalid server address
  - [ ] Handle connection timeout

- [ ] **Commands**
  - [ ] LOOK command displays properly
  - [ ] MOVE command works (all directions)
  - [ ] INVENTORY shows items
  - [ ] STATUS shows health
  - [ ] TAKE/DROP items work
  - [ ] TALK to NPCs displays dialogue
  - [ ] ATTACK NPCs (combat)
  - [ ] QUEST/QUESTS work
  - [ ] WHO shows player list
  - [ ] CHAT GLOBAL/ROOM work

- [ ] **Events**
  - [ ] Global chat messages appear
  - [ ] Room chat messages appear
  - [ ] Presence events (ENTER/LEAVE) appear
  - [ ] Player counter updates
  - [ ] Events don't interrupt input

- [ ] **Input**
  - [ ] Typing appears correctly
  - [ ] Backspace works
  - [ ] Enter sends command
  - [ ] Command history (up/down arrows) works
  - [ ] Tab autocomplete works (if implemented)

- [ ] **Edge Cases**
  - [ ] Server disconnect handled
  - [ ] Ctrl+C exits gracefully
  - [ ] QUIT command exits
  - [ ] Long messages display correctly
  - [ ] Rapid input doesn't break display
  - [ ] Multiple simultaneous events handled

---

### 7.2 Multi-Client Testing

Test with multiple clients connected:

- [ ] Start server: `cargo run --bin tap-server`
- [ ] Connect client 1: `cargo run --bin tap-cli`
- [ ] Connect client 2: `cargo run --bin tap-cli`
- [ ] Test global chat between clients
- [ ] Test room presence (one client moves)
- [ ] Test room chat
- [ ] Test combat (both attack same NPC)
- [ ] Test GROUP commands (once implemented)

---

### 7.3 Code Quality

- [ ] Run `cargo fmt` (format code)
- [ ] Run `cargo clippy` (lint warnings)
- [ ] Add comments to complex sections
- [ ] Remove debug print statements
- [ ] Check for unwrap() calls (replace with proper error handling)
- [ ] Ensure no compiler warnings

---

## Summary Checklist

### Core Functionality (Must Have)

- [ ] Connect to server with username
- [ ] Send commands to server
- [ ] Receive and display server responses
- [ ] Receive and display events without interrupting input
- [ ] Graceful disconnect (QUIT command and Ctrl+C)

### Enhanced UX (Should Have)

- [ ] Message formatting with emojis/colors
- [ ] Command history (up/down arrows)
- [ ] Input echo and backspace
- [ ] Clear terminal on startup
- [ ] Connection status messages

### Polish (Nice to Have)

- [ ] Command autocomplete (Tab key)
- [ ] Local HELP command
- [ ] Local CLEAR command
- [ ] Reconnection on disconnect
- [ ] Logging for debugging
- [ ] Color-coded messages

---

## Estimated Time Breakdown

| Phase     | Task                           | Time           |
| --------- | ------------------------------ | -------------- |
| 1         | Basic structure & dependencies | 30 min         |
| 2         | Connection logic               | 45 min         |
| 3         | Async I/O architecture         | 1.5 hours      |
| 4         | Message display logic          | 1 hour         |
| 5         | Command input enhancements     | 45 min         |
| 6         | Polish & error handling        | 1 hour         |
| 7         | Testing & refinement           | 1 hour         |
| **Total** |                                | **~6.5 hours** |

---

## Tips & Best Practices

1. **Start Simple**: Get basic send/receive working first, then add features
2. **Test Frequently**: Test after each phase, don't wait until the end
3. **Handle Errors**: Network code should never panic, always handle errors gracefully
4. **User Feedback**: Always show the user what's happening (connecting, sending, error, etc.)
5. **Reference GUI**: Look at `gui-client/src/main.rs` for network I/O patterns
6. **Flush Output**: Always flush stdout after print! (not println!)
7. **Raw Mode**: Remember to disable terminal raw mode on exit or program will leave terminal broken

---

## Resources

- **crossterm docs**: <https://docs.rs/crossterm/>
- **tokio docs**: <https://docs.rs/tokio/>
- **BufReader**: <https://doc.rust-lang.org/std/io/struct.BufReader.html>
- **mpsc channels**: <https://docs.rs/tokio/latest/tokio/sync/mpsc/>

---

**Next Step:** Start with Phase 1 - Update Cargo.toml and create basic structure!
