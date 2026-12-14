use std::process::{Command, exit};

fn main() {
    let build = Command::new("wasm-pack")
        .args(["build", "--target", "web", "--out-dir", "pkg"])
        .status()
        .expect("failed to run wasm-pack make sure its installed");

    if !build.success() {
        eprintln!("wasm-pack build failed");
        exit(1);
    }
    
    let server = Command::new("python")
        .args(["-m", "http.server", "8000"])
        .status()
        .expect("failed to run python server");

    if !server.success() {
        eprintln!("running python server failed");
        exit(1);
    }
    
    let browser_open = Command::new("xdg-open")
        .args(["http://localhost:8000"])
        .status()
        .expect("failed to open http://localhost:8000 in browser");

    if !browser_open.success() {
        println!("failed to load page with xdg-open, try opening browser manually on http://localhost:8000");
    }

}
