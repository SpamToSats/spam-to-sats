//! The Mine screen: goal card, an era-specific monitor and the hash console.

use crate::data::*;
use crate::draw::*;
use crate::fx::{ease_in, ease_out, ease_out_back, hash01, FxKind};
use crate::game::*;
use crate::sim;
use crate::ui::{goal_tab, scanlines, HEADER_H, NAV_H};

pub fn mine(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let r = if h < 760.0 { 64.0 } else { 78.0 };
    let cy = h - NAV_H - r - 30.0;
    let cx = W / 2.0;
    let top = goal_and_notices(g, s, now);
    let bar_top = top;
    let top = if g.kind() == Kind::Main { top + if g.anything_down() { 62.0 } else { 32.0 } } else { top };
    let asking = g.kind() == Kind::Mail && g.has("stamper") && !g.s.replay_done;
    // The question needs its answers, not the hash deck. In portrait it uses that space.
    let bottom = if asking { h - NAV_H - 12.0 } else { cy - r - 30.0 };
    if !asking {
        s.hit(0.0, top, W, h - NAV_H - top, "hash");
    }
    machine(g, s, top, bottom, now);
    crate::ui_ops::status_bar(g, s, bar_top, now);
    if !asking {
        deck(g, s, cx, cy, r, now);
    }
    local_fx(g, s, now);
}

/// The same goal and hash controls beside the same era monitor on wide screens.
pub fn mine_wide(g: &mut Game, s: &mut Scene, h: f32, right: f32, now: i64) {
    let top = goal_and_notices(g, s, now);
    let r = ((h - NAV_H - top - 40.0) / 2.0).clamp(40.0, if h < 520.0 { 54.0 } else { 78.0 });
    let cy = h - NAV_H - r - 20.0;
    s.hit(0.0, top, W, (h - NAV_H - top).max(0.0), "hash");
    deck(g, s, W / 2.0, cy, r, now);
    let mut monitor = Scene::new();
    let bar_top = HEADER_H + 8.0;
    let top = bar_top + if g.kind() == Kind::Main { if g.anything_down() { 62.0 } else { 32.0 } } else { 0.0 };
    let bottom = h - NAV_H - 12.0;
    let asking = g.kind() == Kind::Mail && g.has("stamper") && !g.s.replay_done;
    if !asking {
        monitor.hit(0.0, top, W, bottom - top, "hash");
    }
    machine(g, &mut monitor, top, bottom, now);
    crate::ui_ops::status_bar(g, &mut monitor, bar_top, now);
    s.append_at(monitor, right, 0.0, 1.0);
    local_fx(g, s, now);
}

/// Keep the campaign context visible while browsing the shared pages.
pub fn overview(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let en = g.en();
    let mut y = goal_card(g, s, now) + 12.0;
    let btn_y = (h - NAV_H - 54.0).max(y + 110.0);
    s.panel(10.0, y, W - 20.0, 82.0);
    s.text(24.0, y + 22.0, 9.5, 2, SOFT, if en { "CAMPAIGN" } else { "CAMPAÑA" });
    s.text(W - 24.0, y + 22.0, 9.5, 7, CYAN, &format!("{} · {}/{}", g.era().year, g.s.era + 1, ERAS.len()));
    s.text_w(24.0, y + 48.0, 17.5, 1, TEXT, g.era().title.get(en), W - 48.0);
    let place = crate::ambience::name(crate::ambience::place(g), en);
    s.text_w(24.0, y + 68.0, 9.5, 2, AMBER, place, W - 48.0);
    y += 92.0;
    // Live mini-telemetry while browsing secondary pages on wide screens.
    if y + 114.0 <= btn_y {
        let tw = (W - 28.0) / 2.0;
        if g.kind() == Kind::Main {
            let height = g.core.height();
            let rate = if g.rate_shown > 0.0 { g.rate_shown } else { g.my_rate() };
            let share = crate::ui_ops::pct_label(g.share(), en);
            s.lcd(10.0, y, tw, 46.0, if en { "HASH RATE" } else { "POTENCIA" }, &fmt_rate(rate), AMBER);
            s.lcd(18.0 + tw, y, tw, 46.0, if en { "NETWORK SHARE" } else { "PARTE DE LA RED" }, &share, CYAN);
            y += 54.0;
            s.lcd(10.0, y, tw, 46.0, if en { "BLOCK HEIGHT" } else { "ALTURA" }, &format!("#{}", fmt_int(height, en)), TEXT);
            let next_h = (height / 210_000 + 1) * 210_000;
            s.lcd(18.0 + tw, y, tw, 46.0, if en { "NEXT HALVING" } else { "PRÓX. HALVING" }, &fmt_int(next_h - height, en), PURPLE);
            y += 54.0;
            if y + 36.0 <= btn_y {
                let ws = g.core.get(12) as u64;
                let left = (ws / MAIN_WINDOW as u64 + 1) * MAIN_WINDOW as u64 - height.max(ws);
                let prog = 1.0 - (left as f32 / MAIN_WINDOW as f32).clamp(0.0, 1.0);
                s.rect(10.0, y, W - 20.0, 30.0, 7.0, "#0C131F");
                s.stroke_rect(10.5, y + 0.5, W - 21.0, 29.0, 7.0, 1.0, "#1D2B42");
                s.text(20.0, y + 12.5, 8.0, 2, CYAN, if en { "RETARGET EPOCH" } else { "ÉPOCA DE REAJUSTE" });
                let eta = fmt_duration(g.retarget_eta_sim(), en);
                s.text_w(W - 20.0, y + 12.5, 8.0, 7, SOFT, &format!("{} {} · ≈ {eta}", fmt_int(left, en), if en { "left" } else { "faltan" }), W - 150.0);
                s.bar(20.0, y + 19.0, W - 40.0, 4.5, prog, CYAN);
                y += 38.0;
            }
        } else {
            s.lcd(10.0, y, tw, 46.0, if en { "BY HAND" } else { "A MANO" }, &fmt_int(g.s.manual_hashes, en), AMBER);
            s.lcd(18.0 + tw, y, tw, 46.0, if en { "AUTO RATE" } else { "AUTO" }, &if g.lab_rate() > 0.0 { format!("{:.0}/s", g.lab_rate()) } else { "—".into() }, GREEN);
            y += 54.0;
        }
        if g.s.best_zero_bits > 0 && y + 32.0 <= btn_y {
            s.rect(10.0, y, W - 20.0, 28.0, 7.0, "#0E1624");
            s.stroke_rect(10.5, y + 0.5, W - 21.0, 27.0, 7.0, 1.0, &alpha(AMBER, 0.35));
            s.text(20.0, y + 18.0, 8.5, 2, AMBER, &format!("{} · {}b", if en { "BEST SHA-256d" } else { "MEJOR SHA-256d" }, g.s.best_zero_bits));
            s.text(W - 20.0, y + 18.0, 9.0, 7, GREEN, &format!("{}…", &g.s.best_hash_hex[..g.s.best_hash_hex.len().min(10)]));
        }
    }
    s.button(10.0, btn_y, W - 20.0, 44.0,
        if en { "Return to mining" } else { "Volver a minar" }, "tab:mine", Btn::Hot);
}

fn goal_and_notices(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let mut top = goal_card(g, s, now) + 8.0;
    if g.s.visiting {
        // Replaying a lab: the campaign waits, frozen, one tap away.
        let en = g.en();
        s.rect(10.0, top, W - 20.0, 34.0, 7.0, "#171230");
        s.stroke_rect(10.5, top + 0.5, W - 21.0, 33.0, 7.0, 1.0, PURPLE);
        s.icon(Icon::Recycle, 25.0, top + 17.0, 12.0, PURPLE);
        s.text_w(38.0, top + 21.0, 9.5, 2, PURPLE, if en { "REPLAYING · THE CAMPAIGN GOES ON" } else { "REJUGANDO · LA CAMPAÑA SIGUE" }, W - 190.0);
        s.button(W - 142.0, top + 4.0, 128.0, 26.0, if en { "Back to campaign" } else { "Volver a la campaña" }, "lab:home", Btn::Plain);
        top += 40.0;
    }
    if let Some(f) = crate::cinema::pending_extra(g).filter(|_| !g.s.visiting) {
        // A film about something this chapter lets you do: offered here,
        // by the goals, until it is watched or waved away.
        let en = g.en();
        s.rect(10.0, top, W - 20.0, 34.0, 7.0, "#0F2418");
        s.stroke_rect(10.5, top + 0.5, W - 21.0, 33.0, 7.0, 1.0, GREEN);
        s.icon(Icon::Play, 25.0, top + 17.0, 12.0, GREEN);
        s.text(38.0, top + 13.5, 8.0, 2, GREEN, if en { "NEW FILM" } else { "VÍDEO NUEVO" });
        s.text_w(38.0, top + 26.5, 10.0, 0, TEXT, &{ let m = f.mechanic.get(en); let mut c = m.chars(); c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }, W - 150.0);
        s.button(W - 104.0, top + 4.0, 62.0, 26.0, if en { "Watch" } else { "Ver" }, &format!("film:{}", f.id), Btn::Go);
        s.button(W - 38.0, top + 4.0, 24.0, 26.0, "×", &format!("filmskip:{}", f.id), Btn::Plain);
        top += 40.0;
    }
    top
}

fn machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    match g.kind() {
        Kind::Mail => mail_machine(g, s, top, bottom, now),
        Kind::Chain => chain_machine(g, s, top, bottom, now),
        Kind::Rush => crate::ui_workshop::rush_machine(g, s, top, bottom, now),
        Kind::Tempo => crate::ui_workshop::tempo_machine(g, s, top, bottom, now),
        Kind::Lab | Kind::Main => race_machine(g, s, top, bottom, now),
    }
}

