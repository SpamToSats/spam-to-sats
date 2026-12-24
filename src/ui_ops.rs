//! Screens for pools and for the node and miners going down.

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::HEADER_H;

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn pct(x: f64) -> String {
    let v = x * 100.0;
    if v <= 0.0 {
        "0".into()
    } else if v >= 9.95 {
        format!("{v:.0}")
    } else if v >= 0.995 {
        format!("{v:.1}")
    } else if v >= 0.0995 {
        format!("{v:.2}")
    } else {
        format!("{v:.3}")
    }
}
/// Percentage for the screen: more decimals the smaller it gets.
pub fn pct_label(x: f64, en: bool) -> String {
    let p = pct(x);
    if en { format!("{p}%") } else { format!("{} %", p.replace('.', ",")) }
}
fn num1(v: f64, en: bool) -> String {
    let t = format!("{v:.1}");
    if en { t } else { t.replace('.', ",") }
}
/// Real time left until simulated time `at`, as "12 min" or "18 s".
fn mins_left(g: &mut Game, at: i64) -> String {
    let secs = g.real_seconds_until(at).max(1.0);
    let en = g.en();
    fmt_duration(secs, en)
}
pub fn down_names(g: &Game) -> String {
    let en = g.en();
    HARDWARE.iter().filter(|h| g.s.dev_down.iter().any(|d| d == h.id)).map(|h| h.name.get(en)).collect::<Vec<_>>().join(", ")
}

// ---------------------------------------------------------------------------
// Mine screen: one line that says how you mine and whether all is running.
// When something is down it grows into an alarm with a restart button.
// ---------------------------------------------------------------------------
pub fn status_bar(g: &mut Game, s: &mut Scene, y: f32, now: i64) -> f32 {
    if g.kind() != Kind::Main {
        return y;
    }
    let en = g.en();
    let x = 10.0;
    let w = W - 20.0;
    if g.anything_down() {
        let blocked = g.mining_blocked();
        let h = 56.0;
        let blink = if g.p.reduced { 1.0 } else { 0.55 + 0.45 * ((now as f32) / 220.0).sin().abs() };
        s.rect(x, y, w, h, 9.0, "#2A0E14");
        s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 9.0, 1.6, &alpha(RED, blink));
        s.dot(x + 18.0, y + 19.0, 5.5, &alpha(RED, blink));
        let draw_sub = |s: &mut Scene, sub: &str, chars: usize, maxw: f32| {
            let lines = wrap(sub, chars);
            for (idx, line) in lines.iter().take(2).enumerate() {
                let mut t = line.clone();
                if idx == 1 && lines.len() > 2 {
                    t.push('…');
                }
                s.text_w(x + 12.0, y + 35.0 + idx as f32 * 11.5, 10.0, 0, "#F0B6BE", &t, maxw);
            }
        };
        if g.power_out() {
            let left = mins_left(g, g.s.power_out_until);
            s.icon(Icon::Bolt, x + w - 34.0, y + 28.0, 26.0, &alpha(RED, blink));
            s.text_w(x + 30.0, y + 23.0, 11.0, 2, RED, &g.t("APAGÓN · NO HAY LUZ", "POWER CUT · NO POWER"), w - 90.0);
            let tail = if g.has_ups() { g.t("y todo arranca solo.", "and everything starts by itself.") } else { g.t("y habrá que arrancarlo todo.", "and everything will need starting.") };
            let sub = format!("{} ~{left} {tail}", g.t("Vuelve en", "Back in"));
            draw_sub(s, &sub, 52, w - 70.0);
            return y + h + 6.0;
        }
        if g.net_out() {
            let left = mins_left(g, g.s.net_out_until);
            s.icon(Icon::Net, x + w - 34.0, y + 28.0, 26.0, &alpha(RED, blink));
            s.text_w(x + 30.0, y + 23.0, 11.0, 2, RED, &g.t("SIN INTERNET · NO ESTÁS MINANDO", "NO INTERNET · YOU ARE NOT MINING"), w - 90.0);
            let sub = format!("{} ~{left}. {}", g.t("Vuelve sola en", "Back by itself in"), g.t("Sin red no llega trabajo ni salen bloques.", "With no network, no work comes in and no block goes out."));
            draw_sub(s, &sub, 52, w - 70.0);
            return y + h + 6.0;
        }
        let wait = if g.s.node_down && g.s.node_back_at > 0 { Some(mins_left(g, g.s.node_back_at)) } else { None };
        let (head, sub) = if g.s.node_down && blocked {
            (g.t("NODO CAÍDO · NO ESTÁS MINANDO", "NODE DOWN · YOU ARE NOT MINING"), match &wait {
                Some(m) => format!("{} ~{m}. {}", g.t("El watchdog lo levanta en", "The watchdog brings it back in"), g.t("A mano es ya.", "By hand it is now.")),
                None => g.t("Sin nodo no hay bloque sobre el que trabajar.", "Without a node there is no block to work on."),
            })
        } else if g.s.node_down {
            (g.t("NODO CAÍDO · EL POOL TE DA TRABAJO", "NODE DOWN · THE POOL GIVES YOU WORK"), g.t("Sigues cobrando del pool; en solitario estarías parado.", "The pool keeps paying; solo you would be stopped."))
        } else {
            (g.t("MINEROS PARADOS", "MINERS STOPPED"), format!("{}: {}", down_names(g), g.t("no están haciendo hashes.", "not hashing.")))
        };
        s.text_w(x + 30.0, y + 23.0, 11.0, 2, RED, &head, w - 150.0);
        draw_sub(s, &sub, 40, w - 132.0);
        s.button(x + w - 112.0, y + 9.0, 102.0, 38.0, if en { "Restart" } else { "Reiniciar" }, "fix:all", Btn::Danger);
        return y + h + 6.0;
    }
    let h = 26.0;
    s.rect(x, y, w, h, 7.0, "#0C131F");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 7.0, 1.0, "#1D2B42");
    let open = g.pools_open();
    let left = match g.pool() {
        Some(p) => {
            let fee = pct_label(g.pool_fee(p), en);
            format!("POOL · {} · {} {fee}", scheme_tag(p.scheme, en), if en { "fee" } else { "comisión" })
        }
        None if open => g.t("EN SOLITARIO · con tu nodo", "SOLO · with your node"),
        None => g.t("EN SOLITARIO · aún no existen los pools", "SOLO · pools do not exist yet"),
    };
    s.icon(if g.pool_active() { Icon::Net } else { Icon::Pick }, x + 14.0, y + 13.0, 12.0, if g.pool_active() { CYAN } else { AMBER });
    s.text_w(x + 26.0, y + 17.0, 9.5, 2, if g.pool_active() { CYAN } else { AMBER }, &left, w - 150.0);
    if open {
        s.icon(Icon::Chevron, x + w - 124.0, y + 13.0, 8.0, DIM);
        s.hit_named(x, y, w - 114.0, h, "pool", &left);
    }
    // Health lamps.
    let lamp = |s: &mut Scene, rx: f32, label: &str| {
        s.dot(rx - 4.0, y + 13.0, 3.2, GREEN);
        s.text(rx - 11.0, y + 16.5, 8.5, 7, SOFT, label);
    };
    lamp(s, x + w - 10.0, if !g.node_needed() { "POOL" } else if en { "NODE" } else { "NODO" });
    if g.ext_miner() {
        lamp(s, x + w - 58.0, if en { "MINERS" } else { "MINEROS" });
    }
    s.hit_named(x + w - 114.0, y, 114.0, h, "tab:rigs", if en { "Rigs" } else { "Equipo" });
    y + h + 6.0
}

