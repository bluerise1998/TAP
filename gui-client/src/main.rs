use std::io::{Write, BufRead, BufReader};

struct TapGui
{
    server_adress: String,
    username: String,
    connected: bool,
    message_log: Vec<String>,
    command_input: String,
    cmd_sender: Option<std::sync::mpsc::Sender<String>>,
    msg_receiver: Option<std::sync::mpsc::Receiver<String>>,
}

impl eframe::App for TapGui
{
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame)
    {
        // Check for new messages from server
        if let Some(receiver) = &self.msg_receiver {
            while let Ok(msg) = receiver.try_recv() {
                self.message_log.push(msg);
            }
        }

        if !self.connected 
        {
            // --- CONNECT SCREEN ---
            ui.label("Server address:");
            ui.text_edit_singleline(&mut self.server_adress);
            ui.label("Username:");
            ui.text_edit_singleline(&mut self.username);
            if ui.button("Connect").clicked() {
                let (cmd_sender, cmd_receiver) =
                    std::sync::mpsc::channel();
                let (msg_sender, msg_receiver) =
                    std::sync::mpsc::channel();
                self.cmd_sender = Some(cmd_sender);
                self.msg_receiver = Some(msg_receiver);
                let server = self.server_adress.clone();
                let username = self.username.clone();
                std::thread::spawn(move || 
                {
                    let mut stream = 
                    match std::net::TcpStream::connect(&server)
                    {
                        Ok(s) => s,
                        Err(e) => {
                            msg_sender.send(format!("Connection failed: {}", e)).ok();
                            return;
                        }
                    };
                    // Send CONNECT command
                    stream.write_all(
                        format!("CONNECT {}\n", username).as_bytes()).unwrap();
                    // Set read timeout so we don't block forever
                    stream.set_read_timeout(
                        Some(std::time::Duration::from_millis(50))).ok();
                    let mut reader = 
                    BufReader::new(stream.try_clone().unwrap());
                    let mut line_buf = String::new();
                    loop {
                        // Check if GUI sent commands -> send to server
                        while let Ok(cmd) = cmd_receiver.try_recv() 
                        {
                            stream.write_all(
                                format!("{}\n", cmd).as_bytes()).ok();
                        }
                        // Try to read a line from server (times out after 50ms)
                        line_buf.clear();
                        match reader.read_line(&mut line_buf) {
                            Ok(0) => break, // server closed connection
                            Ok(_) => {
                                let msg = line_buf.trim().to_string();
                                if !msg.is_empty() {
                                    if msg_sender.send(msg).is_err() {
                                        break;
                                    }
                                }
                            }
                            Err(ref e)
                                if e.kind() == std::io::ErrorKind::WouldBlock
                                || e.kind() == std::io::ErrorKind::TimedOut =>
                            {
                                // No data yet, just loop back and check commands
                            }
                            Err(_) => break,
                        }
                    }
                });
                self.connected = true;
            }
        } else {
            // --- GAME SCREEN ---
            // Message log (scrollable)
            eframe::egui::ScrollArea::vertical()
                .max_height(ui.available_height() - 40.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for msg in &self.message_log {
                        ui.label(msg);
                    }
                });

            // Command input at the bottom
            ui.horizontal(|ui| {
                let response = ui.text_edit_singleline(&mut self.command_input);
                if ui.button("Send").clicked()
                    || (response.lost_focus()
                        && ui.input(|i| i.key_pressed(eframe::egui::Key::Enter)))
                {
                    if let Some(sender) = &self.cmd_sender {
                        sender.send(self.command_input.clone()).ok();
                        self.message_log.push(
                            format!("> {}", self.command_input));
                        self.command_input.clear();
                    }
                }
            });
        }
    }
}

fn main()
{
    eframe::run_native(
        "TAP Client",
        eframe::NativeOptions::default(),
        Box::new(|_cc| {
            Ok(Box::new(TapGui {
                server_adress: "127.0.0.1:4242".to_string(),
                username: String::new(),
                connected: false,
                message_log: Vec::new(),
                command_input: String::new(),
                cmd_sender: None,
                msg_receiver: None,
            }))
        }),
    )
    .unwrap();
}
