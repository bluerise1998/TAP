use tokio::net::tcp::WriteHalf;
use crate::connection::send_response;
use crate::player::SharedPlayers;
use crate::world::World;
use tokio::sync::RwLock;
use std::sync::Arc;


pub async fn handle_talk(
    npc_name: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    shared_player: &SharedPlayers
) -> bool
{
    let world = the_world.read().await;
    let players = shared_player.read().await;
    let npc = match world.npcs.get(npc_name)
    {
       Some(npc) => npc,
       None =>
       {
        send_response(write_half, "ERR 404 npc not found\n").await;
        return true
       } 
    };
    let player = match players.get(username)
    {
        Some(p) => p,
        None => return true
    };
    if npc.location == player.room
    {
        let json = serde_json::json!({
        "npc": npc.name,
        "dialogue": npc.dialogue
        
    });
    let text =format!("OK {}\n", json);
    send_response(write_half, &text).await;
    }
    else 
    {
        send_response(write_half, "ERR 404 npc not in room\n").await;
    }
    true
}