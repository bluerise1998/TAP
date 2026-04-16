use crate::connection::send_response;
use crate::event::{EventPresence, EventSender, GameEvent, broadcast};
use crate::player::SharedPlayers;
use crate::world::World;
use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

pub async fn handle_move(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    write_half: &mut WriteHalf<'_>,
    direction: String,
    sender: EventSender,
) -> bool {
    let players = shared_player.read().await;
    let current_room = match players.get(username) {
        Some(user) => user.room.clone(),
        None => return true,
    };
    drop(players);

    let world = the_world.read().await;
    let exits = match world.rooms.get(&current_room) {
        Some(room) => &room.exits,
        None => return true,
    };

    let destination = match exits.get(&direction) {
        Some(dest) => dest.clone(),
        None => {
            send_response(write_half, "ERR 301 NO_EXIT\n").await;
            return true;
        }
    };
    drop(world);

    let mut players_mut = shared_player.write().await;
    if let Some(player) = players_mut.get_mut(username) {
        player.room = destination.clone();
        broadcast(
            &sender,
            GameEvent::Presence {
                username: username.to_string(),
                room_id: current_room.clone(),
                state: EventPresence::Leave,
            },
        );
        broadcast(
            &sender,
            GameEvent::Presence {
                username: username.to_string(),
                room_id: player.room.clone(),
                state: EventPresence::Enter,
            },
        );
    }

    let text = format!("OK room=loc.{destination}\n");
    tracing::info!(player = %username, from = %current_room, to = %destination, "Player moved");
    send_response(write_half, &text).await
}