pub fn scheme_tag(sc: Scheme, en: bool) -> &'static str {
    match sc {
        Scheme::Prop => if en { "proportional" } else { "proporcional" },
        Scheme::Pps => "PPS",
        Scheme::Fpps => "FPPS",
        Scheme::Tides => if en { "own templates" } else { "plantillas propias" },
    }
}

/// What to expect from the internet connection, for the machine room.
fn net_note(g: &mut Game) -> String {
    let en = g.en();
    let days = g.net_fault_mean() / 86_400.0;
    if g.net_backup() {
        return g.t(" Internet: tienes línea de respaldo, un corte no te para.", " Internet: you have a backup line, an outage does not stop you.");
    }
    let mins = (crate::ops::NET_MIN_DUR_S + crate::ops::NET_MAX_DUR_S) / 2.0 / 60.0 * g.net_short();
    if en {
        format!(" Internet drops about every {days:.0} simulated days, for some {mins:.0} minutes: meanwhile nothing mines, solo or in a pool. It comes back by itself.")
    } else {
        format!(" Internet se corta de media cada {days:.0} días simulados, unos {mins:.0} minutos: mientras tanto no mina nada, ni en solitario ni en pool. Vuelve sola.")
    }
}

/// In a pool there is no node of your own to look after.
fn pool_room(g: &mut Game, s: &mut Scene, y: f32) -> f32 {
    let en = g.en();
    let dark = g.power_out();
    let h = 122.0;
    s.card(X, y, WW, h, if dark { RED } else { CYAN });
    s.rect(X + 14.0, y + 14.0, 34.0, 34.0, 7.0, "#0C2030");
    s.icon(Icon::Net, X + 31.0, y + 31.0, 18.0, CYAN);
    s.text_w(X + 58.0, y + 28.0, 14.5, 1, TEXT, if en { "No node of your own" } else { "Sin nodo propio" }, WW - 130.0);
    let pill = if dark { if en { "NO POWER" } else { "SIN LUZ" } } else { "POOL" };
    let pw = pill.chars().count() as f32 * 6.2 + 14.0;
    s.rect(X + WW - 14.0 - pw, y + 15.0, pw, 16.0, 8.0, &alpha(if dark { RED } else { CYAN }, 0.14));
    s.text(X + WW - 14.0 - pw / 2.0, y + 26.5, 8.5, 4, if dark { RED } else { CYAN }, pill);
    s.text_w(X + 58.0, y + 44.0, 10.5, 0, SOFT, &g.t("El pool lleva el nodo y reparte el trabajo.", "The pool runs the node and hands out the work."), WW - 72.0);
    s.text_w(X + 14.0, y + 66.0, 10.5, 0, GREEN, &g.t("No hay nodo que se te pueda caer ni que mantener.", "There is no node of yours to go down or to maintain."), WW - 28.0);
    s.text_w(X + 14.0, y + 82.0, 10.5, 0, SOFT, &g.t("A cambio confías en él: decide qué entra en los bloques y cuándo cobras.", "In exchange you trust it: it decides what goes into blocks and when you are paid."), WW - 28.0);
    if dark {
        s.button(X + 14.0, y + 90.0, WW - 28.0, 26.0, &format!("{} ~{}", g.t("Apagón: la luz vuelve en", "Power cut: back in"), mins_left(g, g.s.power_out_until)), "none", Btn::Off);
    } else {
        let label = format!("Pool · {}", g.pool().map(|p| p.name.get(en)).unwrap_or(""));
        s.button(X + 14.0, y + 90.0, WW - 28.0, 26.0, &label, "pool", Btn::Plain);
    }
    let mut note = g.t("Tus mineros sí pueden pararse, y un apagón también te afecta.", "Your miners can still stop, and a power cut still affects you.");
    note += &net_note(g);
    if g.ext_miner() {
        let n = g.kinds_running();
        let mh = g.miner_fault_mean() / 3600.0;
        note += &if en {
            format!(" You run {n} kind{} of machine: one of them stops about every {mh:.0} simulated hours. A simple site fails less.", if n == 1 { "" } else { "s" })
        } else {
            format!(" Tienes {n} tipo{} de máquina en marcha: alguno se para de media cada {mh:.0} horas simuladas. Una instalación sencilla falla menos.", if n == 1 { "" } else { "s" })
        };
    }
    let yy = s.para(X + 2.0, y + h + 14.0, 10.5, 15.0, 58, 99, DIM, &note);
    yy + 2.0
}

