//! Draw-list builder. The Android side (and the desktop QA harness) replays
//! these operations in a 390-unit-wide logical space.
//!
//! Binary format, little endian. Each op starts with one byte:
//!
//! | op | name        | payload                                             |
//! |----|-------------|-----------------------------------------------------|
//! | 1  | rect        | x y w h radius, color                               |
//! | 2  | stroke rect | x y w h radius stroke, color                        |
//! | 3  | line        | x1 y1 x2 y2 stroke, color                           |
//! | 4  | ring        | x y r stroke, color                                 |
//! | 5  | dot         | x y r, color                                        |
//! | 6  | arc         | x y r start sweep stroke, color (degrees)           |
//! | 7  | gradient    | x y w h, top color, bottom color                    |
//! | 8  | text        | x y size maxw, style u8, color, len u16, utf-8      |
//! | 9  | push        | tx ty rotation scale                                |
//! | 10 | pop         | —                                                   |
//! | 11 | polygon     | n u8, n × (x y), color (filled)                     |
//! | 12 | clip        | x y w h (saves state; undo with pop)                |
//!
//! Numbers are f32, colours are ARGB u32.
//! Text styles: 0 body left, 1 heading left, 2 mono left, 3 heading centre,
//! 4 mono centre, 5 heading right, 6 body centre, 7 mono right,
//! 8 mono-bold centre, 9 display centre, 10 display left, 11 display right.

pub const W: f32 = 390.0;

pub const BG: &str = "#07090E";
pub const BG2: &str = "#0B1019";
pub const PANEL: &str = "#0F1724";
pub const PANEL2: &str = "#152033";
pub const EDGE: &str = "#24334B";
pub const TEXT: &str = "#EAF0FA";
pub const SOFT: &str = "#9CAAC1";
/// Secondary text. At least 4.5:1 against every background above.
pub const DIM: &str = "#7688A8";
pub const AMBER: &str = "#FFB547";
pub const AMBER_D: &str = "#3B2A10";
pub const GREEN: &str = "#4CFFA0";
pub const GREEN_D: &str = "#0E2A1F";
pub const CYAN: &str = "#5CE1FF";
pub const RED: &str = "#FF5468";
pub const PURPLE: &str = "#B892FF";
pub const INK: &str = "#120C05";

