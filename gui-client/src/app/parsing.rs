use serde_json::Value;

use super::RoomSnapshot;

pub(super) enum ChatChannel {
    Global,
    Room,
    Group,
}

pub(super) struct ChatEvent {
    pub channel: ChatChannel,
    pub message: String,
}

pub(super) struct WhoSnapshot {
    pub room_count: usize,
    pub server_count: usize,
}

/// Parses a JSON array of strings from key.
fn parse_string_array(value: &Value, key: &str) -> Option<Vec<String>> {
    let array = value.get(key)?.as_array()?;
    array
        .iter()
        .map(|entry| entry.as_str().map(str::to_string))
        .collect()
}

/// Parses RFC `LOOK` response payload into a local `RoomSnapshot`.
pub(super) fn parse_look_snapshot(line: &str) -> Option<RoomSnapshot> {
    let payload = line.strip_prefix("OK ")?;
    if !payload.starts_with('{') {
        return None;
    }
    let json: Value = serde_json::from_str(payload).ok()?;
    let room = json.get("room")?.as_object()?;
    let id = room.get("id")?.as_str()?.to_string();
    let name = room.get("name")?.as_str()?.to_string();
    let description = room.get("description")?.as_str()?.to_string();
    let mut exits: Vec<(String, String)> = room
        .get("exits")?
        .as_object()?
        .iter()
        .map(|(direction, destination)| {
            destination
                .as_str()
                .map(|destination| (direction.clone(), destination.to_string()))
        })
        .collect::<Option<Vec<_>>>()?;
    exits.sort_by(|a, b| a.0.cmp(&b.0));

    let mut players = parse_string_array(&json, "players")?;
    let mut items = parse_string_array(&json, "items")?;
    let mut npcs = parse_string_array(&json, "npcs")?;
    players.sort();
    items.sort();
    npcs.sort();

    Some(RoomSnapshot {
        id,
        name,
        description,
        exits,
        players,
        items,
        npcs,
    })
}

/// Parses RFC `INVENTORY` response payload (`OK [..]`) into sorted items.
pub(super) fn parse_inventory(line: &str) -> Option<Vec<String>> {
    let payload = line.strip_prefix("OK ")?;
    if !payload.starts_with('[') {
        return None;
    }
    let json: Value = serde_json::from_str(payload).ok()?;
    let mut items = json
        .as_array()?
        .iter()
        .map(|entry| entry.as_str().map(str::to_string))
        .collect::<Option<Vec<_>>>()?;
    items.sort();
    Some(items)
}

/// Parses `WHO` response payload (`OK {"room":[...], "server":N}`) into counters.
pub(super) fn parse_who_snapshot(line: &str) -> Option<WhoSnapshot> {
    let payload = line.strip_prefix("OK ")?;
    if !payload.starts_with('{') {
        return None;
    }
    let json: Value = serde_json::from_str(payload).ok()?;
    let room = json.get("room")?.as_array()?;
    let server = json.get("server")?.as_u64()?;
    Some(WhoSnapshot {
        room_count: room.len(),
        server_count: server as usize,
    })
}

/// Parses chat events to feed dedicated chat panes.
pub(super) fn parse_chat_event(line: &str) -> Option<ChatEvent> {
    if let Some(payload) = line.strip_prefix("EVT GLOBAL CHAT ") {
        return Some(ChatEvent {
            channel: ChatChannel::Global,
            message: payload.to_string(),
        });
    }
    if let Some(payload) = line.strip_prefix("EVT ROOM CHAT ") {
        return Some(ChatEvent {
            channel: ChatChannel::Room,
            message: payload.to_string(),
        });
    }
    if let Some(payload) = line.strip_prefix("EVT GROUP CHAT ") {
        return Some(ChatEvent {
            channel: ChatChannel::Group,
            message: payload.to_string(),
        });
    }
    None
}

/// UI-only helper for cleaner labels.
pub(super) fn strip_prefix<'a>(value: &'a str, prefix: &str) -> &'a str {
    value.strip_prefix(prefix).unwrap_or(value)
}
