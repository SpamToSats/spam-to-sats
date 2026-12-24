#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod painter;

mod assets {
    include!(concat!(env!("OUT_DIR"), "/assets_gen.rs"));
}

use std::env;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "windows"))]
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use hash_atlas::game::Game;
use hash_atlas::{ambience, startup, ui};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, Touch, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Fullscreen, Icon, Theme, Window, WindowId};

use crate::audio::AudioEngine;
use crate::painter::DisplayPainter;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn system_lang() -> String {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = env::var(var) {
            if v.to_ascii_lowercase().starts_with("es") {
                return "es".into();
            }
            if !v.is_empty() && v != "C" && !v.starts_with("C.") {
                return "en".into();
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        if (lang_id & 0x3ff) == 0x0a {
            return "es".into();
        }
    }
    "en".into()
}

fn resolve_save_dir() -> PathBuf {
    if let Ok(custom) = env::var("SPAM_TO_SATS_DATA") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable = dir.join("saves");
            if portable.is_dir() {
                return portable;
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = env::var("APPDATA") {
            return PathBuf::from(appdata).join("SpamToSats");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = env::var("HOME") {
            return PathBuf::from(home).join("Library/Application Support/SpamToSats");
        }
    }
    if let Ok(xdg) = env::var("XDG_DATA_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("spam-to-sats");
        }
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join(".local/share/spam-to-sats");
    }
    PathBuf::from("spam-to-sats-saves")
}

fn load_window_icon() -> Option<Icon> {
    let decoder = png::Decoder::new(std::io::Cursor::new(assets::ICON_PNG));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in bytes.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        _ => return None,
    };
    Icon::from_rgba(rgba, info.width, info.height).ok()
}

struct Viewport {
    phys_w: u32,
    phys_h: u32,
    logical_w: f32,
    logical_h: f32,
    phys_scale: f32,
    off_x: f32,
    off_y: f32,
}

impl Viewport {
    fn compute(phys_w: u32, phys_h: u32, dpr: f32, orientation: u8) -> Self {
        let pw = phys_w.max(1) as f32;
        let ph = phys_h.max(1) as f32;
        let dpr = dpr.clamp(0.5, 4.0);
        let css_w = pw / dpr;
        let css_h = ph / dpr;
        let wide = match orientation {
            1 => false,
            2 => true,
            _ => css_w >= 600.0 && (css_w / css_h.max(1.0)) >= 1.2,
        };
        let logical_w = if wide { 800.0 } else { 390.0 };
        let min_h = if wide { 430.0 } else { 680.0 };
        let css_scale = (css_w / logical_w).min(css_h / min_h).max(0.1);
        let logical_h = (css_h / css_scale).min(980.0);
        let phys_scale = css_scale * dpr;
        let off_x = (pw - logical_w * phys_scale) * 0.5;
        let off_y = ((ph - logical_h * phys_scale) * 0.5).max(0.0);
        Self {
            phys_w: phys_w.max(1),
            phys_h: phys_h.max(1),
            logical_w,
            logical_h,
            phys_scale,
            off_x,
            off_y,
        }
    }

    fn to_logical(&self, px: f64, py: f64) -> (f32, f32) {
        (
            (px as f32 - self.off_x) / self.phys_scale,
            (py as f32 - self.off_y) / self.phys_scale,
        )
    }
}

struct PointerGesture {
    start_x: f32,
    start_y: f32,
    last_x: f32,
    last_y: f32,
    imm: bool,
    range: bool,
    dragging: bool,
    sliding: bool,
    vy: f32,
    vt: i64,
}

struct DesktopApp {
    game: Game,
    painter: DisplayPainter,
    audio: AudioEngine,
    clipboard: Option<arboard::Clipboard>,
    save_dir: PathBuf,

    window: Option<Rc<Window>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    viewport: Viewport,
    applied_fullscreen: bool,

    cursor_pos: (f64, f64),
    gesture: Option<PointerGesture>,
    active_touch_id: Option<u64>,
    fling_v: f32,
    fling_at: Instant,
    modifiers: ModifiersState,
    a11y_idx: Option<usize>,

