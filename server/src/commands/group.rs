use tap_common::GroupAction;
use tokio::net::tcp::WriteHalf;

use crate::connection::send_response;
use crate::event::{EventSender, GameEvent, broadcast};
use crate::player::SharedPlayers;

pub async fn handle_group(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
    sender: EventSender,
    action: GroupAction,
) -> bool {
    match action {
        GroupAction::Create => {
            let response = {
                let mut players = shared_player.write().await;
                let player = match players.get_mut(username) {
                    Some(p) => p,
                    None => return true,
                };
                if player.group_id.is_some() {
                    "ERR 402 ALREADY_IN_GROUP\n".to_string()
                } else {
                    player.group_id = Some(username.to_string());
                    tracing::info!(player = %username, group_id = %username, "Group created");
                    format!("OK group={username}\n")
                }
            };
            send_response(write_half, &response).await;
        }
        GroupAction::Invite(target) => {
            enum InviteResult {
                Ok,
                Err(&'static str),
            }
            let result = {
                let players = shared_player.read().await;
                let inviter = match players.get(username) {
                    Some(p) => p,
                    None => return true,
                };
                if inviter.group_id.is_none() {
                    InviteResult::Err("ERR 401 NOT_IN_GROUP\n")
                } else {
                    match players.get(&target) {
                        None => InviteResult::Err("ERR 404 PLAYER_NOT_FOUND\n"),
                        Some(p) if p.group_id.is_some() => {
                            InviteResult::Err("ERR 402 ALREADY_IN_GROUP\n")
                        }
                        Some(_) => InviteResult::Ok,
                    }
                }
            };
            match result {
                InviteResult::Err(msg) => {
                    send_response(write_half, msg).await;
                }
                InviteResult::Ok => {
                    tracing::info!(leader = %username, target = %target, "Group invitation sent");
                    broadcast(
                        &sender,
                        GameEvent::GroupInvite {
                            leader: username.to_string(),
                            target,
                        },
                    );
                    send_response(write_half, "OK\n").await;
                }
            }
        }
        GroupAction::Join(leader_name) => {
            enum JoinResult {
                Ok(String),
                Err(&'static str),
            }

            let result = {
                let mut players = shared_player.write().await;
                let current_player = match players.get(username) {
                    Some(p) => p,
                    None => return true,
                };

                if current_player.group_id.is_some() {
                    JoinResult::Err("ERR 402 ALREADY_IN_GROUP\n")
                } else {
                    match players.get(&leader_name) {
                        None => JoinResult::Err("ERR 404 PLAYER_NOT_FOUND\n"),
                        Some(leader) => match &leader.group_id {
                            None => JoinResult::Err("ERR 401 NOT_IN_GROUP\n"),
                            Some(group_id) => {
                                let group_id = group_id.clone();
                                let player = match players.get_mut(username) {
                                    Some(p) => p,
                                    None => return true,
                                };
                                player.group_id = Some(group_id.clone());
                                JoinResult::Ok(group_id)
                            }
                        },
                    }
                }
            };

            match result {
                JoinResult::Err(msg) => {
                    send_response(write_half, msg).await;
                }
                JoinResult::Ok(group_id) => {
                    tracing::info!(player = %username, group_id = %group_id, "Player joined group");
                    broadcast(
                        &sender,
                        GameEvent::GroupJoin {
                            group_id: group_id.clone(),
                            username: username.to_string(),
                        },
                    );
                    let text = format!("OK group={group_id}\n");
                    send_response(write_half, &text).await;
                }
            }
        }
        GroupAction::Leave => {
            enum LeaveResult {
                Ok(String),
                Err(&'static str),
            }

            let result = {
                let mut players = shared_player.write().await;
                let player = match players.get_mut(username) {
                    Some(p) => p,
                    None => return true,
                };
                match player.group_id.take() {
                    Some(group_id) => LeaveResult::Ok(group_id),
                    None => LeaveResult::Err("ERR 401 NOT_IN_GROUP\n"),
                }
            };

            match result {
                LeaveResult::Err(msg) => {
                    send_response(write_half, msg).await;
                }
                LeaveResult::Ok(group_id) => {
                    tracing::info!(player = %username, group_id = %group_id, "Player left group");
                    broadcast(
                        &sender,
                        GameEvent::GroupLeave {
                            group_id,
                            username: username.to_string(),
                        },
                    );
                    send_response(write_half, "OK\n").await;
                }
            }
        }
    }
    true
}
