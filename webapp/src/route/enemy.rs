use yew::prelude::*;

use crate::data::EnemyAccessor;

#[derive(Properties, PartialEq)]
pub struct EnemyPageProps {
    pub id: u32,
}

#[function_component]
pub fn EnemyPage(props: &EnemyPageProps) -> Html {
    let enemy = crate::get_data_storage()
        .get_enemy_data(props.id - 1)
        .unwrap();
    let name = enemy.get_name().unwrap();
    html! {
        <div>
            <p>{format!("Enemy: #{} {name}", enemy.get_fld_id())}</p>
            <p>{format!("Level: {}", enemy.get_default_level())}</p>
        </div>
    }
}
