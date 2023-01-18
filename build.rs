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
        .src_prefix("proto")
        .file("proto/ai.capnp")
        .file("proto/arts.capnp")
        .file("proto/drops.capnp")
        .file("proto/effect.capnp")
        .file("proto/enemy.capnp")
        .file("proto/map.capnp")
        .file("proto/main.capnp")
        .default_parent_module(vec!["proto".into()])
        .output_path("src/proto")
        .run()
        .expect("capnproto compile");
}
