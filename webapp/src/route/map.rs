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

pub struct ImageData {
    base64: String,
    name: Option<AttrValue>,
}

// Adapted from https://github.com/barlog-m/yew-bootsrap-modal-example
pub struct EnemyLocationViewer {
    modal: Option<Modal>,
    modal_container: NodeRef,
    bootstrap_hide_listener: Option<Closure<dyn Fn(Event)>>,
    image_cache: Vec<ImageData>,
    loading: bool,
}

pub enum ViewerMessage {
    Hide,
    Show,
    ImageLoadComplete(ImageData),
}

// TODO: pass close callback to parent so it can update state

impl EnemyLocationViewer {
    fn load_images(&self, ctx: &Context<Self>) {
        let mut by_map: HashMap<String, Vec<Location>> = HashMap::new();
        for point in &ctx.props().points {
            by_map
                .entry(point.file_name.to_string())
                .or_default()
                .push(point.clone());
        }

        for (file_name, locs) in by_map {
            ctx.link().send_future(async move {
                let img = load_image(
                    &file_name,
                    locs.first().and_then(|l| l.map_name.clone()),
                    &locs,
                )
                .await;
                ViewerMessage::ImageLoadComplete(img)
            });
        }
    }
}

impl Component for EnemyLocationViewer {
    type Message = ViewerMessage;
    type Properties = ViewerProps;

    fn create(ctx: &Context<Self>) -> Self {
        Self {
            modal: None,
            image_cache: Vec::new(),
            loading: false,
            modal_container: NodeRef::default(),
            bootstrap_hide_listener: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            ViewerMessage::Hide => {
                self.modal.as_ref().unwrap().hide();
                ctx.props().hide_callback.emit(());
            }
            ViewerMessage::Show => {
                self.modal.as_ref().unwrap().show();
                if self.image_cache.is_empty() && !self.loading {
                    self.loading = true;
                    self.load_images(ctx);
                }
            }
            ViewerMessage::ImageLoadComplete(img) => self.image_cache.push(img),
        }
        true
    }

    fn changed(&mut self, ctx: &Context<Self>, old_props: &Self::Properties) -> bool {
        let new_props = ctx.props();
        if old_props.open != new_props.open {
            if new_props.open {
                ctx.link().send_message(ViewerMessage::Show);
            } else {
                ctx.link().send_message(ViewerMessage::Hide);
            }
        }
        true
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let on_click_close = ctx.link().callback(|_: _| ViewerMessage::Hide);
        html! {
            <div class="modal" id="enemy-location" tabindex="-1" ref={self.modal_container.clone()}
                data-bs-backdrop="static" data-bs-keyboard="false">
                <div class="modal-dialog modal-dialog-centered">
                    <div class="modal-content">
                        <div class="modal-body">
                            <div id="map-images" class="carousel slide" data-bs-wrap={"false"}>
                                <div class="carousel-inner">
                                    {if self.image_cache.is_empty() {
                                        html!{
                                            <div class={"carousel-item active"}>
                                                <figure class="text-center">
                                                    <h1 class="display-3">{"Loading..."}</h1>
                                                </figure>
                                            </div>
                                        }
                                    } else {
                                        self.image_cache.iter().enumerate().map(|(i, img)| {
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
                                {(!self.image_cache.is_empty()).then(|| html! {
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
                                class="btn btn-primary"
                                onclick={on_click_close}>{ "Close" }</button>
                        </div>
                    </div>
                </div>
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, first_render: bool) {
        if first_render {
            self.modal = Some(crate::bootstrap::modal_ref("enemy-location"));
            if let Some(element) = self.modal_container.cast::<HtmlElement>() {
                let callback = ctx.link().callback(|_: Event| ViewerMessage::Hide);
                let listener =
                    Closure::<dyn Fn(Event)>::wrap(Box::new(move |e: Event| callback.emit(e)));
                // We disable automatic closing (when the user clicks outside the modal or presses the escape key)
                // to close it from the Yew side, while also updating the parent's state
                element
                    .add_event_listener_with_callback(
                        "hidePrevented.bs.modal",
                        listener.as_ref().unchecked_ref(),
                    )
                    .unwrap();
                self.bootstrap_hide_listener = Some(listener);
            }
            if ctx.props().open {
                ctx.link().send_message(ViewerMessage::Show);
            }
        }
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
