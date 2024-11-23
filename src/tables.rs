// Copyright (C) 2023 RoccoDev
//
// This file is part of xc3-enemy-compendium.
//
// xc3-enemy-compendium is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// xc3-enemy-compendium is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with xc3-enemy-compendium.  If not, see <http://www.gnu.org/licenses/>.

use bdat::{io::SwitchBdatFile, Label, RawTable, RowRef, Value};
use proto::drops_capnp::Rarity;
use std::{cmp::Ordering, collections::HashMap, fs::File, io::BufReader, path::Path, rc::Rc};

use crate::{
    error::Result,
    map::{images::MapImageList, EnemyLocation, MapList},
};

pub type TablesPtr = Rc<Tables>;

struct ItemTable {
    min_id: u32,
    item_table: RawTable,
    msg_table: Option<RawTable>,
}

pub struct Tables {
    pub fld_enemy_data: RawTable,
    pub fld_npc_list: RawTable,
    pub fld_npc_resource: RawTable,
    pub fld_condition_list: RawTable,
    pub btl_enemy: RawTable,
    pub btl_enhance: RawTable,
    pub btl_enhance_eff: RawTable,
    pub btl_arts_pc: RawTable,
    pub btl_skill_pc: RawTable,
    pub btl_arts_en: RawTable,
    pub btl_stance: RawTable,
    pub btl_enemy_ai: RawTable,
    pub btl_en_param_table: RawTable,
    pub btl_grow: RawTable,
    pub btl_enemy_drop_normal: RawTable,
    pub btl_enemy_drop_normal_dlc4: Option<RawTable>,
    pub btl_enemy_drop_material: RawTable,
    pub btl_enemy_drop_material_dlc4: Option<RawTable>,
    pub btl_enemy_drop_appoint: RawTable,
    pub enemy_drop_params: RawTable,
    pub mnu_map_info: RawTable,
    sys_gimmick_location: RawTable,
    sys_gimmick_location_dlc: Option<RawTable>,
    pub sys_map_list: RawTable,
    pub rsc_map_file: RawTable,
    pub btl_chsu_enemy_table: Option<RawTable>,
    pub btl_en_summon: RawTable,
    pub btl_buff_debuff: RawTable,
    pub fld_en_move: RawTable,

    pub msg_enemy_name: RawTable,
    pub msg_npc_name: RawTable,
    pub msg_btl_arts_name: RawTable,
    pub msg_btl_arts_en_name: RawTable,
    pub msg_btl_skill_name: RawTable,
    pub msg_item_accessory: RawTable,
    pub msg_item_collection: RawTable,
    pub msg_location_name: RawTable,
    pub msg_btl_enhance_cap: RawTable,
    pub msg_btl_enhance_name: RawTable,
    pub msg_btl_buffdebuff_name: RawTable,

    pub sp_unique_levelups: HashMap<u32, Vec<u16>>,
    item_tables: Vec<ItemTable>,
    pub map_list: MapList,
    pub gimmick_enemies: HashMap<u32, Vec<u32>>,
    pub enemy_locations: HashMap<u32, Vec<EnemyLocation>>,
    pub map_images: MapImageList,
}

pub struct TableRow<'t> {
    pub tables: TablesPtr,
    pub row: RowRef<'t>,
    pub row_id: usize,
}

pub trait FromBdat<'t> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()>;
}

pub trait BdatName<'t> {
    fn get_name(&self) -> Option<&'t str>;
}

pub trait BdatInt {
    fn get_int(&self, label: Label) -> u32;
}

const BDAT_FILES: [&str; 9] = [
    // data BDATs
    "btl",
    "fld",
    "sys",
    "map",
    "mnu",
    "prg",
    // language BDATs
    "gb/game/system",
    "gb/game/battle",
    "gb/game/menu",
];

const BDAT_DLC_FILES: [&str; 1] = [
    // data BDATs
    "dlc",
];

