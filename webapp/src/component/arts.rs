use crate::component::effects::{EffectList, StanceView};
use crate::component::modal::DialogModal;
use crate::component::table::TableListGroup;
use crate::data::{ArtAccessor, EffectAccessor, EnemyAccessor, EnemyLink};
use crate::get_data_storage;
use proto::arts_capnp::enemy_art::Which;
use std::borrow::Cow;
use yew::prelude::*;
use yew_octicons::{Icon, IconKind};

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

#[function_component]
pub fn ArtModal(props: &ArtProps) -> Html {
    if props.id == 0 {
        return html!();
    }
    let data = get_data_storage();
    let art = data.get_art_data(props.id).unwrap();
    let art_name = match art.which().unwrap() {
        Which::Art(art) => Cow::Borrowed(art.get_name().unwrap()),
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

    let details = vec![
        (
            "Critical Rate".into(),
            html!(&format!("{}%", 100 + art.get_crit_mod())),
        ),
        (
            "Initial Recharge".into(),
            html!(&format!("{}%", art.get_initial_recharge())),
        ),
        (
            "Buff/Debuff".into(),
            if art.get_buff_debuff() != 0 {
                html!(data.get_buff_name(art.get_buff_debuff()))
            } else {
                html!("--")
            },
        ),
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
