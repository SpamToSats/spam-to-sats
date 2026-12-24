//! Milestone cards: an animated scene, the explanation with the real block's
//! figures, then one question.

use crate::data::*;
use crate::draw::*;
use crate::fx::{ease_out, ease_out_back, hash01};
use crate::game::*;

pub fn modal(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let Some((idx, review)) = g.ms_current() else { return };
    let m = &MILESTONES[idx];
    let en = g.en();
    let ms = (now - g.ms_at).max(0);
    s.rect(0.0, 0.0, W, h, 0.0, "#F0050709");
    let x = 14.0;
    let w = W - 28.0;
    let y = 46.0;
    let ph = h - 92.0;
    s.rect(x, y, w, ph, 12.0, "#0D1522");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, ph - 1.0, 12.0, 1.5, PURPLE);
    s.text(x + 16.0, y + 24.0, 9.5, 2, PURPLE, &format!("{} · {} #{} · {}", if m.curio { if en { "CURIOSITY" } else { "CURIOSIDAD" } } else if en { "MILESTONE" } else { "HITO" }, if en { "BLOCK" } else { "BLOQUE" }, fmt_int(m.height, en), m.date.get(en)));
    s.text_w(x + 16.0, y + 50.0, 20.0, 1, TEXT, m.title.get(en), w - 32.0);
    let by = y + ph - 62.0;
    match g.ms_phase {
        0 => {
            // Scene.
            let sh = (ph * 0.33).clamp(130.0, 250.0);
            let sy = y + 64.0;
            s.rect(x + 12.0, sy, w - 24.0, sh, 8.0, "#070B12");
            s.stroke_rect(x + 12.5, sy + 0.5, w - 25.0, sh - 1.0, 8.0, 1.0, "#1D2A40");
            s.clip(x + 12.0, sy, w - 24.0, sh);
            scene(s, m.scene, x + 12.0, sy, w - 24.0, sh, ms, now, g.p.reduced, en);
            s.pop();
            crate::ui::scanlines(s, x + 12.0, sy, w - 24.0, sh);
            // Explanation.
            let mut yy = sy + sh + 24.0;
            let room = ((by - 130.0 - yy) / 19.5).floor().max(4.0) as usize;
            yy = s.para(x + 16.0, yy, 13.5, 19.5, 46, room, TEXT, m.text.get(en));
            // Real block figures with a picture of the block.
            let fy = (yy + 2.0).min(by - 122.0);
            s.rect(x + 12.0, fy, w - 24.0, 112.0, 8.0, "#0A111C");
            block_picture(s, x + 20.0, fy + 9.0, 92.0, 56.0, m, ms);
            let tx = x + 124.0;
            s.text(tx, fy + 18.0, 8.5, 2, CYAN, if en { "THE REAL BLOCK" } else { "EL BLOQUE REAL" });
            let tw = w - 24.0 - 120.0;
            s.text_w(tx, fy + 34.0, 10.5, 2, TEXT, &format!("{} {}", fmt_int(u64::from(m.txs), en), if m.txs == 1 { if en { "transaction (only the reward)" } else { "transacción (solo la recompensa)" } } else if en { "transactions" } else { "transacciones" }), tw);
            s.text_w(tx, fy + 49.0, 10.5, 2, SOFT, &format!("{} · {} {}", size_label(m.size, en), if en { "fees" } else { "comisiones" }, fmt_btc(m.fees, en)), tw);
            s.text_w(tx, fy + 64.0, 10.5, 2, SOFT, &format!("{} {}", if en { "mined by" } else { "minado por" }, if m.miner == "?" { if en { "an unknown miner" } else { "un minero desconocido" } } else { m.miner }), tw);
            // Open the real block or transaction in the phone's browser.
            let ly = fy + 78.0;
            let lw = w - 24.0 - 16.0;
            match (block_url(m.id), tx_url(m.id)) {
                (Some(b), Some(t)) => {
                    s.button(x + 20.0, ly, lw / 2.0 - 3.0, 26.0, if en { "Block ↗" } else { "Bloque ↗" }, &format!("url:{b}"), Btn::Plain);
                    s.button(x + 20.0 + lw / 2.0 + 3.0, ly, lw / 2.0 - 3.0, 26.0, if en { "Transaction ↗" } else { "Transacción ↗" }, &format!("url:{t}"), Btn::Plain);
                }
                (Some(b), None) => s.button(x + 20.0, ly, lw, 26.0, if en { "See the block on mempool.space ↗" } else { "Ver el bloque en mempool.space ↗" }, &format!("url:{b}"), Btn::Plain),
                _ => {}
            }
            s.text_w(x + w - 20.0, fy + 18.0, 7.5, 7, DIM, "mempool.space", 90.0);
            if review {
                s.button(x + 16.0, by, w - 32.0, 46.0, if en { "Close" } else { "Cerrar" }, "ms:close", Btn::Plain);
            } else {
                s.button(x + 16.0, by, w - 32.0, 46.0, &format!("{} · +{:.0} % {}", if en { "Question" } else { "Pregunta" }, m.bonus() * 100.0, if en { "hash rate if you get it right" } else { "de potencia si aciertas" }), "ms:next", Btn::Hot);
            }
        }
        1 => {
            let mut yy = y + 96.0;
            s.text(x + 16.0, yy - 14.0, 9.5, 2, AMBER, if en { "ONE TRY" } else { "UN SOLO INTENTO" });
            yy = s.para(x + 16.0, yy + 12.0, 16.0, 22.0, 38, 4, TEXT, m.q.get(en)) + 14.0;
            for (i, o) in m.options.iter().enumerate() {
                let lines = wrap(o.get(en), 40);
                let bh = if lines.len() > 1 { 58.0 } else { 46.0 };
                s.rect(x + 16.0, yy, w - 32.0, bh, 8.0, PANEL2);
                s.stroke_rect(x + 16.5, yy + 0.5, w - 33.0, bh - 1.0, 8.0, 1.0, "#32466A");
                s.rect(x + 26.0, yy + bh / 2.0 - 11.0, 22.0, 22.0, 5.0, AMBER_D);
                s.text(x + 37.0, yy + bh / 2.0 + 5.0, 13.0, 8, AMBER, ["A", "B", "C"][i]);
                for (k, l) in lines.iter().take(2).enumerate() {
                    let ly = yy + bh / 2.0 + 5.0 + (k as f32 - (lines.len().min(2) as f32 - 1.0) / 2.0) * 16.0;
                    s.text_w(x + 58.0, ly, 13.0, 1, TEXT, l, w - 84.0);
                }
                s.hit_named(x + 16.0, yy, w - 32.0, bh, &format!("ms:a:{i}"), &format!("{}. {}", ["A", "B", "C"][i], o.get(en)));
                yy += bh + 10.0;
            }
        }
        _ => {
            let right = g.ms_choice == Some(m.answer);
            let k = if g.p.reduced { 1.0 } else { ease_out_back((ms as f32 / 350.0).min(1.0)) };
            let cy = y + 104.0;
            let col = if right { GREEN } else { RED };
            s.push(W / 2.0, cy, 0.0, k.max(0.01));
            s.dot(0.0, 0.0, 36.0, &alpha(col, 0.15));
            s.ring(0.0, 0.0, 36.0, 3.0, col);
            s.icon(if right { Icon::Check } else { Icon::Cross }, 0.0, 0.0, 36.0, col);
            s.pop();
            if right && !g.p.reduced {
                for i in 0..18u32 {
                    let a = i as f32 / 18.0 * std::f32::consts::TAU;
                    let d = 42.0 + ease_out((ms as f32 / 900.0).min(1.0)) * 66.0;
                    s.dot(W / 2.0 + a.cos() * d, cy + a.sin() * d, 3.0, &alpha(GREEN, (1.0 - ms as f32 / 900.0).max(0.0)));
                }
            }
            let head = if right { if en { "Correct!" } else { "¡Correcto!" } } else if en { "Not this time" } else { "Esta vez no" };
            s.text(W / 2.0, cy + 62.0, 22.0, 3, col, head);
            let mut yy = cy + 86.0;
            if right && !review {
                s.rect(x + 40.0, yy, w - 80.0, 50.0, 8.0, GREEN_D);
                s.stroke_rect(x + 40.5, yy + 0.5, w - 81.0, 49.0, 8.0, 1.0, GREEN);
                s.text(W / 2.0, yy + 22.0, 26.0, 9, GREEN, &format!("+{:.0} % HASH", m.bonus() * 100.0));
                s.text_w(W / 2.0, yy + 40.0, 9.5, 4, SOFT, &format!("{} · {} +{:.0} %", if en { "permanent" } else { "permanente" }, if en { "total from milestones" } else { "total por hitos" }, g.ms_bonus_total() * 100.0), w - 96.0);
                yy += 66.0;
            }
            s.text(x + 16.0, yy + 6.0, 9.5, 2, CYAN, if en { "THE ANSWER" } else { "LA RESPUESTA" });
            let explain_y = s.para(x + 16.0, yy + 26.0, 13.5, 19.0, 44, 3, TEXT, m.options[m.answer as usize].get(en)) + 6.0;
            let max_lines = ((by - 12.0 - explain_y) / 17.0).floor().max(4.0) as usize;
            s.para(x + 16.0, explain_y, 12.0, 17.0, 50, max_lines, SOFT, m.explain.get(en));
            s.button(x + 16.0, by, w - 32.0, 46.0, if en { "Back to mining" } else { "Seguir minando" }, "ms:close", if right { Btn::Go } else { Btn::Plain });
        }
    }
}

