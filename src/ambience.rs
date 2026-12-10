//! Where you are mining. Every era happens in a place — a terminal on a
//! mailing list, a draft on paper, your room, a garage, a basement, an
//! industrial hall — and the screen takes its colours, its backdrop, its
//! light and its room tone from that place and from what is going on in it:
//! a power cut leaves it dark and silent, a fallen node turns the light red,
//! a block you find washes it in amber.
//!
//! Nothing here changes the game: it only reads it.

use crate::data::Kind;
use crate::draw::*;
use crate::fx::{ease_out, hash01, FxKind};
use crate::game::{Game, Page};
use crate::ui::{HEADER_H, NAV_H};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// 1997: a text terminal and a mailing list.
    Terminal,
    /// 2008: the design, still on paper.
    Draft,
    /// 2009: one PC in your room.
    Room,
    /// 2010–2011: graphics cards on a shelf in the garage.
    Garage,
    /// 2011–2013: FPGAs and the first ASICs, racked in a basement.
    Basement,
    /// 2016 on: an industrial hall.
    Hall,
}

pub fn place_of(era_id: &str) -> Place {
    match era_id {
        "hashcash" => Place::Terminal,
        "chain" | "rush" | "tempo" | "lab" => Place::Draft,
        "genesis" | "difficulty" => Place::Room,
        "gpu" | "overflow" | "pools" | "handover" => Place::Garage,
        "fpga" | "halving1" | "fork2013" | "asic" => Place::Basement,
        _ => Place::Hall,
    }
}

pub fn place(g: &Game) -> Place {
    place_of(g.era().id)
}

/// Short name for the header, in capitals.
pub fn name(p: Place, en: bool) -> &'static str {
    match (p, en) {
        (Place::Terminal, false) => "LISTA DE CORREO",
        (Place::Terminal, true) => "MAILING LIST",
        (Place::Draft, false) => "EL BORRADOR",
        (Place::Draft, true) => "THE DRAFT",
        (Place::Room, false) => "TU CUARTO",
        (Place::Room, true) => "YOUR ROOM",
        (Place::Garage, false) => "EL GARAJE",
        (Place::Garage, true) => "THE GARAGE",
        (Place::Basement, false) => "EL SÓTANO",
        (Place::Basement, true) => "THE BASEMENT",
        (Place::Hall, false) => "LA NAVE",
        (Place::Hall, true) => "THE HALL",
    }
}

struct Look {
    top: &'static str,
    bottom: &'static str,
    /// Grid and silhouettes.
    line: &'static str,
    shape: &'static str,
    /// The colour of the light in the place.
    glow: &'static str,
}

fn look(p: Place) -> Look {
    match p {
        Place::Terminal => Look { top: "#07120C", bottom: "#030705", line: "#0C1B12", shape: "#0F2217", glow: GREEN },
        Place::Draft => Look { top: "#0A1730", bottom: "#050A16", line: "#10213F", shape: "#17305A", glow: CYAN },
        Place::Room => Look { top: "#0D1022", bottom: "#06070D", line: "#111530", shape: "#191F3D", glow: "#8FA8FF" },
        Place::Garage => Look { top: "#140F1B", bottom: "#08060B", line: "#1B1426", shape: "#261C36", glow: "#D16BFF" },
        Place::Basement => Look { top: "#0B1418", bottom: "#05080A", line: "#101E24", shape: "#172B33", glow: "#5CFFD0" },
        Place::Hall => Look { top: "#08111C", bottom: "#04070B", line: "#0E1B2C", shape: "#15273F", glow: CYAN },
    }
}

/// What the machines are doing, as the room shows it.
#[derive(Clone, Copy)]
struct Mood {
    /// Power cut: no light, no LEDs.
    dark: bool,
    /// Something needs you: the LEDs are red.
    trouble: bool,
    /// Machines are hashing.
    busy: bool,
    /// Overclock 0..1: fans and LEDs speed up.
    hot: f32,
    still: bool,
}

