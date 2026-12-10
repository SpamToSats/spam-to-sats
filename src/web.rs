//! The game as a WebAssembly module for a browser page (see `web/`).
//!
//! No bindings generator: a handful of plain functions. Text and frames come
//! back in one shared buffer (`ha_out` + the length each call returns), and
//! the page passes text in through memory it asks for with `ha_alloc`.

use crate::game::Game;
use crate::{ambience, startup, ui};
use std::sync::Mutex;

static GAME: Mutex<Option<Game>> = Mutex::new(None);
static OUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());

fn with<R>(f: impl FnOnce(&mut Game) -> R) -> Option<R> {
    let mut lock = GAME.lock().unwrap_or_else(|e| e.into_inner());
    lock.as_mut().map(f)
}
fn out(data: Vec<u8>) -> usize {
    let n = data.len();
    *OUT.lock().unwrap_or_else(|e| e.into_inner()) = data;
    n
}
unsafe fn text(ptr: *const u8, len: usize) -> String {
    String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len)).into_owned()
}

#[no_mangle]
pub extern "C" fn ha_alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
/// # Safety
/// `ptr` must come from `ha_alloc(n)`.
#[no_mangle]
pub unsafe extern "C" fn ha_free(ptr: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(ptr, 0, n.max(1)));
}
#[no_mangle]
pub extern "C" fn ha_out() -> *const u8 {
    OUT.lock().unwrap_or_else(|e| e.into_inner()).as_ptr()
}
/// Something the page had stored (a save, the preferences), before `ha_boot`.
/// # Safety
/// Both ranges must be readable.
#[no_mangle]
pub unsafe extern "C" fn ha_preload(name: *const u8, name_len: usize, data: *const u8, data_len: usize) {
    crate::store::preload(&text(name, name_len), std::slice::from_raw_parts(data, data_len).to_vec());
}
/// # Safety
/// `lang` must be readable for `lang_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ha_boot(lang: *const u8, lang_len: usize, now: f64) -> usize {
    let lang = text(lang, lang_len);
    let now = now as i64;
    let ev = match Game::open_interactive("", &lang, &[], now) {
        Ok(mut g) => {
            let ev = startup(&mut g, now);
            *GAME.lock().unwrap_or_else(|e| e.into_inner()) = Some(g);
            ev
        }
        Err(e) => format!("error:{e}"),
    };
    out(ev.into_bytes())
}
#[no_mangle]
pub extern "C" fn ha_frame(h: f32, now: f64, vo: f64) -> usize {
    out(with(|g| ui::render(g, h, now as i64, vo as i64)).unwrap_or_default())
}
#[no_mangle]
pub extern "C" fn ha_frame_viewport(w: f32, h: f32, now: f64, vo: f64) -> usize {
    out(with(|g| ui::render_viewport(g, w, h, now as i64, vo as i64)).unwrap_or_default())
}
#[no_mangle]
pub extern "C" fn ha_down(x: f32, y: f32, now: f64) -> usize {
    out(with(|g| ui::press(g, x, y, now as i64)).unwrap_or_default().into_bytes())
}
#[no_mangle]
pub extern "C" fn ha_begin_slide(x: f32, y: f32) -> i32 {
    with(|g| ui::begin_slide(g, x, y)).unwrap_or(false) as i32
}
#[no_mangle]
pub extern "C" fn ha_drag(dy: f32) {
    with(|g| ui::drag(g, dy));
}
#[no_mangle]
pub extern "C" fn ha_scrub(dx: f32, done: i32, now: f64) -> usize {
    out(with(|g| ui::slide(g, dx, done != 0, now as i64)).unwrap_or_default().into_bytes())
}
#[no_mangle]
pub extern "C" fn ha_immediate() -> i32 {
    with(|g| ui::immediate(g)).unwrap_or(false) as i32
}
#[no_mangle]
pub extern "C" fn ha_flush(now: f64) {
    with(|g| {
        g.tick(now as i64);
        g.save(now as i64);
    });
}
#[no_mangle]
pub extern "C" fn ha_resume(now: f64) {
    let now = now as i64;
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
pub extern "C" fn ha_back(now: f64) -> usize {
    let ev = with(|g| {
        let (handled, ev) = ui::back(g, now as i64);
        if !handled {
            String::new()
        } else if ev.is_empty() {
            "ok".to_string()
        } else {
            ev
        }
    })
    .unwrap_or_default();
    out(ev.into_bytes())
}
/// # Safety
/// `json` must be readable for `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn ha_import(json: *const u8, len: usize, now: f64) -> i32 {
    let json = text(json, len);
    with(|g| g.import_json(&json, now as i64)).unwrap_or(false) as i32
}
#[no_mangle]
pub extern "C" fn ha_export(now: f64) -> usize {
    out(with(|g| g.export_json(now as i64)).unwrap_or_default().into_bytes())
}
#[no_mangle]
pub extern "C" fn ha_lang() -> usize {
    out(with(|g| g.p.lang.clone()).unwrap_or_else(|| "en".into()).into_bytes())
}
/// Room tone: kind | volume % << 8 | rate % << 16; 0 is silence.
#[no_mangle]
pub extern "C" fn ha_ambience() -> i32 {
    with(|g| ambience::sound(g)).unwrap_or(0)
}
/// Background music: volume in percent; 0 is silence.
#[no_mangle]
pub extern "C" fn ha_music() -> i32 {
    with(|g| ambience::music(g)).unwrap_or(0)
}
/// 1 sound, 2 haptics, 4 keep awake, 8 fullscreen, bits 4..5 orientation, bits 6..7 narration speed.
#[no_mangle]
pub extern "C" fn ha_flags() -> i32 {
    with(|g| {
        let vo = match g.p.vo_speed {
            125 => 1,
            150 => 2,
            _ => 0,
        };
        (!g.p.muted) as i32
            | ((g.p.haptics as i32) << 1)
            | ((g.p.awake as i32) << 2)
            | ((g.p.fullscreen as i32) << 3)
            | ((if g.p.orientation <= 2 { g.p.orientation as i32 } else { 0 }) << 4)
            | (vo << 6)
    })
    .unwrap_or(3)
}

#[no_mangle]
pub extern "C" fn ha_ui_interval() -> i32 {
    with(|g| i32::from(g.ui_interval_ms())).unwrap_or(33)
}

/// The named controls on screen, for the page's keyboard and screen-reader
/// layer: one per line, "x<TAB>y<TAB>w<TAB>h<TAB>px<TAB>py<TAB>label" in the
/// game's own coordinates, where (px, py) is a point a tap sends to it.
#[no_mangle]
pub extern "C" fn ha_a11y() -> usize {
    let rows = with(|g| {
        let mut rows = String::new();
        for (i, label) in ui::a11y_controls(g) {
            let Some((px, py)) = ui::a11y_point(g, i) else { continue };
            let h = &g.hits[i];
            rows.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", h.x, h.y, h.w, h.h, px, py, label.replace(['\t', '\n'], " ")));
        }
        rows
    })
    .unwrap_or_default();
    out(rows.into_bytes())
}