fn size_label(bytes: u32, en: bool) -> String {
    let s = if bytes >= 1_000_000 { format!("{:.2} MB", f64::from(bytes) / 1e6) } else if bytes >= 1000 { format!("{:.1} kB", f64::from(bytes) / 1e3) } else { format!("{bytes} B") };
    if en { s } else { s.replace('.', ",") }
}

/// A small picture of the block: one square per transaction (or per group of
/// transactions in big blocks). The first square is the miner's reward.
fn block_picture(s: &mut Scene, x: f32, y: f32, w: f32, h: f32, m: &Milestone, ms: i64) {
    s.rect(x, y, w, h, 4.0, "#05080D");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 4.0, 1.0, "#24334B");
    let n = m.txs.min(240) as usize;
    if n <= 4 {
        // Tiny early blocks: draw transactions to scale by size.
        if n <= 1 {
            s.rect(x + 5.0, y + 5.0, (w - 10.0) * 0.22, h - 10.0, 2.0, AMBER);
            return;
        }
        // Two transactions: the miner's reward and the famous one.
        let cw = (w - 12.0) * 0.22;
        s.rect(x + 5.0, y + 5.0, cw, h - 10.0, 2.0, AMBER);
        s.rect(x + 8.0 + cw, y + 5.0, w - 13.0 - cw, h - 10.0, 2.0, PURPLE);
        s.text(x + 5.0 + cw / 2.0, y + h / 2.0 + 3.0, 7.0, 8, INK, "R");
        s.text(x + 8.0 + cw + (w - 13.0 - cw) / 2.0, y + h / 2.0 + 3.0, 8.0, 8, INK, "TX");
        return;
    }
    let cols = ((n as f32 * w / h).sqrt().ceil() as usize).max(1);
    let rows = n.div_ceil(cols);
    let cell = ((w - 8.0) / cols as f32).min((h - 8.0) / rows as f32);
    let shown = ((ms as f32 / 900.0).min(1.0) * n as f32) as usize;
    for i in 0..n.min(shown.max(1)) {
        let cx = x + 4.0 + (i % cols) as f32 * cell;
        let cy = y + 4.0 + (i / cols) as f32 * cell;
        let r = hash01(i as u32 * 31 + m.height as u32);
        let col = if i == 0 { AMBER } else if r > 0.85 { "#7AD0A0" } else if r > 0.5 { "#3C6FA8" } else { "#2A4670" };
        s.rect(cx, cy, (cell - 1.0).max(1.0), (cell - 1.0).max(1.0), 0.8, col);
    }
}

fn coin(s: &mut Scene, x: f32, y: f32, r: f32, label: &str, a: f32) {
    s.dot(x, y, r, &alpha("#F7931A", a));
    s.ring(x, y, r * 0.84, 1.2, &alpha("#FFC46B", a));
    s.text_w(x, y + r * 0.26, (r * 0.74).max(8.0), 9, &alpha("#FFFFFF", a), label, r * 1.7);
}