fn mood(g: &Game) -> Mood {
    let main = g.kind() == Kind::Main;
    Mood {
        dark: main && g.power_out(),
        trouble: main && g.anything_down(),
        busy: g.my_rate() > 0.0 && !g.mining_blocked(),
        hot: if main { (g.overclock / g.overclock_cap().max(1e-9)).clamp(0.0, 1.0) as f32 } else { 0.0 },
        still: g.p.reduced,
    }
}

impl Mood {
    /// Colour of a status LED at this instant; `k` tells the LEDs apart.
    fn led(&self, now: i64, k: u32) -> Option<String> {
        if self.dark {
            return None;
        }
        let col = if self.trouble { RED } else { GREEN };
        if self.still {
            return Some(alpha(col, 0.55));
        }
        // Busy machines flicker fast and out of step; idle ones breathe.
        let period = if self.busy { 420.0 - 220.0 * self.hot } else { 2600.0 };
        let phase = (now as f32 / period + hash01(k) * 7.0).fract();
        let on = if self.busy { hash01(k.wrapping_mul(31).wrapping_add((now as f32 / period) as u32)) > 0.35 } else { phase < 0.6 };
        Some(alpha(col, if on { 0.75 } else { 0.18 }))
    }
    fn spin(&self, now: i64) -> f32 {
        if self.still || self.dark || !self.busy {
            0.0
        } else {
            (now as f32 / (5.0 - 3.0 * self.hot)) % 360.0
        }
    }
}

/// The full-screen backdrop, drawn before everything else.
pub fn backdrop(g: &Game, s: &mut Scene, h: f32, now: i64) {
    let p = place(g);
    let l = look(p);
    let m = mood(g);
    s.grad(0.0, 0.0, W, h, l.top, l.bottom);
    let t = if m.still { 0 } else { now };
    match p {
        Place::Terminal => hex_rain(s, h, t, &l),
        Place::Draft => paper_grid(s, h, t, &l),
        _ => {
            // A faint grid: tiles, pegboard, floor plates.
            let step = if p == Place::Hall { 39.0 } else { 26.0 };
            let mut x = 0.0;
            while x <= W {
                s.line(x, 0.0, x, h, 0.6, l.line);
                x += step;
            }
            let mut y = 0.0;
            while y <= h {
                s.line(0.0, y, W, y, 0.6, l.line);
                y += step;
            }
        }
    }
    // The place itself shows where the Mine screen leaves it room: the band
    // around the hash button.
    if g.page == Page::Mine {
        let r = if h < 760.0 { 64.0 } else { 78.0 };
        let cy = h - NAV_H - r - 30.0;
        let band = Band { top: cy - r - 22.0, lcd_top: cy - 25.0, lcd_bottom: cy + 25.0, floor: h - NAV_H - 8.0, side: W / 2.0 - r - 34.0 };
        match p {
            Place::Terminal => terminal(s, &band, now, &l, &m),
            Place::Draft => draft(s, &band, t, &l),
            Place::Room => room(s, &band, now, &l, &m),
            Place::Garage => garage(s, &band, now, &l, &m),
            Place::Basement => basement(s, &band, now, &l, &m),
            Place::Hall => hall(s, &band, now, &l, &m),
        }
    }
    // Dust in the light.
    if !m.still && !m.dark {
        for i in 0..14u32 {
            let life = 9000.0 + hash01(i * 7 + 1) * 9000.0;
            let ph = (now as f32 / life + hash01(i * 13 + 5)).fract();
            let x = hash01(i * 3 + 2) * W + (ph * 6.28 + i as f32).sin() * 9.0;
            let y = h - NAV_H - ph * (h - NAV_H - HEADER_H);
            s.dot(x, y, 0.8 + hash01(i + 40), &alpha(l.glow, 0.10 * (1.0 - (ph * 2.0 - 1.0).abs())));
        }
    }
    if m.dark {
        s.rect(0.0, 0.0, W, h, 0.0, "#8C000000");
    }
}

