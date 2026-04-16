use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
#[allow(dead_code)]
pub struct Player {
    pub username: String,
    pub room: String,
    pub items: Vec<String>,
    pub hp: u32,
    pub attack: u32,
    pub last_command_time: Instant,
    pub command_count: u32,
    pub quest: HashMap<String, String>,
    pub group_id: Option<String>,
}

impl Player {
    pub fn new(username: String) -> Self {
        Self {
            username,
            room: "square".to_string(),
            items: Vec::new(),
            hp: 100,
            attack: 10,
            last_command_time: Instant::now(),
            command_count: 0,
            quest: HashMap::new(),
            group_id: None,
        }
    }
}

pub type SharedPlayers = Arc<RwLock<HashMap<String, Player>>>;

pub async fn remove_player(shared_player: SharedPlayers, username: &str) {
    let mut player = shared_player.write().await;
    player.remove(username);
}
