use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_ogg(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.extension().and_then(|s| s.to_str()) == Some("ogg") {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                out.push((format!("{prefix}/{stem}"), p));
            }
        }
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap().canonicalize().unwrap();
    let assets = root.join("android/assets");
    let icon = root.join("android/res/drawable/icon.png");
    let core_wasm = assets.join("core.wasm");

    println!("cargo:rerun-if-changed={}", core_wasm.display());
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", assets.join("fonts").display());
    println!("cargo:rerun-if-changed={}", assets.join("media").display());
    println!("cargo:rerun-if-changed={}", assets.join("vo/en").display());
    println!("cargo:rerun-if-changed={}", assets.join("vo/es").display());

    assert!(
        core_wasm.is_file(),
        "missing {}: build core first with `(cd core && cargo build --release --target wasm32-unknown-unknown --features host_hash) && cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm`",
        core_wasm.display()
    );

    let mut voices = Vec::new();
    collect_ogg(&assets.join("vo/en"), "en", &mut voices);
    collect_ogg(&assets.join("vo/es"), "es", &mut voices);

    let mut code = String::new();
    let q = |p: &Path| format!("{:?}", p.to_str().expect("utf-8 asset path"));

    code.push_str(&format!("pub static CORE_WASM: &[u8] = include_bytes!({});\n", q(&core_wasm)));
    code.push_str(&format!("pub static ICON_PNG: &[u8] = include_bytes!({});\n", q(&icon)));
    code.push_str(&format!("pub static FONT_BODY: &[u8] = include_bytes!({});\n", q(&assets.join("fonts/body.ttf"))));
    code.push_str(&format!("pub static FONT_HEAD: &[u8] = include_bytes!({});\n", q(&assets.join("fonts/head.ttf"))));
    code.push_str(&format!("pub static FONT_MONO: &[u8] = include_bytes!({});\n", q(&assets.join("fonts/mono.ttf"))));
    code.push_str(&format!("pub static FONT_MONOBOLD: &[u8] = include_bytes!({});\n", q(&assets.join("fonts/monobold.ttf"))));
    code.push_str(&format!("pub static FONT_DISPLAY: &[u8] = include_bytes!({});\n", q(&assets.join("fonts/display.ttf"))));

    for (const_name, file) in [
        ("SFX_TAP", "tap.wav"),
        ("SFX_BUY", "buy.wav"),
        ("SFX_REWARD", "reward.wav"),
        ("SFX_CLICK", "click.wav"),
        ("SFX_DENY", "deny.wav"),
        ("SFX_ERA", "era.wav"),
        ("ROOM_FAN", "room_fan.ogg"),
        ("ROOM_ASIC", "room_asic.ogg"),
        ("MUSIC_M4A", "music.m4a"),
    ] {
        code.push_str(&format!(
            "pub static {const_name}: &[u8] = include_bytes!({});\n",
            q(&assets.join("media").join(file))
        ));
    }

    code.push_str("pub fn voice_ogg(key: &str) -> Option<&'static [u8]> {\n    match key {\n");
    for (key, path) in &voices {
        code.push_str(&format!("        {key:?} => Some(include_bytes!({})),\n", q(path)));
    }
    code.push_str("        _ => None,\n    }\n}\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("assets_gen.rs"), code).unwrap();
}