/// The free strip on each side of the hash button.
struct Band {
    top: f32,
    lcd_top: f32,
    lcd_bottom: f32,
    floor: f32,
    /// Width of each side strip (starting at x = 10 and ending at W − 10).
    side: f32,
}

fn hex_rain(s: &mut Scene, h: f32, t: i64, l: &Look) {
    const GLYPHS: [&str; 16] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f"];
    for c in 0..13u32 {
        let x = 15.0 + 30.0 * c as f32;
        let speed = 14.0 + hash01(c + 3) * 22.0;
        let off = (t as f32 / 1000.0 * speed + hash01(c + 90) * 400.0) % 120.0;
        let mut row = 0u32;
        let mut y = HEADER_H - 120.0 + off;
        while y < h - NAV_H {
            if y > HEADER_H {
                let slot = (t / 900) as u32 + row;
                let gl = GLYPHS[(hash01(c * 131 + slot * 17) * 16.0) as usize % 16];
                s.text(x, y, 10.0, 4, &alpha(l.glow, 0.05 + 0.07 * hash01(c * 7 + row)), gl);
            }
            y += 120.0 / 4.0;
            row += 1;
        }
    }
}

fn paper_grid(s: &mut Scene, h: f32, t: i64, l: &Look) {
    let mut i = 0;
    let mut x = 0.0;
    while x <= W {
        s.line(x, 0.0, x, h, if i % 4 == 0 { 1.0 } else { 0.5 }, if i % 4 == 0 { l.shape } else { l.line });
        x += 19.5;
        i += 1;
    }
    let mut j = 0;
    let mut y = 0.0;
    while y <= h {
        s.line(0.0, y, W, y, if j % 4 == 0 { 1.0 } else { 0.5 }, if j % 4 == 0 { l.shape } else { l.line });
        y += 19.5;
        j += 1;
    }
    // Registration marks, as on a plan.
    for (x, y) in [(14.0, HEADER_H + 14.0), (W - 14.0, HEADER_H + 14.0)] {
        s.ring(x, y, 5.0, 0.8, &alpha(l.glow, 0.18));
        s.line(x - 8.0, y, x + 8.0, y, 0.8, &alpha(l.glow, 0.18));
        s.line(x, y - 8.0, x, y + 8.0, 0.8, &alpha(l.glow, 0.18));
    }
    let _ = t;
}

fn terminal(s: &mut Scene, b: &Band, now: i64, l: &Look, m: &Mood) {
    // A prompt waiting on each side, as on a text terminal.
    let blink = m.still || (now / 530) % 2 == 0;
    for (x, txt) in [(12.0, "$ hashcash -mb20"), (W - 10.0 - b.side, "From: adam back")] {
        s.text(x, b.top + 26.0, 7.5, 2, &alpha(l.glow, 0.28), txt);
        s.text(x, b.top + 40.0, 7.5, 2, &alpha(l.glow, 0.20), if x < 100.0 { "X-Hashcash: 1:20" } else { "To: cypherpunks" });
    }
    if blink {
        s.rect(12.0, b.lcd_bottom + 18.0, 6.0, 10.0, 0.0, &alpha(l.glow, 0.45));
    }
    s.text(22.0, b.lcd_bottom + 27.0, 7.5, 2, &alpha(l.glow, 0.22), "_");
    s.line(10.0, b.floor, W - 10.0, b.floor, 1.0, &alpha(l.glow, 0.12));
}

