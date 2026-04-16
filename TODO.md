# TAP Project - Todo List

Based on the subject requirements and current implementation analysis.

## 🚨 Critical (Must Complete to Meet Requirements)

### 1. Add 8th Room to World

**Status:** ❌ Not Started  
**Priority:** HIGH  
**Description:** World currently has 7 rooms but requirement is minimum 8. Add one more room to `server/world.yaml` with proper connections and description.  
**Suggestions:** armory, dungeon_depths, crypt, catacomb, vault

### 2. Implement CLI Client

**Status:** ❌ Not Started  
**Priority:** HIGH  
**Description:** CLI client (`cli-client/src/main.rs`) is only a 4-line stub. Needs full implementation with:

- Async I/O using tokio
- Real-time event display while accepting commands
- Clean terminal interface (use crossterm or termion)
- Connect to server, authenticate, support all commands
- Handle connection errors gracefully

### 3. Fix GROUP Chat Implementation

**Status:** ❌ Not Started  
**Priority:** HIGH  
**Description:** GROUP chat commands are parsed but handler in `server/src/commands/chat.rs` (lines 43-46) is empty.  
**Needs:**

- Group membership tracking
- GROUP_CREATE command
- GROUP_JOIN command
- GROUP_LEAVE command
- GROUP_CHAT broadcast to group members only

### 5. Write Comprehensive README

**Status:** ❌ Not Started  
**Priority:** HIGH  
**Blocked by:** #2, #3, #4  
**Description:** README.md is completely empty. Must include all required sections:

1. First line: "This project has been created as part of 42 curriculum by [login1], [login2]"
2. Project description
3. Build and run instructions
4. Resources & AI usage disclosure
5. Architecture explanation
6. Protocol implementation notes (deviations from RFC)
7. Combat system design
8. Quest system details
9. World design overview
10. Server logging implementation
11. Group contributions (who did what)
12. Detailed building and running steps
13. Testing instructions

---

## ⚠️ Important Improvements

### 6. Implement File-Based Server Logging

**Status:** ❌ Not Started  
**Priority:** MEDIUM  
**Description:** Server currently logs to stdout. Requirements specify JSON-formatted logs to files with timestamps and IP addresses.  
**Implementation:**

- Configure tracing-subscriber to write to rotating log files
- Create `logs/` directory
- Include timestamp, IP address, command type in each log entry

### 7. Implement Quest Reward Distribution

**Status:** ❌ Not Started  
**Priority:** MEDIUM  
**Description:** Quests have reward data but completing quests does not give items/rewards to players.  
**Location:** `server/src/commands/quest.rs`  
**Task:** Add reward distribution logic when quest status changes to "completed"

### 8. Add World Data Validation

**Status:** ❌ Not Started  
**Priority:** MEDIUM  
**Description:** World loader accepts YAML but does not validate correctness.  
**Needed Validation:**

- Exits point to valid room IDs
- NPCs/items reference valid IDs
- Quest objectives are achievable
- No orphaned rooms
- Add helpful error messages on load failure

### 9. Setup Cargo Build Targets

**Status:** ❌ Not Started  
**Priority:** MEDIUM  
**Blocked by:** #2, #4  
**Description:** Configure proper Cargo.toml build targets:

- `cargo run --bin tap-server`
- `cargo run --bin tap-cli`
- `cargo run --bin tap-gui`
- `cargo lint` (alias for clippy)
- Document all commands in README

---

## 💅 Polish & Documentation

### 10. Document Protocol Deviations

**Status:** ❌ Not Started  
**Priority:** LOW  
**Description:** Identify any deviations from the protocol RFC and document in README.  
**Examples to check:**

- JSON format for LOOK response
- Event broadcast behavior
- Combat mechanics implementation
- Include rationale for design choices

### 11. Improve GUI Client Interface

**Status:** ❌ Not Started  
**Priority:** LOW  
**Blocked by:** #4  
**Description:** Basic GUI works but needs UX improvements:

- Separate chat log from system messages
- Add buttons for common commands (LOOK, INVENTORY, STATUS)
- Display player stats (HP, location)
- Show room exits as clickable buttons
- Better layout and styling
- Real-time event highlighting

### 12. Add Testing Documentation

**Status:** ❌ Not Started  
**Priority:** LOW  
**Blocked by:** #2  
**Description:** Create testing section in README explaining:

- How to start the server
- How to connect multiple clients
- How to test combat scenarios
- How to test quest progression
- How to test group chat
- Edge cases to verify

### 13. Verify Combat Edge Cases

**Status:** ❌ Not Started  
**Priority:** LOW  
**Description:** Test and fix edge cases in combat system:

- Attacking non-hostile NPCs
- Attacking when player is already dead
- Multiple players attacking same NPC simultaneously
- NPC respawn timing
- Damage calculations match specification
- Player respawn behavior

---

## 📊 Current Status Summary

**Total Items:** 13  
**Critical:** 5  
**Important:** 4  
**Polish:** 4

**Completion:** 0/13 (0%)

---

## 🎯 Suggested Order

1. Add 8th room (quick fix, 15 min)
2. Fix GUI build issue (choose upgrade/downgrade path, 10 min)
3. Implement CLI client (biggest task, 2-4 hours)
4. Implement GROUP chat (1-2 hours)
5. Write README (1-2 hours, after features complete)
6. Remaining improvements as time permits

---

**Last Updated:** 2026-04-05
