use crate::component::effects::{EffectList, StanceView};
use crate::component::modal::DialogModal;
use crate::component::table::TableListGroup;
use crate::data::arts::ArtIconData;
use crate::data::{ArtAccessor, DataStorage, EffectAccessor, EnemyAccessor, EnemyLink};
use crate::get_data_storage;
use crate::route::enemy::EnemyProps;
use itertools::Itertools;
use once_cell::sync::Lazy;
use proto::arts_capnp::enemy_art::Which;
use std::borrow::Cow;
use yew::prelude::*;
use yew_octicons::{Icon, IconKind};

static COMBO_ICONS: Lazy<[Option<Icon>; 7]> = Lazy::new(|| {
    [
        Some(Icon::new(IconKind::Columns)),
        Some(Icon::new(IconKind::Sync)),
        Some(Icon::new(IconKind::ArrowUp)),
        Some(Icon::new(IconKind::ArrowDown)),
        Some(Icon::new(IconKind::StarFill)),
        Some(Icon::new(IconKind::Gear)),
        None,
    ]
});

#[derive(Properties, PartialEq)]
pub struct ArtProps {
    pub id: u32,
    pub open: bool,
    pub hide_callback: Callback<()>,
}

#[derive(Properties, PartialEq)]
struct StatsProps {
    #[prop_or_default]
    icon: Html,
    name: AttrValue,
    value: AttrValue,
}

pub fn get_combo_icons(icons: &ArtIconData) -> Html {
    (1usize..=7)
        .filter_map(|i| {
            if icons.combo_flags & (1 << i) != 0 {
                COMBO_ICONS[i - 1]
            } else {
                None
            }
        })
        .collect::<Html>()
}

#[function_component]
pub fn ArtModal(props: &ArtProps) -> Html {
    if props.id == 0 {
        return html!();
    }
    let data = get_data_storage();
    let art = data.get_art_data(props.id).unwrap();
    let art_name = match art.which().unwrap() {
        Which::Art(art) => Cow::Borrowed(art.get_name().unwrap().to_str().unwrap()),
        Which::AutoAttack(_) => Cow::Owned(format!("Auto-attack #{}", props.id)),
    };

    let summon_links = art
        .get_summons()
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
        .collect::<Vec<_>>();

    let effects = art
        .get_effects()
        .unwrap()
        .iter()
        .map(|id| {
            let effect = data.get_effect_instance(id).unwrap();
            html!(<li>{effect}</li>)
        })
        .collect::<Vec<_>>();

    let frames = art
        .get_hits()
        .unwrap()
        .iter()
        .filter(|hit| hit.get_frame() != 0)
        .map(|hit| {
            html! {
                <li class="breadcrumb-item">
                    {hit.get_frame()}
                    {(hit.get_reaction() > 0).then(|| COMBO_ICONS.get(hit.get_reaction() as usize - 1)
                        .copied().flatten().map(Html::from)).unwrap_or_default()}
                </li>
            }
        })
        .collect::<Vec<_>>();

    let details = vec![
        (
            "Frame Data".into(),
            html! {
                <ol class="breadcrumb mb-0" style="--bs-breadcrumb-divider: '>';">
                    {for frames}
                </ol>
            },
        ),
        (
            "Critical Rate".into(),
            html!(&format!("{}%", 100 + art.get_crit_mod())),
        ),
        (
            "Initial Recharge".into(),
            html!(&format!("{}%", art.get_initial_recharge())),
        ),
        (
            "Area of Effect".into(),
            html!({
                if art.get_area_of_effect() {
                    "Yes"
                } else {
                    "--"
                }
            }),
        ),
        ("Buffs/Debuffs".into(), format_buffs(data, &art)),
        (
            "Effects".into(),
            html!(<EffectList ids={art.get_effects().unwrap().into_iter().collect::<Vec<_>>()} />),
        ),
        (
            "Stance".into(),
            html!(<StanceView id={art.get_stances().unwrap().try_get(0).unwrap_or_default()} />),
        ),
        (
            "Summons".into(),
            html!({
                if summon_links.is_empty() {
                    html!("--")
                } else {
                    html!(<ul>{for summon_links}</ul>)
                }
            }),
        ),
    ];

    html! {
        <DialogModal id="art-data" open={props.open} hide_callback={props.hide_callback.clone()}>
            <h2>{"#"}{art.get_id()}{" - "}{art_name}</h2>
            <div class="row">
                <div class="col">
                    <StatsBig name="Damage" value={format!("{}%", art.get_dmg_multiplier())}
                        icon={Html::from(Icon::new(IconKind::Zap))} />
                </div>
                <div class="col">
                    <StatsBig name="Hit Rate" value={format!("{}%", 100 + art.get_accuracy_mod())}
                        icon={Html::from(Icon::new(IconKind::Telescope))} />
                </div>
                <div class="col">
                    <StatsBig name="Recharge" value={format!("{:.1}s", art.get_recharge_time() as f64 / 30f64)}
                        icon={Html::from(Icon::new(IconKind::Clock))} />
                </div>
            </div>
            <TableListGroup<Html> entries={details} />
        </DialogModal>
    }
}

