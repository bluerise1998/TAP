use clap::Parser;
use std::io::{Write, stdin, stdout};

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
    print!("Enter username: ");
    stdout().flush()?;
    let mut username = String::new();
    stdin().read_line(&mut username)?;
    Ok(username.trim().to_string())
}
