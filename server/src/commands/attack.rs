use crate::connection::send_response;
use crate::event::{EventSender, GameEvent, broadcast};
use crate::player::SharedPlayers;
use crate::world::World;
use std::sync::Arc;
use tokio::net::tcp::WriteHalf;
use tokio::sync::RwLock;

pub async fn handle_attack(
    shared_player: &SharedPlayers,
    the_world: &Arc<RwLock<World>>,
    username: &str,
    npc_name: String,
    write_half: &mut WriteHalf<'_>,
    sender: EventSender,
) -> bool {
    let mut players = shared_player.write().await;
    let mut world = the_world.write().await;
    let player = match players.get_mut(username) {
        Some(p) => p,
        None => return true,
    };
    let npc = match world.npcs.get_mut(&npc_name) {
        Some(npc) => npc,
        None => {
            send_response(write_half, "ERR 404 NPC_NOT_FOUND\n").await;
            return true;
        }
    };
    if player.room == npc.location && npc.hostile {
        tracing::info!(
            player = %username,
            npc = %npc_name,
            player_hp = player.hp,
            npc_hp = npc.hp,
            "Combat attack started"
        );
        if npc.hp <= player.attack {
            npc.hp = 0;
            tracing::info!(player = %username, npc = %npc_name, "NPC killed");
            send_response(write_half, &format!("OK {} is dead\n", npc.name)).await;
            broadcast(
                &sender,
                GameEvent::ChatRoom {
                    username: player.username.clone(),
                    room_id: player.room.clone(),
                    message: format!("{} killed {}", player.username, npc.name),
                },
            );
        } else {
            npc.hp -= player.attack;
            tracing::info!(
                player = %username,
                npc = %npc_name,
                damage = player.attack,
                npc_hp = npc.hp,
                "Player dealt damage"
            );
            broadcast(
                &sender,
                GameEvent::ChatRoom {
                    username: player.username.clone(),
                    room_id: player.room.clone(),
                    message: format!(
                        "{} dealt {} damage to {}",
                        player.username, player.attack, npc.name
                    ),
                },
            );

            if player.hp <= npc.attack {
                send_response(
                    write_half,
                    &format!("OK {} deals {} damage, you died\n", npc.name, npc.attack),
                )
                .await;
                player.hp = 50;
                player.room = "square".to_string();
                tracing::warn!(
                    player = %username,
                    npc = %npc_name,
                    respawn_room = %player.room,
                    hp_after_respawn = player.hp,
                    "Player died and respawned"
                );
                broadcast(
                    &sender,
                    GameEvent::ChatRoom {
                        username: player.username.clone(),
                        room_id: player.room.clone(),
                        message: format!("{} was killed by {}", player.username, npc.name),
                    },
                );
            } else {
                player.hp -= npc.attack;
                tracing::info!(
                    player = %username,
                    npc = %npc_name,
                    damage = npc.attack,
                    player_hp = player.hp,
                    "NPC counter-attacked"
                );
                send_response(
                    write_half,
                    &format!("OK {} deals {} damage to you\n", npc.name, npc.attack),
                )
                .await;
            }
        }
    } else if !npc.hostile {
        send_response(write_half, "ERR 405 NPC_NOT_HOSTILE\n").await;
    } else {
        send_response(write_half, "ERR 404 NPC_NOT_FOUND\n").await;
    }
    true
}
