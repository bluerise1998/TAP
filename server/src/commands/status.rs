use tokio::net::tcp::WriteHalf;

use crate::connection::send_response;
use crate::player::SharedPlayers;

pub async fn handle_status(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let player = shared_player.read().await;
    let hp_player = match player.get(username) {
        Some(player) => &player.hp,
        None => return true,
    };

    let json_hp = serde_json::json!({
        "max_hp": 100,
        "hp": hp_player,
        "status": "normal"
    });

    let text = format!("OK {json_hp}\n");
    send_response(write_half, &text).await
}
