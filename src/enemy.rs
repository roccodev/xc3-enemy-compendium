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

use std::collections::{HashMap, HashSet};

use bdat::Label;
use proto::capnp::struct_list;
use proto::enemy_capnp::enemy_location::Reader;
use proto::enemy_capnp::{enemy_location, EnemyType, EnemyWeaknessDlc4};
use proto::main_capnp::package::Builder;

use crate::tables::BdatInt;
use crate::{
    drops,
    error::{Error, Result},
    tables::{BdatName, FromBdat, TableRow},
};

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
        let fld_id = bdat.row_id.try_into().unwrap();
        self.set_fld_id(fld_id);
        let level = bdat
            .get(const_hash!("Level"))
            .into_integer()
            .try_into()
            .unwrap();
        self.set_default_level(level);
        self.set_has_lv_rev(bdat.get(const_hash!("FlgLevBattleOff")).into_integer() == 1);
        self.set_exp_rate(bdat.get(const_hash!("ExpRate")).into_integer() as u16);
        self.set_gold_rate(bdat.get(const_hash!("GoldRate")).into_integer() as u16);
        self.set_type(
            EnemyType::try_from(bdat.get(const_hash!("CatMain")).into_integer() as u16).unwrap(),
        );

        let btl_enemy_id = bdat.get(const_hash!("IdBattleEnemy")).into_integer() as usize;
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
        self.set_enemy_ai_head(btl_enemy_row.get(const_hash!("EnemyAiHead")).into_integer());
        self.set_enemy_ai_tail(btl_enemy_row.get(const_hash!("EnemyAiTail")).into_integer());
        self.set_rage_hp_threshold(btl_enemy_row.get(const_hash!("RageParam")).into_integer() as u8);
        self.set_rage_interval(
            btl_enemy_row
                .get(const_hash!("RageInterval"))
                .into_integer(),
        );
        self.set_rage_stance(btl_enemy_row.get(const_hash!("RageStance")).into_integer());

        let lev_plus: u16 = bdat
            .get(const_hash!("LevPlus"))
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

        let locations = bdat
            .tables
            .enemy_locations
            .get(&fld_id)
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();

        let weakness = EnemyWeaknessDlc4::try_from(
            btl_enemy_row.get(Label::Hash(0x48D2872C)).into_integer() as u16,
        )
        .unwrap();

        let dlc4 = weakness != EnemyWeaknessDlc4::None
            || locations.iter().any(|loc| (79..=82).contains(&loc.map_id));
        if dlc4 {
            self.set_is_dlc4(true);
        } else {
            self.set_is_dlc4(false);
        }

        let mut builder = self.reborrow().init_locations(locations.len() as u32);
        let mut levels_to_add = vec![];
        for (i, loc) in locations.into_iter().enumerate() {
            let mut builder = builder.reborrow().get(i as u32);
            builder.set_map(&loc.region_name.as_ref().unwrap());
            if let Some(loc_name) = loc.location_name.as_ref() {
                builder.set_location(&loc_name);
            }
            if let Some(img_coords) = bdat
                .tables
                .map_images
                .get_image_coords(loc.map_id, loc.coords)
            {
                builder.set_x(img_coords.x);
                builder.set_z(img_coords.z);
                builder.set_img_file(&img_coords.file_name);
            }
            builder.set_elite(loc.elite);

            if loc.level_correction != 0 {
                levels_to_add.push(level.wrapping_add_signed(loc.level_correction));
                for level in &extra_levels {
                    levels_to_add.push(level.wrapping_add_signed(loc.level_correction));
                }
            }
        }
        extra_levels.append(&mut levels_to_add);

        if !extra_levels.is_empty() {
            extra_levels.sort();
            extra_levels.dedup();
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
                bdat.get(const_hash!("GetEnArts")).into_integer(),
            ) {
                soulhacker.set_art(art);
            } else if let Some(skill) = crate::arts::get_pc_skill_name(
                &bdat.tables,
                bdat.get(const_hash!("GetEnSkill")).into_integer(),
            ) {
                soulhacker.set_skill(skill);
            } else {
                soulhacker.set_none(());
            }
        }

        self.set_weakness(weakness);
        self.reborrow().init_stats().from_bdat(&btl_enemy_row)?;

        let auto_attacks: Vec<u32> = (0..=2)
            .map(|slot| {
                btl_enemy_row
                    .get(hash!(&format!("AutoSlot{slot}")))
                    .into_integer()
            })
            .collect();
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
            .init_auto_attack_slots(auto_attacks.len() as u32)
            .as_slice()
            .unwrap()
            .copy_from_slice(&auto_attacks);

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

        let family = btl_enemy_row.get(const_hash!("EnemyFamily")).into_integer();
        let levels = std::iter::once(level)
            .chain(extra_levels.into_iter())
            .collect::<Vec<_>>();
        drops::write_drop_tables(
            self.reborrow().init_drop_tables(),
            bdat,
            &levels,
            family.try_into().unwrap(),
            dlc4,
        );

        let move_table = &bdat.tables.fld_en_move;
        let move_row = move_table.row(
            bdat.get(const_hash!("IdMove"))
                .into_integer()
                .try_into()
                .unwrap(),
        );

        self.set_has_lv_attack(bdat.row.get_int(const_hash!("FlgLevAttack")) != 0);
        self.set_has_sight_sense(move_row.get_int(Label::Hash(0x0116D6DA)) != 0);
        self.set_has_distance_sense(move_row.get_int(Label::Hash(0x42FEBB25)) != 0);
        self.set_sight_sense_max_dist(
            move_row
                .get_int(Label::Hash(0xB720CB09))
                .try_into()
                .unwrap(),
        );
        self.set_sight_sense_angle(
            move_row
                .get_int(Label::Hash(0x3DE87A56))
                .try_into()
                .unwrap(),
        );
        self.set_distance_sense(
            move_row
                .get_int(Label::Hash(0xCE325FF9))
                .try_into()
                .unwrap(),
        );

        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy_stats::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
        self.set_hp(bdat.get(const_hash!("StRevHp")).into_integer());
        self.set_strength(bdat.get(const_hash!("StRevStr")).into_integer());
        self.set_heal_power(bdat.get(const_hash!("StRevHeal")).into_integer());
        self.set_dexterity(bdat.get(const_hash!("StRevDex")).into_integer());
        self.set_agility(bdat.get(const_hash!("StRevAgi")).into_integer());
        self.set_phys_def(bdat.get(const_hash!("StPhyDef")).into_integer() as i32);
        self.set_eth_def(bdat.get(const_hash!("StEthDef")).into_integer() as i32);
        self.set_crit_rate(bdat.get(const_hash!("StCrtc")).into_integer() as u8);
        self.set_block_rate_f(bdat.get(const_hash!("StGrdFront")).into_integer() as u8);
        self.set_block_rate_b(bdat.get(const_hash!("StGrdBack")).into_integer() as u8);
        self.set_block_rate_l(bdat.get(const_hash!("StGrdLeft")).into_integer() as u8);
        self.set_block_rate_r(bdat.get(const_hash!("StGrdRight")).into_integer() as u8);
        self.set_resist_break(bdat.get(const_hash!("RstBreak")).into_integer() as u16);
        self.set_resist_knock(bdat.get(const_hash!("RstKback")).into_integer() as u16);
        self.set_resist_blow(bdat.get(const_hash!("RstBlow")).into_integer() as u16);
        self.set_resist_debuff_phys(bdat.get(const_hash!("RstDebuffPhy")).into_integer() as u16);
        self.set_resist_debuff_eth(bdat.get(const_hash!("RstDebuffEth")).into_integer() as u16);
        self.set_resist_smash(bdat.get(const_hash!("RstSmash")).into_integer() as u16);
        Ok(())
    }
}

