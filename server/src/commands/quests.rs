use tokio::net::tcp::WriteHalf;
use crate::connection::send_response;
use crate::player::SharedPlayers;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::world::World;

pub async fn handle_quests(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let players = shared_player.read().await;
    let player = match players.get(username) {
        Some(player) => player,
        None => return true,
    };

    if player.quest.is_empty() {
        send_response(write_half, "ERR 406 NO_QUESTS\n").await;
        return true;
    }

    let quests_json: Vec<_> = player.quest.iter()
    .map(|(q_name, q_state)| 
    {
        serde_json::json!({
            "quest_id": q_name,
            "status": q_state,
        })
    }).collect();

    let text = format!("OK {}\n", serde_json::json!(quests_json));
    send_response(write_half, &text).await;
    true
}

pub async fn handle_quest(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    npc_name: String
) -> bool 
{
    let mut players = shared_player.write().await;
    let world = the_world.read().await;
    let player = match players.get_mut(username)
    {
        Some(p) => p,
        None => return true
    };
    let npc = match world.npcs.get(&npc_name)
    {
        Some(npc) => npc,
        None => 
        {
            send_response(write_half, "ERR 404 npc not found\n").await;
            return true;
        }
    };

    if npc.location != player.room {
        send_response(write_half, "ERR 404 npc not in room\n").await;
        return true;
    }
    
    if npc.role != "quest_giver" {
        send_response(write_half, "ERR 400 not a quest giver\n").await;
        return true;
    }

    let found_quest = world.quests.iter().
    find(|(_, q)| q.giver == npc_name);
    
    let (quest_id, quest) = match found_quest {
        Some((id, q)) => (id, q),
        None => {
            send_response(write_half, "ERR 404 no quest available\n").await;
            return true;
        }
    };

    let quest_status = 
    player.quest.get(quest_id).map(|s| s.as_str());

    match quest_status {
        None => {
            player.quest.insert(quest_id.clone(), "active".to_string());
            tracing::info!(player = %username,
                 quest = %quest_id, npc = %npc_name, "Player accepted quest");
            send_response(write_half,
                 &format!("OK accepted={}\n", quest_id)).await;
        }
        Some("active") => {
            if let Some(index) = player.items.iter()
            .position(|i| i == &quest.objective) 
            {
                player.items.remove(index);
                player.quest.insert(quest_id.clone(), "completed".to_string());
                tracing::info!(player = %username, quest = %quest_id,
                     "Player completed quest");
                send_response(write_half, &format!("OK completed={}\n",
                 quest_id)).await;
            } else {
                send_response(write_half, "ERR 400 objective not met\n").await;
            }
        }
        Some("completed") => {
            send_response(write_half, "ERR 406 quest already completed\n").await;
        }
        _ => {
            send_response(write_half, "ERR 400 unknown quest state\n").await;
        }
    }

    true
}