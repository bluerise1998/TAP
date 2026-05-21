use crate::commands::{
    handle_attack, handle_chat, handle_drop, handle_group, handle_inventory, handle_look,
    handle_move, handle_quest, handle_quests, handle_status, handle_take, handle_talk, handle_who,
};
use crate::connection::{read_line, send_response};
use crate::event::{EventPresence, EventSender, GameEvent, broadcast};
use crate::player::{Player, SharedPlayers, remove_player};
use crate::world::World;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tap_common::{Command, parse_command};
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;
use tokio::sync::broadcast::Receiver;

#[tracing::instrument(
    skip(write_half, the_world, shared_player, sender),
    fields(player = %username, command = %line)
)]
async fn process_command(
    line: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    shared_player: &SharedPlayers,
    username: &str,
    sender: EventSender,
) -> bool {
    let mut players = shared_player.write().await;
    let player = match players.get_mut(username) {
        Some(p) => p,
        None => return true,
    };
    if player.last_command_time.elapsed() > Duration::from_secs(5) {
        player.last_command_time = Instant::now();
        player.command_count = 0;
    } else {
        player.command_count += 1;
        if player.command_count > 20 {
            tracing::warn!(player = %username,
                command = %player.command_count, "Potential command flooding detected");
        }
    }
    drop(players);
    tracing::info!(player = %username, command = %line, "Command received");
    match parse_command(line) {
        Ok(command) => match command {
            Command::Look => handle_look(shared_player, the_world, username, write_half).await,
            Command::Move(direction) => {
                handle_move(
                    shared_player,
                    the_world,
                    username,
                    write_half,
                    direction,
                    sender,
                )
                .await
            }
            Command::Quit => {
                send_response(write_half, "OK bye\n").await;
                tracing::info!(player = %username, "Player quit");
                false
            }
            Command::Status => handle_status(shared_player, username, write_half).await,
            Command::Inventory => handle_inventory(shared_player, username, write_half).await,
            Command::Take(item) => {
                handle_take(shared_player, the_world, username, item, write_half).await
            }
            Command::Drop(item) => {
                handle_drop(shared_player, the_world, username, item, write_half).await
            }
            Command::Who => handle_who(shared_player, username, write_half).await,
            Command::Talk(npc_name) => {
                handle_talk(&npc_name, write_half, the_world, username, shared_player).await
            }
            Command::Chat(chatscope, message) => {
                handle_chat(
                    username,
                    shared_player,
                    write_half,
                    sender,
                    chatscope,
                    message,
                )
                .await
            }
            Command::Attack(npc_name) => {
                handle_attack(
                    shared_player,
                    the_world,
                    username,
                    npc_name,
                    write_half,
                    sender,
                )
                .await
            }
            Command::Quests => handle_quests(shared_player, username, write_half).await,
            Command::Quest(npc_name) => {
                handle_quest(shared_player, username, write_half, the_world, npc_name).await
            }
            Command::Group(action) => {
                handle_group(shared_player, username, write_half, sender, action).await
            }
            Command::Connect(_) => {
                send_response(write_half, "ERR 400 ALREADY_CONNECTED\n").await;
                true
            }
        },
        Err(err) => {
            tracing::warn!(player = %username, input = %line, error = %err, "Invalid command received");
            let response = if err.starts_with("ERR ") {
                err
            } else {
                "ERR 400 MALFORMED_COMMAND\n".to_string()
            };
            if !send_response(write_half, &response).await {
                return false;
            }
            true
        }
    }
}

async fn first_connect(
    line: &mut String,
    reader: &mut BufReader<tokio::net::tcp::ReadHalf<'_>>,
    write_half: &mut WriteHalf<'_>,
    shared_player: &SharedPlayers,
) -> Option<String> {
    loop {
        if !read_line(line, reader).await {
            return None;
        }
        match parse_command(line) {
            Ok(Command::Connect(username)) => {
                tracing::info!(requested_username = %username, "CONNECT command received");
                let mut access_player = shared_player.write().await;
                if access_player.contains_key(&username) {
                    send_response(write_half, "ERR 201 NAME_IN_USE\n").await;
                    tracing::warn!(player = %username, "Connection rejected: name already in use");
                    continue;
                }
                access_player.insert(username.clone(), Player::new(username.clone()));
                if !send_response(write_half, "OK connected\n").await {
                    return None;
                }
                return Some(username);
            }
            _ => {
                tracing::warn!(input = %line.trim_end_matches('\n'), "Client sent command before CONNECT");
                if !send_response(write_half, "ERR 400 CONNECT_FIRST\n").await {
                    return None;
                }
            }
        }
    }
}

