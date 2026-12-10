//! Spam to Sats: the whole game as a library. Android loads it through JNI
//! (below); a browser loads it as WebAssembly (`web.rs`).

pub mod ambience;
pub mod attack;
pub mod cinema;
pub mod code;
pub mod code_src;
pub mod data;
pub mod draw;
#[cfg(not(feature = "no_donations"))]
pub mod donation_qr;
pub mod fees_data;
pub mod forknet;
pub mod fx;
pub mod game;
pub mod ops;
pub mod ui_ops;
pub mod ui_voices;
pub mod ui_sources;
pub mod ui_stake;
pub mod ui_exploit;
pub mod ui_workshop;
pub mod perks;
pub mod sats;
pub mod sim;
pub mod stake;
pub mod store;
pub mod ui;
pub mod ui_code;
pub mod ui_mine;
pub mod ui_ms;
pub mod ui_pages;
#[cfg(target_arch = "wasm32")]
pub mod web;

/// Event to run right after boot (the prologue film on a fresh campaign).
pub fn startup(g: &mut game::Game, now: i64) -> String {
    if g.p.autofilm && g.s.era == 0 && !g.p.seen.iter().any(|s| s == "postage") {
        return cinema::open(g, "postage", now);
    }
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
mod android {
    use super::*;
    use game::Game;
    use jni::objects::{JByteArray, JClass, JString};
    use jni::sys::{jboolean, jbyteArray, jfloat, jint, jlong, jstring};
    use jni::JNIEnv;
    use std::sync::Mutex;

    static GAME: Mutex<Option<Game>> = Mutex::new(None);

    fn with<R>(f: impl FnOnce(&mut Game) -> R) -> Option<R> {
        let mut lock = GAME.lock().unwrap_or_else(|e| e.into_inner());
        lock.as_mut().map(f)
    }
    fn jget(e: &mut JNIEnv, s: &JString) -> String {
        e.get_string(s).map(|x| x.into()).unwrap_or_default()
    }
    fn jout(e: &JNIEnv, s: &str) -> jstring {
        e.new_string(s).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_boot(mut e: JNIEnv, _: JClass, path: JString, lang: JString, wasm: JByteArray, now: jlong) -> jstring {
        let path = jget(&mut e, &path);
        let lang = jget(&mut e, &lang);
        let Ok(bytes) = e.convert_byte_array(wasm) else { return jout(&e, "error:core asset missing") };
        match Game::open_interactive(&path, &lang, &bytes, now) {
            Ok(mut g) => {
                let ev = startup(&mut g, now);
                *GAME.lock().unwrap_or_else(|e| e.into_inner()) = Some(g);
                jout(&e, &ev)
            }
            Err(err) => jout(&e, &format!("error:{err}")),
        }
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_frame(e: JNIEnv, _: JClass, h: jfloat, now: jlong, vo: jlong) -> jbyteArray {
        let out = with(|g| ui::render(g, h, now, vo)).unwrap_or_default();
        e.byte_array_from_slice(&out).map(|a| a.into_raw()).unwrap_or(std::ptr::null_mut())
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_frameViewport(e: JNIEnv, _: JClass, w: jfloat, h: jfloat, now: jlong, vo: jlong) -> jbyteArray {
        let out = with(|g| ui::render_viewport(g, w, h, now, vo)).unwrap_or_default();
        e.byte_array_from_slice(&out).map(|a| a.into_raw()).unwrap_or(std::ptr::null_mut())
    }
    /// Room tone to play now: kind | volume % << 8 | rate % << 16 (0: silence).
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_ambience(_: JNIEnv, _: JClass) -> jint {
        with(|g| ambience::sound(g)).unwrap_or(0)
    }
    /// Background music: volume in percent (0: silence).
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_music(_: JNIEnv, _: JClass) -> jint {
        with(|g| ambience::music(g)).unwrap_or(0)
    }
    /// Bit flags for the bridge: 1 sound, 2 haptics, 4 keep awake, 8 fullscreen,
    /// bits 4..5 orientation (0..2), bits 6..7 narration speed (0: 1×, 1: 1.25×, 2: 1.5×).
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_flags(_: JNIEnv, _: JClass) -> jint {
        with(|g| {
            let vo = match g.p.vo_speed {
                125 => 1,
                150 => 2,
                _ => 0,
            };
            (!g.p.muted) as jint
                | ((g.p.haptics as jint) << 1)
                | ((g.p.awake as jint) << 2)
                | ((g.p.fullscreen as jint) << 3)
                | ((if g.p.orientation <= 2 { g.p.orientation as jint } else { 0 }) << 4)
                | (vo << 6)
        })
        .unwrap_or(3)
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_down(e: JNIEnv, _: JClass, x: jfloat, y: jfloat, now: jlong) -> jstring {
        let out = with(|g| ui::press(g, x, y, now)).unwrap_or_default();
        jout(&e, &out)
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_beginSlide(_: JNIEnv, _: JClass, x: jfloat, y: jfloat) -> jboolean {
        with(|g| ui::begin_slide(g, x, y)).unwrap_or(false) as jboolean
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_drag(_: JNIEnv, _: JClass, dy: jfloat) {
        with(|g| ui::drag(g, dy));
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_immediate(_: JNIEnv, _: JClass) -> jboolean {
        with(|g| ui::immediate(g)).unwrap_or(false) as jboolean
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_uiInterval(_: JNIEnv, _: JClass) -> jint {
        with(|g| jint::from(g.ui_interval_ms())).unwrap_or(33)
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_flush(_: JNIEnv, _: JClass, now: jlong) {
        with(|g| {
            g.tick(now);
            g.save(now);
        });
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_resume(_: JNIEnv, _: JClass, now: jlong) {
        with(|g| {
            let dt = (now - g.last_real) as f64 / 1000.0;
            g.last_real = now;
            if dt > 1.0 {
                g.queue_away(dt, now);
            }
            g.save(now);
        });
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_back(e: JNIEnv, _: JClass, now: jlong) -> jstring {
        let out = with(|g| {
            let (handled, ev) = ui::back(g, now);
            if handled {
                if ev.is_empty() { "ok".to_string() } else { ev }
            } else {
                String::new()
            }
        })
        .unwrap_or_default();
        jout(&e, &out)
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_importSave(mut e: JNIEnv, _: JClass, json: JString, now: jlong) -> jboolean {
        let json = jget(&mut e, &json);
        with(|g| g.import_json(&json, now)).unwrap_or(false) as jboolean
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_exportSave(e: JNIEnv, _: JClass, now: jlong) -> jstring {
        let out = with(|g| g.export_json(now)).unwrap_or_default();
        jout(&e, &out)
    }
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_uiLang(e: JNIEnv, _: JClass) -> jstring {
        let out = with(|g| g.p.lang.clone()).unwrap_or_else(|| "en".into());
        jout(&e, &out)
    }
    /// "seconds\ntitle\ntext" for the node-down notification, or empty.
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_nodeAlert(e: JNIEnv, _: JClass) -> jstring {
        let out = with(|g| g.node_alert()).unwrap_or_default();
        jout(&e, &out)
    }
    /// A horizontal slide over a film: moves it back and forth. Returns a
    /// narration command when the finger lifts.
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_scrub(e: JNIEnv, _: JClass, dx: jfloat, done: jboolean, now: jlong) -> jstring {
        let out = with(|g| ui::slide(g, dx, done != 0, now)).unwrap_or_default();
        jout(&e, &out)
    }
    /// The named controls on screen, for screen readers: one per line,
    /// "x<TAB>y<TAB>w<TAB>h<TAB>label", in the game's own coordinates.
    #[no_mangle]
    pub extern "system" fn Java_dev_hashatlas_game_Native_a11y(e: JNIEnv, _: JClass) -> jstring {
        let out = with(|g| {
            let mut rows = String::new();
            for (i, label) in ui::a11y_controls(g) {
                let h = &g.hits[i];
                rows.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", h.x, h.y, h.w, h.h, label.replace(['\t', '\n'], " ")));
            }
            rows
        })
        .unwrap_or_default();
        jout(&e, &out)
    }
}
