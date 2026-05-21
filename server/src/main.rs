mod commands;
mod connection;
mod event;
mod handler;
mod player;
mod world;

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::Instrument;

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
    tracing::info!(rooms = world.rooms.len(), "World loaded");

    let listener = TcpListener::bind("127.0.0.1:4242").await?;
    tracing::info!(address = %listener.local_addr()?, "Server started");

    let the_world = Arc::new(RwLock::new(world));
    let shared_players = Arc::new(RwLock::new(HashMap::<String, Player>::new()));
    let (sender, _) = tokio::sync::broadcast::channel::<GameEvent>(32);
    let mut recent_connections = VecDeque::new();

    loop {
        let the_world = the_world.clone();
        let shared_players = shared_players.clone();
        let sender = sender.clone();
        let receiver = sender.subscribe();

        let (stream, addr) = listener.accept().await?;
        tracing::info!(ip = %addr, "Accepted new TCP connection");
        let now = Instant::now();
        recent_connections.push_back(now);
        while let Some(oldest) = recent_connections.front() {
            if now.duration_since(*oldest) > Duration::from_secs(5) {
                recent_connections.pop_front();
            } else {
                break;
            }
        }
        if recent_connections.len() > 50 {
            tracing::warn!(
                connections_in_5s = recent_connections.len(),
                "Potential rapid connection pattern detected"
            );
        }

        tokio::spawn(
            handle_client(stream, addr, the_world, shared_players, sender, receiver)
                .instrument(tracing::info_span!("client_session", ip = %addr)),
        );
    }
}
