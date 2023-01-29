use super::{DataStorage, EnemyAccessor};
use crate::error::{Error, Result};
use proto::enemy_capnp;

pub struct EnemyStats {}

pub trait StatsAccessor {
    fn calc_stats(&self) -> EnemyStats;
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
