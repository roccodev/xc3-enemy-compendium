use super::{DataStorage, EnemyAccessor};
use crate::error::{Error, Result};
use proto::enemy_capnp;

pub struct EnemyLevelStats {
    pub max_hp: i32,
    pub strength: i32,
    pub heal_pow: i32,
    pub dexterity: i32,
    pub agility: i32,
}

pub trait StatsAccessor {
    fn calc_stats(&self, data_storage: &DataStorage, level: u32) -> EnemyLevelStats;
}

impl<'b> EnemyAccessor<'b> for DataStorage<'b> {
    type Data = enemy_capnp::enemy::Reader<'b>;

    fn get_enemy_data(&'b self, id: u32) -> Result<Self::Data> {
        self.get()
            .get_enemies()
            .unwrap()
            .try_get(id)
            .ok_or(Error::NotFound)
    }
}

impl<'b> StatsAccessor for enemy_capnp::enemy::Reader<'b> {
    fn calc_stats(&self, data_storage: &DataStorage, level: u32) -> EnemyLevelStats {
        let base_stats = data_storage
            .get()
            .get_level_base_stats()
            .unwrap()
            .get(level - 1);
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
