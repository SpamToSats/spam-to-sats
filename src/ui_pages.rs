//! Secondary pages. Each returns the y where its content ends (for scrolling).

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::{short_btc, HEADER_H};

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn title(s: &mut Scene, kicker: &str, t: &str) -> f32 {
    let y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, kicker);
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, t, WW - 4.0);
    y + 62.0
}
fn section(s: &mut Scene, y: f32, t: &str) -> f32 {
    s.rect(X + 2.0, y + 6.0, 3.0, 10.0, 1.0, GREEN);
    s.text(X + 11.0, y + 15.0, 9.5, 2, GREEN, t);
    s.line(X + 2.0, y + 23.0, X + WW, y + 23.0, 1.0, "#1A2840");
    y + 32.0
}
fn state_pill(s: &mut Scene, x_right: f32, y: f32, label: &str, c: &str) {
    let w = label.chars().count() as f32 * 6.2 + 14.0;
    s.rect(x_right - w, y - 11.0, w, 16.0, 8.0, &alpha(c, 0.14));
    s.text(x_right - w / 2.0, y + 0.5, 8.5, 4, c, label);
}

/// "What is this?" link under an upgrade card, with its text when unfolded.
/// Returns the extra height used.
fn info_block(g: &Game, s: &mut Scene, id: &str, x: f32, y: f32, w: f32) -> f32 {
    let Some(l) = learn(id) else { return 0.0 };
    let en = g.en();
    let open = g.info_open.as_deref() == Some(id);
    s.icon(Icon::Info, x + 8.0, y + 9.0, 11.0, CYAN);
    s.text(x + 20.0, y + 13.0, 10.5, 1, CYAN, if open { if en { "Hide" } else { "Ocultar" } } else if en { "What is this in the real world?" } else { "¿Qué es esto en la realidad?" });
    s.hit_named(x, y - 4.0, w, 24.0, &format!("info:{id}"), if open { if en { "Hide" } else { "Ocultar" } } else if en { "What is this in the real world?" } else { "¿Qué es esto en la realidad?" });
    if !open {
        return 22.0;
    }
    let lines = wrap(l.get(en), 52);
    let mut yy = y + 32.0;
    for line in &lines {
        s.text(x + 2.0, yy, 11.0, 0, TEXT, line);
        yy += 15.5;
    }
    26.0 + lines.len() as f32 * 15.5 + 4.0
}
fn info_height(g: &Game, id: &str) -> f32 {
    let Some(l) = learn(id) else { return 0.0 };
    if g.info_open.as_deref() == Some(id) { 26.0 + wrap(l.get(g.en()), 52).len() as f32 * 15.5 + 4.0 } else { 22.0 }
}

pub fn research_ready(g: &mut Game) -> bool {
    RESEARCH.iter().any(|r| r.era <= g.s.era && !g.has(r.id) && g.research_req_met(r) && g.s.wallet >= g.research_cost(r))
}
pub fn something_affordable(g: &mut Game) -> bool {
    if g.kind() != Kind::Main {
        return false;
    }
    let w = g.s.wallet;
    if g.power_on() && g.power_price().is_some_and(|p| p <= w) && g.watts_used() > g.power_cap() * 0.85 {
        return true;
    }
    if !g.autodump() && g.s.merged_bag > g.price_index() * 0.05 * 1e8 {
        return true;
    }
    // Only what the shop really sells counts.
    (0..HARDWARE.len()).any(|i| g.hw_on_sale(i) && g.hw_price(i) <= w)
}