// ---------------------------------------------------------------------------
// Goal card: always says what to do now and why.
// ---------------------------------------------------------------------------
fn goal_card(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let en = g.en();
    let y = HEADER_H + 8.0;
    let e = g.era();
    let mut hgt = 84.0;
    let x = 10.0;
    let w = W - 20.0;
    match g.current_goal() {
        Some(i) => {
            let gd = &e.goals[i];
            let (v, n) = g.goal_progress(gd.goal);
            let blocked = g.goal_blocked(gd.goal);
            let blocked_lines = blocked.as_deref().map(|msg| wrap(msg, 42));
            if blocked_lines.as_ref().is_some_and(|l| l.len() > 1) {
                hgt = 96.0;
            }
            let flash = (now - g.goal_flash) < 1200;
            let glow = if flash { 0.5 + 0.5 * ((now - g.goal_flash) as f32 / 120.0).sin().abs() } else { 0.0 };
            s.rect(x, y, w, hgt, 9.0, "#0E1624");
            s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, hgt - 1.0, 9.0, 1.2, &mix("#2D4060", GREEN, glow));
            s.rect(x, y + 9.0, 3.5, hgt - 18.0, 1.5, AMBER);
            s.text(x + 14.0, y + 19.0, 9.5, 2, AMBER, &format!("{} {}/{}", if en { "GOAL" } else { "OBJETIVO" }, i + 1, e.goals.len()));
            // Pips for all goals of the era.
            for j in 0..e.goals.len() {
                let px = x + w - 14.0 - (e.goals.len() - j) as f32 * 14.0 + 4.0;
                if j < i {
                    s.rect(px, y + 10.0, 10.0, 10.0, 2.5, GREEN_D);
                    s.icon(Icon::Check, px + 5.0, y + 15.0, 8.0, GREEN);
                } else {
                    s.rect(px, y + 10.0, 10.0, 10.0, 2.5, if j == i { AMBER } else { "#223048" });
                }
            }
            s.text_w(x + 14.0, y + 41.0, 15.5, 1, TEXT, gd.title.get(en), w - 28.0);
            let frac = if n > 0.0 { (v / n) as f32 } else { 0.0 };
            let maturing = g.goal_maturing(gd.goal);
            let label = if maturing.is_some() { (if en { "maturing" } else { "madurando" }).to_string() } else { progress_label(g, gd.goal, v, n) };
            s.seg_bar(x + 14.0, y + 50.0, w - 118.0, 8.0, frac, 22, AMBER);
            s.text_w(x + w - 14.0, y + 58.5, 11.0, 7, AMBER, &label, 86.0);
            // Where to go, or how long it should take.
            let tab = goal_tab(gd.goal);
            let note = match tab {
                Some(Page::Research) => Some((if en { "RESEARCH ▸" } else { "INVESTIGAR ▸" }).to_string()),
                Some(Page::Rigs) => Some((if en { "RIGS ▸" } else { "EQUIPO ▸" }).to_string()),
                _ if matches!(gd.goal, Goal::Speed(_)) => Some((if en { "CLOCK ↗" } else { "RELOJ ↗" }).to_string()),
                _ if blocked.is_some() => Some((if en { "not this way" } else { "así no" }).to_string()),
                _ => g.goal_eta(gd.goal).map(|t| format!("≈ {}", fmt_duration(t, en))),
            };
            let room = if note.is_some() { w - 28.0 - 78.0 } else { w - 28.0 };
            // If mining this way can never get there, say so instead.
            match (blocked_lines.as_deref(), &maturing) {
                (Some(lines), _) => {
                    for (k, line) in lines.iter().take(2).enumerate() {
                        s.text_w(x + 14.0, y + 74.0 + k as f32 * 11.5, 10.0, 0, RED, line, room);
                    }
                }
                // Mined, and not spendable yet: say so, and how long is left.
                (None, Some(msg)) => s.text_w(x + 14.0, y + 75.0, 10.5, 0, AMBER, msg, room),
                (None, None) => s.text_w(x + 14.0, y + 75.0, 10.5, 0, SOFT, gd.why.get(en), room),
            }
            if let Some(n) = note {
                s.text_w(x + w - 14.0, y + 75.0, 9.5, 7, if tab.is_some() || matches!(gd.goal, Goal::Speed(_)) { AMBER } else { DIM }, &n, 74.0);
            }
            s.hit_named(x, y, w, hgt, "goals", &format!("{} {}/{}: {} · {label}", if en { "Goal" } else { "Objetivo" }, i + 1, e.goals.len(), gd.title.get(en)));
        }
        None => {
            let pulse = 0.5 + 0.5 * ((now as f32) / 260.0).sin();
            let done = g.s.done && g.s.era + 1 >= ERAS.len();
            s.rect(x, y + 3.0, w, hgt, 9.0, &mix(GREEN, "#000000", 0.75));
            s.rect(x, y, w, hgt, 9.0, "#0F2418");
            s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, hgt - 1.0, 9.0, 2.0, &alpha(GREEN, 0.5 + 0.5 * pulse));
            let next = ERAS.get(g.s.era + 1);
            let (kicker, label, sub) = match next {
                _ if g.s.visiting => (
                    (if g.kind() == Kind::Main { if en { "CHAPTER COMPLETE" } else { "EPISODIO COMPLETADO" } } else if en { "LAB COMPLETE" } else { "LABORATORIO COMPLETADO" }).to_string(),
                    (if en { "Back to the campaign" } else { "Volver a la campaña" }).to_string(),
                    (if en { "It stays as you leave it; you can come back." } else { "Se queda como lo dejas; puedes volver cuando quieras." }).to_string(),
                ),
                Some(n) => (
                    (if en { "ERA COMPLETE" } else { "ERA COMPLETADA" }).to_string(),
                    format!("{} {} · {}", if en { "Travel to" } else { "Viaja a" }, n.year, n.title.get(en)),
                    (if en { "Tap to continue the story." } else { "Toca para seguir la historia." }).to_string(),
                ),
                None if done => (
                    (if en { "CAMPAIGN COMPLETE" } else { "CAMPAÑA COMPLETADA" }).to_string(),
                    (if en { "You mined through Bitcoin's history" } else { "Has minado toda la historia de Bitcoin" }).to_string(),
                    (if en { "Tap to see your statistics. You can keep mining." } else { "Toca para ver tus estadísticas. Puedes seguir minando." }).to_string(),
                ),
                None => (
                    (if en { "FINAL ERA COMPLETE" } else { "ÚLTIMA ERA COMPLETADA" }).to_string(),
                    (if en { "Finish the campaign" } else { "Termina la campaña" }).to_string(),
                    (if en { "Tap to close the campaign." } else { "Toca para cerrar la campaña." }).to_string(),
                ),
            };
            s.text(x + 14.0, y + 21.0, 9.5, 2, GREEN, &kicker);
            s.text_w(x + 14.0, y + 46.0, 15.0, 1, TEXT, &label, w - 70.0);
            s.text_w(x + 14.0, y + 69.0, 10.5, 0, SOFT, &sub, w - 70.0);
            s.dot(x + w - 34.0, y + hgt / 2.0, 19.0, GREEN);
            s.icon(Icon::Play, x + w - 32.0, y + hgt / 2.0, 18.0, INK);
            s.hit_named(x, y, w, hgt, if g.s.visiting { "lab:home" } else if done { "stats" } else { "next_era" }, &label);
        }
    }
    y + hgt
}

fn progress_label(g: &Game, goal: Goal, v: f64, n: f64) -> String {
    let en = g.en();
    match goal {
        Goal::Share(_) => format!("{} / {}", crate::ui_ops::pct_label(v, en), crate::ui_ops::pct_label(n, en)),
        Goal::RushRate(_) => format!("{:.2}/{:.0}", v.min(n), n),
        Goal::Fees(_) if n >= 10.0 => format!("{:.1}/{:.0} BTC", v, n),
        Goal::Fees(_) => format!("{:.3}/{} BTC", v, n),
        Goal::Overtake => format!("{}/{}", v.min(n) as u64, n as u64),
        Goal::Height(_) if matches!(g.era().id, "overflow" | "fork2013") => format!("{}/{}", v.min(n) as u64, n as u64),
        Goal::Height(_) => format!("#{}", fmt_int((g.era().height as f64 + v) as u64, en)),
        Goal::Replay | Goal::Research(_) | Goal::Tamper | Goal::Exploit | Goal::Halving | Goal::LockIn | Goal::Speed(_) | Goal::NodeRestart | Goal::PoolJoin => {
            (if en { "to do" } else { "pendiente" }).into()
        }
        _ => format!("{}/{}", fmt_int(v.min(n) as u64, en), fmt_int(n as u64, en)),
    }
}

// ---------------------------------------------------------------------------
// Console deck: readouts and the hash button.
// ---------------------------------------------------------------------------
fn deck(g: &mut Game, s: &mut Scene, cx: f32, cy: f32, r: f32, now: i64) {
    let en = g.en();
    let reduced = g.p.reduced;
    // Side readouts.
    let rate = if g.rate_shown > 0.0 { g.rate_shown } else { g.my_rate() };
    let lw = cx - r - 34.0;
    s.lcd(10.0, cy - 25.0, lw, 50.0, if en { "BY HAND" } else { "A MANO" }, &fmt_int(g.s.manual_hashes, en), AMBER);
    s.lcd(W - 10.0 - lw, cy - 25.0, lw, 50.0, if en { "AUTO · SILENT" } else { "AUTO · SILENCIO" }, &if rate > 0.0 { fmt_rate(rate) } else { "—".into() }, if rate > 0.0 { GREEN } else { DIM });
    let since = (now - g.pressed_at) as f32;
    let down = if since < 150.0 && !reduced { 1.0 - ease_out_back(since / 150.0) } else { 0.0 };
    let k = 1.0 - 0.07 * down;
    // Invitation while the goal needs taps.
    let wants_taps = g.kind() == Kind::Mail && g.s.emails_total < 2 || g.kind() == Kind::Chain && g.chain_valid() == 0;
    if wants_taps && !reduced {
        for j in 0..2 {
            let p = (((now + j * 700) % 1400) as f32) / 1400.0;
            s.ring(cx, cy, r + 6.0 + p * 30.0, 3.0 * (1.0 - p), &alpha(AMBER, 0.55 * (1.0 - p)));
        }
    }
    let combo_hot = if !reduced && g.combo >= 4 && now - g.last_tap < 700 { ((g.combo - 3) as f32 / 14.0).clamp(0.0, 1.0) } else { 0.0 };
    let aura_col = if g.overclock_heat > 0.55 { RED } else if combo_hot > 0.4 { GREEN } else { AMBER };
    for (i, a) in [(22.0, 0.05 + 0.05 * combo_hot), (13.0, 0.08 + 0.06 * combo_hot), (6.0, 0.12 + 0.08 * combo_hot)] {
        s.dot(cx, cy, r + i, &alpha(aura_col, a));
    }
    // Socket.
    s.dot(cx, cy + 5.0, r + 3.0, "#000000");
    s.ring(cx, cy, r + 3.0, 2.0, "#3A2A10");
    s.push(cx, cy + 4.0 * down, 0.0, k);
    // Custom button: the dark retro key with the Bitcoin symbol embossed.
    let main = g.kind() == Kind::Main;
    s.dot(0.0, 6.0 * (1.0 - down), r, "#1C1204");
    s.dot(0.0, 0.0, r, "#2B1C07");
    s.dot(0.0, -r * 0.04, r * 0.92, "#3A2709");
    s.dot(0.0, -r * 0.08, r * 0.78, if main { "#5A3608" } else { "#47300B" });
    s.ring(0.0, 0.0, r, 4.0, if main { "#F7931A" } else { AMBER });
    s.arc(0.0, 0.0, r * 0.9, 200.0, 70.0, 2.0, "#33FFFFFF");
    // Silent automatic work: a slow rotating dashed ring.
    let auto = rate > 0.0;
    if auto && !reduced {
        let rot = ((now % 8000) as f32 / 8000.0) * 360.0;
        for j in 0..12 {
            s.arc(0.0, 0.0, r * 0.84, rot + j as f32 * 30.0, 10.0, 2.0, &alpha(AMBER, 0.5));
        }
    } else {
        s.ring(0.0, 0.0, r * 0.84, 1.0, &alpha(AMBER, 0.3));
    }
    let flash = (now - g.last_hash_at) < 380 && g.last_hash_ok;
    let sub = match g.kind() {
        Kind::Mail => if en { "1 TAP = 1 STAMP TRY" } else { "1 TOQUE = 1 SELLO" },
        _ => if en { "1 TAP = 1 HASH" } else { "1 TOQUE = 1 HASH" },
    };
    let sym = if flash { GREEN } else if main { "#F7931A" } else { AMBER };
    s.btc(1.5, -r * 0.24 + 2.5, r * 0.80, "#1C1204");
    s.btc(0.0, -r * 0.24, r * 0.80, sym);
    s.text(0.0, r * 0.52, r * 0.44, 9, if flash { GREEN } else { AMBER }, "HASH");
    s.text_w(0.0, r * 0.70, 7.5, 4, &alpha(AMBER, 0.8), sub, r * 1.2);
    s.pop();
    if g.kind() != Kind::Main {
        s.text(cx, cy - r - 9.0, 8.5, 4, if wants_taps { AMBER } else { DIM }, if en { "TAP ANYWHERE ON THE SCREEN" } else { "TOCA EN CUALQUIER PARTE DE LA PANTALLA" });
    }
    // Overclock + thermal meter (mainnet).
    if g.kind() == Kind::Main {
        let cap = g.overclock_cap();
        let cooling = now < g.thermal_until;
        let t = if cooling { ((g.thermal_until - now) as f32 / 5000.0).clamp(0.0, 1.0) } else { (g.overclock / cap.max(1e-9)) as f32 };
        let heat = g.overclock_heat.clamp(0.0, 1.0) as f32;
        s.arc(cx, cy, r + 11.0, 140.0, 260.0, 5.0, "#1A2536");
        if t > 0.0 {
            let col = if cooling || heat > 0.65 { RED } else if heat > 0.05 || t > 0.75 { AMBER } else { GREEN };
            s.arc(cx, cy, r + 11.0, 140.0, 260.0 * t, 5.0, col);
        }
        if heat > 0.02 && !cooling {
            let pulse = if reduced { 1.0 } else { 0.65 + 0.35 * ((now as f32) / 180.0).sin().abs() };
            s.arc(cx, cy, r + 16.5, 140.0, 260.0 * heat, 2.2, &alpha(if heat > 0.65 { RED } else { AMBER }, pulse));
        }
        let label = if cooling {
            format!("{} {:.1} s", if en { "THERMAL COOLDOWN" } else { "ENFRIANDO RACK" }, ((g.thermal_until - now).max(0) as f32) / 1000.0)
        } else if heat > 0.05 {
            format!("TURBO +{:.0} % · {} {:.0} %", ((1.0 + g.overclock) * (1.0 + 0.15 * g.overclock_heat * cap) - 1.0) * 100.0, if en { "TEMP" } else { "CALOR" }, heat * 100.0)
        } else {
            format!("{} +{:.0} % / {:.0} %", if en { "TAP ANYWHERE: OVERCLOCK" } else { "TOCA DONDE QUIERAS: OVERCLOCK" }, g.overclock * 100.0, cap * 100.0)
        };
        let lcol = if cooling || heat > 0.65 { RED } else if heat > 0.05 { AMBER } else if t > 0.0 { GREEN } else { DIM };
        s.text_w(cx, cy - r - 9.0, 8.5, 4, lcol, &label, W - 24.0);
    }
    // Live real hash readout under the button on every era (SHA-1 in 1997 mail, SHA-256d after).
    if g.s.manual_hashes > 0 && now - g.last_hash_at < 6000 {
        let hx = sim::hex(&g.last_hash[..8]);
        let z = g.last_zero_bits;
        let zchars = (z / 4) as usize;
        let hy = cy + r + 17.0;
        let algo = if g.kind() == Kind::Mail { "SHA-1" } else { "SHA-256d" };
        let rec = if g.s.best_zero_bits > 0 { format!(" · MAX {}b", g.s.best_zero_bits) } else { String::new() };
        let tag = if g.last_hash_ok || z >= 10 {
            format!("{algo}  {hx}… ({z}b!){rec}")
        } else {
            format!("{algo}  {hx}… ({z}b){rec}")
        };
        let col = if g.last_hash_ok || zchars >= 2 { GREEN } else if zchars >= 1 { AMBER } else { SOFT };
        s.text_w(cx, hy, 8.5, 4, col, &tag, W - 24.0);
    }
    // Combo.
    if g.combo >= 5 && now - g.last_tap < 700 {
        let pop = ease_out_back(((now - g.last_tap) as f32 / 200.0).min(1.0));
        s.push(cx + r * 0.86, cy - r * 0.92, -12.0, 0.7 + 0.3 * pop);
        s.text(0.0, 0.0, 30.0, 9, GREEN, &format!("×{}", g.combo));
        s.text(0.0, 12.0, 7.5, 4, GREEN, "COMBO");
        s.pop();
    }
    let hit_r = r + 14.0;
    s.hit(cx - hit_r, cy - hit_r, hit_r * 2.0, hit_r * 2.0, "hash");
}

