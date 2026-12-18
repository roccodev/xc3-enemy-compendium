use crate::component::arts::{ArtModal, ArtsTable};
use crate::component::effects::{EffectList, StanceView};
use crate::component::map::{EnemyLocationViewer, Location};
use crate::component::table::TableListGroup;
use crate::data::{
    enemy::{ArtsProfileAccessor, StatsAccessor},
    DropTableAccessor, EffectAccessor, EnemyAccessor,
};
use crate::get_data_storage;
use image::Rgb;
use proto::enemy_capnp::{enemy, EnemyQualifier};
use std::{borrow::Cow, collections::HashSet};
use wasm_bindgen::JsCast;
use web_sys::{EventTarget, HtmlSelectElement};
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Properties, PartialEq)]
pub struct EnemyPageProps {
    pub id: u32,
}

#[derive(Properties)]
pub struct EnemyProps {
    pub enemy: enemy::Reader<'static>,
    #[prop_or_default]
    level: u16,
    #[prop_or_default]
    level_callback: Callback<Event>,
    #[prop_or_default]
    map_modal_callback: Callback<MouseEvent>,
    #[prop_or_default]
    pub art_modal_callback: Option<UseStateHandle<u32>>,
}

#[function_component]
pub fn EnemyPage(props: &EnemyPageProps) -> Html {
    let enemy = crate::get_data_storage().get_enemy_data(props.id).unwrap();
    let level_state = use_state_eq(|| (enemy.get_fld_id(), enemy.get_default_level()));
    let map_modal_state = use_state_eq(|| false);
    let art_modal_state = use_state_eq(|| 0);
    let ai_profiles_state = use_state(|| false);

    let level_callback = {
        let level = level_state.clone();
        Callback::from(move |e: Event| {
            let target: Option<EventTarget> = e.target();
            let select = target.and_then(|t| t.dyn_into::<HtmlSelectElement>().ok());

            if let Some(select) = select {
                level.set((level.0, select.value().parse::<u16>().unwrap()));
            }
        })
    };

    let map_callback = {
        let modal = map_modal_state.clone();
        Callback::from(move |_| {
            modal.set(!*modal);
        })
    };

    let (old_id, level) = *level_state;
    if old_id != enemy.get_fld_id() {
        // For some reason, Yew (or yew-router) doesn't reset state when the page props change
        level_state.set((enemy.get_fld_id(), enemy.get_default_level()));
        art_modal_state.set(0);
        return html!(<></>);
    }
    let map_modal_open = *map_modal_state;
    let map_locations = enemy
        .get_locations()
        .unwrap()
        .iter()
        .filter(|loc| loc.has_img_file())
        .map(|loc| Location {
            file_name: loc.get_img_file().unwrap().to_str().unwrap().into(),
            map_name: loc
                .has_map()
                .then(|| loc.get_map().ok())
                .flatten()
                .map(|s| s.to_str().unwrap())
                .map(Into::into),
            img_x: loc.get_x(),
            img_z: loc.get_z(),
            color: match loc.get_qualifier().unwrap_or(EnemyQualifier::None) {
                EnemyQualifier::None => Rgb([0, 255, 0]),
                EnemyQualifier::Elite => Rgb([0, 0, 255]),
                EnemyQualifier::Ally => Rgb([128, 255, 255]),
                EnemyQualifier::AlwaysNoTarget => Rgb([0, 0, 0]),
            },
        })
        .collect::<Vec<_>>();

    let open_art_id = *art_modal_state;
    let art_modal_callback = art_modal_state.clone();
    let show_ai_profiles = *ai_profiles_state;

    let arts_btn_class = |ai| {
        if ai == show_ai_profiles {
            "btn btn-outline-secondary active"
        } else {
            "btn btn-outline-secondary"
        }
    };

    let arts_btn_callback = |ai| {
        let state = ai_profiles_state.clone();
        Callback::from(move |_| state.set(ai))
    };

    html! {
        <>
        <EnemyLocationViewer points={map_locations} open={map_modal_open} hide_callback={Callback::from(move |_| map_modal_state.set(false))} />
        <ArtModal id={open_art_id} open={open_art_id != 0} hide_callback={Callback::from(move |_| { art_modal_state.set(0) })} />
        <div class="row mb-3">
            <div class="col col-lg-2">
                <EnemyOverview enemy={enemy} level={level} level_callback={level_callback} />
                <EnemyStats enemy={enemy} level={level} />
            </div>
            <div class="col col-lg-8">
                <EnemyFieldData enemy={enemy} level={level} map_modal_callback={map_callback} />
                <div class="row">
                    <div class="card mb-3 px-0">
                        <div class="card-header d-flex align-items-center">
                            <span>{"Available arts"}</span>
                            <span class="flex-grow-1"></span>
                            <div class="btn-group btn-group-sm" role="group">
                                <button type="button" class={arts_btn_class(false)}
                                    onclick={arts_btn_callback(false)}>{"Arts"}</button>
                                <button type="button" class={arts_btn_class(true)}
                                    onclick={arts_btn_callback(true)}>{"AI Profiles"}</button>
                            </div>
                        </div>
                        <div class="card-body" style="max-height: 22rem; overflow: auto">
                            {if show_ai_profiles {
                                html!(<EnemyAiProfiles enemy={enemy} art_modal_callback={art_modal_callback} />)
                            } else {
                                html!(<ArtsTable enemy={enemy} art_modal_callback={art_modal_callback} />)
                            }}
                        </div>
                    </div>
                </div>
                <div class="row">
                    <EnemyItemDrops enemy={enemy} level={level} />
                </div>
            </div>
            <div class="col col-lg-2">
                <EnemyResists enemy={enemy} />
                <EnemyPassiveEffects enemy={enemy} />
            </div>
        </div>
        </>
    }
}

