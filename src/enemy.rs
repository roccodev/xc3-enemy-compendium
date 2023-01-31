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

use bdat::Label;

use crate::{
    drops,
    error::{Error, Result},
    tables::{BdatName, FromBdat, TableRow},
};

use proto::enemy_capnp::EnemyType;

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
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
        let mut extra_levels = bdat
            .tables
            .sp_unique_levelups
            .get(&(bdat.row_id as u32))
            .iter()
            .flat_map(|v| v.into_iter().copied())
            .chain((1..=lev_plus).into_iter())
            .map(|diff| level + diff)
            .collect::<Vec<_>>();
        if !extra_levels.is_empty() {
            extra_levels.sort();
            self.reborrow()
                .init_extra_levels(extra_levels.len() as u32)
                .as_slice()
                .unwrap()
                .copy_from_slice(&extra_levels);
        }

        self.set_name(get_enemy_name(bdat).ok_or(Error::NoNameFound)?);

        {
            let mut soulhacker = self.reborrow().init_soulhacker();
            if let Some(art) = crate::arts::get_pc_art_name(
                &bdat.tables,
                bdat.get(hash!("GetEnArts")).into_integer(),
            ) {
                soulhacker.set_art(art);
            } else if let Some(skill) = crate::arts::get_pc_skill_name(
                &bdat.tables,
                bdat.get(hash!("GetEnSkill")).into_integer(),
            ) {
                soulhacker.set_skill(skill);
            } else {
                soulhacker.set_none(());
            }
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
        self.reborrow().init_stats().from_bdat(&btl_enemy_row)?;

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

        let family = btl_enemy_row.get(hash!("EnemyFamily")).into_integer();
        let levels = std::iter::once(level)
            .chain(extra_levels.into_iter())
            .collect::<Vec<_>>();
        drops::write_drop_tables(
            self.reborrow().init_drop_tables(),
            bdat,
            &levels,
            family.try_into().unwrap(),
        );

        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy_stats::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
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
        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy_base_stats::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
        self.set_base_hp_max(bdat.get(hash!("HpMaxBase")).into_integer());
        self.set_base_strength(bdat.get(hash!("StrengthBase")).into_integer());
        self.set_base_heal_pow(bdat.get(hash!("PowHealBase")).into_integer());
        self.set_base_dex(bdat.get(hash!("DexBase")).into_integer());
        self.set_base_agi(bdat.get(hash!("AgilityBase")).into_integer());
        Ok(())
    }
}

pub fn get_enemy_name<'t>(row: &'t TableRow<'t>) -> Option<&'t str> {
    // Enemies either have a MsgName or a NPCName (or neither). MsgName is a pointer
    // to the `msg_enemy_name` table, while NPCName is the hash ID of a NPC in the
    // `FLD_NpcList` table. To get the name from there, we read `FLD_NpcResource`,
    // which finally points to `msg_npc_name`.
    let name_idx = row.get(hash!("MsgName")).into_integer();
    if name_idx != 0 {
        let name = row.tables.msg_enemy_name.get_row(name_idx as usize)?;
        return Some(name.get_name()?);
    }

    let npc_id = row.get(hash!("NPCName")).into_integer();
    if npc_id == 0 {
        return None;
    }
    let res_idx = row.tables.fld_npc_list.get_row_by_hash(npc_id)?[Label::Hash(0x7F0A3296)]
        .as_single()?
        .clone()
        .into_integer();
    if res_idx == 0 {
        return None;
    }

    let name_id = row.tables.fld_npc_resource.get_row(res_idx as usize)?[hash!("Name")]
        .as_single()?
        .clone()
        .into_integer();
    if name_id == 0 {
        return None;
    }

    row.tables
        .msg_npc_name
        .get_row_by_hash(name_id)
        .and_then(|name| name.get_name())
}
