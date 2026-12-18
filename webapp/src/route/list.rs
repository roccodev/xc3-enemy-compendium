use proto::enemy_capnp::EnemyType;
use yew::prelude::*;

use crate::data::{EnemyLink, RefLink};

struct Filter {}

#[function_component]
pub fn EnemyListPage() -> Html {
    let data_storage = crate::get_data_storage().get();
    let enemies = data_storage.get_enemies().unwrap();

    let enemies_html = enemies
        .iter()
        .filter_map(|enemy| {
            let en_type_short = match enemy.get_type().unwrap() {
                EnemyType::Boss => "Boss",
                EnemyType::Normal => "--",
                EnemyType::Unique => "Unique",
            };
            let link = EnemyLink(RefLink {
                name: enemy.get_name().unwrap().to_str().unwrap().into(),
                id: enemy.get_fld_id(),
            });
            if link.0.name.is_empty() {
                return None;
            }
            let stats = enemy.get_stats().unwrap();
            Some(html! {
                <tr>
                    <td>{enemy.get_fld_id().to_string()}</td>
                    <td>{link}</td>
                    <td>{enemy.get_default_level().to_string()}</td>
                    <td>{en_type_short}</td>
                    <td>{super::enemy::get_location_display(
                        enemy
                            .get_locations()
                            .unwrap()
                            .into_iter()
                            .map(|l| l.get_map().unwrap().to_str().unwrap()),
                    )}</td>
                    <td>{stats.get_phys_def().to_string()}</td>
                    <td>{stats.get_eth_def().to_string()}</td>
                    <td>{stats.get_resist_break().to_string()}</td>
                    <td>{stats.get_resist_debuff_phys().to_string()}</td>
                    <td>{stats.get_resist_debuff_eth().to_string()}</td>
                </tr>
            })
        })
        .collect::<Html>();

    html! {
        <>
        <table class="table table-striped table-sm">
            <thead>
                <tr>
                    <th scope="col">{"ID"}</th>
                    <th scope="col">{"Name"}</th>
                    <th scope="col">{"Lv."}</th>
                    <th scope="col">{"Type"}</th>
                    <th scope="col">{"Region"}</th>
                    <th scope="col">{"Phys. Defense"}</th>
                    <th scope="col">{"Ether Defense"}</th>
                    <th scope="col">{"Break Resist."}</th>
                    <th scope="col">{"Phys. Debuff Resist."}</th>
                    <th scope="col">{"Ether Debuff Resist."}</th>
                </tr>
            </thead>
            <tbody>
                {enemies_html}
            </tbody>
        </table>
        </>
    }
}
