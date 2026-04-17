use crate::ui::{InputBuffer, KeyAction, Terminal, print_help, print_server_message};
use crossterm::{
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use std::time::Duration;
use tap_client_core::Session;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Client {
    session: Session,
    input: InputBuffer,
}

impl Client {
    pub fn connect(addr: &str, username: &str) -> Result<Self> {
        println!("Connecting to {}...", addr);
        let (session, connect_info) = Session::connect(addr, username)?;
        println!("{}", connect_info.greeting.line());
        println!("{}", connect_info.response.line());

        println!("\n=== Connected as {} ===", username);
        println!("Type commands (or 'help' for list, 'QUIT' to exit)\n");

        Ok(Self {
            session,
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
            match self.session.read_message_nonblocking() {
                Ok(Some(message)) => {
                    print_server_message(&message)?;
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
        if command.eq_ignore_ascii_case("help") {
            print_help()?;
            return Ok(true);
        }

        // Send command to server
        if let Err(e) = self.session.send_command(command) {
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
        if command.eq_ignore_ascii_case("quit") {
            std::thread::sleep(Duration::from_millis(100));
            return Ok(false);
        }

        Ok(true)
    }
}
