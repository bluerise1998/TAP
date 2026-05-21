use super::parsing::strip_prefix;
use super::TapGui;

impl TapGui {
    /// Left panel: quick action buttons and small command forms.
    fn draw_action_buttons(&mut self, ui: &mut eframe::egui::Ui) {
        ui.heading("Actions");
        ui.horizontal_wrapped(|ui| {
            if ui.button("LOOK").clicked() {
                self.submit_command("LOOK".to_string());
            }
            if ui.button("STATUS").clicked() {
                self.submit_command("STATUS".to_string());
            }
            if ui.button("INVENTORY").clicked() {
                self.submit_command("INVENTORY".to_string());
            }
            if ui.button("WHO").clicked() {
                self.submit_command("WHO".to_string());
            }
            if ui.button("QUESTS").clicked() {
                self.submit_command("QUESTS".to_string());
            }
            if ui.button("QUIT").clicked() {
                self.submit_command("QUIT".to_string());
            }
        });

        ui.separator();
        ui.label("MOVE");
        ui.horizontal(|ui| {
            for direction in ["north", "south", "east", "west"] {
                if ui.button(direction).clicked() {
                    self.submit_command(format!("MOVE {direction}"));
                }
            }
        });

        ui.separator();
        ui.label("TALK / ATTACK / QUEST");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.talk_input);
            if ui.button("TALK").clicked() && !self.talk_input.trim().is_empty() {
                self.submit_command(format!("TALK {}", self.talk_input.trim()));
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.attack_input);
            if ui.button("ATTACK").clicked() && !self.attack_input.trim().is_empty() {
                self.submit_command(format!("ATTACK {}", self.attack_input.trim()));
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.quest_input);
            if ui.button("QUEST").clicked() && !self.quest_input.trim().is_empty() {
                self.submit_command(format!("QUEST {}", self.quest_input.trim()));
            }
        });

        ui.separator();
        ui.label("GROUP");
        ui.horizontal(|ui| {
            if ui.button("GROUP CREATE").clicked() {
                self.submit_command("GROUP CREATE".to_string());
            }
            if ui.button("GROUP LEAVE").clicked() {
                self.submit_command("GROUP LEAVE".to_string());
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.group_invite_input);
            if ui.button("GROUP INVITE").clicked() && !self.group_invite_input.trim().is_empty() {
                self.submit_command(format!("GROUP INVITE {}", self.group_invite_input.trim()));
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.group_join_input);
            if ui.button("GROUP JOIN").clicked() && !self.group_join_input.trim().is_empty() {
                self.submit_command(format!("GROUP JOIN {}", self.group_join_input.trim()));
            }
        });

        ui.separator();
        ui.label("CHAT");
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.chat_global_input);
            if ui.button("GLOBAL").clicked() && !self.chat_global_input.trim().is_empty() {
                self.submit_command(format!("CHAT GLOBAL {}", self.chat_global_input.trim()));
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.chat_room_input);
            if ui.button("ROOM").clicked() && !self.chat_room_input.trim().is_empty() {
                self.submit_command(format!("CHAT ROOM {}", self.chat_room_input.trim()));
            }
        });
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.chat_group_input);
            if ui.button("GROUP").clicked() && !self.chat_group_input.trim().is_empty() {
                self.submit_command(format!("CHAT GROUP {}", self.chat_group_input.trim()));
            }
        });
    }

    /// Connection screen shown before authentication.
    fn draw_connection_screen(&mut self, ui: &mut eframe::egui::Ui) {
        ui.label("Server address:");
        ui.text_edit_singleline(&mut self.server_address);
        ui.label("Username:");
        ui.text_edit_singleline(&mut self.username);
        if ui.button("Connect").clicked() {
            self.start_connection();
        }

        if let Some(last_message) = self.system_log.last() {
            ui.separator();
            ui.label(last_message);
        }
    }

    /// Left side when connected: world view + item controls.
    fn draw_room_and_inventory(&mut self, ui: &mut eframe::egui::Ui) {
        self.draw_action_buttons(ui);

        ui.separator();
        ui.heading("Room");
        ui.label(format!(
            "{} ({})",
            self.room.name,
            strip_prefix(&self.room.id, "loc.")
        ));
        ui.label(&self.room.description);
        ui.horizontal(|ui| {
            let room_count = self
                .room_player_count
                .map_or_else(|| "-".to_string(), |count| count.to_string());
            let server_count = self
                .server_player_count
                .map_or_else(|| "-".to_string(), |count| count.to_string());
            ui.label(format!("Room players: {room_count}"));
            ui.separator();
            ui.label(format!("Server players: {server_count}"));
        });

        if !self.room.exits.is_empty() {
            ui.label("Exits:");
            for (direction, destination) in &self.room.exits {
                ui.label(format!(
                    "{direction} -> {}",
                    strip_prefix(destination, "loc.")
                ));
            }
        }

        ui.label(format!("Players: {}", self.room.players.join(", ")));
        let npcs = self
            .room
            .npcs
            .iter()
            .map(|npc| strip_prefix(npc, "npc.").to_string())
            .collect::<Vec<_>>()
            .join(", ");
        ui.label(format!("NPCs: {npcs}"));

        ui.separator();
        ui.heading("Room Items");
        eframe::egui::ScrollArea::vertical()
            .id_salt("room_items_scroll")
            .max_height(120.0)
            .show(ui, |ui| {
                for (idx, item) in self.room.items.iter().enumerate() {
                    let selected = self.selected_room_item == Some(idx);
                    let display = strip_prefix(item, "item.").to_string();
                    if ui.selectable_label(selected, display).clicked() {
                        self.selected_room_item = Some(idx);
                    }
                }
            });
        if ui.button("TAKE selected").clicked() {
            if let Some(index) = self.selected_room_item {
                if let Some(item) = self.room.items.get(index) {
                    self.submit_command(format!("TAKE {item}"));
                }
            }
        }
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.take_input);
            if ui.button("TAKE").clicked() && !self.take_input.trim().is_empty() {
                self.submit_command(format!("TAKE {}", self.take_input.trim()));
            }
        });

        ui.separator();
        ui.heading("Inventory");
        eframe::egui::ScrollArea::vertical()
            .id_salt("inventory_items_scroll")
            .max_height(120.0)
            .show(ui, |ui| {
                for (idx, item) in self.inventory_items.iter().enumerate() {
                    let selected = self.selected_inventory_item == Some(idx);
                    if ui.selectable_label(selected, item).clicked() {
                        self.selected_inventory_item = Some(idx);
                    }
                }
            });
        if ui.button("DROP selected").clicked() {
            if let Some(index) = self.selected_inventory_item {
                if let Some(item) = self.inventory_items.get(index) {
                    self.submit_command(format!("DROP {item}"));
                }
            }
        }
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.drop_input);
            if ui.button("DROP").clicked() && !self.drop_input.trim().is_empty() {
                self.submit_command(format!("DROP {}", self.drop_input.trim()));
            }
        });
    }

    /// Right side when connected: separated chat panes + server/system log + raw input.
    fn draw_log_and_input(&mut self, ui: &mut eframe::egui::Ui) {
        ui.heading("Chat");
        ui.columns(3, |cols| {
            cols[0].vertical(|ui| {
                ui.label("Global");
                eframe::egui::ScrollArea::vertical()
                    .id_salt("global_chat_scroll")
                    .max_height(120.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for msg in &self.global_chat_log {
                            ui.label(msg);
                        }
                    });
            });
            cols[1].vertical(|ui| {
                ui.label("Room");
                eframe::egui::ScrollArea::vertical()
                    .id_salt("room_chat_scroll")
                    .max_height(120.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for msg in &self.room_chat_log {
                            ui.label(msg);
                        }
                    });
            });
            cols[2].vertical(|ui| {
                ui.label("Group");
                eframe::egui::ScrollArea::vertical()
                    .id_salt("group_chat_scroll")
                    .max_height(120.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for msg in &self.group_chat_log {
                            ui.label(msg);
                        }
                    });
            });
        });

        ui.separator();
        ui.heading("System Log");
        eframe::egui::ScrollArea::vertical()
            .id_salt("server_log_scroll")
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for msg in &self.system_log {
                    ui.label(msg);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            let response = ui.text_edit_singleline(&mut self.command_input);
            if ui.button("Send").clicked()
                || (response.lost_focus() && ui.input(|i| i.key_pressed(eframe::egui::Key::Enter)))
            {
                let command = self.command_input.trim().to_string();
                if !command.is_empty() {
                    self.submit_command(command);
                    self.command_input.clear();
                }
            }
        });
    }

    /// Main connected layout.
    fn draw_connected_screen(&mut self, ui: &mut eframe::egui::Ui) {
        ui.columns(2, |cols| {
            cols[0].vertical(|ui| self.draw_room_and_inventory(ui));
            cols[1].vertical(|ui| self.draw_log_and_input(ui));
        });
    }
}

impl eframe::App for TapGui {
    /// Called every frame by eframe.
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_server_messages();
        if !self.connected {
            self.draw_connection_screen(ui);
            return;
        }
        self.draw_connected_screen(ui);
    }
}
