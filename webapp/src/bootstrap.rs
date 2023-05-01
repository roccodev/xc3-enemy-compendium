use wasm_bindgen::prelude::*;

#[wasm_bindgen(raw_module = "/xc3-enemy-compendium/static/js/bootstrap.esm.js")]
extern "C" {
    #[wasm_bindgen(js_name = Modal)]
    pub type Modal;

    #[wasm_bindgen(constructor)]
    pub fn new(e: web_sys::Element) -> Modal;

    #[wasm_bindgen(method)]
    pub fn toggle(this: &Modal);

    #[wasm_bindgen(method)]
    pub fn show(this: &Modal);

    #[wasm_bindgen(method)]
    pub fn hide(this: &Modal);
}

pub fn modal_ref(selector: &str) -> Modal {
    let document = web_sys::window().unwrap().document().unwrap();
    let modal = document.get_element_by_id(selector).unwrap();
    Modal::new(modal)
}