fn local_fx(g: &mut Game, s: &mut Scene, now: i64) {
    if g.p.reduced {
        return;
    }
    for f in g.fx.iter() {
        let t = f.t(now);
        match &f.kind {
            FxKind::Ripple => {
                let e = ease_out(t);
                s.ring(f.x, f.y, 10.0 + e * 60.0, 3.0 * (1.0 - t), &alpha(AMBER, 0.8 * (1.0 - t)));
            }
            FxKind::Digits { text, ok, seed } => {
                let dx = (hash01(*seed) - 0.5) * 100.0;
                let y = f.y - 34.0 - ease_out(t) * 80.0;
                let col = if *ok { GREEN } else { SOFT };
                s.text(f.x + dx * ease_out(t), y, if *ok { 28.0 } else { 19.0 }, 9, &alpha(col, 1.0 - ease_in(t)), text);
            }
            FxKind::PoolTick { text, seed } => {
                // Drifts up from the hash button towards the wallet.
                // It stays in the gap above the button, clear of the figures.
                let top = g.hits.iter().rev().find(|h| h.id == "hash" && h.w < W - 1.0).map(|h| h.y + 14.0).unwrap_or(f.y + 180.0);
                let dx = (hash01(*seed) - 0.5) * 150.0;
                let y = top + 4.0 - ease_out(t) * 26.0;
                s.text_w(f.x + dx, y, 15.0, 9, &alpha(CYAN, (1.0 - ease_in(t)) * 0.95), text, 200.0);
            }
            FxKind::Buy => {
                for i in 0..10u32 {
                    let a = i as f32 / 10.0 * std::f32::consts::TAU;
                    let d = ease_out(t) * 34.0;
                    s.dot(f.x + a.cos() * d, f.y + a.sin() * d, 2.5 * (1.0 - t), &alpha(GREEN, 1.0 - t));
                }
            }
            FxKind::Burst { color, count, seed } => {
                let e = ease_out(t);
                s.ring(f.x, f.y, 8.0 + e * 54.0, 2.2 * (1.0 - t), &alpha(color, 0.75 * (1.0 - t)));
                for i in 0..u32::from(*count) {
                    let a = i as f32 / f32::from(*count) * std::f32::consts::TAU + hash01(*seed + i) * 0.4;
                    let d = (18.0 + hash01(*seed + i * 17) * 44.0) * e;
                    let rad = (2.8 - 1.6 * t).max(0.6);
                    s.dot(f.x + a.cos() * d, f.y + a.sin() * d, rad, &alpha(color, 1.0 - ease_in(t)));
                }
            }
            FxKind::NearMiss { bits, record } => {
                let en = g.en();
                let y = f.y - 52.0 - ease_out(t) * 44.0;
                let fade = 1.0 - ease_in(t);
                let col = if *record { GREEN } else { AMBER };
                let label = if *record {
                    if en { format!("NEW RECORD · {bits} ZERO BITS!") } else { format!("¡NUEVO RÉCORD · {bits} BITS CERO!") }
                } else if en {
                    format!("CLOSE! {bits} ZERO BITS")
                } else {
                    format!("¡CASI! {bits} BITS CERO")
                };
                s.text_w(f.x.clamp(92.0, W - 92.0), y, 12.0, 8, &alpha(col, fade), &label, 180.0);
            }
            _ => {}
        }
    }
}

/// A beige-box PC with a blinking LED: the silent automatic worker.
fn pc_sprite(s: &mut Scene, x: f32, y: f32, now: i64, on: bool) {
    s.rect(x, y, 26.0, 20.0, 2.0, "#3A3F4B");
    s.rect(x + 3.0, y + 3.0, 20.0, 12.0, 1.0, if on { "#0B2A1C" } else { "#10151E" });
    if on {
        let k = (now / 180) % 4;
        for i in 0..3i64 {
            let w = 6.0 + ((i + k) % 3) as f32 * 4.0;
            s.rect(x + 5.0, y + 5.0 + i as f32 * 3.5, w, 1.5, 0.5, GREEN);
        }
    }
    s.rect(x - 2.0, y + 21.0, 30.0, 5.0, 1.5, "#2B303B");
    s.dot(x + 23.0, y + 23.5, 1.4, if on && (now / 300) % 2 == 0 { GREEN } else { "#1A2A22" });
}

// ---------------------------------------------------------------------------
// 1997 Mailroom.
// ---------------------------------------------------------------------------
fn mail_machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    let en = g.en();
    let goal = g.current_goal().map(|i| g.era().goals[i].goal);
    let puzzle = goal == Some(Goal::Replay) && g.has("stamper");
    let title = if puzzle { if en { "INBOX FILTER · INCOMING" } else { "FILTRO DEL BUZÓN · ENTRANTE" } } else { "MAILROOM.EXE · HASHCASH" };
    let right = format!("{} {}", fmt_int(g.s.emails_total, en), if en { "SENT" } else { "ENVIADOS" });
    let (sx, sy, sw, sh) = s.monitor(10.0, top, W - 20.0, bottom - top, title, &right, CYAN, (now / 600) % 2 == 0);
    if puzzle {
        replay_puzzle(g, s, sx, sy, sw, sh);
        return;
    }
    let bits = g.mail_bits();
    let nib = (bits / 4) as usize;
    let x = sx + 6.0;
    let w = sw - 12.0;
    let eh = 190.0f32.min(sh - 12.0);
    let ey = sy + 6.0;
    // Envelope.
    s.rect(x, ey, w, eh, 6.0, "#15110A");
    s.stroke_rect(x + 0.5, ey + 0.5, w - 1.0, eh - 1.0, 6.0, 1.0, "#5A4420");
    let mut stripe = x + 6.0;
    let mut k = 0;
    while stripe < x + w - 12.0 {
        s.poly(&[(stripe, ey + 8.0), (stripe + 4.0, ey + 3.0), (stripe + 12.0, ey + 3.0), (stripe + 8.0, ey + 8.0)], if k % 2 == 0 { "#8A3232" } else { "#32508A" });
        stripe += 14.0;
        k += 1;
    }
    s.text(x + 12.0, ey + 27.0, 10.5, 2, "#C9A86A", &format!("{} {}", if en { "TO:     " } else { "PARA:   " }, g.mail_recipient()));
    s.text(x + 12.0, ey + 43.0, 10.5, 2, "#8F7B55", if en { "SUBJECT: meeting notes" } else { "ASUNTO: notas de la reunión" });
    s.text(x + 12.0, ey + 64.0, 8.5, 2, DIM, if en { "STAMP (X-Hashcash)" } else { "SELLO (X-Hashcash)" });
    let prefix = g.mail_prefix();
    s.text_w(x + 12.0, ey + 80.0, 10.5, 2, TEXT, &prefix, w - 100.0);
    s.text(x + 12.0, ey + 104.0, 8.5, 2, DIM, if en { "COUNTER" } else { "CONTADOR" });
    s.text(x + 70.0, ey + 108.0, 26.0, 10, AMBER, &g.s.mail_counter.to_string());
    // Mailbox with a flag that pops up when mail goes out.
    let mbx = x + w - 62.0;
    let mby = ey + 20.0;
    let sent_recent = g.fx.iter().any(|f| matches!(f.kind, FxKind::Stamp { .. }) && f.t(now) > 0.8);
    s.rect(mbx + 20.0, mby + 34.0, 8.0, 14.0, 1.0, "#26344A");
    s.rect(mbx, mby, 50.0, 36.0, 8.0, "#1A2740");
    s.stroke_rect(mbx + 0.5, mby + 0.5, 49.0, 35.0, 8.0, 1.2, CYAN);
    s.rect(mbx + 9.0, mby + 9.0, 32.0, 4.0, 2.0, "#060A11");
    s.rect(mbx + 50.0, mby + if sent_recent { 2.0 } else { 14.0 }, 3.0, 16.0, 1.0, RED);
    s.rect(mbx + 50.0, mby + if sent_recent { 2.0 } else { 14.0 }, 9.0, 6.0, 1.0, RED);
    s.text(mbx + 25.0, mby + 31.0, 20.0, 9, CYAN, &g.s.emails_total.to_string());
    // Hash line with the decisive digits highlighted.
    s.text(x + 12.0, ey + 127.0, 8.5, 2, DIM, "SHA-1");
    let hex = sim::hex(&g.last_hash[..15]);
    let any = g.s.manual_hashes + g.s.emails_total > 0;
    let fresh = now - g.last_hash_at < 2500 && any;
    let step = 10.4;
    let hy = ey + 150.0;
    if any {
        let boxc = if !fresh { "#1C2433" } else if g.last_hash_ok { GREEN_D } else { "#3A1218" };
        s.rect(x + 9.0, hy - 19.0, step * nib as f32 + 6.0, 25.0, 4.0, boxc);
        s.stroke_rect(x + 9.5, hy - 18.5, step * nib as f32 + 5.0, 24.0, 4.0, 1.0, if !fresh { DIM } else if g.last_hash_ok { GREEN } else { RED });
    }
    for (i, ch) in hex.chars().enumerate() {
        let cxp = x + 12.0 + i as f32 * step;
        if cxp > x + w - 16.0 {
            break;
        }
        let ch = if any { ch } else { '·' };
        let col = if !fresh { DIM } else if i < nib { if ch == '0' { GREEN } else { RED } } else { SOFT };
        s.text(cxp, hy, 25.0, 10, col, &ch.to_string());
    }
    let need = "0".repeat(nib);
    let (status, col, icon) = if !fresh {
        (if en { format!("Tap HASH: you need a hash that starts with {need}") } else { format!("Toca HASH: necesitas un hash que empiece por {need}") }, SOFT, None)
    } else if g.last_hash_ok {
        ((if en { "VALID STAMP — email sent!" } else { "SELLO VÁLIDO — ¡correo enviado!" }).to_string(), GREEN, Some(Icon::Check))
    } else {
        let first: String = hex.chars().take(nib).collect();
        (if en { format!("Starts with {first}, needs {need}. Try again.") } else { format!("Empieza por {first}, hace falta {need}. Otra vez.") }, "#E08A8A", Some(Icon::Cross))
    };
    let tx = if let Some(ic) = icon {
        s.icon(ic, x + 18.0, ey + 167.0, 11.0, col);
        x + 30.0
    } else {
        x + 12.0
    };
    s.text_w(tx, ey + 171.0, 11.5, 1, col, &status, w - 40.0);
    if eh >= 188.0 {
        let odds = 1u64 << bits;
        s.text_w(x + 12.0, ey + 184.0, 9.0, 2, DIM, &if en { format!("1 IN {odds} PER TRY · CHECKING TAKES 1 HASH") } else { format!("1 DE CADA {odds} POR INTENTO · COMPROBAR: 1 HASH") }, w - 24.0);
    }
    // Stamp animation.
    if !g.p.reduced {
        for f in g.fx.iter() {
            if let FxKind::Stamp { stamp: _, manual } = &f.kind {
                let t = f.t(now);
                let land = (t / 0.22).min(1.0);
                let scale = 2.4 - 1.4 * ease_out(land);
                let fly = ((t - 0.55) / 0.45).clamp(0.0, 1.0);
                let (ox, oy) = (x + w * 0.52, ey + eh * 0.42);
                let px = ox + (mbx + 25.0 - ox) * ease_in(fly);
                let py = oy + (mby + 10.0 - oy) * ease_in(fly);
                let fade = 1.0 - fly;
                s.push(px, py, -12.0 + fly * 40.0, scale * (1.0 - 0.7 * fly));
                s.rect(-48.0, -28.0, 96.0, 56.0, 4.0, &alpha("#2A0D0D", 0.92 * fade));
                s.stroke_rect(-46.0, -26.0, 92.0, 52.0, 3.0, 3.0, &alpha(RED, fade));
                s.stroke_rect(-41.0, -21.0, 82.0, 42.0, 2.0, 1.0, &alpha(RED, fade * 0.7));
                s.text_w(0.0, 4.0, 30.0, 9, &alpha("#FF8A8A", fade), if en { "PAID" } else { "FRANQUEADO" }, 76.0);
                s.text(0.0, 17.0, 7.5, 4, &alpha("#FF8A8A", fade), &format!("HASHCASH · {bits} BIT"));
                s.pop();
                if *manual && land >= 1.0 && t < 0.5 {
                    for i in 0..14u32 {
                        let a = i as f32 / 14.0 * std::f32::consts::TAU;
                        let d = 50.0 + (t - 0.22) * 170.0;
                        s.dot(ox + a.cos() * d, oy + a.sin() * d * 0.6, 2.5, &alpha("#FFB0B0", 1.0 - t * 2.0));
                    }
                }
            }
        }
    }
    // Below the envelope: the stamper, a hint and the attempt log.
    let mut yy = ey + eh + 8.0;
    let end = sy + sh - 6.0;
    if g.has("stamper") && yy + 30.0 <= end {
        s.rect(x, yy, w, 30.0, 6.0, "#0B1A14");
        pc_sprite(s, x + 8.0, yy + 3.0, now, true);
        s.text_w(x + 46.0, yy + 19.0, 10.0, 2, GREEN, &format!("{} · {:.0} {}/s · {}", if en { "STAMPER" } else { "SELLADORA" }, g.lab_rate(), if en { "tries" } else { "intentos" }, if en { "silent" } else { "en silencio" }), w - 56.0);
        yy += 36.0;
    }
    let hint = match goal {
        Some(Goal::Mail { bits: 8, .. }) => if en { "Your taps add tries on top of the stamper." } else { "Tus toques suman intentos a los de la selladora." },
        _ => "",
    };
    if !hint.is_empty() && yy + 16.0 <= end {
        s.text_w(sx + sw / 2.0, yy + 11.0, 10.5, 6, AMBER, hint, w);
        yy += 20.0;
    }
    attempt_log(g, s, x, yy + 8.0, w, end, now);
    scanlines(s, sx, sy, sw, sh);
}