#[allow(clippy::too_many_arguments)]
fn scene(s: &mut Scene, kind: MsScene, x: f32, y: f32, w: f32, h: f32, ms: i64, now: i64, reduced: bool, en: bool) {
    let t2 = |es: &'static str, e: &'static str| if en { e } else { es };
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let t = if reduced { 4.0 } else { ms as f32 / 1000.0 };
    let cyc = if reduced { 1.0 } else { ((ms % 5200) as f32 / 4000.0).min(1.0) };
    match kind {
        MsScene::Utxo => {
            // One 50 BTC coin is consumed; two new coins come out.
            let k = ease_out(((cyc - 0.25) / 0.5).clamp(0.0, 1.0));
            s.text(x + 44.0, y + 20.0, 9.0, 4, SOFT, "SATOSHI");
            coin(s, x + 44.0, cy, 26.0, "50", 1.0 - k * 0.85);
            if k > 0.0 && k < 1.0 {
                s.icon(Icon::Cross, x + 44.0, cy, 30.0, &alpha(RED, k));
            }
            s.rect(cx - 30.0, cy - 30.0, 60.0, 60.0, 8.0, "#101A2A");
            s.stroke_rect(cx - 30.0, cy - 30.0, 60.0, 60.0, 8.0, 1.2, CYAN);
            s.text(cx, cy - 4.0, 10.0, 4, CYAN, "TX");
            s.text(cx, cy + 12.0, 8.0, 4, SOFT, t2("bloque 170", "block 170"));
            s.line(x + 74.0, cy, cx - 32.0, cy, 2.0, &alpha(AMBER, 0.8));
            let ox = cx + 34.0 + (w / 2.0 - 84.0) * k;
            s.line(cx + 32.0, cy, ox - 18.0, cy - 30.0 * k, 2.0, &alpha(GREEN, k));
            s.line(cx + 32.0, cy, ox - 22.0, cy + 30.0 * k, 2.0, &alpha(AMBER, k));
            coin(s, ox, cy - 34.0 * k, 17.0, "10", k);
            coin(s, ox, cy + 34.0 * k, 22.0, "40", k);
            s.text(ox, cy - 34.0 * k - 24.0, 9.0, 4, &alpha(GREEN, k), "HAL");
            s.text(ox, cy + 34.0 * k + 36.0, 9.0, 4, &alpha(AMBER, k), t2("cambio", "change"));
        }
        MsScene::Pizza => {
            // Many small coins merge into one payment.
            let k = ease_out(cyc);
            for i in 0..26u32 {
                let sx = x + 14.0 + hash01(i * 7) * 70.0;
                let sy = y + 16.0 + hash01(i * 13 + 1) * (h - 32.0);
                let px = sx + (cx - 10.0 - sx) * k;
                let py = sy + (cy - sy) * k;
                s.dot(px, py, 4.5, &alpha("#F7931A", 1.0 - k * 0.7));
            }
            coin(s, cx - 10.0, cy, 14.0 + 16.0 * k, "10k", k);
            s.line(cx + 26.0, cy, x + w - 78.0, cy, 2.0, &alpha(GREEN, k));
            // Pizza.
            let px = x + w - 46.0;
            s.dot(px, cy, 30.0, "#C98B3A");
            s.dot(px, cy, 25.0, "#E8B24A");
            for i in 0..7u32 {
                let a = i as f32 * 0.9 + 0.3;
                s.dot(px + a.cos() * 14.0 * hash01(i + 3).max(0.4), cy + a.sin() * 14.0 * hash01(i + 9).max(0.4), 4.0, "#B23A2E");
            }
            for i in 0..4 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                s.line(px - a.cos() * 25.0, cy - a.sin() * 25.0, px + a.cos() * 25.0, cy + a.sin() * 25.0, 1.0, "#C98B3A");
            }
            s.text(x + 48.0, y + h - 8.0, 8.5, 4, SOFT, t2("131 entradas", "131 inputs"));
            s.text(cx - 10.0, y + h - 8.0, 8.5, 4, AMBER, t2("1 salida", "1 output"));
        }
        MsScene::Script => {
            // A script is hashed into a short address; the spender reveals it.
            let k = ease_out(((cyc - 0.2) / 0.5).clamp(0.0, 1.0));
            s.frame(x + 12.0, y + 14.0, 124.0, h - 28.0, CYAN);
            s.text(x + 22.0, y + 32.0, 8.5, 2, CYAN, "SCRIPT");
            for (i, l) in [t2("2 de 3 firmas:", "2 of 3 signatures:"), t2("  clave A", "  key A"), t2("  clave B", "  key B"), t2("  clave C", "  key C")].iter().enumerate() {
                s.text(x + 22.0, y + 50.0 + i as f32 * 15.0, 9.5, 2, TEXT, l);
            }
            s.text(cx + 8.0, cy - 8.0, 9.0, 4, AMBER, "HASH");
            s.line(x + 140.0, cy, x + 140.0 + (w - 280.0).max(30.0) * k + 20.0, cy, 2.0, AMBER);
            s.rect(x + w - 122.0, cy - 22.0, 110.0, 44.0, 8.0, &alpha(AMBER_D, k));
            s.stroke_rect(x + w - 122.0, cy - 22.0, 110.0, 44.0, 8.0, 1.2, &alpha(AMBER, k));
            s.text_w(x + w - 67.0, cy + 7.0, 20.0, 9, &alpha(AMBER, k), "3J98t1Wp…", 96.0);
            s.text(x + w - 67.0, cy + 38.0, 8.5, 4, &alpha(SOFT, k), t2("dirección P2SH", "P2SH address"));
        }
        MsScene::Timelock => {
            // A locked coin and a row of blocks counting down.
            let n = 12usize;
            let done = ((cyc * n as f32) as usize).min(n);
            let open = done >= n;
            coin(s, x + 46.0, cy - 6.0, 26.0, "B", 1.0);
            s.icon(if open { Icon::Check } else { Icon::Lock }, x + 46.0, cy + 36.0, 18.0, if open { GREEN } else { RED });
            for i in 0..n {
                let bx = x + 92.0 + i as f32 * ((w - 108.0) / n as f32);
                s.rect(bx, cy - 12.0, (w - 108.0) / n as f32 - 3.0, 24.0, 3.0, if i < done { CYAN } else { "#18243A" });
            }
            s.text(x + 92.0 + (w - 108.0) / 2.0, cy + 34.0, 9.5, 4, if open { GREEN } else { SOFT }, &format!("{} / 144 {}", (done * 12).min(144), t2("bloques", "blocks")));
            s.text(x + 92.0 + (w - 108.0) / 2.0, cy - 24.0, 8.5, 4, DIM, "OP_CHECKSEQUENCEVERIFY");
        }
        MsScene::Segwit => {
            // Signatures move to the witness and weigh less: more fits.
            let k = ease_out(((cyc - 0.2) / 0.5).clamp(0.0, 1.0));
            let bw = (w - 44.0) / 2.0;
            for (j, label) in ["1 MB", t2("4M peso", "4M weight")].iter().enumerate() {
                let bx = x + 14.0 + j as f32 * (bw + 16.0);
                s.stroke_rect(bx, y + 22.0, bw, h - 36.0, 6.0, 1.5, if j == 0 { DIM } else { AMBER });
                s.text(bx + bw / 2.0, y + 16.0, 8.5, 4, if j == 0 { SOFT } else { AMBER }, label);
                let count = if j == 0 { 12 } else { 12 + (9.0 * k) as usize };
                for i in 0..count {
                    let col = i % 4;
                    let row = i / 4;
                    let tx = bx + 6.0 + col as f32 * ((bw - 12.0) / 4.0);
                    let ty = y + h - 22.0 - row as f32 * 15.0;
                    let tw = (bw - 12.0) / 4.0 - 3.0;
                    s.rect(tx, ty - 10.0, tw * if j == 0 { 1.0 } else { 0.62 }, 10.0, 2.0, CYAN);
                    s.rect(tx + tw * 0.62, ty - 10.0, tw * 0.38, 10.0, 2.0, if j == 0 { "#B892FF" } else { "#4B3D70" });
                }
            }
            let _ = cx;
        }
        MsScene::Taproot => {
            // A tree of scripts under one key; only the used branch is revealed.
            let k = ((cyc - 0.4) / 0.4).clamp(0.0, 1.0);
            s.dot(cx, y + 26.0, 13.0, AMBER);
            s.text(cx, y + 30.0, 9.0, 8, INK, "K");
            let pts = [(cx - 70.0, y + 76.0), (cx + 70.0, y + 76.0)];
            let leaves = [(cx - 104.0, cy + 44.0), (cx - 36.0, cy + 44.0), (cx + 36.0, cy + 44.0), (cx + 104.0, cy + 44.0)];
            for (i, p) in pts.iter().enumerate() {
                let used = i == 1;
                let lc = if used { alpha(GREEN, 0.4 + 0.6 * k) } else { "#2B3D58".to_string() };
                s.line(cx, y + 38.0, p.0, p.1, 2.0, &lc);
                s.dot(p.0, p.1, 6.0, if used { GREEN } else { "#2B3D58" });
            }
            for (i, l) in leaves.iter().enumerate() {
                let used = i == 2;
                let p = pts[i / 2];
                let a = if used { 1.0 } else { 1.0 - 0.75 * k };
                s.line(p.0, p.1, l.0, l.1 - 12.0, 2.0, &alpha(if used { GREEN } else { "#3C5170" }, a));
                s.rect(l.0 - 24.0, l.1 - 12.0, 48.0, 24.0, 4.0, &alpha(if used { GREEN_D } else { "#162238" }, a));
                s.stroke_rect(l.0 - 24.0, l.1 - 12.0, 48.0, 24.0, 4.0, 1.0, &alpha(if used { GREEN } else { "#3C5170" }, a));
                s.text(l.0, l.1 + 4.0, 8.5, 4, &alpha(if used { GREEN } else { SOFT }, a), if used { "script C" } else { t2("oculto", "hidden") });
            }
            let _ = t;
        }
        MsScene::Inscription => {
            // Pixels of an image being written into the witness of a block.
            let cols = 12usize;
            let rows = 9usize;
            let cell = ((h - 30.0) / rows as f32).min(11.0);
            let ox = x + 22.0;
            let oy = y + 16.0;
            let shown = (cyc * (cols * rows) as f32) as usize;
            for i in 0..(cols * rows).min(shown.max(1)) {
                let (c, r) = (i % cols, i / cols);
                let dx = c as f32 - 5.5;
                let dy = r as f32 - 4.0;
                let skull = dx * dx / 26.0 + dy * dy / 16.0 < 1.0 && !((r == 3) && (c == 4 || c == 7)) && !(r >= 7 && c % 2 == 0);
                s.rect(ox + c as f32 * cell, oy + r as f32 * cell, cell - 1.0, cell - 1.0, 1.0, if skull { "#E8EEF8" } else { "#141C2A" });
            }
            s.line(ox + cols as f32 * cell + 8.0, cy, x + w - 104.0, cy, 2.0, PURPLE);
            s.rect(x + w - 100.0, cy - 34.0, 88.0, 68.0, 6.0, "#171230");
            s.stroke_rect(x + w - 100.0, cy - 34.0, 88.0, 68.0, 6.0, 1.2, PURPLE);
            s.text(x + w - 56.0, cy - 14.0, 8.5, 4, PURPLE, t2("TESTIGO", "WITNESS"));
            s.text(x + w - 56.0, cy + 6.0, 20.0, 9, TEXT, "sat #…");
            s.text(x + w - 56.0, cy + 24.0, 8.0, 4, SOFT, t2("inscripción 0", "inscription 0"));
        }
        MsScene::Address => {
            // A long public key is hashed into a short address.
            let k = ease_out(((cyc - 0.15) / 0.45).clamp(0.0, 1.0));
            s.text(x + 14.0, y + 20.0, 8.5, 2, SOFT, t2("CLAVE PÚBLICA (65 bytes)", "PUBLIC KEY (65 bytes)"));
            s.text_w(x + 14.0, y + 36.0, 9.0, 2, DIM, "04ae1a62fe09c5f51b13905f07f06b99a2f7159b2225f374cd378d71302fa28414", w - 28.0);
            s.text_w(x + 14.0, y + 49.0, 9.0, 2, DIM, "e7aab37397f554a7df5f142c21c1b7303b8a0626f1baded5c72a704f7e6cd84c", w - 28.0);
            s.text(cx, y + 70.0, 9.0, 4, &alpha(AMBER, k), "SHA-256 + RIPEMD-160 ▼");
            s.rect(cx - 150.0, y + 78.0, 300.0, 30.0, 6.0, &alpha(AMBER_D, k));
            s.stroke_rect(cx - 150.0, y + 78.0, 300.0, 30.0, 6.0, 1.2, &alpha(AMBER, k));
            s.text_w(cx, y + 98.0, 13.0, 8, &alpha(AMBER, k), "12higDjoCCNXSA95xZMWUdPvXNmkAduhWv", 284.0);
            // Formats by year.
            let chips = [("1…", "2009", AMBER), ("3…", "2012", CYAN), ("bc1q…", "2017", GREEN), ("bc1p…", "2021", PURPLE)];
            let cw = (w - 28.0 - 18.0) / 4.0;
            let top = (y + 122.0).min(y + h - 46.0);
            for (i, (pre, year, col)) in chips.iter().enumerate() {
                let a = if reduced { 1.0 } else { ((cyc - 0.5 - i as f32 * 0.1) / 0.15).clamp(0.0, 1.0) };
                let bx = x + 14.0 + i as f32 * (cw + 6.0);
                s.rect(bx, top, cw, 40.0, 6.0, &alpha("#101A2A", a));
                s.stroke_rect(bx, top, cw, 40.0, 6.0, 1.0, &alpha(col, a));
                s.text_w(bx + cw / 2.0, top + 19.0, 16.0, 9, &alpha(col, a), pre, cw - 6.0);
                s.text(bx + cw / 2.0, top + 34.0, 8.0, 4, &alpha(SOFT, a), year);
            }
        }
        MsScene::Exchange => {
            // Coins queue at a counter whose shutter comes down.
            let k = ease_out(cyc);
            let (bw, bh) = (120.0, 84.0);
            s.rect(cx - bw / 2.0, cy - bh / 2.0, bw, bh, 6.0, "#141C2C");
            s.stroke_rect(cx - bw / 2.0 + 0.5, cy - bh / 2.0 + 0.5, bw - 1.0, bh - 1.0, 6.0, 1.5, "#3C5170");
            s.text(cx, cy - bh / 2.0 + 16.0, 9.5, 4, SOFT, "MT. GOX");
            s.rect(cx - 40.0, cy - 14.0, 80.0, 44.0, 3.0, "#0B121E");
            s.rect(cx - 40.0, cy - 14.0, 80.0, 44.0 * k, 3.0, &alpha(RED, 0.75));
            for i in 0..4 {
                s.line(cx - 40.0, cy - 14.0 + 44.0 * k * (i as f32 + 1.0) / 4.0, cx + 40.0, cy - 14.0 + 44.0 * k * (i as f32 + 1.0) / 4.0, 1.0, &alpha("#000000", 0.35));
            }
            for i in 0..5u32 {
                coin(s, x + 22.0 + i as f32 * 20.0, cy + 18.0 + hash01(i * 5) * 6.0, 8.0, "", 0.9 - 0.12 * i as f32);
            }
            if k > 0.9 {
                s.text(cx, cy + 12.0, 10.0, 4, "#FFFFFF", t2("CERRADO", "CLOSED"));
            }
            s.text(x + w - 60.0, cy - 8.0, 20.0, 9, &alpha(RED, k), "850k");
            s.text(x + w - 60.0, cy + 10.0, 8.5, 4, &alpha(RED, k), t2("BTC QUE FALTAN", "BTC MISSING"));
        }
        MsScene::Token => {
            // A bitcoin transaction with a green token tucked into its outputs.
            let k = ease_out(cyc);
            let (tw, th) = (150.0, 76.0);
            s.rect(cx - tw / 2.0, cy - th / 2.0, tw, th, 6.0, "#141C2C");
            s.stroke_rect(cx - tw / 2.0 + 0.5, cy - th / 2.0 + 0.5, tw - 1.0, th - 1.0, 6.0, 1.5, "#F7931A");
            s.text(cx - tw / 2.0 + 8.0, cy - th / 2.0 + 14.0, 8.5, 2, "#F7931A", t2("TRANSACCIÓN DE BITCOIN", "BITCOIN TRANSACTION"));
            for i in 0..3 {
                let oy = cy - 12.0 + i as f32 * 17.0;
                s.rect(cx - tw / 2.0 + 10.0, oy, tw - 20.0, 12.0, 2.0, "#0B121E");
                s.text(cx - tw / 2.0 + 14.0, oy + 9.0, 7.5, 2, DIM, if i == 0 { t2("salida normal", "ordinary output") } else { t2("salida multifirma", "multisig output") });
                if i > 0 {
                    s.rect(cx + tw / 2.0 - 14.0 - 54.0 * k, oy + 2.0, 54.0 * k, 8.0, 2.0, &alpha(GREEN, 0.8));
                }
            }
            s.dot(x + w - 34.0, cy, 20.0, &alpha("#26A17B", k));
            s.text_w(x + w - 34.0, cy + 5.0, 12.0, 9, &alpha("#FFFFFF", k), "USDT", 34.0);
            s.text(x + 38.0, cy + 4.0, 9.0, 4, SOFT, "OMNI #31");
        }
        MsScene::Swap => {
            // Two chains, one secret: revealing it on one pays on the other.
            let k = ease_out(cyc);
            for (row, col, name) in [(-1.0f32, "#F7931A", "BITCOIN"), (1.0, "#8CA0C0", "LITECOIN")] {
                let yy = cy + row * 30.0;
                for i in 0..5 {
                    let bx = x + 20.0 + i as f32 * 30.0;
                    s.rect(bx, yy - 10.0, 22.0, 20.0, 3.0, "#141C2C");
                    s.stroke_rect(bx + 0.5, yy - 9.5, 21.0, 19.0, 3.0, 1.0, col);
                    if i < 4 {
                        s.line(bx + 22.0, yy, bx + 30.0, yy, 1.5, &alpha(col, 0.6));
                    }
                }
                s.text(x + w - 46.0, yy + 4.0, 9.0, 4, col, name);
            }
            let bx = x + 20.0 + 3.0 * 30.0 + 11.0;
            s.line(bx, cy - 20.0, bx, cy + 20.0, 2.0, &alpha(GREEN, k));
            s.dot(bx, cy - 20.0 + 40.0 * k, 5.0, GREEN);
            s.text(bx + 34.0, cy + 4.0, 9.0, 4, &alpha(GREEN, k), t2("EL SECRETO", "THE SECRET"));
        }
        MsScene::Lock => {
            // Coins go in behind a padlock; fees fly off to the miner at once.
            let k = ease_out(cyc);
            let lx = cx - 30.0;
            s.rect(lx - 24.0, cy - 10.0, 48.0, 40.0, 6.0, "#3A2A10");
            s.stroke_rect(lx - 23.5, cy - 9.5, 47.0, 39.0, 6.0, 1.5, AMBER);
            s.arc(lx, cy - 10.0, 14.0, 180.0, 180.0, 4.0, AMBER);
            s.dot(lx, cy + 8.0, 4.0, AMBER);
            s.rect(lx - 1.5, cy + 8.0, 3.0, 10.0, 1.0, AMBER);
            for i in 0..5u32 {
                let sx = x + 16.0 + hash01(i * 7) * 30.0;
                let sy = y + 20.0 + hash01(i * 13 + 2) * (h - 40.0);
                coin(s, sx + (lx - sx) * k, sy + (cy + 8.0 - sy) * k, 7.0, "", 1.0 - k * 0.6);
            }
            s.text(lx, cy + 46.0, 8.5, 4, AMBER, t2("64.000 BLOQUES", "64,000 BLOCKS"));
            let fx = x + w - 52.0;
            s.line(lx + 26.0, cy + 4.0, fx - 26.0, cy + 4.0, 2.0, &alpha(GREEN, k));
            coin(s, fx, cy + 4.0, 12.0 + 8.0 * k, "9,5", k);
            s.text(fx, cy - 26.0, 8.5, 4, &alpha(GREEN, k), t2("AL MINERO", "TO THE MINER"));
        }
        MsScene::Attack => {
            // Public chain with the deposit against a longer secret chain.
            let grow = (cyc * 10.0) as usize;
            let bw = 24.0;
            let gap = 5.0;
            for (row, n, col, fill, label) in [(-1.0f32, (2 + grow * 2 / 3).min(8), CYAN, "#12283A", t2("PÚBLICA: con tu depósito", "PUBLIC: with your deposit")), (1.0, grow.min(10), RED, "#2A1016", t2("SECRETA: sin el depósito", "SECRET: without the deposit"))] {
                let yy = cy + row * 34.0;
                for i in 0..n {
                    let bx = x + 16.0 + i as f32 * (bw + gap);
                    s.rect(bx, yy - 12.0, bw, 24.0, 4.0, fill);
                    s.stroke_rect(bx, yy - 12.0, bw, 24.0, 4.0, 1.3, col);
                }
                s.text(x + 16.0, yy + row * 26.0 + 4.0, 8.5, 2, col, label);
            }
            if grow >= 9 {
                s.text(x + w - 16.0, cy + 6.0, 16.0, 11, RED, t2("más larga: gana", "longer: it wins"));
            }
        }
        MsScene::Figure(big, cap) => {
            // The number arrives, and stays.
            let k = ease_out(cyc);
            // (Figures are written the Spanish way; English swaps the marks.)
            let big = if en { big.replace('.', "\u{1}").replace(',', ".").replace('\u{1}', ",").replace(" %", "%") } else { big.to_string() };
            s.text_w(cx, cy + 10.0, 40.0, 9, &alpha(AMBER, 0.35 + 0.65 * k), &big, w - 24.0);
            let cap = match (cap, en) {
                ("DIFFICULTY", false) => "DIFICULTAD",
                ("OF 21 MILLION", false) => "DE 21 MILLONES",
                (c, _) => c,
            };
            s.text(cx, cy + 34.0, 9.5, 4, SOFT, cap);
            s.line(cx - 60.0 * k, cy + 44.0, cx + 60.0 * k, cy + 44.0, 2.0, AMBER);
        }
        MsScene::Fee(fee, paid) => {
            // The payment is a sliver; the fee is the tower.
            let k = ease_out(cyc);
            let base = y + h - 26.0;
            let full = h - 58.0;
            let fv: f32 = fee.replace(',', ".").parse().unwrap_or(1.0);
            let pv: f32 = paid.replace(',', ".").parse().unwrap_or(0.0);
            let top = fv.max(pv);
            s.rect(x + 50.0, base - (full * pv / top).max(2.0), 70.0, (full * pv / top).max(2.0), 3.0, CYAN);
            s.text(x + 85.0, base + 15.0, 8.5, 4, CYAN, &format!("{} {paid}", t2("pago", "payment")));
            s.rect(x + 150.0, base - full * fv / top * k, 70.0, full * fv / top * k, 3.0, RED);
            s.text(x + 185.0, base + 15.0, 8.5, 4, RED, &format!("{} {fee}", t2("comisión", "fee")));
            s.text(x + 185.0, base - full * fv / top * k - 6.0, 18.0, 9, RED, &format!("{fee} BTC"));
            let mx = x + w - 62.0;
            s.rect(mx - 30.0, cy - 26.0, 60.0, 52.0, 6.0, "#3A2A0C");
            s.stroke_rect(mx - 30.0, cy - 26.0, 60.0, 52.0, 6.0, 1.5, AMBER);
            coin(s, mx, cy - 2.0, 15.0 * (0.6 + 0.4 * k), "B", 1.0);
            s.text(mx, cy + 44.0, 8.5, 4, AMBER, t2("al minero", "to the miner"));
        }
        MsScene::LostSat => {
            let k = ease_out(((cyc - 0.3) / 0.5).clamp(0.0, 1.0));
            s.text(cx, y + 26.0, 9.0, 4, SOFT, t2("PODÍA COBRAR", "COULD CLAIM"));
            s.text(cx, y + 54.0, 30.0, 9, AMBER, "50,01000000");
            s.text(cx, y + 82.0, 9.0, 4, SOFT, t2("COBRÓ", "CLAIMED"));
            s.text(cx, y + 110.0, 30.0, 9, GREEN, "49,99999999");
            s.dot(cx + 120.0, cy + 30.0 + 40.0 * k, 5.0, &alpha("#F7931A", 1.0 - k));
            s.text(cx, y + h - 14.0, 10.0, 4, &alpha(RED, k), t2("0,01000001 BTC: nunca existirán", "0.01000001 BTC: will never exist"));
        }
        MsScene::Fork | MsScene::Split(..) => {
            let (lose, win) = if let MsScene::Split(a, b) = kind { (a, b) } else { ("0.8", "0.7") };
            let grow = (cyc * 9.0) as usize;
            let bw = 26.0;
            let gap = 6.0;
            for i in 0..2 {
                let bx = x + 16.0 + i as f32 * (bw + gap);
                s.rect(bx, cy - 13.0, bw, 26.0, 4.0, "#18243A");
                s.stroke_rect(bx, cy - 13.0, bw, 26.0, 4.0, 1.2, "#3C5170");
            }
            let fx = x + 16.0 + 2.0 * (bw + gap);
            for (row, n, col, fill, label) in [(-1.0f32, if lose == "0.8" { (1 + grow * 2 / 3).min(5) } else { (1 + grow / 5).min(2) }, RED, "#2A0E14", lose), (1.0, grow.min(8), GREEN, "#0E2219", win)] {
                let yy = cy + row * 38.0;
                s.line(fx - gap, cy, fx, yy, 2.0, col);
                for i in 0..n {
                    let bx = fx + i as f32 * (bw + gap);
                    s.rect(bx, yy - 13.0, bw, 26.0, 4.0, fill);
                    s.stroke_rect(bx, yy - 13.0, bw, 26.0, 4.0, 1.3, col);
                }
                s.text_w(x + w - 8.0, yy + 5.0, 14.0, 11, col, label, 70.0);
            }
        }
        MsScene::Unclaimed => {
            let k = ease_out(cyc);
            s.stroke_rect(cx - 110.0, cy - 40.0, 90.0, 80.0, 8.0, 1.5, AMBER);
            s.text(cx - 65.0, cy - 14.0, 9.0, 4, AMBER, "coinbase");
            s.text(cx - 65.0, cy + 16.0, 30.0, 9, RED, "0 BTC");
            s.line(cx - 16.0, cy, cx + 30.0, cy, 2.0, DIM);
            coin(s, cx + 70.0, cy, 26.0, "12,5", 1.0 - k * 0.9);
            s.icon(Icon::Cross, cx + 70.0, cy, 40.0, &alpha(RED, k));
            s.text(cx + 70.0, cy + 48.0, 9.0, 4, &alpha(RED, k), t2("nunca creados", "never created"));
        }
        MsScene::BigBlock => {
            let k = ease_out(cyc);
            let bw = w - 60.0;
            s.stroke_rect(x + 30.0, y + 24.0, bw, h - 60.0, 6.0, 1.5, AMBER);
            s.rect(x + 34.0, y + 28.0, (bw - 8.0) * 0.985 * k, h - 68.0, 3.0, PURPLE);
            for i in 0..6 {
                s.rect(x + 34.0 + (bw - 8.0) * 0.985 + 1.0, y + 28.0 + i as f32 * ((h - 68.0) / 6.0), 3.0, (h - 68.0) / 6.0 - 1.5, 0.5, CYAN);
            }
            s.text(x + 30.0 + bw / 2.0, cy + 6.0, 22.0, 9, &alpha("#FFFFFF", k), t2("1 inscripción · 3,9 MB", "1 inscription · 3.9 MB"));
            s.text(x + 30.0 + bw / 2.0, y + h - 14.0, 9.0, 4, SOFT, t2("3.992.769 / 4.000.000 unidades de peso", "3,992,769 / 4,000,000 weight units"));
        }
        MsScene::Rune => {
            // Fees towering over the freshly halved subsidy.
            let k = ease_out(cyc);
            let base = y + h - 24.0;
            let full = h - 52.0;
            s.rect(x + 40.0, base - full * (3.125 / 37.6), 60.0, full * (3.125 / 37.6), 3.0, AMBER);
            s.text(x + 70.0, base + 14.0, 8.5, 4, AMBER, t2("subsidio 3,125", "subsidy 3.125"));
            s.rect(x + 130.0, base - full * k, 60.0, full * k, 3.0, GREEN);
            s.text(x + 160.0, base + 14.0, 8.5, 4, GREEN, t2("comisiones 37,6", "fees 37.6"));
            s.text(x + 160.0, base - full * k - 6.0, 16.0, 9, GREEN, &format!("{:.1}", 37.6 * k));
            // A rune glyph.
            let rx = x + w - 62.0;
            let pulse = if reduced { 0.0 } else { ((now % 1600) as f32 / 1600.0 * std::f32::consts::TAU).sin() * 0.15 };
            s.ring(rx, cy, 36.0, 2.0, &alpha(PURPLE, 0.7 + pulse));
            s.line(rx, cy - 22.0, rx, cy + 22.0, 3.0, PURPLE);
            s.line(rx, cy - 22.0, rx + 14.0, cy - 8.0, 3.0, PURPLE);
            s.line(rx, cy - 6.0, rx + 14.0, cy + 8.0, 3.0, PURPLE);
            s.text(rx, cy + 52.0, 8.0, 4, SOFT, "OP_RETURN");
        }
    }
}