fn draft(s: &mut Scene, b: &Band, t: i64, l: &Look) {
    // The idea being drawn: blocks pointing at the one before.
    let col = alpha(l.glow, 0.22);
    for (x0, y) in [(12.0, b.top + 22.0), (W - 10.0 - b.side, b.lcd_bottom + 22.0)] {
        for i in 0..3 {
            let x = x0 + i as f32 * 28.0;
            s.stroke_rect(x, y, 20.0, 20.0, 2.0, 1.0, &col);
            s.line(x + 4.0, y + 6.0, x + 16.0, y + 6.0, 0.8, &col);
            s.line(x + 4.0, y + 11.0, x + 12.0, y + 11.0, 0.8, &col);
            if i > 0 {
                // Dashed link back to the previous block.
                s.line(x - 8.0, y + 10.0, x - 5.0, y + 10.0, 1.0, &col);
                s.line(x - 3.0, y + 10.0, x, y + 10.0, 1.0, &col);
            }
        }
    }
    // A hand-drawn measure and a note in the margin.
    let sweep = ((t as f32 / 6000.0).sin() * 0.5 + 0.5) * 60.0;
    s.arc(12.0 + b.side / 2.0, b.floor - 26.0, 22.0, 180.0, 120.0 + sweep, 1.0, &col);
    s.text(W - 10.0 - b.side, b.top + 30.0, 7.5, 2, &alpha(l.glow, 0.30), "prev_hash →");
    s.text(W - 10.0 - b.side, b.top + 44.0, 7.5, 2, &alpha(l.glow, 0.22), "nonce++");
}

/// A tower PC seen from the front.
fn tower(s: &mut Scene, x: f32, y: f32, w: f32, hh: f32, now: i64, l: &Look, m: &Mood, k: u32) {
    s.rect(x, y, w, hh, 3.0, l.shape);
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, hh - 1.0, 3.0, 1.0, &mix(l.shape, l.glow, 0.18));
    // Drive bays, vents.
    s.rect(x + 4.0, y + 6.0, w - 8.0, 5.0, 1.0, l.line);
    s.rect(x + 4.0, y + 14.0, w - 8.0, 5.0, 1.0, l.line);
    let mut vy = y + hh - 20.0;
    while vy < y + hh - 5.0 {
        s.line(x + 5.0, vy, x + w - 5.0, vy, 1.0, l.line);
        vy += 4.0;
    }
    if let Some(c) = m.led(now, k) {
        s.dot(x + w - 7.0, y + 26.0, 1.8, &c);
    }
    if !m.dark {
        s.dot(x + 7.0, y + 26.0, 1.8, &alpha(GREEN, 0.6));
    }
}