// ---------------------------------------------------------------------------
pub fn rigs(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "WORKSHOP" } else { "TALLER" }, if en { "Rigs" } else { "Equipo" });
    if g.kind() != Kind::Main {
        s.card(X, y, WW, 168.0, CYAN);
        s.text(X + 16.0, y + 28.0, 15.0, 1, TEXT, if en { "Your lab tools" } else { "Tus herramientas de laboratorio" });
        let yy = s.para(X + 16.0, y + 50.0, 12.0, 17.0, 50, 4, SOFT, if en {
            "Before mainnet there is no BTC to spend. New tools unlock by completing goals and research. The clock and the hardware shop open in 2009."
        } else {
            "Antes de la mainnet no hay BTC que gastar. Las herramientas se desbloquean cumpliendo objetivos e investigaciones. El reloj y la tienda de hardware abren en 2009."
        });
        s.lcd(X + 16.0, yy + 4.0, WW - 32.0, 46.0, if en { "AUTOMATIC TRIES PER SECOND" } else { "INTENTOS AUTOMÁTICOS POR SEGUNDO" }, &format!("{:.0}", g.lab_rate()), GREEN);
        return y + 184.0;
    }
    y = section(s, y, if en { "MACHINE ROOM" } else { "SALA DE MÁQUINAS" });
    y = crate::ui_ops::machine_room(g, s, y, now);
    // Power.
    if g.power_on() {
        y = section(s, y, if en { "POWER" } else { "ELECTRICIDAD" });
        let used = g.watts_used();
        let cap = g.power_cap();
        let over = used > cap;
        s.card(X, y, WW, 98.0, if over { RED } else { GREEN });
        s.icon(Icon::Bolt, X + 22.0, y + 22.0, 16.0, if over { RED } else { GREEN });
        s.text(X + 36.0, y + 27.0, 14.0, 1, TEXT, POWER[g.s.power.min(POWER.len() - 1)].name.get(en));
        s.text(X + WW - 14.0, y + 27.0, 11.5, 7, if over { RED } else { GREEN }, &format!("{} / {}", fmt_watts(used), fmt_watts(cap)));
        s.seg_bar(X + 14.0, y + 37.0, WW - 28.0, 8.0, (used / cap) as f32, 32, if over { RED } else { GREEN });
        match (POWER.get(g.s.power + 1), g.power_price()) {
            (Some(next), Some(price)) => {
                let okb = g.s.wallet >= price;
                s.button(X + 14.0, y + 54.0, WW - 28.0, 34.0, &format!("{} {} · {}", if en { "Upgrade to" } else { "Ampliar a" }, fmt_watts(next.watts), fmt_btc(price, en)), "power", if okb { Btn::Hot } else { Btn::Off });
            }
            (Some(next), None) => {
                // The next size exists, but not yet in this year.
                let label = if en { format!("{}: from era {} ({})", next.name.get(en), next.era + 1, ERAS[next.era].year) } else { format!("{}: desde la era {} ({})", next.name.get(en), next.era + 1, ERAS[next.era].year) };
                s.button(X + 14.0, y + 54.0, WW - 28.0, 34.0, &label, "power:none", Btn::Off);
            }
            _ => s.text(X + 14.0, y + 76.0, 11.0, 0, SOFT, if en { "Maximum capacity reached." } else { "Capacidad máxima alcanzada." }),
        }
        y += 108.0;
    }
    // Merged mining.
    if g.has("merged") || g.s.era >= era_index("fpga").unwrap_or(usize::MAX) {
        y = section(s, y, if en { "MERGED MINING · THE SAME WORK" } else { "MINERÍA FUSIONADA · EL MISMO TRABAJO" });
        if !g.has("merged") {
            s.card(X, y, WW, 54.0, DIM);
            s.icon(Icon::Lock, X + 24.0, y + 27.0, 13.0, DIM);
            s.para(X + 42.0, y + 23.0, 11.0, 15.0, 48, 2, SOFT, if en { "Research «Merged mining» to mine other SHA-256 chains with the same hashes." } else { "Investiga «Minería fusionada» para minar otras cadenas SHA-256 con los mismos hashes." });
            y += 62.0;
        } else {
            let h = g.core.height();
            let total = g.merged_bonus();
            y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 8, SOFT, if en {
                "The same hashes can find auxiliary blocks without finding a Bitcoin block. Solo, you keep their rewards; in a supporting pool, you receive your share after its fee. These percentages are average estimates, not a bonus on every BTC block."
            } else {
                "Los mismos hashes pueden encontrar bloques auxiliares sin encontrar un bloque Bitcoin. En solo conservas su recompensa; en un pool compatible cobras tu parte menos su comisión. Estos porcentajes son medias estimadas, no un extra en cada bloque BTC."
            }) + 2.0;
            if !MERGED.iter().any(|m| h >= m.start) {
                y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 9, AMBER, if en {
                    "No chain uses it yet, so for now you receive nothing. Namecoin will be the first, from block 150,000 (October 2011)."
                } else {
                    "Todavía ninguna cadena la usa, así que de momento no recibes nada. Namecoin será la primera, desde el bloque 150.000 (octubre de 2011)."
                }) + 2.0;
            }
            if let Some(p) = g.pool() {
                let name = pool_roster(g.era().id)[g.pool_node_of(p) - 1].0;
                y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 8, if total > 0.0 { PURPLE } else { AMBER }, &pool_merged_label(name, en)) + 4.0;
            } else if !g.has("auxnodes") {
                y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 5, AMBER, if en {
                    "Solo mining needs «Pruned altcoin nodes». Buy the upgrade in Research once Namecoin launches; pools provide their own nodes."
                } else {
                    "En solo necesitas «Nodos podados de altcoins». Compra la mejora en Investigar cuando se lance Namecoin; los pools ponen sus propios nodos."
                }) + 4.0;
            } else {
                y = s.para(X + 2.0, y + 6.0, 10.5, 14.5, 56, 5, DIM, if en {
                    "Solo rewards mature before you can sell them. The game simplifies each auxiliary chain's wait to 100 Bitcoin blocks."
                } else {
                    "Las recompensas en solo maduran antes de venderse. El juego simplifica la espera de cada cadena auxiliar a 100 bloques Bitcoin."
                }) + 4.0;
            }
            let waiting = g.immature_merged_total();
            if waiting >= 1.0 {
                y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 3, AMBER, &format!("{} {}", if en { "Maturing:" } else { "Madurando:" }, fmt_btc(waiting as u64, en))) + 4.0;
            }
            for (i, m) in MERGED.iter().enumerate() {
                let live = h >= m.start;
                let paid = g.merged_available(m.id);
                let r = if paid { merged_rate(m, h) } else { 0.0 };
                let lines = wrap(m.about.get(en), 54);
                let ch = 46.0 + if live { 16.0 + lines.len() as f32 * 14.5 } else { 0.0 };
                s.card(X, y, WW, ch, if !live { DIM } else if r >= 0.005 { PURPLE } else { "#4B3D70" });
                s.text_w(X + 14.0, y + 22.0, 13.5, 1, if live { TEXT } else { DIM }, m.name, WW - 130.0);
                let right = if !live { format!("{} {} · #{}", if en { "from" } else { "desde" }, m.year, fmt_int(m.start, en)) } else if !paid { (if !g.pool_active() { if en { "NODES REQUIRED" } else { "FALTAN NODOS" } } else if en { "NOT PAID" } else { "NO REPARTE" }).into() } else { format!("≈ +{:.2} %", r * 100.0) };
                s.text(X + WW - 14.0, y + 22.0, 12.0, 7, if live && paid { PURPLE } else { DIM }, &right);
                s.seg_bar(X + 14.0, y + 30.0, WW - 28.0, 5.0, if live { (r / m.peak) as f32 } else { 0.0 }, 30, PURPLE);
                if live {
                    s.text_w(X + 14.0, y + 48.0, 10.0, 2, PURPLE, &format!("{}: {}", if en { "REWARDED BLOCKS" } else { "BLOQUES QUE TE PAGARON" }, fmt_int(g.s.merged_blocks[i], en)), WW - 28.0);
                    let mut yy = y + 66.0;
                    for l in &lines {
                        s.text(X + 14.0, yy, 10.5, 0, SOFT, l);
                        yy += 14.5;
                    }
                }
                y += ch + 6.0;
            }
            let owned = g.autodump_owned();
            let bh = if owned { 104.0 } else { 68.0 };
            s.rect(X, y, WW, bh, 8.0, "#171230");
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, bh - 1.0, 8.0, 1.0, PURPLE);
            s.text(X + 14.0, y + 20.0, 9.0, 2, PURPLE, &format!("≈ +{:.2} % · {}", total * 100.0, if en { "AVERAGE EXTRA INCOME" } else { "INGRESO EXTRA MEDIO" }));
            if g.autodump() {
                s.icon(Icon::Check, X + 22.0, y + 42.0, 12.0, GREEN);
                s.text_w(X + 36.0, y + 46.0, 11.5, 1, GREEN, &format!("{} · {} {}", if en { "Auto-dumper on" } else { "Autodumpeador activo" }, if en { "sold so far:" } else { "vendido hasta ahora:" }, fmt_btc(g.s.total_merged, en)), WW - 50.0);
            } else {
                let bag = g.s.merged_bag as u64;
                s.button(X + 14.0, y + 28.0, WW - 28.0, 32.0, &format!("{} · {}", if en { "Dump them for" } else { "Dumpearlas por" }, fmt_btc(bag, en)), "dump", if bag > 0 { Btn::Hot } else { Btn::Off });
            }
            if owned {
                let label = if g.autodump() { if en { "Switch the auto-dumper off" } else { "Desactivar el autodumpeador" } } else if en { "Switch the auto-dumper on" } else { "Activar el autodumpeador" };
                s.button(X + 14.0, y + 66.0, WW - 28.0, 30.0, label, "autodump:toggle", Btn::Plain);
            }
            y += bh + 6.0;
            if !g.autodump() {
                s.text_w(X + 2.0, y + 8.0, 10.0, 0, DIM, &if en { format!("Unsold coins lose half their value every {:.0} simulated days.", BAG_HALF_LIFE_DAYS) } else { format!("Lo que no vendes pierde la mitad de su valor cada {:.0} días simulados.", BAG_HALF_LIFE_DAYS) }, WW - 4.0);
                y += 18.0;
            }
            y += 4.0;
        }
    }
    // Special satoshis, once ordinal theory exists.
    if g.kind() == Kind::Main && g.s.era >= era_index("halving4").unwrap_or(usize::MAX) && g.core.height() >= crate::sats::ORDINALS_FROM {
        y = section(s, y, if en { "SPECIAL SATOSHIS · COLLECTION" } else { "SATOSHIS ESPECIALES · COLECCIÓN" });
        y = crate::sats::card(g, s, y);
    }
    // Farm view.
    let owned: Vec<usize> = (0..HARDWARE.len()).filter(|&i| g.s.hw[i] > 0).collect();
    if !owned.is_empty() {
        y = section(s, y, if en { "YOUR FARM" } else { "TU GRANJA" });
        let rows = owned.len().min(4);
        let fh = rows as f32 * 26.0 + 12.0;
        s.rect(X, y, WW, fh, 8.0, "#070B12");
        s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, fh - 1.0, 8.0, 1.0, "#16233A");
        let total: f64 = owned.iter().map(|&i| HARDWARE[i].hs * g.s.hw[i] as f64).sum();
        for (r, &i) in owned.iter().rev().take(4).enumerate() {
            let hw = &HARDWARE[i];
            let ry = y + 8.0 + r as f32 * 26.0;
            let frac = (hw.hs * g.s.hw[i] as f64 / total.max(1.0)) as f32;
            let n = ((frac * 18.0).ceil() as usize).clamp(1, 18);
            let newest = g.hw_on_sale(i);
            for k in 0..n {
                let rx = X + 8.0 + k as f32 * 11.0;
                s.rect(rx, ry, 9.0, 18.0, 1.5, if newest { "#243450" } else { "#1A2232" });
                let on = (now / 240 + (k * 3 + r * 5) as i64) % 4 != 0;
                s.rect(rx + 2.0, ry + 3.0, 5.0, 2.0, 0.5, if on { if newest { GREEN } else { AMBER } } else { "#101822" });
                s.rect(rx + 2.0, ry + 8.0, 5.0, 1.0, 0.5, "#2F4366");
                s.rect(rx + 2.0, ry + 11.0, 5.0, 1.0, 0.5, "#2F4366");
            }
            s.text_w(X + WW - 8.0, ry + 13.0, 9.0, 7, if newest { SOFT } else { DIM }, &format!("{} · {}", hw.name.get(en), fmt_int(g.s.hw[i], en)), WW - 222.0);
        }
        y += fh + 8.0;
    }
    // Hardware.
    y = section(s, y, if en { "HARDWARE · PAID WITH YOUR BTC" } else { "HARDWARE · SE PAGA CON TUS BTC" });
    let others = g.others_rate();
    // On sale: the current generation and the previous one. Older types only
    // show up while you still own some.
    let mut order: Vec<usize> = (0..HARDWARE.len()).filter(|&i| !g.is_retired(i) && (g.hw_on_sale(i) || g.s.hw[i] > 0)).collect();
    order.reverse();
    let _ = now;
    for i in order {
        let hw = &HARDWARE[i];
        let owned = g.s.hw[i];
        let price = g.hw_price(i);
        let units = g.lot_units(i);
        let lot_hs = hw.hs * units as f64 * g.hash_mult();
        // On sale now: not a machine of a later chapter that you merely own.
        let newest = g.hw_on_sale(i);
        let afford = g.s.wallet >= price;
        let dev_row = g.ext_miner() && owned > 0;
        let dr = if dev_row { 38.0 } else { 0.0 };
        let ch = 130.0 + dr + info_height(g, hw.id);
        s.card(X, y, WW, ch, if g.dev_down(i) { RED } else if newest { AMBER } else { DIM });
        if dev_row {
            crate::ui_ops::device_row(g, s, i, X + 14.0, y + 128.0, WW - 28.0, now);
        }
        info_block(g, s, hw.id, X + 14.0, y + 128.0 + dr, WW - 28.0);
        s.text_w(X + 14.0, y + 24.0, 15.0, 1, if newest { TEXT } else { SOFT }, hw.name.get(en), WW - 150.0);
        s.text_w(X + WW - 14.0, y + 23.0, 10.5, 7, AMBER, &format!("{} {}", fmt_int(owned, en), if en { if owned == 1 { "machine" } else { "machines" } } else if owned == 1 { "máquina" } else { "máquinas" }), 130.0);
        s.text_w(X + 14.0, y + 41.0, 10.5, 0, SOFT, hw.note.get(en), WW - 28.0);
        let jpt = g.hw_watts(i) / hw.hs * 1e12;
        let eff = if jpt >= 1e6 { format!("{} J/MH", fmt_big(jpt / 1e6)) } else if jpt >= 1e3 { format!("{} J/GH", fmt_big(jpt / 1e3)) } else { format!("{} J/TH", fmt_big(jpt)) };
        let lot_txt = if units > 1 { format!("{} × ", fmt_int(units, en)) } else { String::new() };
        s.text_w(X + 14.0, y + 60.0, 10.5, 2, CYAN, &format!("{} {lot_txt}{} = {}", if en { "LOT" } else { "LOTE" }, fmt_rate(hw.hs), fmt_rate(lot_hs)), WW - 110.0);
        s.text(X + WW - 14.0, y + 60.0, 9.5, 7, DIM, &eff);
        let gain = if others > 0.0 { lot_hs / (others + g.my_rate() + lot_hs) * 100.0 } else { 0.0 };
        let extra = match g.eta_afford(price) {
            Some(t) if t < 86_400.0 * 30.0 => format!(" · {} ≈ {}", if en { "affordable in" } else { "te llega en" }, fmt_duration(t, en)),
            _ => String::new(),
        };
        if newest {
            s.text_w(X + 14.0, y + 77.0, 10.0, 0, if afford { GREEN } else { SOFT }, &{ let gt = crate::ui_ops::pct_label(gain / 100.0, en); if en { format!("+{gt} of the network per lot{extra}") } else { format!("+{gt} de la red por lote{extra}") } }, WW - 28.0);
        } else if owned > 0 && g.powered()[i] < 0.999 {
            // The site feeds the most efficient machines first.
            let off = ((1.0 - g.powered()[i]) * owned as f64).round() as u64;
            let msg = if en { format!("NO POWER: {} of {} switched off. The site feeds the most efficient first. Retire them.", fmt_int(off, en), fmt_int(owned, en)) } else { format!("SIN CORRIENTE: {} de {} apagadas. La instalación alimenta primero a las más eficientes. Retíralas.", fmt_int(off, en), fmt_int(owned, en)) };
            s.text_w(X + 14.0, y + 77.0, 9.5, 0, RED, &msg, WW - 28.0);
        } else if !g.hw_available(i) && !g.is_retired(i) {
            // 2009: one PC is all there is, and all that is needed.
            s.text_w(X + 14.0, y + 77.0, 10.0, 0, SOFT, if en { "In 2009 the difficulty stays at 1: nobody sells mining machines." } else { "En 2009 la dificultad sigue en 1: nadie vende máquinas para minar." }, WW - 28.0);
        }
        let retire = g.can_retire(i);
        let armed = g.retire_ask.is_some_and(|(k, at)| k == i && now - at < 5000);
        let side = if retire { 82.0 } else { 62.0 };
        if newest {
            s.button(X + 14.0, y + 86.0, WW - 28.0 - side - 6.0, 34.0, &format!("{} · {}", if en { "Buy lot" } else { "Comprar lote" }, fmt_btc(price, en)), &format!("hw:{i}"), if afford { Btn::Hot } else { Btn::Off });
        } else {
            let why = if !g.hw_available(i) && !g.is_retired(i) {
                if en { "Not on sale yet: this is your own PC" } else { "Aún no se vende: es tu propio PC" }
            } else if en {
                "Outdated: no longer sold"
            } else {
                "Anticuado: ya no se vende"
            };
            // Not for sale: the button is there, switched off, and says why.
            s.button(X + 14.0, y + 86.0, WW - 28.0 - side - 6.0, 34.0, why, "hw:none", Btn::Off);
        }
        if retire {
            s.button(X + WW - 14.0 - side, y + 86.0, side, 34.0, if armed { if en { "Sure?" } else { "¿Seguro?" } } else if en { "Retire" } else { "Retirar" }, &format!("retire:{i}"), Btn::Danger);
            if armed {
                let spent = g.s.hw_spent.get(i).copied().unwrap_or(0);
                let msg = if spent > 0 {
                    if en { format!("They cost you {}. That money is gone either way. Tap again: it is for good.", fmt_btc(spent, en)) } else { format!("Te costaron {}. Ese dinero ya no vuelve, las uses o no. Toca otra vez: es para siempre.", fmt_btc(spent, en)) }
                } else if en {
                    "What they cost is gone either way. Tap again: it is for good.".to_string()
                } else {
                    "Lo que costaron ya no vuelve, las uses o no. Toca otra vez: es para siempre.".to_string()
                };
                s.rect(X + 8.0, y + 64.0, WW - 16.0, 18.0, 4.0, "#2A1016");
                s.text_w(X + WW / 2.0, y + 77.0, 10.0, 6, RED, &msg, WW - 26.0);
            }
        } else {
            s.button(X + WW - 14.0 - side, y + 86.0, side, 34.0, if en { "Max" } else { "Máx." }, &format!("hwmax:{i}"), if afford { Btn::Go } else { Btn::Off });
        }
        if g.retire_needs_newer(i) && !newest {
            s.text_w(X + 14.0, y + 77.0, 9.5, 0, DIM, if en { "To retire them, first own a machine of a newer kind." } else { "Para retirarlas, ten antes alguna máquina de un tipo más nuevo." }, WW - 28.0);
        }
        y += ch + 8.0;
    }
    if !g.s.retired.is_empty() {
        y = section(s, y, if en { "RETIRED · THANK YOU FOR YOUR SERVICE" } else { "RETIRADO · GRACIAS POR LOS SERVICIOS PRESTADOS" });
        for (k, id) in g.s.retired.clone().iter().enumerate() {
            let Some(i) = HARDWARE.iter().position(|h| h.id == id) else { continue };
            let hw = &HARDWARE[i];
            let units = g.s.retired_units.get(k).copied().unwrap_or(0);
            let spent = g.s.hw_spent.get(i).copied().unwrap_or(0);
            s.rect(X, y, WW, 50.0, 8.0, BG2);
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 49.0, 8.0, 1.0, "#1A2434");
            s.icon(Icon::Cross, X + 22.0, y + 25.0, 12.0, DIM);
            s.text_w(X + 40.0, y + 21.0, 13.0, 1, DIM, hw.name.get(en), WW - 150.0);
            s.text(X + WW - 12.0, y + 21.0, 9.0, 7, DIM, if en { "RETIRED" } else { "RETIRADO" });
            let line = if spent > 0 {
                format!("{} {} · {} {}", fmt_int(units, en), if en { "machines" } else { "máquinas" }, if en { "cost you" } else { "te costaron" }, fmt_btc(spent, en))
            } else {
                format!("{} {}", fmt_int(units, en), if en { "machines" } else { "máquinas" })
            };
            s.text_w(X + 40.0, y + 39.0, 10.0, 0, DIM, &line, WW - 54.0);
            y += 56.0;
        }
        y = s.para(X + 2.0, y + 8.0, 10.5, 15.0, 58, 3, DIM, if en { "Sunk cost: what you paid does not come back by keeping them plugged in. Only what they earn today matters." } else { "Coste hundido: lo que pagaste no vuelve por mantenerlas enchufadas. Solo cuenta lo que rinden hoy." }) + 2.0;
    }
    let f = follow_for(g.s.era);
    let ft = if f >= 20.0 { format!("{f:.0}") } else if en { format!("{f:.1}") } else { format!("{f:.1}").replace('.', ",") };
    let cap = crate::ui_ops::pct_label(1.0 / (1.0 + f.max(1e-9)), en);
    let note = if en {
        format!("Other miners react: in this era, for every hash you add they add {ft}, so you can never pass {cap} of the network. The more industrial mining gets, the harder they answer. Prices are simplified: a lot is a slice of the network, priced from what it could earn, and it gets dearer the more you buy in the same era. Hash rates and power use are realistic for each generation.")
    } else {
        format!("Los demás mineros reaccionan: en esta era, por cada hash que añades ellos añaden {ft}, así que nunca pasarás del {cap} de la red. Cuanto más industrial es la minería, más fuerte responden. Precios simplificados: un lote es un trozo de la red, cuesta según lo que podría ganar y sube cuanto más compras en la misma era. Los H/s y el consumo son realistas para cada generación.")
    };
    s.para(X + 2.0, y + 12.0, 10.5, 15.0, 58, 8, DIM, &note) + 8.0
}

