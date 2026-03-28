use tokio::net::tcp::{WriteHalf, ReadHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncWriteExt, AsyncBufReadExt};
use tokio::io::BufReader;
use std::collections::HashMap;
use std::net::SocketAddr;
use tokio::sync::broadcast::{Sender, Receiver};
use tap_common::{parse_command, Command, Response};
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::world::{load_world, World};
mod world;

struct Player
{
    username: String,
    room: String,
    items: Vec<String>,
    hp: u32,
}

async fn send_response(write_half: &mut WriteHalf<'_>, send_message: &str) -> bool
{
    if let Err(e) =
        write_half.write_all(send_message.as_bytes()).await
        {
            println!("Error for write to the client {}", e);
            return false
        }
    true
}

async fn read_lines(line: &mut String,reader: &mut BufReader<ReadHalf<'_>>) -> bool
{
    line.clear();
    match reader.read_line(line).await
    {
        Err(e) => 
        {
            println!("can't read the line {}", e);
            return false
        }
        Ok(0) => 
        {
            print!("Client disconnected");
            return false
        }
        Ok(_) => println!("{}", line)
    }
    true
}

async fn handle_look(shared_player: &Arc<RwLock<HashMap<String, Player>>>,
    the_world: &Arc<RwLock<World>>, username: &str, write_half: &mut WriteHalf<'_>)
    -> bool
{
    let access_player 
    = shared_player.read().await;
    let room  = match access_player.get(username)
    {
        Some(player) => &player.room,
        None => return true
    };
    let shared_world 
    = the_world.read().await;
    let room_data = match shared_world.rooms.get(room)
    {
        Some(r) => r,
        None => return true
    };
    let format_room = format!("loc.{}", room);
    let mut room_items: Vec<String> = Vec::new();
    for (key, value) in shared_world.items.iter()
    {
        if &value.location == room
        {
            let my_format = format!("item.{}", key);
            room_items.push(my_format);
        }
    }
    let mut room_players: Vec<String> = Vec::new();
    for (key, value) in access_player.iter()
    {
        if &value.room == room
        {
            room_players.push(key.clone());
        }
    }
    let mut room_npcs: Vec<String> = Vec::new();
    for (key, value) in shared_world.npcs.iter()
    {
        if &value.location == room
        {
            let my_format = format!("npc.{}", key);
            room_npcs.push(my_format);
        }
    }
    let mut exits: HashMap<String, String> = HashMap::new();

    for (key, value) in room_data.exits.iter()
    {
        let form = format!("loc.{}", value);
        exits.insert(key.clone(), form);
    }
    let json = serde_json::json!({
        "room": {
            "id": format_room,
            "name": room_data.name,
            "description": room_data.description,
            "exits": exits
        },
        "items": room_items,
        "players": room_players,
        "npcs": room_npcs
    });
    let text = format!("OK {}\n", json);
    send_response(write_half, &text).await
}


async fn handle_move(shared_player: &Arc<RwLock<HashMap<String, Player>>>,
    the_world: &Arc<RwLock<World>>, username: &str, write_half: &mut WriteHalf<'_>,
    direction: String, sender: Sender<MessageSend>)
    -> bool
{
    let players = shared_player.read().await;
    let current_room = match players.get(username)
    {
        Some(user) => user.room.clone(),
        None => return true
    };
    drop(players);
    let world = the_world.read().await;
    let exits = match world.rooms.get(&current_room)
    {
        Some(room) => &room.exits,
        None => return true
    };
    let destination = match exits.get(&direction)
    {
        Some(dest) => dest.clone(),
        None =>
        {
            send_response(write_half,
            "ERR 301 NO_EXIT\n").await;
            return true
        }
    };
    drop(world);
    let mut players_mut = shared_player.write().await;
    if let Some(player) = players_mut.get_mut(username)
    {
        player.room = destination.clone();
        let message_leave = MessageSend{username: username.to_string(),
            room_id: current_room, state: EventPresence::Leave};
        if let Err(e) = sender.send(message_leave)
        {
            println!("No receiver listening {}", e);
        }
        let message_enter = MessageSend{username: username.to_string(),
            room_id: player.room.clone(), state: EventPresence::Enter};
        if let Err(e) = sender.send(message_enter)
        {
            println!("No receiver listening {}", e);
        }
    }
    let text = format!("OK room=loc.{}\n", destination);
    send_response(write_half, &text).await
}

async fn process_command(
    line: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    shared_player: &Arc<RwLock<HashMap<String, Player>>>,
    username: &str, sender: Sender<MessageSend>
) -> bool
{
    match parse_command(line)
    {
        Ok(command) =>
        {
            match command 
            {
                Command::Look =>
                {
                    return handle_look(shared_player, 
                        the_world, username, write_half).await;
                },
                Command::Move(direction) =>
                {
                    return handle_move(shared_player,
                        the_world, username, write_half, direction,
                        sender).await;
                },
                Command::Quit =>
                {
                    send_response(write_half, "OK bye\n").await;
                    return false
                },
                Command::Status =>
                {
                    let player 
                    = shared_player.read().await;
                    let hp_player = match player.get(username)
                    {
                        Some(player) => &player.hp,
                        None => return true
                    };
                    let json_hp = serde_json::json!(
                        {
                            "max_hp": 100,
                            "hp": hp_player,
                            "status": "normal"
                        });
                    let text_to_send = format!("OK {}\n", json_hp);
                    send_response(write_half, &text_to_send).await
                },
                Command::Inventory =>
                {
                    let player 
                    = shared_player.read().await;
                    let item_player = match player.get(username)
                    {
                        Some(player) => &player.items,
                        None => return true
                    };
                    let json_item = serde_json::json!(item_player);
                    let text_to_send = format!("OK {}\n", json_item);
                    send_response(write_half, &text_to_send).await 
                },
                
                _ =>
                {
                    let response = Response::Err(400, "not implemented".to_string());
                    let text = format!("{}", response);
                    if send_response(write_half, &text).await == false{
                        return false;
                    }
                    return true
                }
            };
        }
        Err(err) => 
        {
            if send_response(write_half, &err).await == false {
                return false;
            }
        }
    }
    true
}

async fn first_connect(
    line: &mut String, 
    reader: &mut BufReader<ReadHalf<'_>>,
    write_half: &mut WriteHalf<'_>,
    shared_player: &Arc<RwLock<HashMap<String, Player>>>
) -> Option<String>
{
    loop 
    {
        if read_lines(line, reader).await == false {
            return None
        }
        match parse_command(&line)
        {
            Ok(Command::Connect(username)) =>
            {
                let mut access_player 
                = shared_player.write().await;
                if access_player.contains_key(&username)
                {
                    send_response(write_half, "ERR 201 NAME_IN_USE\n")
                    .await;
                    continue;
                }
                access_player.insert(username.clone(),
                Player{username:username.clone(), 
                room: "square".to_string(), items: Vec::new(),
                hp: 100} );
                if send_response(write_half, "OK connected\n").await == false{
                    return None;
                }

                return Some(username)
            }
            _ => if send_response(write_half, "ERR 400 CONNECT_FIRST\n")
                .await == false {
                    return None;
                }
        }
    }
}

async fn handle_client(mut stream: TcpStream,
    addr: SocketAddr,
    the_world:Arc<RwLock<World>>,
    shared_player: Arc<RwLock<HashMap<String, Player>>>,
    sender: Sender<MessageSend>, mut receiver: Receiver<MessageSend>) 
{
    let (read_half, mut write_half) 
    = stream.split();
    if send_response(&mut write_half, "OK hello proto=1\n")
    .await == false {
        return ;
    }
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    let username = match first_connect(&mut line, &mut reader,
    &mut write_half, &shared_player).await
    {
        Some(name) => name,
        None => return,
    };
    loop
    {
        tokio::select! 
        {
            // Branch 1: Wait for a command from the connected client
            read_success = read_lines(&mut line, &mut reader) => {
                if read_success == false 
                {
                    let player = shared_player.read().await;
                    let my_player = match player.get(&username)
                    {
                        Some(player) => player,
                        None => return
                    };
                    let room = my_player.room.clone();
                    drop(player);
                    let message_leave = MessageSend 
                    {
                        username: username.to_string(),
                        room_id: room,
                        state: EventPresence::Leave
                    };
                    remove_player(shared_player.clone(), &username).await;
                    sender.send(message_leave);

                    return;
                }
                if process_command(&line, &mut write_half,
                &the_world, &shared_player, &username, sender.clone()).await == false 
                {
                    let player = shared_player.read().await;
                    let my_player = match player.get(&username)
                    {
                        Some(player) => player,
                        None => return
                    };
                    let room = my_player.room.clone();
                    drop(player);
                    let message_leave = MessageSend 
                    {
                        username: username.to_string(),
                        room_id: room,
                        state: EventPresence::Leave
                    };
                    remove_player(shared_player.clone(), &username).await;
                    sender.send(message_leave);

                    return;
                }
            }
            // Branch 2: Wait for an event from the server's broadcast channel
            recv_result = receiver.recv() => {
                if let Ok(message) = recv_result 
                {
                    let player = shared_player.read().await;
                    let my_player = match player.get(&username)
                    {
                        Some(player) => player,
                        None => return
                    };

                    // is bob in the tavern, where the event happened?"
                    if my_player.room == message.room_id
                    {   // "is alice (who triggered it) not bob (me)?"
                        if message.username != username
                        {
                            match message.state
                            {
                                EventPresence::Enter =>
                                {
                                    let form = format!("EVT ROOM PRESENCE ENTER {}\n", message.username);
                                    send_response(&mut write_half, &form).await;
                                }
                                EventPresence::Leave =>
                                {
                                    let form = format!("EVT ROOM PRESENCE LEAVE {}\n", message.username);
                                    send_response(&mut write_half, &form).await;
                                }
                            }
                        }

                    }
                    
                    // TODO: Handle the broadcast event
                    // Example: send_response(&mut write_half, &format!("Event triggered by: {}", message.username)).await;
                }
            }
        }
    }
}

async fn remove_player(shared_player: Arc<RwLock<HashMap<String, Player>>>, username: &str)
{
    let mut player 
    = shared_player.write().await;
        player.remove(username);
}
#[derive(Clone)]
pub enum EventPresence
{
    Enter,
    Leave
}
#[derive(Clone)]
pub struct MessageSend 
{
    username: String,
    room_id: String,
    state: EventPresence,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let world = load_world()?;
    let players: HashMap<String, Player> = HashMap::new();
    println!("World loaded: {} rooms", world.rooms.len());
    let listener = 
    TcpListener::bind("127.0.0.1:4242").await?;
    println!("creation of the server succeed {:?}", listener);
    let the_world = Arc::new(RwLock::new(world));
    let shared_players 
    = Arc::new(RwLock::new(players));
    let (sender, _) 
    = tokio::sync::broadcast::channel::<MessageSend>(32);
    loop 
    {
        let the_world = the_world.clone();
        let shared_players = shared_players.clone();
        let sender = sender.clone();
        let receiver = sender.subscribe();
        let (stream, addr) = listener.accept().await?;
        println!("{:?}", addr);
        tokio::spawn(handle_client(stream, addr,
            the_world, shared_players, sender, receiver));
    }
    Ok(())
}
