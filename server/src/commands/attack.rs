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
            send_response(write_half, "ERR 404 npc not found\n").await;
            return true;
        }
    };
    if player.room == npc.location && npc.hostile {
        if npc.hp <= player.attack {
            npc.hp = 0;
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
            npc.hp = npc.hp - player.attack;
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
                broadcast(
                    &sender,
                    GameEvent::ChatRoom {
                        username: player.username.clone(),
                        room_id: player.room.clone(),
                        message: format!("{} was killed by {}", player.username, npc.name),
                    },
                );
            } else {
                player.hp = player.hp - npc.attack;
                send_response(
                    write_half,
                    &format!("OK {} deals {} damage to you\n", npc.name, npc.attack),
                )
                .await;
            }
        }
    } else if !npc.hostile {
        send_response(
            write_half,
            &format!("ERR 400 {} is not hostile\n", npc.name),
        )
        .await;
    } else {
        send_response(write_half, "ERR 404 npc not in room\n").await;
    }
    true
}