// ---------------------------------------------------------------------------
pub fn research(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "NOTEBOOK" } else { "CUADERNO" }, if en { "Research" } else { "Investigación" });
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 4, SOFT, if en { "Each project says what unlocks it and exactly what it does. Lab projects are free; mainnet ones cost BTC. Unfinished projects from earlier eras remain available." } else { "Cada proyecto indica qué lo desbloquea y qué hace exactamente. En el laboratorio son gratis; en mainnet cuestan BTC. Los proyectos pendientes de eras anteriores siguen disponibles." }) + 4.0;
    let era = g.s.era;
    let mut list: Vec<&ResearchDef> = RESEARCH.iter().filter(|r| r.era == era).collect();
    let pending: Vec<&ResearchDef> = RESEARCH.iter().filter(|r| r.era < era && !g.has(r.id)).collect();
    let earlier: Vec<&ResearchDef> = RESEARCH.iter().filter(|r| r.era < era && g.has(r.id)).collect();
    if list.is_empty() {
        s.card(X, y, WW, 56.0, DIM);
        s.text(X + 16.0, y + 33.0, 12.0, 0, SOFT, if en { "No new projects in this era." } else { "No hay proyectos nuevos en esta era." });
        y += 66.0;
    }
    list.sort_by_key(|r| g.has(r.id));
    let mut past_section = false;
    for r in list.into_iter().chain(pending) {
        if r.era < era && !past_section {
            y = section(s, y, if en { "UNFINISHED FROM EARLIER ERAS" } else { "PENDIENTES DE ERAS ANTERIORES" });
            past_section = true;
        }
        let done = g.has(r.id);
        let met = g.research_req_met(r);
        let cost = g.research_cost(r);
        let afford = g.s.wallet >= cost;
        // The effect is shown whole: the card grows with it.
        let more = 14.0 * crate::draw::wrap(r.effect_text.get(en), 44).len().saturating_sub(2) as f32;
        let base_h = if done { 92.0 } else { 134.0 } + more;
        let ch = base_h + info_height(g, r.id);
        let accent = if done { GREEN } else if met { AMBER } else { DIM };
        s.card(X, y, WW, ch, accent);
        let ricon = match r.effect.first() {
            Some(Effect::LabRate(_)) => Icon::Chip,
            Some(Effect::LabMult(_)) | Some(Effect::HashMult(_)) | Some(Effect::Overclock(_)) => Icon::Bolt,
            Some(Effect::Retarget) => Icon::Clock,
            Some(Effect::Stale(_)) => Icon::Shield,
            Some(Effect::Fees(_)) => Icon::Percent,
            Some(Effect::Watts(_)) => Icon::Recycle,
            Some(Effect::Signal) => Icon::Flag,
            Some(Effect::Patch) => Icon::Bug,
            Some(Effect::Merged) => Icon::Link,
            Some(Effect::AutoDump) => Icon::Coins,
            Some(Effect::SatIndex) | Some(Effect::SatExotic) | Some(Effect::Bitmap) => Icon::Star,
            Some(Effect::RushMult(_)) => Icon::Bolt,
            Some(Effect::TenMinutes) => Icon::Clock,
            Some(Effect::ExtMiner) => Icon::Chip,
            Some(Effect::Watchdog) => Icon::Shield,
            Some(Effect::PoolLink(_)) => Icon::Net,
            Some(Effect::WatchdogDelay(_)) | Some(Effect::NodeStable(_)) | Some(Effect::MinerStable(_)) => Icon::Shield,
            Some(Effect::Ups) | Some(Effect::Generator) => Icon::Bolt,
            Some(Effect::NetStable(_)) | Some(Effect::NetShort(_)) | Some(Effect::NetBackup) => Icon::Net,
            Some(Effect::HeaderFirst(_)) => Icon::Shield,
            Some(Effect::Popular(_)) => Icon::Net,
            Some(Effect::Hardware(_)) | Some(Effect::BagLife(_)) | Some(Effect::Staking) | Some(Effect::PoolPay(_)) => Icon::Coins,
            Some(Effect::Custody) => Icon::Key,
            None => Icon::Flask,
        };
        s.rect(X + 12.0, y + 9.0, 24.0, 24.0, 6.0, &alpha(accent, 0.16));
        s.icon(if !done && !met { Icon::Lock } else { ricon }, X + 24.0, y + 21.0, 15.0, accent);
        s.text_w(X + 40.0, y + 27.0, 14.5, 1, if done { GREEN } else { TEXT }, r.title.get(en), WW - 130.0);
        state_pill(s, X + WW - 12.0, y + 24.0, if done { if en { "DONE" } else { "HECHO" } } else if met { if en { "READY" } else { "LISTO" } } else if en { "LOCKED" } else { "BLOQUEADO" }, accent);
        s.text(X + 14.0, y + 48.0, 8.5, 2, CYAN, if en { "EFFECT" } else { "EFECTO" });
        s.para(X + 72.0, y + 48.0, 11.0, 14.0, 44, 99, TEXT, r.effect_text.get(en));
        s.text(X + 14.0, y + 79.0 + more, 8.5, 2, DIM, if en { "NEEDS" } else { "REQUIERE" });
        s.text_w(X + 72.0, y + 79.0 + more, 11.0, 0, if met { SOFT } else { "#D68A8A" }, r.req_text.get(en), WW - 86.0);
        if !done {
            let label = if !met {
                (if en { "Complete the requirement first" } else { "Cumple antes el requisito" }).to_string()
            } else if cost == 0 {
                (if en { "Study (free)" } else { "Estudiar (gratis)" }).to_string()
            } else {
                format!("{} · {}", if en { "Study" } else { "Estudiar" }, fmt_btc(cost, en))
            };
            s.button(X + 14.0, y + 88.0 + more, WW - 28.0, 34.0, &label, &format!("research:{}", r.id), if met && afford { Btn::Hot } else { Btn::Off });
        }
        info_block(g, s, r.id, X + 14.0, y + base_h - 2.0, WW - 28.0);
        y += ch + 8.0;
    }
    if !earlier.is_empty() {
        y = section(s, y, if en { "STILL ACTIVE FROM EARLIER ERAS" } else { "SIGUEN ACTIVOS DE ERAS ANTERIORES" });
        for r in earlier {
            s.icon(Icon::Check, X + 10.0, y + 8.0, 10.0, GREEN);
            s.text_w(X + 22.0, y + 12.0, 11.0, 1, SOFT, r.title.get(en), WW - 30.0);
            // The whole effect, never cut short.
            y = s.para(X + 22.0, y + 27.0, 10.0, 13.5, 58, 99, DIM, r.effect_text.get(en)) - 4.0;
        }
    }
    y + 10.0
}

/// How you mine, and the five nodes the blocks travel between: yours and
/// the four that gather every other miner, from the largest to the smallest.
fn nodes(g: &mut Game, s: &mut Scene, y0: f32) -> f32 {
    let en = g.en();
    let mut y = section(s, y0, if en { "HOW YOU MINE" } else { "CÓMO MINAS" });
    let open = g.pools_open();
    let pooled = g.pool_active();
    let (head, sub) = match (g.pool(), open) {
        (Some(p), _) if pooled => (
            format!("{} · {}", if en { "In a pool" } else { "En pool" }, p.name.get(en)),
            g.t("El pool lleva el nodo y publica lo que encuentran tus máquinas.", "The pool runs the node and publishes what your machines find."),
        ),
        (_, true) => (g.t("En solitario", "Solo"), g.t("Tu nodo publica tus bloques, y cada uno es entero para ti.", "Your node publishes your blocks, and each one is all yours.")),
        (_, false) => (g.t("En solitario", "Solo"), g.t("Aún no existen los pools: cada minero trabaja con su propio nodo.", "Pools do not exist yet: every miner works with their own node.")),
    };
    s.card(X, y, WW, 96.0, if pooled { CYAN } else { AMBER });
    s.icon(if pooled { Icon::Net } else { Icon::Pick }, X + 26.0, y + 26.0, 18.0, if pooled { CYAN } else { AMBER });
    s.text_w(X + 46.0, y + 24.0, 14.5, 1, TEXT, &head, WW - 60.0);
    s.text_w(X + 46.0, y + 41.0, 10.0, 0, SOFT, &sub, WW - 60.0);
    let label = if open { g.t("Elegir: pool o solitario", "Choose: pool or solo") } else { format!("{} {}", g.t("Los pools llegan en el bloque", "Pools arrive at block"), fmt_int(POOLS[0].height, en)) };
    s.button(X + 14.0, y + 54.0, WW - 28.0, 34.0, &label, "pool", if open { Btn::Plain } else { Btn::Off });
    y += 104.0;

    y = section(s, y, if en { "WHO PUBLISHES THE BLOCKS · 5 NODES" } else { "QUIÉN PUBLICA LOS BLOQUES · 5 NODOS" });
    y = s.para(X + 2.0, y + 2.0, 10.5, 15.0, 58, 6, DIM, if en {
        "A block reaches the chain through a node. The game simulates five that pass blocks to each other: yours, and four that gather all the other miners, from the largest to the smallest."
    } else {
        "Un bloque llega a la cadena a través de un nodo. El juego simula cinco que se pasan los bloques entre sí: el tuyo y cuatro que reúnen a todos los demás mineros, del más grande al más pequeño."
    }) + 4.0;
    let me = g.my_rate();
    let others = g.others_rate();
    let total = (me + others).max(1.0);
    let my_node = g.core.param(crate::sim::P_MY_NODE) as usize;
    let (lat_me, lat_pool) = (g.core.param(crate::sim::P_LAT_ME), g.core.param(crate::sim::P_LAT_POOL));
    let names = pool_names(g.era().id);
    let recent_n = g.s.recent.iter().filter(|b| b.who != 3 && b.at > 0.0).count().max(1);
    let found = |g: &Game, node: u8, mine: bool| g.s.recent.iter().filter(|b| b.who != 3 && b.who != 2 && b.at > 0.0 && b.node == node && (matches!(b.who, 1 | 5 | 6) == mine)).count();
    let secs = |v: f64| if en { format!("{v:.1} s") } else { format!("{v:.1} s").replace('.', ",") };
    for node in 0..5usize {
        let (title, col, rate, lines): (String, &str, f64, Vec<String>) = if node == 0 {
            let mut lines = Vec::new();
            if pooled {
                lines.push(g.t("Ahora no lo usas: tus bloques salen por el nodo de tu pool.", "Not in use now: your blocks go out through your pool's node."));
            } else {
                lines.push(format!("{} {} {}", g.t("Recibe o envía un bloque en", "Takes or sends a block in"), secs(lat_me), g.t("· cuanto menos, menos carreras pierdes", "· the less, the fewer races you lose")));
                lines.push(if g.s.node_down { g.t("Estado: CAÍDO. Sin él no minas.", "State: DOWN. Without it you do not mine.") } else { g.t("Estado: en marcha.", "State: running.") });
            }
            (g.t("Tu nodo", "Your node"), AMBER, if pooled { 0.0 } else { me }, lines)
        } else {
            let name = names[node - 1];
            let known = !name.is_empty();
            let mut lines = Vec::new();
            match pool_fact(name) {
                Some(f) => lines.push(f.get(en).to_string()),
                None if known => lines.push(g.t("Un pool: firma con su nombre los bloques que encuentra.", "A pool: it signs the blocks it finds with its name.")),
                None => lines.push(g.t("Mineros que nadie puede identificar: un bloque no dice quién lo minó.", "Miners nobody can identify: a block does not say who mined it.")),
            }
            let offers: Vec<String> = pool_roster(g.era().id)[node - 1].1.iter().map(|o| format!("{} ({}{})", o.method, if o.exact { "" } else { "≈ " }, crate::ui_ops::pct_label(o.fee, en))).collect();
            if !offers.is_empty() {
                lines.push(format!("{} {}", g.t("Formas de pago y comisión:", "Ways of paying and fee:"), offers.join(", ")));
            }
            lines.push(format!("{} {}", g.t("Recibe o envía un bloque en", "Takes or sends a block in"), secs(lat_pool)));
            if node == my_node {
                lines.push(g.t("Es el nodo de tu pool: publica lo que encuentran tus máquinas.", "This is your pool's node: it publishes what your machines find."));
            }
            let title = if known { name.to_string() } else { format!("{} {}", g.t("Otros mineros · grupo", "Other miners · group"), node) };
            (title, if node == my_node { CYAN } else { SOFT }, others * crate::sim::POOL_SHARE[node - 1] + if node == my_node { me } else { 0.0 }, lines)
        };
        let wrapped: Vec<String> = lines.iter().flat_map(|l| wrap(l, 56)).collect();
        let ch = 58.0 + wrapped.len() as f32 * 14.0 + 8.0;
        s.card(X, y, WW, ch, col);
        s.text_w(X + 14.0, y + 22.0, 13.5, 1, TEXT, &title, WW - 150.0);
        let share = rate / total;
        s.text_w(X + WW - 14.0, y + 22.0, 10.5, 7, col, &format!("{} · {}", fmt_rate(rate), crate::ui_ops::pct_label(share, en)), 140.0);
        s.bar(X + 14.0, y + 30.0, WW - 28.0, 5.0, share as f32, col);
        let n = if node == 0 { found(g, 0, true) } else { found(g, node as u8, false) + if node == my_node { found(g, node as u8, true) } else { 0 } };
        s.text_w(X + 14.0, y + 50.0, 9.0, 2, DIM, &format!("{} {n} / {recent_n}", g.t("BLOQUES SUYOS ENTRE LOS ÚLTIMOS:", "ITS BLOCKS AMONG THE LATEST:")), WW - 28.0);
        let mut ly = y + 66.0;
        for l in &wrapped {
            s.text_w(X + 14.0, ly, 10.0, 0, SOFT, l, WW - 28.0);
            ly += 14.0;
        }
        y += ch + 8.0;
    }
    if g.mempool_policy_open() {
        y = section(s, y + 4.0, if en { "BLOCK TEMPLATE · MEMPOOL POLICY" } else { "PLANTILLA DE BLOQUE · MEMPOOL" });
        let cur = g.s.mempool_policy.min(2);
        let bw = (WW - 12.0) / 3.0;
        let opts: [(u8, &str, &str); 3] = [
            (0, if en { "Standard" } else { "Estándar" }, "×1.00"),
            (1, if en { "Max sat/vB" } else { "Máx. sat/vB" }, "+8 % · +0.18 s"),
            (2, if en { "Compact" } else { "Compacto" }, "−8 % · −0.22 s"),
        ];
        for (idx, (p, label, sub)) in opts.iter().enumerate() {
            let bx = X + idx as f32 * (bw + 6.0);
            let on = cur == *p;
            let col = if on { AMBER } else { SOFT };
            s.rect(bx, y, bw, 46.0, 8.0, if on { "#241A09" } else { BG2 });
            s.stroke_rect(bx + 0.5, y + 0.5, bw - 1.0, 45.0, 8.0, if on { 1.5 } else { 1.0 }, if on { AMBER } else { "#1A2434" });
            s.text_w(bx + bw / 2.0, y + 20.0, 11.5, 3, if on { TEXT } else { SOFT }, label, bw - 10.0);
            s.text_w(bx + bw / 2.0, y + 36.0, 8.5, 4, col, sub, bw - 10.0);
            s.hit_named(bx, y, bw, 46.0, &format!("mempool:{p}"), label);
        }
        y += 54.0;
        let desc = match cur {
            1 => if en {
                "Packs the highest sat/vB transactions up to full block weight: +8% fees, slightly slower validation/relay (+0.18 s)."
            } else {
                "Empaqueta las transacciones con más sat/vB hasta llenar el peso del bloque: +8 % comisiones, propagación algo más lenta (+0,18 s)."
            },
            2 => if en {
                "Smaller, faster-propagating templates: −8% fees, quicker relay (−0.22 s) and fewer stale blocks."
            } else {
                "Bloques más ligeros que viajan más rápido: −8 % comisiones, menor latencia (−0,22 s) y menos huérfanos."
            },
            _ => if en {
                "Default Bitcoin Core mempool selection: balanced fee rate (sat/vB) and propagation speed."
            } else {
                "Selección estándar de Bitcoin Core: equilibrio entre comisión (sat/vB) y velocidad de propagación."
            },
        };
        y = s.para(X + 2.0, y + 4.0, 10.5, 14.5, 58, 4, DIM, desc) + 4.0;
    }
    y + 2.0
}

