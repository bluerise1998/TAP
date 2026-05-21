use crate::connection::send_response;
use crate::player::SharedPlayers;
use crate::world::World;
use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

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
        send_response(write_half, "OK []\n").await;
        return true;
    }

    let quests_json: Vec<_> = player
        .quest
        .iter()
        .map(|(q_name, q_state)| {
            serde_json::json!({
                "quest_id": q_name,
                "status": q_state,
            })
        })
        .collect();

    let text = format!("OK {}\n", serde_json::json!(quests_json));
    send_response(write_half, &text).await;
    true
}

pub async fn handle_quest(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
    the_world: &Arc<RwLock<World>>,
    npc_name: String,
) -> bool {
    let mut players = shared_player.write().await;
    let world = the_world.read().await;
    let player = match players.get_mut(username) {
        Some(p) => p,
        None => return true,
    };
    let npc = match world.npcs.get(&npc_name) {
        Some(npc) => npc,
        None => {
            send_response(write_half, "ERR 404 NPC_NOT_FOUND\n").await;
            return true;
        }
    };

    if npc.location != player.room {
        send_response(write_half, "ERR 404 NPC_NOT_FOUND\n").await;
        return true;
    }

    if npc.role != "quest_giver" {
        send_response(write_half, "ERR 406 NO_QUEST_AVAILABLE\n").await;
        return true;
    }

    let found_quest = world.quests.iter().find(|(_, q)| q.giver == npc_name);

    let (quest_id, quest) = match found_quest {
        Some((id, q)) => (id, q),
        None => {
            send_response(write_half, "ERR 406 NO_QUEST_AVAILABLE\n").await;
            return true;
        }
    };

    let quest_status = player.quest.get(quest_id).map(|s| s.as_str());

    match quest_status {
        None => {
            player.quest.insert(quest_id.clone(), "active".to_string());
            tracing::info!(player = %username,
                 quest = %quest_id, npc = %npc_name, "Player accepted quest");
            send_response(write_half, &format!("OK accepted={}\n", quest_id)).await;
        }
        Some("active") => {
            if let Some(index) = player.items.iter().position(|i| i == &quest.objective) {
                player.items.remove(index);
                player
                    .quest
                    .insert(quest_id.clone(), "completed".to_string());
                tracing::info!(player = %username, quest = %quest_id,
                     "Player completed quest");
                send_response(write_half, &format!("OK completed={}\n", quest_id)).await;
            } else {
                tracing::warn!(
                    player = %username,
                    quest = %quest_id,
                    objective = %quest.objective,
                    "Quest objective not met"
                );
                send_response(write_half, "ERR 400 OBJECTIVE_NOT_MET\n").await;
            }
        }
        Some("completed") => {
            send_response(write_half, "ERR 406 NO_QUEST_AVAILABLE\n").await;
        }
        _ => {
            send_response(write_half, "ERR 400 UNKNOWN_QUEST_STATE\n").await;
        }
    }

    true
}