    last_paint: Instant,
    last_ambience: Instant,
    last_autosave: Instant,
}

impl DesktopApp {
    fn new(game: Game, save_dir: PathBuf) -> Self {
        let painter = DisplayPainter::new(
            assets::FONT_BODY,
            assets::FONT_HEAD,
            assets::FONT_MONO,
            assets::FONT_MONOBOLD,
            assets::FONT_DISPLAY,
        );
        let audio = AudioEngine::start(
            &[
                ("tap", assets::SFX_TAP),
                ("buy", assets::SFX_BUY),
                ("reward", assets::SFX_REWARD),
                ("click", assets::SFX_CLICK),
                ("deny", assets::SFX_DENY),
                ("era", assets::SFX_ERA),
            ],
            assets::ROOM_FAN,
            assets::ROOM_ASIC,
        );
        let now_inst = Instant::now();
        Self {
            game,
            painter,
            audio,
            clipboard: arboard::Clipboard::new().ok(),
            save_dir,
            window: None,
            surface: None,
            viewport: Viewport::compute(1280, 800, 1.0, 0),
            applied_fullscreen: false,
            cursor_pos: (0.0, 0.0),
            gesture: None,
            active_touch_id: None,
            fling_v: 0.0,
            fling_at: now_inst,
            modifiers: ModifiersState::default(),
            a11y_idx: None,
            last_paint: now_inst - Duration::from_secs(1),
            last_ambience: now_inst - Duration::from_secs(1),
            last_autosave: now_inst,
        }
    }

    fn sync_flags(&mut self) {
        let vo_rate = match self.game.p.vo_speed {
            125 => 1.25,
            150 => 1.50,
            _ => 1.00,
        };
        self.audio.set_flags(!self.game.p.muted, vo_rate);
        if let Some(win) = self.window.as_ref() {
            let want_fs = self.game.p.fullscreen;
            if want_fs != self.applied_fullscreen {
                self.applied_fullscreen = want_fs;
                win.set_fullscreen(if want_fs {
                    Some(Fullscreen::Borderless(None))
                } else {
                    None
                });
            }
            let sz = win.inner_size();
            self.viewport = Viewport::compute(sz.width, sz.height, win.scale_factor() as f32, self.game.p.orientation);
        }
    }

    fn handle_event_str(&mut self, ev: String) {
        if ev.is_empty() || ev == "ok" {
            return;
        }
        match ev.as_str() {
            "tap" | "reward" | "buy" | "click" | "deny" | "era" => {
                self.audio.play_sfx(&ev);
                return;
            }
            "settings" => {
                self.sync_flags();
                return;
            }
            _ => {}
        }
        if ev.starts_with("sound:") {
            self.sync_flags();
            return;
        }
        if let Some(cmd) = ev.strip_prefix("vo:") {
            self.audio.voice_cmd(cmd, &self.game.p.lang, assets::voice_ogg);
            return;
        }
        if let Some(text) = ev.strip_prefix("copy:") {
            self.copy_text(text);
            return;
        }
        if let Some(url) = ev.strip_prefix("url:") {
            open_external_url(url);
            return;
        }
        if let Some(payload) = ev.strip_prefix("notify:test:") {
            #[cfg(target_os = "linux")]
            if let Some((title, body)) = payload.split_once('\n') {
                let _ = Command::new("notify-send").arg(title).arg(body).spawn();
            }
            #[cfg(not(target_os = "linux"))]
            let _ = payload;
            return;
        }
        if ev.starts_with("export:") {
            let now = now_ms();
            let json = self.game.export_json(now);
            export_save_dialog(&json, &self.save_dir, self.clipboard.as_mut());
            return;
        }
        if ev.starts_with("import:") {
            if let Some(json) = import_save_dialog(&self.save_dir, self.clipboard.as_mut()) {
                let now = now_ms();
                let _ = self.game.import_json(&json, now);
                self.sync_flags();
            }
        }
    }