// ---------------------------------------------------------------------------
pub fn chain(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let kind = g.kind();
    let mut y = title(s, if en { "TELEMETRY" } else { "TELEMETRÍA" }, if en { "Network" } else { "Red" });
    if matches!(kind, Kind::Mail | Kind::Chain | Kind::Rush | Kind::Tempo) {
        let tiles = [
            (g.t("CORREOS ENTREGADOS", "EMAILS DELIVERED"), fmt_int(g.s.emails_total, en), CYAN),
            (g.t("HASHES A MANO", "HASHES BY HAND"), fmt_int(g.s.manual_hashes, en), AMBER),
            (g.t("BLOQUES DEL TALLER", "WORKSHOP BLOCKS"), g.chain_valid().to_string(), GREEN),
            (g.t("INTENTOS TOTALES", "TOTAL ATTEMPTS"), fmt_int(g.core.get(17) as u64, en), SOFT),
        ];
        let tw = (WW - 8.0) / 2.0;
        for (i, (l, v, c)) in tiles.iter().enumerate() {
            s.lcd(X + (i % 2) as f32 * (tw + 8.0), y + (i / 2) as f32 * 58.0, tw, 50.0, l, v, c);
        }
        y += 124.0;
        return s.para(X + 2.0, y + 8.0, 12.0, 17.0, 52, 4, SOFT, if en { "There is no network yet: Hashcash stamps protect each inbox on its own. The network arrives in the test lab." } else { "Aún no hay red: los sellos Hashcash protegen cada buzón por separado. La red llega en el laboratorio de pruebas." }) + 10.0;
    }
    let main = kind == Kind::Main;
    let height = g.core.height();
    let others = g.others_rate();
    let me = g.my_rate();
    let diff = g.core.difficulty();
    let tiles = [
        (g.t("ALTURA", "HEIGHT"), fmt_int(height, en), TEXT),
        (g.t("DIFICULTAD", "DIFFICULTY"), if diff < 1.0 { format!("1:{}", fmt_big(diff * crate::sim::TWO_32)) } else { fmt_big(diff) }, CYAN),
        (g.t("TU POTENCIA", "YOUR HASH RATE"), fmt_rate(me), AMBER),
        (g.t("OTROS MINEROS", "OTHER MINERS"), fmt_rate(others), SOFT),
        (g.t("TU PARTE DE LA RED", "YOUR SHARE"), format!("{:.2} %", g.share() * 100.0), AMBER),
        (g.t("INTERVALO MEDIO", "AVERAGE INTERVAL"), fmt_duration(g.core.get(11), en), TEXT),
    ];
    let tw = (WW - 8.0) / 2.0;
    for (i, (l, v, c)) in tiles.iter().enumerate() {
        s.lcd(X + (i % 2) as f32 * (tw + 8.0), y + (i / 2) as f32 * 56.0, tw, 50.0, l, v, c);
    }
    y += 3.0 * 56.0 + 4.0;
    if main {
        y = nodes(g, s, y);
    }

    // This era's blocks.
    y = section(s, y, if en { "BLOCKS THIS ERA" } else { "BLOQUES DE ESTA ERA" });
    let total = (g.s.era_own + g.s.era_net).max(1) as f32;
    let own_w = WW * g.s.era_own as f32 / total;
    s.rect(X, y, WW, 14.0, 4.0, "#22324A");
    if g.s.era_own > 0 {
        s.rect(X, y, own_w.max(4.0), 14.0, 4.0, AMBER);
    }
    s.text(X + 2.0, y + 30.0, 11.0, 1, AMBER, &format!("{} {}", fmt_int(g.s.era_own, en), if en { "yours (paid)" } else { "tuyos (cobrados)" }));
    s.text(X + WW - 2.0, y + 30.0, 11.0, 5, SOFT, &format!("{} {}", fmt_int(g.s.era_net, en), if en { "by other miners" } else { "de otros mineros" }));
    y += 40.0;
    let mut facts = vec![format!("{} {} · {} ×{:.2}", g.s.era_retargets, if en { "retargets" } else { "reajustes" }, if en { "last factor" } else { "último factor" }, g.core.get(9))];
    if main {
        facts.push(format!("{} {}", fmt_int(g.s.era_stale, en), if en { "stale blocks of yours (unpaid)" } else { "bloques tuyos huérfanos (sin cobrar)" }));
        if let Some(l) = g.luck() {
            facts.push(format!("{} {:.0} % · {} {:.1}, {} {}", if en { "Luck" } else { "Suerte" }, l * 100.0, if en { "expected" } else { "esperabas" }, g.s.era_expected, if en { "found" } else { "tienes" }, g.s.era_own));
        }
    }
    for f in facts {
        s.text_w(X + 2.0, y + 10.0, 10.5, 2, SOFT, &f, WW - 4.0);
        y += 17.0;
    }
    y += 4.0;

    // Difficulty chart.
    y = section(s, y, if en { "DIFFICULTY AFTER EACH RETARGET" } else { "DIFICULTAD TRAS CADA REAJUSTE" });
    let hist: Vec<f64> = g.s.diff_hist.iter().cloned().collect();
    let ch = 84.0;
    s.rect(X, y, WW, ch, 8.0, "#070B12");
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, ch - 1.0, 8.0, 1.0, "#16233A");
    if hist.len() >= 2 {
        let lo = hist.iter().cloned().fold(f64::MAX, f64::min).max(1e-300).ln();
        let hi = hist.iter().cloned().fold(0.0, f64::max).max(1e-300).ln();
        let span = (hi - lo).max(0.05);
        let px = |i: usize| X + 14.0 + (WW - 28.0) * i as f32 / (hist.len() - 1) as f32;
        let py = |v: f64| y + ch - 20.0 - ((v.max(1e-300).ln() - lo) / span) as f32 * (ch - 38.0);
        for i in 1..hist.len() {
            s.line(px(i - 1), py(hist[i - 1]), px(i), py(hist[i]), 2.0, CYAN);
        }
        for (i, v) in hist.iter().enumerate() {
            s.dot(px(i), py(*v), 2.6, CYAN);
        }
        let f = |v: f64| if v < 1.0 { format!("1:{}", fmt_big(v * crate::sim::TWO_32)) } else { fmt_big(v) };
        s.text(X + 10.0, y + ch - 6.0, 8.5, 2, DIM, &f(hist[0]));
        s.text(X + WW - 10.0, y + ch - 6.0, 8.5, 7, CYAN, &f(*hist.last().unwrap()));
    } else {
        s.text(X + WW / 2.0, y + ch / 2.0 + 4.0, 10.5, 6, DIM, if en { "The line appears after the first retarget of this era." } else { "La línea aparece tras el primer reajuste de esta era." });
    }
    y += ch + 8.0;

    // Interval histogram.
    y = section(s, y, if en { "HOW LONG BLOCKS TOOK (THIS ERA)" } else { "CUÁNTO TARDARON LOS BLOQUES (ESTA ERA)" });
    let buckets = g.s.interval_hist.clone();
    let max = buckets.iter().cloned().max().unwrap_or(0).max(1) as f32;
    let hh = 92.0;
    s.rect(X, y, WW, hh, 8.0, "#070B12");
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, hh - 1.0, 8.0, 1.0, "#16233A");
    let labels = ["<2", "2-5", "5-10", "10-15", "15-20", "20-30", "30-45", "45+"];
    let bwid = (WW - 24.0) / labels.len() as f32;
    for (i, lab) in labels.iter().enumerate() {
        let v = buckets.get(i).cloned().unwrap_or(0) as f32;
        let bh = (hh - 40.0) * v / max;
        let bx = X + 12.0 + i as f32 * bwid;
        s.rect(bx + 3.0, y + hh - 22.0 - bh, bwid - 6.0, bh.max(1.0), 2.0, if i == 2 || i == 3 { AMBER } else { "#3C5A8A" });
        s.text(bx + bwid / 2.0, y + hh - 8.0, 8.0, 4, DIM, lab);
        if v > 0.0 {
            s.text(bx + bwid / 2.0, y + hh - 26.0 - bh, 8.0, 4, SOFT, &format!("{}", v as u32));
        }
    }
    y += hh + 4.0;
    y = s.para(X + 2.0, y + 12.0, 10.5, 15.0, 58, 3, DIM, &if en {
        format!("Simulated {}. The target is only an average: blocks arrive at random, many quickly and a few after a long wait.", if main { "minutes" } else { "seconds" })
    } else {
        format!("{} simulados. El objetivo es solo una media: los bloques llegan al azar, muchos pronto y unos pocos tras una larga espera.", if main { "Minutos" } else { "Segundos" })
    }) + 2.0;

    if main {
        y = section(s, y, if en { "WALLET · ONLY YOUR ACCEPTED BLOCKS PAY" } else { "CARTERA · SOLO PAGAN TUS BLOQUES ACEPTADOS" });
        s.card(X, y, WW, 78.0, AMBER);
        s.text_w(X + 16.0, y + 40.0, 38.0, 10, AMBER, &fmt_btc(g.s.wallet, en), WW - 32.0);
        s.text_w(X + 16.0, y + 62.0, 10.5, 0, SOFT, &format!("{} {} · {} {}", if en { "Earned in total:" } else { "Ganado en total:" }, fmt_btc(g.s.total_earned, en), if en { "of which fees:" } else { "de ello, comisiones:" }, fmt_btc(g.s.total_fees, en)), WW - 32.0);
        y += 88.0;
        y = section(s, y, if en { "HALVINGS · EVERY 210,000 BLOCKS" } else { "HALVINGS · CADA 210.000 BLOQUES" });
        let rows = [("2009", 0u64), ("2012", 210_000), ("2016", 420_000), ("2020", 630_000), ("2024", 840_000), ("2028", 1_050_000)];
        for (year, h) in rows {
            let sub = g.core.subsidy_sat(h.max(1));
            let past = height >= h;
            let current = past && height < h + 210_000;
            s.rect(X, y, WW, 25.0, 5.0, if current { "#1B1730" } else if past { "#101826" } else { BG2 });
            if current {
                s.rect(X, y + 5.0, 3.0, 15.0, 1.0, PURPLE);
            }
            s.text(X + 12.0, y + 17.0, 11.0, 2, if past { PURPLE } else { DIM }, year);
            s.text(X + 70.0, y + 17.0, 11.0, 2, if past { SOFT } else { DIM }, &format!("#{}", fmt_int(h, en)));
            s.text(X + WW - 12.0, y + 17.0, 11.0, 7, if past { TEXT } else { DIM }, &fmt_btc(sub, en));
            y += 28.0;
        }
        y += 4.0;
    }
    y = section(s, y, if en { "RECENT BLOCKS" } else { "BLOQUES RECIENTES" });
    let recent: Vec<BlockRec> = g.s.recent.iter().rev().take(12).cloned().collect();
    if recent.is_empty() {
        s.text(X + 2.0, y + 14.0, 11.0, 0, SOFT, if en { "Waiting for the first block…" } else { "Esperando el primer bloque…" });
        y += 26.0;
    }
    for b in recent {
        let (who, col) = match b.who {
            1 => (g.t("TUYO · en la cadena", "YOURS · in the chain"), GREEN),
            5 => (g.t("TUYO · llegando a los nodos", "YOURS · reaching the nodes"), GREEN),
            6 => (g.t("TUYO · en disputa", "YOURS · contested"), AMBER),
            4 => (g.t("de tu pool", "your pool's"), CYAN),
            2 => (g.t("HUÉRFANO", "STALE"), RED),
            3 => (g.t("GÉNESIS · Satoshi", "GENESIS · Satoshi"), PURPLE),
            _ => (g.t("otro minero", "other miner"), SOFT),
        };
        s.rect(X, y, WW, 25.0, 5.0, if b.who == 1 { "#1A1408" } else { BG2 });
        s.text(X + 12.0, y + 17.0, 11.0, 2, TEXT, &format!("#{}", fmt_int(b.height, en)));
        s.text(X + 122.0, y + 17.0, 11.0, 1, col, &who);
        let right = if (b.who == 1 || b.who == 4) && main && b.reward + b.fee > 0 { format!("+{}", crate::game::fmt_reward(b.reward + b.fee, en)) } else { fmt_duration(b.interval, en) };
        s.text(X + WW - 12.0, y + 17.0, 11.0, 7, col, &right);
        y += 28.0;
    }
    y + 10.0
}

