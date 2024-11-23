use crate::tables::{BdatInt, BdatName, Tables};
use bdat::{hash::PreHashedMap, Label, RawTable, RowRef};
use proto::enemy_capnp::EnemyQualifier;
use std::{collections::HashMap, rc::Rc};

pub mod images;

#[derive(Default)]
pub struct MapList {
    region_names: HashMap<u32, Rc<str>>,
    location_names: PreHashedMap<u32, Rc<str>>,
    enemy_gimmicks: PreHashedMap<u32, Rc<RawTable>>,
    preset_locations: HashMap<u32, EnemyLocation>,
}

#[derive(Clone)]
pub struct EnemyLocation {
    pub coords: (f32, f32, f32),
    pub count: u32,
    pub level_correction: i16,
    pub region_name: Option<Rc<str>>,
    pub location_name: Option<Rc<str>>,
    pub qualifier: EnemyQualifier,
    pub map_id: u32,
}

#[derive(Debug)]
struct EnemyColumn {
    id: Label,
    count: Label,
    level_correction: Label,
    elite: Label,
}

#[derive(Debug)]
struct GauntletColumn {
    id: Label,
}

impl MapList {
    pub fn populate(table_src: &mut HashMap<Label, RawTable>, tables: &Tables) -> Self {
        let mut region_names = HashMap::default();
        let mut enemy_gimmicks = PreHashedMap::default();
        let mut location_names = PreHashedMap::default();
        let mut known_locations = HashMap::default();
        for map in tables.sys_map_list.iter() {
            let resource = tables
                .rsc_map_file
                .get_row(map.get_int(const_hash!("ResourceId")) as usize)
                .unwrap_or_else(|| tables.rsc_map_file.row(79));
            let bdat_prefix = resource[const_hash!("DefaultBdatPrefix")]
                .as_single()
                .unwrap()
                .clone()
                .into_string();

            let name_id = map.get_int(const_hash!("Name")) as usize;
            let (map_name, add_locations) = if name_id != 0 {
                (
                    tables
                        .msg_location_name
                        .row(name_id)
                        .get_name()
                        .unwrap()
                        .to_string(),
                    false,
                )
            } else {
                if !bdat_prefix.starts_with("ma25a_") {
                    continue;
                }
                (
                    format!("Challenge #{}", &bdat_prefix[bdat_prefix.len() - 2..]),
                    true,
                )
            };
            region_names.insert(map.id() as u32, Rc::from(map_name));

            let enemies = match table_src.remove(&hash!(&format!("{bdat_prefix}_GMK_EnemyPop"))) {
                Some(table) => Rc::new(table),
                _ => continue,
            };
            for row in enemies.iter() {
                enemy_gimmicks.insert(row.get_int(const_hash!("ID")), enemies.clone());
                if add_locations {
                    known_locations.extend(EnemyLocation::bare(
                        Rc::clone(&region_names[&(map.id() as u32)]),
                        &row,
                        tables,
                    ));
                }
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
            preset_locations: known_locations,
        }
    }

    pub fn get_gimmick_enemies(&self) -> HashMap<u32, Vec<u32>> {
        self.enemy_gimmicks
            .iter()
            .map(|(id, table)| {
                let row = table.get_row_by_hash(*id).unwrap();
                let enemies = (1..=6)
                    .map(|i| row.get_int(hash!(&format!("EnemyID{i}"))))
                    .filter(|&en| en != 0)
                    .collect();
                (*id, enemies)
            })
            .collect()
    }
}

impl EnemyLocation {
    fn bare(
        region_name: Rc<str>,
        gimmick_row: &RowRef,
        tables: &Tables,
    ) -> Vec<(u32, EnemyLocation)> {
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
        let ally = gimmick_row.get_int(const_hash!("LegionFlg")) == 1;
        let condition = gimmick_row.get_int(const_hash!("Condition"));
        let mut condition_no_target_id = gimmick_row.get_int(const_hash!("ConditionNoTarget"));
        if condition_no_target_id != 0 {
            condition_no_target_id = tables
                .fld_condition_list
                .get_row_by_hash(condition_no_target_id)
                .unwrap()
                .id()
                .try_into()
                .unwrap();
        }
        let never_targetable = condition != 0 && condition == condition_no_target_id;

        let mut result = vec![];

        for columns in &enemy_columns {
            let enemy_id = gimmick_row.get_int(columns.id.clone());
            let qualifier = if ally {
                EnemyQualifier::Ally
            } else if never_targetable {
                EnemyQualifier::AlwaysNoTarget
            } else if gimmick_row.get_int(columns.elite.clone()) == 1 {
                EnemyQualifier::Elite
            } else {
                EnemyQualifier::None
            };
            let location = EnemyLocation {
                coords: (0.0, 0.0, 0.0),
                region_name: Some(region_name.clone()),
                location_name: None,
                count: gimmick_row.get_int(columns.count.clone()),
                level_correction: gimmick_row.get_int(columns.level_correction.clone()) as i16,
                qualifier,
                map_id: 0,
            };
            result.push((enemy_id, location));
        }

        result
    }

    fn bare_gauntlet(gimmick_row: &RowRef) -> Vec<(u32, EnemyLocation)> {
        let mut enemy_columns = (1..=8)
            .map(|i| GauntletColumn {
                id: hash!(&format!("Enemy{i}")),
            })
            .collect::<Vec<_>>();
        enemy_columns.push(GauntletColumn {
            id: const_hash!("EnemyRare"),
        });
        enemy_columns.push(GauntletColumn {
            id: const_hash!("EnemyMobius"),
        });
        let region_name = Rc::from("Gauntlet");

        let mut result = vec![];

        for columns in &enemy_columns {
            let enemy_id = gimmick_row.get_int(columns.id.clone());
            let location = EnemyLocation {
                coords: (0.0, 0.0, 0.0),
                region_name: Some(Rc::clone(&region_name)),
                location_name: None,
                count: 1,
                level_correction: 0,
                qualifier: EnemyQualifier::None,
                map_id: 0,
            };
            result.push((enemy_id, location));
        }

        result
    }
}

pub fn get_enemy_locations(tables: &Tables) -> HashMap<u32, Vec<EnemyLocation>> {
    let table = tables.get_gimmick_location_table();
    let mut enemy_map: HashMap<u32, Vec<EnemyLocation>> = HashMap::default();
    for (id, loc) in &tables.map_list.preset_locations {
        enemy_map.insert(*id, vec![loc.clone()]);
    }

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

        for (id, mut loc) in EnemyLocation::bare(map_name.clone(), &enemy_gimmick, tables) {
            loc.coords = (x, y, z);
            loc.location_name = location_name.cloned();
            loc.map_id = map_id;
            enemy_map.entry(id).or_default().push(loc);
        }
    }

    if let Some(gauntlet_table) = &tables.btl_chsu_enemy_table {
        for row in gauntlet_table.iter() {
            for (id, location) in EnemyLocation::bare_gauntlet(&row) {
                enemy_map.entry(id).or_default().push(location);
            }
        }
    }
    enemy_map
}