fn attempt_log(g: &mut Game, s: &mut Scene, x: f32, y0: f32, w: f32, bottom: f32, now: i64) {
    let en = g.en();
    if y0 + 34.0 > bottom || g.attempts.is_empty() {
        return;
    }
    s.text(x + 4.0, y0, 8.5, 2, DIM, if en { "LATEST TRIES" } else { "ÚLTIMOS INTENTOS" });
    s.text(x + w - 4.0, y0, 8.5, 7, DIM, if en { "MOST MISS — THAT IS THE POINT" } else { "CASI TODOS FALLAN: ESA ES LA IDEA" });
    let mut y = y0 + 17.0;
    let rows: Vec<_> = g.attempts.iter().rev().cloned().collect();
    for (i, (counter, hash, ok, manual)) in rows.into_iter().enumerate() {
        if y > bottom - 2.0 {
            break;
        }
        let a = (1.0 - i as f32 * 0.11).max(0.25);
        let hx = sim::hex(&hash[..9]);
        if i == 0 && now - g.last_hash_at < 300 {
            s.rect(x, y - 12.0, w, 16.0, 3.0, &alpha(AMBER, 0.10));
        }
        if ok {
            s.rect(x, y - 12.0, w, 16.0, 3.0, &alpha(GREEN, 0.08 * a));
        }
        s.text(x + 4.0, y, 10.0, 2, &alpha(if manual { AMBER } else { SOFT }, a), &format!("{:>6}", counter));
        s.text(x + 62.0, y, 10.0, 2, &alpha(if ok { GREEN } else { SOFT }, a), &format!("{}…", hx));
        s.icon(if ok { Icon::Check } else { Icon::Cross }, x + w - 58.0, y - 4.0, 9.0, &alpha(if ok { GREEN } else { RED }, a));
        s.text(x + w - 4.0, y, 8.5, 7, &alpha(DIM, a), if manual { if en { "tap" } else { "toque" } } else { "auto" });
        y += 16.5;
    }
}

fn replay_puzzle(g: &mut Game, s: &mut Scene, sx: f32, sy: f32, sw: f32, sh: f32) {
    let en = g.en();
    let x = sx + 12.0;
    let w = sw - 24.0;
    let bottom = sy + sh - 8.0;
    let compact = sh < 310.0;
    let line_step = if compact { 14.0 } else { 19.0 };
    let mut y = sy + if compact { 15.0 } else { 22.0 };
    s.rect(x, y - 12.0, w, if compact { 48.0 } else { 62.0 }, 6.0, "#0B1320");
    s.text_w(x + 8.0, y + 2.0, 9.5, 2, SOFT, "X-Hashcash: 1:4:970328:bob@cypherpunks.net::9c1:41", w - 16.0);
    y += line_step;
    s.icon(Icon::Check, x + 14.0, y - 3.0, 10.0, GREEN);
    s.text_w(x + 26.0, y, 10.5, 2, GREEN, if en { "hash starts with 0: the work is real" } else { "el hash empieza por 0: el trabajo es real" }, w - 34.0);
    y += line_step;
    s.icon(Icon::Info, x + 14.0, y - 3.0, 11.0, RED);
    s.text_w(x + 26.0, y, 10.5, 2, RED, if en { "this exact stamp arrived 3 minutes ago" } else { "este mismo sello ya llegó hace 3 minutos" }, w - 34.0);
    y += if compact { 24.0 } else { 30.0 };
    y = s.para(x, y, if compact { 11.5 } else { 13.5 }, if compact { 15.0 } else { 18.5 }, if compact { 54 } else { 44 }, 3, TEXT, if en { "A spammer copies one valid stamp onto thousands of emails. What should the mailbox do?" } else { "Un spammer copia un sello válido en miles de correos. ¿Qué debe hacer el buzón?" }) + 2.0;
    let bh = ((bottom - y - 30.0) / 3.0).min(42.0);
    let opts = [
        (if en { "Accept it: the hash is valid" } else { "Aceptarlo: el hash es válido" }, 0),
        (if en { "Reject every stamp" } else { "Rechazar todos los sellos" }, 1),
        (if en { "Reject stamps already used" } else { "Rechazar los sellos ya usados" }, 2),
    ];
    for (label, c) in opts {
        let wrong = g.replay_note == c + 1;
        s.button(x, y, w, bh, label, &format!("replay:{c}"), if wrong { Btn::Danger } else { Btn::Plain });
        y += bh + 7.0;
    }
    let note = match g.replay_note {
        1 => if en { "If reused stamps pass, the spammer pays once and sends forever." } else { "Si pasan los sellos repetidos, el spammer paga una vez y envía siempre." },
        2 => if en { "Fresh valid stamps must still be accepted." } else { "Los sellos nuevos válidos sí deben aceptarse." },
        _ => if en { "Hint: check the work AND whether the stamp is new." } else { "Pista: comprueba el trabajo Y si el sello es nuevo." },
    };
    s.text_w(sx + sw / 2.0, (y + 10.0).min(bottom - 2.0), 10.5, 6, if g.replay_note > 0 { RED } else { SOFT }, note, w);
}

