use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use serde_json::Value;
use std::io::{Result, Write};
use tap_client_core::{MessageKind, ServerMessage};

fn parse_string_array(value: &Value, key: &str) -> Option<Vec<String>> {
    let array = value.get(key)?.as_array()?;
    array
        .iter()
        .map(|entry| entry.as_str().map(str::to_string))
        .collect()
}

fn format_list(items: &[String], sep: &str) -> String {
    if items.is_empty() {
        "(none)".to_string()
    } else {
        items.join(sep)
    }
}

fn strip_prefix<'a>(value: &'a str, prefix: &str) -> &'a str {
    value.strip_prefix(prefix).unwrap_or(value)
}

fn print_look_message(stdout: &mut std::io::Stdout, trimmed: &str) -> Result<bool> {
    let payload = match trimmed.strip_prefix("OK ") {
        Some(payload) if payload.starts_with('{') => payload,
        _ => return Ok(false),
    };

    let json: Value = match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(_) => return Ok(false),
    };

    let room = match json.get("room").and_then(Value::as_object) {
        Some(room) => room,
        None => return Ok(false),
    };

    let room_id = match room.get("id").and_then(Value::as_str) {
        Some(id) => id,
        None => return Ok(false),
    };
    let room_id = strip_prefix(room_id, "loc.");
    let room_name = match room.get("name").and_then(Value::as_str) {
        Some(name) => name,
        None => return Ok(false),
    };
    let room_description = match room.get("description").and_then(Value::as_str) {
        Some(description) => description,
        None => return Ok(false),
    };

    let mut players = match parse_string_array(&json, "players") {
        Some(values) => values,
        None => return Ok(false),
    };
    let mut items = match parse_string_array(&json, "items") {
        Some(values) => values,
        None => return Ok(false),
    };
    for item in &mut items {
        *item = strip_prefix(item, "item.").to_string();
    }
    let mut npcs = match parse_string_array(&json, "npcs") {
        Some(values) => values,
        None => return Ok(false),
    };
    for npc in &mut npcs {
        *npc = strip_prefix(npc, "npc.").to_string();
    }

    players.sort();
    items.sort();
    npcs.sort();

    let mut exits: Vec<String> = match room.get("exits").and_then(Value::as_object) {
        Some(exit_map) => match exit_map
            .iter()
            .map(|(direction, destination)| {
                destination.as_str().map(|destination| {
                    format!("{direction} -> {}\r\n", strip_prefix(destination, "loc."))
                })
            })
            .collect::<Option<Vec<String>>>()
        {
            Some(exits) => exits,
            None => return Ok(false),
        },
        None => return Ok(false),
    };
    exits.sort();

    execute!(
        stdout,
        SetForegroundColor(Color::Cyan),
        Print(format!("📍Room: {room_name} ({room_id})")),
        ResetColor,
        Print("\r\n"),
        Print(format!(" {room_description}\r\n")),
        SetForegroundColor(Color::Blue),
        Print("🫂Players: "),
        ResetColor,
        Print(format!("{}\r\n", format_list(&players, ", "))),
        SetForegroundColor(Color::Blue),
        Print("🔨Items: "),
        ResetColor,
        Print(format!("{}\r\n", format_list(&items, ", "))),
        SetForegroundColor(Color::Blue),
        Print("🤖NPCs: "),
        ResetColor,
        Print(format!("{}\r\n", format_list(&npcs, ", "))),
        SetForegroundColor(Color::Blue),
        Print("Exits: \r\n"),
        ResetColor,
        Print(format!("{}\r\n", format_list(&exits, "")))
    )?;

    Ok(true)
}

pub fn print_server_message(msg: &ServerMessage, pretty_look: bool) -> Result<()> {
    let mut stdout = std::io::stdout();
    let trimmed = msg.line().trim();

    if trimmed.is_empty() {
        return Ok(());
    }

    // Move to start of line and clear it, then print message
    execute!(
        stdout,
        cursor::MoveToColumn(0),
        terminal::Clear(ClearType::CurrentLine)
    )?;

    // Color-code different message types
    if msg.kind() == MessageKind::Ok {
        if pretty_look && print_look_message(&mut stdout, trimmed)? {
            stdout.flush()?;
            return Ok(());
        }
        execute!(
            stdout,
            SetForegroundColor(Color::Green),
            Print(trimmed),
            ResetColor,
            Print("\r\n")
        )?;
    } else if msg.kind() == MessageKind::Err {
        execute!(
            stdout,
            SetForegroundColor(Color::Red),
            Print(trimmed),
            ResetColor,
            Print("\r\n")
        )?;
    } else if msg.kind() == MessageKind::Event {
        execute!(
            stdout,
            SetForegroundColor(Color::Yellow),
            Print(trimmed),
            ResetColor,
            Print("\r\n")
        )?;
    } else {
        execute!(stdout, Print(trimmed), Print("\r\n"))?;
    }

    stdout.flush()?;
    Ok(())
}

pub fn print_help() -> Result<()> {
    let mut stdout = std::io::stdout();
    execute!(
        stdout,
        SetForegroundColor(Color::Cyan),
        Print("\r\n=== Available Commands ===\r\n"),
        ResetColor,
        Print("LOOK                    - Look around the room\r\n"),
        Print("STATUS                  - Check your status\r\n"),
        Print("INVENTORY               - Check your inventory\r\n"),
        Print("WHO                     - List online players\r\n"),
        Print("QUESTS                  - List available quests\r\n"),
        Print("MOVE <direction>        - Move (NORTH, SOUTH, EAST, WEST)\r\n"),
        Print("TAKE <item>             - Pick up an item\r\n"),
        Print("DROP <item>             - Drop an item\r\n"),
        Print("TALK <npc>              - Talk to an NPC\r\n"),
        Print("ATTACK <npc>            - Attack an NPC\r\n"),
        Print("QUEST <npc>             - Start/progress a quest with NPC\r\n"),
        Print("CHAT GLOBAL <message>   - Send global chat\r\n"),
        Print("CHAT ROOM <message>     - Send room chat\r\n"),
        Print("CHAT GROUP <message>    - Send group chat\r\n"),
        Print("GROUP CREATE            - Create a group\r\n"),
        Print("GROUP INVITE <user>     - Invite user to group\r\n"),
        Print("GROUP JOIN <user>       - Join user's group\r\n"),
        Print("GROUP LEAVE             - Leave current group\r\n"),
        Print("QUIT                    - Disconnect\r\n"),
        Print("\r\n")
    )?;
    stdout.flush()?;
    Ok(())
}
