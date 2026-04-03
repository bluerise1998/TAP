use tap_common::ChatScope;
use tokio::net::tcp::WriteHalf;
use crate::{event::broadcast, player::SharedPlayers};
use crate::world::World;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::event::{EventSender, GameEvent};
use crate::connection::send_response;

pub async fn handle_chat(
    username: &str,
    shared_player: &SharedPlayers,
    write_half: &mut WriteHalf<'_>,
    sender: EventSender,
    chatscope: ChatScope,
    message: String) -> bool
{
    let players = shared_player.read().await;
    let player = match players.get(username)
    {
        Some(p) => p,
        None => return true
    };
    match chatscope
    {
        ChatScope::Global => 
        {
           let event = 
           GameEvent::ChatGlobal { username: username.to_string(), message:message };
           drop(players);
           broadcast(&sender, event);
           send_response(write_half, "OK\n").await;
        }
        ChatScope::Room =>
        {
           let event = 
           GameEvent::ChatRoom { username: username.to_string()
            , room_id: player.room.clone(), message: message };
           drop(players);
           broadcast(&sender, event);
           send_response(write_half, "OK\n").await;
        }
        ChatScope::Group =>
        {
           
        }
    }
   true
}