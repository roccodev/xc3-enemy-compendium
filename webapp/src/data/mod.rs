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

use std::borrow::{Borrow, Cow};

use crate::component;
use crate::data::arts::ArtIconData;
use crate::route::Routes;
use proto::capnp;
use proto::capnp::message::ReaderOptions;
use proto::capnp::serialize::NoAllocSliceSegments;
use proto::main_capnp::package;
use web_sys::MouseEvent;
use yew::Callback;
use yew::{html, Html};
use yew_router::components::Link;

use crate::error::Result;

pub mod arts;
mod drops;
mod effects;
pub mod enemy;

type PackageReader<'b> = capnp::message::TypedReader<NoAllocSliceSegments<'b>, package::Owned>;

pub struct DataStorage<'b> {
    reader: PackageReader<'b>,
}

#[derive(Clone)]
pub struct RefLink<'b> {
    pub name: Cow<'b, str>,
    pub id: u32,
}

#[derive(Clone)]
pub struct ArtLink<'b> {
    pub art: RefLink<'b>,
    pub icon_data: ArtIconData,
}

#[derive(Clone)]
pub struct EnemyLink<'b>(pub RefLink<'b>);

pub trait EnemyAccessor<'b> {
    type Data;

    fn get_enemy_data(&'b self, id: u32) -> Result<Self::Data>;
    fn get_enemy_link(&'b self, id: u32) -> EnemyLink<'b>;
}

pub trait ArtAccessor<'b> {
    type Data;

    fn get_art_data(&'b self, id: u32) -> Result<Self::Data>;
    fn get_art_link(&'b self, id: u32) -> ArtLink<'b>;
}

pub trait DropTableAccessor<'b> {
    type Data;

    fn get_drop_table(&'b self, level: u16) -> Result<Self::Data>;
}

pub trait EffectAccessor<'b> {
    type Data;

    fn get_effect_instance(&'b self, id: u32) -> Result<Self::Data>;
    fn get_buff_name(&'b self, id: u32) -> Cow<'b, str>;
}

pub trait StanceAccessor<'b> {
    type Data;

    fn get_stance(&'b self, id: u32) -> Result<Self::Data>;
}

impl<'b> DataStorage<'b> {
    pub fn from_bytes(bytes: &'b [u8]) -> Self {
        // TODO: avoid reading multiple times
        let mut slice: &[u8] = bytes.borrow();
        let reader = capnp::serialize::read_message_from_flat_slice_no_alloc(
            &mut slice,
            *ReaderOptions::new().traversal_limit_in_words(None),
        )
        .unwrap();
        Self {
            reader: reader.into_typed(),
        }
    }

    pub fn get(&'b self) -> package::Reader<'b> {
        self.reader.get().unwrap()
    }
}

impl<'b> ArtLink<'b> {
    pub fn html_with_callback_and_icons(&self, callback: Callback<MouseEvent>) -> Html {
        self.html_with_callback(callback, true)
    }

    pub fn html_with_callback(&self, callback: Callback<MouseEvent>, icons: bool) -> Html {
        let icons = if icons {
            component::arts::get_combo_icons(&self.icon_data)
        } else {
            html!()
        };
        html! {
            <>
            <a href="javascript:void(0);" onclick={callback}>
                {&self.art.name}
            </a>
            {icons}
            </>
        }
    }
}

impl<'b> From<EnemyLink<'b>> for Html {
    fn from(value: EnemyLink<'b>) -> Self {
        html! {
            <Link<Routes> to={Routes::Enemy { id: value.0.id }}>{value.0.name}</Link<Routes>>
        }
    }
}