#[function_component]
fn EnemyOverview(props: &EnemyProps) -> Html {
    let enemy = &props.enemy;
    let data = get_data_storage();
    let summoned_by_link = (enemy.has_summoned_by()).then(|| {
        enemy
            .get_summoned_by()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let html = Html::from(data.get_enemy_link(id));
                if i == 0 {
                    html
                } else {
                    html!(<>{", "}{html}</>)
                }
            })
    });

    html! {
        <div class="card w-100 mb-3">
            <div class="card-body">
                <h5 class="card-title text-center">
                    <select class="form-select me-2" aria-label="Change level" style="width: auto; display: inline" onchange={props.level_callback.clone()}>
                        {std::iter::once(enemy.get_default_level()).chain(enemy.get_extra_levels().unwrap().iter()).map(|lv| html! {
                            <option value={lv.to_string()} selected={props.level == lv}>{format!("Lv. {lv}")}</option>
                        }).collect::<Html>()}
                    </select>
                    {" "}{&enemy.get_name().unwrap().to_str().unwrap()}
                </h5>
                <p class="card-text text-center">
                    {enemy.get_type().unwrap()}
                    {if enemy.get_is_dlc4() {html!(<span class="badge rounded-pill bg-warning ms-2">{"FR"}</span>)} else {html!()}}
                </p>
                {if summoned_by_link.is_some() {
                    html!(<p class="card-text text-center">{"Summoned by "}{for summoned_by_link.unwrap()}</p>)
                } else {
                    html!()
                }}
                <p class="card-text text-center">{"" /* TODO: -Enemy Traits badges-, combo availability, FlgNoDead, FlgNoTarget, LowerLimitHP */}</p>
            </div>
        </div>
    }
}

#[function_component]
fn EnemyStats(props: &EnemyProps) -> Html {
    let enemy = &props.enemy;
    let stats_accessor = enemy.get_stats().unwrap();
    let level_stats = enemy.calc_stats(get_data_storage(), props.level as u32, enemy.get_is_dlc4());
    let stats = [
        ("Max HP", level_stats.max_hp),
        ("Strength", level_stats.strength),
        ("Healing Power", level_stats.heal_pow),
        ("Dexterity", level_stats.dexterity),
        ("Agility", level_stats.agility),
        ("Phys. Defense", stats_accessor.get_phys_def()),
        ("Ether Defense", stats_accessor.get_eth_def()),
    ];
    let rates = [
        ("Critical Rate", stats_accessor.get_crit_rate()),
        ("Block Rate (Front)", stats_accessor.get_block_rate_f()),
        ("Block Rate (Side)", stats_accessor.get_block_rate_l()),
        ("Block Rate (Back)", stats_accessor.get_block_rate_b()),
    ];

    // TODO: effects, rage stance, etc.

    let stats = stats
        .into_iter()
        .map(|(k, v)| (k, v.to_string()))
        .chain(rates.into_iter().map(|(k, v)| (k, format!("{v}%"))))
        .map(|(k, v)| (k.into(), v.into()))
        .collect::<Vec<_>>();

    html! {
        <div class="card w-100 mb-3">
            <div class="card-header">{"Stats"}</div>
            <div class="card-body">
                <TableListGroup<AttrValue> entries={stats} />
            </div>
        </div>
    }
}