impl Tables {
    pub fn load(
        game_dir: &[String],
        dist_dir: impl AsRef<Path>,
        rebuild_images: bool,
    ) -> bdat::error::Result<Rc<Self>> {
        let mut tables = vec![];

        for dir in game_dir {
            let base_dir = Path::new(dir).join("bdat");
            for path in BDAT_FILES {
                let reader = BufReader::new(File::open(base_dir.join(format!("{path}.bdat")))?);
                let mut bdat = SwitchBdatFile::new_read(reader)?;
                tables.append(&mut bdat.get_tables()?);
            }
            // DLC optional files
            for path in BDAT_DLC_FILES {
                let path = base_dir.join(format!("{path}.bdat"));
                if !path.exists() {
                    continue;
                }
                let reader = BufReader::new(File::open(path)?);
                let mut bdat = SwitchBdatFile::new_read(reader)?;
                tables.append(&mut bdat.get_tables()?);
            }
        }

        let mut map: HashMap<Label, RawTable> = tables
            .into_iter()
            .map(|t| (t.name().unwrap().clone(), t))
            .collect();

        let sp_unique = &map.remove(&const_hash!("BTL_SpUnique")).unwrap();
        let sp_unique_levelups = (1..=sp_unique.row_count())
            .map(|row| {
                let row = sp_unique.row(row);
                let enemy_id = row
                    .get(const_hash!("SpUniqueEnemy"))
                    .unwrap()
                    .as_single()
                    .unwrap()
                    .clone()
                    .into_integer();
                (
                    enemy_id,
                    (1..=10)
                        .map(|i| {
                            row.get(hash!(&format!("AddLv{i:02}")))
                                .unwrap()
                                .as_single()
                                .unwrap()
                                .clone()
                                .into_integer() as u16
                        })
                        .collect(),
                )
            })
            .collect();

        let mut item_tables = [
            "Accessory",
            "Collection",
            "Collepedia",
            "Cylinder",
            "Extra",
            "Gem",
            "Precious",
        ]
        .into_iter()
        .map(|name| {
            let item_table = map.remove(&hash!(&format!("ITM_{name}"))).unwrap();
            let msg_table = map
                .get(&hash!(&format!("msg_item_{}", name.to_lowercase())))
                .cloned();
            ItemTable {
                min_id: item_table.base_id() as u32,
                item_table,
                msg_table,
            }
        })
        .collect::<Vec<_>>();
        item_tables.sort_by_key(|t| t.min_id);

        let mut tables = Tables {
            fld_enemy_data: map.remove(&const_hash!("FLD_EnemyData")).unwrap(),
            fld_npc_list: map.remove(&const_hash!("FLD_NpcList")).unwrap(),
            fld_npc_resource: map.remove(&const_hash!("FLD_NpcResource")).unwrap(),
            fld_condition_list: map.remove(&const_hash!("FLD_ConditionList")).unwrap(),
            btl_enemy: map.remove(&const_hash!("BTL_Enemy")).unwrap(),
            btl_enhance: map.remove(&const_hash!("BTL_Enhance")).unwrap(),
            btl_enhance_eff: map.remove(&const_hash!("BTL_EnhanceEff")).unwrap(),
            btl_arts_en: map.remove(&const_hash!("BTL_Arts_En")).unwrap(),
            btl_arts_pc: map.remove(&const_hash!("BTL_Arts_PC")).unwrap(),
            btl_skill_pc: map.remove(&const_hash!("BTL_Skill_PC")).unwrap(),
            btl_stance: map.remove(&const_hash!("BTL_Stance")).unwrap(),
            btl_enemy_ai: map.remove(&const_hash!("BTL_EnemyAi")).unwrap(),
            btl_en_param_table: map.remove(&const_hash!("BTL_EnParamTable")).unwrap(),
            btl_grow: map.remove(&const_hash!("BTL_Grow")).unwrap(),
            btl_enemy_drop_normal: map.remove(&const_hash!("BTL_EnemyDrop_Normal")).unwrap(),
            btl_enemy_drop_normal_dlc4: map.remove(&const_hash!("BTL_EnemyDrop_Normal_dlc04")),
            btl_enemy_drop_material: map.remove(&const_hash!("BTL_EnemyDrop_Material")).unwrap(),
            btl_enemy_drop_material_dlc4: map.remove(&const_hash!("BTL_EnemyDrop_Material_dlc04")),
            btl_enemy_drop_appoint: map.remove(&const_hash!("BTL_EnemyDrop_Appoint")).unwrap(),
            enemy_drop_params: map.remove(&Label::Hash(0x152F4D70)).unwrap(),
            mnu_map_info: map.remove(&const_hash!("MNU_MapInfo")).unwrap(),
            sys_map_list: map.remove(&const_hash!("SYS_MapList")).unwrap(),
            sys_gimmick_location_dlc: map.remove(&Label::Hash(0x4CECED20)),
            sys_gimmick_location: map
                .remove(&const_hash!("SYS_GimmickLocation_dlc04"))
                .unwrap(),
            rsc_map_file: map.remove(&const_hash!("RSC_MapFile")).unwrap(),
            btl_chsu_enemy_table: map.remove(&const_hash!("BTL_ChSU_EnemyTable")),
            btl_en_summon: map.remove(&const_hash!("BTL_EnSummon")).unwrap(),
            btl_buff_debuff: map.remove(&const_hash!("BTL_BuffDeBuff")).unwrap(),
            fld_en_move: map.remove(&const_hash!("FLD_EnMove")).unwrap(),

            msg_enemy_name: map.remove(&const_hash!("msg_enemy_name")).unwrap(),
            msg_npc_name: map.remove(&const_hash!("msg_npc_name")).unwrap(),
            msg_btl_arts_name: map.remove(&const_hash!("msg_btl_arts_name")).unwrap(),
            msg_btl_arts_en_name: map.remove(&const_hash!("msg_btl_arts_en_name")).unwrap(),
            msg_btl_skill_name: map.remove(&const_hash!("msg_btl_skill_name")).unwrap(),
            msg_item_accessory: map.remove(&const_hash!("msg_item_accessory")).unwrap(),
            msg_item_collection: map.remove(&const_hash!("msg_item_collection")).unwrap(),
            msg_location_name: map.remove(&const_hash!("msg_location_name")).unwrap(),
            msg_btl_enhance_cap: map.remove(&const_hash!("msg_btl_enhance_cap")).unwrap(),
            msg_btl_enhance_name: map.remove(&const_hash!("msg_btl_enhance_name")).unwrap(),
            msg_btl_buffdebuff_name: map.remove(&const_hash!("msg_btl_buffdebuff_name")).unwrap(),

            sp_unique_levelups,
            item_tables,
            map_list: Default::default(),
            enemy_locations: Default::default(),
            map_images: MapImageList::default(),
            gimmick_enemies: Default::default(),
        };

        let map_list = MapList::populate(&mut map, &tables);
        tables.gimmick_enemies = map_list.get_gimmick_enemies();
        tables.map_list = map_list;
        tables.enemy_locations = crate::map::get_enemy_locations(&tables);
        tables.map_images = MapImageList::load(
            Path::new(&game_dir[0]),
            dist_dir.as_ref(),
            &tables,
            rebuild_images,
        );

        Ok(Rc::new(tables))
    }