// ---------------------------------------------------------------------------
// 2008 workshop chain.
// ---------------------------------------------------------------------------
fn chain_machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    let en = g.en();
    let valid = g.chain_valid() as usize;
    let n = g.s.chain.len();
    let right = format!("{} {}", valid, if en { "LINKED" } else { "ENLAZADOS" });
    let (sx, sy, sw, sh) = s.monitor(10.0, top, W - 20.0, bottom - top, if en { "SATOSHI'S WORKSHOP · CHAIN" } else { "TALLER DE SATOSHI · CADENA" }, &right, GREEN, (now / 600) % 2 == 0);
    // Chain row: genesis (already made), your blocks, and the one being mined.
    let bw = 60.0;
    let gap = 11.0;
    let total = n + 2;
    let (start, max_start) = g.chain_window();
    let can_tamper = g.can_tamper() && g.current_goal().map(|i| g.era().goals[i].goal) == Some(Goal::Tamper);
    let y = sy + 8.0;
    let row_x = sx + 6.0;
    // The row glides: it is drawn at a fractional position, one block more
    // than fits, and clipped to its window.
    let pos = g.chain_glide(now).max(0.0);
    let first = pos.floor() as usize;
    let mut x = row_x - (pos - first as f32) * (bw + gap);
    s.clip(row_x - 3.0, y - 12.0, 5.0 * bw + 4.0 * gap + 6.0, 94.0);
    for e in first..(first + 6).min(total) {
        let is_genesis = e == 0;
        let i = e.wrapping_sub(1); // block index for e >= 1
        let ok = is_genesis || i < valid;
        let col = if is_genesis { PURPLE } else if ok { GREEN } else if i < n { RED } else { AMBER };
        if e > first {
            let ly = y + 34.0;
            if ok || i == valid {
                s.line(x - gap, ly, x, ly, 2.5, if ok { GREEN } else { AMBER });
            } else {
                s.line(x - gap, ly, x - gap / 2.0 - 2.0, ly - 5.0, 2.5, RED);
                s.line(x - gap / 2.0 + 2.0, ly + 5.0, x, ly, 2.5, RED);
            }
        }
        if is_genesis {
            s.rect(x, y, bw, 68.0, 6.0, "#171230");
            s.stroke_rect(x + 0.5, y + 0.5, bw - 1.0, 67.0, 6.0, 1.3, PURPLE);
            s.text(x + 6.0, y + 18.0, 20.0, 10, PURPLE, "#0");
            s.text_w(x + 6.0, y + 32.0, 7.5, 2, PURPLE, if en { "GENESIS" } else { "GÉNESIS" }, bw - 10.0);
            s.text_w(x + 6.0, y + 45.0, 7.5, 2, SOFT, &format!("hash {}", &GENESIS_PREFIX[8..14]), bw - 10.0);
            s.text_w(x + 6.0, y + 60.0, 7.5, 0, SOFT, if en { "by Satoshi" } else { "de Satoshi" }, bw - 10.0);
        } else if i < n {
            let b = &g.s.chain[i];
            let pop = g.fx.iter().find_map(|f| if let FxKind::ChainLink { index, .. } = f.kind { if index == i { Some(f.t(now)) } else { None } } else { None });
            let k = pop.map(|t| 0.7 + 0.3 * ease_out_back((t * 2.5).min(1.0))).unwrap_or(1.0);
            s.push(x + bw / 2.0, y + 34.0, 0.0, if g.p.reduced { 1.0 } else { k });
            s.rect(-bw / 2.0, -34.0, bw, 68.0, 6.0, if ok { "#0E2219" } else { "#260E12" });
            s.stroke_rect(-bw / 2.0 + 0.5, -33.5, bw - 1.0, 67.0, 6.0, 1.3, col);
            s.text(-bw / 2.0 + 6.0, -16.0, 20.0, 10, col, &format!("#{}", i + 1));
            // What this block carries inside: the hash of the block it was
            // built on. If that block has changed since, the two no longer
            // match, and that is exactly why the link is broken.
            let prev = g.chain_stored_prev(i);
            let matches = prev == g.chain_prev(i);
            s.text_w(-bw / 2.0 + 6.0, -2.0, 7.5, 2, if matches { DIM } else { RED }, &format!("ant {}{}", &prev[prev.len().saturating_sub(8)..prev.len().saturating_sub(3)], if matches { "" } else { " ≠" }), bw - 10.0);
            let hl = b.hash.len().min(16);
            s.text_w(-bw / 2.0 + 6.0, 11.0, 7.5, 2, if ok { SOFT } else { RED }, &format!("hash {}", &b.hash[hl.saturating_sub(8)..hl.saturating_sub(3)]), bw - 10.0);
            // What it holds: the reward, or the payment if it carries one.
            match block_payment(&b.data) {
                Some((to, amount)) => {
                    let me = to == "you";
                    let who = if me { if en { "you" } else { "tú" } } else if en { "shop" } else { "tienda" };
                    s.text_w(-bw / 2.0 + 6.0, 26.0, 7.5, 0, if me { RED } else { CYAN }, &format!("{amount} → {who}"), bw - 10.0);
                }
                None => s.text_w(-bw / 2.0 + 6.0, 26.0, 7.5, 0, SOFT, &tx_label(&b.data), bw - 10.0),
            }
            if b.at > 0 && ok {
                let ago = fmt_duration((now - b.at).max(0) as f64 / 1000.0, en);
                s.text_w(0.0, 44.0, 7.5, 4, DIM, &if en { format!("{ago} ago") } else { format!("hace {ago}") }, bw);
            }
            if i == 1 && can_tamper {
                // The block to tamper with: touch it.
                let pulse = 0.4 + 0.6 * ((now as f32) / 220.0).sin().abs();
                s.stroke_rect(-bw / 2.0 - 2.0, -36.0, bw + 4.0, 72.0, 8.0, 2.0, &alpha(RED, pulse));
                s.rect(-bw / 2.0 + 4.0, -41.0, bw - 8.0, 11.0, 3.0, RED);
                s.text(0.0, -32.5, 7.0, 4, INK, if en { "TOUCH" } else { "TÓCALO" });
            }
            if i == valid && !can_tamper {
                // The broken block being mined again right now.
                let pulse = 0.4 + 0.6 * ((now as f32) / 200.0).sin().abs();
                s.stroke_rect(-bw / 2.0 - 2.0, -36.0, bw + 4.0, 72.0, 8.0, 2.0, &alpha(AMBER, pulse));
                s.rect(-bw / 2.0 + 4.0, -41.0, bw - 8.0, 11.0, 3.0, AMBER);
                s.text(0.0, -32.5, 7.0, 4, INK, if en { "MINING" } else { "MINANDO" });
            }
            s.pop();
            if !(i == 1 && can_tamper) && x >= row_x - 2.0 && x + bw <= row_x + 5.0 * bw + 4.0 * gap + 2.0 {
                s.hit_named(x, y - 8.0, bw, 80.0, &format!("toy:{i}"), &format!("{} #{}", if en { "Block" } else { "Bloque" }, i + 1));
            }
            if i == 1 && can_tamper {
                s.hit_named(x, y - 8.0, bw, 80.0, "tamper", if en { "Reverse the payment in block 2" } else { "Revertir el pago del bloque 2" });
            }
        } else {
            let pulse = 0.4 + 0.4 * ((now as f32) / 200.0).sin().abs();
            s.stroke_rect(x + 0.5, y + 0.5, bw - 1.0, 67.0, 6.0, 1.5, &alpha(AMBER, pulse));
            s.text(x + bw / 2.0, y + 44.0, 34.0, 9, &alpha(AMBER, pulse + 0.2), "?");
        }
        x += bw + gap;
    }
    s.pop();
    // Look back and forth along the chain.
    if max_start > 0 {
        let row_w = 5.0 * bw + 4.0 * gap;
        for (dir, can, ax, id) in [(-1.0f32, start > 0, row_x - 2.0, "chain:left"), (1.0, start < max_start, row_x + row_w - 20.0, "chain:right")] {
            if !can {
                continue;
            }
            s.rect(ax, y + 20.0, 22.0, 28.0, 6.0, "#E6101826");
            s.stroke_rect(ax + 0.5, y + 20.5, 21.0, 27.0, 6.0, 1.0, "#3C5170");
            let cx = ax + 11.0;
            let cy = y + 34.0;
            s.poly(&[(cx - 4.0 * dir, cy - 6.0), (cx + 4.0 * dir, cy), (cx - 4.0 * dir, cy + 6.0)], TEXT);
            s.hit_named(ax - 6.0, y + 6.0, 34.0, 56.0, id, if dir < 0.0 { if en { "Earlier blocks" } else { "Bloques anteriores" } } else if en { "Later blocks" } else { "Bloques siguientes" });
        }
    }
    // Candidate block: a simplified header, hashed twice like Bitcoin's.
    let (prefix, idx) = g.chain_candidate();
    let data = g.s.chain.get(idx).map(|b| b.data.clone()).unwrap_or_else(|| chain_tx(idx).to_string());
    let px = sx + 6.0;
    let pw = sw - 12.0;
    // What to do right now, in one line.
    let broken = n.saturating_sub(valid);
    let (coach, coach_col) = if g.s.tamper_done {
        (g.t("Reparada. Revertir un pago costó rehacer todo lo que venía detrás.", "Repaired. Reversing one payment cost redoing everything after it."), GREEN)
    } else if g.s.tampered {
        (if en { format!("The payment changed, and block 2's hash with it. The next ones carry the old hash (≠): re-mine {broken}.") } else { format!("El pago cambió, y con él el hash del bloque 2. Los siguientes guardan el hash viejo (≠): vuelve a minar {broken}.") }, RED)
    } else if can_tamper {
        (g.t("Ahora haz trampa: en el bloque #2 pagaste 30 BTC a una tienda. Tócalo para quedártelos.", "Now cheat: in block #2 you paid a shop 30 BTC. Touch it to keep them."), RED)
    } else if n == 0 {
        (g.t("Toca HASH: cada toque prueba un nonce. Vale el hash que empieza por 00.", "Tap HASH: each tap tries a nonce. A hash starting with 00 wins."), AMBER)
    } else if valid < 6 {
        (if en { format!("Each block keeps the hash of the one before (“ant”): that is the link. {} to go.", 6 - valid) } else { format!("Cada bloque guarda el hash del anterior («ant»): ese es el eslabón. Faltan {}.", 6 - valid) }, AMBER)
    } else {
        (g.t("Cada bloque guarda el hash del anterior («ant»): ese es el eslabón.", "Each block keeps the hash of the one before (“ant”): that is the link."), SOFT)
    };
    s.rect(px, y + 86.0, pw, 30.0, 6.0, "#0B121E");
    s.rect(px, y + 86.0, 3.0, 30.0, 1.5, coach_col);
    s.para(px + 10.0, y + 98.0, 9.5, 12.0, 60, 2, coach_col, &coach);
    let compact = sh < 305.0;
    let py = y + if compact { 116.0 } else { 122.0 };
    let ph = if compact { 140.0 } else { 152.0 };
    s.rect(px, py, pw, ph, 6.0, "#15110A");
    s.stroke_rect(px + 0.5, py + 0.5, pw - 1.0, ph - 1.0, 6.0, 1.0, "#5A4420");
    let parts: Vec<&str> = prefix.split('|').collect();
    let mut yy = py + if compact { 16.0 } else { 19.0 };
    s.text(px + 10.0, yy, 9.5, 2, AMBER, &format!("{} #{}", if en { "MINING BLOCK" } else { "MINANDO EL BLOQUE" }, idx + 1));
    s.text(px + pw - 10.0, yy, 8.5, 7, DIM, if en { "HEADER + TRANSACTIONS" } else { "CABECERA + TRANSACCIONES" });
    yy += if compact { 14.0 } else { 17.0 };
    let field = |s: &mut Scene, yy: &mut f32, label: &str, value: &str, col: &str| {
        s.text(px + 10.0, *yy, 9.5, 2, DIM, label);
        s.text_w(px + 104.0, *yy, 10.0, 2, col, value, pw - 114.0);
        *yy += if compact { 12.5 } else { 14.5 };
    };
    let prev_of = if idx == 0 { (if en { "  ← genesis" } else { "  ← génesis" }).to_string() } else if en { format!("  ← hash of #{idx}") } else { format!("  ← hash del #{idx}") };
    let payment = block_payment(&data);
    field(s, &mut yy, if en { "prev. hash" } else { "hash anterior" }, &format!("{}{prev_of}", parts.first().copied().unwrap_or("")), if idx == 0 { PURPLE } else { SOFT });
    field(s, &mut yy, if en { "reward" } else { "recompensa" }, &format!("coinbase → {} · {}", if en { "you" } else { "tú" }, tx_label(&data)), SOFT);
    match payment {
        Some((to, amount)) if to == "you" => field(s, &mut yy, if en { "payment" } else { "pago" }, &(if en { format!("you → you · {amount} BTC (the shop's is gone)") } else { format!("tú → tú · {amount} BTC (el de la tienda ya no está)") }), RED),
        Some((_, amount)) => field(s, &mut yy, if en { "payment" } else { "pago" }, &(if en { format!("you → shop · {amount} BTC") } else { format!("tú → tienda · {amount} BTC") }), CYAN),
        None => field(s, &mut yy, if en { "payment" } else { "pago" }, if en { "none in this block" } else { "ninguno en este bloque" }, DIM),
    }
    field(s, &mut yy, if en { "tx root" } else { "raíz de tx" }, parts.get(1).copied().unwrap_or(""), SOFT);
    field(s, &mut yy, if en { "time" } else { "hora" }, parts.get(2).copied().unwrap_or(""), SOFT);
    s.text(px + 10.0, yy + 4.0, 9.5, 2, DIM, "nonce");
    s.text(px + 104.0, yy + 7.0, 22.0, 10, AMBER, &g.s.chain_nonce.to_string());
    yy += 27.0;
    let hex = sim::hex(&g.last_hash[..14]);
    let okh = g.last_hash_ok && now - g.last_hash_at < 1500;
    s.text(px + 10.0, yy, 22.0, 10, if okh { GREEN } else { TEXT }, &hex);
    yy += 14.0;
    s.text_w(px + 10.0, yy, 8.5, 2, DIM, if en { "DOUBLE SHA-256 OF THE HEADER · VALID IF IT STARTS WITH 00 (1 IN 256)" } else { "DOBLE SHA-256 DE LA CABECERA · VÁLIDO SI EMPIEZA POR 00 (1 DE 256)" }, pw - 20.0);
    // Tamper control and miner status.
    let goal = g.current_goal().map(|i| g.era().goals[i].goal);
    let mut by = py + ph + 8.0;
    let end = sy + sh - 6.0;
    if goal == Some(Goal::Tamper) && by + 38.0 <= end {
        if !g.s.tampered {
            s.button(px, by, pw, 38.0, if en { "Reverse the payment in block 2: the 30 BTC come back to you" } else { "Revertir el pago del bloque 2: los 30 BTC vuelven a ti" }, "tamper", Btn::Danger);
        } else {
            s.rect(px, by, pw, 38.0, 6.0, "#260E12");
            s.text_w(sx + sw / 2.0, by + 23.0, 11.5, 3, RED, &if en {
                if broken == 1 { "1 block no longer links. Re-mine it to repair the chain.".to_string() } else { format!("{broken} blocks no longer link. Re-mine them to repair the chain.") }
            } else if broken == 1 {
                "1 bloque ya no enlaza. Vuelve a minarlo para reparar.".to_string()
            } else {
                format!("{broken} bloques ya no enlazan. Vuelve a minarlos para reparar.")
            }, pw - 16.0);
        }
        by += 46.0;
    }
    if g.lab_rate() > 0.0 && by + 30.0 <= end {
        let resting = !g.s.tampered && valid as u32 >= CHAIN_MAX;
        s.rect(px, by, pw, 30.0, 6.0, "#0B1A14");
        pc_sprite(s, px + 8.0, by + 3.0, now, !resting);
        let label = if resting {
            (if en { "MINER RESTING · chain complete" } else { "MINERO EN PAUSA · cadena completa" }).to_string()
        } else {
            format!("{} · {:.0} H/s · {}", if en { "WORKSHOP MINER" } else { "MINERO DEL TALLER" }, g.lab_rate(), if en { "silent" } else { "en silencio" })
        };
        s.text_w(px + 46.0, by + 19.0, 10.0, 2, GREEN, &label, pw - 56.0);
        by += 36.0;
    }
    attempt_log(g, s, px, by + 8.0, pw, end, now);
    scanlines(s, sx, sy, sw, sh);
}