#[function_component]
fn EnemyResists(props: &EnemyProps) -> Html {
    let enemy = &props.enemy;
    let stats_accessor = enemy.get_stats().unwrap();
    let resists = [
        ("Break", stats_accessor.get_resist_break()),
        ("Smash", stats_accessor.get_resist_smash()),
        ("Knockback", stats_accessor.get_resist_knock()),
        ("Blowdown", stats_accessor.get_resist_blow()),
        ("Phys. Debuffs", stats_accessor.get_resist_debuff_phys()),
        ("Ether Debuffs", stats_accessor.get_resist_debuff_eth()),
    ];
    let resists = resists
        .into_iter()
        .map(|(k, v)| {
            (
                k,
                if v >= 255 {
                    Cow::Borrowed("Immune")
                } else {
                    Cow::Owned(format!("{v}%"))
                },
            )
        })
        .chain(std::iter::once((
            "Weakness (FR)",
            enemy.get_weakness().unwrap().to_string().into(),
        )))
        .map(|(k, v)| (k.into(), v.into()))
        .collect::<Vec<_>>();

    html! {
        <div class="card w-100 mb-3">
            <div class="card-header">{"Resistances"}</div>
            <div class="card-body">
                <TableListGroup<AttrValue> entries={resists} />
            </div>
        </div>
    }
}

#[function_component]
fn EnemyAiProfiles(props: &EnemyProps) -> Html {
    let ai_profiles = props.enemy.get_art_profiles();
    let callback = props.art_modal_callback.clone().unwrap();
    html! {
        <table class="table table-sm table-striped h-50">
            <thead>
                <tr>
                    <th scope="col">{"Min. Level"}</th>
                    <th scope="col">{"Max. HP"}</th>
                    <th scope="col">{"Enraged"}</th>
                    <th scope="col">{"Nearby Enemy"}</th>
                    <th scope="col">{"Max. Enemies"}</th>
                    <th scope="col">{"Art Used"}</th>
                    <th scope="col">{"Time Elapsed"}</th>
                    <th scope="col" class="text-end">{"Arts"}</th>
                </tr>
            </thead>
            <tbody>
                {ai_profiles.into_iter().map(|profile| html! {
                    <tr>
                        <td>{if profile.min_level == 0 { Cow::Borrowed("--") } else { Cow::Owned(profile.min_level.to_string()) }}</td>
                        <td>{if profile.max_hp == 0 { Cow::Borrowed("--") } else { Cow::Owned(format!("{}%", profile.max_hp)) }}</td>
                        <td>{if profile.enraged { "Yes" } else { "--" }}</td>
                        <td>{match profile.nearby_enemy { Some(enemy) => enemy.into(), None => html! {<>{"--"}</>} }}</td>
                        <td>{if profile.enemy_count == 0 { Cow::Borrowed("--") } else { Cow::Owned(profile.enemy_count.to_string()) }}</td>
                        <td>{match profile.used_art {
                            Some(art) => {
                                let callback = callback.clone();
                                art.html_with_callback_and_icons(Callback::from(move |_| {
                                    callback.set(art.art.id);
                                }))
                            }
                            None => html! {<>{"--"}</>}
                        }}</td>
                        <td>{if profile.battle_time == 0 { Cow::Borrowed("--") } else { Cow::Owned(format!("{}s", profile.battle_time)) }}</td>
                        <td class="text-end">
                            {if profile.fld_cond == 0 { Cow::Borrowed("") } else { Cow::Owned(format!("(Condition {}) ", profile.fld_cond))} }
                            {profile.arts.into_iter()
                                .enumerate()
                                .map(|(i, art)| {
                                    let callback = callback.clone();
                                    let html = art.html_with_callback_and_icons(Callback::from(move |_| {
                                        callback.set(art.art.id);
                                    }));
                                    if i == 0 { html } else { html!(<>{", "}{html}</>)}
                                }).collect::<Html>()
                            }
                        </td>
                    </tr>
                }).collect::<Html>()}
            </tbody>
        </table>
    }
}

