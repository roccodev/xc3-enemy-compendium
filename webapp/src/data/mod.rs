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

use std::borrow::Borrow;
use std::sync::{Arc, LockResult, Mutex, MutexGuard};
use std::thread::LocalKey;

use once_cell::sync::OnceCell;
use proto::capnp;
use proto::capnp::serialize::{NoAllocSliceSegments, OwnedSegments};
use proto::main_capnp::package;

use crate::error::Result;

mod enemy;

type PackageReader<'b> = capnp::message::TypedReader<NoAllocSliceSegments<'b>, package::Owned>;

pub struct DataStorage<'b> {
    reader: PackageReader<'b>,
}

pub trait EnemyAccessor<'b> {
    type Data;

    fn get_enemy_data(&'b self, id: u32) -> Result<Self::Data>;
}

pub trait ArtAccessor {
    type Data;

    fn get_art_data(&self, id: u32) -> Result<Self::Data>;
}

impl<'b> DataStorage<'b> {
    pub fn from_bytes(bytes: &'b [u8]) -> Self {
        let mut slice: &[u8] = bytes.borrow();
        let reader =
            capnp::serialize::read_message_from_flat_slice_no_alloc(&mut slice, Default::default())
                .unwrap();
        Self {
            reader: reader.into_typed(),
        }
    }

    pub fn get(&'b self) -> package::Reader<'b> {
        self.reader.get().unwrap()
    }
}
