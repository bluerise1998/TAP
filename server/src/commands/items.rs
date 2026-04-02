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
    send_response(write_half, &format!("OK taken=item.{}\n", item_name)).await;
    true
}