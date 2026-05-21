// TAP protocol types, parser, and serializer
use std::fmt;
pub enum Command {
    Connect(String),
    Look,
    Move(String),
    Quit,
    Chat(ChatScope, String),
    Who,
    Group(GroupAction),
    Take(String),
    Drop(String),
    Inventory,
    Talk(String),
    Attack(String),
    Status,
    Quest(String),
    Quests,
}

pub enum ChatScope {
    Global,
    Room,
    Group,
}

pub enum GroupAction {
    Create,
    Invite(String),
    Join(String),
    Leave,
}

pub enum Response {
    Ok(String),
    Err(u16, String),
}

pub enum RoomEvent {
    Enter(String),
    Chat(String, String),
    Leave(String),
}

pub enum GroupEvent {
    Invitation(String),
    Join(String),
    Leave(String),
    Chat(String, String),
}

pub enum Event {
    GlobalChat(String, String),
    Room(RoomEvent),
    Group(GroupEvent),
    PlayerCounter(u32),
}

const MALFORMED_COMMAND_ERR: &str = "ERR 400 MALFORMED_COMMAND\n";

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Response::Ok(data) => writeln!(f, "OK {}", data),
            Response::Err(code, message) => writeln!(f, "ERR {} {}", code, message),
        }
    }
}

impl fmt::Display for GroupEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GroupEvent::Invitation(username) => write!(f, "INVITE {}", username),
            GroupEvent::Join(username) => write!(f, "JOIN {}", username),
            GroupEvent::Leave(username) => write!(f, "LEAVE {}", username),
            GroupEvent::Chat(username, message) => write!(f, "CHAT {} {}", username, message),
        }
    }
}

impl fmt::Display for RoomEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RoomEvent::Enter(username) => write!(f, "PRESENCE ENTER {}", username),
            RoomEvent::Chat(username, message) => write!(f, "CHAT {} {}", username, message),
            RoomEvent::Leave(username) => write!(f, "PRESENCE LEAVE {}", username),
        }
    }
}

impl fmt::Display for ChatScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChatScope::Global => write!(f, "GLOBAL"),
            ChatScope::Room => write!(f, "ROOM"),
            ChatScope::Group => write!(f, "GROUP"),
        }
    }
}

impl fmt::Display for GroupAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GroupAction::Create => write!(f, "CREATE"),
            GroupAction::Leave => write!(f, "LEAVE"),
            GroupAction::Invite(username) => write!(f, "INVITE {}", username),
            GroupAction::Join(username) => write!(f, "JOIN {}", username),
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::GlobalChat(username, message) => {
                writeln!(f, "EVT GLOBAL CHAT {} {}", username, message)
            }
            Event::PlayerCounter(count) => writeln!(f, "EVT STATS players={}", count),
            Event::Room(room_event) => writeln!(f, "EVT ROOM {}", room_event),
            Event::Group(group_event) => writeln!(f, "EVT GROUP {}", group_event),
        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Command::Connect(username) => writeln!(f, "CONNECT {}", username),
            Command::Look => writeln!(f, "LOOK"),
            Command::Move(direction) => writeln!(f, "MOVE {}", direction),
            Command::Quit => writeln!(f, "QUIT"),
            Command::Chat(scope, message) => writeln!(f, "CHAT {} {}", scope, message),
            Command::Who => writeln!(f, "WHO"),
            Command::Group(event) => writeln!(f, "GROUP {}", event),
            Command::Take(item) => writeln!(f, "TAKE {}", item),
            Command::Drop(item) => writeln!(f, "DROP {}", item),
            Command::Inventory => writeln!(f, "INVENTORY"),
            Command::Talk(npc_name) => writeln!(f, "TALK {}", npc_name),
            Command::Attack(npc_name) => writeln!(f, "ATTACK {}", npc_name),
            Command::Status => writeln!(f, "STATUS"),
            Command::Quest(npc_name) => writeln!(f, "QUEST {}", npc_name),
            Command::Quests => writeln!(f, "QUESTS"),
        }
    }
}