#[function_component]
fn EnemyFieldData(props: &EnemyProps) -> Html {
    let drops = props.enemy.get_drop_table(props.level).unwrap();

    // Location, XP/Gold drops,
    let location = vec![
        (
            "Region".into(),
            get_location_display(
                props
                    .enemy
                    .get_locations()
                    .unwrap()
                    .into_iter()
                    .map(|l| l.get_map().unwrap().to_str().unwrap()),
            ),
        ),
        (
            "Location".into(),
            get_location_display(
                props
                    .enemy
                    .get_locations()
                    .unwrap()
                    .into_iter()
                    .map(|l| l.get_location().unwrap().to_str().unwrap()),
            ),
        ),
    ];
    let drops = [
        (
            AttrValue::from("EXP"),
            AttrValue::from(drops.get_exp().to_string()),
        ),
        ("Gold".into(), drops.get_gold().to_string().into()),
        ("CP".into(), drops.get_cp().to_string().into()),
        ("SP".into(), drops.get_sp().to_string().into()),
    ];

    let senses = [
        props.enemy.get_has_sight_sense().then(|| {
            let dist = props.enemy.get_sight_sense_max_dist();
            let angle = props.enemy.get_sight_sense_angle();
            format!("Sight ({dist}m, {angle}°)").into()
        }),
        (props.enemy.get_has_distance_sense() && props.enemy.get_has_sight_sense())
            .then(|| Cow::Borrowed(", ")),
        props.enemy.get_has_distance_sense().then(|| {
            let dist = props.enemy.get_distance_sense();
            format!("Dist. ({dist}m)").into()
        }),
    ];

    let senses = [
        (
            "Type".into(),
            senses.into_iter().flatten().collect::<String>().into(),
        ),
        (
            "Sense Any Level".into(),
            if props.enemy.get_has_lv_attack() {
                "Yes"
            } else {
                "No"
            }
            .into(),
        ),
    ];
    html! {
        <div class="row mb-3">
            <div class="col-xs-12 col-md ps-md-0">
                <div class="card">
                    <div class="card-header d-flex" style={"align-items: center;"}>
                        <span class="flex-grow-1">{"Location"}</span>
                        <button class="btn btn-outline-primary btn-sm" onclick={props.map_modal_callback.clone()}>{"Open map"}</button>
                    </div>
                    <TableListGroup<Html> entries={location} />
                </div>
            </div>
            <div class="col-xs-12 col-md">
                <div class="card h-100">
                    <div class="card-header">
                        {"Drops"}
                    </div>
                    <TableListGroup<AttrValue> entries={drops.iter().take(2).cloned().collect::<Vec<_>>()} />
                </div>
            </div>
            <div class="col-xs-12 col-md">
                <div class="card h-100">
                    <div class="card-header">
                        {"Drops"}
                    </div>
                    <TableListGroup<AttrValue> entries={drops.iter().skip(2).cloned().collect::<Vec<_>>()} />
                </div>
            </div>
            <div class="col-xs-12 col-md pe-md-0">
                <div class="card h-100">
                    <div class="card-header">
                        {"Senses"}
                    </div>
                    <TableListGroup<AttrValue> entries={senses.iter().cloned().collect::<Vec<_>>()} />
                </div>
            </div>
        </div>
    }
}