#[derive(Clone, Debug)]
pub struct Hit {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub id: String,
    /// What a screen reader should say for this control (empty: not a
    /// named control).
    pub label: String,
}
impl Hit {
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

pub struct Scene {
    pub out: Vec<u8>,
    pub hits: Vec<Hit>,
}

/// Parse "#RRGGBB" or "#AARRGGBB" into ARGB.
pub fn argb(c: &str) -> u32 {
    let h = c.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0xFF00FF);
    if h.len() <= 6 {
        0xFF00_0000 | v
    } else {
        v
    }
}
/// Colour with alpha 0..1 applied to a "#RRGGBB" colour.
pub fn alpha(c: &str, a: f32) -> String {
    let a = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    let rgb = c.trim_start_matches('#');
    let rgb = if rgb.len() == 8 { &rgb[2..] } else { rgb };
    format!("#{a:02X}{rgb}")
}
/// Linear blend between two "#RRGGBB" colours.
pub fn mix(a: &str, b: &str, t: f32) -> String {
    let (x, y) = (argb(a), argb(b));
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let p = ((x >> s) & 0xFF) as f32;
        let q = ((y >> s) & 0xFF) as f32;
        (p + (q - p) * t).round() as u32
    };
    format!("#{:02X}{:02X}{:02X}", ch(16), ch(8), ch(0))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Btn {
    Hot,
    Go,
    Plain,
    Off,
    Danger,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Check,
    Cross,
    Lock,
    Star,
    StarOff,
    Play,
    Chevron,
    Chip,
    Flask,
    Net,
    Menu,
    Bolt,
    Clock,
    Book,
    Chart,
    Gear,
    Trophy,
    Film,
    Flag,
    Info,
    Envelope,
    Tap,
    Link,
    Shield,
    Pick,
    Coins,
    Key,
    Pizza,
    Picture,
    Rune,
    Percent,
    Fork,
    Skull,
    Recycle,
    Wallet,
    Pie,
    Half,
    Bug,
    Crown,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    pub fn new() -> Self {
        Scene { out: Vec::with_capacity(48 * 1024), hits: Vec::new() }
    }
    pub fn finish(self) -> (Vec<u8>, Vec<Hit>) {
        (self.out, self.hits)
    }
    /// Place an existing panel without separating its painted controls from their hit areas.
    pub fn append_at(&mut self, child: Scene, x: f32, y: f32, scale: f32) {
        self.push(x, y, 0.0, scale);
        self.out.extend(child.out);
        self.pop();
        self.hits.extend(child.hits.into_iter().map(|mut hit| {
            hit.x = x + hit.x * scale;
            hit.y = y + hit.y * scale;
            hit.w *= scale;
            hit.h *= scale;
            hit
        }));
    }

    fn f(&mut self, v: f32) {
        let v = if v.is_finite() { v } else { 0.0 };
        self.out.extend_from_slice(&v.to_le_bytes());
    }
    fn c(&mut self, c: &str) {
        self.out.extend_from_slice(&argb(c).to_le_bytes());
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: &str) {
        self.out.push(1);
        for v in [x, y, w, h, r] {
            self.f(v);
        }
        self.c(c);
    }
    pub fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, s: f32, c: &str) {
        self.out.push(2);
        for v in [x, y, w, h, r, s] {
            self.f(v);
        }
        self.c(c);
    }
    pub fn line(&mut self, x: f32, y: f32, u: f32, v: f32, s: f32, c: &str) {
        self.out.push(3);
        for k in [x, y, u, v, s] {
            self.f(k);
        }
        self.c(c);
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, s: f32, c: &str) {
        self.out.push(4);
        for k in [x, y, r, s] {
            self.f(k);
        }
        self.c(c);
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: &str) {
        self.out.push(5);
        for k in [x, y, r] {
            self.f(k);
        }
        self.c(c);
    }
    pub fn arc(&mut self, x: f32, y: f32, r: f32, start: f32, sweep: f32, s: f32, c: &str) {
        self.out.push(6);
        for k in [x, y, r, start, sweep, s] {
            self.f(k);
        }
        self.c(c);
    }
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, top: &str, bottom: &str) {
        self.out.push(7);
        for k in [x, y, w, h] {
            self.f(k);
        }
        self.c(top);
        self.c(bottom);
    }
    /// Text with the default width budget for its alignment.
    pub fn text(&mut self, x: f32, y: f32, size: f32, style: i32, c: &str, t: &str) {
        let maxw = match style {
            3 | 4 | 6 | 8 | 9 => 376.0,
            5 | 7 | 11 => x - 6.0,
            _ => 384.0 - x,
        };
        self.text_w(x, y, size, style, c, t, maxw);
    }
    /// Text that shrinks to fit `maxw` logical units.
    #[allow(clippy::too_many_arguments)]
    pub fn text_w(&mut self, x: f32, y: f32, size: f32, style: i32, c: &str, t: &str, maxw: f32) {
        let bytes = t.as_bytes();
        let len = bytes.len().min(u16::MAX as usize);
        self.out.push(8);
        for k in [x, y, size, maxw] {
            self.f(k);
        }
        self.out.push(style as u8);
        self.c(c);
        self.out.extend_from_slice(&(len as u16).to_le_bytes());
        self.out.extend_from_slice(&bytes[..len]);
    }
    pub fn push(&mut self, tx: f32, ty: f32, rot: f32, scale: f32) {
        self.out.push(9);
        for k in [tx, ty, rot, scale] {
            self.f(k);
        }
    }
    pub fn pop(&mut self) {
        self.out.push(10);
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], c: &str) {
        let n = pts.len().min(255);
        self.out.push(11);
        self.out.push(n as u8);
        for (x, y) in &pts[..n] {
            self.f(*x);
            self.f(*y);
        }
        self.c(c);
    }
    /// Clip to a rectangle until the matching `pop`.
    pub fn clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.out.push(12);
        for k in [x, y, w, h] {
            self.f(k);
        }
    }
    pub fn hit(&mut self, x: f32, y: f32, w: f32, h: f32, id: &str) {
        self.hits.push(Hit { x, y, w, h, id: id.to_string(), label: String::new() });
    }
    /// A touch area with a name for screen readers.
    pub fn hit_named(&mut self, x: f32, y: f32, w: f32, h: f32, id: &str, label: &str) {
        self.hits.push(Hit { x, y, w, h, id: id.to_string(), label: label.to_string() });
    }

    // ---- Composite widgets ----------------------------------------------
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x, y, w, h, 10.0, PANEL);
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 10.0, 1.0, EDGE);
    }
    pub fn panel_hot(&mut self, x: f32, y: f32, w: f32, h: f32, c: &str) {
        self.rect(x, y, w, h, 10.0, PANEL);
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 10.0, 1.5, c);
    }
    /// Card with a coloured accent bar on the left.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32, accent: &str) {
        self.rect(x, y, w, h, 8.0, PANEL);
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 8.0, 1.0, EDGE);
        self.rect(x, y + 8.0, 3.0, h - 16.0, 1.5, accent);
    }
    /// Pixel-corner retro panel.
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, c: &str) {
        self.rect(x, y, w, h, 4.0, PANEL);
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 4.0, 1.0, &alpha(c, 0.55));
        for (cx, cy) in [(x, y), (x + w - 6.0, y), (x, y + h - 6.0), (x + w - 6.0, y + h - 6.0)] {
            self.rect(cx, cy, 6.0, 6.0, 1.0, c);
        }
    }
    /// A CRT-style monitor: bezel, title bar and a dark screen. Returns the
    /// inner content rectangle (x, y, w, h).
    #[allow(clippy::too_many_arguments)]
    pub fn monitor(&mut self, x: f32, y: f32, w: f32, h: f32, title: &str, right: &str, c: &str, blink: bool) -> (f32, f32, f32, f32) {
        self.rect(x, y, w, h, 12.0, "#111A29");
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 12.0, 1.0, "#2B3B56");
        // Title bar.
        self.dot(x + 14.0, y + 12.0, 3.5, if blink { c } else { "#2B3B56" });
        self.text(x + 24.0, y + 16.0, 9.5, 2, c, title);
        if !right.is_empty() {
            self.text(x + w - 12.0, y + 16.0, 9.5, 7, DIM, right);
        }
        // Screen.
        let (sx, sy, sw, sh) = (x + 5.0, y + 23.0, w - 10.0, h - 28.0);
        self.rect(sx, sy, sw, sh, 8.0, "#070B12");
        self.stroke_rect(sx + 0.5, sy + 0.5, sw - 1.0, sh - 1.0, 8.0, 1.0, &alpha(c, 0.22));
        (sx, sy, sw, sh)
    }
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, id: &str, style: Btn) {
        let (bg, edge, fg) = match style {
            Btn::Hot => (AMBER, "#FFD58F", INK),
            Btn::Go => (GREEN, "#B4FFD9", INK),
            Btn::Plain => (PANEL2, "#32466A", TEXT),
            Btn::Off => (BG2, "#1A2434", DIM),
            Btn::Danger => ("#2A1016", RED, RED),
        };
        if matches!(style, Btn::Hot | Btn::Go) {
            // Key-cap depth.
            self.rect(x, y + 3.0, w, h, 8.0, &mix(bg, "#000000", 0.55));
        }
        self.rect(x, y, w, h, 8.0, bg);
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 8.0, 1.0, edge);
        let size = if h < 30.0 { 12.0 } else { 14.0 };
        // A label that would have to shrink a lot goes on two lines instead.
        let n = label.chars().count();
        let two = if h >= 36.0 && n as f32 > (w - 12.0) / 6.3 { Some(wrap(label, n / 2 + 6)).filter(|l| l.len() == 2) } else { None };
        match two {
            Some(lines) => {
                self.text_w(x + w / 2.0, y + h / 2.0 - 2.5, 11.5, 3, fg, &lines[0], w - 12.0);
                self.text_w(x + w / 2.0, y + h / 2.0 + 11.0, 11.5, 3, fg, &lines[1], w - 12.0);
            }
            None => self.text_w(x + w / 2.0, y + h / 2.0 + size * 0.36, size, 3, fg, label, w - 12.0),
        }
        self.hit_named(x, y, w, h, id, label);
    }
    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: &str) {
        self.rect(x, y, w, h, h / 2.0, "#1A2638");
        let t = t.clamp(0.0, 1.0);
        if t > 0.0 {
            self.rect(x, y, (w * t).max(h), h, h / 2.0, c);
        }
    }
    /// Segmented retro bar.
    #[allow(clippy::too_many_arguments)]
    pub fn seg_bar(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, segs: usize, c: &str) {
        let gap = 2.0;
        let sw = (w - gap * (segs as f32 - 1.0)) / segs as f32;
        let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
        let lit = (t * segs as f32).round() as usize;
        let lit = if t > 0.0 { lit.max(1) } else { 0 };
        for i in 0..segs {
            let col = if i < lit { c } else { "#18233A" };
            self.rect(x + i as f32 * (sw + gap), y, sw, h, 1.5, col);
        }
    }
    /// Small LCD-style readout with a label above a value.
    #[allow(clippy::too_many_arguments)]
    pub fn lcd(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, value: &str, c: &str) {
        self.rect(x, y, w, h, 6.0, "#0A111C");
        self.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 6.0, 1.0, "#1D2A40");
        self.text_w(x + w / 2.0, y + 14.0, 8.0, 4, DIM, label, w - 8.0);
        self.text_w(x + w / 2.0, y + h - 9.0, (h * 0.46).min(22.0), 9, c, value, w - 8.0);
    }
    /// Wrap text by an approximate character budget. Returns the next y.
    #[allow(clippy::too_many_arguments)]
    pub fn para(&mut self, x: f32, y: f32, size: f32, step: f32, chars: usize, max_lines: usize, c: &str, t: &str) -> f32 {
        let lines = wrap(t, chars);
        let mut yy = y;
        for (i, line) in lines.iter().enumerate() {
            if i >= max_lines {
                break;
            }
            let mut s = line.clone();
            if i == max_lines - 1 && lines.len() > max_lines {
                s.push('…');
            }
            self.text(x, yy, size, 0, c, &s);
            yy += step;
        }
        yy
    }
    #[allow(clippy::too_many_arguments)]
    pub fn para_center(&mut self, x: f32, y: f32, size: f32, step: f32, chars: usize, c: &str, t: &str) -> f32 {
        let mut yy = y;
        for line in wrap(t, chars) {
            self.text(x, yy, size, 6, c, &line);
            yy += step;
        }
        yy
    }

    /// The Bitcoin symbol (public domain): a tilted B with two strokes.
    pub fn btc(&mut self, cx: f32, cy: f32, size: f32, c: &str) {
        self.push(cx, cy, 14.0, 1.0);
        let w = (size * 0.085).max(1.2);
        for dx in [-0.17f32, 0.05] {
            self.line(size * dx, -size * 0.50, size * dx, -size * 0.36, w, c);
            self.line(size * dx, size * 0.36, size * dx, size * 0.50, w, c);
        }
        self.text_w(-size * 0.02, size * 0.36, size, 3, c, "B", size);
        self.pop();
    }
    /// An orange coin with the Bitcoin symbol.
    pub fn coin(&mut self, cx: f32, cy: f32, r: f32) {
        self.dot(cx, cy, r, "#F7931A");
        self.ring(cx, cy, r * 0.84, (r * 0.07).max(0.8), "#FFC46B");
        self.btc(cx, cy, r * 1.25, "#FFFFFF");
    }
    /// Vector icons, drawn so they look the same on every device.
    pub fn icon(&mut self, icon: Icon, cx: f32, cy: f32, s: f32, c: &str) {
        let u = s / 2.0;
        let w = (s / 8.0).max(1.4);
        match icon {
            Icon::Check => {
                self.line(cx - u * 0.8, cy, cx - u * 0.2, cy + u * 0.6, w * 1.3, c);
                self.line(cx - u * 0.2, cy + u * 0.6, cx + u * 0.9, cy - u * 0.7, w * 1.3, c);
            }
            Icon::Cross => {
                self.line(cx - u * 0.7, cy - u * 0.7, cx + u * 0.7, cy + u * 0.7, w * 1.3, c);
                self.line(cx + u * 0.7, cy - u * 0.7, cx - u * 0.7, cy + u * 0.7, w * 1.3, c);
            }
            Icon::Lock => {
                self.arc(cx, cy - u * 0.25, u * 0.5, 180.0, 180.0, w, c);
                self.rect(cx - u * 0.75, cy - u * 0.25, u * 1.5, u * 1.15, 2.0, c);
            }
            Icon::Star | Icon::StarOff => {
                let mut pts = Vec::with_capacity(10);
                for i in 0..10 {
                    let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let r = if i % 2 == 0 { u } else { u * 0.42 };
                    pts.push((cx + a.cos() * r, cy + a.sin() * r));
                }
                if icon == Icon::Star {
                    self.poly(&pts, c);
                } else {
                    for i in 0..10 {
                        let (a, b) = (pts[i], pts[(i + 1) % 10]);
                        self.line(a.0, a.1, b.0, b.1, w * 0.8, c);
                    }
                }
            }
            Icon::Play => self.poly(&[(cx - u * 0.6, cy - u * 0.8), (cx + u * 0.8, cy), (cx - u * 0.6, cy + u * 0.8)], c),
            Icon::Chevron => {
                self.line(cx - u * 0.3, cy - u * 0.7, cx + u * 0.4, cy, w * 1.2, c);
                self.line(cx + u * 0.4, cy, cx - u * 0.3, cy + u * 0.7, w * 1.2, c);
            }
            Icon::Chip => {
                self.stroke_rect(cx - u * 0.6, cy - u * 0.6, u * 1.2, u * 1.2, 2.0, w, c);
                self.rect(cx - u * 0.25, cy - u * 0.25, u * 0.5, u * 0.5, 1.0, c);
                for k in [-0.35f32, 0.35] {
                    self.line(cx + u * k, cy - u, cx + u * k, cy - u * 0.6, w, c);
                    self.line(cx + u * k, cy + u * 0.6, cx + u * k, cy + u, w, c);
                    self.line(cx - u, cy + u * k, cx - u * 0.6, cy + u * k, w, c);
                    self.line(cx + u * 0.6, cy + u * k, cx + u, cy + u * k, w, c);
                }
            }
            Icon::Flask => {
                self.line(cx - u * 0.3, cy - u * 0.9, cx - u * 0.3, cy - u * 0.2, w, c);
                self.line(cx + u * 0.3, cy - u * 0.9, cx + u * 0.3, cy - u * 0.2, w, c);
                self.line(cx - u * 0.5, cy - u * 0.9, cx + u * 0.5, cy - u * 0.9, w, c);
                self.poly(&[(cx - u * 0.3, cy - u * 0.2), (cx + u * 0.3, cy - u * 0.2), (cx + u * 0.9, cy + u * 0.9), (cx - u * 0.9, cy + u * 0.9)], c);
            }
            Icon::Net => {
                let p = [(cx, cy - u * 0.75), (cx - u * 0.8, cy + u * 0.6), (cx + u * 0.8, cy + u * 0.6)];
                for i in 0..3 {
                    let (a, b) = (p[i], p[(i + 1) % 3]);
                    self.line(a.0, a.1, b.0, b.1, w, c);
                }
                for (x, y) in p {
                    self.dot(x, y, u * 0.28, c);
                }
            }
            Icon::Menu => {
                for k in [-0.6f32, 0.0, 0.6] {
                    self.line(cx - u * 0.8, cy + u * k, cx + u * 0.8, cy + u * k, w * 1.2, c);
                }
            }
            Icon::Bolt => self.poly(&[(cx + u * 0.2, cy - u), (cx - u * 0.6, cy + u * 0.15), (cx - u * 0.05, cy + u * 0.15), (cx - u * 0.2, cy + u), (cx + u * 0.6, cy - u * 0.15), (cx + u * 0.05, cy - u * 0.15)], c),
            Icon::Clock => {
                self.ring(cx, cy, u * 0.85, w, c);
                self.line(cx, cy, cx, cy - u * 0.5, w, c);
                self.line(cx, cy, cx + u * 0.4, cy + u * 0.15, w, c);
            }
            Icon::Book => {
                self.stroke_rect(cx - u * 0.8, cy - u * 0.7, u * 1.6, u * 1.4, 2.0, w, c);
                self.line(cx, cy - u * 0.7, cx, cy + u * 0.7, w, c);
                self.line(cx - u * 0.5, cy - u * 0.25, cx - u * 0.25, cy - u * 0.25, w * 0.8, c);
                self.line(cx - u * 0.5, cy + u * 0.1, cx - u * 0.25, cy + u * 0.1, w * 0.8, c);
            }
            Icon::Chart => {
                self.line(cx - u * 0.8, cy + u * 0.8, cx + u * 0.8, cy + u * 0.8, w, c);
                for (k, h) in [(-0.5f32, 0.6f32), (0.0, 1.1), (0.5, 0.85)] {
                    self.rect(cx + u * k - u * 0.16, cy + u * 0.7 - u * h, u * 0.32, u * h, 1.0, c);
                }
            }
            Icon::Gear => {
                self.ring(cx, cy, u * 0.5, w * 1.2, c);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    self.line(cx + a.cos() * u * 0.6, cy + a.sin() * u * 0.6, cx + a.cos() * u * 0.95, cy + a.sin() * u * 0.95, w * 1.3, c);
                }
            }
            Icon::Trophy => {
                self.poly(&[(cx - u * 0.6, cy - u * 0.8), (cx + u * 0.6, cy - u * 0.8), (cx + u * 0.35, cy + u * 0.1), (cx - u * 0.35, cy + u * 0.1)], c);
                self.line(cx, cy + u * 0.1, cx, cy + u * 0.6, w, c);
                self.line(cx - u * 0.45, cy + u * 0.8, cx + u * 0.45, cy + u * 0.8, w * 1.3, c);
            }
            Icon::Film => {
                self.stroke_rect(cx - u * 0.85, cy - u * 0.6, u * 1.7, u * 1.2, 2.0, w, c);
                self.poly(&[(cx - u * 0.2, cy - u * 0.3), (cx + u * 0.35, cy), (cx - u * 0.2, cy + u * 0.3)], c);
            }
            Icon::Flag => {
                self.line(cx - u * 0.6, cy - u * 0.9, cx - u * 0.6, cy + u * 0.9, w * 1.2, c);
                self.poly(&[(cx - u * 0.6, cy - u * 0.85), (cx + u * 0.8, cy - u * 0.45), (cx - u * 0.6, cy - u * 0.05)], c);
            }
            Icon::Envelope => {
                self.stroke_rect(cx - u * 0.9, cy - u * 0.6, u * 1.8, u * 1.2, 2.0, w, c);
                self.line(cx - u * 0.9, cy - u * 0.6, cx, cy + u * 0.1, w, c);
                self.line(cx + u * 0.9, cy - u * 0.6, cx, cy + u * 0.1, w, c);
            }
            Icon::Tap => {
                self.dot(cx, cy + u * 0.1, u * 0.3, c);
                self.ring(cx, cy + u * 0.1, u * 0.6, w * 0.8, c);
                self.arc(cx, cy + u * 0.1, u * 0.95, 200.0, 140.0, w * 0.8, c);
            }
            Icon::Link => {
                self.stroke_rect(cx - u * 0.95, cy - u * 0.35, u * 1.05, u * 0.7, u * 0.35, w, c);
                self.stroke_rect(cx - u * 0.1, cy - u * 0.35, u * 1.05, u * 0.7, u * 0.35, w, c);
            }
            Icon::Shield => {
                self.poly(&[(cx - u * 0.75, cy - u * 0.8), (cx + u * 0.75, cy - u * 0.8), (cx + u * 0.75, cy + u * 0.1), (cx, cy + u * 0.95), (cx - u * 0.75, cy + u * 0.1)], c);
            }
            Icon::Pick => {
                self.line(cx - u * 0.7, cy + u * 0.8, cx + u * 0.5, cy - u * 0.4, w * 1.3, c);
                self.arc(cx + u * 0.1, cy + u * 0.1, u * 0.95, 250.0, 100.0, w * 1.4, c);
            }
            Icon::Coins => {
                self.ring(cx - u * 0.3, cy + u * 0.2, u * 0.55, w, c);
                self.dot(cx + u * 0.4, cy - u * 0.3, u * 0.5, c);
            }
            Icon::Key => {
                self.ring(cx - u * 0.45, cy, u * 0.4, w * 1.1, c);
                self.line(cx - u * 0.05, cy, cx + u * 0.9, cy, w * 1.2, c);
                self.line(cx + u * 0.55, cy, cx + u * 0.55, cy + u * 0.4, w, c);
                self.line(cx + u * 0.85, cy, cx + u * 0.85, cy + u * 0.3, w, c);
            }
            Icon::Pizza => {
                self.poly(&[(cx - u * 0.85, cy - u * 0.6), (cx + u * 0.85, cy - u * 0.6), (cx, cy + u * 0.95)], c);
                self.dot(cx - u * 0.25, cy - u * 0.25, u * 0.16, "#07090E");
                self.dot(cx + u * 0.3, cy - u * 0.2, u * 0.16, "#07090E");
                self.dot(cx, cy + u * 0.3, u * 0.16, "#07090E");
            }
            Icon::Picture => {
                self.stroke_rect(cx - u * 0.85, cy - u * 0.7, u * 1.7, u * 1.4, 2.0, w, c);
                self.poly(&[(cx - u * 0.7, cy + u * 0.55), (cx - u * 0.15, cy - u * 0.1), (cx + u * 0.2, cy + u * 0.25), (cx + u * 0.45, cy), (cx + u * 0.7, cy + u * 0.55)], c);
                self.dot(cx + u * 0.4, cy - u * 0.35, u * 0.14, c);
            }
            Icon::Rune => {
                self.line(cx - u * 0.2, cy - u * 0.9, cx - u * 0.2, cy + u * 0.9, w * 1.3, c);
                self.line(cx - u * 0.2, cy - u * 0.9, cx + u * 0.55, cy - u * 0.3, w * 1.3, c);
                self.line(cx - u * 0.2, cy - u * 0.15, cx + u * 0.55, cy + u * 0.45, w * 1.3, c);
            }
            Icon::Percent => {
                self.line(cx - u * 0.6, cy + u * 0.8, cx + u * 0.6, cy - u * 0.8, w * 1.2, c);
                self.ring(cx - u * 0.5, cy - u * 0.5, u * 0.26, w, c);
                self.ring(cx + u * 0.5, cy + u * 0.5, u * 0.26, w, c);
            }
            Icon::Fork => {
                self.line(cx - u * 0.9, cy, cx - u * 0.2, cy, w * 1.2, c);
                self.line(cx - u * 0.2, cy, cx + u * 0.8, cy - u * 0.65, w * 1.2, c);
                self.line(cx - u * 0.2, cy, cx + u * 0.8, cy + u * 0.65, w * 1.2, c);
                self.dot(cx + u * 0.8, cy - u * 0.65, u * 0.2, c);
                self.dot(cx + u * 0.8, cy + u * 0.65, u * 0.2, c);
            }
            Icon::Skull => {
                self.dot(cx, cy - u * 0.15, u * 0.75, c);
                self.rect(cx - u * 0.4, cy + u * 0.3, u * 0.8, u * 0.55, 2.0, c);
                self.dot(cx - u * 0.3, cy - u * 0.15, u * 0.2, "#07090E");
                self.dot(cx + u * 0.3, cy - u * 0.15, u * 0.2, "#07090E");
            }
            Icon::Recycle => {
                self.arc(cx, cy, u * 0.75, 20.0, 130.0, w * 1.2, c);
                self.arc(cx, cy, u * 0.75, 200.0, 130.0, w * 1.2, c);
                self.poly(&[(cx + u * 0.95, cy + u * 0.05), (cx + u * 0.45, cy + u * 0.05), (cx + u * 0.7, cy + u * 0.5)], c);
                self.poly(&[(cx - u * 0.95, cy - u * 0.05), (cx - u * 0.45, cy - u * 0.05), (cx - u * 0.7, cy - u * 0.5)], c);
            }
            Icon::Wallet => {
                self.stroke_rect(cx - u * 0.9, cy - u * 0.6, u * 1.8, u * 1.25, 3.0, w, c);
                self.rect(cx + u * 0.25, cy - u * 0.2, u * 0.7, u * 0.45, 2.0, c);
            }
            Icon::Pie => {
                self.ring(cx, cy, u * 0.8, w, c);
                self.poly(&[(cx, cy), (cx, cy - u * 0.8), (cx + u * 0.57, cy - u * 0.57), (cx + u * 0.8, cy)], c);
            }
            Icon::Half => {
                self.ring(cx, cy, u * 0.82, w, c);
                self.poly(&[(cx, cy - u * 0.82), (cx - u * 0.58, cy - u * 0.58), (cx - u * 0.82, cy), (cx - u * 0.58, cy + u * 0.58), (cx, cy + u * 0.82)], c);
            }
            Icon::Bug => {
                self.dot(cx, cy + u * 0.1, u * 0.5, c);
                self.dot(cx, cy - u * 0.5, u * 0.28, c);
                for k in [-1.0f32, 1.0] {
                    self.line(cx + k * u * 0.4, cy - u * 0.1, cx + k * u * 0.9, cy - u * 0.4, w, c);
                    self.line(cx + k * u * 0.5, cy + u * 0.15, cx + k * u * 0.95, cy + u * 0.15, w, c);
                    self.line(cx + k * u * 0.4, cy + u * 0.4, cx + k * u * 0.85, cy + u * 0.75, w, c);
                }
            }
            Icon::Crown => {
                self.poly(&[(cx - u * 0.85, cy + u * 0.55), (cx - u * 0.85, cy - u * 0.5), (cx - u * 0.4, cy), (cx, cy - u * 0.75), (cx + u * 0.4, cy), (cx + u * 0.85, cy - u * 0.5), (cx + u * 0.85, cy + u * 0.55)], c);
            }
            Icon::Info => {
                self.ring(cx, cy, u * 0.85, w, c);
                self.dot(cx, cy - u * 0.4, w * 0.8, c);
                self.line(cx, cy - u * 0.05, cx, cy + u * 0.45, w * 1.1, c);
            }
        }
    }
}

