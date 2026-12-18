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

use bdat::{
    modern::{ModernRowRef, ModernTable},
    BdatFile, Label, Value,
};
use proto::drops_capnp::Rarity;
use std::{cmp::Ordering, collections::HashMap, path::Path, rc::Rc};

use crate::{
    error::Result,
    map::{images::MapImageList, EnemyLocation, MapList},
};

pub type TablesPtr = Rc<Tables>;

pub type BdatTable = ModernTable<'static>;
pub type BdatRowRef<'r> = ModernRowRef<'r, 'static>;

struct ItemTable {
    min_id: u32,
    item_table: BdatTable,
    msg_table: Option<BdatTable>,
}

pub struct Tables {
    pub fld_enemy_data: BdatTable,
    pub fld_npc_list: BdatTable,
    pub fld_npc_resource: BdatTable,
    pub fld_condition_list: BdatTable,
    pub btl_enemy: BdatTable,
    pub btl_enhance: BdatTable,
    pub btl_enhance_eff: BdatTable,
    pub btl_arts_pc: BdatTable,
    pub btl_skill_pc: BdatTable,
    pub btl_arts_en: BdatTable,
    pub btl_stance: BdatTable,
    pub btl_enemy_ai: BdatTable,
    pub btl_en_param_table: BdatTable,
    pub btl_grow: BdatTable,
    pub btl_enemy_drop_normal: BdatTable,
    pub btl_enemy_drop_normal_dlc4: Option<BdatTable>,
    pub btl_enemy_drop_material: BdatTable,
    pub btl_enemy_drop_material_dlc4: Option<BdatTable>,
    pub btl_enemy_drop_appoint: BdatTable,
    pub enemy_drop_params: BdatTable,
    pub mnu_map_info: BdatTable,
    sys_gimmick_location: BdatTable,
    pub sys_map_list: BdatTable,
    pub rsc_map_file: BdatTable,
    pub btl_chsu_enemy_table: Option<BdatTable>,
    pub btl_en_summon: BdatTable,
    pub btl_buff_debuff: BdatTable,
    pub fld_en_move: BdatTable,

    pub msg_enemy_name: BdatTable,
    pub msg_npc_name: BdatTable,
    pub msg_btl_arts_name: BdatTable,
    pub msg_btl_arts_en_name: BdatTable,
    pub msg_btl_skill_name: BdatTable,
    pub msg_item_accessory: BdatTable,
    pub msg_item_collection: BdatTable,
    pub msg_location_name: BdatTable,
    pub msg_btl_enhance_cap: BdatTable,
    pub msg_btl_enhance_name: BdatTable,
    pub msg_btl_buffdebuff_name: BdatTable,

    pub sp_unique_levelups: HashMap<u32, Vec<u16>>,
    item_tables: Vec<ItemTable>,
    pub map_list: MapList,
    pub gimmick_enemies: HashMap<u32, Vec<u32>>,
    pub enemy_locations: HashMap<u32, Vec<EnemyLocation>>,
    pub map_images: MapImageList,
}

pub struct TableRow<'t> {
    pub tables: TablesPtr,
    pub row: BdatRowRef<'t>,
    pub row_id: usize,
}

pub trait FromBdat<'t> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()>;
}

pub trait BdatName {
    fn get_name(&self) -> Option<String>;
}

pub trait BdatInt {
    fn get_int(&self, label: Label<'_>) -> u32;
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

fn append_modern_tables(path: &Path, tables: &mut Vec<BdatTable>) -> bdat::BdatResult<()> {
    let bytes = std::fs::read(path)?;
    let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let mut bdat = bdat::modern::from_bytes::<bdat::SwitchEndian>(bytes)?;
    tables.append(&mut bdat.get_tables()?);
    Ok(())
}

impl Tables {
    pub fn load(
        game_dir: &[String],
        dist_dir: impl AsRef<Path>,
        rebuild_images: bool,
    ) -> bdat::BdatResult<Rc<Self>> {
        let mut tables = vec![];

        for dir in game_dir {
            let base_dir = Path::new(dir).join("bdat");
            for path in BDAT_FILES {
                append_modern_tables(&base_dir.join(format!("{path}.bdat")), &mut tables)?;
            }
            // DLC optional files
            for path in BDAT_DLC_FILES {
                let path = base_dir.join(format!("{path}.bdat"));
                if !path.exists() {
                    continue;
                }
                append_modern_tables(&path, &mut tables)?;
            }
        }

        let mut map: HashMap<Label<'static>, BdatTable> = tables
            .into_iter()
            .map(|t| {
                let name = match t.name() {
                    Label::Hash(hash) => Label::Hash(*hash),
                    _ => unreachable!("modern XC3 table names must be hashed"),
                };
                (name, t)
            })
            .collect();

        let sp_unique = &map.remove(&const_hash!("BTL_SpUnique")).unwrap();
        let sp_unique_levelups = sp_unique
            .rows()
            .map(|row| {
                let enemy_id = row.get(const_hash!("SpUniqueEnemy")).get_as::<u16>() as u32;
                (
                    enemy_id,
                    (1..=10)
                        .map(|i| row.get(hash!(&format!("AddLv{i:02}"))).get_as::<u8>() as u16)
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

    pub fn get_item_info(&self, id: u32) -> Option<(String, Rarity)> {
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
        let item_row = table.item_table.get_row(id)?;
        let name_idx = item_row.get_int(const_hash!("Name"));
        let item_name = table.msg_table.as_ref()?.get_row(name_idx)?.get_name()?;
        let rarity = Rarity::try_from(item_row.get_int(const_hash!("Rarity")) as u16).unwrap();
        Some((item_name, rarity))
    }

    pub fn get_gimmick_location_table(&self) -> &BdatTable {
        &self.sys_gimmick_location
    }
}

impl<'t> TableRow<'t> {
    pub fn new(tables: &TablesPtr, row: BdatRowRef<'t>) -> Self {
        Self {
            tables: tables.clone(),
            row_id: row.id() as usize,
            row,
        }
    }

    pub fn get(&self, label: Label<'_>) -> &Value<'static> {
        self.row.get(label)
    }
}

impl<'r> BdatInt for BdatRowRef<'r> {
    fn get_int(&self, label: Label<'_>) -> u32 {
        self.get(label).to_integer()
    }
}

impl<'r> BdatName for BdatRowRef<'r> {
    fn get_name(&self) -> Option<String> {
        Some(self.get(const_hash!("name")).get_as::<&str>().to_owned())
    }
}
