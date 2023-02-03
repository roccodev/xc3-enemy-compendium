// Getting enemy locations:
// - Find enemy gimmicks in SYS_GimmickLocation
// - Get map name from SYS_MapList
// - Get location name from maXXa_GMK_Location
// - Get enemies from maXXa_GMK_EnemyPop

// 6C50B44E 	 -> GMK_Location -> LocationName
// or 6C50B44E 	 -> SYS_GimmickLocation#GimmickID -> 6C50B44E 	 -> GMK_Location ...
// 4CECED20 instead of SYS_GimmickLocation for DLC

// ma25a_XX_GMK_EnemyPop iterate XX to list challenge battle enemies

// Map minimap:
// Scale 1 (bdat scale_max) then relative coords

use std::{collections::HashMap, rc::Rc};

use bdat::{hash::PreHashedMap, Label, RawTable};

use crate::tables::{BdatInt, BdatName, Tables};

mod images;

#[derive(Default)]
pub struct MapList {
    region_names: HashMap<u32, Rc<str>>,
    location_names: PreHashedMap<u32, Rc<str>>,
    enemy_gimmicks: PreHashedMap<u32, Rc<RawTable>>,
}

#[derive(Default)]
pub struct EnemyLocation {
    pub coords: (f32, f32, f32),
    pub count: u32,
    pub level_correction: i16,
    pub region_name: Option<Rc<str>>,
    pub location_name: Option<Rc<str>>,
    pub elite: bool,
}

#[derive(Debug)]
struct EnemyColumn {
    id: Label,
    count: Label,
    level_correction: Label,
    elite: Label,
}

impl MapList {
    pub fn populate(table_src: &mut HashMap<Label, RawTable>, tables: &Tables) -> Self {
        let mut region_names = HashMap::default();
        let mut enemy_gimmicks = PreHashedMap::default();
        let mut location_names = PreHashedMap::default();
        for map in tables.sys_map_list.iter() {
            let name_id = map.get_int(const_hash!("Name")) as usize;
            if name_id == 0 {
                continue; // TODO check challenge battle
            }
            let map_name = tables
                .msg_location_name
                .row(name_id)
                .get_name()
                .unwrap()
                .to_string();
            region_names.insert(map.id() as u32, Rc::from(map_name));
            let resource = tables
                .rsc_map_file
                .row(map.get_int(const_hash!("ResourceId")) as usize);
            let bdat_prefix = resource[const_hash!("DefaultBdatPrefix")]
                .as_single()
                .unwrap()
                .clone()
                .into_string();

            let enemies = match table_src.remove(&hash!(&format!("{bdat_prefix}_GMK_EnemyPop"))) {
                Some(table) => Rc::new(table),
                _ => continue,
            };
            for row in enemies.iter() {
                enemy_gimmicks.insert(row.get_int(const_hash!("ID")), enemies.clone());
            }

            let locations = match table_src.remove(&hash!(&format!("{bdat_prefix}_GMK_Location"))) {
                Some(table) => table,
                _ => continue,
            };
            for row in locations.iter() {
                let name_id = row.get_int(const_hash!("LocationName")) as usize;
                if name_id == 0 {
                    continue;
                }
                let loc_name = tables.msg_location_name.row(name_id).get_name().unwrap();
                location_names.insert(
                    row.get_int(const_hash!("ID")),
                    Rc::from(loc_name.to_string()),
                );
            }
        }
        Self {
            region_names,
            location_names,
            enemy_gimmicks,
        }
    }
}

pub fn get_enemy_locations(tables: &Tables) -> HashMap<u32, Vec<EnemyLocation>> {
    let table = tables.get_gimmick_location_table();
    let mut enemy_map: HashMap<u32, Vec<EnemyLocation>> = HashMap::default();

    let enemy_columns: [EnemyColumn; 6] = (1..=6)
        .map(|i| EnemyColumn {
            id: hash!(&format!("EnemyID{i}")),
            count: hash!(&format!("PopCount{i}")),
            level_correction: hash!(&format!("LvCorrection{i}")),
            elite: hash!(&format!("Elite{i}")),
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    for gimmick in table.iter() {
        if Label::Hash(gimmick.get_int(const_hash!("GimmickType"))) != const_hash!("Enemy") {
            continue;
        }

        let map_id = gimmick.get_int(const_hash!("MapID"));
        let map_name = match tables.map_list.region_names.get(&map_id) {
            Some(name) => name,
            None => continue,
        };
        let location_id = gimmick.get_int(const_hash!("LocationID"));
        let location_name = tables.map_list.location_names.get(&location_id);
        let x = gimmick[const_hash!("X")]
            .as_single()
            .unwrap()
            .clone()
            .into_float();
        let y = gimmick[const_hash!("Y")]
            .as_single()
            .unwrap()
            .clone()
            .into_float();
        let z = gimmick[const_hash!("Z")]
            .as_single()
            .unwrap()
            .clone()
            .into_float();

        let enemy_gimmick_id = gimmick.get_int(Label::Hash(0x6C50B44E));
        let enemy_gimmick = match tables
            .map_list
            .enemy_gimmicks
            .get(&enemy_gimmick_id)
            .and_then(|table| table.get_row_by_hash(enemy_gimmick_id))
        {
            Some(gmk) => gmk,
            None => continue,
        };

        for columns in &enemy_columns {
            let enemy_id = enemy_gimmick.get_int(columns.id.clone());
            let location = EnemyLocation {
                coords: (x, y, z),
                region_name: Some(map_name.clone()),
                location_name: location_name.cloned(),
                count: enemy_gimmick.get_int(columns.count.clone()),
                level_correction: enemy_gimmick.get_int(columns.level_correction.clone()) as i16,
                elite: enemy_gimmick.get_int(columns.elite.clone()) == 1,
            };
            enemy_map.entry(enemy_id).or_default().push(location);
        }
    }
    enemy_map
}