    fn copy_text(&mut self, text: &str) {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut() {
            let _ = cb.set_text(text.to_string());
        }
    }

    fn request_immediate_repaint(&mut self) {
        self.last_paint = Instant::now() - Duration::from_secs(1);
        if let Some(win) = self.window.as_ref() {
            win.request_redraw();
        }
    }

    fn on_pointer_down(&mut self, px: f64, py: f64) {
        if self.gesture.as_ref().is_some_and(|g| g.range) {
            return;
        }
        self.a11y_idx = None;
        let (x, y) = self.viewport.to_logical(px, py);
        let now = now_ms();
        self.fling_v = 0.0;
        let range = ui::begin_slide(&mut self.game, x, y);
        let imm = !range && ui::immediate(&self.game);
        if imm {
            let ev = ui::press(&mut self.game, x, y, now);
            self.handle_event_str(ev);
        }
        self.gesture = Some(PointerGesture {
            start_x: x,
            start_y: y,
            last_x: x,
            last_y: y,
            imm,
            range,
            dragging: false,
            sliding: false,
            vy: 0.0,
            vt: now,
        });
        self.request_immediate_repaint();
    }

    fn on_pointer_move(&mut self, px: f64, py: f64) {
        let (x, y) = self.viewport.to_logical(px, py);
        let now = now_ms();
        let mut pending_ev: Option<String> = None;
        let mut changed = false;

        if let Some(g) = self.gesture.as_mut() {
            let dx = x - g.start_x;
            let dy = y - g.start_y;
            if g.range {
                let step = x - g.last_x;
                g.last_x = x;
                pending_ev = Some(ui::slide(&mut self.game, step, false, now));
                changed = true;
            } else {
                if !g.dragging && !g.sliding && dx.abs() > 14.0 && dx.abs() > 1.5 * dy.abs() {
                    g.sliding = true;
                    g.last_x = x;
                }
                if g.sliding {
                    let step = x - g.last_x;
                    g.last_x = x;
                    pending_ev = Some(ui::slide(&mut self.game, step, false, now));
                    changed = true;
                } else if !g.imm {
                    if !g.dragging && dy.abs() > 10.0 {
                        g.dragging = true;
                        g.last_y = y;
                        g.vt = now;
                    }
                    if g.dragging {
                        let step = y - g.last_y;
                        let dt = (now - g.vt).max(1) as f32;
                        ui::drag(&mut self.game, step);
                        g.vy = 0.6 * g.vy + 0.4 * (step / dt);
                        g.vt = now;
                        g.last_y = y;
                        changed = true;
                    }
                }
            }
        }

        if let Some(ev) = pending_ev {
            self.handle_event_str(ev);
        }
        if changed {
            self.request_immediate_repaint();
        }
    }

    fn on_pointer_up(&mut self) {
        let Some(g) = self.gesture.take() else { return };
        let now = now_ms();
        if g.range || g.sliding {
            let ev = ui::slide(&mut self.game, 0.0, true, now);
            self.handle_event_str(ev);
        } else if !g.imm && !g.dragging {
            let ev = ui::press(&mut self.game, g.start_x, g.start_y, now);
            self.handle_event_str(ev);
        } else if g.dragging && (now - g.vt) < 80 && g.vy.abs() > 0.25 {
            self.fling_v = g.vy.clamp(-6.0, 6.0);
            self.fling_at = Instant::now();
        }
        self.request_immediate_repaint();
    }

    fn cancel_gesture(&mut self) {
        if let Some(g) = self.gesture.take() {
            if g.range || g.sliding {
                let ev = ui::slide(&mut self.game, 0.0, true, now_ms());
                self.handle_event_str(ev);
            }
        }
        self.active_touch_id = None;
        self.fling_v = 0.0;
    }

    fn toggle_fullscreen_shortcut(&mut self) {
        self.game.p.fullscreen = !self.game.p.fullscreen;
        self.game.save_prefs();
        self.sync_flags();
        self.request_immediate_repaint();
    }

