use std::borrow::Cow;
use proto::arts_capnp::enemy_art::Which;
use yew::prelude::*;
use crate::component::modal::DialogModal;
use crate::data::ArtAccessor;
use crate::get_data_storage;

#[derive(Properties, PartialEq)]
pub struct ArtProps {
    pub id: u32,
    pub open: bool,
    pub hide_callback: Callback<()>,
}

#[function_component]
pub fn ArtModal(props: &ArtProps) -> Html {
    if props.id == 0 {
        return html!();
    }
    let art = get_data_storage().get_art_data(props.id).unwrap();
    let art_name = match art.which().unwrap() {
        Which::Art(art) => Cow::Borrowed(art.get_name().unwrap()),
        Which::AutoAttack(_) => Cow::Owned(format!("Auto-attack #{}", props.id)),
    };
    html! {
        <DialogModal id="art-data" open={props.open} hide_callback={props.hide_callback.clone()}>
            <h2>{art_name}</h2>
            <p>{"Damage multiplier: "}{art.get_dmg_multiplier()}{"%"}</p>
            <p>{"Hit chance: "}{(100 + art.get_accuracy_mod())}{"%"}</p>
            <p>{"Critical chance: "}{(100 + art.get_crit_mod())}{"%"}</p>
        </DialogModal>
    }
}