impl<'t> FromBdat<'t> for proto::enemy_capnp::enemy_base_stats::Builder<'_> {
    fn from_bdat(&mut self, bdat: &TableRow) -> Result<()> {
        self.set_base_hp_max(bdat.get(const_hash!("HpMaxBase")).into_integer());
        self.set_base_strength(bdat.get(const_hash!("StrengthBase")).into_integer());
        self.set_base_heal_pow(bdat.get(const_hash!("PowHealBase")).into_integer());
        self.set_base_dex(bdat.get(const_hash!("DexBase")).into_integer());
        self.set_base_agi(bdat.get(const_hash!("AgilityBase")).into_integer());
        Ok(())
    }
}

pub fn get_enemy_name<'t>(row: &'t TableRow<'t>) -> Option<&'t str> {
    // Enemies either have a MsgName or a NPCName (or neither). MsgName is a pointer
    // to the `msg_enemy_name` table, while NPCName is the hash ID of a NPC in the
    // `FLD_NpcList` table. To get the name from there, we read `FLD_NpcResource`,
    // which finally points to `msg_npc_name`.
    let name_idx = row.get(const_hash!("MsgName")).into_integer();
    if name_idx != 0 {
        let name = row.tables.msg_enemy_name.get_row(name_idx as usize)?;
        return Some(name.get_name()?);
    }

    let npc_id = row.get(const_hash!("NPCName")).into_integer();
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

    let name_id = row.tables.fld_npc_resource.get_row(res_idx as usize)?[const_hash!("Name")]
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

pub fn update_refs(package: &mut Builder) {
    let reader = package.reborrow_as_reader();
    let mut summons_to_ref: HashMap<u32, HashSet<(u32, bool)>> = HashMap::default();
    for enemy in reader.get_enemies().unwrap().iter() {
        for art in enemy.get_art_slots().unwrap().iter() {
            if art == 0 {
                continue;
            }
            let summons = match reader
                .get_arts()
                .unwrap()
                .try_get(art - 1)
                .and_then(|art| art.get_summons().ok())
            {
                Some(summons) => summons,
                None => continue,
            };
            for target in summons {
                summons_to_ref
                    .entry(target)
                    .or_default()
                    .insert((enemy.get_fld_id(), enemy.get_is_dlc4()));
            }
        }
    }
    // Update summon relations based on arts. If the summoner is from DLC4, also set DLC4 flag
    // for the summoned enemy
    let mut enemy_builder = package.reborrow().get_enemies().unwrap();
    for (target, sources) in summons_to_ref {
        let dlc4 = sources.iter().any(|(_, dlc4)| *dlc4);
        let mut builder = enemy_builder.reborrow().get(target - 1);
        let orig_dlc4 = builder.reborrow_as_reader().get_is_dlc4();
        builder.set_is_dlc4(orig_dlc4 || dlc4);
        let mut summoned_by = builder.reborrow().init_summoned_by(sources.len() as u32);
        for (i, src) in sources.iter().enumerate() {
            summoned_by.set(i as u32, src.0);
        }
    }
}