    fn current_focus_rect(&self) -> Option<(f32, f32, f32, f32)> {
        let idx = self.a11y_idx?;
        let controls = ui::a11y_controls(&self.game);
        let &(hit_idx, _) = controls.get(idx)?;
        let h = self.game.hits.get(hit_idx)?;
        Some((h.x, h.y, h.w, h.h))
    }

    fn cycle_focus(&mut self, backwards: bool) {
        let controls = ui::a11y_controls(&self.game);
        if controls.is_empty() {
            self.a11y_idx = None;
            return;
        }
        let n = controls.len();
        self.a11y_idx = Some(match self.a11y_idx {
            None => {
                if backwards {
                    n - 1
                } else {
                    0
                }
            }
            Some(cur) => {
                if backwards {
                    (cur + n - 1) % n
                } else {
                    (cur + 1) % n
                }
            }
        });
        self.request_immediate_repaint();
    }

    fn activate_focused(&mut self) -> bool {
        let Some((x, y, w, h)) = self.current_focus_rect() else {
            return false;
        };
        let ev = ui::press(&mut self.game, x + w * 0.5, y + h * 0.5, now_ms());
        self.handle_event_str(ev);
        if let Some(cur) = self.a11y_idx {
            let len = ui::a11y_controls(&self.game).len();
            self.a11y_idx = if len == 0 { None } else { Some(cur.min(len - 1)) };
        }
        self.request_immediate_repaint();
        true
    }

    fn paint_window(&mut self) {
        let (sz, dpr) = match self.window.as_ref() {
            Some(win) if self.surface.is_some() => (win.inner_size(), win.scale_factor() as f32),
            _ => return,
        };
        if sz.width == 0 || sz.height == 0 {
            return;
        }
        self.viewport = Viewport::compute(sz.width, sz.height, dpr, self.game.p.orientation);

        let now_inst = Instant::now();
        if self.fling_v != 0.0 {
            let dt = (now_inst - self.fling_at).as_secs_f32() * 1000.0;
            let dt = dt.clamp(0.0, 48.0);
            self.fling_at = now_inst;
            ui::drag(&mut self.game, self.fling_v * dt);
            self.fling_v *= (-dt / 340.0).exp();
            if self.fling_v.abs() < 0.03 {
                self.fling_v = 0.0;
            }
        }

        let now = now_ms();
        let vo_ms = self.audio.voice_pos_ms();
        let dl = ui::render_viewport(&mut self.game, self.viewport.logical_w, self.viewport.logical_h, now, vo_ms);
        let focus_rect = self.current_focus_rect();

        if self
            .painter
            .render_frame(
                self.viewport.phys_w,
                self.viewport.phys_h,
                self.viewport.logical_w,
                self.viewport.logical_h,
                self.viewport.phys_scale,
                self.viewport.off_x,
                self.viewport.off_y,
                &dl,
                focus_rect,
            )
            .is_ok()
        {
            if let (Some(surface), Some(nw), Some(nh)) = (
                self.surface.as_mut(),
                NonZeroU32::new(self.viewport.phys_w),
                NonZeroU32::new(self.viewport.phys_h),
            ) {
                if surface.resize(nw, nh).is_ok() {
                    if let Ok(mut buffer) = surface.buffer_mut() {
                        self.painter.copy_to_argb_u32(&mut buffer);
                        let _ = buffer.present();
                    }
                }
            }
        }

        self.last_paint = now_inst;

        if now_inst.duration_since(self.last_ambience) >= Duration::from_millis(100) {
            self.last_ambience = now_inst;
            self.audio
                .update_ambience(ambience::sound(&self.game), ambience::music(&self.game), assets::MUSIC_M4A);
        }

        if now_inst.duration_since(self.last_autosave) >= Duration::from_secs(15) {
            self.last_autosave = now_inst;
            self.game.tick(now);
            self.game.save(now);
        }
    }
}

impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let mut attrs = Window::default_attributes()
                .with_title("Spam to Sats")
                .with_inner_size(LogicalSize::new(1280.0, 800.0))
                .with_min_inner_size(LogicalSize::new(390.0, 620.0))
                .with_theme(Some(Theme::Dark));
            if let Some(icon) = load_window_icon() {
                attrs = attrs.with_window_icon(Some(icon));
            }
            let win = Rc::new(event_loop.create_window(attrs).expect("create window"));
            let ctx = Context::new(Rc::clone(&win)).expect("softbuffer context");
            let surface = Surface::new(&ctx, Rc::clone(&win)).expect("softbuffer surface");
            let sz = win.inner_size();
            self.viewport = Viewport::compute(sz.width, sz.height, win.scale_factor() as f32, self.game.p.orientation);
            self.window = Some(win);
            self.surface = Some(surface);
            self.sync_flags();
            let boot_ev = startup(&mut self.game, now_ms());
            self.handle_event_str(boot_ev);
        } else {
            self.audio.set_window_paused(false);
            let now = now_ms();
            let dt = (now - self.game.last_real) as f64 / 1000.0;
            self.game.last_real = now;
            if dt > 1.0 {
                self.game.queue_away(dt, now);
            }
            self.game.save(now);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                let now = now_ms();
                self.game.tick(now);
                self.game.save(now);
                event_loop.exit();
            }
            WindowEvent::Resized(sz) => {
                self.cancel_gesture();
                if let Some(win) = self.window.as_ref() {
                    self.viewport = Viewport::compute(sz.width, sz.height, win.scale_factor() as f32, self.game.p.orientation);
                }
                self.request_immediate_repaint();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.cancel_gesture();
                self.request_immediate_repaint();
            }
            WindowEvent::Focused(focused) => {
                if focused {
                    self.audio.set_window_paused(false);
                    let now = now_ms();
                    let dt = (now - self.game.last_real) as f64 / 1000.0;
                    self.game.last_real = now;
                    if dt > 1.0 {
                        self.game.queue_away(dt, now);
                    }
                    self.request_immediate_repaint();
                } else {
                    let now = now_ms();
                    self.game.tick(now);
                    self.game.save(now);
                }
            }
            WindowEvent::Occluded(occluded) => {
                self.audio.set_window_paused(occluded);
                if occluded {
                    let now = now_ms();
                    self.game.tick(now);
                    self.game.save(now);
                } else {
                    self.request_immediate_repaint();
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                self.modifiers = m.state();
            }
            WindowEvent::CursorMoved {
                position: PhysicalPosition { x, y },
                ..
            } => {
                self.cursor_pos = (x, y);
                if self.active_touch_id.is_none() && self.gesture.is_some() {
                    self.on_pointer_move(x, y);
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if self.active_touch_id.is_none() {
                    match state {
                        ElementState::Pressed => self.on_pointer_down(self.cursor_pos.0, self.cursor_pos.1),
                        ElementState::Released => self.on_pointer_up(),
                    }
                }
            }
            WindowEvent::Touch(Touch { phase, location, id, .. }) => match phase {
                TouchPhase::Started => {
                    if self.active_touch_id.is_none() {
                        self.active_touch_id = Some(id);
                        self.on_pointer_down(location.x, location.y);
                    }
                }
                TouchPhase::Moved => {
                    if self.active_touch_id == Some(id) {
                        self.on_pointer_move(location.x, location.y);
                    }
                }
                TouchPhase::Ended => {
                    if self.active_touch_id == Some(id) {
                        self.active_touch_id = None;
                        self.on_pointer_up();
                    }
                }
                TouchPhase::Cancelled => {
                    if self.active_touch_id == Some(id) {
                        self.cancel_gesture();
                    }
                }
            },
            WindowEvent::MouseWheel { delta, .. } => {
                if !self.gesture.as_ref().is_some_and(|g| g.range) {
                    let dy_logical = match delta {
                        MouseScrollDelta::LineDelta(_, lines_y) => lines_y * 44.0,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / self.viewport.phys_scale.max(0.1),
                    };
                    if dy_logical.abs() > 0.01 {
                        self.fling_v = 0.0;
                        ui::drag(&mut self.game, dy_logical);
                        self.request_immediate_repaint();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    match &event.logical_key {
                        Key::Named(NamedKey::F11) => {
                            self.toggle_fullscreen_shortcut();
                        }
                        Key::Named(NamedKey::Enter) if self.modifiers.alt_key() => {
                            self.toggle_fullscreen_shortcut();
                        }
                        Key::Named(NamedKey::Escape) | Key::Named(NamedKey::Backspace) => {
                            let (handled, ev) = ui::back(&mut self.game, now_ms());
                            if handled {
                                self.handle_event_str(ev);
                                self.request_immediate_repaint();
                            } else if self.a11y_idx.is_some() {
                                self.a11y_idx = None;
                                self.request_immediate_repaint();
                            }
                        }
                        Key::Named(NamedKey::Tab) => {
                            self.cycle_focus(self.modifiers.shift_key());
                        }
                        Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Space) => {
                            let _ = self.activate_focused();
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.paint_window();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let interval_ms = if self.fling_v != 0.0 {
            16u64
        } else {
            (self.game.ui_interval_ms() as u64).clamp(16, 250)
        };
        let target = self.last_paint + Duration::from_millis(interval_ms);
        let now = Instant::now();
        if now >= target {
            if let Some(win) = self.window.as_ref() {
                win.request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(interval_ms)));
        } else {
            event_loop.set_control_flow(ControlFlow::WaitUntil(target));
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        let now = now_ms();
        self.game.tick(now);
        self.game.save(now);
    }
}

fn open_external_url(url: &str) {
    if !(url.starts_with("https://") || url.starts_with("http://") || url.starts_with("bitcoin:")) {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        win_shell::open_url(url);
    }
}

fn export_save_dialog(json: &str, _save_dir: &Path, clipboard: Option<&mut arboard::Clipboard>) {
    if let Some(cb) = clipboard {
        let _ = cb.set_text(json.to_string());
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(dst) = win_dialogs::pick_save_path("spam-to-sats-campaign.json") {
            let _ = fs::write(dst, json.as_bytes());
        }
        return;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let default_path = env::var("HOME")
            .map(|h| PathBuf::from(h).join("Downloads/spam-to-sats-campaign.json"))
            .unwrap_or_else(|_| _save_dir.join("spam-to-sats-campaign.json"));

        let chosen = Command::new("zenity")
            .args([
                "--file-selection",
                "--save",
                "--confirm-overwrite",
                "--title=Export Spam to Sats campaign",
                &format!("--filename={}", default_path.display()),
            ])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| !p.as_os_str().is_empty())
            .or_else(|| {
                Command::new("kdialog")
                    .args([
                        "--getsavefilename",
                        &default_path.to_string_lossy(),
                        "application/json",
                    ])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .map(|s| PathBuf::from(s.trim()))
                    .filter(|p| !p.as_os_str().is_empty())
            });

        let target = chosen.unwrap_or(default_path);
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&target, json.as_bytes());
    }
}

fn import_save_dialog(_save_dir: &Path, _clipboard: Option<&mut arboard::Clipboard>) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let src = win_dialogs::pick_open_path()?;
        return fs::read_to_string(src).ok();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let start_dir = env::var("HOME")
            .map(|h| PathBuf::from(h).join("Downloads"))
            .unwrap_or_else(|_| _save_dir.to_path_buf());

        let chosen = Command::new("zenity")
            .args([
                "--file-selection",
                "--title=Import Spam to Sats campaign",
                &format!("--filename={}/", start_dir.display()),
            ])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| p.is_file())
            .or_else(|| {
                Command::new("kdialog")
                    .args(["--getopenfilename", &start_dir.to_string_lossy(), "application/json"])
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .map(|s| PathBuf::from(s.trim()))
                    .filter(|p| p.is_file())
            });

        if let Some(path) = chosen {
            return fs::read_to_string(path).ok();
        }
        if let Some(cb) = _clipboard {
            if let Ok(text) = cb.get_text() {
                if text.trim_start().starts_with('{') {
                    return Some(text);
                }
            }
        }
        None
    }
}