// ---------------------------------------------------------------------------
// Rigs page: the machine room.
// ---------------------------------------------------------------------------
pub fn machine_room(g: &mut Game, s: &mut Scene, y: f32, now: i64) -> f32 {
    let en = g.en();
    if !g.node_needed() {
        return pool_room(g, s, y);
    }
    let down = g.s.node_down;
    let dark = g.power_out();
    let h = 136.0;
    s.card(X, y, WW, h, if down || dark { RED } else { GREEN });
    // Node.
    let blink = if g.p.reduced { 1.0 } else { 0.5 + 0.5 * ((now as f32) / 220.0).sin().abs() };
    s.rect(X + 14.0, y + 14.0, 34.0, 34.0, 7.0, if down || dark { "#2A0E14" } else { GREEN_D });
    s.icon(Icon::Net, X + 31.0, y + 31.0, 18.0, if down || dark { RED } else { GREEN });
    s.text(X + 58.0, y + 28.0, 14.5, 1, TEXT, &format!("{} · {}", if en { "Bitcoin node" } else { "Nodo Bitcoin" }, g.node_os()));
    let pill = if dark { (if en { "NO POWER" } else { "SIN LUZ" }, alpha(RED, blink)) } else if down { (if en { "DOWN" } else { "CAÍDO" }, alpha(RED, blink)) } else { (if en { "ONLINE" } else { "EN LÍNEA" }, GREEN.to_string()) };
    let pw = pill.0.chars().count() as f32 * 6.2 + 14.0;
    s.rect(X + WW - 14.0 - pw, y + 15.0, pw, 16.0, 8.0, &alpha(if down { RED } else { GREEN }, 0.14));
    s.text(X + WW - 14.0 - pw / 2.0, y + 26.5, 8.5, 4, &pill.1, pill.0);
    let wdm = g.watchdog_minutes();
    let sub = if down && g.s.node_back_at > 0 && !dark {
        format!("{} ~{}.", g.t("El watchdog lo levanta en", "The watchdog brings it back in"), mins_left(g, g.s.node_back_at))
    } else if g.node_watchdog() {
        if en { format!("Watchdog: if it goes down, it is back by itself in {wdm:.0} simulated min.") } else { format!("Watchdog: si se cae, vuelve solo en {wdm:.0} min simulados.") }
    } else {
        g.t("Sin watchdog: si se cae, espera a que vuelvas.", "No watchdog: if it goes down, it waits for you.")
    };
    s.text_w(X + 58.0, y + 44.0, 10.5, 0, if g.node_watchdog() { GREEN } else { SOFT }, &sub, WW - 72.0);
    // What depends on it.
    let line = if g.pool_active() {
        g.t("Minas en pool: el pool te da el trabajo aunque tu nodo caiga.", "You mine in a pool: it gives you work even if your node is down.")
    } else {
        g.t("Minas en solitario: si el nodo cae, no mina nada.", "You mine solo: if the node goes down, nothing mines.")
    };
    s.text_w(X + 14.0, y + 68.0, 10.5, 0, SOFT, &line, WW - 28.0);
    // What happens in a power cut.
    let backup = if g.has_generator() {
        g.t("Luz: generador de emergencia, un apagón no te para.", "Power: backup generator, a power cut does not stop you.")
    } else if g.has_ups() {
        g.t("Luz: batería (SAI). Tras un apagón todo arranca solo.", "Power: battery (UPS). After a power cut everything starts by itself.")
    } else {
        g.t("Luz: sin respaldo. Tras un apagón hay que arrancarlo todo.", "Power: no backup. After a power cut everything needs starting.")
    };
    s.icon(Icon::Bolt, X + 19.0, y + 82.0, 10.0, if g.has_ups() { GREEN } else { DIM });
    s.text_w(X + 28.0, y + 86.0, 10.5, 0, if g.has_ups() { GREEN } else { SOFT }, &backup, WW - 42.0);
    let y = y + 18.0;
    if dark {
        s.button(X + 14.0, y + 78.0, WW - 28.0, 32.0, &format!("{} ~{}", g.t("Apagón: la luz vuelve en", "Power cut: back in"), mins_left(g, g.s.power_out_until)), "none", Btn::Off);
    } else if down {
        s.button(X + 14.0, y + 78.0, WW - 28.0, 32.0, if en { "Restart the node" } else { "Reiniciar el nodo" }, "fix:node", Btn::Danger);
    } else {
        let open = g.pools_open();
        let label = match (g.pool(), open) {
            (Some(p), _) => format!("{} · {}", if en { "Pool" } else { "Pool" }, p.name.get(en)),
            (None, true) => g.t("En solitario · ver pools", "Solo · see the pools"),
            (None, false) => g.t("Los pools llegan en el bloque 97.834", "Pools arrive at block 97,834"),
        };
        s.button(X + 14.0, y + 78.0, WW - 28.0, 32.0, &label, "pool", if open { Btn::Plain } else { Btn::Off });
    }
    let nh = g.node_fault_mean() / 3600.0;
    let real = fmt_duration(g.node_fault_mean() / g.speed() as f64, en);
    let note = if en {
        format!("Things break in simulated time, whether or not you are here: this node about every {nh:.0} simulated hours (≈ {real} of yours at ×{}), and a power cut about three times a simulated year. A faster clock makes it happen more often and last less.", g.speed())
    } else {
        format!("Las averías van en tiempo simulado, estés o no: este nodo, de media cada {nh:.0} horas simuladas (≈ {real} tuyos a ×{}), y un apagón unas tres veces por año simulado. Con el reloj más rápido pasa más a menudo y dura menos.", g.speed())
    };
    let mut note = note;
    note += &net_note(g);
    if g.ext_miner() {
        let n = g.kinds_running();
        let mh = g.miner_fault_mean() / 3600.0;
        note += &if en {
            format!(" You run {n} kind{} of machine: one of them stops about every {mh:.0} simulated hours. Every extra kind means more faults; a simple site fails less, so retiring the old ones helps.", if n == 1 { "" } else { "s" })
        } else {
            format!(" Tienes {n} tipo{} de máquina en marcha: alguno se para de media cada {mh:.0} horas simuladas. Cada tipo de más son más averías; una instalación sencilla falla menos, así que retirar lo viejo ayuda.", if n == 1 { "" } else { "s" })
        };
    }
    let yy = s.para(X + 2.0, y + h - 18.0 + 14.0, 10.5, 15.0, 58, 99, DIM, &note);
    yy + 2.0
}

