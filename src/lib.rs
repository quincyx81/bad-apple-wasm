use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen(start)]
pub fn run() {
    let win = window().expect("no window");
    let doc = win.document().expect("no document");
    web_sys::console::log_1(&doc.title().into());
}
