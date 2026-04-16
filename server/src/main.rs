mod commands;
mod connection;
mod event;
mod handler;
mod player;
mod world;

use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;

use event::GameEvent;
use handler::handle_client;
use player::Player;
use world::load_world;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .json()
        .with_max_level(tracing::Level::INFO)
        .init();
    let world = load_world()?;
    println!("World loaded: {} rooms", world.rooms.len());

    let listener = TcpListener::bind("127.0.0.1:4242").await?;
    println!("Server started on {:?}", listener.local_addr()?);

    let the_world = Arc::new(RwLock::new(world));
    let shared_players = Arc::new(RwLock::new(HashMap::<String, Player>::new()));
    let (sender, _) = tokio::sync::broadcast::channel::<GameEvent>(32);

    loop {
        let the_world = the_world.clone();
        let shared_players = shared_players.clone();
        let sender = sender.clone();
        let receiver = sender.subscribe();

        let (stream, addr) = listener.accept().await?;
        println!("New connection: {addr:?}");

        tokio::spawn(handle_client(
            stream,
            addr,
            the_world,
            shared_players,
            sender,
            receiver,
        ));
    }
}
