//! The two workshop chapters between the chain and the lab: a computer that
//! is too fast, and the choice of how often a block should arrive.

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::sim;
use crate::ui::scanlines;

fn stream(g: &Game, s: &mut Scene, x: f32, y: f32, w: f32) {
    let n = 22usize;
    let cw = w / n as f32;
    let items: Vec<bool> = g.stream.iter().rev().take(n).cloned().collect();
    for k in 0..n {
        let bx = x + w - (k as f32 + 1.0) * cw;
        match items.get(k) {
            Some(true) => {
                s.rect(bx + 1.0, y, cw - 2.0, 18.0, 2.0, "#2A0E14");
                s.stroke_rect(bx + 1.5, y + 0.5, cw - 3.0, 17.0, 2.0, 1.0, RED);
                s.icon(Icon::Cross, bx + cw / 2.0, y + 9.0, 7.0, RED);
            }
            Some(false) => {
                s.rect(bx + 1.0, y, cw - 2.0, 18.0, 2.0, "#0E2219");
                s.stroke_rect(bx + 1.5, y + 0.5, cw - 3.0, 17.0, 2.0, 1.0, GREEN);
            }
            None => s.rect(bx + 1.0, y, cw - 2.0, 18.0, 2.0, "#0B121E"),
        }
    }
}

/// The workshop network as it is right now: each node with the block it is
/// mining on, and the blocks travelling between them. Nothing here is an
/// illustration: it draws the state of `forknet`.
fn net_nodes(g: &mut Game, s: &mut Scene, x: f32, y: f32, w: f32) {
    let en = g.en();
    // Three computers, each mining on the best block it knows, and the
    // blocks travelling between them. All of it is the real state of the
    // little network in `forknet`.
    let n = g.net.nodes.len();
    let nw = 88.0;
    let gapx = (w - nw * n as f32) / (n as f32 - 1.0);
    let node_x = |k: usize| x + k as f32 * (nw + gapx);
    let forked = g.net.versions() > 1;
    // Links: neighbours along the row, and the two ends over the top.
    let link = |a: usize, b: usize| -> ((f32, f32), (f32, f32)) {
        let (lo, hi) = (a.min(b), a.max(b));
        if hi - lo == 1 {
            ((node_x(lo) + nw, y + 34.0), (node_x(hi), y + 34.0))
        } else {
            ((node_x(lo) + nw / 2.0, y + 6.0), (node_x(hi) + nw / 2.0, y + 6.0))
        }
    };
    for (a, b) in [(0usize, 1usize), (1, 2), (0, 2)] {
        if b < n {
            let (p0, p1) = link(a, b);
            s.line(p0.0, p0.1, p1.0, p1.1, 1.5, "#24334B");
        }
    }
    for f in &g.net.flights {
        let (from, to) = (f.from as usize, f.to as usize);
        let (p0, p1) = link(from, to);
        let (p0, p1) = if from < to { (p0, p1) } else { (p1, p0) };
        let ph = (((g.net.time - f.sent) / (f.arrives - f.sent).max(1e-6)) as f32).clamp(0.0, 1.0);
        let (bx, by) = (p0.0 + (p1.0 - p0.0) * ph, p0.1 + (p1.1 - p0.1) * ph);
        // A block is late if the node it is flying to already has one at
        // that height: it will lose the race there.
        let late = g.net.height(f.block) <= g.net.height(g.net.nodes[to].tip);
        s.rect(bx - 4.0, by - 5.0, 8.0, 10.0, 2.0, if late { "#3A1218" } else { "#0E2219" });
        s.stroke_rect(bx - 3.5, by - 4.5, 7.0, 9.0, 2.0, 1.0, if late { RED } else { GREEN });
    }
    for k in 0..n {
        let nd = &g.net.nodes[k];
        // Red only for a node on a conflicting branch; one that is merely
        // waiting for the newest block is not in a fork.
        let on_main = !g.net.off_branch(k);
        let col = if !on_main { RED } else if k == 0 { GREEN } else { CYAN };
        let bx = node_x(k);
        s.rect(bx, y + 12.0, nw, 52.0, 6.0, "#101826");
        s.stroke_rect(bx + 0.5, y + 12.5, nw - 1.0, 51.0, 6.0, 1.3, col);
        let label = if k == 0 { if en { "NODE 1 · YOU".to_string() } else { "NODO 1 · TÚ".to_string() } } else { format!("{} {}", if en { "NODE" } else { "NODO" }, k + 1) };
        s.text_w(bx + 7.0, y + 26.0, 8.0, 2, col, &label, nw - 12.0);
        let hash = g.net.blocks.get(&nd.tip).map(|b| sim::hex(&b.hash[..2])).unwrap_or_default();
        s.text_w(bx + 7.0, y + 42.0, 12.0, 10, TEXT, &format!("#{}", g.net.height(nd.tip)), nw - 12.0);
        s.text_w(bx + nw - 7.0, y + 42.0, 8.5, 7, if on_main { SOFT } else { RED }, &format!("…{hash}"), 40.0);
        s.text_w(bx + 7.0, y + 56.0, 7.5, 2, DIM, &if nd.reorgs > 0 { format!("{} {}", nd.reorgs, if en { "branch changes" } else { "cambios de rama" }) } else { (if en { "mining on its tip" } else { "mina sobre su punta" }).to_string() }, nw - 12.0);
    }
    let caption = if forked {
        if en { format!("{} VERSIONS OF THE CHAIN RIGHT NOW", g.net.versions()) } else { format!("{} VERSIONES DE LA CADENA AHORA MISMO", g.net.versions()) }
    } else if en {
        format!("ALL AGREE · {:.1} s FOR A BLOCK TO TRAVEL", g.net.delay)
    } else {
        format!("TODOS DE ACUERDO · {:.1} s DE VIAJE POR BLOQUE", g.net.delay).replace('.', ",")
    };
    s.text_w(x + w / 2.0, y + 76.0, 8.0, 4, if forked { RED } else { DIM }, &caption, w - 8.0);
}

