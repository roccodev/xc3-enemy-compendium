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

#![recursion_limit = "512"]

pub use log::{debug, error, info, trace, warn};

mod app;
mod data;
mod error;
mod route;

use data::DataStorage;
use once_cell::sync::OnceCell;
use wasm_bindgen::prelude::*;

#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

static DATA_STORAGE: OnceCell<DataStorage> = OnceCell::new();

#[wasm_bindgen]
pub fn run_app() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    wasm_logger::init(wasm_logger::Config::default());

    // Load data
    debug!("Loading table data...");
    DATA_STORAGE
        .set(DataStorage::from_bytes(include_bytes!("/tmp/bdat-test")))
        .ok();
    debug!("Loaded table data.");

    yew::Renderer::<app::App>::new().render();
    Ok(())
}

pub fn get_data_storage() -> &'static DataStorage<'static> {
    match DATA_STORAGE.get() {
        Some(r) => r,
        _ => panic!("data not initialized"),
    }
}