fn room(s: &mut Scene, b: &Band, now: i64, l: &Look, m: &Mood) {
    // Left, above: the window at night.
    let (wx, wy, ww, wh) = (14.0, b.top + 4.0, b.side - 12.0, b.lcd_top - b.top - 16.0);
    s.rect(wx, wy, ww, wh, 2.0, "#0A1230");
    for i in 0..9u32 {
        let tw = if m.still { 1.0 } else { 0.5 + 0.5 * ((now as f32 / 900.0) + i as f32 * 1.7).sin().abs() };
        s.dot(wx + 5.0 + hash01(i * 5 + 1) * (ww - 10.0), wy + 4.0 + hash01(i * 9 + 2) * (wh - 14.0), 0.7, &alpha("#DDE6FF", 0.5 * tw));
    }
    s.dot(wx + ww * 0.72, wy + wh * 0.34, 7.0, "#C9D4F2");
    s.dot(wx + ww * 0.72 - 3.0, wy + wh * 0.34 - 2.0, 6.0, "#0A1230");
    s.stroke_rect(wx, wy, ww, wh, 2.0, 2.0, l.shape);
    s.line(wx + ww / 2.0, wy, wx + ww / 2.0, wy + wh, 2.0, l.shape);
    s.line(wx, wy + wh / 2.0, wx + ww, wy + wh / 2.0, 2.0, l.shape);
    s.rect(wx - 3.0, wy + wh, ww + 6.0, 3.0, 1.0, l.shape);
    // Left, below: the PC under the desk.
    let th = b.floor - b.lcd_bottom - 12.0;
    tower(s, 22.0, b.floor - th, 34.0, th, now, l, m, 1);
    // Right, above: a shelf with books and the router.
    let sx = W - 10.0 - b.side + 4.0;
    let sy = b.lcd_top - 14.0;
    s.rect(sx, sy, b.side - 8.0, 3.0, 1.0, l.shape);
    for (i, bw) in [5.0f32, 7.0, 4.0, 6.0, 5.0].iter().enumerate() {
        let bx = sx + 4.0 + i as f32 * 8.5;
        let bh = 20.0 + hash01(i as u32 + 11) * 12.0;
        s.rect(bx, sy - bh, *bw, bh, 1.0, &mix(l.shape, l.glow, 0.08 + 0.05 * i as f32));
    }
    s.rect(sx + b.side - 36.0, sy - 9.0, 24.0, 9.0, 2.0, l.shape);
    s.line(sx + b.side - 15.0, sy - 9.0, sx + b.side - 12.0, sy - 22.0, 1.2, l.shape);
    for i in 0..3u32 {
        if let Some(c) = m.led(now, 20 + i) {
            s.dot(sx + b.side - 31.0 + i as f32 * 5.0, sy - 4.5, 1.2, &c);
        }
    }
    // Right, below: the CRT on the desk, lighting the wall.
    let dy = b.floor - 14.0;
    let mx = sx + 8.0;
    let (mw, mh) = (b.side - 30.0, dy - b.lcd_bottom - 20.0);
    let my = dy - mh - 5.0;
    if !m.dark {
        let breathe = if m.still { 1.0 } else { 0.8 + 0.2 * (now as f32 / 1700.0).sin() };
        for (rr, a) in [(46.0, 0.035), (32.0, 0.05), (20.0, 0.06)] {
            s.dot(mx + mw / 2.0, my + mh / 2.0, rr, &alpha(l.glow, a * breathe));
        }
    }
    s.rect(mx, my, mw, mh, 4.0, l.shape);
    s.rect(mx + 4.0, my + 4.0, mw - 8.0, mh - 10.0, 2.0, if m.dark { "#05060A" } else { "#0B1A2E" });
    if !m.dark {
        for i in 0..4u32 {
            let wl = (mw - 16.0) * (0.35 + 0.6 * hash01(i + (now / 1400) as u32 * 5));
            s.line(mx + 7.0, my + 9.0 + i as f32 * 5.0, mx + 7.0 + wl, my + 9.0 + i as f32 * 5.0, 1.0, &alpha(if m.trouble { RED } else { GREEN }, 0.45));
        }
    }
    s.rect(mx + mw / 2.0 - 7.0, my + mh, 14.0, 5.0, 0.0, l.shape);
    s.rect(sx, dy, b.side - 8.0, 3.0, 1.0, l.shape);
    s.line(sx + 6.0, dy + 3.0, sx + 6.0, b.floor, 2.0, l.shape);
    s.line(sx + b.side - 14.0, dy + 3.0, sx + b.side - 14.0, b.floor, 2.0, l.shape);
    s.line(10.0, b.floor, W - 10.0, b.floor, 1.0, l.shape);
}

/// An open-air rig: a row of graphics cards with their fans.
fn gpu_row(s: &mut Scene, x: f32, y: f32, w: f32, now: i64, l: &Look, m: &Mood, k: u32) {
    s.rect(x, y + 17.0, w, 3.0, 1.0, l.shape);
    let n = ((w - 4.0) / 19.0) as u32;
    for i in 0..n {
        let cx = x + 11.0 + i as f32 * 19.0;
        s.rect(cx - 8.0, y, 16.0, 17.0, 2.0, l.shape);
        s.ring(cx, y + 8.5, 5.5, 1.0, &mix(l.shape, l.glow, 0.35));
        let a = m.spin(now) + i as f32 * 40.0;
        for j in 0..3 {
            s.arc(cx, y + 8.5, 3.5, a + j as f32 * 120.0, 50.0, 1.4, &alpha(l.glow, if m.dark { 0.08 } else { 0.38 }));
        }
        if let Some(c) = m.led(now, k * 16 + i) {
            s.dot(cx + 6.0, y + 15.0, 1.1, &c);
        }
    }
}

