use crate::tables::{BdatName, Tables};

pub fn get_enemy_art_name(tables: &Tables, msg_id: u32) -> Option<&str> {
    tables
        .msg_btl_arts_name
        .get_row(msg_id as usize)?
        .get_name()
}

pub fn get_pc_art_name(tables: &Tables, art_id: u32) -> Option<&str> {
    if art_id == 0 {
        return None;
    }
    let msg_id = tables.btl_arts_pc.get_row(art_id as usize)?[hash!("Name")]
        .as_single()
        .unwrap()
        .clone()
        .into_integer();
    tables
        .msg_btl_arts_name
        .get_row(msg_id as usize)?
        .get_name()
}

pub fn get_pc_skill_name(tables: &Tables, skill_id: u32) -> Option<&str> {
    if skill_id == 0 {
        return None;
    }
    let msg_id = tables.btl_skill_pc.get_row(skill_id as usize)?[hash!("Name")]
        .as_single()
        .unwrap()
        .clone()
        .into_integer();
    tables
        .msg_btl_skill_name
        .get_row(msg_id as usize)?
        .get_name()
}
