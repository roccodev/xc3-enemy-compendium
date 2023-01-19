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

use crate::{
    proto::enemy_capnp::EnemyType,
    tables::{FromBdat, TableRow},
};

impl<'t> FromBdat<'t> for crate::proto::enemy_capnp::enemy::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) {
        self.set_fld_id(bdat.row_id.try_into().unwrap());
        let level = bdat.get(hash!("Level")).into_integer().try_into().unwrap();
        self.set_default_level(level);
        self.set_has_lv_rev(bdat.get(hash!("FlgLevBattleOff")).into_integer() == 1);
        self.set_exp_rate(bdat.get(hash!("ExpRate")).into_integer() as u16);
        self.set_gold_rate(bdat.get(hash!("GoldRate")).into_integer() as u16);
        self.set_type(
            EnemyType::try_from(bdat.get(hash!("CatMain")).into_integer() as u16).unwrap(),
        );
        let lev_plus: u16 = bdat
            .get(hash!("LevPlus"))
            .into_integer()
            .try_into()
            .unwrap();
        if lev_plus > 0 {
            self.reborrow()
                .init_extra_levels(lev_plus as u32)
                .as_slice()
                .unwrap()
                .copy_from_slice(
                    &(level + 1..=level + lev_plus)
                        .into_iter()
                        .collect::<Vec<_>>(),
                );
        }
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
        self.set_enemy_ai_head(btl_enemy_row.get(hash!("EnemyAiHead")).into_integer());
        self.set_enemy_ai_tail(btl_enemy_row.get(hash!("EnemyAiTail")).into_integer());
        self.set_rage_hp_threshold(btl_enemy_row.get(hash!("RageParam")).into_integer() as u8);
        self.set_rage_interval(btl_enemy_row.get(hash!("RageInterval")).into_integer());
        self.reborrow().init_stats().from_bdat(&btl_enemy_row);

        let arts: Vec<u32> = (0..16)
            .into_iter()
            .map(|slot| {
                btl_enemy_row
                    .get(hash!(&format!("ArtsSlot{slot}")))
                    .into_integer()
            })
            .collect();

        let effects: Vec<u32> = (0..3)
            .into_iter()
            .map(|slot| {
                btl_enemy_row
                    .get(hash!(&format!("EnhanceSlot{slot}")))
                    .into_integer()
            })
            .filter(|&n| n != 0)
            .collect();

        self.reborrow()
            .init_art_slots(arts.len() as u32)
            .as_slice()
            .unwrap()
            .copy_from_slice(&arts);

        self.reborrow()
            .init_effect_slots(effects.len() as u32)
            .as_slice()
            .unwrap()
            .copy_from_slice(&effects);
    }
}

impl<'t> FromBdat<'t> for crate::proto::enemy_capnp::enemy_stats::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) {
        self.set_hp(bdat.get(hash!("StRevHp")).into_integer());
        self.set_strength(bdat.get(hash!("StRevStr")).into_integer());
        self.set_heal_power(bdat.get(hash!("StRevHeal")).into_integer());
        self.set_dexterity(bdat.get(hash!("StRevDex")).into_integer());
        self.set_agility(bdat.get(hash!("StRevAgi")).into_integer());
        self.set_phys_def(bdat.get(hash!("StPhyDef")).into_integer() as i32);
        self.set_eth_def(bdat.get(hash!("StEthDef")).into_integer() as i32);
        self.set_crit_rate(bdat.get(hash!("StCrtc")).into_integer() as u8);
        self.set_block_rate_f(bdat.get(hash!("StGrdFront")).into_integer() as u8);
        self.set_block_rate_b(bdat.get(hash!("StGrdBack")).into_integer() as u8);
        self.set_block_rate_l(bdat.get(hash!("StGrdLeft")).into_integer() as u8);
        self.set_block_rate_r(bdat.get(hash!("StGrdRight")).into_integer() as u8);
        self.set_resist_break(bdat.get(hash!("RstBreak")).into_integer() as u16);
        self.set_resist_knock(bdat.get(hash!("RstKback")).into_integer() as u16);
        self.set_resist_blow(bdat.get(hash!("RstBlow")).into_integer() as u16);
        self.set_resist_debuff_phys(bdat.get(hash!("RstDebuffPhy")).into_integer() as u16);
        self.set_resist_debuff_eth(bdat.get(hash!("RstDebuffEth")).into_integer() as u16);
        self.set_resist_smash(bdat.get(hash!("RstSmash")).into_integer() as u16);
    }
}
