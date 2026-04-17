use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;
use tap_client_core::Session;

struct TapGui {
    server_address: String,
    username: String,
    connected: bool,
    message_log: Vec<String>,
    command_input: String,
    cmd_sender: Option<Sender<String>>,
    msg_receiver: Option<Receiver<String>>,
}

impl TapGui {
    fn poll_server_messages(&mut self) {
        if let Some(receiver) = &self.msg_receiver {
            while let Ok(msg) = receiver.try_recv() {
                if msg.starts_with("Connection failed:")
                    || msg.starts_with("Disconnected:")
                    || msg.starts_with("Send failed:")
                {
                    self.connected = false;
                    self.cmd_sender = None;
                }
                self.message_log.push(msg);
            }
        }
    }

    fn start_connection(&mut self) {
        let server = self.server_address.trim().to_string();
        let username = self.username.trim().to_string();

        if server.is_empty() || username.is_empty() {
            self.message_log
                .push("Connection failed: server and username are required".to_string());
            return;
        }

        let (cmd_sender, cmd_receiver) = std::sync::mpsc::channel();
        let (msg_sender, msg_receiver) = std::sync::mpsc::channel();
        self.cmd_sender = Some(cmd_sender);
        self.msg_receiver = Some(msg_receiver);
        self.connected = true;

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
    }
}

impl eframe::App for TapGui {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_server_messages();
        if !self.connected {
            ui.label("Server address:");
            ui.text_edit_singleline(&mut self.server_address);
            ui.label("Username:");
            ui.text_edit_singleline(&mut self.username);
            if ui.button("Connect").clicked() {
                self.start_connection();
            }

            if let Some(last_message) = self.message_log.last() {
                ui.separator();
                ui.label(last_message);
            }
        } else {
            eframe::egui::ScrollArea::vertical()
                .max_height(ui.available_height() - 40.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for msg in &self.message_log {
                        ui.label(msg);
                    }
                });

            ui.horizontal(|ui| {
                let response = ui.text_edit_singleline(&mut self.command_input);
                if ui.button("Send").clicked()
                    || (response.lost_focus()
                        && ui.input(|i| i.key_pressed(eframe::egui::Key::Enter)))
                {
                    let command = self.command_input.trim().to_string();
                    if !command.is_empty() {
                        if let Some(sender) = &self.cmd_sender {
                            let _ = sender.send(command.clone());
                        }
                        self.message_log.push(format!("> {command}"));
                        self.command_input.clear();
                    }
                }
            });
        }
    }
}

fn main() {
    let _ = eframe::run_native(
        "TAP Client",
        eframe::NativeOptions::default(),
        Box::new(|_cc| {
            Ok(Box::new(TapGui {
                server_address: "127.0.0.1:4242".to_string(),
                username: String::new(),
                connected: false,
                message_log: Vec::new(),
                command_input: String::new(),
                cmd_sender: None,
                msg_receiver: None,
            }))
        }),
    );
}
