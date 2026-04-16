use serde::Deserialize;
use std::collections::HashMap;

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

pub fn load_world() -> Result<World, Box<dyn std::error::Error>> {
    let file = std::fs::read_to_string("server/data/world.yaml")?;
    let world: World = serde_yaml::from_str(&file)?;
    Ok(world)
}
