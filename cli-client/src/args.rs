use clap::Parser;
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;
use std::io::{Error, ErrorKind};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// Server address (IP or hostname)
    pub address: String,

    /// Server port (default: 4242)
    #[arg(short, long)]
    pub port: Option<u16>,

    /// Username to connect with
    #[arg(short, long)]
    pub username: Option<String>,

    /// Disable LOOK pretty rendering and print raw RFC responses
    #[arg(long)]
    pub strict_rfc: bool,
}

impl Args {
    pub fn get_address(&self) -> String {
        if self.address.contains(':') {
            self.address.clone()
        } else {
            let port = self.port.unwrap_or(4242);
            format!("{}:{}", self.address, port)
        }
    }

    pub fn get_username(&self) -> std::io::Result<String> {
        if let Some(ref user) = self.username {
            Ok(user.clone())
        } else {
            prompt_username()
        }
    }
}

fn prompt_username() -> std::io::Result<String> {
    let mut editor = DefaultEditor::new()
        .map_err(|err| Error::other(format!("failed to initialize username prompt: {err}")))?;
    match editor.readline("Enter username: ") {
        Ok(username) => Ok(username.trim().to_string()),
        Err(ReadlineError::Interrupted) => Err(Error::new(
            ErrorKind::Interrupted,
            "username prompt interrupted",
        )),
        Err(ReadlineError::Eof) => Err(Error::new(
            ErrorKind::UnexpectedEof,
            "username prompt cancelled",
        )),
        Err(err) => Err(Error::other(format!("failed to read username: {err}"))),
    }
}
