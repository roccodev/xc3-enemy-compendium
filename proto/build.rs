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

fn main() {
    capnpc::CompilerCommand::new()
        .src_prefix("schema")
        .file("schema/ai.capnp")
        .file("schema/arts.capnp")
        .file("schema/drops.capnp")
        .file("schema/effect.capnp")
        .file("schema/enemy.capnp")
        .file("schema/map.capnp")
        .file("schema/main.capnp")
        .default_parent_module(vec!["proto".into()])
        .output_path("src/proto")
        .run()
        .expect("capnproto compile");
}
