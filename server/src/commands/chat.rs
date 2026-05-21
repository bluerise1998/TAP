use crate::connection::send_response;
use crate::event::{EventSender, GameEvent};
use crate::{event::broadcast, player::SharedPlayers};
use tap_common::ChatScope;
use tokio::net::tcp::WriteHalf;

pub async fn handle_chat(
    username: &str,
    shared_player: &SharedPlayers,
    write_half: &mut WriteHalf<'_>,
    sender: EventSender,
    chatscope: ChatScope,
    message: String,
) -> bool {
    let players = shared_player.read().await;
    let player = match players.get(username) {
        Some(p) => p,
        None => return true,
    };
    match chatscope {
        ChatScope::Global => {
            tracing::info!(player = %username, scope = "GLOBAL", "Broadcasting global chat");
            let event = GameEvent::ChatGlobal {
                username: username.to_string(),
                message,
            };
            drop(players);
            broadcast(&sender, event);
            send_response(write_half, "OK\n").await;
        }
        ChatScope::Room => {
            tracing::info!(player = %username, room = %player.room, scope = "ROOM", "Broadcasting room chat");
            let event = GameEvent::ChatRoom {
                username: username.to_string(),
                room_id: player.room.clone(),
                message,
            };
            drop(players);
            broadcast(&sender, event);
            send_response(write_half, "OK\n").await;
        }
        ChatScope::Group => {
            let group_id = match &player.group_id {
                Some(id) => id.clone(),
                None => {
                    drop(players);
                    send_response(write_half, "ERR 401 NOT_IN_GROUP\n").await;
                    return true;
                }
            };
            tracing::info!(player = %username, group_id = %group_id, scope = "GROUP", "Broadcasting group chat");
            let event = GameEvent::ChatGroup {
                group_id,
                username: username.to_string(),
                message,
            };
            drop(players);
            broadcast(&sender, event);
            send_response(write_half, "OK\n").await;
        }
    }
    true
}
