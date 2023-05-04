use crate::data::{EffectAccessor, StanceAccessor};
use crate::get_data_storage;
use proto::capnp;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct EffectListProps {
    pub ids: Vec<u32>,
}

#[derive(Properties, PartialEq)]
pub struct StanceProps {
    pub id: u32,
}

#[function_component]
pub fn EffectList(props: &EffectListProps) -> Html {
    let data = get_data_storage();
    let effects = props
        .ids
        .iter()
        .filter_map(|id| {
            let effect = data.get_effect_instance(*id).ok()?;
            Some(html!(<li>{effect}</li>))
        })
        .collect::<Vec<_>>();
    html!({
        if effects.is_empty() {
            html!("--")
        } else {
            html!(<ul>{for effects}</ul>)
        }
    })
}

#[function_component]
pub fn StanceView(props: &StanceProps) -> Html {
    let stance = match get_data_storage().get_stance(props.id) {
        Ok(stance) => stance,
        Err(_) => return html!("--"),
    };
    html!(<EffectList ids={stance.get_effects().unwrap().into_iter()
        .filter(|&i| i != 0).collect::<Vec<_>>()} />)
}