// ---------------------------------------------------------------------------
pub fn more(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "ARCHIVE" } else { "ARCHIVO" }, if en { "More" } else { "Más" });
    let unlocked = GLOSSARY.iter().filter(|e| e.era <= g.s.era).count();
    let items = [
        ("goals", Icon::Flag, g.t("Objetivos", "Goals"), g.t("Qué hacer y por qué", "What to do and why")),
        ("glossary", Icon::Book, g.t("Glosario", "Glossary"), format!("{}/{} {}", unlocked, GLOSSARY.len(), g.t("conceptos", "concepts"))),
        ("library", Icon::Chip, g.t("Biblioteca", "Library"), g.t("Qué es cada mejora", "What each upgrade is")),
        ("quizzes", Icon::Info, g.t("Preguntas", "Questions"), format!("{} {}", g.s.quiz.len() + g.s.ms_done.len() + g.s.luck_done.len(), g.t("para repasar", "to go over"))),
        ("voices", Icon::Envelope, g.t("Voces", "Voices"), format!("{}/{} {}", g.s.voices.len().min(VOICES.len()), VOICES.len(), if g.s.voice_new { g.t("· ¡nueva!", "· new!") } else { g.t("mensajes reales", "real messages") })),
        ("films", Icon::Film, g.t("Cinemateca", "Cinema"), g.t("Vuelve a verlas", "Watch them again")),
        ("eralog", Icon::Clock, g.t("Cronología", "Timeline"), format!("{}/{} eras", g.s.era + 1, ERAS.len())),
        ("stats", Icon::Chart, g.t("Estadísticas", "Statistics"), g.t("Tu campaña en cifras", "Your campaign in numbers")),
        ("sources", Icon::Info, g.t("Fuentes", "Sources"), g.t("Documentos de cada época", "Each era's documents")),
        ("attacklab", Icon::Bolt, g.t("Ataque 51 %", "51% attack"), if crate::attack::available(g) { g.t("Puedes atacar ahora", "You can attack now") } else if g.attack.phase == crate::attack::Phase::Running { g.t("Ataque en marcha", "Attack under way") } else if crate::attack::unlocked(g) { g.t("Minijuego: el lado oscuro", "Minigame: the dark side") } else { g.t("Bloque 523.000 (2018)", "Block 523,000 (2018)") }),
        ("settings", Icon::Gear, g.t("Ajustes", "Settings"), g.t("Idioma, sonido, copia", "Language, sound, backup")),
        ("url:https://github.com/SpamToSats/spam-to-sats", Icon::Link, "GitHub ↗".into(), g.t("Código fuente · MIT", "Source code · MIT")),
        // The app links to the browser version; the browser version is already there.
        #[cfg(not(target_arch = "wasm32"))]
        ("url:https://spamtosats.com", Icon::Net, "spamtosats.com ↗".into(), g.t("Juega en el navegador", "Play in the browser")),
        ("url:https://github.com/SpamToSats/spam-to-sats/blob/main/PRIVACY.md", Icon::Shield, g.t("Privacidad ↗", "Privacy ↗"), g.t("No recogemos datos", "We collect no data")),
        #[cfg(not(feature = "no_donations"))]
        ("donate", Icon::Coins, g.t("Donar", "Donate"), g.t("Apoya el juego con bitcoin", "Support the game with bitcoin")),
    ];
    let items: Vec<_> = items.into_iter().filter(|(id, ..)| *id != "donate" || !DONATION_BTC.is_empty()).collect();
    let tw = (WW - 8.0) / 2.0;
    let rows = items.len().div_ceil(2);
    for (i, (id, icon, t, sub)) in items.iter().enumerate() {
        let bx = X + (i % 2) as f32 * (tw + 8.0);
        let by = y + (i / 2) as f32 * 92.0;
        let fresh = (*id == "voices" && g.s.voice_new) || (*id == "attacklab" && crate::attack::available(g));
        s.rect(bx, by, tw, 84.0, 9.0, PANEL);
        s.stroke_rect(bx + 0.5, by + 0.5, tw - 1.0, 83.0, 9.0, 1.0, EDGE);
        s.rect(bx + 12.0, by + 12.0, 30.0, 30.0, 7.0, AMBER_D);
        s.icon(*icon, bx + 27.0, by + 27.0, 18.0, AMBER);
        s.text_w(bx + 12.0, by + 60.0, 14.5, 1, TEXT, t, tw - 20.0);
        s.text_w(bx + 12.0, by + 75.0, 10.0, 0, if fresh { GREEN } else { SOFT }, sub, tw - 20.0);
        if fresh {
            // The same green dot as on the tab, on the tile that causes it.
            s.stroke_rect(bx + 0.5, by + 0.5, tw - 1.0, 83.0, 9.0, 1.5, GREEN);
            s.dot(bx + tw - 16.0, by + 16.0, 6.5, "#07090E");
            s.dot(bx + tw - 16.0, by + 16.0, 5.0, GREEN);
        }
        s.hit_named(bx, by, tw, 84.0, id, t);
    }
    y += rows as f32 * 92.0 + 4.0;
    let days = (g.last_real - g.s.started_at) as f64 / 86_400_000.0;
    s.text(X + 2.0, y + 14.0, 9.5, 2, DIM, &format!("{} {:.1} · SPAM TO SATS {}", if en { "CAMPAIGN DAY" } else { "DÍA DE CAMPAÑA" }, days.max(0.0), app_version()));
    y + 30.0
}

pub fn goals(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let e = g.era();
    let mut y = title(s, &format!("{} · ERA {:02}/{}", e.year, g.s.era + 1, ERAS.len()), e.title.get(en));
    y = s.para(X + 2.0, y + 6.0, 12.5, 18.0, 50, 9, SOFT, e.story.get(en)) + 6.0;
    let current = g.current_goal();
    for (i, gd) in e.goals.iter().enumerate() {
        let (v, n) = g.goal_progress(gd.goal);
        let done = v >= n;
        let cur = current == Some(i);
        let accent = if done { GREEN } else if cur { AMBER } else { DIM };
        s.card(X, y, WW, 84.0, accent);
        s.rect(X + 14.0, y + 12.0, 20.0, 20.0, 5.0, &alpha(accent, 0.16));
        if done {
            s.icon(Icon::Check, X + 24.0, y + 22.0, 12.0, GREEN);
        } else {
            s.text(X + 24.0, y + 27.0, 13.0, 8, accent, &format!("{}", i + 1));
        }
        s.text_w(X + 42.0, y + 27.0, 13.5, 1, if done { GREEN } else { TEXT }, gd.title.get(en), WW - 56.0);
        s.para(X + 14.0, y + 47.0, 11.0, 14.5, 54, 2, SOFT, gd.why.get(en));
        s.seg_bar(X + 14.0, y + 70.0, WW - 28.0, 6.0, if n > 0.0 { (v / n) as f32 } else { 0.0 }, 30, if done { GREEN } else { AMBER });
        if cur {
            if let Some(msg) = g.goal_blocked(gd.goal) {
                s.rect(X + 10.0, y + 38.0, WW - 20.0, 30.0, 4.0, "#2A1016");
                s.para(X + 14.0, y + 50.0, 10.5, 13.0, 56, 2, RED, &msg);
            } else if let Some(t) = g.goal_eta(gd.goal) {
                s.text(X + WW - 14.0, y + 14.0, 8.5, 7, DIM, &format!("≈ {}", fmt_duration(t, en)));
            }
        }
        y += 92.0;
    }
    if current.is_none() && g.s.era + 1 < ERAS.len() {
        s.button(X, y + 2.0, WW, 48.0, if en { "Travel to the next era" } else { "Viajar a la siguiente era" }, "next_era", Btn::Go);
        y += 60.0;
    } else if current.is_none() && !g.s.done {
        s.button(X, y + 2.0, WW, 48.0, if en { "Finish the campaign" } else { "Terminar la campaña" }, "next_era", Btn::Go);
        y += 60.0;
    }
    // Checkpoint questions.
    let quizzes = quizzes_for(g.s.era);
    if !quizzes.is_empty() {
        y = section(s, y, if en { "CHECKPOINT QUESTIONS · OPTIONAL" } else { "PREGUNTAS DE CONTROL · OPCIONALES" });
    }
    for (qn, q) in quizzes.into_iter().enumerate() {
        let done = g.quiz_done_n(g.s.era, qn);
        let qlines = wrap(q.q.get(en), 46);
        let elines = wrap(q.explain.get(en), 54).len().max(2) as f32;
        let ch = 22.0 + qlines.len() as f32 * 18.0 + if done { 36.0 + elines * 15.0 } else { 3.0 * 44.0 + 30.0 };
        s.card(X, y, WW, ch, if done { GREEN } else { PURPLE });
        let mut yy = y + 26.0;
        for l in &qlines {
            s.text(X + 14.0, yy, 13.5, 1, TEXT, l);
            yy += 18.0;
        }
        if done {
            s.icon(Icon::Check, X + 22.0, yy + 6.0, 12.0, GREEN);
            s.text_w(X + 34.0, yy + 10.0, 12.0, 1, GREEN, q.options[q.answer as usize].get(en), WW - 48.0);
            s.para(X + 14.0, yy + 30.0, 11.0, 15.0, 54, 99, SOFT, q.explain.get(en));
        } else {
            let wrong = g.quiz_note.filter(|(e, _)| *e == g.s.era * 16 + qn).map(|(_, c)| c);
            for (i, o) in q.options.iter().enumerate() {
                s.button(X + 14.0, yy, WW - 28.0, 38.0, o.get(en), &format!("quiz:{qn}:{i}"), if wrong == Some(i as u8) { Btn::Danger } else { Btn::Plain });
                yy += 44.0;
            }
            let hint = if wrong.is_some() {
                if en { "Not quite. Think about it and try another answer." } else { "No exactamente. Piénsalo y prueba otra respuesta." }
            } else if en {
                "No prize: just checking you got the idea."
            } else {
                "Sin premio: solo para comprobar que la idea queda clara."
            };
            s.text_w(X + 14.0, yy + 10.0, 10.5, 0, if wrong.is_some() { RED } else { DIM }, hint, WW - 28.0);
        }
        y += ch + 8.0;
    }
    if let Some(f) = e.film {
        s.button(X, y + 2.0, WW, 42.0, if en { "Watch this era's opening film" } else { "Ver la cinemática inicial de esta era" }, &format!("film:{f}"), Btn::Plain);
        y += 52.0;
    }
    if let Some(f) = crate::cinema::outro_for(e.id) {
        if g.p.seen.iter().any(|x| x == f.id) {
            s.button(X, y + 2.0, WW, 42.0, if en { "Watch this era's closing film" } else { "Ver la cinemática final de esta era" }, &format!("film:{}", f.id), Btn::Plain);
            y += 52.0;
        }
    }
    y + 10.0
}