/// Status line of one kind of miner on its hardware card.
pub fn device_row(g: &mut Game, s: &mut Scene, i: usize, x: f32, y: f32, w: f32, now: i64) {
    let en = g.en();
    let down = g.dev_down(i);
    let blink = if g.p.reduced { 1.0 } else { 0.5 + 0.5 * ((now as f32) / 220.0).sin().abs() };
    s.line(x, y, x + w, y, 1.0, "#1A2840");
    s.dot(x + 6.0, y + 19.0, 4.0, &if down { alpha(RED, blink) } else { GREEN.to_string() });
    s.text(x + 16.0, y + 22.5, 9.0, 2, if down { RED } else { GREEN }, if down { if en { "STOPPED" } else { "PARADO" } } else if en { "RUNNING" } else { "EN MARCHA" });
    let bw = 150.0;
    if down {
        let back = g.dev_back_at(i);
        if back > 0 && !g.power_out() {
            s.text_w(x + 76.0, y + 22.5, 9.0, 2, SOFT, &format!("watchdog ~{}", mins_left(g, back)), w - bw - 84.0);
        }
        s.button(x + w - bw, y + 5.0, bw, 28.0, if en { "Restart" } else { "Reiniciar" }, &format!("fix:dev:{i}"), if g.power_out() { Btn::Off } else { Btn::Danger });
    } else if g.has_watchdog(i) {
        s.icon(Icon::Shield, x + w - 86.0, y + 19.0, 11.0, GREEN);
        s.text(x + w, y + 22.5, 9.0, 7, GREEN, "WATCHDOG ✓");
    } else if g.can_buy_watchdog(i) {
        let price = g.watchdog_price();
        s.button(x + w - bw - 20.0, y + 5.0, bw + 20.0, 28.0, &format!("Watchdog · {}", fmt_btc(price, en)), &format!("wd:{i}"), if g.s.wallet >= price { Btn::Hot } else { Btn::Off });
    } else {
        s.text_w(x + w, y + 22.5, 9.0, 7, DIM, if en { "no watchdog: research the node's first" } else { "sin watchdog: investiga antes el del nodo" }, w - 90.0);
    }
}