fn garage(s: &mut Scene, b: &Band, now: i64, l: &Look, m: &Mood) {
    for x0 in [12.0, W - 10.0 - b.side + 2.0] {
        let w = b.side - 4.0;
        // Shelving uprights.
        s.line(x0, b.top, x0, b.floor, 2.0, l.shape);
        s.line(x0 + w, b.top, x0 + w, b.floor, 2.0, l.shape);
        let k = if x0 < 100.0 { 1 } else { 5 };
        gpu_row(s, x0 + 2.0, b.top + 8.0, w - 4.0, now, l, m, k);
        gpu_row(s, x0 + 2.0, b.top + 38.0, w - 4.0, now, l, m, k + 1);
        gpu_row(s, x0 + 2.0, b.lcd_bottom + 12.0, w - 4.0, now, l, m, k + 2);
        gpu_row(s, x0 + 2.0, b.lcd_bottom + 42.0, w - 4.0, now, l, m, k + 3);
        // The glow of the cards on the wall behind.
        if !m.dark {
            s.dot(x0 + w / 2.0, b.lcd_bottom + 34.0, 44.0, &alpha(if m.trouble { RED } else { l.glow }, 0.035));
        }
    }
    // Extension leads on the floor.
    s.line(10.0, b.floor, W - 10.0, b.floor, 1.0, l.shape);
    s.arc(W / 2.0, b.floor - 30.0, 150.0, 60.0, 60.0, 1.2, l.shape);
}

/// A cabinet full of units, each with its status lights.
fn cabinet(s: &mut Scene, x: f32, y: f32, w: f32, hh: f32, now: i64, l: &Look, m: &Mood, k: u32) {
    s.rect(x, y, w, hh, 2.0, &mix(l.shape, "#000000", 0.35));
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, hh - 1.0, 2.0, 1.0, l.shape);
    let mut uy = y + 4.0;
    let mut i = 0u32;
    while uy + 7.0 < y + hh - 2.0 {
        s.rect(x + 3.0, uy, w - 6.0, 6.0, 1.0, l.shape);
        if let Some(c) = m.led(now, k * 64 + i * 2) {
            s.dot(x + 7.0, uy + 3.0, 1.1, &c);
        }
        if let Some(c) = m.led(now, k * 64 + i * 2 + 1) {
            s.dot(x + 11.0, uy + 3.0, 1.1, &c);
        }
        s.line(x + 16.0, uy + 3.0, x + w - 6.0, uy + 3.0, 1.0, l.line);
        uy += 8.0;
        i += 1;
    }
}

fn basement(s: &mut Scene, b: &Band, now: i64, l: &Look, m: &Mood) {
    // A cable tray along the ceiling, a pipe, and cabinets on both walls.
    s.rect(10.0, b.top, W - 20.0, 3.0, 1.0, l.shape);
    for x0 in [12.0, W - 10.0 - b.side + 2.0] {
        let w = (b.side - 10.0) / 2.0;
        for j in 0..2u32 {
            let x = x0 + j as f32 * (w + 6.0);
            cabinet(s, x, b.top + 10.0, w, b.lcd_top - b.top - 22.0, now, l, m, j + if x0 < 100.0 { 1 } else { 3 });
            cabinet(s, x, b.lcd_bottom + 10.0, w, b.floor - b.lcd_bottom - 10.0, now, l, m, j + if x0 < 100.0 { 5 } else { 7 });
            s.line(x + w / 2.0, b.top + 3.0, x + w / 2.0, b.top + 10.0, 1.0, l.shape);
        }
        if !m.dark {
            s.dot(x0 + b.side / 2.0, b.lcd_bottom + 40.0, 46.0, &alpha(if m.trouble { RED } else { l.glow }, 0.03));
        }
    }
    s.line(10.0, b.floor, W - 10.0, b.floor, 1.0, l.shape);
}

