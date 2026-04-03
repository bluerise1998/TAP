use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

use crate::connection::send_response;
use crate::player::SharedPlayers;
use crate::world::World;

pub async fn handle_take(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    item_name: String,
    write_half: &mut WriteHalf<'_>,
) -> bool 
{
    let mut player = shared_player.write().await;
    let mut world = the_world.write().await;
    let my_player = match player.get_mut(username)
    {
        Some(p) => p,
        None => return true
    };
    let item = match world.items.get_mut(&item_name)
    {
        Some(item) => item,
        None => 
        {
            send_response(write_half, "ERR 404 item not found\n").await;
            return  true
        }
    };
    if item.obtainable && item.location == my_player.room
    {
        item.location = username.to_string();
        my_player.items.push(item_name.clone());
    }
    else 
    {
        if !item.obtainable
        {
            send_response(write_half, "ERR 403 cannot take this item\n").await;
        }
        else if item.location == username 
        {
            send_response(write_half, "ERR 400 you already have this item\n").await;
        }
        else //item.location != my_player.room 
        {
            send_response(write_half, "ERR 404 item not found\n").await;
        }
        return true;  
    }
    tracing::info!(player = %username, item = %item_name, "Item taken from room");

    send_response(write_half, &format!("OK taken=item.{}\n", item_name)).await;
    true
}

pub async fn handle_drop(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    item_name: String,
    write_half: &mut WriteHalf<'_>,
) -> bool 
{
    let mut player = shared_player.write().await;
    let mut world = the_world.write().await;
    let my_player = match player.get_mut(username)
    {
        Some(p) => p,
        None => return true
    };
    if !my_player.items.iter().any(|i| *i == item_name)
    {
        send_response(write_half, "ERR 404 item not found\n").await;
        return  true 
    }
    if let  Some(i) =  world.items.get_mut(&item_name)
    {
        i.location = my_player.room.clone();
        my_player.items.retain(|item| item != &item_name);

    }
    tracing::info!(player = %username, item = %item_name, "Item dropped in room");
    send_response(write_half, &format!("OK dropped=item.{}\n", item_name)).await;
    true
}
/* 
.contains(&item_name) — returns true/false if the item is in the vec. Good for checking before you act.
.position(|item| item == &item_name) — returns Some(index) with the position, or None. You can then use .remove(index) to delete just that one element.
.iter().find(|item| ...) — returns a reference to the first match.
*/