// ---------------------------------------------------------------------------
// Pool page.
// ---------------------------------------------------------------------------
fn rain(s: &mut Scene, x: f32, y: f32, w: f32, h: f32, every: f64, seed: u32, c: &str) {
    // 60 columns of network blocks; a bar wherever a payment lands.
    let cols = 60usize;
    let cw = w / cols as f32;
    s.rect(x, y, w, h, 4.0, "#070B12");
    let span = (every * 6.0).max(cols as f64);
    let per_col = span / cols as f64;
    let p = (per_col / every).min(1.0);
    for k in 0..cols {
        let r = crate::fx::hash01(seed.wrapping_mul(977).wrapping_add(k as u32 * 131)) as f64;
        if r < p {
            // One payment is worth `every` blocks of average income.
            let tall = ((every / span * 6.0) as f32).clamp(0.12, 1.0);
            let bh = (h - 6.0) * tall;
            s.rect(x + k as f32 * cw + 0.5, y + h - 3.0 - bh, (cw - 1.0).max(1.0), bh, 0.5, c);
        } else {
            s.rect(x + k as f32 * cw + 0.5, y + h - 4.0, (cw - 1.0).max(1.0), 1.0, 0.0, "#18243A");
        }
    }
}

pub fn pool_page(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let en = g.en();
    let mut y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, if en { "MINING TOGETHER" } else { "MINAR EN EQUIPO" });
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, if en { "Pool or solo" } else { "Pool o solitario" }, WW - 4.0);
    y += 62.0;
    // The film that explains it.
    s.rect(X, y, WW, 34.0, 8.0, AMBER_D);
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 33.0, 8.0, 1.0, &alpha(AMBER, 0.5));
    s.icon(Icon::Play, X + 20.0, y + 17.0, 12.0, AMBER);
    s.text_w(X + 36.0, y + 22.0, 11.5, 1, AMBER, if en { "Watch: pool or solo" } else { "Ver: pool o solitario" }, WW - 50.0);
    s.hit_named(X, y, WW, 34.0, "film:pool", if en { "Watch: pool or solo" } else { "Ver: pool o solitario" });
    y += 42.0;
    let h = g.core.height();
    if !g.pools_open() {
        s.card(X, y, WW, 150.0, DIM);
        s.icon(Icon::Lock, X + 30.0, y + 34.0, 18.0, DIM);
        s.text_w(X + 54.0, y + 30.0, 14.5, 1, TEXT, if en { "Pools do not exist yet" } else { "Los pools aún no existen" }, WW - 70.0);
        s.text_w(X + 54.0, y + 47.0, 10.5, 2, SOFT, &format!("{} #{}", if en { "FIRST ONE: DECEMBER 2010 · BLOCK" } else { "EL PRIMERO: DICIEMBRE DE 2010 · BLOQUE" }, fmt_int(POOLS[0].height, en)), WW - 70.0);
        let yy = s.para(X + 16.0, y + 72.0, 11.5, 16.0, 52, 3, SOFT, if en {
            "Until then every miner works alone with their own node, and that is enough: with a good slice of the network, blocks come often."
        } else {
            "Hasta entonces cada minero trabaja solo con su nodo, y basta: con un buen trozo de la red, los bloques llegan a menudo."
        });
        if g.kind() == Kind::Main {
            s.seg_bar(X + 16.0, yy + 4.0, WW - 32.0, 7.0, (h as f32 / POOLS[0].height as f32).min(1.0), 30, AMBER);
        }
        return y + 160.0;
    }
    // --- Mode switch ---------------------------------------------------------
    let tw = (WW - 8.0) / 2.0;
    let pooled = g.pool_active();
    for (k, (label, sub, id, on, col)) in [
        (g.t("SOLITARIO", "SOLO"), g.t("Tu nodo, tu bloque entero", "Your node, the whole block"), "pool:solo", !pooled, AMBER),
        (g.t("POOL", "POOL"), g.t("Tu parte de muchos bloques", "Your part of many blocks"), "pool:join", pooled, CYAN),
    ]
    .iter()
    .enumerate()
    {
        let bx = X + k as f32 * (tw + 8.0);
        if *on {
            s.rect(bx, y + 3.0, tw, 70.0, 10.0, &mix(col, "#000000", 0.7));
        }
        let fill = if *on { mix(col, "#0B1019", 0.82) } else { BG2.to_string() };
        s.rect(bx, y, tw, 70.0, 10.0, &fill);
        s.stroke_rect(bx + 0.5, y + 0.5, tw - 1.0, 69.0, 10.0, if *on { 1.8 } else { 1.0 }, if *on { col } else { "#1A2434" });
        s.icon(if k == 0 { Icon::Pick } else { Icon::Net }, bx + 24.0, y + 26.0, 20.0, if *on { col } else { DIM });
        s.text_w(bx + 44.0, y + 32.0, 17.0, 1, if *on { TEXT } else { SOFT }, label, tw - 54.0);
        s.text_w(bx + 12.0, y + 56.0, 10.0, 0, if *on { SOFT } else { DIM }, sub, tw - 20.0);
        if *on {
            s.icon(Icon::Check, bx + tw - 16.0, y + 16.0, 11.0, col);
        }
        s.hit_named(bx, y, tw, 70.0, id, label);
    }
    y += 82.0;
    // --- What you gain and what you give up ---------------------------------------
    for (col, head, text) in [
        (GREEN, g.t("LO QUE GANAS EN UN POOL", "WHAT A POOL GIVES YOU"), g.t("Un ingreso regular en vez de una lotería, y nada de nodo que mantener: lo lleva el pool, que construye los bloques y reparte el trabajo. Si su nodo falla, lo arregla él. Y cobras al momento: el pool te paga de su caja, sin que esperes los 100 bloques que tarda en madurar una recompensa.", "A regular income instead of a lottery, and no node to maintain: the pool runs it, builds the blocks and hands out the work. If its node fails, the pool fixes it. And you are paid at once: the pool pays you from its own funds, without the 100 blocks a reward takes to mature.")),
        (RED, g.t("LO QUE CEDES", "WHAT YOU GIVE UP"), g.t("Pagas una comisión y confías en un tercero: él decide qué transacciones entran en los bloques, cuenta tu trabajo y elige cuándo pagarte. Si se equivoca de cadena o deja de pagar, lo sufres tú. Y cuantos más mineros se juntan en un pool, más red controla un solo operador.", "You pay a fee and you trust a third party: it decides which transactions go into blocks, counts your work and chooses when to pay you. If it follows the wrong chain or stops paying, you bear it. And the more miners gather in one pool, the more of the network one operator controls.")),
    ] {
        let lines = crate::draw::wrap(&text, 56);
        let ch = 34.0 + lines.len() as f32 * 14.5;
        s.card(X, y, WW, ch, col);
        s.text(X + 14.0, y + 20.0, 9.0, 2, col, &head);
        for (k, l) in lines.iter().enumerate() {
            s.text(X + 14.0, y + 38.0 + k as f32 * 14.5, 10.5, 0, SOFT, l);
        }
        y += ch + 8.0;
    }
    // --- Same average, different rhythm -------------------------------------------
    let share = g.gear_share();
    let solo = g.solo_per_block();
    let cur = g.pool().or_else(|| POOLS.iter().rev().find(|p| h >= p.height && p.scheme != Scheme::Pps)).unwrap_or(&POOLS[0]);
    let pool = g.pool_per_block(cur);
    let real_block = g.block_interval() / g.speed() as f64;
    let solo_every = if share > 0.0 { 1.0 / (share * (1.0 - g.stale_p())).max(1e-12) } else { f64::INFINITY };
    let pool_every = g.pool_blocks_per_pay(cur);
    s.card(X, y, WW, 214.0, PURPLE);
    s.text_w(X + 14.0, y + 22.0, 9.5, 2, PURPLE, &format!("{} · {} {}", if en { "SAME AVERAGE, DIFFERENT RHYTHM" } else { "MISMA MEDIA, OTRO RITMO" }, if en { "YOU ARE" } else { "ERES EL" }, pct_label(share, en)), WW - 28.0);
    let every_txt = |n: f64| -> String {
        if !n.is_finite() {
            "—".into()
        } else if n < 1.5 {
            (if en { "every block" } else { "cada bloque" }).to_string()
        } else {
            format!("{} ~{} {} (≈ {})", if en { "every" } else { "cada" }, fmt_int(n.round() as u64, en), if en { "blocks" } else { "bloques" }, fmt_duration(n * real_block, en))
        }
    };
    let day = |v: f64| fmt_btc((v * 144.0) as u64, en);
    // Solo row.
    s.text(X + 14.0, y + 46.0, 12.0, 1, AMBER, if en { "Solo" } else { "En solitario" });
    s.text_w(X + WW - 14.0, y + 46.0, 10.5, 7, AMBER, &format!("{} / {}", day(solo), if en { "sim. day" } else { "día sim." }), 190.0);
    rain(s, X + 14.0, y + 53.0, WW - 28.0, 30.0, solo_every.min(1e7), 7, AMBER);
    s.text_w(X + 14.0, y + 97.0, 10.0, 0, SOFT, &format!("{} {}", if en { "A whole block" } else { "Un bloque entero" }, every_txt(solo_every)), WW - 28.0);
    // Pool row.
    s.text_w(X + 14.0, y + 122.0, 12.0, 1, CYAN, &format!("{} · {}", if en { "In a pool" } else { "En pool" }, scheme_tag(cur.scheme, en)), 170.0);
    s.text_w(X + WW - 14.0, y + 122.0, 10.5, 7, CYAN, &format!("{} / {}", day(pool), if en { "sim. day" } else { "día sim." }), 170.0);
    rain(s, X + 14.0, y + 129.0, WW - 28.0, 30.0, pool_every, 19, CYAN);
    s.text_w(X + 14.0, y + 173.0, 10.0, 0, SOFT, &format!("{} {}", if en { "A payment" } else { "Un pago" }, every_txt(pool_every)), WW - 28.0);
    let diff = if pool > 0.0 { solo / pool - 1.0 } else { 0.0 };
    let d1 = num1(diff.abs() * 100.0, en);
    let verdict = if diff >= 0.0 {
        if en { format!("On average solo earns {d1}% more. The price is the wait.") } else { format!("De media, en solitario ganas un {d1} % más. El precio es la espera.") }
    } else if en {
        format!("Right now the pool earns {d1}% more: your stale blocks cost more than its fee.")
    } else {
        format!("Ahora mismo el pool gana un {d1} % más: tus huérfanos cuestan más que su comisión.")
    };
    s.text_w(X + 14.0, y + 199.0, 10.5, 1, TEXT, &verdict, WW - 28.0);
    y += 224.0;
    // --- Risks -----------------------------------------------------------------------
    s.rect(X, y, WW, 86.0, 8.0, BG2);
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 85.0, 8.0, 1.0, "#1A2434");
    let rows = [
        (g.t("Bloques perdidos en carreras", "Blocks lost in races"), pct_label(g.stale_p().min(1.0), en), pct_label(g.pool_stale().min(1.0), en)),
        (g.t("Comisión del pool", "Pool fee"), "0".to_string() + if en { "%" } else { " %" }, pct_label(g.pool_fee(cur), en)),
        (g.t("Nodo propio", "A node of your own"), g.t("sí: si cae, no minas", "yes: if it is down, no mining"), g.t("no hace falta", "not needed")),
    ];
    s.text(X + WW - 112.0, y + 17.0, 8.5, 7, AMBER, if en { "SOLO" } else { "SOLO" });
    s.text(X + WW - 12.0, y + 17.0, 8.5, 7, CYAN, "POOL");
    for (k, (l, a, b)) in rows.iter().enumerate() {
        let ry = y + 36.0 + k as f32 * 19.0;
        s.text_w(X + 12.0, ry, 10.5, 0, SOFT, l, WW - 220.0);
        s.text_w(X + WW - 112.0, ry, 10.0, 7, AMBER, a, 90.0);
        s.text_w(X + WW - 12.0, ry, 10.0, 7, CYAN, b, 94.0);
    }
    y += 96.0;
    // --- The pools ----------------------------------------------------------------------
    s.rect(X + 2.0, y + 6.0, 3.0, 10.0, 1.0, GREEN);
    s.text(X + 11.0, y + 15.0, 9.5, 2, GREEN, if en { "POOLS · ONE AT A TIME, CHANGE WHEN YOU LIKE" } else { "POOLS · UNO A LA VEZ, CAMBIAS CUANDO QUIERAS" });
    s.line(X + 2.0, y + 23.0, X + WW, y + 23.0, 1.0, "#1A2840");
    y += 32.0;
    // The real pools of this era, and under each the ways of being paid it
    // really offered: you can only pick a model where it existed.
    let roster = pool_roster(g.era().id);
    let mut cards: Vec<(usize, usize, &Offer)> = Vec::new();
    for node in 1..=4usize {
        for o in roster[node - 1].1 {
            if let Some(i) = POOLS.iter().position(|p| p.scheme == o.scheme) {
                cards.push((node, i, o));
            }
        }
    }
    for (node, i, o) in cards {
        let p = &POOLS[i];
        let pool_name = roster[node - 1].0;
        let open = h >= p.height;
        let here = g.pool().is_some_and(|c| c.id == p.id) && g.pool_node_of(p) == node;
        if !open {
            s.rect(X, y, WW, 44.0, 8.0, BG2);
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 43.0, 8.0, 1.0, "#1A2434");
            s.icon(Icon::Lock, X + 20.0, y + 22.0, 12.0, DIM);
            s.text_w(X + 38.0, y + 19.0, 12.5, 1, DIM, &format!("{pool_name} · {}", o.method), WW - 52.0);
            s.text_w(X + 38.0, y + 35.0, 9.0, 2, DIM, &format!("{} {} · {} #{}", if en { "FROM" } else { "DESDE" }, p.since.get(en).to_uppercase(), if en { "BLOCK" } else { "BLOQUE" }, fmt_int(p.height, en)), WW - 52.0);
            y += 50.0;
            continue;
        }
        let lines = wrap(p.about.get(en), 54);
        let noted = matches!(p.scheme, Scheme::Tides | Scheme::Pps);
        // Each way of being paid is one of the network's pool nodes: the
        // one that will publish your blocks, with the name it has this era.
        let named = 14.0;
        let merged = wrap(&pool_merged_label(pool_name, en), 54);
        let ch = 118.0 + named + (lines.len() + merged.len()) as f32 * 14.5 + if noted { 16.0 } else { 0.0 };
        s.card(X, y, WW, ch, if here { CYAN } else { EDGE });
        s.text_w(X + 14.0, y + 24.0, 14.0, 1, TEXT, &format!("{pool_name} · {}", o.method), WW - 150.0);
        let fee = g.pool_fee_with(p, Some(o.fee));
        s.text(X + WW - 14.0, y + 24.0, 12.0, 7, if here { CYAN } else { SOFT }, &format!("{} {}{}", if en { "fee" } else { "comisión" }, if o.exact { "" } else { "≈ " }, pct_label(fee, en)));
        s.text_w(X + 14.0, y + 41.0, 9.0, 2, if here { CYAN } else { SOFT }, &p.pays.get(en).to_uppercase(), WW - 28.0);
        s.text_w(X + 14.0, y + 55.0, 9.0, 2, DIM, &format!("{} {}{}", if en { "MODEL:" } else { "MODELO:" }, p.name.get(en).to_uppercase(), if o.exact { "" } else if en { " · FEE NOT PUBLISHED" } else { " · COMISIÓN NO PUBLICADA" }), WW - 28.0);
        let mut yy = y + 60.0 + named;
        for l in &lines {
            s.text(X + 14.0, yy, 10.5, 0, SOFT, l);
            yy += 14.5;
        }
        for l in &merged {
            s.text(X + 14.0, yy, 10.5, 0, PURPLE, l);
            yy += 14.5;
        }
        yy += 6.0;
        let v = g.pool_per_block_at(p, o.fee);
        let rel = if solo > 0.0 { v / solo - 1.0 } else { 0.0 };
        let part = g.pool_part(p);
        s.text_w(X + 14.0, yy + 8.0, 10.0, 2, if rel >= 0.0 { GREEN } else { "#E0A070" }, &format!("{}{} % {} · {} {}", if rel >= 0.0 { "+" } else { "−" }, num1(rel.abs() * 100.0, en), if en { "BTC VS SOLO" } else { "BTC FRENTE A SOLITARIO" }, if en { "YOU WOULD BE" } else { "SERÍAS EL" }, pct_label(part, en)), WW - 28.0);
        if p.scheme == Scheme::Tides {
            let own = g.own_templates(p);
            let note = if own {
                g.t("Construyes tus plantillas: comisión reducida y tus mejoras de comisiones cuentan.", "You build your templates: reduced fee, and your fee upgrades count.")
            } else if g.has("sv2") {
                g.t("Tu nodo está caído: usas la plantilla del pool.", "Your node is down: you use the pool's template.")
            } else {
                g.t("Con «Plantillas propias (Stratum V2)» su comisión baja al 1 %.", "With «Own templates (Stratum V2)» its fee drops to 1%.")
            };
            s.text_w(X + 14.0, yy + 23.0, 9.5, 0, if own { GREEN } else { DIM }, &note, WW - 28.0);
        } else if p.scheme == Scheme::Pps {
            s.text_w(X + 14.0, yy + 23.0, 9.5, 0, DIM, &g.t("Sin comisiones de transacciones: hoy da igual, en 2017 no.", "No transaction fees: it does not matter today; in 2017 it will."), WW - 28.0);
        }
        if here {
            s.rect(X + 14.0, y + ch - 38.0, WW - 28.0, 28.0, 7.0, &mix(CYAN, "#0B1019", 0.85));
            s.icon(Icon::Check, X + 30.0, y + ch - 24.0, 11.0, CYAN);
            s.text(X + 44.0, y + ch - 19.5, 11.5, 1, CYAN, if en { "You are mining here" } else { "Estás minando aquí" });
        } else {
            s.button(X + 14.0, y + ch - 38.0, WW - 28.0, 28.0, if en { "Mine here" } else { "Minar aquí" }, &format!("pool:at:{node}:{i}"), Btn::Go);
        }
        y += ch + 8.0;
    }
    // --- What the pools have paid ---------------------------------------------------------
    if g.s.total_pool > 0 || g.s.pool_found > 0 {
        let tw = (WW - 12.0) / 3.0;
        s.lcd(X, y, tw, 46.0, if en { "PAID BY POOLS" } else { "COBRADO DE POOLS" }, &crate::ui::short_btc(g.s.total_pool, en), CYAN);
        s.lcd(X + tw + 6.0, y, tw, 46.0, if en { "POOL BLOCKS" } else { "BLOQUES DEL POOL" }, &fmt_int(g.s.pool_blocks, en), CYAN);
        s.lcd(X + 2.0 * (tw + 6.0), y, tw, 46.0, if en { "FOUND BY YOU" } else { "LOS HALLASTE TÚ" }, &fmt_int(g.s.pool_found, en), AMBER);
        y += 54.0;
    }
    let _ = now;
    s.para(X + 2.0, y + 12.0, 10.5, 15.0, 58, 8, DIM, if en {
        "A hash is still an attempt, not money. A pool pays you with the blocks its miners find together, in proportion to your work; with PPS it advances that money and keeps the risk. Simplified: no payout thresholds, no pool hopping tricks, and the figures of each kind of pool are typical ones, not those of a specific company."
    } else {
        "Un hash sigue siendo un intento, no dinero. El pool te paga con los bloques que encuentran entre todos, en proporción a tu trabajo; con PPS adelanta ese dinero y se queda el riesgo. Simplificado: sin mínimos de cobro ni trucos de saltar de pool, y las cifras de cada tipo de pool son las típicas, no las de una empresa concreta."
    }) + 8.0
}
