use crate::connection::send_response;
use crate::player::SharedPlayers;
use tokio::net::tcp::WriteHalf;

pub async fn handle_who(
    shared_player: &SharedPlayers,
    username: &str,
    write_half: &mut WriteHalf<'_>,
) -> bool {
    let players = shared_player.read().await;
    let nb_of_player = players.len();
    let p_room = match players.get(username) {
        Some(p) => &p.room,
        None => return true,
    };
    let p_in_room: Vec<String> = players
        .iter()
        .filter(|(_username, p)| p.room == *p_room)
        .map(|(_username, p)| p.username.clone())
        .collect();
    let json = serde_json::json!({
    "room": p_in_room,
    "server": nb_of_player
    });
    let text = format!("OK {}\n", json);
    send_response(write_half, &text).await;
    true
}
