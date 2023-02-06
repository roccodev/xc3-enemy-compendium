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

use crate::route::Routes;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component]
pub fn App() -> Html {
    html! {
        <BrowserRouter>
            <Topbar />
            <main class="container">
                <Switch<Routes> render={crate::route::router} />
            </main>
        </BrowserRouter>
    }
}

#[function_component]
fn Topbar() -> Html {
    html! {
        <nav class="navbar navbar-expand-lg bg-body-tertiary">
            <div class="container-fluid">
                <Link<Routes> to={Routes::Home} classes={classes!("navbar-brand")}>{"XC3 Enemy Compendium"}</Link<Routes>>
                <button class="navbar-toggler" type="button" data-bs-toggle="collapse" data-bs-target="#navbarSupportedContent" aria-controls="navbarSupportedContent" aria-expanded="false" aria-label="Toggle navigation">
                    <span class="navbar-toggler-icon"></span>
                </button>
                <div class="collapse navbar-collapse" id="navbarSupportedContent">
                    <ul class="navbar-nav me-auto mb-2 mb-lg-0">
                        <li class="nav-item">
                            <Link<Routes> to={Routes::List} classes={classes!("nav-link")}>{"Enemy list"}</Link<Routes>>
                        </li>
                        <li class="nav-item">
                            <Link<Routes> to={Routes::Enemy {id: 1510}}>{"Test"}</Link<Routes>>
                        </li>
                    </ul>
                    <span class="navbar-text me-2">
                        {"Data v. 1.2.1+DLC2"}
                    </span>
                    <form class="d-flex" role="search">
                        <input class="form-control me-2" type="search" placeholder="Search enemies, arts, items..." aria-label="Search" />
                    </form>
                </div>
            </div>
        </nav>
    }
}