#[cfg(target_os = "windows")]
mod win_shell {
    use std::ptr;

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: usize,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    pub fn open_url(url: &str) {
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let target: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            ShellExecuteW(0, op.as_ptr(), target.as_ptr(), ptr::null(), ptr::null(), 1);
        }
    }
}

#[cfg(target_os = "windows")]
mod win_dialogs {
    use std::path::PathBuf;
    use std::ptr;

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: usize,
        h_instance: usize,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: usize,
        lpfn_hook: usize,
        lp_template_name: *const u16,
        pv_reserved: *mut u8,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetSaveFileNameW(lpofn: *mut OpenFileNameW) -> i32;
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn pick_save_path(default_name: &str) -> Option<PathBuf> {
        let filter = wide("JSON Save (*.json)\0*.json\0All Files (*.*)\0*.*\0");
        let def_ext = wide("json");
        let title = wide("Export Spam to Sats campaign");
        let mut file_buf = vec![0u16; 1024];
        for (i, ch) in default_name.encode_utf16().enumerate() {
            if i + 1 < file_buf.len() {
                file_buf[i] = ch;
            }
        }
        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: 0,
            h_instance: 0,
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: ptr::null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as u32,
            lpstr_file_title: ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: ptr::null(),
            lpstr_title: title.as_ptr(),
            flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: def_ext.as_ptr(),
            l_cust_data: 0,
            lpfn_hook: 0,
            lp_template_name: ptr::null(),
            pv_reserved: ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { GetSaveFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
    }

    pub fn pick_open_path() -> Option<PathBuf> {
        let filter = wide("JSON Save (*.json)\0*.json\0All Files (*.*)\0*.*\0");
        let title = wide("Import Spam to Sats campaign");
        let mut file_buf = vec![0u16; 1024];
        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: 0,
            h_instance: 0,
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: ptr::null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as u32,
            lpstr_file_title: ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: ptr::null(),
            lpstr_title: title.as_ptr(),
            flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: ptr::null(),
            l_cust_data: 0,
            lpfn_hook: 0,
            lp_template_name: ptr::null(),
            pv_reserved: ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };
        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
    }
}

