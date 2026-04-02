use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[allow(dead_code)]
pub struct Player {
    pub username: String,
    pub room: String,
    pub items: Vec<String>,
    pub hp: u32,
}

impl Player {
    pub fn new(username: String) -> Self {
        Self {
            username,
            room: "square".to_string(),
            items: Vec::new(),
            hp: 100,
        }
    }
}

pub type SharedPlayers = Arc<RwLock<HashMap<String, Player>>>;

pub async fn remove_player(shared_player: SharedPlayers, username: &str) {
    let mut player = shared_player.write().await;
    player.remove(username);
}