pub fn achievements(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "FIELD JOURNAL" } else { "CUADERNO DE CAMPO" }, &format!("{} · {}/{}", if en { "Achievements" } else { "Logros" }, g.s.achievements.len(), ACHIEVEMENTS.len()));
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 2, SOFT, if en { "Each achievement unlocks a small permanent upgrade related to what you did." } else { "Cada logro desbloquea una pequeña mejora permanente relacionada con lo que hiciste." }) + 4.0;
    for a in ACHIEVEMENTS {
        let done = g.s.achievements.iter().any(|x| x == a.id);
        let (v, n) = g.ach_progress(a);
        let perk = crate::perks::perk_for(a.id);
        let col = if done { GREEN } else { DIM };
        // The description is shown whole: the card grows with it.
        let lines = wrap(a.text.get(en), 46);
        let more = 14.0 * lines.len().saturating_sub(1) as f32;
        s.card(X, y, WW, 92.0 + more, col);
        s.rect(X + 12.0, y + 12.0, 34.0, 34.0, 8.0, &alpha(if done { GREEN } else { "#3A4E70" }, 0.16));
        s.icon(perk.map(|p| p.icon).unwrap_or(Icon::Star), X + 29.0, y + 29.0, 20.0, if done { GREEN } else { "#5E6D86" });
        s.text_w(X + 56.0, y + 25.0, 13.5, 1, if done { GREEN } else { TEXT }, a.title.get(en), WW - 70.0);
        for (k, l) in lines.iter().enumerate() {
            s.text_w(X + 56.0, y + 42.0 + 14.0 * k as f32, 10.5, 0, SOFT, l, WW - 70.0);
        }
        let y2 = y + more;
        s.seg_bar(X + 14.0, y2 + 54.0, WW - 28.0, 5.0, if n > 0.0 { (v / n) as f32 } else { 0.0 }, 34, if done { GREEN } else { AMBER });
        if let Some(p) = perk {
            s.icon(if done { Icon::Check } else { Icon::Lock }, X + 20.0, y2 + 75.0, 10.0, if done { AMBER } else { DIM });
            s.text_w(X + 32.0, y2 + 79.0, 10.5, 1, if done { AMBER } else { DIM }, &format!("{} · {}", p.name.get(en), p.text.get(en)), WW - 46.0);
        }
        y += 98.0 + more;
    }
    y + 10.0
}

pub fn films(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "CINEMA · ES / EN AUDIO" } else { "CINE · AUDIO ES / EN" }, if en { "Screening room" } else { "Cinemateca" });
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 9, SOFT, if en { "Every era has two films: one sets up the problem and sends you to try it; the other, at the end, tells what really happened." } else { "Cada era tiene dos cinemáticas: una plantea el problema y te lleva a probarlo; la otra, al final, cuenta lo que pasó de verdad." }) + 4.0;
    // In the order of the campaign: each era's opening film, then its closing one.
    let mut list: Vec<&crate::cinema::Film> = crate::cinema::all_films().collect();
    list.sort_by_key(|f| (era_index(f.era).unwrap_or(0), crate::cinema::is_outro(f.id)));
    for f in list {
        let ei = era_index(f.era).unwrap_or(0);
        let outro = crate::cinema::is_outro(f.id);
        let unlocked = if outro { ei < g.s.era || g.p.seen.iter().any(|x| x == f.id) || (ei == g.s.era && !g.s.visiting && g.era_complete()) } else if f.id == "attack" { crate::attack::unlocked(g) } else { ei <= g.s.era };
        let col = if !unlocked { DIM } else if outro { GREEN } else { AMBER };
        s.card(X, y, WW, 72.0, col);
        s.rect(X + 14.0, y + 16.0, 40.0, 40.0, 8.0, if !unlocked { BG2 } else if outro { "#0E2219" } else { AMBER_D });
        s.icon(if unlocked { Icon::Play } else { Icon::Lock }, X + 34.0, y + 36.0, 18.0, col);
        s.text_w(X + 64.0, y + 26.0, 14.0, 1, if unlocked { TEXT } else { DIM }, f.title, WW - 78.0);
        let sub = if outro {
            (if !unlocked { if en { "Closing film: complete the era to see it" } else { "Final: completa la era para verla" } } else if en { "Closing film: what really happened" } else { "Final: lo que pasó de verdad" }).to_string()
        } else {
            format!("{} {}", if en { "You try:" } else { "Pruebas:" }, f.mechanic.get(en))
        };
        s.text_w(X + 64.0, y + 43.0, 10.5, 0, SOFT, &sub, WW - 78.0);
        s.text(X + 64.0, y + 60.0, 8.5, 2, DIM, &format!("ERA {:02} · {} · {}", ei + 1, ERAS[ei].year, if outro { if en { "END" } else { "FINAL" } } else if ERAS[ei].film != Some(f.id) { "EXTRA" } else if en { "START" } else { "INICIO" }));
        if unlocked {
            s.hit_named(X, y, WW, 72.0, &format!("film:{}", f.id), f.title);
        }
        y += 80.0;
    }
    y + 10.0
}

fn toggle_row(s: &mut Scene, y: f32, label: &str, value: &str, on: bool, id: &str) -> f32 {
    s.rect(X, y, WW, 46.0, 8.0, PANEL);
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 45.0, 8.0, 1.0, EDGE);
    s.text_w(X + 14.0, y + 28.0, 13.5, 1, TEXT, label, WW - 120.0);
    let px = X + WW - 62.0;
    s.rect(px, y + 12.0, 48.0, 22.0, 11.0, if on { GREEN_D } else { "#1A2232" });
    s.stroke_rect(px + 0.5, y + 12.5, 47.0, 21.0, 11.0, 1.0, if on { GREEN } else { DIM });
    s.dot(if on { px + 36.0 } else { px + 12.0 }, y + 23.0, 7.5, if on { GREEN } else { DIM });
    s.text_w(px - 8.0, y + 27.0, 10.0, 7, if on { GREEN } else { DIM }, value, 90.0);
    s.hit_named(X, y, WW, 46.0, id, &format!("{label}: {value}"));
    y + 52.0
}

pub fn settings(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, "CONFIG", if en { "Settings" } else { "Ajustes" });
    s.button(X, y, WW, 46.0, if en { "Language: English  ›  Español" } else { "Idioma: Español  ›  English" }, "language", Btn::Plain);
    y += 54.0;
    let orientation = match g.p.orientation {
        1 => if en { "Orientation: Portrait" } else { "Orientación: Vertical" },
        2 => if en { "Orientation: Landscape" } else { "Orientación: Horizontal" },
        _ => if en { "Orientation: Auto" } else { "Orientación: Automática" },
    };
    s.button(X, y, WW, 46.0, orientation, "orientation", Btn::Plain);
    y += 54.0;
    if cfg!(target_arch = "wasm32") && !cfg!(feature = "ios_app") {
        y = s.para(X + 2.0, y, 10.5, 15.0, 58, 3, DIM,
            if en { "On browsers that cannot lock orientation, turn your device to use landscape." }
            else { "Si el navegador no permite fijar la orientación, gira el dispositivo para jugar en horizontal." }) + 8.0;
    }
    let (yes, no) = if en { ("ON", "OFF") } else { ("SÍ", "NO") };
    let v = |b: bool| if b { yes } else { no };
    y = section(s, y, "AUDIO");
    y = toggle_row(s, y, if en { "Sound effects" } else { "Efectos de sonido" }, v(!g.p.muted), !g.p.muted, "audio");
    y = toggle_row(s, y, if en { "Background music" } else { "Música de fondo" }, v(g.p.music), g.p.music, "music");
    if cfg!(not(target_arch = "wasm32")) {
        y = toggle_row(s, y, if en { "Room tone (fans, machines)" } else { "Sonido de la sala (ventiladores)" }, v(g.p.ambient), g.p.ambient, "ambient");
    }
    y = section(s, y + 4.0, if en { "DISPLAY & PLAY" } else { "PANTALLA Y JUEGO" });
    y = toggle_row(s, y, if en { "Play chapter films by themselves" } else { "Vídeo automático al empezar capítulo" }, v(g.p.autofilm), g.p.autofilm, "autofilm");
    y = toggle_row(s, y, if en { "Cinematic narration" } else { "Narración de cinemáticas" }, v(g.p.voice), g.p.voice, "voice");
    if cfg!(not(target_arch = "wasm32")) {
        y = toggle_row(s, y, if en { "Vibration on taps" } else { "Vibración al tocar" }, v(g.p.haptics), g.p.haptics, "haptics");
        y = toggle_row(s, y, if en { "Keep the screen awake" } else { "Mantener la pantalla encendida" }, v(g.p.awake), g.p.awake, "awake");
        y = toggle_row(s, y, if en { "Full screen" } else { "Pantalla completa" }, v(g.p.fullscreen), g.p.fullscreen, "fullscreen");
    }
    y = toggle_row(s, y, if en { "Reduced motion" } else { "Movimiento reducido" }, v(g.p.reduced), g.p.reduced, "motion");
    y = section(s, y + 4.0, if en { "SIMULATION" } else { "SIMULACIÓN" });
    s.button(X, y, WW, 46.0, &format!("{}: {}", if en { "Offline simulation ticks" } else { "Ticks de simulación sin conexión" }, g.p.offline_ticks), "offline_ticks", Btn::Plain);
    y = s.para(X + 2.0, y + 60.0, 10.5, 15.0, 58, 4, DIM, if en {
        "More ticks give finer results when catching up. Fewer ticks finish sooner with less precision. Both simulate the same time away."
    } else {
        "Más ticks dan resultados más precisos al volver. Menos ticks terminan antes con menos precisión. Ambos simulan el mismo tiempo de ausencia."
    }) + 12.0;
    s.button(X, y, WW, 46.0, &format!("{}: {} ms", if en { "UI update interval" } else { "Intervalo de actualización visual" }, g.p.ui_interval_ms), "ui_interval", Btn::Plain);
    y = s.para(X + 2.0, y + 60.0, 10.5, 15.0, 58, 4, DIM, if en {
        "A shorter interval makes animations smoother but uses more battery. This does not change mining speed."
    } else {
        "Un intervalo menor da más fluidez, pero consume más batería. No cambia la velocidad de minado."
    }) + 12.0;
    if cfg!(not(target_arch = "wasm32")) {
        y = s.para(X + 2.0, y + 8.0, 10.5, 15.0, 58, 9, DIM, if en { "With the game closed, your phone tells you when the node goes down, miners stop or the power is cut, unless a watchdog deals with it. If no alert ever arrives, allow notifications for Spam to Sats in Android's settings." } else { "Con el juego cerrado, el móvil te avisa cuando se cae el nodo, se paran mineros o hay un apagón, salvo que un watchdog lo resuelva. Si no te llega ningún aviso, permite las notificaciones de Spam to Sats en los ajustes de Android." }) + 8.0;
    }
    y = section(s, y, if en { "BACKUP & RESET" } else { "COPIA Y REINICIO" });
    s.button(X, y, WW / 2.0 - 4.0, 44.0, if en { "Export save" } else { "Exportar partida" }, "export", Btn::Plain);
    s.button(X + WW / 2.0 + 4.0, y, WW / 2.0 - 4.0, 44.0, if en { "Import save" } else { "Importar partida" }, "import", Btn::Plain);
    y += 54.0;
    let armed = now - g.reset_at < 3000;
    s.button(X, y, WW, 42.0, if armed { if en { "Tap again to ERASE the campaign" } else { "Toca otra vez para BORRAR la campaña" } } else if en { "Erase campaign…" } else { "Borrar campaña…" }, if armed { "reset_yes" } else { "reset_ask" }, Btn::Danger);
    y += 58.0;
    y = s.para(X + 2.0, y, 11.0, 16.0, 56, 9, SOFT, if en {
        "Spam to Sats simulates mining; it does not mine on Bitcoin's network. Bitcoin block searches use real SHA-256d with a reduced target, and Hashcash uses SHA-1. Some background systems use statistical approximations. All rewards are simulated. Offline progress starts with a 24-hour limit."
    } else {
        "Spam to Sats simula la minería; no mina en la red de Bitcoin. La búsqueda de bloques Bitcoin usa SHA-256d real con un objetivo reducido, y Hashcash usa SHA-1. Algunos sistemas en segundo plano usan aproximaciones estadísticas. Todas las recompensas son simuladas. El progreso sin conexión empieza con un límite de 24 horas."
    });
    s.text(X + 2.0, y + 12.0, 9.0, 2, DIM, &format!("SPAM TO SATS {} · RUST + WASM CORE · FONTS: OFL", app_version()));
    s.hit(X, y - 4.0, WW, 26.0, "devtap");
    y += 30.0;
    if g.p.dev {
        y = section(s, y, if en { "DEVELOPER TOOLS" } else { "HERRAMIENTAS DE DESARROLLO" });
        let fast = g.s.speed == DEV_SPEED;
        let items = [
            ("dev:h1", g.t("+1 hora", "+1 hour")),
            ("dev:h24", g.t("+24 horas", "+24 hours")),
            ("dev:btc", g.t("+BTC", "+BTC")),
            ("dev:x1000", if fast { g.t("Reloj ×1000: SÍ", "Clock ×1000: ON") } else { g.t("Reloj ×1000", "Clock ×1000") }),
            ("dev:goal", g.t("Cumplir objetivo", "Complete goal")),
            ("dev:era", g.t("Saltar de era", "Skip era")),
            ("dev:ms", g.t("Siguiente hito", "Next milestone")),
            ("dev:speeds", g.t("Todos los relojes", "All clocks")),
            ("dev:faultnode", g.t("Tirar el nodo", "Crash the node")),
            ("dev:faultdev", g.t("Tirar un minero", "Crash a miner")),
            ("dev:outage", g.t("Provocar un apagón", "Cause a power cut")),
        ];
        let bw = (WW - 8.0) / 2.0;
        for (i, (id, label)) in items.iter().enumerate() {
            s.button(X + (i % 2) as f32 * (bw + 8.0), y + (i / 2) as f32 * 46.0, bw, 40.0, label, id, Btn::Danger);
        }
        y += (items.len().div_ceil(2) as f32) * 46.0 + 4.0;
        y = s.para(X + 2.0, y + 10.0, 10.5, 15.0, 58, 4, DIM, if en { "«Complete goal» handles goals that are not a matter of waiting; for heights and blocks use the ×1000 clock or +24 hours. Tap the version line seven times to hide this." } else { "«Cumplir objetivo» resuelve los objetivos que no son de esperar; para alturas y bloques usa el reloj ×1000 o +24 horas. Toca siete veces la línea de versión para ocultar esto." });
    }
    y + 10.0
}