pub fn luck_modal(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let Some((idx, review)) = g.luck_current() else { return };
    let q = &LUCK_QUIZ[idx];
    let en = g.en();
    let ms = (now - g.luck_at).max(0);
    s.rect(0.0, 0.0, W, h, 0.0, "#F0050709");
    let x = 14.0;
    let w = W - 28.0;
    let y = 46.0;
    let ph = h - 92.0;
    s.rect(x, y, w, ph, 12.0, "#0D1522");
    s.stroke_rect(x + 0.5, y + 0.5, w - 1.0, ph - 1.0, 12.0, 1.5, AMBER);
    let seen_n = g.s.luck_done.len().min(LUCK_QUIZ.len());
    let num = if review { idx + 1 } else if g.luck_phase == 0 { (seen_n + 1).min(LUCK_QUIZ.len()) } else { seen_n.max(1) };
    s.text(
        x + 16.0,
        y + 24.0,
        9.5,
        2,
        AMBER,
        &format!(
            "{} · {num}/{}",
            if en { "UNLUCKY STREAK · RANDOMNESS" } else { "MALA RACHA · AZAR SIN MEMORIA" },
            LUCK_QUIZ.len()
        ),
    );
    s.text_w(x + 16.0, y + 50.0, 20.0, 1, TEXT, q.title.get(en), w - 32.0);
    let by = y + ph - 62.0;
    if g.luck_phase == 0 {
        let mut yy = y + 64.0;
        if !g.s.luck_reason.is_empty() && !review {
            s.rect(x + 16.0, yy, w - 32.0, 52.0, 8.0, "#0A111C");
            s.stroke_rect(x + 16.5, yy + 0.5, w - 33.0, 51.0, 8.0, 1.0, "#2E3C54");
            s.para(x + 26.0, yy + 18.0, 11.5, 16.0, 44, 2, SOFT, &g.s.luck_reason);
            yy += 64.0;
        } else {
            yy += 6.0;
        }
        s.text(
            x + 16.0,
            yy + 6.0,
            9.5,
            2,
            AMBER,
            &if review {
                (if en { "REVIEW" } else { "REPASO" }).to_string()
            } else if en {
                format!("ONE TRY · +{:.0}% PERMANENT HASH RATE IF RIGHT", LUCK_QUIZ_BONUS * 100.0)
            } else {
                format!("UN SOLO INTENTO · +{:.0} % DE POTENCIA PERMANENTE SI ACIERTAS", LUCK_QUIZ_BONUS * 100.0)
            },
        );
        yy = s.para(x + 16.0, yy + 26.0, 14.5, 20.0, 42, 6, TEXT, q.q.get(en)) + 10.0;
        let opt_heights: Vec<f32> = q
            .options
            .iter()
            .map(|o| {
                let n = wrap(o.get(en), 40).len();
                if n > 2 { 70.0 } else if n > 1 { 58.0 } else { 46.0 }
            })
            .collect();
        let total_opt_h: f32 = opt_heights.iter().sum();
        let opt_limit = if review { by - 8.0 } else { y + ph - 12.0 };
        let gap = if yy + total_opt_h + 20.0 > opt_limit {
            ((opt_limit - yy - total_opt_h) / 2.0).clamp(4.0, 10.0)
        } else {
            10.0
        };
        for (i, o) in q.options.iter().enumerate() {
            let lines = wrap(o.get(en), 40);
            let bh = opt_heights[i];
            s.rect(x + 16.0, yy, w - 32.0, bh, 8.0, PANEL2);
            s.stroke_rect(x + 16.5, yy + 0.5, w - 33.0, bh - 1.0, 8.0, 1.0, "#32466A");
            s.rect(x + 26.0, yy + bh / 2.0 - 11.0, 22.0, 22.0, 5.0, AMBER_D);
            s.text(x + 37.0, yy + bh / 2.0 + 5.0, 13.0, 8, AMBER, ["A", "B", "C"][i]);
            let take_n = lines.len().min(3);
            for (k, l) in lines.iter().take(3).enumerate() {
                let ly = yy + bh / 2.0 + 5.0 + (k as f32 - (take_n as f32 - 1.0) / 2.0) * 16.0;
                s.text_w(x + 58.0, ly, 13.0, 1, TEXT, l, w - 84.0);
            }
            s.hit_named(x + 16.0, yy, w - 32.0, bh, &format!("luck:a:{i}"), &format!("{}. {}", ["A", "B", "C"][i], o.get(en)));
            yy += bh + gap;
        }
        if review {
            s.button(x + 16.0, by, w - 32.0, 44.0, if en { "Close" } else { "Cerrar" }, "luck:close", Btn::Plain);
        }
    } else {
        let right = g.luck_choice == Some(q.answer);
        let k = if g.p.reduced { 1.0 } else { ease_out_back((ms as f32 / 350.0).min(1.0)) };
        let cy = y + 104.0;
        let col = if right { GREEN } else { RED };
        s.push(W / 2.0, cy, 0.0, k.max(0.01));
        s.dot(0.0, 0.0, 36.0, &alpha(col, 0.15));
        s.ring(0.0, 0.0, 36.0, 3.0, col);
        s.icon(if right { Icon::Check } else { Icon::Cross }, 0.0, 0.0, 36.0, col);
        s.pop();
        if right && !g.p.reduced {
            for i in 0..18u32 {
                let a = i as f32 / 18.0 * std::f32::consts::TAU;
                let d = 42.0 + ease_out((ms as f32 / 900.0).min(1.0)) * 66.0;
                s.dot(W / 2.0 + a.cos() * d, cy + a.sin() * d, 3.0, &alpha(GREEN, (1.0 - ms as f32 / 900.0).max(0.0)));
            }
        }
        let head = if right { if en { "Correct!" } else { "¡Correcto!" } } else if en { "Not this time" } else { "Esta vez no" };
        s.text(W / 2.0, cy + 62.0, 22.0, 3, col, head);
        let mut yy = cy + 86.0;
        if right && !review {
            s.rect(x + 40.0, yy, w - 80.0, 50.0, 8.0, GREEN_D);
            s.stroke_rect(x + 40.5, yy + 0.5, w - 81.0, 49.0, 8.0, 1.0, GREEN);
            s.text(W / 2.0, yy + 22.0, 26.0, 9, GREEN, &format!("+{:.0} % HASH", LUCK_QUIZ_BONUS * 100.0));
            s.text_w(
                W / 2.0,
                yy + 40.0,
                9.5,
                4,
                SOFT,
                &format!(
                    "{} · {} +{:.0} %",
                    if en { "permanent" } else { "permanente" },
                    if en { "total from randomness" } else { "total por azar" },
                    g.luck_bonus_total() * 100.0
                ),
                w - 96.0,
            );
            yy += 66.0;
        }
        s.text(x + 16.0, yy + 6.0, 9.5, 2, CYAN, if en { "THE ANSWER" } else { "LA RESPUESTA" });
        let explain_y = s.para(x + 16.0, yy + 26.0, 13.5, 19.0, 44, 3, TEXT, q.options[q.answer as usize].get(en)) + 6.0;
        let max_lines = ((by - 12.0 - explain_y) / 17.0).floor().max(4.0) as usize;
        s.para(x + 16.0, explain_y, 12.0, 17.0, 50, max_lines, SOFT, q.explain.get(en));
        s.button(x + 16.0, by, w - 32.0, 46.0, if en { "Back to mining" } else { "Seguir minando" }, "luck:close", if right { Btn::Go } else { Btn::Plain });
    }
}
