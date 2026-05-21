use std::time::Duration;

// Network/session API comes from shared client-core crate.
use tap_client_core::Session;

use super::parsing::{
    parse_chat_event, parse_inventory, parse_look_snapshot, parse_who_snapshot, ChatChannel,
};
use super::TapGui;

impl TapGui {
    /// Pulls all currently available server messages from the channel and updates view state.
    pub(super) fn poll_server_messages(&mut self) {
        let mut should_disconnect = false;
        let mut should_refresh_who = false;
        if let Some(receiver) = &self.msg_receiver {
            while let Ok(msg) = receiver.try_recv() {
                let line = msg.trim().to_string();
                if line.is_empty() {
                    continue;
                }
                if line.starts_with("Connection failed:")
                    || line.starts_with("Disconnected:")
                    || line.starts_with("Send failed:")
                {
                    should_disconnect = true;
                }
                if line.starts_with("EVT ROOM PRESENCE ") {
                    should_refresh_who = true;
                }

                if let Some(snapshot) = parse_look_snapshot(&line) {
                    self.room = snapshot;
                    if let Some(index) = self.selected_room_item {
                        if index >= self.room.items.len() {
                            self.selected_room_item = None;
                        }
                    }
                }
                if let Some(inventory) = parse_inventory(&line) {
                    self.inventory_items = inventory;
                    if let Some(index) = self.selected_inventory_item {
                        if index >= self.inventory_items.len() {
                            self.selected_inventory_item = None;
                        }
                    }
                }
                if let Some(chat_event) = parse_chat_event(&line) {
                    match chat_event.channel {
                        ChatChannel::Global => self.global_chat_log.push(chat_event.message),
                        ChatChannel::Room => self.room_chat_log.push(chat_event.message),
                        ChatChannel::Group => self.group_chat_log.push(chat_event.message),
                    }
                    continue;
                }
                if let Some(who) = parse_who_snapshot(&line) {
                    self.room_player_count = Some(who.room_count);
                    self.server_player_count = Some(who.server_count);
                }
                self.system_log.push(line);
            }
        }
        if should_disconnect {
            self.connected = false;
            self.cmd_sender = None;
            self.msg_receiver = None;
        }
        if should_refresh_who && self.connected {
            self.enqueue_command("WHO", false);
        }
    }

    /// User-facing command submission. Adds post-actions for commands that mutate room/inventory.
    pub(super) fn submit_command(&mut self, command: String) {
        let command = command.trim().to_string();
        if command.is_empty() {
            return;
        }

        let upper = command.to_ascii_uppercase();
        self.enqueue_command(&command, true);
        if upper.starts_with("TAKE ") || upper.starts_with("DROP ") {
            self.enqueue_command("LOOK", false);
            self.enqueue_command("INVENTORY", false);
        }
    }

    /// Creates a session thread and keeps the egui thread responsive.
    ///
    /// The background thread:
    /// - uses `tap_client_core::Session` for protocol I/O
    /// - reads outgoing commands from `cmd_receiver`
    /// - pushes incoming lines to `msg_sender`
    pub(super) fn start_connection(&mut self) {
        let server = self.server_address.trim().to_string();
        let username = self.username.trim().to_string();

        if server.is_empty() || username.is_empty() {
            self.system_log
                .push("Connection failed: server and username are required".to_string());
            return;
        }

        let (cmd_sender, cmd_receiver) = std::sync::mpsc::channel();
        let (msg_sender, msg_receiver) = std::sync::mpsc::channel();
        self.cmd_sender = Some(cmd_sender);
        self.msg_receiver = Some(msg_receiver);
        self.connected = true;
        self.room = super::RoomSnapshot::default();
        self.inventory_items.clear();
        self.room_player_count = None;
        self.server_player_count = None;
        self.selected_room_item = None;
        self.selected_inventory_item = None;
        self.global_chat_log.clear();
        self.room_chat_log.clear();
        self.group_chat_log.clear();

        std::thread::spawn(move || {
            let (mut session, connect_info) = match Session::connect(&server, &username) {
                Ok(v) => v,
                Err(e) => {
                    let _ = msg_sender.send(format!("Connection failed: {e}"));
                    return;
                }
            };

            let _ = msg_sender.send(connect_info.greeting.line().to_string());
            let _ = msg_sender.send(connect_info.response.line().to_string());

            loop {
                let mut did_work = false;

                while let Ok(cmd) = cmd_receiver.try_recv() {
                    if let Err(e) = session.send_command(&cmd) {
                        let _ = msg_sender.send(format!("Send failed: {e}"));
                        return;
                    }
                    did_work = true;
                }

                match session.read_message_nonblocking() {
                    Ok(Some(message)) => {
                        if msg_sender.send(message.line().to_string()).is_err() {
                            return;
                        }
                        did_work = true;
                    }
                    Ok(None) => {}
                    Err(e) => {
                        let _ = msg_sender.send(format!("Disconnected: {e}"));
                        return;
                    }
                }

                if !did_work {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        });

        self.enqueue_command("LOOK", false);
        self.enqueue_command("INVENTORY", false);
        self.enqueue_command("WHO", false);
    }

    /// Sends one command to network thread. If `echo` is true, it is shown in GUI log.
    fn enqueue_command(&mut self, command: &str, echo: bool) {
        if let Some(sender) = &self.cmd_sender {
            let command = command.trim();
            if command.is_empty() {
                return;
            }
            if sender.send(command.to_string()).is_ok() && echo {
                self.system_log.push(format!("> {command}"));
            }
        }
    }
}