fn hall(s: &mut Scene, b: &Band, now: i64, l: &Look, m: &Mood) {
    // Two walls of machines running away towards a point behind the button.
    let (vx, vy) = (W / 2.0, b.top + 34.0);
    for side in [-1.0f32, 1.0] {
        let x_near = if side < 0.0 { 10.0 } else { W - 10.0 };
        let x_far = vx + side * (W / 2.0 - b.side - 4.0);
        let at = |f: f32, yn: f32| (x_near + (x_far - x_near) * f, yn + (vy - yn) * f * 0.62);
        // The wall.
        let (a, c) = (at(0.0, b.top - 6.0), at(1.0, b.top - 6.0));
        let (d, e) = (at(1.0, b.floor), at(0.0, b.floor));
        s.poly(&[a, c, d, e], &mix(l.shape, "#000000", 0.45));
        // Shelves and uprights, in perspective.
        for r in 0..7 {
            let yn = b.top - 6.0 + (b.floor - b.top + 6.0) * r as f32 / 6.0;
            let (p, q) = (at(0.0, yn), at(1.0, yn));
            s.line(p.0, p.1, q.0, q.1, 1.0, l.shape);
        }
        for cidx in 0..7u32 {
            let f = 1.0 - (1.0 - cidx as f32 / 7.0).powf(1.6);
            let (p, q) = (at(f, b.top - 6.0), at(f, b.floor));
            s.line(p.0, p.1, q.0, q.1, 1.0, l.shape);
            // One light per machine.
            let f2 = 1.0 - (1.0 - (cidx as f32 + 0.5) / 7.0).powf(1.6);
            for r in 0..6u32 {
                let yn = b.top - 6.0 + (b.floor - b.top + 6.0) * (r as f32 + 0.5) / 6.0;
                let (lx, ly) = at(f2, yn);
                if let Some(c) = m.led(now, cidx * 8 + r + if side < 0.0 { 0 } else { 500 }) {
                    s.dot(lx, ly, 1.5 - 0.8 * f2, &c);
                }
            }
        }
    }
    // Strip lights on the ceiling, receding.
    if !m.dark {
        for i in 0..3 {
            let f = i as f32 / 3.0;
            let y = b.top - 2.0 + (vy - b.top) * f;
            let half = (W / 2.0 - 60.0) * (1.0 - f * 0.75);
            s.line(vx - half * 0.25, y, vx + half * 0.25, y, 2.0 - f, &alpha("#DDEBFF", 0.16 - 0.04 * f));
        }
    }
    s.line(10.0, b.floor, W - 10.0, b.floor, 1.0, l.shape);
}

