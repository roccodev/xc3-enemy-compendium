use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::route::map::{EnemyLocationViewer, Location};

#[function_component]
pub fn PlotCoordsPage() -> Html {
    let file_name_state = use_state_eq(|| "ma40a_01.png");
    let points_state = use_state_eq(|| [(0, 0)]);
    let open_state = use_state_eq(|| false);

    let points: Vec<Location> = (*points_state)
        .iter()
        .map(|(x, z)| Location {
            file_name: (*file_name_state).into(),
            map_name: None,
            img_x: *x,
            img_z: *z,
            color: image::Rgb([0, 255, 0]),
        })
        .collect();

    let x_ref = NodeRef::default();
    let z_ref = NodeRef::default();

    let x_ref_cl = x_ref.clone();
    let z_ref_cl = z_ref.clone();
    let open_cl = open_state.clone();

    let open = *open_state;

    let btn_callback = Callback::from(move |_: MouseEvent| {
        let x = x_ref_cl.cast::<HtmlInputElement>().unwrap().value();
        let z = z_ref_cl.cast::<HtmlInputElement>().unwrap().value();
        points_state.set([(x.parse().unwrap(), z.parse().unwrap())]);
        open_cl.set(true)
    });

    html! {
        <>
        <EnemyLocationViewer open={open} points={points} hide_callback={Callback::from(move |_| open_state.set(false))}  />

        <div>
            <input placeholder="X" ref={x_ref} />
            <input placeholder="Z" ref={z_ref} />
            <button class="btn" onclick={btn_callback}>{"Open map"}</button>
        </div>
        </>
    }
}