// ---------------------------------------------------------------------------
// The new computer: fixed difficulty, more and more hashes.
// ---------------------------------------------------------------------------
pub fn rush_machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    let en = g.en();
    let bps = g.rush_bps();
    let right = if en { format!("{bps:.2} BLOCKS/S") } else { format!("{bps:.2} BLOQUES/S").replace('.', ",") };
    let (sx, sy, sw, sh) = s.monitor(10.0, top, W - 20.0, bottom - top, if en { "SATOSHI'S WORKSHOP · NEW COMPUTER" } else { "TALLER DE SATOSHI · ORDENADOR NUEVO" }, &right, GREEN, (now / 600) % 2 == 0);
    let x = sx + 6.0;
    let w = sw - 12.0;
    let end = sy + sh - 6.0;
    let mut y = sy + 8.0;
    net_nodes(g, s, x, y, w);
    y += 10.0;
    y += 72.0;
    // Blocks per second against the goal.
    s.rect(x, y, w, 62.0, 6.0, "#15110A");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, 61.0, 6.0, 1.0, "#5A4420");
    s.text(x + 10.0, y + 17.0, 9.0, 2, AMBER, if en { "BLOCKS PER SECOND · FIXED DIFFICULTY" } else { "BLOQUES POR SEGUNDO · DIFICULTAD FIJA" });
    let big = if bps >= 1.0 { format!("{bps:.1}") } else { format!("{bps:.2}") };
    s.text(x + 10.0, y + 50.0, 36.0, 10, if bps >= 3.0 { RED } else { AMBER }, &if en { big } else { big.replace('.', ",") });
    s.seg_bar(x + 104.0, y + 32.0, w - 116.0, 10.0, (bps / 3.0) as f32, 30, if bps >= 3.0 { RED } else { AMBER });
    s.text(x + w - 12.0, y + 56.0, 8.5, 7, DIM, if en { "GOAL: 3 PER SECOND" } else { "OBJETIVO: 3 POR SEGUNDO" });
    y += 68.0;
    // What it costs.
    if y + 46.0 <= end {
        let tw = (w - 12.0) / 3.0;
        let pct = if g.s.rush_blocks > 0 { g.s.rush_forks as f64 / g.s.rush_blocks as f64 } else { 0.0 };
        s.lcd(x, y, tw, 46.0, if en { "BLOCKS" } else { "BLOQUES" }, &fmt_int(g.s.rush_blocks, en), GREEN);
        s.lcd(x + tw + 6.0, y, tw, 46.0, if en { "STALE BLOCKS" } else { "HUÉRFANOS" }, &format!("{} · {:.0}%", fmt_int(g.s.rush_forks, en), pct * 100.0), RED);
        s.lcd(x + 2.0 * (tw + 6.0), y, tw, 46.0, if en { "REWRITE 6 BLOCKS" } else { "REESCRIBIR 6" }, &fmt_duration(6.0 / bps.max(1e-9), en), if bps >= 1.0 { RED } else { CYAN });
        y += 52.0;
    }
    if y + 62.0 <= end {
        // The latest heights, one column each. Two blocks in a column is a
        // fork: the network keeps one, the other is stale.
        s.text(x + 2.0, y + 9.0, 8.5, 2, DIM, if en { "LATEST HEIGHTS · GREEN STAYS · RED IS STALE · AMBER UNDECIDED" } else { "ÚLTIMAS ALTURAS · VERDE QUEDA · ROJO HUÉRFANO · ÁMBAR EN DISPUTA" });
        let cols = 22u32;
        let cw = w / cols as f32;
        let top_h = g.net.nodes.iter().map(|nd| g.net.height(nd.tip)).max().unwrap_or(0);
        for c in 0..cols {
            let Some(h) = (top_h + c + 1).checked_sub(cols) else { continue };
            if h == 0 {
                continue;
            }
            let mut col: Vec<(f64, crate::forknet::Fate)> = g.net.blocks.values().filter(|b| b.height == h).map(|b| (b.found_at, b.fate)).collect();
            col.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            let bx = x + c as f32 * cw;
            for (r, (_, fate)) in col.iter().take(3).enumerate() {
                let by = y + 14.0 + r as f32 * 14.0;
                let (fill, edge) = match fate {
                    crate::forknet::Fate::Kept => ("#0E2219", GREEN),
                    crate::forknet::Fate::Stale => ("#2A0E14", RED),
                    crate::forknet::Fate::Open => ("#2B1C07", AMBER),
                };
                s.rect(bx + 1.0, by, cw - 2.0, 12.0, 2.0, fill);
                s.stroke_rect(bx + 1.5, by + 0.5, cw - 3.0, 11.0, 2.0, 1.0, edge);
                if *fate == crate::forknet::Fate::Stale {
                    s.icon(Icon::Cross, bx + cw / 2.0, by + 6.0, 5.0, RED);
                }
            }
        }
        y += 60.0;
    }
    // What is going wrong, as it starts going wrong.
    let notes: [(f64, L); 3] = [
        (0.0, L { es: "Dificultad fija: cuanto más rápido el ordenador, más seguidos los bloques.", en: "Fixed difficulty: the faster the computer, the closer together the blocks." }),
        (0.3, L { es: "Un nodo encuentra bloque antes de enterarse del que acaba de encontrar otro: dos bloques a la misma altura. Uno se tira.", en: "A node finds a block before hearing of the one another just found: two blocks at one height. One is thrown away." }),
        (1.2, L { es: "Bloques casi gratis: cualquiera llenaría la cadena de basura o la reescribiría en segundos.", en: "Blocks are nearly free: anyone could flood the chain with junk or rewrite it in seconds." }),
    ];
    for (min, t) in notes {
        if bps < min || y + 26.0 > end {
            continue;
        }
        s.dot(x + 6.0, y + 8.0, 3.0, if min >= 1.2 { RED } else if min > 0.0 { "#E0A070" } else { GREEN });
        y = s.para(x + 16.0, y + 11.0, 10.5, 14.0, 52, 99, if min > 0.0 { TEXT } else { SOFT }, t.get(en)) + 3.0;
    }
    if y + 34.0 <= end {
        let hex = sim::hex(&g.last_hash[..12]);
        let okh = g.last_hash_ok && now - g.last_hash_at < 1500;
        s.text(x + 2.0, y + 22.0, 20.0, 10, if okh { GREEN } else { DIM }, &hex);
        s.text_w(x + 2.0, y + 34.0, 8.0, 2, DIM, &if en { format!("BRANCH CHANGES: {} · DEEPEST: {} BLOCKS", g.net.reorgs, g.net.deepest_reorg) } else { format!("CAMBIOS DE RAMA: {} · EL MÁS PROFUNDO: {} BLOQUES", g.net.reorgs, g.net.deepest_reorg) }, w - 4.0);
    }
    scanlines(s, sx, sy, sw, sh);
}