async fn handle_disconnect(
    shared_player: &SharedPlayers,
    username: &str,
    sender: &EventSender,
    addr: SocketAddr,
) {
    let player = shared_player.read().await;
    let room = match player.get(username) {
        Some(p) => p.room.clone(),
        None => return,
    };
    drop(player);

    let event = GameEvent::Presence {
        username: username.to_string(),
        room_id: room.clone(),
        state: EventPresence::Leave,
    };
    tracing::info!(player = %username,addr = %addr, room = %room, "Player disconnected");
    remove_player(shared_player.clone(), username).await;
    broadcast(sender, event);
}

async fn handle_room_event(
    event: GameEvent,
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) {
    let player = shared_player.read().await;
    let my_player = match player.get(username) {
        Some(p) => p,
        None => return,
    };
    match event {
        // u: who move ?, room_id: the room where the moove happen, state: if enter or leave the room
        GameEvent::Presence {
            username: u,
            room_id,
            state,
        } => {
            if my_player.room == room_id && u != username {
                let msg = match state {
                    EventPresence::Enter => format!("EVT ROOM PRESENCE ENTER {}\n", u),
                    EventPresence::Leave => format!("EVT ROOM PRESENCE LEAVE {}\n", u),
                };
                send_response(write_half, &msg).await;
            }
        }
        // u: the person who SENT the msg
        // username: the player task is running who receive
        GameEvent::ChatGlobal {
            username: u,
            message: messages,
        } => {
            if u != username {
                let msg = format!("EVT GLOBAL CHAT {} {}\n", u, messages);
                send_response(write_half, &msg).await;
            }
        }
        GameEvent::ChatRoom {
            username: u,
            room_id,
            message,
        } => {
            if my_player.room == room_id && u != username {
                let msg = format!("EVT ROOM CHAT {} {}\n", u, message);
                send_response(write_half, &msg).await;
            }
        }
        GameEvent::GroupInvite { leader, target } => {
            if target == username {
                let msg = format!("EVT GROUP INVITE {leader}\n");
                send_response(write_half, &msg).await;
            }
        }
        GameEvent::GroupJoin {
            group_id,
            username: u,
        } => {
            if my_player.group_id.as_deref() == Some(group_id.as_str()) && u != username {
                let msg = format!("EVT GROUP JOIN {u}\n");
                send_response(write_half, &msg).await;
            }
        }
        GameEvent::GroupLeave {
            group_id,
            username: u,
        } => {
            if my_player.group_id.as_deref() == Some(group_id.as_str()) && u != username {
                let msg = format!("EVT GROUP LEAVE {u}\n");
                send_response(write_half, &msg).await;
            }
        }
        GameEvent::ChatGroup {
            group_id,
            username: u,
            message,
        } => {
            if my_player.group_id.as_deref() == Some(group_id.as_str()) && u != username {
                let msg = format!("EVT GROUP CHAT {} {}\n", u, message);
                send_response(write_half, &msg).await;
            }
        }
    }
}

pub async fn handle_client(
    mut stream: TcpStream,
    addr: SocketAddr,
    the_world: Arc<RwLock<World>>,
    shared_player: SharedPlayers,
    sender: EventSender,
    mut receiver: Receiver<GameEvent>,
) {
    let (read_half, mut write_half) = stream.split();

    if !send_response(&mut write_half, "OK hello proto=1\n").await {
        return;
    }
    tracing::info!(ip = %addr, "New client connection established");
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    let username =
        match first_connect(&mut line, &mut reader, &mut write_half, &shared_player).await {
            Some(name) => name,
            None => {
                tracing::info!(ip = %addr, "Client disconnected before completing CONNECT");
                return;
            }
        };
    tracing::info!(ip = %addr, player = %username, "Player connected");

    loop {
        tokio::select! {
            read_success = read_line(&mut line, &mut reader) => {
                if !read_success {
                    handle_disconnect(&shared_player, &username, &sender, addr).await;
                    return;
                }
                if !process_command(&line, &mut write_half, &the_world, &shared_player, &username, sender.clone()).await {
                    handle_disconnect(&shared_player, &username, &sender, addr).await;
                    return;
                }
            }
            recv_result = receiver.recv() => {
                if let Ok(event) = recv_result {
                    handle_room_event(event, &shared_player, &username, &mut write_half).await;
                }
            }
        }
    }
}
