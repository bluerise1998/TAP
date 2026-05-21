use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

use crate::connection::send_response;
use crate::player::SharedPlayers;
use crate::world::{Item, World};

fn matches_item_name(query: &str, item_id: &str, item: &Item) -> bool {
    let normalized = query.trim();
    let canonical = normalized.strip_prefix("item.").unwrap_or(normalized);
    canonical.eq_ignore_ascii_case(item_id) || normalized.eq_ignore_ascii_case(&item.name)
}

fn resolve_item_id(world: &World, item_name: &str) -> Option<String> {
    world
        .items
        .iter()
        .find(|(item_id, item)| matches_item_name(item_name, item_id, item))
        .map(|(item_id, _)| item_id.clone())
}

pub async fn handle_take(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    item_name: String,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let mut player = shared_player.write().await;
    let mut world = the_world.write().await;
    let my_player = match player.get_mut(username) {
        Some(p) => p,
        None => return true,
    };
    let item_id = match resolve_item_id(&world, &item_name) {
        Some(item_id) => item_id,
        None => {
            send_response(write_half, "ERR 404 ITEM_NOT_FOUND\n").await;
            return true;
        }
    };
    let item = match world.items.get_mut(&item_id) {
        Some(item) => item,
        None => {
            send_response(write_half, "ERR 404 ITEM_NOT_FOUND\n").await;
            return true;
        }
    };
    if item.obtainable && item.location == my_player.room {
        item.location = username.to_string();
        my_player.items.push(item_id.clone());
    } else {
        send_response(write_half, "ERR 404 ITEM_NOT_FOUND\n").await;
        return true;
    }
    tracing::info!(player = %username, item = %item_id, "Item taken from room");

    send_response(write_half, &format!("OK taken=item.{}\n", item_id)).await;
    true
}

pub async fn handle_drop(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    item_name: String,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let mut player = shared_player.write().await;
    let mut world = the_world.write().await;
    let my_player = match player.get_mut(username) {
        Some(p) => p,
        None => return true,
    };
    let item_id = match resolve_item_id(&world, &item_name) {
        Some(item_id) => item_id,
        None => {
            send_response(write_half, "ERR 404 ITEM_NOT_IN_INVENTORY\n").await;
            return true;
        }
    };
    if !my_player.items.contains(&item_id) {
        send_response(write_half, "ERR 404 ITEM_NOT_IN_INVENTORY\n").await;
        return true;
    }
    if let Some(i) = world.items.get_mut(&item_id) {
        i.location = my_player.room.clone();
        my_player.items.retain(|item| item != &item_id);
    }
    tracing::info!(player = %username, item = %item_id, "Item dropped in room");
    send_response(write_half, &format!("OK dropped=item.{}\n", item_id)).await;
    true
}
/*
.contains(&item_name) — returns true/false if the item is in the vec. Good for checking before you act.
.position(|item| item == &item_name) — returns Some(index) with the position, or None. You can then use .remove(index) to delete just that one element.
.iter().find(|item| ...) — returns a reference to the first match.
*/