pub fn era_log(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "TIMELINE" } else { "CRONOLOGÍA" }, if en { "Campaign" } else { "Campaña" });
    let front = g.campaign_era();
    if g.s.visiting {
        s.rect(X, y, WW, 58.0, 8.0, "#171230");
        s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 57.0, 8.0, 1.0, PURPLE);
        s.text_w(X + 14.0, y + 20.0, 9.5, 2, PURPLE, &format!("{} · {}", if en { "REPLAYING" } else { "REJUGANDO" }, g.era().title.get(en).to_uppercase()), WW - 28.0);
        s.text_w(X + 14.0, y + 38.0, 10.5, 0, SOFT, if en { "The campaign keeps mining without you." } else { "La campaña sigue minando sin ti." }, WW - 160.0);
        s.button(X + WW - 142.0, y + 26.0, 130.0, 24.0, if en { "Back to campaign" } else { "Volver a la campaña" }, "lab:home", Btn::Go);
        y += 66.0;
    } else if front > 0 {
        y = s.para(X + 2.0, y + 4.0, 10.5, 15.0, 58, 6, DIM, if en {
            "You can replay every chapter you have left behind. Each one is a copy that keeps its state: you start with empty pockets and the machines of the time. Meanwhile your campaign keeps mining, as when you close the game."
        } else {
            "Puedes rejugar todos los capítulos que ya has dejado atrás. Cada uno es una copia que guarda su estado: empiezas con los bolsillos vacíos y las máquinas de la época. Mientras tanto tu campaña sigue minando, como cuando cierras el juego."
        }) + 6.0;
    }
    for (i, e) in ERAS.iter().enumerate() {
        let here = g.s.visiting && i == g.s.era;
        let state = if here { 1 } else if i < front || g.s.done { 2 } else if i == front { 1 } else { 0 };
        let col = if state == 2 { GREEN } else if state == 1 { AMBER } else { DIM };
        // Rail.
        if i + 1 < ERAS.len() {
            s.line(X + 22.0, y + 36.0, X + 22.0, y + 58.0, 2.0, if state == 2 { GREEN } else { "#223048" });
        }
        s.dot(X + 22.0, y + 23.0, 13.0, &alpha(col, 0.16));
        s.ring(X + 22.0, y + 23.0, 13.0, 1.5, col);
        if state == 2 {
            s.icon(Icon::Check, X + 22.0, y + 23.0, 12.0, GREEN);
        } else {
            s.text(X + 22.0, y + 28.0, 15.0, 9, col, &format!("{}", i + 1));
        }
        let t = if state == 0 && i > front + 1 { "? ? ?" } else { e.title.get(en) };
        s.text_w(X + 46.0, y + 20.0, 13.0, 1, if state == 0 { DIM } else { TEXT }, t, WW - 96.0);
        let kind = match e.kind {
            Kind::Mail => "Hashcash",
            Kind::Chain | Kind::Rush | Kind::Tempo => if en { "Workshop" } else { "Taller" },
            Kind::Lab => if en { "Lab · 10 s / 20 blocks" } else { "Laboratorio · 10 s / 20 bloques" },
            Kind::Main => "Mainnet · 10 min / 2016",
        };
        s.text(X + 46.0, y + 37.0, 9.0, 2, if here { PURPLE } else { SOFT }, &if here { format!("{kind} · {}", if en { "YOU ARE HERE" } else { "ESTÁS AQUÍ" }) } else { kind.to_string() });
        if g.can_replay(i) {
            let kept = g.has_slot(i);
            let bw = if kept { 78.0 } else { 86.0 };
            s.button(X + WW - bw, y + 9.0, bw, 28.0, if kept { if en { "Continue" } else { "Continuar" } } else if en { "Replay" } else { "Rejugar" }, &format!("lab:go:{i}"), Btn::Plain);
            if kept {
                s.button(X + WW - bw - 70.0, y + 9.0, 64.0, 28.0, if en { "Restart" } else { "De cero" }, &format!("lab:new:{i}"), Btn::Plain);
            }
        } else {
            s.text(X + WW - 4.0, y + 30.0, 22.0, 11, col, e.year);
        }
        y += 54.0;
    }
    y = section(s, y, if en { "MILESTONES AND CURIOSITIES · REAL BLOCKS" } else { "HITOS Y CURIOSIDADES · BLOQUES REALES" });
    for (i, m) in MILESTONES.iter().enumerate() {
        let seen = g.s.ms_done.iter().any(|x| x == m.id);
        let bonus = g.s.ms_bonus.iter().any(|x| x == m.id);
        s.card(X, y, WW, 46.0, if bonus { GREEN } else if seen { CYAN } else { DIM });
        if seen {
            s.text_w(X + 14.0, y + 20.0, 12.5, 1, TEXT, m.title.get(en), WW - 110.0);
            s.text(X + 14.0, y + 36.0, 9.0, 2, SOFT, &format!("#{} · {}", fmt_int(m.height, en), m.date.get(en)));
            s.text(X + WW - 12.0, y + 28.0, 9.0, 7, if bonus { GREEN } else { DIM }, &if bonus { format!("+{:.0} %", m.bonus() * 100.0) } else if en { "read again".to_string() } else { "releer".to_string() });
            s.hit_named(X, y, WW, 46.0, &format!("msview:{i}"), m.title.get(en));
        } else {
            s.icon(Icon::Lock, X + 22.0, y + 23.0, 12.0, DIM);
            s.text(X + 40.0, y + 27.0, 11.0, 2, DIM, &format!("{} #{}", if en { "BLOCK" } else { "BLOQUE" }, fmt_int(m.height, en)));
        }
        y += 52.0;
    }
    y + 10.0
}

pub fn glossary(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let unlocked = GLOSSARY.iter().filter(|e| e.era <= g.s.era).count();
    let mut y = title(s, if en { "GLOSSARY" } else { "GLOSARIO" }, &format!("{} · {}/{}", if en { "Glossary" } else { "Glosario" }, unlocked, GLOSSARY.len()));
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 2, SOFT, if en { "Ideas appear here as the campaign introduces them." } else { "Las ideas aparecen aquí a medida que la campaña las presenta." }) + 4.0;
    for (gi, e) in GLOSSARY.iter().enumerate() {
        if e.era <= g.s.era {
            let lines = wrap(e.text.get(en), 54);
            let key = format!("g:{gi}");
            let long = lines.len() > 2;
            let open = !long || g.expanded_card.as_deref() == Some(key.as_str());
            let shown = if open { lines.len() } else { 2 };
            let ch = 38.0 + shown as f32 * 15.5 + if long { 20.0 } else { 0.0 };
            s.card(X, y, WW, ch, CYAN);
            s.text_w(X + 14.0, y + 24.0, 14.0, 1, CYAN, e.term.get(en), WW - 28.0);
            let mut yy = y + 43.0;
            for l in lines.iter().take(shown) {
                s.text(X + 14.0, yy, 11.0, 0, TEXT, l);
                yy += 15.5;
            }
            if long {
                let lbl = if open { if en { "Hide ▴" } else { "Ocultar ▴" } } else if en { "Read more ▾" } else { "Leer más ▾" };
                s.text(X + 14.0, yy + 3.0, 10.0, 1, CYAN, lbl);
                s.hit_named(X, y, WW, ch, &format!("card:toggle:{key}"), &format!("{} · {lbl}", e.term.get(en)));
            }
            y += ch + 8.0;
        } else {
            s.rect(X, y, WW, 34.0, 8.0, BG2);
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 33.0, 8.0, 1.0, "#1A2434");
            s.icon(Icon::Lock, X + 20.0, y + 17.0, 11.0, DIM);
            s.text(X + 36.0, y + 21.0, 11.0, 0, DIM, &format!("{} {} ({})", if en { "Unlocks in era" } else { "Se desbloquea en la era" }, e.era + 1, ERAS[e.era].year));
            y += 40.0;
        }
    }
    y + 10.0
}

pub fn stats(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "LOGBOOK" } else { "BITÁCORA" }, if en { "Statistics" } else { "Estadísticas" });
    if g.s.done {
        s.rect(X, y, WW, 70.0, 10.0, "#0F2418");
        s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 69.0, 10.0, 1.5, GREEN);
        s.icon(Icon::Trophy, X + 34.0, y + 35.0, 30.0, GREEN);
        s.text(X + 64.0, y + 30.0, 16.0, 1, GREEN, if en { "Campaign complete" } else { "Campaña completada" });
        s.text_w(X + 64.0, y + 50.0, 11.0, 0, SOFT, if en { "From a 1997 stamp to the 2028 halving." } else { "De un sello de 1997 al halving de 2028." }, WW - 78.0);
        y += 80.0;
    }
    let days = (g.last_real - g.s.started_at) as f64 / 86_400_000.0;
    let best_hash = if g.s.best_zero_bits > 0 {
        format!("{}b · {}…", g.s.best_zero_bits, &g.s.best_hash_hex[..g.s.best_hash_hex.len().min(6)])
    } else {
        "—".to_string()
    };
    let tiles = [
        (g.t("DÍAS DE CAMPAÑA", "CAMPAIGN DAYS"), format!("{:.1}", days.max(0.0)), TEXT),
        (g.t("ERA", "ERA"), format!("{}/{}", g.s.era + 1, ERAS.len()), AMBER),
        (g.t("HASHES A MANO", "HASHES BY HAND"), fmt_int(g.s.manual_hashes, en), AMBER),
        (g.t("MEJOR HASH REAL", "BEST REAL HASH"), best_hash, GREEN),
        (g.t("MEJOR COMBO", "BEST COMBO"), format!("×{}", g.s.best_combo), GREEN),
        (g.t("CORREOS ENVIADOS", "EMAILS SENT"), fmt_int(g.s.emails_total, en), CYAN),
        (g.t("BLOQUES DEL TALLER", "WORKSHOP BLOCKS"), g.s.chain_best.to_string(), CYAN),
        (g.t("BLOQUES PROPIOS", "OWN BLOCKS"), fmt_int(g.s.total_own, en), AMBER),
        (g.t("TRANSACCIONES EN LA CADENA ≈", "TRANSACTIONS ON THE CHAIN ≈"), if g.kind() == Kind::Main { fmt_int(chain_txs(g.core.height()) as u64, en) } else { "0".to_string() }, CYAN),
        (g.t("CORTES DE INTERNET", "INTERNET OUTAGES"), fmt_int(g.s.net_outages, en), RED),
        (g.t("BLOQUES DE OTROS", "OTHERS' BLOCKS"), fmt_int(g.s.total_net, en), SOFT),
        (g.t("BLOQUES HUÉRFANOS", "STALE BLOCKS"), fmt_int(g.s.total_stale, en), RED),
        (g.t("REAJUSTES VISTOS", "RETARGETS SEEN"), fmt_int(g.s.retargets, en), CYAN),
        (g.t("HALVINGS VIVIDOS", "HALVINGS LIVED"), g.s.halvings.to_string(), PURPLE),
        (g.t("PREGUNTAS ACERTADAS", "QUESTIONS RIGHT"), format!("{}/{}", g.s.quiz.len(), QUIZ.len()), GREEN),
        (g.t("REINICIOS A MANO", "RESTARTS BY HAND"), fmt_int(g.s.restarts, en), RED),
        (g.t("REINICIOS DEL WATCHDOG", "WATCHDOG RESTARTS"), fmt_int(g.s.auto_restarts, en), GREEN),
        (g.t("HORAS SIN MINAR", "HOURS NOT MINING"), format!("{:.1}", g.s.down_seconds / 3600.0), RED),
        (g.t("HALLADOS PARA EL POOL", "FOUND FOR THE POOL"), fmt_int(g.s.pool_found, en), CYAN),
        (g.t("APAGONES", "POWER CUTS"), fmt_int(g.s.outages, en), RED),
    ];
    let tw = (WW - 8.0) / 2.0;
    for (i, (l, v, c)) in tiles.iter().enumerate() {
        s.lcd(X + (i % 2) as f32 * (tw + 8.0), y + (i / 2) as f32 * 56.0, tw, 50.0, l, v, c);
    }
    y += tiles.len().div_ceil(2) as f32 * 56.0 + 4.0;
    y = section(s, y, if en { "SIMULATED BTC" } else { "BTC SIMULADOS" });
    for (l, v) in [
        (g.t("En la cartera", "In the wallet"), fmt_btc(g.s.wallet, en)),
        (g.t("Ganados en total", "Earned in total"), fmt_btc(g.s.total_earned, en)),
        (g.t("De ello, comisiones", "Of which fees"), fmt_btc(g.s.total_fees, en)),
        (g.t("De ello, pagado por pools", "Of which paid by pools"), fmt_btc(g.s.total_pool, en)),
    ] {
        s.rect(X, y, WW, 28.0, 5.0, BG2);
        s.text(X + 12.0, y + 19.0, 11.5, 0, SOFT, &l);
        s.text(X + WW - 12.0, y + 19.0, 11.5, 7, AMBER, &v);
        y += 31.0;
    }
    y + 10.0
}

