use tokio::sync::broadcast::Sender;

#[derive(Clone)]
pub enum EventPresence {
    Enter,
    Leave,
}

#[derive(Clone)]
pub struct RoomEvent {
    pub username: String,
    pub room_id: String,
    pub state: EventPresence,
}

impl RoomEvent {
    pub fn enter(username: String, room_id: String) -> Self {
        Self {
            username,
            room_id,
            state: EventPresence::Enter,
        }
    }

    pub fn leave(username: String, room_id: String) -> Self {
        Self {
            username,
            room_id,
            state: EventPresence::Leave,
        }
    }
}

pub type EventSender = Sender<RoomEvent>;

pub fn broadcast(sender: &EventSender, event: RoomEvent) {
    if let Err(e) = sender.send(event) {
        println!("No receiver listening: {e}");
    }
}
