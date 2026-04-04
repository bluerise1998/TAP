use tokio::net::tcp::WriteHalf;
use crate::connection::send_response;
use crate::player::SharedPlayers;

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