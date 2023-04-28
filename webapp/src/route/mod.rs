use enemy::EnemyPage;
use list::EnemyListPage;
use yew::prelude::*;
use yew_router::prelude::*;
use yew_router::Routable;

mod enemy;
mod list;
mod map;

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Routes {
    #[at("/")]
    Home,
    #[at("/:id")]
    Enemy { id: u32 },
    #[at("/enemies")]
    List,
    #[not_found]
    #[at("/not-found")]
    NotFound,
}

pub fn router(routes: Routes) -> Html {
    match routes {
        Routes::Home => html! { <h1>{ "Home" }</h1> },
        Routes::Enemy { id } => html! {
            <EnemyPage id={id} />
        },
        Routes::List => html! {
            <EnemyListPage />
        },
        Routes::NotFound => html! { <h1>{ "Not found." }</h1> },
    }
}
