use crossterm::terminal;
use std::io::Result;

pub struct Terminal;

impl Terminal {
    pub fn enable_raw_mode() -> Result<()> {
        terminal::enable_raw_mode()
    }

    pub fn disable_raw_mode() -> Result<()> {
        terminal::disable_raw_mode()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