// ---------------------------------------------------------------------------
// Lab and mainnet: the block race.
// ---------------------------------------------------------------------------
fn race_machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    let en = g.en();
    let main = g.kind() == Kind::Main;
    let height = g.core.height();
    let accent = if main { AMBER } else { CYAN };
    let title = if main { "MAINNET · 10 min · 2016" } else if en { "TEST LAB · 10 s · 20 blocks" } else { "LABORATORIO · 10 s · 20 bloques" };
    let right = format!("#{}", fmt_int(height, en));
    let (sx, sy, sw, sh) = s.monitor(10.0, top, W - 20.0, bottom - top, title, &right, accent, (now / 600) % 2 == 0);
    let x = sx + 6.0;
    let w = sw - 12.0;
    let end = sy + sh - 6.0;
    let share = if g.p.reduced { g.share() as f32 } else { g.share_shown };

    // --- Chain strip -----------------------------------------------------
    let bs = 34.0;
    let gap = 7.0;
    let y = sy + 7.0;
    let mut recent: Vec<BlockRec> = g.s.recent.iter().rev().cloned().collect();
    // The night of the overflow there is one strip, as in the workshop of
    // chapter 2: the corrupt blocks are red (who 7 the attack's own, who 8
    // those built on it), and every block mined on the corrected chain
    // takes the place of the red one at its height. No red left: solved.
    let mut frontier = 0;
    g.race_extra = 0;
    let split_first = g.split().map(|sp| sp.first).unwrap_or(0);
    let split_2010 = g.era().id == "overflow";
    if g.split_live() && !g.s.race_won_told {
        if let Some((good, bad, _)) = g.chain_race() {
            let reds = bad.saturating_sub(good);
            let mut red: Vec<BlockRec> = (good..bad).rev().map(|k| BlockRec { height: split_first + k, who: if k == 0 { 7 } else { 8 }, reward: 0, fee: 0, interval: 0.0, at: 0.0, node: 0 }).collect();
            red.append(&mut recent);
            recent = red;
            g.race_extra = reds as usize;
            if g.s.race_started {
                frontier = split_first + good;
                // Keep the block being replaced in view, until the player
                // slides the strip somewhere else.
                if g.race_follow != good {
                    g.race_follow = good;
                    g.race_view = (reds as usize).saturating_sub(4);
                }
            }
        }
    }
    let accent = if g.race_extra > 0 && g.race_unaware_count() > 0 { RED } else { accent };
    // Slid back by the player, gliding: 0 shows the newest blocks.
    let back = g.race_glide(now) * (bs + gap);
    let sim_now = g.core.time();
    let newest = g.fx.iter().filter(|f| matches!(f.kind, FxKind::NetBlock { .. } | FxKind::BlockWin { .. } | FxKind::Stale { .. })).map(|f| (now - f.at) as f32).fold(f32::MAX, f32::min);
    let slide = if g.p.reduced || newest > 450.0 { 0.0 } else { (1.0 - ease_out(newest / 450.0)) * (bs + gap) };
    let slot_x = x + w - bs;
    let pulse = 0.35 + 0.35 * ((now as f32) / 250.0).sin().abs();
    // Clipped short of the "?" slot: blocks slid past it disappear behind it.
    s.clip(x, y - 2.0, w - bs - gap / 2.0, bs + 28.0);
    for (i, b) in recent.iter().enumerate() {
        let bx = slot_x - (i as f32 + 1.0) * (bs + gap) + slide + back;
        if bx < x - bs {
            break;
        }
        if bx > x + w {
            continue;
        }
        let (fill, edge) = match b.who {
            // Yours and in the chain: green. On its way to the other nodes:
            // green too, still hollow. Contested by another block at the
            // same height: amber. Lost the race: red.
            1 | 5 => ("#0E2A1C", GREEN),
            6 => ("#3A2A0C", AMBER),
            2 | 7 | 8 => ("#2A0E14", RED),
            3 => ("#171230", PURPLE),
            4 => ("#0C2530", CYAN),
            _ => ("#162238", "#3C5170"),
        };
        if i > 0 || slide < 1.0 {
            s.line(bx + bs, y + bs / 2.0, bx + bs + gap, y + bs / 2.0, 2.0, "#2B3D58");
        }
        let block_pop = if i == 0 && !g.p.reduced && newest < 450.0 {
            if b.who == 1 {
                (0.75 + 0.25 * ease_out_back((newest / 320.0).min(1.0)), 0.0f32)
            } else if b.who == 2 {
                (1.0, (1.0 - ease_out(newest / 450.0)) * -5.0 + 3.0)
            } else {
                (1.0, 0.0)
            }
        } else {
            (1.0, 0.0)
        };
        if block_pop.0 != 1.0 || block_pop.1 != 0.0 {
            s.push(bx + bs / 2.0, y + bs / 2.0 + block_pop.1, if b.who == 2 { 4.0 } else { 0.0 }, block_pop.0);
            s.push(-(bx + bs / 2.0), -(y + bs / 2.0), 0.0, 1.0);
        }
        s.rect(bx, y, bs, bs, 5.0, fill);
        s.stroke_rect(bx + 0.5, y + 0.5, bs - 1.0, bs - 1.0, 5.0, 1.2, edge);
        match b.who {
            1 => s.coin(bx + bs / 2.0, y + bs / 2.0, 11.5),
            5 => s.ring(bx + bs / 2.0, y + bs / 2.0, 9.0, 2.0, &alpha(GREEN, 0.6)),
            6 => {
                let beat = 0.5 + 0.5 * ((now as f32) / 260.0).sin().abs();
                s.ring(bx + bs / 2.0, y + bs / 2.0, 9.0, 2.0, &alpha(AMBER, beat));
                s.text(bx + bs / 2.0, y + bs / 2.0 + 5.0, 14.0, 9, &alpha(AMBER, beat), "?");
            }
            2 => s.icon(Icon::Cross, bx + bs / 2.0, y + bs / 2.0, 14.0, RED),
            7 => {
                // The block that carries the attack.
                let beat = 0.55 + 0.45 * ((now as f32) / 300.0).sin().abs();
                s.text(bx + bs / 2.0, y + bs / 2.0 + 9.0, 26.0, 9, &alpha(RED, beat), "!");
            }
            8 => {
                for k in 0..3 {
                    s.rect(bx + 7.0, y + 9.0 + k as f32 * 7.0, bs - 14.0 - k as f32 * 4.0, 2.5, 1.0, "#6A2A36");
                }
            }
            _ => {}
        }
        if b.who >= 7 && b.height == frontier {
            // The corrupt block the corrected chain is about to replace.
            let beat = 0.5 + 0.5 * ((now as f32) / 260.0).sin().abs();
            s.stroke_rect(bx - 1.5, y - 1.5, bs + 3.0, bs + 3.0, 6.0, 2.0, &alpha(AMBER, beat));
        }
        match b.who {
            3 => s.text(bx + bs / 2.0, y + bs / 2.0 + 8.0, 24.0, 9, PURPLE, "G"),
            4 => s.icon(Icon::Net, bx + bs / 2.0, y + bs / 2.0, 16.0, CYAN),
            _ => {
                for k in 0..3 {
                    s.rect(bx + 7.0, y + 9.0 + k as f32 * 7.0, bs - 14.0 - k as f32 * 4.0, 2.5, 1.0, "#2B3D58");
                }
            }
        }
        let lab = if b.who == 3 { (if en { "GENESIS" } else { "GÉNESIS" }).to_string() } else { format!("{}", b.height) };
        s.text_w(bx + bs / 2.0, y + bs + 11.0, 7.5, 4, if b.who == 1 || b.who == 5 { GREEN } else if b.who == 6 { AMBER } else if matches!(b.who, 2 | 7 | 8) { RED } else if b.who == 3 { PURPLE } else { DIM }, &lab, bs + 4.0);
        // Touch a block to read about it (only those fully in view).
        if b.who < 7 && bx >= x - 2.0 && bx + bs <= slot_x - gap / 2.0 {
            s.hit_named(bx, y - 2.0, bs, bs + 26.0, &format!("blk:{}", b.height), &format!("{} {lab}", if en { "Block" } else { "Bloque" }));
        }
        // How long ago, on the simulated clock.
        if b.who >= 7 && b.height == frontier {
            s.text_w(bx + bs / 2.0, y + bs + 21.0, 6.5, 4, AMBER, if en { "NEXT" } else { "SIGUIENTE" }, bs + 8.0);
        } else if b.who == 7 {
            s.text_w(bx + bs / 2.0, y + bs + 21.0, 6.5, 4, RED, if !split_2010 { if en { "TOO BIG" } else { "GRANDE" } } else if en { "ATTACK" } else { "ATAQUE" }, bs + 5.0);
        } else if b.who == 8 {
            s.text_w(bx + bs / 2.0, y + bs + 21.0, 6.5, 4, "#8A3A48", if !split_2010 { "0.8" } else if en { "corrupt" } else { "corrupto" }, bs + 5.0);
        }
        if b.who != 3 && b.at > 0.0 {
            let ago = short_ago((sim_now - b.at).max(0.0), en);
            s.text_w(bx + bs / 2.0, y + bs + 21.0, 6.5, 4, DIM, &ago, bs + 5.0);
        }
        if block_pop.0 != 1.0 || block_pop.1 != 0.0 {
            s.pop();
            s.pop();
        }
    }
    s.pop();
    s.rect(slot_x, y, bs, bs, 5.0, "#0B121E");
    s.stroke_rect(slot_x + 0.5, y + 0.5, bs - 1.0, bs - 1.0, 5.0, 1.5, &alpha(accent, pulse));
    s.text(slot_x + bs / 2.0, y + bs / 2.0 + 9.0, 26.0, 9, &alpha(accent, pulse + 0.3), "?");

    // --- Vertical budget ---------------------------------------------------
    let signal_on = g.era().signal.1 > 0.0;
    let power_on = g.power_on();
    let race = g.chain_race();
    let meters = signal_on as u8 as f32 + power_on as u8 as f32;
    let overflow_race = g.split_live();
    // With both strips on screen the panel only needs the hash split.
    let race_h = if overflow_race { 52.0 } else if race.is_some() { 62.0 } else { 0.0 };
    let fixed = 64.0 + 96.0 + 50.0 + meters * 25.0 + race_h;
    let mut field_h = (end - sy - 7.0 - fixed - 34.0).min(138.0);
    if field_h < 54.0 {
        field_h = 0.0;
    }
    let mut yy = y + 64.0;

    // --- Hash field: a block is one hash below the target -------------------
    if field_h > 0.0 {
        hash_field(g, s, x, yy, w, field_h, now, (slot_x + bs / 2.0, y + bs / 2.0), share);
        yy += field_h + 8.0;
    }

    // --- Share gauge and facts ----------------------------------------------
    let gx = x + 40.0;
    let gy = yy + 35.0;
    s.ring(gx, gy, 31.0, 8.0, "#18243A");
    s.arc(gx, gy, 31.0, -90.0, 360.0 * share.clamp(0.0, 1.0), 8.0, AMBER);
    let pct = crate::ui_ops::pct_label(share as f64, true);
    s.text_w(gx, gy + 8.0, 25.0, 9, TEXT, &pct, 50.0);
    s.text_w(gx, gy + 47.0, 7.5, 4, SOFT, if en { "YOUR CHANCE" } else { "TU PROBABILIDAD" }, 78.0);
    s.text_w(gx, gy + 57.0, 7.5, 4, SOFT, if en { "PER BLOCK" } else { "POR BLOQUE" }, 78.0);
    let tx = x + 92.0;
    let rx = x + w - 4.0;
    let mut ty = yy + 13.0;
    let target = if main { MAIN_TARGET_S } else { LAB_TARGET_S };
    let window = if main { MAIN_WINDOW } else { LAB_WINDOW } as u64;
    let avg = g.core.get(11);
    let speed = g.speed() as f64;
    let row = |s: &mut Scene, ty: &mut f32, label: &str, value: &str, col: &str| {
        s.text_w(tx, *ty, 10.5, 0, SOFT, label, 106.0);
        s.text_w(rx, *ty, 11.0, 7, col, value, rx - tx - 114.0);
        *ty += 17.5;
    };
    let avg_txt = if avg > 0.0 { fmt_duration(avg, en) } else { "—".into() };
    let avg_col = if avg > 0.0 && avg < target * 0.7 { RED } else if avg > target * 1.4 { CYAN } else { TEXT };
    row(s, &mut ty, if en { "Avg interval" } else { "Intervalo medio" }, &format!("{avg_txt} / {}", fmt_duration(target, en)), avg_col);
    let ws = g.core.get(12) as u64;
    let left = (ws / window + 1) * window - height.max(ws);
    let retarget_on = main || g.s.lab_retarget;
    if main {
        let real = if avg > 0.0 { fmt_duration(avg / speed, en) } else { "—".into() };
        row(s, &mut ty, if en { "In real time" } else { "En tiempo real" }, &format!("≈ {real} · ×{}", g.speed()), GREEN);
    }
    let eta_s = g.retarget_eta_sim();
    let stretched = retarget_on && eta_s > left as f64 * target * 1.12;
    let retarget_col = if !retarget_on { RED } else if stretched { AMBER } else { CYAN };
    row(s, &mut ty, if en { "Retarget in" } else { "Reajuste en" }, &if retarget_on { format!("{} {} · ≈ {}", fmt_int(left, en), if en { "blk" } else { "blq" }, fmt_duration(eta_s, en)) } else { (if en { "OFF: fixed difficulty" } else { "NO: dificultad fija" }).to_string() }, retarget_col);
    if retarget_on {
        let rp = 1.0 - (left as f32 / window as f32).clamp(0.0, 1.0);
        s.bar(tx, ty - 14.0, rx - tx, 2.5, rp, retarget_col);
    }
    if main {
        let next_h = (height / 210_000 + 1) * 210_000;
        let h_left = next_h - height;
        row(s, &mut ty, if en { "Halving in" } else { "Halving en" }, &format!("{} {}", fmt_int(h_left, en), if en { "blocks" } else { "bloques" }), PURPLE);
        let hp = 1.0 - (h_left as f32 / 210_000.0).clamp(0.0, 1.0);
        s.bar(tx, ty - 14.0, rx - tx, 2.5, hp, PURPLE);
        let sub = g.core.subsidy_sat(height + 1);
        let fee = (g.fee_btc_now() * g.fee_mult() * 1e8) as u64;
        match g.pool() {
            Some(p) => {
                let v = g.pool_per_block(p);
                let every = g.pool_blocks_per_pay(p);
                let label = if p.lumpy() { if en { "Per pool block" } else { "Por bloque del pool" } } else if en { "Pool pays / block" } else { "El pool paga / bloque" };
                row(s, &mut ty, label, &format!("~{}", fmt_btc((v * every) as u64, en)), CYAN);
            }
            None => row(s, &mut ty, if en { "If it is yours" } else { "Si es tuyo" }, &format!("{} + ~{}", crate::ui::short_btc(sub, en), fmt_btc(fee, en)), AMBER),
        }
    } else {
        row(s, &mut ty, if en { "Lab blocks" } else { "Bloques de lab." }, &format!("{} · {} {}", g.s.era_own + g.s.era_net, g.s.era_own, if en { "yours" } else { "tuyos" }), TEXT);
        row(s, &mut ty, if en { "Value" } else { "Valor" }, if en { "none: it is a lab" } else { "ninguno: es un laboratorio" }, DIM);
    }
    yy += 96.0;

    // --- Three readouts -------------------------------------------------------
    // On the night of the overflow the race comes first: if both do not fit,
    // the readouts give way (the race shows the hash rates anyway).
    if yy + 44.0 <= end && !(overflow_race && yy + 50.0 + race_h > end) {
        let tw = (w - 12.0) / 3.0;
        let others = g.others_rate();
        let diff = g.core.difficulty();
        let tiles = [
            (if en { "YOU" } else { "TÚ" }, fmt_rate(if g.rate_shown > 0.0 { g.rate_shown } else { g.my_rate() }), AMBER),
            (if en { "OTHER MINERS" } else { "OTROS MINEROS" }, fmt_rate(others), SOFT),
            (if en { "DIFFICULTY" } else { "DIFICULTAD" }, if diff < 1.0 { format!("1:{}", fmt_big(diff * sim::TWO_32)) } else { fmt_big(diff) }, CYAN),
        ];
        for (i, (l, v, c)) in tiles.iter().enumerate() {
            s.lcd(x + i as f32 * (tw + 6.0), yy, tw, 44.0, l, v, c);
        }
        yy += 50.0;
    }
    // --- Era meters -------------------------------------------------------------
    if overflow_race {
        if let Some((good, bad, span)) = race {
            overflow_panel(g, s, x, yy, w, (good, bad, span), false, now);
            yy += race_h;
        }
    } else if let Some((good, bad, span)) = race {
        if yy + 58.0 <= end {
            let overflow = false;
            let patched = !g.unpatched();
            let won = good >= span;
            let (bad_l, good_l) = if overflow {
                (if en { "YOUR ATTACK'S CHAIN" } else { "CADENA DE TU ATAQUE" }, if en { "CORRECTED CHAIN" } else { "CADENA CORREGIDA" })
            } else {
                (if en { "0.8 CHAIN (OLD NODES REJECT IT)" } else { "CADENA DE LA 0.8 (LA 0.7 LA RECHAZA)" }, if en { "0.7 CHAIN (EVERYONE ACCEPTS IT)" } else { "CADENA DE LA 0.7 (TODOS LA ACEPTAN)" })
            };
            s.rect(x, yy, w, 56.0, 5.0, "#0B0F18");
            let (bad_hs, good_hs) = if overflow { g.race_rates() } else { (0.0, 0.0) };
            let bad_tail = if !overflow {
                String::new()
            } else if bad_hs < 1.0 {
                (if en { " · NOBODY MINES IT ANY MORE" } else { " · YA NO LA MINA NADIE" }).to_string()
            } else {
                format!(" · {} {}", fmt_rate(bad_hs), if en { "OF MINERS WITHOUT THE PATCH" } else { "DE MINEROS SIN PARCHE" })
            };
            s.text_w(x + 6.0, yy + 12.0, 8.5, 2, RED, &format!("{bad_l} · {bad} {}{bad_tail}", if en { "blocks" } else { "bloques" }), w - 12.0);
            if overflow {
                // The attack's chain, block by block: the newest that fit.
                let (cs, cg) = (9.0, 3.0);
                let fit = ((w - 12.0 + cg) / (cs + cg)).floor() as u64;
                let shown = bad.min(fit);
                let first = bad - shown;
                for k in 0..shown {
                    let cx = x + 6.0 + k as f32 * (cs + cg);
                    let attack = first + k == 0;
                    s.rect(cx, yy + 15.0, cs, cs, 2.0, if won { "#5A2630" } else if attack { "#FF98A4" } else { RED });
                    if k > 0 {
                        s.line(cx - cg, yy + 15.0 + cs / 2.0, cx, yy + 15.0 + cs / 2.0, 1.0, "#5A2630");
                    }
                }
            } else {
                s.seg_bar(x + 6.0, yy + 16.0, w - 12.0, 6.0, bad as f32 / span as f32, span as usize, if won { "#5A2630" } else { RED });
            }
            let tail = if won { if en { " · LONGEST: RESOLVED" } else { " · LA MÁS LARGA: RESUELTO" } } else if !patched && overflow { if en { " · DOES NOT EXIST YET: INSTALL THE PATCH" } else { " · AÚN NO EXISTE: INSTALA EL PARCHE" } } else if !patched { if en { " · YOU ARE NOT ON IT YET" } else { " · AÚN NO ESTÁS EN ELLA" } } else { "" };
            let ahead = "";
            let good_rate = if overflow && patched { format!(" · {}", fmt_rate(good_hs)) } else { String::new() };
            s.text_w(x + 6.0, yy + 37.0, 8.5, 2, GREEN, &format!("{good_l} · {}/{span}{good_rate}{ahead}{tail}", good.min(span)), w - 12.0);
            s.seg_bar(x + 6.0, yy + 41.0, w - 12.0, 6.0, good as f32 / span as f32, span as usize, GREEN);
            yy += 62.0;
        }
    }
    if signal_on && yy + 22.0 <= end {
        let sig = g.core.get(15) / ((height.saturating_sub(ws)).max(1) as f64);
        s.text(x + 2.0, yy + 9.0, 8.5, 2, PURPLE, &format!("{} {:.0} % / 90 %", if en { "TAPROOT SIGNAL THIS WINDOW" } else { "SEÑAL TAPROOT EN ESTA VENTANA" }, sig * 100.0));
        s.seg_bar(x + 2.0, yy + 14.0, w - 4.0, 6.0, sig as f32, 36, PURPLE);
        s.line(x + 2.0 + (w - 4.0) * 0.9, yy + 11.0, x + 2.0 + (w - 4.0) * 0.9, yy + 23.0, 1.5, TEXT);
        yy += 25.0;
    }
    if power_on && yy + 22.0 <= end {
        let used = g.watts_used();
        let cap = g.power_cap();
        let over = used > cap;
        s.icon(Icon::Bolt, x + 7.0, yy + 6.0, 11.0, if over { RED } else { GREEN });
        s.text(x + 16.0, yy + 9.0, 8.5, 2, if over { RED } else { GREEN }, &format!("{} {} / {}", if en { "POWER" } else { "ELECTRICIDAD" }, fmt_watts(used), fmt_watts(cap)));
        s.seg_bar(x + 2.0, yy + 14.0, w - 4.0, 6.0, (used / cap) as f32, 36, if over { RED } else { GREEN });
        yy += 25.0;
    }
    // --- Merged mining, luck and the latest events ------------------------------------
    if main && yy + 12.0 <= end {
        // Rewards still waiting for their 100 blocks: how much, a bar for
        // the next one, and a touch for the whole story.
        if let Some((waiting, left, secs)) = g.maturity_wait() {
            let done = 1.0 - (left as f32 / crate::game::COINBASE_MATURITY as f32).clamp(0.0, 1.0);
            s.rect(x, yy, w, 30.0, 5.0, "#1F1A0C");
            s.stroke_rect(x + 0.5, yy + 0.5, w - 1.0, 29.0, 5.0, 1.0, &alpha(AMBER, 0.5));
            s.text_w(x + 8.0, yy + 12.0, 8.5, 2, AMBER, &if en { format!("MATURING · {} YOU CANNOT SPEND YET", fmt_btc(waiting, en)) } else { format!("MADURANDO · {} QUE AÚN NO PUEDES GASTAR", fmt_btc(waiting, en)) }, w - 30.0);
            s.icon(Icon::Info, x + w - 13.0, yy + 10.0, 9.0, AMBER);
            s.seg_bar(x + 8.0, yy + 17.0, w * 0.42, 5.0, done, 20, AMBER);
            s.text_w(x + w - 8.0, yy + 24.0, 8.5, 7, SOFT, &if en { format!("FIRST IN {left} BLOCKS · ≈ {}", fmt_duration(secs, en)) } else { format!("LOS PRIMEROS EN {left} BLOQUES · ≈ {}", fmt_duration(secs, en)) }, w * 0.52);
            s.hit_named(x, yy, w, 30.0, "mature:open", if en { "Maturing coins" } else { "Monedas madurando" });
            yy += 34.0;
        }
    }
    if main && yy + 12.0 <= end {
        let mb = g.merged_bonus();
        if mb > 0.0005 || g.s.merged_bag >= 1.0 || g.immature_merged_total() >= 1.0 {
            let mut tail = if g.autodump() { (if en { "sold at once" } else { "se vende al instante" }).to_string() } else { format!("{} {}", if en { "unsold:" } else { "sin vender:" }, fmt_btc(g.s.merged_bag as u64, en)) };
            // Pending auxiliary rewards remain visible after changing pools.
            let waiting = g.immature_merged_total();
            if waiting >= 1.0 {
                tail += &format!(" · {} {}", if en { "maturing:" } else { "madurando:" }, fmt_btc(waiting as u64, en));
            }
            s.text_w(x + 2.0, yy + 9.0, 8.5, 2, PURPLE, &format!("{} ≈ +{:.1} % · {tail}", if en { "MERGED MINING" } else { "MINERÍA FUSIONADA" }, mb * 100.0), w - 4.0);
            yy += 15.0;
        }
    }
    if main && yy + 12.0 <= end {
        if let Some(l) = g.luck() {
            let col = if l >= 1.0 { GREEN } else { "#E0A070" };
            s.text_w(x + 2.0, yy + 9.0, 8.5, 2, col, &format!("{} {:.0} % · {} {:.1}, {} {}", if en { "LUCK" } else { "SUERTE" }, l * 100.0, if en { "expected" } else { "esperabas" }, g.s.era_expected, if en { "found" } else { "tienes" }, g.s.era_own), w - 4.0);
            yy += 15.0;
        }
    }
    let feed: Vec<(String, i64, u8)> = g.feed.iter().rev().take(3).cloned().collect();
    for (text, at, tone) in feed {
        if yy + 11.0 > end {
            break;
        }
        let age = (now - at) as f32 / 1000.0;
        let a = (1.0 - age / 40.0).clamp(0.35, 1.0);
        let col = match tone {
            1 => AMBER,
            2 => RED,
            3 => CYAN,
            _ => SOFT,
        };
        s.text_w(x + 2.0, yy + 9.0, 9.0, 2, &alpha(col, a), &text, w - 4.0);
        yy += 14.0;
    }
    if !main && !g.s.lab_retarget && (now / 500) % 2 == 0 {
        s.rect(sx + sw - 128.0, sy + sh - 22.0, 122.0, 16.0, 3.0, "#3A1218");
        s.text(sx + sw - 67.0, sy + sh - 10.5, 8.5, 4, RED, if en { "FIXED DIFFICULTY" } else { "DIFICULTAD FIJA" });
    }
    scanlines(s, sx, sy, sw, sh);
}

