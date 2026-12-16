use wasm_bindgen_futures::JsFuture;
use wasm_bindgen::{JsCast, JsValue, prelude::*};
use web_sys::{window, Window, HtmlCanvasElement, CanvasRenderingContext2d, HtmlAudioElement};
use std::rc::Rc;

const FPS: u32 = 30;
const COLS: u32 = 53;
const ROWS: u32 = 40; // 53 x 40 (4:3)
const CELL_SIDE: f64 = 10.0; // px
const GAP: f64 = 3.0; // px
const CORN_RADIUS: f64 = 2.0; // px

#[wasm_bindgen(start)]
pub async fn run() {
    let win = window().expect("no window");
    let doc = win.document().expect("no document");
    let bytes = get_badapple_bytes(&win).await;
    
    let audio: HtmlAudioElement = doc
        .get_element_by_id("bad-apple-audio")
        .expect("audio element not found")
        .dyn_into()
        .expect("element is not an audio element");

    audio.set_volume(0.15);

    let canvas_element = doc.get_element_by_id("bad-apple")
        .expect("canvas #bad-apple not found");
    
    let canvas: HtmlCanvasElement = canvas_element.
        dyn_into()
        .expect("element is not a canvas");

    let grid_width = COLS as f64 * CELL_SIDE + (COLS - 1) as f64 * GAP;
    let grid_height = ROWS as f64 * CELL_SIDE + (COLS - 1) as f64 * GAP;
    
    canvas.set_width(grid_width as u32 );
    canvas.set_height(grid_height as u32);

    let context = canvas
        .get_context("2d")
        .expect("get context failed")
        .expect("2d context is not available")
        .dyn_into::<CanvasRenderingContext2d>()
        .expect("context is not CanvasRenderingContext2d");


    let total_frames = bytes.len() / (COLS * ROWS) as usize;
    
    // ATTENTION!!! NOT FOR LARPING EYES 
    // Share bytes with the interval closure
    let bytes_rc = Rc::new(bytes);
    let ctx_clone = context.clone();
    let audio_for_interval = audio.clone();

    let callback = Closure::wrap(Box::new(move || {
        let current_time = audio_for_interval.current_time();
        let frame_index = (current_time * FPS as f64) as usize;

        // Loop when audio reaches the end
        if frame_index >= total_frames {
            audio_for_interval.set_current_time(0.0);
            draw_frame(&ctx_clone, &bytes_rc[..], 0, grid_width, grid_height);
        } else {
            draw_frame(&ctx_clone, &bytes_rc[..], frame_index, grid_width, grid_height);
        }
    }) as Box<dyn FnMut()>);

    win.set_interval_with_callback_and_timeout_and_arguments_0(
        callback.as_ref().unchecked_ref(),
        (1000 / FPS) as i32,
    )
    .expect("failed to set interval");

    callback.forget();
    
    // add listener to start audio
    let audio_clone = audio.clone();
    let start_audio_closure = Closure::wrap(Box::new(move || {
        // Click anywhere: start audio (ignore any previous errors)
        let _ = audio_clone.play();
    }) as Box<dyn FnMut()>);

    doc.add_event_listener_with_callback("click", start_audio_closure.as_ref().unchecked_ref())
        .expect("failed to add click listener");

    start_audio_closure.forget();

}

fn draw_frame(ctx: &CanvasRenderingContext2d, bytes: &[u8], frame_index: usize, w: f64, h: f64) {
    let frame_size = (COLS * ROWS) as usize;
    let frame = &bytes[frame_index * frame_size .. (frame_index + 1) * frame_size];

    ctx.clear_rect(0.0, 0.0, w, h);
    ctx.set_fill_style(&JsValue::from_str("#0d1117"));
    ctx.fill_rect(0.0, 0.0, w, h);

    // colors: value -> color
    let groups = [
        (0u8, "#151b23"),
        (128u8, "#196c2e"),
        (255u8, "#56d364"),
    ];

    for (value, color) in groups.iter() {
        ctx.begin_path();

        for row in 0..ROWS {
            for col in 0..COLS {
                let idx = (row * COLS + col) as usize;
                if frame[idx] == *value {
                    let x = col as f64 * (CELL_SIDE + GAP);
                    let y = row as f64 * (CELL_SIDE + GAP);
                    rounded_rect(&ctx, x, y); // only appends path
                }
            }
        }

        ctx.set_fill_style(&JsValue::from_str(color));
        ctx.fill();
    }
}

async fn get_badapple_bytes(window: &Window) -> Vec<u8> {
    let resp_promise = window
        .fetch_with_str("assets/badapple.bin");

    let resp_value = JsFuture::from(resp_promise)
        .await
        .expect("await fetch failed");

    let resp: web_sys::Response = resp_value
        .dyn_into()
        .expect("not a Response");

    let buffer_promise = resp.array_buffer().expect("array_buffer failed");

    let buffer = JsFuture::from(buffer_promise)
        .await
        .expect("await buffer failed");

    js_sys::Uint8Array::new(&buffer).to_vec()
}

fn rounded_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64) {

    // lil bit simplification to not write tons of unreadable code 
    let w = CELL_SIDE;
    let h = CELL_SIDE;
    let r = CORN_RADIUS;

    // ctx.begin_path();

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

