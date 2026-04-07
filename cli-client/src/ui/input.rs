use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    style::Print,
};
use std::io::Result;
use std::time::Duration;

pub struct InputBuffer {
    buffer: String,
}

impl InputBuffer {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
        }
    }

    pub fn handle_key_event(
        &mut self,
        code: KeyCode,
        modifiers: KeyModifiers,
    ) -> Result<KeyAction> {
        let mut stdout = std::io::stdout();

        match code {
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                execute!(stdout, Print("\r\n"))?;
                Ok(KeyAction::Quit)
            }
            KeyCode::Char(c) => {
                self.buffer.push(c);
                execute!(stdout, Print(c))?;
                Ok(KeyAction::Continue)
            }
            KeyCode::Backspace => {
                if !self.buffer.is_empty() {
                    self.buffer.pop();
                    execute!(stdout, cursor::MoveLeft(1), Print(" "), cursor::MoveLeft(1))?;
                }
                Ok(KeyAction::Continue)
            }
            KeyCode::Enter => {
                execute!(stdout, Print("\r\n"))?;
                let command = self.buffer.trim().to_string();
                self.buffer.clear();

                if command.is_empty() {
                    Ok(KeyAction::Continue)
                } else {
                    Ok(KeyAction::Command(command))
                }
            }
            _ => Ok(KeyAction::Continue),
        }
    }

    pub fn poll_input(&mut self, timeout: Duration) -> Result<Option<KeyAction>> {
        if event::poll(timeout)?
            && let Event::Key(KeyEvent {
                code, modifiers, ..
            }) = event::read()?
        {
            return Ok(Some(self.handle_key_event(code, modifiers)?));
        }
        Ok(None)
    }
}

pub enum KeyAction {
    Continue,
    Command(String),
    Quit,
}
