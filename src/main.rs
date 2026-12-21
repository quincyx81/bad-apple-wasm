use std::path::Path;
use std::process::{Command, exit};

const WIDTH: u32 = 53;
const HEIGHT: u32 = 40;
const FPS: u32 = 30;

const MP4_PATH: &str = "assets/badapple.mp4";
const BIN_PATH: &str = "assets/badapple.bin";
const INDEX_PATH: &str = "index.html";

const MP4_SOURCE_URL: &str = "https://files.quincyx81.dev/badapple.mp4";
const INDEX_URL: &str = "https://badapple.quincyx81.dev";


fn main() {
    prepare_quantized_frames();
    build_wasm_and_serve();
}

fn prepare_quantized_frames() {
    if Path::new(BIN_PATH).exists() {
        println!("quantized frames already exist: {BIN_PATH}");
        return;
    }

    if !Path::new(MP4_PATH).exists() {
        println!("missing {MP4_PATH}, downloading source...");

        let download = Command::new("curl")
            .args(["-L", "-o", MP4_PATH, MP4_SOURCE_URL])
            .status()
            .expect("failed to run curl, install curl or download the mp4 manually");

        if !download.success() {
            eprintln!("curl download failed");
            exit(1);
        }
    }

    println!("running ffmpeg quantization...");
    const LEVELS: [u8; 5] = [0, 64, 128, 192, 255];
    let lutyuv_string = build_lutyuv_expr(&LEVELS);
    let filter = format!(
        "scale={WIDTH}:{HEIGHT},fps={FPS},format=gray,{lutyuv_string}"
    );

    let ffmpeg = Command::new("ffmpeg")
        .args([
            "-y", "-v", "error",
            "-i", MP4_PATH, "-vf",
            filter.as_str(), "-an", "-f",
            "rawvideo", "-pix_fmt", "gray",
            BIN_PATH,
        ])
        .status()
        .expect("failed to run ffmpeg, make sure ffmpeg is installed");

    if !ffmpeg.success() {
        eprintln!("ffmpeg quantization failed");
        exit(1);
    }

    println!("quantized frames saved: {BIN_PATH}");
}

fn build_lutyuv_expr(levels: &[u8]) -> String {
    let mut expr = String::new();

    for i in (1..levels.len()).rev() {
        let threshold = (levels[i - 1] as u32 + levels[i] as u32) / 2;
        expr.push_str(&format!("if(gt(val,{}),{},", threshold, levels[i]));
    }

    expr.push_str(&format!("{}", levels[0]));
    expr.push_str(&")".repeat(levels.len() - 1));

    format!("lutyuv=y='{}'", expr)
}

fn build_wasm_and_serve() {
    if !Path::new(INDEX_PATH).exists() {
        println!("missing {INDEX_PATH}, downloading...");

        let download = Command::new("curl")
            .args(["-fL", "--remove-on-error", "-o", INDEX_PATH, INDEX_URL])
            .status()
            .expect("failed to run curl, install curl or download index.html manually");

        if !download.success() {
            eprintln!("failed to download {INDEX_PATH}");
            exit(1);
        }
    }

    let build = Command::new("wasm-pack")
        .args(["build", "--target", "web", "--out-dir", "pkg"])
        .status()
        .expect("failed to run wasm-pack, make sure it is installed");

    if !build.success() {
        eprintln!("wasm-pack build failed");
        exit(1);
    }

    let server = Command::new("python3")
        .args(["-m", "http.server", "8000"])
        .spawn()
        .expect("failed to run python server, make sure python3 is installed");

    let browser_open = Command::new("xdg-open")
        .arg("http://localhost:8000")
        .status()
        .expect("failed to run xdg-open");

    if !browser_open.success() {
        println!("failed to load page with xdg-open, open http://localhost:8000 manually");
    }

    println!("serving on http://localhost:8000, Ctrl-C to stop");

    // Keep the parent alive until the server process exits.
    let _ = server.wait_with_output();
}
