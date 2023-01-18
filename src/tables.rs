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
use std::{collections::HashMap, fs::File, path::Path, rc::Rc};

type TablesPtr = Rc<Tables>;

pub struct Tables {
    pub fld_enemy_data: RawTable,
    pub btl_enemy: RawTable,
    pub btl_enhance: RawTable,
    pub btl_enhance_eff: RawTable,
    pub btl_arts_en: RawTable,
    pub btl_stance: RawTable,
    pub btl_enemy_ai: RawTable,
}

pub struct TableRow<'t> {
    pub tables: TablesPtr,
    pub row: RowRef<'t>,
    pub row_id: usize,
}

pub trait FromBdat<'t> {
    fn from_bdat(&mut self, bdat: &TableRow);
}

impl Tables {
    pub fn load<P: AsRef<Path>>(base_dir: P) -> bdat::error::Result<Rc<Self>> {
        let base_dir = base_dir.as_ref();
        // TODO buffered, also declare file list as static and get tables at the end
        let mut btl = SwitchBdatFile::new_read(File::open(base_dir.join("btl.bdat"))?)?;
        let mut fld = SwitchBdatFile::new_read(File::open(base_dir.join("fld.bdat"))?)?;

        let mut tables = btl.get_tables()?;
        tables.append(&mut fld.get_tables()?);

        let mut map: HashMap<Label, RawTable> = tables
            .into_iter()
            .map(|t| (t.name().unwrap().clone(), t))
            .collect();

        let tables = Tables {
            fld_enemy_data: map[&hash!("FLD_EnemyData")].clone(),
            btl_enemy: map[&hash!("BTL_Enemy")].clone(),
            btl_enhance: map[&hash!("BTL_Enhance")].clone(),
            btl_enhance_eff: map[&hash!("BTL_EnhanceEff")].clone(),
            btl_arts_en: map[&hash!("BTL_Arts_En")].clone(),
            btl_stance: map[&hash!("BTL_Stance")].clone(),
            btl_enemy_ai: map[&hash!("BTL_EnemyAi")].clone(),
        };

        Ok(Rc::new(tables))
    }
}

impl<'t> TableRow<'t> {
    pub fn get(&self, label: Label) -> Value {
        self.row[label].as_single().unwrap().clone()
    }
}
