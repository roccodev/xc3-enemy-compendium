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

use std::fmt::Display;

pub mod ai_capnp;
pub mod arts_capnp;
pub mod drops_capnp;
pub mod effect_capnp;
pub mod enemy_capnp;
pub mod main_capnp;

impl Display for enemy_capnp::EnemyType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Normal => write!(f, "Normal Enemy"),
            Self::Unique => write!(f, "Unique Monster"),
            Self::Boss => write!(f, "Boss Enemy"),
        }
    }
}

impl Display for enemy_capnp::EnemyWeaknessDlc4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "None"),
            Self::Front => write!(f, "Front"),
            Self::Side => write!(f, "Side"),
            Self::Back => write!(f, "Back"),
            Self::Air => write!(f, "Combos"),
        }
    }
}

impl Display for drops_capnp::ItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Accessory => "Accessory",
                Self::Material => "Material",
                Self::Extra => "Extra",
            }
        )
    }
}

impl Display for drops_capnp::Rarity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Common => "Common",
                Self::Rare => "Rare",
                Self::Legendary => "Legendary",
            }
        )
    }
}
