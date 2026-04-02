use tokio::net::tcp::WriteHalf;

use crate::connection::send_response;
use crate::player::SharedPlayers;

pub async fn handle_inventory(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let player = shared_player.read().await;
    let items = match player.get(username) {
        Some(player) => &player.items,
        None => return true,
    };

    let json_items = serde_json::json!(items);
    let text = format!("OK {json_items}\n");
    send_response(write_half, &text).await
}
