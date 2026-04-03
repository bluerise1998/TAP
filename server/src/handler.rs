use std::net::SocketAddr;
use std::sync::Arc;
use tap_common::{Command, Response, parse_command};
use tokio::io::BufReader;
use tokio::net::TcpStream;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;
use tokio::sync::broadcast::Receiver;

use crate::commands::{handle_drop, handle_inventory, handle_look, handle_move, handle_status, handle_take, handle_talk, handle_who, handle_chat};
use crate::connection::{read_line, send_response};
use crate::event::{EventPresence, EventSender, GameEvent, broadcast};
use crate::player::{Player, SharedPlayers, remove_player};
use crate::world::World;

async fn process_command(
    line: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    shared_player: &SharedPlayers,
    username: &str,
    sender: EventSender,
) -> bool {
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
                false
            }
            Command::Status => handle_status(shared_player, username, write_half).await,
            Command::Inventory => handle_inventory(shared_player, username, write_half).await,
            Command::Take(item) =>
            {
                handle_take(
                    shared_player,
                    the_world,
                    username,
                    item,
                    write_half,
                )
                .await
            },
            Command::Drop(item) =>
            {
                handle_drop(
                    shared_player,
                    the_world,
                    username,
                    item,
                    write_half,
                )
                .await
            },
            Command::Who =>
            {
                handle_who(shared_player, username, write_half).await
            },
            Command::Talk(npc_name) =>
            {
                handle_talk(&npc_name,
                     write_half, the_world, username, shared_player).await
            },
            Command::Chat(chatscope, message) =>
            {
                handle_chat(username, shared_player,
                    write_half, sender, chatscope, message).await
            }
            _ => {
                let response = Response::Err(400, "not implemented".to_string());
                let text = format!("{response}");
                if !send_response(write_half, &text).await {
                    return false;
                }
                true
            }
            
        },
        Err(err) => {
            if !send_response(write_half, &err).await {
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
                let mut access_player = shared_player.write().await;
                if access_player.contains_key(&username) {
                    send_response(write_half, "ERR 201 NAME_IN_USE\n").await;
                    continue;
                }
                access_player.insert(username.clone(), Player::new(username.clone()));
                if !send_response(write_half, "OK connected\n").await {
                    return None;
                }
                return Some(username);
            }
            _ => {
                if !send_response(write_half, "ERR 400 CONNECT_FIRST\n").await {
                    return None;
                }
            }
        }
    }
}

async fn handle_disconnect(shared_player: &SharedPlayers, username: &str, sender: &EventSender) {
    let player = shared_player.read().await;
    let room = match player.get(username) {
        Some(p) => p.room.clone(),
        None => return,
    };
    drop(player);

    let event = GameEvent::Presence 
    {
        username: username.to_string(),
        room_id: room,
        state: EventPresence::Leave,
    };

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
    GameEvent::Presence { username: u, room_id, state } => {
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
    GameEvent::ChatGlobal { username: u, message: message} => {
        if u != username
        {
          let msg = format!("EVT GLOBAL CHAT {} {}\n", u, message);
          send_response(write_half, &msg).await;  
        }
    }
    GameEvent::ChatRoom { username: u, room_id, message } => {
        if my_player.room == room_id && u != username
        {
            let msg = format!("EVT ROOM CHAT {} {}\n", u, message);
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
    let _ = addr;
    let (read_half, mut write_half) = stream.split();

    if !send_response(&mut write_half, "OK hello proto=1\n").await {
        return;
    }

    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    let username =
        match first_connect(&mut line, &mut reader, &mut write_half, &shared_player).await {
            Some(name) => name,
            None => return,
        };

    loop {
        tokio::select! {
            read_success = read_line(&mut line, &mut reader) => {
                if !read_success {
                    handle_disconnect(&shared_player, &username, &sender).await;
                    return;
                }
                if !process_command(&line, &mut write_half, &the_world, &shared_player, &username, sender.clone()).await {
                    handle_disconnect(&shared_player, &username, &sender).await;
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
