//! Dumps every film as a sequence of display lists, for rendering to video.
//! Usage: cargo run --release --example films <lang> <fps> <out dir> [only id]
use hash_atlas::cinema;
use hash_atlas::game::*;
use hash_atlas::ui;
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lang = a.get(1).map(String::as_str).unwrap_or("es");
    let fps: i64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(10);
    let out = a.get(3).cloned().unwrap_or_else(|| "out/films".into());
    let only = a.get(4).cloned();
    std::fs::create_dir_all(&out).unwrap();
    let wasm = std::fs::read("android/assets/core.wasm").unwrap();
    let t0: i64 = 1_800_000_000_000;
    for f in cinema::all_films() {
        if only.as_deref().is_some_and(|o| o != f.id) {
            continue;
        }
        let dir = std::env::temp_dir().join(format!("atlas-films-{}-{}", std::process::id(), f.id));
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = Game::open(dir.to_str().unwrap(), lang, &wasm, t0).unwrap();
        g.p.voice = true;
        g.p.muted = false;
        cinema::open(&mut g, f.id, t0);
        let total = cinema::total_ms_for(f, g.en()) + 1500;
        let mut file = std::io::BufWriter::new(std::fs::File::create(format!("{out}/{}.frames", f.id)).unwrap());
        let mut n = 0;
        let mut t = 0;
        while t <= total {
            let frame = ui::render(&mut g, 845.0, t0 + t, t.min(total - 1500));
            file.write_all(&(frame.len() as u32).to_le_bytes()).unwrap();
            file.write_all(&frame).unwrap();
            n += 1;
            t = n * 1000 / fps;
        }
        println!("{} {} {}", f.id, n, total);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