/// The night of the overflow: the two chains block by block, and between
/// them how the hash rate is split at this moment.
#[allow(clippy::too_many_arguments)]
fn overflow_panel(g: &mut Game, s: &mut Scene, x: f32, y: f32, w: f32, race: (u64, u64, u64), lanes: bool, now: i64) {
    let en = g.en();
    let (good, bad, target) = race;
    let won = g.s.race_won_told;
    let (bad_hs, good_hs) = g.race_rates();
    let left = g.race_unaware_count();
    // Without the little lanes (the big strips already show the blocks)
    // the three lines close up.
    let (bar_y, good_y, ph) = if lanes { (30.0, 53.0, 76.0) } else { (18.0, 41.0, 48.0) };
    s.rect(x, y, w, ph, 5.0, "#0B0F18");
    // One small square per block; the newest that fit.
    let lane = |s: &mut Scene, ly: f32, n: u64, c: &str, first_c: &str| {
        let (cs, cg) = (8.0, 3.0);
        let fit = ((w - 12.0 + cg) / (cs + cg)).floor() as u64;
        let shown = n.min(fit);
        for k in 0..shown {
            let cx = x + 6.0 + k as f32 * (cs + cg);
            s.rect(cx, ly, cs, cs, 2.0, if n - shown + k == 0 { first_c } else { c });
            if k > 0 {
                s.line(cx - cg, ly + cs / 2.0, cx, ly + cs / 2.0, 1.0, &alpha(c, 0.4));
            }
        }
    };
    let blocks = |n: u64| format!("{n} {}", if en { if n == 1 { "BLOCK" } else { "BLOCKS" } } else if n == 1 { "BLOQUE" } else { "BLOQUES" });
    // Corrupt chain.
    let (bad_name, stuck, good_name, total_miners) = match g.split() {
        Some(sp) => (sp.bad.get(en), sp.stuck.get(en), sp.good.get(en), sp.miners.len()),
        None => ("", "", "", 0),
    };
    let feeding = g.feeding_wrong_chain();
    let racing = g.s.race_started;
    let bad_right = if won || (racing && left == 0 && !feeding) {
        (if en { "NOBODY MINES IT NOW" } else { "YA NO LA MINA NADIE" }).to_string()
    } else {
        format!("{} · {left} {} {}{}", fmt_rate(bad_hs), if en { if left == 1 { "MINER" } else { "MINERS" } } else if left == 1 { "MINERO" } else { "MINEROS" }, stuck, if feeding { if en { " + YOU" } else { " + TÚ" } } else { "" })
    };
    s.text_w(x + 6.0, y + 12.0, 8.5, 2, RED, &format!("{bad_name} · {}", blocks(bad)), w * 0.5);
    s.text_w(x + w - 6.0, y + 12.0, 8.5, 7, RED, &bad_right, w * 0.48);
    if lanes {
        lane(s, y + 16.0, bad, if won { "#5A2630" } else { RED }, if won { "#5A2630" } else { "#FF98A4" });
    }
    // The hash rate, split: red is still on the corrupt chain.
    let total = (bad_hs + good_hs).max(1.0);
    let bw = w - 12.0;
    let red_w = if won { 0.0 } else { bw * (bad_hs / total) as f32 };
    s.rect(x + 6.0, y + bar_y, bw, 9.0, 3.0, if racing { GREEN } else { "#18243A" });
    if red_w > 0.5 {
        let beat = if racing { 0.75 + 0.25 * ((now as f32) / 400.0).sin().abs() } else { 1.0 };
        s.rect(x + 6.0, y + bar_y, red_w, 9.0, 3.0, &alpha(RED, beat));
    }
    if racing && !won {
        let pct = (bad_hs / total * 100.0).round() as u32;
        s.text_w(x + w / 2.0, y + bar_y + 7.5, 7.5, 4, INK, &format!("HASH · {pct} % / {} %", 100 - pct.min(100)), bw);
    }
    // Corrected chain.
    let good_right = if won {
        (if en { "THE LONGEST: SOLVED" } else { "LA MÁS LARGA: RESUELTO" }).to_string()
    } else if !racing {
        (if en { "DOES NOT EXIST YET: INSTALL THE PATCH" } else { "AÚN NO EXISTE: INSTALA EL PARCHE" }).to_string()
    } else if feeding {
        format!("{} · {}", fmt_rate(good_hs), if en { "YOU ARE STILL ON 0.8" } else { "TÚ SIGUES EN LA 0.8" })
    } else {
        let with = total_miners - left;
        format!("{} · {} + {with}", fmt_rate(good_hs), if en { "YOU" } else { "TÚ" })
    };
    s.text_w(x + 6.0, y + good_y, 8.5, 2, GREEN, &format!("{good_name} · {}/{}", good.min(target), target), w * 0.5);
    s.text_w(x + w - 6.0, y + good_y, 8.5, 7, GREEN, &good_right, w * 0.48);
    if lanes {
        lane(s, y + 57.0, good, GREEN, GREEN);
    }
}