    pub fn get_item_info(&self, id: u32) -> Option<(&str, Rarity)> {
        // We only have 7 item tables but we'll have a lot of queries,
        // so saving 4 iterations per query becomes significant
        let mut left = 0;
        let mut right = self.item_tables.len();
        let mut table = None;
        // We search for the lower bound of the row IDs that might still
        // contain the row we need
        while left < right {
            let mid = left + (right - left) / 2;
            let cur_table = &self.item_tables[mid];
            match cur_table.min_id.cmp(&id) {
                Ordering::Equal => {
                    table = Some(cur_table);
                    break;
                }
                Ordering::Greater => right = mid - 1,
                Ordering::Less => left = mid,
            }
            if right - left == 1 {
                table = Some(&self.item_tables[left]);
                break;
            }
        }
        let table = table.or_else(|| Some(&self.item_tables[left]))?;
        let item_row = table.item_table.get_row(id as usize)?;
        let name_idx = item_row.get_int(const_hash!("Name"));
        let item_name = table
            .msg_table
            .as_ref()?
            .get_row(name_idx as usize)?
            .get_name()?;
        let rarity = Rarity::try_from(item_row.get_int(const_hash!("Rarity")) as u16).unwrap();
        Some((item_name, rarity))
    }

    pub fn get_gimmick_location_table(&self) -> &RawTable {
        self.sys_gimmick_location_dlc
            .as_ref()
            .unwrap_or(&self.sys_gimmick_location)
    }
}

impl<'t> TableRow<'t> {
    pub fn new(tables: &TablesPtr, row: RowRef<'t>) -> Self {
        Self {
            tables: tables.clone(),
            row_id: row.id(),
            row,
        }
    }

    pub fn get(&self, label: Label) -> Value {
        self.row[label].as_single().unwrap().clone()
    }
}

impl<'r> BdatInt for RowRef<'r> {
    fn get_int(&self, label: Label) -> u32 {
        self[label].as_single().unwrap().clone().into_integer()
    }
}

impl<'r> BdatName<'r> for RowRef<'r> {
    fn get_name(&self) -> Option<&'r str> {
        match self.get(const_hash!("name"))?.as_single()? {
            Value::String(s) => Some(s.as_str()),
            _ => panic!("invalid name type"),
        }
    }
}
