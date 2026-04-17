use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    style::Print,
};
use std::io::Result;
use std::time::Duration;

const STATIC_COMMANDS: &[&str] = &[
    "LOOK",
    "STATUS",
    "INVENTORY",
    "WHO",
    "QUESTS",
    "MOVE ",
    "TAKE ",
    "DROP ",
    "TALK ",
    "ATTACK ",
    "QUEST ",
    "CHAT GLOBAL ",
    "CHAT ROOM ",
    "CHAT GROUP ",
    "GROUP CREATE",
    "GROUP INVITE ",
    "GROUP JOIN ",
    "GROUP LEAVE",
    "QUIT",
    "HELP",
];

pub struct History {
    commands: Vec<String>,
    cursor: Option<usize>,
    draft: Option<String>,
}

impl History {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            cursor: None,
            draft: None,
        }
    }

    pub fn push_command(&mut self, command: String) {
        if command.is_empty() {
            return;
        }
        self.commands.push(command);
        self.reset_navigation();
    }

    pub fn reset_navigation(&mut self) {
        self.cursor = None;
        self.draft = None;
    }

    pub fn older(&mut self, current_buffer: &str) -> Option<String> {
        if self.commands.is_empty() {
            return None;
        }

        match self.cursor {
            None => {
                self.draft = Some(current_buffer.to_string());
                self.cursor = Some(self.commands.len() - 1);
            }
            Some(index) if index > 0 => {
                self.cursor = Some(index - 1);
            }
            Some(_) => {}
        }

        self.cursor.map(|index| self.commands[index].clone())
    }

    pub fn newer(&mut self) -> Option<String> {
        let index = self.cursor?;
        if index + 1 < self.commands.len() {
            self.cursor = Some(index + 1);
            return Some(self.commands[index + 1].clone());
        }

        self.cursor = None;
        Some(self.draft.take().unwrap_or_default())
    }
}

pub struct InputBuffer {
    buffer: String,
    history: History,
}

impl InputBuffer {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            history: History::new(),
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
            KeyCode::Char(c)
                if modifiers.contains(KeyModifiers::CONTROL) && matches!(c, 'w' | 'W') =>
            {
                let old = self.buffer.clone();
                self.delete_previous_word();
                self.history.reset_navigation();
                redraw_buffer(&mut stdout, &old, &self.buffer)?;
                Ok(KeyAction::Continue)
            }
            KeyCode::Tab => {
                if let Some(completion) = completion_for(&self.buffer) {
                    let old = std::mem::take(&mut self.buffer);
                    self.buffer = completion.to_string();
                    self.history.reset_navigation();
                    redraw_buffer(&mut stdout, &old, &self.buffer)?;
                }
                Ok(KeyAction::Continue)
            }
            KeyCode::Up => {
                let old = self.buffer.clone();
                if let Some(previous) = self.history.older(&self.buffer) {
                    self.buffer = previous;
                    redraw_buffer(&mut stdout, &old, &self.buffer)?;
                }
                Ok(KeyAction::Continue)
            }
            KeyCode::Down => {
                let old = self.buffer.clone();
                if let Some(next) = self.history.newer() {
                    self.buffer = next;
                    redraw_buffer(&mut stdout, &old, &self.buffer)?;
                }
                Ok(KeyAction::Continue)
            }
            KeyCode::Char(c) => {
                self.buffer.push(c);
                self.history.reset_navigation();
                execute!(stdout, Print(c))?;
                Ok(KeyAction::Continue)
            }
            KeyCode::Backspace => {
                if !self.buffer.is_empty() {
                    self.buffer.pop();
                    self.history.reset_navigation();
                    execute!(stdout, cursor::MoveLeft(1), Print(" "), cursor::MoveLeft(1))?;
                }
                Ok(KeyAction::Continue)
            }
            KeyCode::Enter => {
                execute!(stdout, Print("\r\n"))?;
                let command = self.buffer.trim().to_string();
                if !command.is_empty() {
                    self.history.push_command(command.clone());
                }
                self.buffer.clear();
                self.history.reset_navigation();

                if command.is_empty() {
                    Ok(KeyAction::Continue)
                } else {
                    Ok(KeyAction::Command(command))
                }
            }
            _ => Ok(KeyAction::Continue),
        }
    }

    fn delete_previous_word(&mut self) {
        let trimmed_end = self.buffer.trim_end_matches(char::is_whitespace).len();
        let mut start = trimmed_end;
        while start > 0 {
            let mut prev = start - 1;
            while !self.buffer.is_char_boundary(prev) {
                prev -= 1;
            }
            let ch = self.buffer[prev..start].chars().next().unwrap_or_default();
            if ch.is_whitespace() {
                break;
            }
            start = prev;
        }
        self.buffer.truncate(start);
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

fn completion_for(buffer: &str) -> Option<&'static str> {
    if buffer.is_empty() {
        return None;
    }
    let prefix = buffer.to_ascii_uppercase();
    STATIC_COMMANDS
        .iter()
        .copied()
        .find(|cmd| cmd.starts_with(&prefix))
}

fn redraw_buffer(stdout: &mut std::io::Stdout, old: &str, new: &str) -> Result<()> {
    for _ in 0..old.chars().count() {
        execute!(stdout, cursor::MoveLeft(1), Print(" "), cursor::MoveLeft(1))?;
    }
    execute!(stdout, Print(new))?;
    Ok(())
}