// ---------------------------------------------------------------------------
// How often a block? Lost work against waiting time.
// ---------------------------------------------------------------------------
pub fn interval_label(secs: f64, en: bool) -> String {
    if secs < 60.0 {
        format!("{secs:.0} s")
    } else if secs < 3600.0 {
        format!("{:.0} min", secs / 60.0)
    } else {
        format!("{:.0} h", secs / 3600.0)
    }
    .replace("h", if en { "h" } else { "h" })
}

pub fn tempo_machine(g: &mut Game, s: &mut Scene, top: f32, bottom: f32, now: i64) {
    let en = g.en();
    let pick = (g.s.tempo_pick as usize).min(TEMPO_INTERVALS.len() - 1);
    let interval = TEMPO_INTERVALS[pick];
    let right = format!("{} {}", if en { "ONE BLOCK EVERY" } else { "UN BLOQUE CADA" }, interval_label(interval, en).to_uppercase());
    let (sx, sy, sw, sh) = s.monitor(10.0, top, W - 20.0, bottom - top, if en { "SATOSHI'S WORKSHOP · THE PACE" } else { "TALLER DE SATOSHI · EL RITMO" }, &right, CYAN, (now / 600) % 2 == 0);
    let x = sx + 6.0;
    let w = sw - 12.0;
    let end = sy + sh - 6.0;
    let mut y = sy + 8.0;
    // The four intervals.
    let bw = (w - 18.0) / 4.0;
    for (i, secs) in TEMPO_INTERVALS.iter().enumerate() {
        let bx = x + i as f32 * (bw + 6.0);
        let on = i == pick;
        let tried = g.s.tempo_tried.contains(&(i as u8));
        if on {
            s.rect(bx, y + 3.0, bw, 50.0, 8.0, &mix(CYAN, "#000000", 0.7));
        }
        let fill = if on { mix(CYAN, "#0B1019", 0.8) } else { BG2.to_string() };
        s.rect(bx, y, bw, 50.0, 8.0, &fill);
        s.stroke_rect(bx + 0.5, y + 0.5, bw - 1.0, 49.0, 8.0, if on { 1.8 } else { 1.0 }, if on { CYAN } else if tried { "#2D4060" } else { AMBER });
        s.text_w(bx + bw / 2.0, y + 30.0, 22.0, 9, if on { TEXT } else { SOFT }, &interval_label(*secs, en), bw - 8.0);
        if tried {
            s.icon(Icon::Check, bx + bw - 11.0, y + 11.0, 8.0, if on { CYAN } else { GREEN });
        } else {
            s.text(bx + bw / 2.0, y + 44.0, 7.5, 4, AMBER, if en { "TRY" } else { "PROBAR" });
        }
        s.hit_named(bx, y, bw, 50.0, &format!("tempo:{i}"), &interval_label(*secs, en));
    }
    y += 60.0;
    // The three computers of the experiment.
    net_nodes(g, s, x, y, w);
    y += 84.0;
    // What the network has measured so far, and what a payment has to wait.
    let decided = g.net.stale + g.net.kept;
    let p = g.net.stale_ratio();
    let wait = 6.0 * interval;
    let tw = (w - 6.0) / 2.0;
    let lost_col = if decided < 20 { DIM } else if p > 0.2 { RED } else if p > 0.05 { "#E0A070" } else { GREEN };
    s.rect(x, y, tw, 58.0, 6.0, "#0B0F18");
    s.text_w(x + 8.0, y + 16.0, 8.0, 2, RED, if en { "WORK THROWN AWAY" } else { "TRABAJO TIRADO" }, tw - 16.0);
    let lost_txt = if decided < 20 { (if en { "measuring…" } else { "midiendo…" }).to_string() } else { format!("{:.1} %", p * 100.0).replace('.', if en { "." } else { "," }) };
    s.text_w(x + 8.0, y + 37.0, 17.0, 10, lost_col, &lost_txt, tw - 16.0);
    s.seg_bar(x + 8.0, y + 41.0, tw - 16.0, 5.0, p as f32, 18, lost_col);
    s.text_w(x + 8.0, y + 55.0, 7.0, 2, DIM, &format!("{} {} {}", fmt_int(g.s.tempo_lost, en), if en { "LOST OF" } else { "PERDIDOS DE" }, fmt_int(g.s.tempo_seen, en)), tw - 16.0);
    let wx = x + tw + 6.0;
    s.rect(wx, y, tw, 58.0, 6.0, "#0B0F18");
    s.text_w(wx + 8.0, y + 16.0, 8.0, 2, AMBER, if en { "WAIT FOR 6 BLOCKS" } else { "ESPERA DE 6 BLOQUES" }, tw - 16.0);
    s.text_w(wx + 8.0, y + 37.0, 17.0, 10, if wait > 7200.0 { RED } else if wait > 600.0 { AMBER } else { GREEN }, &fmt_duration(wait, en), tw - 16.0);
    let t = ((wait.ln() - 60f64.ln()) / (21_600f64.ln() - 60f64.ln())).clamp(0.02, 1.0);
    s.seg_bar(wx + 8.0, y + 41.0, tw - 16.0, 5.0, t as f32, 18, if wait > 7200.0 { RED } else { AMBER });
    s.text_w(wx + 8.0, y + 55.0, 7.0, 2, DIM, if en { "ON TOP OF A PAYMENT" } else { "ENCIMA DE UN PAGO" }, tw - 16.0);
    y += 64.0;
    if y + 30.0 <= end {
        s.text(x + 2.0, y + 9.0, 8.5, 2, DIM, if en { "BLOCKS AT THIS PACE · RED = THROWN AWAY" } else { "BLOQUES A ESTE RITMO · ROJO = SE TIRA" });
        stream(g, s, x, y + 14.0, w);
        y += 38.0;
    }
    let verdict = match pick {
        0 => L { es: "Rapidísimo, pero más de un tercio de los bloques se tira: los nodos pasan el rato en cadenas distintas, y gana quien tiene mejor conexión.", en: "Very fast, but over a third of the blocks are thrown away: the nodes spend their time on different chains, and whoever has the best connection wins." },
        1 => L { es: "Mejor, aunque uno de cada nueve bloques se sigue tirando. Mucho trabajo que no protege nada.", en: "Better, though one block in nine is still thrown away. A lot of work that protects nothing." },
        2 => L { es: "Se pierde cerca de un bloque de cada cien y un pago queda enterrado bajo seis bloques en una hora. Un punto medio prudente.", en: "About one block in a hundred is lost and a payment is buried under six blocks within an hour. A prudent middle ground." },
        _ => L { es: "Segurísimo, pero nadie espera seis horas para dar un pago por firme.", en: "Very safe, but nobody waits six hours to call a payment final." },
    };
    if y + 30.0 <= end {
        y = s.para(x + 2.0, y + 12.0, 11.0, 14.5, 52, 99, TEXT, verdict.get(en)) + 4.0;
    }
    if y + 24.0 <= end {
        let note = if g.s.tempo_tried.len() >= TEMPO_INTERVALS.len() && !g.has("tenmin") {
            g.t("Ya los has visto todos: fija el objetivo en Investigar.", "You have seen them all: set the target in Research.")
        } else if en {
            format!("Three real nodes; a block needs {:.0} s to cross the world. The figure is measured, not calculated.", TEMPO_DELAY_S)
        } else {
            format!("Tres nodos reales; un bloque tarda {:.0} s en cruzar el mundo. La cifra es medida, no calculada.", TEMPO_DELAY_S)
        };
        s.para(x + 2.0, y + 10.0, 10.0, 14.0, 56, 99, if g.s.tempo_tried.len() >= TEMPO_INTERVALS.len() && !g.has("tenmin") { GREEN } else { DIM }, &note);
    }
    scanlines(s, sx, sy, sw, sh);
}
