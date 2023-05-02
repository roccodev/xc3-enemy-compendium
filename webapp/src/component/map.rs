use std::{collections::HashMap, io::Cursor};

use base64::{engine::general_purpose, write::EncoderWriter, Engine};
use gloo_net::http::Request;
use image::ImageFormat;
use image::{io::Reader as ImageReader, GenericImage, ImageOutputFormat, Pixel, Rgb, Rgba};
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
use yew::prelude::*;

use crate::bootstrap::Modal;
use crate::component::modal::DialogModal;

#[derive(Properties, PartialEq, Debug)]
pub struct ViewerProps {
    pub points: Vec<Location>,
    pub open: bool,
    pub hide_callback: Callback<()>,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Location {
    pub file_name: AttrValue,
    pub map_name: Option<AttrValue>,
    pub img_x: u32,
    pub img_z: u32,
    pub color: Rgb<u8>,
}

#[derive(Clone)]
pub struct ImageData {
    base64: String,
    name: Option<AttrValue>,
}

pub enum ViewerMessage {
    Hide,
    Show,
    ImageLoadComplete(ImageData),
}

// TODO: pass close callback to parent so it can update state

#[function_component]
pub fn EnemyLocationViewer(props: &ViewerProps) -> Html {
    let img_cache_state = use_state(|| vec![]);
    let loading_state = use_state(|| true);

    let mut by_map: HashMap<String, Vec<Location>> = HashMap::new();
    for point in &props.points {
        by_map
            .entry(point.file_name.to_string())
            .or_default()
            .push(point.clone());
    }

    if *loading_state && props.open {
        loading_state.set(false);
        for (file_name, locs) in by_map {
            let cache_state = img_cache_state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let img = load_image(
                    &file_name,
                    locs.first().and_then(|l| l.map_name.clone()),
                    &locs,
                ).await;
                let mut new_cache = (*cache_state).clone();
                new_cache.push(img);
                cache_state.set(new_cache);
            });
        }
    }

    let image_cache = &*img_cache_state;
    html! {
        <DialogModal id="enemy-location" open={props.open} hide_callback={props.hide_callback.clone()}>
            <div class="modal-dialog modal-dialog-centered">
                <div class="modal-content">
                    <div class="modal-body">
                        <div id="map-images" class="carousel slide" data-bs-wrap={"false"}>
                            <div class="carousel-inner">
                                {if image_cache.is_empty() {
                                    html!{
                                        <div class={"carousel-item active"}>
                                            <figure class="text-center">
                                                <h1 class="display-3">{"Loading..."}</h1>
                                            </figure>
                                        </div>
                                    }
                                } else {
                                    image_cache.iter().enumerate().map(|(i, img)| {
                                        let image_name = img.name.clone().unwrap_or_else(|| "N/A".into());
                                        html! {
                                            <div class={if i == 0 {"carousel-item active"} else {"carousel-item"}}>
                                                <img src={format!("data:image/png;base64,{}", img.base64)} class="d-block w-100" alt={&image_name}  />
                                                <div class="carousel-caption d-none d-md-block">
                                                    <p>{image_name}</p>
                                                </div>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }}
                            </div>
                            {(!image_cache.is_empty()).then(|| html! {
                                <>
                                <button class="carousel-control-prev" type="button" data-bs-target="#map-images" data-bs-slide="prev">
                                    <span class="carousel-control-prev-icon" aria-hidden="true"></span>
                                    <span class="visually-hidden">{"Previous"}</span>
                                </button>
                                <button class="carousel-control-next" type="button" data-bs-target="#map-images" data-bs-slide="next">
                                    <span class="carousel-control-next-icon" aria-hidden="true"></span>
                                    <span class="visually-hidden">{"Next"}</span>
                                </button>
                                </>
                            })}
                        </div>
                    </div>
                    <div class="modal-footer">
                        <button type="button"
                            class="btn btn-primary">{ "Close" }</button>
                    </div>
                </div>
            </div>
        </DialogModal>
    }
}

async fn load_image(
    file_name: &str,
    map_name: Option<AttrValue>,
    points: &[Location],
) -> ImageData {
    log::debug!("Loading image {file_name} for {} points", points.len());
    // TODO:
    let file_name = if cfg!(debug_assertions) {
        format!("/assets/{file_name}")
    } else {
        format!("/xc3-enemy-compendium/assets/{file_name}")
    };
    let req = Request::get(&file_name)
        .send()
        .await
        .expect("error loading image");
    let bytes = req.binary().await.unwrap();
    let mut img = ImageReader::new(Cursor::new(bytes));
    img.set_format(ImageFormat::Png);
    let mut img = img.decode().expect("image decode");

    for point in points {
        // Draw diamonds as points
        let color = point.color.to_rgba();
        let center = (point.img_x, point.img_z);

        let mut z = 0;
        for radius in (1..=4).rev() {
            for x in center.0.saturating_sub(radius)..center.0.saturating_add(radius) {
                img.put_pixel(x, center.1.saturating_add(z), color);
                img.put_pixel(x, center.1.saturating_sub(z), color);
            }
            z += 1;
        }
    }

    let mut bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut bytes), ImageOutputFormat::Png)
        .expect("image encode");
    ImageData {
        base64: general_purpose::STANDARD.encode(bytes),
        name: map_name,
    }
}
