use crate::network::Connection;
use crate::ui::{InputBuffer, KeyAction, Terminal, print_help, print_server_message};
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use std::time::Duration;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Client {
    connection: Connection,
    input: InputBuffer,
}

impl Client {
    pub fn connect(addr: &str, username: &str) -> Result<Self> {
        println!("Connecting to {}...", addr);

        let mut connection = Connection::new(addr)?;

        // Read initial greeting
        let greeting = connection.read_line()?;
        println!("{}", greeting.trim());

        // Send CONNECT command
        connection.send_command(&format!("CONNECT {}", username))?;

        // Read connection response
        let response = connection.read_line()?;
        println!("{}", response.trim());

        if !response.starts_with("OK") {
            return Err("Connection failed".into());
        }

        println!("\n=== Connected as {} ===", username);
        println!("Type commands (or 'help' for list, 'QUIT' to exit)\n");

        Ok(Self {
            connection,
            input: InputBuffer::new(),
        })
    }

    pub fn run(&mut self) -> Result<()> {
        Terminal::enable_raw_mode()?;
        let result = self.event_loop();
        Terminal::disable_raw_mode()?;
        println!("\nDisconnected.");
        result
    }

    fn event_loop(&mut self) -> Result<()> {
        let mut stdout = std::io::stdout();

        loop {
            // Check for server messages
            match self.connection.read_line_nonblocking() {
                Ok(Some(line)) => {
                    print_server_message(&line)?;
                }
                Ok(None) => {
                    // No data available
                }
                Err(e) => {
                    if e.kind() == std::io::ErrorKind::UnexpectedEof {
                        execute!(
                            stdout,
                            Print("\r\n"),
                            SetForegroundColor(Color::Red),
                            Print("Server disconnected"),
                            Print("\r\n"),
                            ResetColor
                        )?;
                    }
                    break;
                }
            }

            // Check for user input
            if let Some(action) = self.input.poll_input(Duration::from_millis(100))? {
                match action {
                    KeyAction::Quit => break,
                    KeyAction::Command(command) => {
                        if !self.handle_command(&command)? {
                            break;
                        }
                    }
                    KeyAction::Continue => {}
                }
            }
        }

        Ok(())
    }

    fn handle_command(&mut self, command: &str) -> Result<bool> {
        let mut stdout = std::io::stdout();

        // Handle client-side commands
        if command.to_uppercase().as_str() == "HELP" {
            print_help()?;
            return Ok(true);
        }

        // Send command to server
        if let Err(e) = self.connection.send_command(command) {
            execute!(
                stdout,
                SetForegroundColor(Color::Red),
                Print(format!("Error sending command: {}", e)),
                Print("\r\n"),
                ResetColor
            )?;
            return Ok(false);
        }

        // Check if QUIT command
        if command.to_uppercase() == "QUIT" {
            std::thread::sleep(Duration::from_millis(100));
            return Ok(false);
        }

        Ok(true)
    }
}
