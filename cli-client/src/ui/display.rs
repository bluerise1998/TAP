use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{Result, Write};
use tap_client_core::{MessageKind, ServerMessage};

pub fn print_server_message(msg: &ServerMessage) -> Result<()> {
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
