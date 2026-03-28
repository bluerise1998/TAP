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
    Quests
}

pub enum ChatScope {
    Global,
    Room,
    Group
}

pub enum GroupAction {
    Create,
    Invite(String),
    Join(String),
    Leave
}

pub enum Response {
    Ok(String),
    Err(u16, String)
}

pub enum RoomEvent{
    Enter(String),
    Chat(String, String),
    Leave(String)
}

pub enum GroupEvent{
    Invitation(String),
    Join(String),
    Leave(String),
    Chat(String, String)
}

pub enum Event{
    GlobalChat(String, String),
    Room(RoomEvent),
    Group(GroupEvent),
    PlayerCounter(u32)
}

const HELP_TEXT: &str = "Available Format:\n
        CONNECT 'USERNAME'\n
        LOOK\n
        STATUS\n
        QUESTS\n
        INVENTORY\n
        WHO\n
        QUIT\n
        MOVE NORTH - MOVE EAST - MOVE WEST - MOVE SOUTH\n
        TAKE 'item'\n
        DROP 'item'\n
        TALK 'npc-name'\n
        ATTACK 'npc-name'\n
        QUEST 'npc-name'\n
        GROUP CREATE - GROUP LEAVE - GROUP INVITE 'USERNAME' - GROUP JOIN 'USERNAME'\n
        CHAT GLOBAL 'message'- CHAT ROOM 'message'- CHAT GROUP 'message'\n";

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
            Response::Ok(data) => write!(f, "OK {}\n", data),
            Response::Err(code, message ) =>
            write!(f, "ERR {} {}\n", code, message) 
        }
    }
}

impl fmt::Display for GroupEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
            GroupEvent::Invitation(username) =>
            write!(f, "INVITE {}", username),
            GroupEvent::Join(username) =>
            write!(f, "JOIN {}", username),
            GroupEvent::Leave(username) =>
            write!(f, "LEAVE {}", username),
            GroupEvent::Chat(username, message ) =>
            write!(f, "CHAT {} {}", username, message)
        }
    }
}

impl fmt::Display for RoomEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
            RoomEvent::Enter(username) => 
            write!(f, "PRESENCE ENTER {}", username),
            RoomEvent::Chat(username, message ) =>
            write!(f, "CHAT {} {}", username, message),
            RoomEvent::Leave(username) =>
            write!(f, "PRESENCE LEAVE {}", username)
        }
    }
}

impl fmt::Display for ChatScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
            ChatScope::Global => write!(f, "GLOBAL"),
            ChatScope::Room => write!(f, "ROOM"),
            ChatScope::Group => write!(f, "GROUP"),
        }
    }
}

impl fmt::Display for GroupAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
            GroupAction::Create => write!(f, "CREATE"),
            GroupAction::Leave => write!(f, "LEAVE"),
            GroupAction::Invite(username) => write!(f, "INVITE {}", username),
            GroupAction::Join(username) => write!(f, "JOIN {}", username),
        }
    }
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self
        {
           Event::GlobalChat(username,message ) =>
           write!(f, "EVT GLOBAL CHAT {} {}\n", username, message),
           Event::PlayerCounter(count) => 
           write!(f, "EVT STATS players={}\n", count),
           Event::Room(room_event) =>
           write!(f, "EVT ROOM {}\n", room_event),
           Event::Group(group_event) =>
           write!(f, "EVT GROUP {}\n", group_event)

        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self
        {
            Command::Connect(username) => write!(f, "CONNECT {}\n", username),
            Command::Look => write!(f, "LOOK\n"),
            Command::Move(direction) => write!(f, "MOVE {}\n", direction),
            Command::Quit => write!(f, "QUIT\n"),
            Command::Chat(scope, message ) => 
            write!(f, "CHAT {} {}\n", scope, message),
            Command::Who => write!(f, "WHO\n"),
            Command::Group(event) => write!(f, "GROUP {}\n", event),
            Command::Take(item) => write!(f, "TAKE {}\n", item),
            Command::Drop(item) => write!(f, "DROP {}\n", item),
            Command::Inventory => write!(f, "INVENTORY\n"),
            Command::Talk(npc_name) => write!(f, "TALK {}\n", npc_name),
            Command::Attack(npc_name) => write!(f, "ATTACK {}\n", npc_name),
            Command::Status => write!(f, "STATUS\n"),
            Command::Quest(npc_name) => write!(f, "QUEST {}\n", npc_name),
            Command::Quests => write!(f, "QUESTS\n"),
        }
    }
}

