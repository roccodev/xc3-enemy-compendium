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
use std::{cmp::Ordering, collections::HashMap, fs::File, path::Path, rc::Rc};

use crate::error::Result;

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
    pub btl_enemy_drop_material: RawTable,
    pub btl_enemy_drop_appoint: RawTable,
    pub enemy_drop_params: RawTable,

    pub msg_enemy_name: RawTable,
    pub msg_npc_name: RawTable,
    pub msg_btl_arts_name: RawTable,
    pub msg_btl_arts_en_name: RawTable,
    pub msg_btl_skill_name: RawTable,
    pub msg_item_accessory: RawTable,
    pub msg_item_collection: RawTable,

    pub sp_unique_levelups: HashMap<u32, Vec<u16>>,
    item_tables: Vec<ItemTable>,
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

impl Tables {
    pub fn load<P: AsRef<Path>>(base_dir: P) -> bdat::error::Result<Rc<Self>> {
        let base_dir = base_dir.as_ref();
        // TODO buffered, also declare file list as static and get tables at the end
        let mut btl = SwitchBdatFile::new_read(File::open(base_dir.join("btl.bdat"))?)?;
        let mut fld = SwitchBdatFile::new_read(File::open(base_dir.join("fld.bdat"))?)?;
        let mut sys = SwitchBdatFile::new_read(File::open(base_dir.join("sys.bdat"))?)?;
        let mut names =
            SwitchBdatFile::new_read(File::open(base_dir.join("gb/game/system.bdat"))?)?;
        let mut btl_names =
            SwitchBdatFile::new_read(File::open(base_dir.join("gb/game/battle.bdat"))?)?;

        let mut tables = btl.get_tables()?;
        tables.append(&mut fld.get_tables()?);
        tables.append(&mut sys.get_tables()?);
        tables.append(&mut names.get_tables()?);
        tables.append(&mut btl_names.get_tables()?);

        let map: HashMap<Label, RawTable> = tables
            .into_iter()
            .map(|t| (t.name().unwrap().clone(), t))
            .collect();

        let sp_unique = &map[&const_hash!("BTL_SpUnique")];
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
            let item_table = map[&hash!(&format!("ITM_{name}"))].clone();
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

        let tables = Tables {
            fld_enemy_data: map[&const_hash!("FLD_EnemyData")].clone(),
            fld_npc_list: map[&const_hash!("FLD_NpcList")].clone(),
            fld_npc_resource: map[&const_hash!("FLD_NpcResource")].clone(),
            btl_enemy: map[&const_hash!("BTL_Enemy")].clone(),
            btl_enhance: map[&const_hash!("BTL_Enhance")].clone(),
            btl_enhance_eff: map[&const_hash!("BTL_EnhanceEff")].clone(),
            btl_arts_en: map[&const_hash!("BTL_Arts_En")].clone(),
            btl_arts_pc: map[&const_hash!("BTL_Arts_PC")].clone(),
            btl_skill_pc: map[&const_hash!("BTL_Skill_PC")].clone(),
            btl_stance: map[&const_hash!("BTL_Stance")].clone(),
            btl_enemy_ai: map[&const_hash!("BTL_EnemyAi")].clone(),
            btl_en_param_table: map[&const_hash!("BTL_EnParamTable")].clone(),
            btl_grow: map[&const_hash!("BTL_Grow")].clone(),
            btl_enemy_drop_normal: map[&const_hash!("BTL_EnemyDrop_Normal")].clone(),
            btl_enemy_drop_material: map[&const_hash!("BTL_EnemyDrop_Material")].clone(),
            btl_enemy_drop_appoint: map[&const_hash!("BTL_EnemyDrop_Appoint")].clone(),
            enemy_drop_params: map[&Label::Hash(0x152F4D70)].clone(),

            msg_enemy_name: map[&const_hash!("msg_enemy_name")].clone(),
            msg_npc_name: map[&const_hash!("msg_npc_name")].clone(),
            msg_btl_arts_name: map[&const_hash!("msg_btl_arts_name")].clone(),
            msg_btl_arts_en_name: map[&const_hash!("msg_btl_arts_en_name")].clone(),
            msg_btl_skill_name: map[&const_hash!("msg_btl_skill_name")].clone(),
            msg_item_accessory: map[&const_hash!("msg_item_accessory")].clone(),
            msg_item_collection: map[&const_hash!("msg_item_collection")].clone(),

            sp_unique_levelups,
            item_tables,
        };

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
}

impl<'t> TableRow<'t> {
    pub fn new(tables: &TablesPtr, row: RowRef<'t>) -> Self {
        // TODO get idx from RowRef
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
