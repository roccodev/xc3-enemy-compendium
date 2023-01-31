use std::fmt::Display;

use proto::{
    drops_capnp::{self, ItemType, Rarity},
    enemy_capnp,
};

use crate::error::{Error, Result};

use super::DropTableAccessor;

impl<'b> DropTableAccessor<'b> for enemy_capnp::enemy::Reader<'b> {
    type Data = drops_capnp::drop_table::Reader<'b>;

    fn get_drop_table(&'b self, level: u16) -> Result<Self::Data> {
        let tables = self.get_drop_tables().unwrap().get_tables().unwrap();
        for table in tables {
            if table.get_level() == level {
                return Ok(table.get_table().unwrap());
            }
        }
        Err(Error::NotFound)
    }
}