fn parse_single_arg(parts: &[&str],
   message: &str,
   command: fn(String) -> Command) -> Result<Command, String>
{
    let args = parts.get(1).ok_or(
    message.to_string())?;
    Ok(command(args.to_string()))
}


fn parse_chat(parts: &[&str]) -> Result<Command, String>
{
    let error_message =
    "Format:\nCHAT GLOBAL 'message'- CHAT ROOM 'message'- CHAT GROUP 'message'\n";
    let args = parts.get(1).ok_or(
    error_message.to_string())?;
    let chat_parts: Vec<&str>= args.splitn(2, ' ').collect();
    let scope = match chat_parts[0]
    {
        "GLOBAL" => ChatScope::Global,
        "ROOM" => ChatScope::Room,
        "GROUP" => ChatScope::Group,
        _ => return Err(error_message.to_string())
    };
    let chat =
    chat_parts.get(1).ok_or(error_message.to_string())?;
    Ok(Command::Chat(scope, chat.to_string()))
}

fn parse_group(parts: &[&str]) -> Result<Command, String>
{
    let error_message =
    "Format:\nGROUP CREATE - GROUP LEAVE - GROUP INVITE 'USERNAME'
     - GROUP JOIN 'USERNAME'\n";
    let name = parts.get(1).ok_or(
    error_message.to_string())?;
    let args: Vec<&str> = name.splitn(2, ' ').collect();
    let group = match args[0]
    {
        "CREATE" => GroupAction::Create,
        "LEAVE" => GroupAction::Leave,
        "INVITE" =>
        {
            let username =
            args.get(1).ok_or(error_message.to_string())?;
            GroupAction::Invite(username.to_string())
        }
        "JOIN" =>
        {
            let username =
            args.get(1).ok_or(error_message.to_string())?;
            GroupAction::Join(username.to_string())
        }
        _ => return Err(error_message.to_string()),
    };
    Ok(Command::Group(group))
}

pub fn parse_command(input: &str) -> Result<Command, String>
{
    let parts: Vec<&str> = input.trim().splitn(2, ' ').collect();
    match parts[0]
    {
        "CONNECT" => parse_single_arg(&parts,
            "Format:\nCONNECT 'USERNAME'\n", Command::Connect),
        "QUIT" => Ok(Command::Quit),
        "LOOK" => Ok(Command::Look),
        "STATUS" => Ok(Command::Status),
        "WHO" => Ok(Command::Who),
        "MOVE" => parse_single_arg(&parts,
            "Format:\nMOVE NORTH|EAST|WEST|SOUTH\n", Command::Move),
        "TAKE" => parse_single_arg(&parts, 
            "Format:\nTAKE 'item'\n", Command::Take),
        "DROP" => parse_single_arg(&parts, 
            "Format:\nDROP 'item'\n", Command::Drop),
        "INVENTORY" => Ok(Command::Inventory),
        "TALK" => parse_single_arg(&parts, 
            "Format:\nTALK 'npc-name'\n", Command::Talk),
        "ATTACK" => parse_single_arg(&parts, 
            "Format:\nATTACK 'npc-name'\n", Command::Attack),
        "QUEST" => parse_single_arg(&parts, 
            "Format:\nQUEST 'npc-name'\n", Command::Quest),
        "QUESTS" => Ok(Command::Quests),
        "CHAT" => parse_chat(&parts),
        "GROUP" => parse_group(&parts),
        _ => Err(HELP_TEXT.to_string())
    }
}