#[function_component]
fn EnemyItemDrops(props: &EnemyProps) -> Html {
    let drop_info = props.enemy.get_drop_tables().unwrap();
    let reward_info = if drop_info.get_no_reward() {
        Cow::Borrowed("This enemy drops no items.")
    } else {
        let normal_drops = drop_info.get_normal_rate().unwrap();
        let material_drops = drop_info.get_material_rate().unwrap();
        Cow::Owned(format!(
            "Accessory drops: {:.1}% ({norm_qty}) / Material drops: {:.1}% ({mat_qty})",
            normal_drops.get_rate(),
            material_drops.get_rate(),
            norm_qty = if normal_drops.get_qty_min() == normal_drops.get_qty_max() {
                normal_drops.get_qty_min().to_string()
            } else {
                format!(
                    "{}-{}",
                    normal_drops.get_qty_min(),
                    normal_drops.get_qty_max()
                )
            },
            mat_qty = if material_drops.get_qty_min() == material_drops.get_qty_max() {
                material_drops.get_qty_min().to_string()
            } else {
                format!(
                    "{}-{}",
                    material_drops.get_qty_min(),
                    material_drops.get_qty_max()
                )
            }
        ))
    };

    let item_drops = props
        .enemy
        .get_drop_table(props.level)
        .unwrap()
        .get_item_drops()
        .unwrap();

    html! {
        <div class="card mb-3 px-0">
            <div class="card-header d-flex">
                <span class="flex-grow-1">{"Item drops"}</span>
                <span class="text-muted">{reward_info}</span>
            </div>
            <div class="card-body" style="max-height: 22rem; overflow: auto">
                <table class="table table-striped table-sm">
                    <thead>
                        <tr>
                            <th scope="col">{"Type"}</th>
                            <th scope="col">{"Item"}</th>
                            <th scope="col">{"Rarity"}</th>
                            <th scope="col">{"Chance"}</th>
                            <th scope="col">{"Lucky Chance"}</th>
                            <th scope="col">{"Guaranteed"}</th>
                        </tr>
                    </thead>
                    <tbody>
                    {item_drops.into_iter().map(|item| html! {
                        <tr>
                            <td>{item.get_type().unwrap()}</td>
                            <td>{item.get_item().unwrap().to_str().unwrap()}</td>
                            <td>{item.get_rarity().unwrap()}</td>
                            <td>{format!("{:.1}%", item.get_rate())}</td>
                            <td>{format!("{:.1}%", item.get_lucky_rate())}</td>
                            <td>{if item.get_first_named() { "First Defeat" } else {"--"}}</td>
                        </tr>
                    }).collect::<Html>()}
                    </tbody>
                </table>
            </div>
        </div>
    }
}

#[function_component]
fn EnemyPassiveEffects(props: &EnemyProps) -> Html {
    let data = get_data_storage();

    let entries = vec![
        (
            "Effects".into(),
            html!(<EffectList ids={props.enemy.get_effect_slots().unwrap()
                .into_iter().collect::<Vec<_>>()} />),
        ),
        (
            "Rage Stance".into(),
            html!(<StanceView id={props.enemy.get_rage_stance()} />),
        ),
        (
            "Opening (FR)".into(),
            if props.enemy.get_opening_buff() != 0 {
                html!(data.get_buff_name(props.enemy.get_opening_buff()))
            } else {
                html!("--")
            },
        ),
    ];

    html! {
        <div class="card mb-3">
            <div class="card-header">{"Passive Effects"}</div>
            <div class="card-body">
                <TableListGroup<Html> entries={entries} />
            </div>
        </div>
    }
}

impl PartialEq for EnemyProps {
    fn eq(&self, other: &Self) -> bool {
        self.enemy.get_fld_id() == other.enemy.get_fld_id() && self.level == other.level
    }
}

pub fn get_location_display<'a>(iter: impl Iterator<Item = &'a str>) -> Html {
    let mut unique = iter.filter(|s| !s.is_empty()).collect::<Vec<_>>();
    unique.sort_unstable();
    unique.dedup();
    match (unique.first(), unique.len()) {
        (Some(first), 1) => {
            html!(<>{first}</>)
        }
        (Some(first), len) => {
            html! {
                <>
                    <span>{first}</span>
                    <span class="text-muted" title={unique.iter().skip(1).enumerate().fold(String::new(),
                        |st, (i, name)| if i == 0 {name.to_string()} else { format!("{st}, {name}")})}>
                        {format!("+{}", len - 1)}
                    </span>
                </>
            }
        }
        (None, _) => html!(<>{"N/A"}</>),
    }
}
