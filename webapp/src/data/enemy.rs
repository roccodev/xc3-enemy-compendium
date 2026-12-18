use std::{borrow::Cow, collections::HashMap};

use super::{ArtAccessor, ArtLink, DataStorage, EnemyAccessor, EnemyLink, RefLink};
use crate::error::{Error, Result};
use proto::{arts_capnp::enemy_art::Which, drops_capnp::ConditionType, enemy_capnp};

pub struct EnemyLevelStats {
    pub max_hp: i32,
    pub strength: i32,
    pub heal_pow: i32,
    pub dexterity: i32,
    pub agility: i32,
}

#[derive(Default)]
pub struct AiProfile<'b> {
    pub min_level: u16,
    pub max_hp: u16,
    pub enraged: bool,
    pub nearby_enemy: Option<EnemyLink<'b>>,
    pub used_art: Option<ArtLink<'b>>,
    pub enemy_count: u32,
    pub battle_time: u32,
    pub condition: Option<ConditionType>,
    pub arts: Vec<ArtLink<'b>>,
    pub fld_cond: u32,
}

pub trait StatsAccessor {
    fn calc_stats(&self, data_storage: &DataStorage, level: u32, dlc4: bool) -> EnemyLevelStats;
}

pub trait ArtsProfileAccessor<'b> {
    fn get_art_profiles(&'b self) -> Vec<AiProfile<'b>>;
}

impl<'b> EnemyAccessor<'b> for DataStorage<'b> {
    type Data = enemy_capnp::enemy::Reader<'b>;

    fn get_enemy_data(&'b self, id: u32) -> Result<Self::Data> {
        self.get()
            .get_enemies()
            .unwrap()
            .try_get(id - 1)
            .ok_or(Error::NotFound)
    }

    fn get_enemy_link(&'b self, id: u32) -> EnemyLink<'b> {
        EnemyLink(RefLink {
            id,
            name: match self.get_enemy_data(id) {
                Ok(enemy) => Cow::Borrowed(enemy.get_name().unwrap().to_str().unwrap()),
                _ => Cow::Owned(format!("Unknown Enemy #{id}")),
            },
        })
    }
}

impl<'b> StatsAccessor for enemy_capnp::enemy::Reader<'b> {
    fn calc_stats(&self, data_storage: &DataStorage, level: u32, dlc4: bool) -> EnemyLevelStats {
        let base_stats = data_storage.get().get_level_base_stats().unwrap();
        let base_stats = if dlc4 && 199 + level < base_stats.len() {
            // FR uses levels 201-300 (FR 1-100)
            base_stats.get(199 + level)
        } else {
            base_stats.get(level - 1)
        };
        let revs = self.get_stats().unwrap();
        let calc = |base, rev| (base as f32 * rev as f32 / 100.0) as i32;
        EnemyLevelStats {
            max_hp: calc(base_stats.get_base_hp_max(), revs.get_hp()),
            strength: calc(base_stats.get_base_strength(), revs.get_strength()),
            heal_pow: calc(base_stats.get_base_heal_pow(), revs.get_heal_power()),
            dexterity: calc(base_stats.get_base_dex(), revs.get_dexterity()),
            agility: calc(base_stats.get_base_agi(), revs.get_agility()),
        }
    }
}

impl<'b> ArtsProfileAccessor<'b> for enemy_capnp::enemy::Reader<'b> {
    fn get_art_profiles(&'b self) -> Vec<AiProfile<'b>> {
        let storage = crate::get_data_storage();
        let ai_profiles = storage.get().get_ai_profiles().unwrap();
        let arts = self
            .get_art_slots()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, i)| *i != 0)
            .map(|(idx, id)| (idx, storage.get_art_link(id)))
            .collect::<HashMap<_, _>>();
        let (ai_head, ai_tail) = (self.get_enemy_ai_head(), self.get_enemy_ai_tail());
        if ai_head * ai_tail == 0 {
            // Default profile with all arts enabled
            return vec![AiProfile {
                arts: arts.into_values().collect(),
                ..Default::default()
            }];
        }
        (ai_head - 1..ai_tail)
            .map(|ai_idx| {
                let ai_profile = ai_profiles.get(ai_idx);
                let enabled_arts = ai_profile.get_enabled_arts();
                let arts = arts
                    .iter()
                    .filter(|(idx, _)| enabled_arts & (1 << **idx) != 0)
                    .map(|(_, art)| art.clone())
                    .collect();
                AiProfile {
                    min_level: ai_profile.get_min_level(),
                    max_hp: ai_profile.get_hp_threshold() as u16,
                    enraged: ai_profile.get_enraged(),
                    nearby_enemy: (ai_profile.get_nearby_enemy() != 0)
                        .then(|| storage.get_enemy_link(ai_profile.get_nearby_enemy())),
                    used_art: (ai_profile.get_art_used() != 0)
                        .then(|| storage.get_art_link(ai_profile.get_art_used())),
                    enemy_count: ai_profile.get_number_of_enemies(),
                    battle_time: ai_profile.get_time_elapsed(),
                    fld_cond: ai_profile.get_fld_cond(),
                    condition: None,
                    arts,
                }
            })
            .collect()
    }
}
