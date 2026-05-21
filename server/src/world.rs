use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Error, ErrorKind};

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Quest {
    pub name: String,
    pub description: String,
    pub giver: String,
    pub objective: String,
    pub reward: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct World {
    pub rooms: HashMap<String, Room>,
    pub items: HashMap<String, Item>,
    pub npcs: HashMap<String, Npc>,
    pub quests: HashMap<String, Quest>,
}

#[derive(Deserialize)]
pub struct Room {
    pub name: String,
    pub description: String,
    pub exits: HashMap<String, String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub obtainable: bool,
    pub location: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
pub struct Npc {
    pub name: String,
    pub description: String,
    pub role: String,
    pub dialogue: String,
    pub location: String,
    pub hostile: bool,
    pub hp: u32,
    pub attack: u32,
}

fn validate_world(world: &World) -> Result<(), String> {
    for (room_id, room) in &world.rooms {
        for (direction, destination) in &room.exits {
            if !world.rooms.contains_key(destination) {
                return Err(format!(
                    "invalid exit: room '{room_id}' has {direction} -> '{destination}', but destination room does not exist"
                ));
            }
        }
    }

    for (item_id, item) in &world.items {
        if !world.rooms.contains_key(&item.location) {
            return Err(format!(
                "invalid item location: item '{item_id}' points to unknown room '{}'",
                item.location
            ));
        }
    }

    for (npc_id, npc) in &world.npcs {
        if !world.rooms.contains_key(&npc.location) {
            return Err(format!(
                "invalid npc location: npc '{npc_id}' points to unknown room '{}'",
                npc.location
            ));
        }
    }

    for (quest_id, quest) in &world.quests {
        if !world.npcs.contains_key(&quest.giver) {
            return Err(format!(
                "invalid quest giver: quest '{quest_id}' references unknown npc '{}'",
                quest.giver
            ));
        }
        if !world.items.contains_key(&quest.objective) {
            return Err(format!(
                "invalid quest objective: quest '{quest_id}' references unknown item '{}'",
                quest.objective
            ));
        }
    }

    Ok(())
}

pub fn load_world() -> Result<World, Box<dyn std::error::Error>> {
    let file = std::fs::read_to_string("server/data/world.yaml")?;
    let world: World = serde_yaml::from_str(&file)?;
    validate_world(&world).map_err(|message| Error::new(ErrorKind::InvalidData, message))?;
    Ok(world)
}
