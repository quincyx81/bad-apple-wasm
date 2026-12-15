use wasm_bindgen::{JsCast, JsValue, prelude::*};
use web_sys::{window, HtmlCanvasElement, CanvasRenderingContext2d};


const COLS: u32 = 53;
const ROWS: u32 = 40; // 53 x 40 (4:3)
const CELL_SIDE: f64 = 10.0; // px
const GAP: f64 = 3.0; // px
const CORN_RADIUS: f64 = 2.0; // px

#[wasm_bindgen(start)]
pub fn run() {
    let win = window().expect("no window");
    let doc = win.document().expect("no document");

    let canvas_element = doc.get_element_by_id("bad-apple")
        .expect("canvas #bad-apple not found");
    
    let canvas: HtmlCanvasElement = canvas_element.
        dyn_into()
        .expect("element is not a canvas");

    let context = canvas
        .get_context("2d")
        .expect("get context failed")
        .expect("2d context is not available")
        .dyn_into::<CanvasRenderingContext2d>()
        .expect("context is not CanvasRenderingContext2d");
    
    context.set_fill_style(&JsValue::from_str("#151b23"));
    
    for row in 0..ROWS {
        for col in 0..COLS {
            let x = col as f64 * (CELL_SIDE + GAP);
            let y = row as f64 * (CELL_SIDE + GAP);
            
            rounded_rect(&context, x, y);
            context.fill();
        }
    }
}

fn rounded_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64) {

    // lil bit simplification to not write tons of unreadable code 
    let w = CELL_SIDE;
    let h = CELL_SIDE;
    let r = CORN_RADIUS;

    ctx.begin_path();

    // Start at top-left after the rounded corner
    ctx.move_to(x + r, y);

    // Top edge to top-right corner
    ctx.line_to(x + w - r, y);
    // Top-right rounded corner: arc from top edge to right edge
    ctx.arc_to(x + w, y, x + w, y + r, r).unwrap();

    // Right edge down to bottom-right corner
    ctx.line_to(x + w, y + h - r);
    // Bottom-right rounded corner
    ctx.arc_to(x + w, y + h, x + w - r, y + h, r).unwrap();

    // Bottom edge left to bottom-left corner
    ctx.line_to(x + r, y + h);
    // Bottom-left rounded corner
    ctx.arc_to(x, y + h, x, y + h - r, r).unwrap();

    // Left edge up to top-left corner
    ctx.line_to(x, y + r);
    // Top-left rounded corner
    ctx.arc_to(x, y, x + r, y, r).unwrap();

    ctx.close_path();
}

