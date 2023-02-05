use std::{collections::HashMap, io::Cursor};

use base64::{engine::general_purpose, write::EncoderWriter, Engine};
use gloo_net::http::Request;
use image::{io::Reader as ImageReader, GenericImage, ImageOutputFormat, Pixel, Rgb, Rgba};
use yew::prelude::*;

use crate::bootstrap::Modal;

#[derive(Properties, PartialEq, Debug)]
pub struct ViewerProps {
    pub points: Vec<Location>,
    pub open: bool,
}

#[derive(PartialEq, Clone, Debug)]
pub struct Location {
    pub file_name: AttrValue,
    pub img_x: u32,
    pub img_z: u32,
    pub color: Rgb<u8>,
}

pub struct ImageData {
    base64: String,
}

// Adapted from https://github.com/barlog-m/yew-bootsrap-modal-example
pub struct EnemyLocationViewer {
    modal: Option<Modal>,
    image_cache: Vec<ImageData>,
    loading: bool,
}

pub enum ViewerMessage {
    Hide,
    Show,
    ImageLoadComplete(ImageData),
}

impl EnemyLocationViewer {
    fn toggle(&self, props: &ViewerProps) {
        if props.open {
            self.show()
        } else {
            self.hide()
        }
    }

    fn show(&self) {
        self.modal.as_ref().unwrap().show();
    }

    fn hide(&self) {
        self.modal.as_ref().unwrap().hide();
    }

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
                let img = load_image(&file_name, &locs).await;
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
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            ViewerMessage::Hide => {
                self.hide();
            }
            ViewerMessage::Show => {
                self.show();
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
            <div class="modal" id="enemy-location" tabindex="-1">
                <div class="modal-dialog modal-dialog-centered">
                    <div class="modal-content">
                        <div class="modal-body">
                            <div id="map-images" class="carousel slide">
                                <div class="carousel-inner">
                                    {self.image_cache.iter().enumerate().map(|(i, img)| html! {
                                        <div class={if i == 0 {"carousel-item active"} else {"carousel-item"}}>
                                            <img src={format!("data:image/png;base64,{}", img.base64)}class="d-block w-100" alt="TODO - region name"  />
                                        </div>
                                    }).collect::<Html>()}
                                </div>
                                <button class="carousel-control-prev" type="button" data-bs-target="#map-images" data-bs-slide="prev">
                                    <span class="carousel-control-prev-icon" aria-hidden="true"></span>
                                    <span class="visually-hidden">{"Previous"}</span>
                                </button>
                                <button class="carousel-control-next" type="button" data-bs-target="#map-images" data-bs-slide="next">
                                    <span class="carousel-control-next-icon" aria-hidden="true"></span>
                                    <span class="visually-hidden">{"Next"}</span>
                                </button>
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
            if ctx.props().open {
                ctx.link().send_message(ViewerMessage::Show);
            }
        }
    }
}

async fn load_image(file_name: &str, points: &[Location]) -> ImageData {
    log::debug!("Loading image {file_name} for {} points", points.len());
    let req = Request::get(file_name)
        .send()
        .await
        .expect("error loading image");
    let bytes = req.binary().await.unwrap();
    let mut img = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .decode()
        .expect("image decode");

    for point in points {
        // TODO: draw circle instead
        let top = (point.img_x - 5, point.img_z - 5);
        let bottom = (point.img_x + 5, point.img_z + 5);
        for x in top.0..=bottom.0 {
            for z in top.1..=bottom.1 {
                img.put_pixel(x, z, point.color.to_rgba());
            }
        }
    }

    let mut bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut bytes), ImageOutputFormat::Png)
        .expect("image encode");
    ImageData {
        base64: general_purpose::STANDARD.encode(bytes),
    }
}
