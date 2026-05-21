mod args;
mod client;
mod ui;

use args::Args;
use clap::Parser;
use client::Client;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args = Args::parse();
    let addr = args.get_address();
    let username = args.get_username()?;
    let pretty_look = !args.strict_rfc;

    let mut client = Client::connect(&addr, &username, pretty_look)?;
    client.run()?;

    Ok(())
}
