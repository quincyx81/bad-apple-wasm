use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen(start)]
pub fn run() {
    let win = window().expect("no window");
    let doc = win.document().expect("no document");
    web_sys::console::log_1(&doc.title().into());

    let tbody = doc
        .query_selector("tbody")
        .expect("query selector failed")
        .expect("tbody not found");

    // tbody.set_inner_html("");
    // let td = doc.create_element("td").expect("create td failed");
    // td.set_attribute("colspan", "53").expect("set colspan failed"); // match header columns later

    // let canvas = doc.create_element("canvas").expect("create canvas failed");
    // canvas.set_id("bad-apple");

    // td.append_child(&canvas).expect("append canvas to td failed");

    // let tr = doc.create_element("tr").expect("create tr failed");
    // tr.append_child(&td).expect("append td to tr failed");

    // tbody.append_child(&tr).expect("append tr to tbody failed");
    // tbody.append_child(&tr).expect("append tr to tbody failed");
}
