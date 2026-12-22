# Bad Apple on a GitHub contribution graph

**Live demo: https://badapple.quincyx81.dev** (click anywhere to start)

[Bad Apple!!](https://en.wikipedia.org/wiki/Bad_Apple!!) played on a copy of my GitHub profile page, with the contribution graph replaced by a canvas. Written in Rust, compiled to WebAssembly.

## How it works

1. `ffmpeg` scales the video to 53×40 at 30 FPS and reduces it to three shades of gray.
2. The WASM module loads the raw frames (`assets/badapple.bin`, one byte per cell).
3. It draws each frame as rounded squares in GitHub's greens, synced to the audio time.

## Requirements

- Rust 1.85 or newer (edition 2024), installed with [rustup](https://rustup.rs)
- `wasm-pack`
- `ffmpeg`, `curl`, `python3`
- `xdg-open` (Linux desktop)

On Ubuntu:

```bash
sudo apt install rustup ffmpeg curl python3 xdg-utils build-essential
rustup default stable
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
export PATH="$HOME/.cargo/bin:$PATH"
```

## Run

```bash
git clone https://github.com/quincyx81/bad-apple-wasm.git
cd bad-apple-wasm
cargo run
```

`cargo run` downloads the video if it is missing, generates the frames, builds the WASM package into `pkg/` and serves the page at http://localhost:8000. Click the page to start playback.

On a machine without a desktop, build once with `cargo run`. If it stops at `xdg-open`, the build has already finished; serve the folder with `python3 -m http.server 8000`.

## Deploy

The site is static. Copy `index.html`, `assets/` and `pkg/` to your web server's root, for example with nginx:

```bash
sudo mkdir -p /var/www/badapple
sudo cp -r index.html assets pkg /var/www/badapple/
```

## Changelog

### 2026-12-22

- [x] Force dark theme regardless of browser theme (`data-color-mode="dark"` in `index.html`)

## Disclaimer

A fan project, not affiliated with or endorsed by GitHub. Bad Apple!! belongs to its original creators.
