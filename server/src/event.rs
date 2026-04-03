use tokio::sync::broadcast::Sender;

#[derive(Clone)]
pub enum EventPresence {
    Enter,
    Leave,
}

#[derive(Clone)]
pub enum GameEvent {
    Presence { username: String,
         room_id: String,
          state: EventPresence },
    ChatGlobal { username: String,
         message: String },
    ChatRoom { username: String,
         room_id: String,
          message: String },
}


pub type EventSender = Sender<GameEvent>;

pub fn broadcast(sender: &EventSender, event: GameEvent) {
    if let Err(e) = sender.send(event) {
        println!("No receiver listening: {e}");
    }
}
