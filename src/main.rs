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

use std::fs::File;

use tables::{FromBdat, TableRow, Tables};

macro_rules! hash {
    ($name:expr) => {
        ::bdat::Label::Hash(::bdat::hash::murmur3_str($name))
    };
}

mod ai;
pub(crate) mod arts;
pub(crate) mod enemy;
pub(crate) mod error;
#[allow(dead_code)]
pub(crate) mod proto;
mod tables;

fn main() {
    let bdats = Tables::load(&std::env::args().nth(1).unwrap()).unwrap();
    let mut builder = capnp::message::Builder::new_default();
    let mut package = builder.init_root::<proto::main_capnp::package::Builder>();

    let enemy_len = bdats.fld_enemy_data.row_count();
    let mut enemies = package
        .reborrow()
        .init_enemies(enemy_len.try_into().unwrap());
    for idx in 0..bdats.fld_enemy_data.row_count() {
        let idx = idx + 1;
        let row = TableRow {
            tables: bdats.clone(),
            row_id: idx,
            row: bdats.fld_enemy_data.row(idx),
        };
        match enemies
            .reborrow()
            .try_get(idx as u32 - 1)
            .unwrap()
            .from_bdat(&row)
        {
            _ => {}
        }
    }

    let arts_len = bdats.btl_arts_en.row_count();
    let mut arts = package.reborrow().init_arts(arts_len.try_into().unwrap());
    for idx in 0..bdats.btl_arts_en.row_count() {
        let idx = idx + 1;
        let row = TableRow {
            tables: bdats.clone(),
            row_id: idx,
            row: bdats.btl_arts_en.row(idx),
        };
        match arts
            .reborrow()
            .try_get(idx as u32 - 1)
            .unwrap()
            .from_bdat(&row)
        {
            _ => {}
        }
    }

    let ai_len = bdats.btl_enemy_ai.row_count();
    let mut ai_profiles = package.init_ai_profiles(ai_len.try_into().unwrap());
    for idx in 0..bdats.btl_enemy_ai.row_count() {
        let idx = idx + 1;
        let row = TableRow {
            tables: bdats.clone(),
            row_id: idx,
            row: bdats.btl_enemy_ai.row(idx),
        };
        match ai_profiles
            .reborrow()
            .try_get(idx as u32 - 1)
            .unwrap()
            .from_bdat(&row)
        {
            _ => {}
        }
    }

    //let mut enemy_map = package.init_enemy_map().init_entries(enemy_len);
    //enemy_map.try_get(0).unwrap().from_bdat(bdat);

    capnp::serialize_packed::write_message(File::create("/tmp/bdat-test").unwrap(), &builder)
        .unwrap();
}