#[function_component]
pub fn ArtsTable(enemy: &EnemyProps) -> Html {
    let arts = enemy.enemy.get_art_slots().unwrap();
    let auto_attacks = enemy.enemy.get_auto_attack_slots().unwrap();
    let data = get_data_storage();
    let callback = enemy.art_modal_callback.as_ref().unwrap();
    html! {
        <table class="table table-sm table-striped h-50">
            <thead>
                <tr>
                    <th scope="col">{"Name"}</th>
                    <th scope="col">{"Damage"}</th>
                    <th scope="col">{"Charge"}</th>
                    <th scope="col">{"Recharge"}</th>
                    <th scope="col">{"AOE"}</th>
                    <th scope="col">{"Buffs/Debuffs"}</th>
                    <th scope="col" class="text-end">{"Effects"}</th>
                </tr>
            </thead>
            <tbody>
                {auto_attacks.iter().chain(arts.iter()).filter(|&i| i != 0).map(|art| {
                    let link = data.get_art_link(art);
                    let art = match data.get_art_data(art) {
                        Ok(art) => art,
                        Err(_) => return html!(<tr><td colspan="7">{"Unknown Art #"}{art}</td></tr>)
                    };
                    let effects_no = art.get_effects().map(|e| e.len()).unwrap_or_default();
                    html! {
                        <tr>
                            <td>{{
                                    let callback = callback.clone();
                                    link.html_with_callback(Callback::from(move |_| {
                                        callback.set(art.get_id());
                                    }), false)
                                }}
                            </td>
                            <td>{format!("{}%", art.get_dmg_multiplier())}</td>
                            <td>{format!("{}%", art.get_initial_recharge())}</td>
                            <td>{format!("{:.1}s", art.get_recharge_time() as f64 / 30f64)}</td>
                            <td>{if art.get_area_of_effect() { "Yes" } else { "--" }}</td>
                            <td>{format_buffs(data, &art)}</td>
                            <td class="text-end">{get_combo_icons(&ArtIconData {combo_flags: art.get_combo_flags() })}</td>
                        </tr>
                    }
                }).collect::<Html>()}
            </tbody>
        </table>
    }
}

#[function_component]
fn StatsBig(props: &StatsProps) -> Html {
    html! {
        <div class="card text-center">
            <span class="text-muted">{props.icon.clone()}</span>
            <div class="card-body">
                <h2 class="card-title">{props.value.clone()}</h2>
                <p class="card-text text-muted">{props.name.clone()}</p>
            </div>
        </div>
    }
}

fn format_buffs<'d>(
    data: &'d DataStorage,
    art: &'d <DataStorage<'d> as ArtAccessor<'d>>::Data,
) -> Html {
    let buffs = art.get_buff_debuffs().unwrap();
    if buffs.is_empty() {
        return html!("--");
    }
    Itertools::intersperse(
        buffs
            .into_iter()
            .map(|buff| html!(data.get_buff_name(buff))),
        html!(", "),
    )
    .collect::<Html>()
}
