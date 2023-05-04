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

use clap::Parser;
use flate2::{write::ZlibEncoder, Compression};
use proto::capnp;
use std::{fs::File, path::Path};
use tables::{FromBdat, TableRow, Tables};

macro_rules! hash {
    ($name:expr) => {
        ::bdat::Label::Hash(::bdat::hash::murmur3_str($name))
    };
}

macro_rules! const_hash {
    ($name:literal) => {{
        const HASH: u32 = ::bdat::hash::murmur3_str($name);
        ::bdat::Label::Hash(HASH)
    }};
}

mod ai;
pub(crate) mod arts;
mod drops;
mod effects;
pub(crate) mod enemy;
pub(crate) mod error;
mod map;
mod tables;

macro_rules! convert_table {
    ($package:expr, $tables:expr, $table_name:tt, $proto_name:tt) => {
        let len = $tables.$table_name.row_count();
        paste::paste! {
        let mut cells = $package
            .reborrow()
            .[<init_ $proto_name>](len.try_into().unwrap());
        }
        for idx in 0..$tables.$table_name.row_count() {
            let idx = idx + 1;
            let row = TableRow {
                tables: $tables.clone(),
                row_id: idx,
                row: $tables.$table_name.row(idx),
            };
            match cells
                .reborrow()
                .try_get(idx as u32 - 1)
                .unwrap()
                .from_bdat(&row)
            {
                _ => {}
            }
        }
    };
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The directory with the dumped game files
    #[arg(global = true)]
    game_dir: Option<String>,

    /// Generate map images for enemy locations
    /// (requires Python and PIL, as well as a full
    /// game dump).
    ///
    /// NOTE: This will re-generate images, even if they're
    /// already saved. If you've generated images in the past
    /// and don't want to update them, you can omit this option.
    #[arg(long)]
    images: bool,
}

fn main() {
    let args = Args::parse();
    let out_dir = Path::new("webapp/assets");

    let bdats = Tables::load(&args.game_dir.unwrap(), &out_dir, args.images).unwrap();
    let mut builder = capnp::message::Builder::new_default();
    let mut package = builder.init_root::<proto::main_capnp::package::Builder>();

    convert_table!(package, bdats, fld_enemy_data, enemies);
    convert_table!(package, bdats, btl_arts_en, arts);
    convert_table!(package, bdats, btl_enemy_ai, ai_profiles);
    convert_table!(package, bdats, btl_en_param_table, level_base_stats);
    convert_table!(package, bdats, btl_enhance, effect_instances);
    convert_table!(package, bdats, btl_enhance_eff, effects);
    convert_table!(package, bdats, btl_stance, stances);
    convert_table!(package, bdats, btl_buff_debuff, buffs);

    enemy::update_refs(&mut package);

    //let mut enemy_map = package.init_enemy_map().init_entries(enemy_len);
    //enemy_map.try_get(0).unwrap().from_bdat(bdat);

    let encoder = ZlibEncoder::new(
        File::create(out_dir.join("game-data")).unwrap(),
        Compression::best(),
    );
    capnp::serialize::write_message(encoder, &builder).unwrap();
}