fn run_headless_smoke(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let save_dir = out_dir.join("save");
    let _ = fs::remove_dir_all(&save_dir);
    fs::create_dir_all(&save_dir).map_err(|e| e.to_string())?;

    // 1. Verify audio decoders on real embedded WAV, Ogg/Opus room tone, Ogg/Opus VO, and M4A music!
    let tap = audio::decode_audio(assets::SFX_TAP, "wav", false)?;
    let fan = audio::decode_audio(assets::ROOM_FAN, "ogg", false)?;
    let vo_en = audio::decode_audio(assets::voice_ogg("en/postage").ok_or("missing en/postage")?, "ogg", false)?;
    let vo_es = audio::decode_audio(assets::voice_ogg("es/postage").ok_or("missing es/postage")?, "ogg", false)?;
    let music = audio::decode_audio(assets::MUSIC_M4A, "m4a", true)?;
    assert!(tap.frames() > 100 && fan.frames() > 1000 && vo_en.frames() > 10000 && vo_es.frames() > 10000 && music.frames() > 48000);

    // 2. Boot game, dismiss opening film, render 2-column desktop frame (1280x800) and 1-column portrait frame (430x860)
    let mut g = Game::open_interactive(&save_dir.to_string_lossy(), "en", assets::CORE_WASM, 1_700_000_000_000)?;
    g.p.fullscreen = false;
    g.p.autofilm = false;
    g.save_prefs();

    let mut painter = DisplayPainter::new(
        assets::FONT_BODY,
        assets::FONT_HEAD,
        assets::FONT_MONO,
        assets::FONT_MONOBOLD,
        assets::FONT_DISPLAY,
    );

    // Wide 2-column desktop frame
    let vp_wide = Viewport::compute(1280, 800, 1.0, 0);
    let dl_wide = ui::render_viewport(&mut g, vp_wide.logical_w, vp_wide.logical_h, 1_700_000_001_000, -1);
    painter.render_frame(
        vp_wide.phys_w,
        vp_wide.phys_h,
        vp_wide.logical_w,
        vp_wide.logical_h,
        vp_wide.phys_scale,
        vp_wide.off_x,
        vp_wide.off_y,
        &dl_wide,
        None,
    )?;
    painter
        .pixmap()
        .save_png(out_dir.join("desktop-wide-1280x800.png"))
        .map_err(|e| e.to_string())?;

    // Dismiss intro card ("Play") and render 2-column active gameplay screen
    let _ = ui::back(&mut g, 1_700_000_001_500);
    for k in 0..8 {
        let _ = ui::press(&mut g, 195.0, 360.0, 1_700_000_002_000 + k * 80);
    }
    let dl_play = ui::render_viewport(&mut g, vp_wide.logical_w, vp_wide.logical_h, 1_700_000_003_000, -1);
    painter.render_frame(
        vp_wide.phys_w,
        vp_wide.phys_h,
        vp_wide.logical_w,
        vp_wide.logical_h,
        vp_wide.phys_scale,
        vp_wide.off_x,
        vp_wide.off_y,
        &dl_play,
        None,
    )?;
    painter
        .pixmap()
        .save_png(out_dir.join("desktop-gameplay-1280x800.png"))
        .map_err(|e| e.to_string())?;
    assert!(g.save(1_700_000_005_000));

    // Portrait 1-column frame
    let vp_port = Viewport::compute(430, 860, 1.0, 1);
    let dl_port = ui::render_viewport(&mut g, vp_port.logical_w, vp_port.logical_h, 1_700_000_006_000, -1);
    painter.render_frame(
        vp_port.phys_w,
        vp_port.phys_h,
        vp_port.logical_w,
        vp_port.logical_h,
        vp_port.phys_scale,
        vp_port.off_x,
        vp_port.off_y,
        &dl_port,
        None,
    )?;
    painter
        .pixmap()
        .save_png(out_dir.join("desktop-portrait-430x860.png"))
        .map_err(|e| e.to_string())?;

    println!(
        "DESKTOP SMOKE OK: tap={}f fan={}f vo_en={}f vo_es={}f music={}f wide_dl={}B port_dl={}B",
        tap.frames(),
        fan.frames(),
        vo_en.frames(),
        vo_es.frames(),
        music.frames(),
        dl_wide.len(),
        dl_port.len()
    );
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "--headless-test" {
        let out = args.get(2).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("out/desktop-smoke"));
        if let Err(e) = run_headless_smoke(&out) {
            eprintln!("DESKTOP SMOKE FAILED: {e}");
            std::process::exit(1);
        }
        return;
    }

    let save_dir = resolve_save_dir();
    let prefs_existed = save_dir.join("prefs.json").is_file();
    let _ = fs::create_dir_all(&save_dir);
    let now = now_ms();
    let lang = system_lang();

    let mut game = match Game::open_interactive(&save_dir.to_string_lossy(), &lang, assets::CORE_WASM, now) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Spam to Sats failed to initialize: {e}");
            std::process::exit(1);
        }
    };
    // On Android, `Prefs::default().fullscreen` is true (immersive status bar).
    // On desktop, start windowed on first boot unless the user explicitly enables Full screen (or F11).
    if !prefs_existed {
        game.p.fullscreen = false;
        game.save_prefs();
    }

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Failed to initialize display server (X11/Wayland/Win32): {e}");
            std::process::exit(1);
        }
    };
    let mut app = DesktopApp::new(game, save_dir);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Event loop error: {e}");
        std::process::exit(1);
    }
}