fn parse_single_arg(
    parts: &[&str],
    _message: &str,
    command: fn(String) -> Command,
) -> Result<Command, String> {
    let args = parts
        .get(1)
        .ok_or(MALFORMED_COMMAND_ERR.to_string())?
        .trim();
    if args.is_empty() {
        return Err(MALFORMED_COMMAND_ERR.to_string());
    }
    Ok(command(args.to_string()))
}

fn parse_chat(parts: &[&str]) -> Result<Command, String> {
    let args = parts
        .get(1)
        .ok_or(MALFORMED_COMMAND_ERR.to_string())?
        .trim_start();
    let chat_parts: Vec<&str> = args.splitn(2, ' ').collect();
    let scope = match chat_parts[0].to_ascii_uppercase().as_str() {
        "GLOBAL" => ChatScope::Global,
        "ROOM" => ChatScope::Room,
        "GROUP" => ChatScope::Group,
        _ => return Err(MALFORMED_COMMAND_ERR.to_string()),
    };
    let chat = chat_parts
        .get(1)
        .ok_or(MALFORMED_COMMAND_ERR.to_string())?
        .trim();
    if chat.is_empty() {
        return Err(MALFORMED_COMMAND_ERR.to_string());
    }
    Ok(Command::Chat(scope, chat.to_string()))
}

fn parse_group(parts: &[&str]) -> Result<Command, String> {
    let name = parts
        .get(1)
        .ok_or(MALFORMED_COMMAND_ERR.to_string())?
        .trim_start();
    let args: Vec<&str> = name.splitn(2, ' ').collect();
    let group = match args[0].to_ascii_uppercase().as_str() {
        "CREATE" => GroupAction::Create,
        "LEAVE" => GroupAction::Leave,
        "INVITE" => {
            let username = args.get(1).ok_or(MALFORMED_COMMAND_ERR.to_string())?.trim();
            if username.is_empty() {
                return Err(MALFORMED_COMMAND_ERR.to_string());
            }
            GroupAction::Invite(username.to_string())
        }
        "JOIN" => {
            let username = args.get(1).ok_or(MALFORMED_COMMAND_ERR.to_string())?.trim();
            if username.is_empty() {
                return Err(MALFORMED_COMMAND_ERR.to_string());
            }
            GroupAction::Join(username.to_string())
        }
        _ => return Err(MALFORMED_COMMAND_ERR.to_string()),
    };
    Ok(Command::Group(group))
}

pub fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.trim().splitn(2, ' ').collect();
    let command = parts
        .first()
        .copied()
        .unwrap_or_default()
        .to_ascii_uppercase();
    match command.as_str() {
        "CONNECT" => parse_single_arg(&parts, "Format:\nCONNECT 'USERNAME'\n", Command::Connect),
        "QUIT" => Ok(Command::Quit),
        "LOOK" => Ok(Command::Look),
        "STATUS" => Ok(Command::Status),
        "WHO" => Ok(Command::Who),
        "MOVE" => parse_single_arg(
            &parts,
            "Format:\nMOVE NORTH|EAST|WEST|SOUTH\n",
            |direction| Command::Move(direction.to_ascii_lowercase()),
        ),
        "TAKE" => parse_single_arg(&parts, "Format:\nTAKE 'item'\n", Command::Take),
        "DROP" => parse_single_arg(&parts, "Format:\nDROP 'item'\n", Command::Drop),
        "INVENTORY" => Ok(Command::Inventory),
        "TALK" => parse_single_arg(&parts, "Format:\nTALK 'npc-name'\n", Command::Talk),
        "ATTACK" => parse_single_arg(&parts, "Format:\nATTACK 'npc-name'\n", Command::Attack),
        "QUEST" => parse_single_arg(&parts, "Format:\nQUEST 'npc-name'\n", Command::Quest),
        "QUESTS" => Ok(Command::Quests),
        "CHAT" => parse_chat(&parts),
        "GROUP" => parse_group(&parts),
        _ => Err(MALFORMED_COMMAND_ERR.to_string()),
    }
}