/// Light over the finished frame: the room reacting to what just happened.
pub fn lights(g: &Game, s: &mut Scene, h: f32, now: i64) {
    let m = mood(g);
    let bottom = h - NAV_H;
    if m.dark {
        // Only the phone lights the room.
        s.grad(0.0, HEADER_H, W, 90.0, "#99000000", "#00000000");
        s.grad(0.0, bottom - 120.0, W, 120.0, "#00000000", "#99000000");
    } else if m.trouble {
        let pulse = if m.still { 0.7 } else { 0.45 + 0.55 * (now as f32 / 520.0).sin().abs() };
        s.grad(0.0, HEADER_H, W, 70.0, &alpha(RED, 0.16 * pulse), &alpha(RED, 0.0));
        s.grad(0.0, bottom - 90.0, W, 90.0, &alpha(RED, 0.0), &alpha(RED, 0.18 * pulse));
    }
    for f in &g.fx {
        let (col, life, strength) = match f.kind {
            FxKind::BlockWin { .. } => (AMBER, 1500.0, 0.30),
            FxKind::PoolBlock { .. } => (GREEN, 1100.0, 0.16),
            FxKind::Stale { .. } => (RED, 1100.0, 0.22),
            FxKind::Halving { .. } => (PURPLE, 1800.0, 0.24),
            FxKind::Achievement { .. } => (CYAN, 1200.0, 0.14),
            _ => continue,
        };
        let t = (now - f.at) as f32 / life;
        if !(0.0..1.0).contains(&t) {
            continue;
        }
        let a = strength * (1.0 - ease_out(t));
        let rise = 160.0 + 200.0 * ease_out(t);
        s.grad(0.0, bottom - rise, W, rise, &alpha(col, 0.0), &alpha(col, a));
        s.grad(0.0, HEADER_H, W, 50.0, &alpha(col, a * 0.5), &alpha(col, 0.0));
    }
}

/// Background music: its volume in percent, zero for silence. Films bring
/// their own sound, so it steps aside for them.
pub fn music(g: &Game) -> i32 {
    if g.p.muted || !g.p.music || g.page == Page::Cinema || g.catchup_active() {
        0
    } else {
        22
    }
}

/// Room tone for the phone's speaker: which loop, how loud and how fast.
/// Packed as kind | volume % << 8 | rate % << 16; zero is silence.
pub fn sound(g: &Game) -> i32 {
    if g.p.muted || !g.p.ambient || g.page == Page::Cinema || g.held() {
        return 0;
    }
    let m = mood(g);
    if m.dark {
        // A power cut is, above all, silence.
        return 0;
    }
    // 1: a PC fan. 2: the whine of a wall of ASICs.
    let (kind, vol, rate) = match place(g) {
        Place::Terminal => (1, 7.0, 88.0),
        Place::Draft => (1, 5.0, 82.0),
        Place::Room => (1, 10.0, 100.0),
        Place::Garage => (1, 17.0, 122.0),
        Place::Basement => (2, 13.0, 92.0),
        Place::Hall => (2, 18.0, 104.0),
    };
    let load = if g.power_on() { (g.watts_used() / g.power_cap().max(1.0)).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let heat = g.overclock_heat.clamp(0.0, 1.0) as f32;
    let (vol, rate) = if m.busy {
        (vol * (1.0 + 0.30 * m.hot + 0.22 * load + 0.15 * heat), rate * (1.0 + 0.12 * m.hot + 0.08 * load + 0.08 * heat))
    } else {
        (vol * 0.45, rate * 0.86)
    };
    kind | ((vol.round() as i32).clamp(1, 100) << 8) | ((rate.round() as i32).clamp(50, 200) << 16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::ERAS;

    #[test]
    fn every_era_has_a_place_and_places_follow_history() {
        let seq: Vec<Place> = ERAS.iter().map(|e| place_of(e.id)).collect();
        assert_eq!(seq[0], Place::Terminal);
        assert_eq!(place_of("genesis"), Place::Room);
        assert_eq!(place_of("gpu"), Place::Garage);
        assert_eq!(place_of("asic"), Place::Basement);
        assert_eq!(*seq.last().unwrap(), Place::Hall);
        // Never back to a humbler place: the hardware only grows.
        let rank = |p: Place| [Place::Terminal, Place::Draft, Place::Room, Place::Garage, Place::Basement, Place::Hall].iter().position(|x| *x == p).unwrap();
        assert!(seq.windows(2).all(|w| rank(w[0]) <= rank(w[1])));
        // The header has room for eleven characters next to the wallet.
        for e in ERAS.iter().filter(|e| e.kind == Kind::Main) {
            for en in [false, true] {
                assert!(name(place_of(e.id), en).chars().count() <= 12, "{}", e.id);
            }
        }
    }
}
