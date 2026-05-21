use tokio::sync::broadcast::Sender;

#[derive(Clone)]
pub enum EventPresence {
    Enter,
    Leave,
}

#[derive(Clone)]
pub enum GameEvent {
    Presence {
        username: String,
        room_id: String,
        state: EventPresence,
    },
    ChatGlobal {
        username: String,
        message: String,
    },
    ChatRoom {
        username: String,
        room_id: String,
        message: String,
    },
    GroupInvite {
        leader: String,
        target: String,
    },
    GroupJoin {
        group_id: String,
        username: String,
    },
    GroupLeave {
        group_id: String,
        username: String,
    },
    ChatGroup {
        group_id: String,
        username: String,
        message: String,
    },
}

pub type EventSender = Sender<GameEvent>;

pub fn broadcast(sender: &EventSender, event: GameEvent) {
    if let Err(e) = sender.send(event) {
        tracing::debug!(error = %e, "No receiver currently listening for broadcast event");
    }
}