pub fn wrap(t: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in t.split('\n') {
        let mut cur = String::new();
        for w in para.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + w.chars().count() + 1 > limit {
                out.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
        out.push(cur);
    }
    out
}

/// Decode a frame into (op count, all text strings). Used by tests and tools;
/// it also documents the format for other readers.
pub fn inspect(data: &[u8]) -> Result<(usize, Vec<String>), String> {
    let mut i = 0;
    let mut ops = 0;
    let mut depth = 0i32;
    let mut texts = Vec::new();
    let need = |i: usize, n: usize| if i + n <= data.len() { Ok(()) } else { Err(format!("truncated at {i}")) };
    while i < data.len() {
        let op = data[i];
        i += 1;
        ops += 1;
        let skip = match op {
            1 => 24,
            2 => 28,
            3 => 24,
            4 => 20,
            5 => 16,
            6 => 28,
            7 => 24,
            8 => {
                need(i, 23)?;
                let len = u16::from_le_bytes([data[i + 21], data[i + 22]]) as usize;
                need(i, 23 + len)?;
                texts.push(String::from_utf8_lossy(&data[i + 23..i + 23 + len]).into_owned());
                23 + len
            }
            9 => {
                depth += 1;
                16
            }
            10 => {
                depth -= 1;
                0
            }
            11 => {
                need(i, 1)?;
                1 + data[i] as usize * 8 + 4
            }
            12 => {
                depth += 1;
                16
            }
            other => return Err(format!("unknown op {other} at {}", i - 1)),
        };
        need(i, skip)?;
        i += skip;
        if depth < 0 {
            return Err("unbalanced pop".into());
        }
    }
    if depth != 0 {
        return Err(format!("unbalanced push ({depth})"));
    }
    Ok((ops, texts))
}
