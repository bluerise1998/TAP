mod connection;
mod parsing;
mod ui;

use std::sync::mpsc::{Receiver, Sender};

/// Minimal room projection built from `LOOK` JSON responses.
#[derive(Clone, Default)]
pub(super) struct RoomSnapshot {
    id: String,
    name: String,
    description: String,
    exits: Vec<(String, String)>,
    players: Vec<String>,
    items: Vec<String>,
    npcs: Vec<String>,
}

/// GUI state.
///
/// This state is intentionally plain data:
/// - connection/session channels
/// - latest world snapshot from server
/// - text inputs used by buttons/forms
pub(super) struct TapGui {
    // Connection fields
    server_address: String,
    username: String,
    connected: bool,
    cmd_sender: Option<Sender<String>>,
    msg_receiver: Option<Receiver<String>>,

    // Display state
    system_log: Vec<String>,
    global_chat_log: Vec<String>,
    room_chat_log: Vec<String>,
    group_chat_log: Vec<String>,
    room: RoomSnapshot,
    inventory_items: Vec<String>,
    room_player_count: Option<usize>,
    server_player_count: Option<usize>,

    // UI selections
    selected_room_item: Option<usize>,
    selected_inventory_item: Option<usize>,

    // Free-text command inputs
    command_input: String,
    take_input: String,
    drop_input: String,
    talk_input: String,
    attack_input: String,
    quest_input: String,
    chat_global_input: String,
    chat_room_input: String,
    chat_group_input: String,
    group_invite_input: String,
    group_join_input: String,
}

impl TapGui {
    /// Creates a disconnected app state with local defaults.
    fn new() -> Self {
        Self {
            server_address: "127.0.0.1:4242".to_string(),
            username: String::new(),
            connected: false,
            system_log: Vec::new(),
            global_chat_log: Vec::new(),
            room_chat_log: Vec::new(),
            group_chat_log: Vec::new(),
            command_input: String::new(),
            cmd_sender: None,
            msg_receiver: None,
            room: RoomSnapshot::default(),
            inventory_items: Vec::new(),
            room_player_count: None,
            server_player_count: None,
            selected_room_item: None,
            selected_inventory_item: None,
            take_input: String::new(),
            drop_input: String::new(),
            talk_input: String::new(),
            attack_input: String::new(),
            quest_input: String::new(),
            chat_global_input: String::new(),
            chat_room_input: String::new(),
            chat_group_input: String::new(),
            group_invite_input: String::new(),
            group_join_input: String::new(),
        }
    }
}

pub fn run() {
    let _ = eframe::run_native(
        "TAP Client",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(TapGui::new()))),
    );
}
