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

use crate::tables::{FromBdat, TableRow};

impl<'t> FromBdat<'t> for crate::proto::enemy_capnp::enemy::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) {
        self.set_fld_id(bdat.row_id.try_into().unwrap());
        self.set_default_level(bdat.get(hash!("Level")).into_integer().try_into().unwrap());
        let lev_plus: u16 = bdat
            .get(hash!("LevPlus"))
            .into_integer()
            .try_into()
            .unwrap();
        // TODO: self.set_extra_levels(value)
        let btl_enemy_id = bdat.get(hash!("IdBattleEnemy")).into_integer() as usize;
        let btl_enemy_row = bdat
            .tables
            .btl_enemy
            .get_row(btl_enemy_id)
            .expect("no BTL_Enemy xref");
        let btl_enemy_row = TableRow {
            row: btl_enemy_row,
            tables: bdat.tables.clone(),
            row_id: btl_enemy_id,
        };
        self.set_btl_id(btl_enemy_id as u32);
        self.set_enemy_ai_head(
            btl_enemy_row
                .get(hash!("EnemyAiHead"))
                .into_integer()
                .into(),
        );
        self.set_enemy_ai_tail(
            btl_enemy_row
                .get(hash!("EnemyAiTail"))
                .into_integer()
                .into(),
        );
    }
}
