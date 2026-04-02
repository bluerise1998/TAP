use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

use crate::connection::send_response;
use crate::player::SharedPlayers;
use crate::world::World;

pub async fn handle_look(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let access_player = shared_player.read().await;
    let room = match access_player.get(username) {
        Some(player) => &player.room,
        None => return true,
    };

    let shared_world = the_world.read().await;
    let room_data = match shared_world.rooms.get(room) {
        Some(r) => r,
        None => return true,
    };

    let format_room = format!("loc.{room}");

    let room_items: Vec<String> = shared_world
        .items
        .iter()
        .filter(|(_, item)| &item.location == room)
        .map(|(key, _)| format!("item.{key}"))
        .collect();

    let room_players: Vec<String> = access_player
        .iter()
        .filter(|(_, player)| &player.room == room)
        .map(|(key, _)| key.clone())
        .collect();

    let room_npcs: Vec<String> = shared_world
        .npcs
        .iter()
        .filter(|(_, npc)| &npc.location == room)
        .map(|(key, _)| format!("npc.{key}"))
        .collect();

    let exits: HashMap<String, String> = room_data
        .exits
        .iter()
        .map(|(key, value)| (key.clone(), format!("loc.{value}")))
        .collect();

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

    let text = format!("OK {json}\n");
    send_response(write_half, &text).await
}