/// Everything you can read about the upgrades reached so far.
pub fn library(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "LIBRARY" } else { "BIBLIOTECA" }, if en { "What each upgrade is" } else { "Qué es cada mejora" });
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 3, SOFT, if en { "The real-world story behind each research project and each machine. Entries appear when you reach their era." } else { "La historia real detrás de cada investigación y de cada máquina. Las entradas aparecen al llegar a su era." }) + 4.0;
    let entry = |g: &Game, s: &mut Scene, y: &mut f32, name: &str, sub: &str, id: &str, col: &str, owned: bool| {
        let Some(l) = learn(id) else { return };
        let lines = wrap(l.get(en), 54);
        let key = format!("lib:{id}");
        let long = lines.len() > 2;
        let open = !long || g.expanded_card.as_deref() == Some(key.as_str());
        let shown = if open { lines.len() } else { 2 };
        let ch = 50.0 + shown as f32 * 15.5 + if long { 20.0 } else { 0.0 };
        s.card(X, *y, WW, ch, col);
        s.text_w(X + 14.0, *y + 23.0, 14.0, 1, col, name, WW - 110.0);
        if owned {
            s.icon(Icon::Check, X + WW - 20.0, *y + 18.0, 11.0, GREEN);
        }
        s.text_w(X + 14.0, *y + 38.0, 9.0, 2, DIM, sub, WW - 28.0);
        let mut yy = *y + 56.0;
        for line in lines.iter().take(shown) {
            s.text(X + 14.0, yy, 11.0, 0, TEXT, line);
            yy += 15.5;
        }
        if long {
            let lbl = if open { if en { "Hide ▴" } else { "Ocultar ▴" } } else if en { "Read more ▾" } else { "Leer más ▾" };
            s.text(X + 14.0, yy + 3.0, 10.0, 1, col, lbl);
            s.hit_named(X, *y, WW, ch, &format!("card:toggle:{key}"), &format!("{name} · {lbl}"));
        }
        *y += ch + 8.0;
    };
    y = section(s, y, if en { "RESEARCH" } else { "INVESTIGACIÓN" });
    let mut locked = 0;
    for r in RESEARCH {
        if r.era <= g.s.era {
            entry(g, s, &mut y, r.title.get(en), &format!("{} · {}", ERAS[r.era].year, r.effect_text.get(en)), r.id, CYAN, g.has(r.id));
        } else {
            locked += 1;
        }
    }
    y = section(s, y, "HARDWARE");
    for (i, h) in HARDWARE.iter().enumerate() {
        if h.era <= g.s.era {
            entry(g, s, &mut y, h.name.get(en), &format!("{} · {}", ERAS[h.era].year, h.note.get(en)), h.id, AMBER, g.s.hw[i] > 0);
        } else {
            locked += 1;
        }
    }
    if locked > 0 {
        s.icon(Icon::Lock, X + 10.0, y + 10.0, 11.0, DIM);
        s.text(X + 24.0, y + 14.0, 11.0, 0, DIM, &format!("{locked} {}", if en { "more entries in later eras" } else { "entradas más en eras posteriores" }));
        y += 26.0;
    }
    y + 10.0
}

/// Every question met so far, with its answer and why: the era checkpoints
/// and the ones on the milestone cards.
pub fn quizzes(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = title(s, if en { "QUESTIONS" } else { "PREGUNTAS" }, if en { "Go over them again" } else { "Repásalas cuando quieras" });
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 3, SOFT, if en { "The questions of the eras you have been through and of the milestone cards you have seen, each with its answer and the reason." } else { "Las preguntas de las eras por las que has pasado y de las tarjetas de hitos que has visto, cada una con su respuesta y el porqué." }) + 4.0;
    let entry = |s: &mut Scene, y: &mut f32, tag: &str, q: &str, answer: Option<(&str, &str)>, right: bool| {
        let ql = wrap(q, 46);
        let (al, el) = match answer {
            Some((a, e)) => (wrap(a, 48), wrap(e, 54)),
            None => (Vec::new(), Vec::new()),
        };
        let ch = 40.0 + ql.len() as f32 * 18.0 + if answer.is_some() { 6.0 + al.len() as f32 * 16.0 + 6.0 + el.len() as f32 * 15.0 } else { 20.0 };
        let col = if right { GREEN } else if answer.is_some() { CYAN } else { PURPLE };
        s.card(X, *y, WW, ch, col);
        s.text_w(X + 14.0, *y + 20.0, 9.0, 2, DIM, tag, WW - 28.0);
        let mut yy = *y + 42.0;
        for l in &ql {
            s.text(X + 14.0, yy, 13.5, 1, TEXT, l);
            yy += 18.0;
        }
        if answer.is_some() {
            yy += 6.0;
            s.icon(Icon::Check, X + 20.0, yy - 4.0, 11.0, GREEN);
            for l in &al {
                s.text(X + 34.0, yy, 12.0, 1, GREEN, l);
                yy += 16.0;
            }
            yy += 6.0;
            for l in &el {
                s.text(X + 14.0, yy, 11.0, 0, SOFT, l);
                yy += 15.0;
            }
        } else {
            s.text(X + 14.0, yy + 4.0, 11.0, 0, PURPLE, if en { "Not answered yet: it is in More → Goals." } else { "Aún sin responder: está en Más → Objetivos." });
        }
        *y += ch + 8.0;
    };
    y = section(s, y, if en { "ERA QUESTIONS" } else { "PREGUNTAS DE CADA ERA" });
    for era in 0..=g.s.era.min(ERAS.len() - 1) {
        for (qn, q) in quizzes_for(era).into_iter().enumerate() {
            let done = g.quiz_done_n(era, qn);
            let tag = format!("{} · {}{}", ERAS[era].year, ERAS[era].title.get(en), if done { "" } else if era < g.s.era { if en { " · NOT ANSWERED" } else { " · SIN RESPONDER" } } else { "" });
            // The open questions of the current era keep their answer hidden.
            let show = done || era < g.s.era;
            entry(s, &mut y, &tag, q.q.get(en), show.then(|| (q.options[q.answer as usize].get(en), q.explain.get(en))), done);
        }
    }
    let seen: Vec<&Milestone> = MILESTONES.iter().filter(|m| g.s.ms_done.iter().any(|x| x == m.id)).collect();
    if !seen.is_empty() {
        y = section(s, y, if en { "MILESTONE QUESTIONS" } else { "PREGUNTAS DE LOS HITOS" });
        for m in seen {
            let right = g.s.ms_bonus.iter().any(|x| x == m.id);
            let tag = format!("{} · {}", m.date.get(en), m.title.get(en));
            entry(s, &mut y, &tag, m.q.get(en), Some((m.options[m.answer as usize].get(en), m.explain.get(en))), right);
        }
    }
    let luck_seen: Vec<&LuckQuiz> = LUCK_QUIZ.iter().filter(|q| g.s.luck_done.iter().any(|x| x == q.id)).collect();
    if !luck_seen.is_empty() {
        y = section(s, y, if en { "UNLUCKY-STREAK QUESTIONS" } else { "PREGUNTAS DE MALA RACHA" });
        for q in luck_seen {
            let right = g.s.luck_bonus.iter().any(|x| x == q.id);
            let tag = format!("{} · {}", if en { "Randomness" } else { "Azar sin memoria" }, q.title.get(en));
            entry(s, &mut y, &tag, q.q.get(en), Some((q.options[q.answer as usize].get(en), q.explain.get(en))), right);
        }
    }
    y + 10.0
}

/// The version the APK is built as, extracted at build time from the Android
/// manifest so the number on screen stays in sync without embedding the XML.
pub fn app_version() -> &'static str {
    env!("ATLAS_VERSION")
}

/// The clock speeds: choose one you own, or buy the next. Drawn inside the
/// panel that opens from the clock at the top right. Returns the next y.
pub fn clock_panel(g: &mut Game, s: &mut Scene, y: f32, _now: i64) -> f32 {
    let en = g.en();
    let mut y = y;
    y = s.para(X + 2.0, y + 6.0, 11.5, 16.0, 54, 3, SOFT, if en {
        "Speed only makes simulated time pass faster. The 10-minute target, the 2,016-block retarget, hash rates and rewards never change."
    } else {
        "La velocidad solo acelera el tiempo simulado. El objetivo de 10 minutos, el reajuste cada 2.016 bloques, los H/s y las recompensas no cambian."
    }) + 4.0;
    let bw = (WW - 6.0 * 3.0) / 4.0;
    for (i, sd) in SPEEDS.iter().enumerate() {
        let bx = X + (i % 4) as f32 * (bw + 6.0);
        let by = y + (i / 4) as f32 * 66.0;
        let owned = g.s.speeds.contains(&sd.x);
        let active = g.s.speed == sd.x;
        let price = g.speed_price(sd.x);
        let afford = price.is_some_and(|p| p <= g.s.wallet);
        let (bg, edge, fg) = if active {
            (GREEN, "#B4FFD9", INK)
        } else if owned {
            (PANEL2, GREEN, TEXT)
        } else if afford {
            (AMBER_D, AMBER, AMBER)
        } else {
            (BG2, "#1A2434", DIM)
        };
        if active {
            s.rect(bx, by + 3.0, bw, 58.0, 8.0, &mix(GREEN, "#000000", 0.6));
        }
        s.rect(bx, by, bw, 58.0, 8.0, bg);
        s.stroke_rect(bx + 0.5, by + 0.5, bw - 1.0, 57.0, 8.0, 1.0, edge);
        s.text(bx + bw / 2.0, by + 32.0, 34.0, 9, fg, &format!("×{}", sd.x));
        let sub = if active {
            (if en { "ACTIVE" } else { "ACTIVO" }).to_string()
        } else if owned {
            (if en { "select" } else { "elegir" }).to_string()
        } else if let Some(p) = price {
            short_btc(p, en) + " BTC"
        } else if g.s.era < sd.era {
            format!("era {}", sd.era + 1)
        } else {
            (if en { "later" } else { "más tarde" }).to_string()
        };
        s.text_w(bx + bw / 2.0, by + 49.0, 9.0, 4, fg, &sub, bw - 8.0);
        if !owned && price.is_none() {
            s.icon(Icon::Lock, bx + bw - 12.0, by + 12.0, 10.0, DIM);
        }
        s.hit_named(bx, by, bw, 58.0, &format!("speed:{}", sd.x), &format!("×{} · {sub}", sd.x));
    }
    y += SPEEDS.len().div_ceil(4) as f32 * 66.0 + 2.0;
    // Mined but not spendable: the clock waits for it like everything else.
    if !clock_affordable(g) {
        if let Some((total, left, secs)) = g.maturity_wait() {
            y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 4, AMBER, &if en {
                format!("You have mined {} but it is still maturing: a reward can be spent 100 blocks after its block. The first will be yours to spend in {left} blocks, about {} at this speed.", fmt_btc(total, en), fmt_duration(secs, en))
            } else {
                format!("Has minado {} pero aún están madurando: una recompensa se puede gastar 100 bloques después de su bloque. Las primeras serán gastables dentro de {left} bloques, unas {} a esta velocidad.", fmt_btc(total, en), fmt_duration(secs, en))
            }) + 4.0;
        }
    }
    let blocks_real = g.block_interval() / g.speed() as f64;
    s.icon(Icon::Clock, X + 9.0, y + 9.0, 12.0, SOFT);
    s.text_w(X + 22.0, y + 13.0, 11.0, 0, SOFT, &if en { format!("At ×{}, one block takes about {} of real time.", g.speed(), fmt_duration(blocks_real, en)) } else { format!("A ×{}, un bloque tarda unos {} de tiempo real.", g.speed(), fmt_duration(blocks_real, en)) }, WW - 26.0);
    y += 28.0;
    y
}

/// Whether a clock the player does not own yet can be bought right now.
pub fn clock_affordable(g: &mut Game) -> bool {
    let w = g.s.wallet;
    SPEEDS.iter().any(|sd| !g.s.speeds.contains(&sd.x) && g.speed_price(sd.x).is_some_and(|p| p <= w))
}