/// Every dot is a batch of hash attempts landing at a random height. Almost
/// all of them stay above the target line. A block is the rare one below it.
#[allow(clippy::too_many_arguments)]
fn hash_field(g: &mut Game, s: &mut Scene, x: f32, y: f32, w: f32, h: f32, now: i64, slot: (f32, f32), share: f32) {
    let en = g.en();
    let main = g.kind() == Kind::Main;
    let line_y = y + h - 20.0;
    s.rect(x, y, w, h, 5.0, "#060A11");
    s.rect(x, line_y, w, y + h - line_y, 0.0, "#0B1A14");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 5.0, 1.0, "#16233A");
    // Target line.
    let mut dx = x + 4.0;
    while dx < x + w - 6.0 {
        s.line(dx, line_y, dx + 5.0, line_y, 1.5, GREEN);
        dx += 9.0;
    }
    // How many real attempts one dot stands for: everything the network
    // hashes in the time it takes a dot to appear.
    let dots = 34 + ((g.speed() as f32).log10() * 16.0) as u32;
    let per_dot = (g.my_rate() + g.others_rate()) * f64::from(g.speed()) * 1.5 / f64::from(dots);
    let caption = if per_dot >= 1.0 {
        let n = count_words(per_dot, en).to_uppercase();
        if en { format!("EACH DOT ≈ {n} HASHES TRIED") } else { format!("CADA PUNTO ≈ {n} DE HASHES PROBADOS").replace("MIL DE HASHES", "MIL HASHES") }
    } else {
        (if en { "HASHES TRIED" } else { "HASHES PROBADOS" }).to_string()
    };
    s.text_w(x + 6.0, y + 12.0, 7.5, 2, DIM, &caption, w - 12.0);
    s.text(x + 6.0, line_y + 13.0, 7.5, 2, GREEN, if en { "BELOW THE TARGET = VALID BLOCK" } else { "BAJO EL OBJETIVO = BLOQUE VÁLIDO" });
    s.text(x + w - 6.0, line_y - 5.0, 7.5, 7, GREEN, if en { "TARGET" } else { "OBJETIVO" });
    if g.p.reduced {
        return;
    }
    s.clip(x + 1.0, y + 1.0, w - 2.0, h - 2.0);
    // Misses: more dots when the clock runs faster, as more time is simulated.
    let n = dots;
    let period = 1500i64;
    for i in 0..n {
        let off = i as i64 * period / n as i64 + (hash01(i * 31 + 7) * 400.0) as i64;
        let t = ((now + off) % period) as f32 / period as f32;
        let cycle = ((now + off) / period) as u32;
        let seed = i * 7919 + cycle * 104_729;
        let px = x + 8.0 + hash01(seed) * (w - 16.0);
        let fy = y + 18.0 + hash01(seed + 1) * (line_y - y - 26.0);
        let drop = ease_out((t * 4.0).min(1.0));
        let py = y + 4.0 + (fy - y - 4.0) * drop;
        let a = if t < 0.6 { 1.0 } else { 1.0 - (t - 0.6) / 0.4 };
        let mine = hash01(seed + 2) < share;
        s.dot(px, py, if mine { 3.0 } else { 2.3 }, &alpha(if mine { AMBER } else { "#7C9BD6" }, a * if mine { 1.0 } else { 0.85 }));
    }
    // The winning hash of the newest block.
    let mut win: Option<(f32, u8, u64)> = None;
    for f in g.fx.iter() {
        let (who, hgt) = match f.kind {
            FxKind::NetBlock { height } => (0u8, height),
            FxKind::BlockWin { height, .. } => (1, height),
            FxKind::Stale { height } => (2, height),
            _ => continue,
        };
        let age = (now - f.at) as f32;
        if age < 900.0 && win.map(|w| age < w.0).unwrap_or(true) {
            win = Some((age, who, hgt));
        }
    }
    s.pop();
    if let Some((age, who, hgt)) = win {
        let t = age / 900.0;
        let col = match who {
            1 => AMBER,
            2 => RED,
            _ => "#7FA2E0",
        };
        let hx = x + 20.0 + hash01(hgt as u32 * 13) * (w - 40.0);
        let hy = line_y + 10.0;
        let fall = ease_out((t * 3.5).min(1.0));
        let fly = ((t - 0.45) / 0.55).clamp(0.0, 1.0);
        let px = hx + (slot.0 - hx) * ease_in(fly);
        let py = (y + 6.0 + (hy - y - 6.0) * fall) + (slot.1 - hy) * ease_in(fly);
        let r = 4.0 + 3.0 * (1.0 - fly);
        s.dot(px, py, r + 5.0, &alpha(col, 0.25 * (1.0 - fly * 0.5)));
        s.dot(px, py, r, col);
        if fly <= 0.0 && fall >= 1.0 {
            s.ring(hx, hy, 6.0 + (t - 0.28) * 60.0, 1.5, &alpha(col, (1.0 - t * 2.0).max(0.0)));
        }
    }
    let _ = main;
}

/// "hace 38 m": how long ago, short enough to fit under a block.
pub fn short_ago(secs: f64, en: bool) -> String {
    let t = if secs < 60.0 {
        format!("{secs:.0} s")
    } else if secs < 3600.0 {
        format!("{:.0} m", secs / 60.0)
    } else if secs < 86_400.0 {
        format!("{:.0} h", secs / 3600.0)
    } else {
        format!("{:.0} d", secs / 86_400.0)
    };
    if en { format!("{t} ago") } else { format!("hace {t}") }
}

/// A large count in words: "114 mil millones", "3 billones".
pub fn count_words(x: f64, en: bool) -> String {
    let scales: [(f64, &str, &str); 7] = [
        (1e21, "mil trillones", "sextillion"),
        (1e18, "trillones", "quintillion"),
        (1e15, "mil billones", "quadrillion"),
        (1e12, "billones", "trillion"),
        (1e9, "mil millones", "billion"),
        (1e6, "millones", "million"),
        (1e3, "mil", "thousand"),
    ];
    for (n, es, e) in scales {
        if x >= n {
            let v = x / n;
            let num = if v < 10.0 { format!("{v:.1}").replace(".0", "") } else { format!("{v:.0}") };
            let num = if en { num } else { num.replace('.', ",") };
            return format!("{num} {}", if en { e } else { es });
        }
    }
    format!("{x:.0}")
}
