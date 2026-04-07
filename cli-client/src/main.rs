mod args;
mod client;
mod network;
mod ui;

use args::Args;
use clap::Parser;
use client::Client;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let addr = args.get_address();
    let username = args.get_username()?;

    let mut client = Client::connect(&addr, &username)?;
    client.run()?;

    Ok(())
}
