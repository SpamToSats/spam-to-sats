//! The staking page: what Babylon offers, what it costs, and the buttons.

use crate::draw::*;
use crate::game::*;
use crate::stake::*;
use crate::ui::HEADER_H;

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn tile(s: &mut Scene, x: f32, y: f32, w: f32, label: &str, value: &str, c: &str) {
    s.lcd(x, y, w, 50.0, label, value, c);
}

pub fn page(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let mut y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, if en { "BABYLON · SINCE BLOCK 857,910" } else { "BABYLON · DESDE EL BLOQUE 857.910" });
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, if en { "Bitcoin staking" } else { "Staking de bitcoin" }, WW - 4.0);
    y += 62.0;
    if !g.stake_researched() {
        s.card(X, y, WW, 96.0, DIM);
        s.icon(Icon::Lock, X + 30.0, y + 32.0, 18.0, DIM);
        s.text_w(X + 54.0, y + 30.0, 14.5, 1, TEXT, if en { "Not researched yet" } else { "Aún sin investigar" }, WW - 70.0);
        s.para(X + 16.0, y + 58.0, 11.5, 16.0, 52, 3, SOFT, if en { "Research «Bitcoin staking (Babylon)» in the chapter of 2022 to open it." } else { "Investiga «Staking de bitcoin (Babylon)» en el capítulo de 2022 para abrirlo." });
        return y + 110.0;
    }
    let h = g.core.height();
    let open = g.stake_open();
    y = s.para(X + 2.0, y + 16.0, 11.5, 16.0, 54, 8, SOFT, if en {
        "You lock bitcoin in a script of your own to back other networks. Nobody else holds it, but you cannot touch it either: 64,000 blocks, or a wait of days to leave earlier. What it pays is small and comes in another token."
    } else {
        "Bloqueas bitcoin en un script tuyo para respaldar otras redes. No lo tiene nadie más, pero tú tampoco puedes tocarlo: 64.000 bloques, o una espera de días para salir antes. Lo que paga es poco y llega en otro token."
    }) + 6.0;
    let apr = g.stake_apr();
    let tw = (WW - 8.0) / 2.0;
    let apr_txt = if apr > 0.0 { format!("{} %", if en { format!("{:.2}", apr * 100.0) } else { format!("{:.2}", apr * 100.0).replace('.', ",") }) } else { (if en { "points only" } else { "solo puntos" }).to_string() };
    tile(s, X, y, tw, if en { "LOCKED" } else { "BLOQUEADO" }, &fmt_btc(g.s.stake, en), AMBER);
    tile(s, X + tw + 8.0, y, tw, if en { "YEARLY YIELD (IN BABY)" } else { "RENDIMIENTO ANUAL (EN BABY)" }, &apr_txt, if apr > 0.0 { GREEN } else { DIM });
    y += 58.0;
    tile(s, X, y, tw, if en { "EARNED SO FAR" } else { "GANADO HASTA AHORA" }, &fmt_btc(g.s.stake_earned as u64, en), GREEN);
    tile(s, X + tw + 8.0, y, tw, if en { "FREE IN YOUR WALLET" } else { "LIBRE EN TU CARTERA" }, &fmt_btc(g.s.wallet, en), TEXT);
    y += 62.0;

    // --- State and buttons -----------------------------------------------------
    if !open {
        s.card(X, y, WW, 62.0, DIM);
        s.text_w(X + 14.0, y + 24.0, 13.0, 1, TEXT, if en { "It does not exist yet" } else { "Todavía no existe" }, WW - 28.0);
        s.text_w(X + 14.0, y + 44.0, 10.5, 2, SOFT, &format!("{} {} · {} {}", if en { "OPENS AT BLOCK" } else { "ABRE EN EL BLOQUE" }, fmt_int(STAKE_OPEN, en), if en { "YOU ARE AT" } else { "VAS POR EL" }, fmt_int(h, en)), WW - 28.0);
        y += 70.0;
    } else if g.s.unbond > 0 {
        let left = g.unbond_left();
        s.card(X, y, WW, 78.0, CYAN);
        s.text_w(X + 14.0, y + 24.0, 13.5, 1, TEXT, if en { "On their way back" } else { "De vuelta a tu cartera" }, WW - 28.0);
        s.text_w(X + 14.0, y + 44.0, 10.5, 2, CYAN, &format!("{} · {} {} {}", fmt_btc(g.s.unbond, en), if en { "IN" } else { "EN" }, fmt_int(left, en), if en { "BLOCKS" } else { "BLOQUES" }), WW - 28.0);
        s.text_w(X + 14.0, y + 62.0, 10.0, 0, SOFT, if en { "Meanwhile they earn nothing and cannot be spent." } else { "Mientras tanto no rinden nada ni se pueden gastar." }, WW - 28.0);
        y += 86.0;
    } else {
        let can = g.s.wallet / 10 >= STAKE_MIN;
        let half = (WW - 36.0) / 2.0;
        s.card(X, y, WW, if g.s.stake > 0 { 150.0 } else { 96.0 }, AMBER);
        s.text_w(X + 14.0, y + 24.0, 13.5, 1, TEXT, if en { "Lock bitcoin" } else { "Bloquear bitcoin" }, WW - 28.0);
        s.text_w(X + 14.0, y + 42.0, 10.0, 0, SOFT, &if en { format!("Minimum {}. Adding to a stake starts its 64,000 blocks again.", fmt_btc(STAKE_MIN, en)) } else { format!("Mínimo {}. Añadir a lo bloqueado reinicia sus 64.000 bloques.", fmt_btc(STAKE_MIN, en)) }, WW - 28.0);
        s.button(X + 14.0, y + 52.0, half, 34.0, if en { "10 % of the wallet" } else { "El 10 % de la cartera" }, "stake:10", if can { Btn::Hot } else { Btn::Off });
        s.button(X + 22.0 + half, y + 52.0, half, 34.0, if en { "Half the wallet" } else { "La mitad de la cartera" }, "stake:50", if g.s.wallet / 2 >= STAKE_MIN { Btn::Plain } else { Btn::Off });
        if g.s.stake > 0 {
            let (blocks, fee) = g.unbond_terms();
            let left = g.stake_left();
            s.text_w(X + 14.0, y + 106.0, 10.0, 2, AMBER, &format!("{} {} {}", if en { "FREE BY ITSELF IN" } else { "LIBRE POR SÍ SOLO EN" }, fmt_int(left, en), if en { "BLOCKS" } else { "BLOQUES" }), WW - 28.0);
            let label = if en { format!("Leave now: {} blocks' wait, {} sat fee", fmt_int(blocks, en), fmt_int(fee, en)) } else { format!("Salir ya: {} bloques de espera, {} sat de comisión", fmt_int(blocks, en), fmt_int(fee, en)) };
            s.button(X + 14.0, y + 112.0, WW - 28.0, 30.0, &label, "stake:unbond", Btn::Danger);
            y += 54.0;
        }
        y += 104.0;
    }

    // --- The small print, with the real figures -----------------------------------
    let facts: [(&str, String); 5] = [
        (GREEN, g.t("Lo tuyo sigue siendo tuyo: es un script Taproot en la cadena de Bitcoin, sin custodio.", "What is yours stays yours: it is a Taproot script on the Bitcoin chain, with no custodian.")),
        (AMBER, g.t("Plazo fijo de 64.000 bloques (unos 15 meses). Salir antes: 1.008 bloques de espera (301 para depósitos desde el bloque 905.634) y una comisión fija al minero.", "A fixed term of 64,000 blocks (about 15 months). Leaving earlier: a wait of 1,008 blocks (301 for stakes from block 905,634) and a fixed fee to the miner.")),
        (AMBER, g.t("Hasta el bloque 893.362 no paga nada: solo puntos «sin valor monetario». Después paga en BABY: un 1 % anual solo al principio, y a la baja desde entonces (0,35 % a finales de 2026). Aquí se vende por bitcoin como cualquier otra moneda.", "Until block 893,362 it pays nothing: only points “with no monetary value”. After that it pays in BABY: 1% a year only at first, and falling since (0.35% in late 2026). Here it is sold for bitcoin like any other coin.")),
        (RED, g.t("Si el validador al que delegas firma dos bloques contradictorios se quema el 0,1 % de lo bloqueado. No consta que haya pasado, y el juego no lo sortea.", "If the validator you delegate to signs two conflicting blocks, 0.1% of what is locked is burned. There is no record of it having happened, and the game does not roll dice for it.")),
        (SOFT, g.t("Compáralo con lo que rinde ese mismo bitcoin convertido en máquinas.", "Compare it with what that same bitcoin yields when turned into machines.")),
    ];
    for (c, text) in facts.iter() {
        let lines = wrap(text, 56);
        s.rect(X + 2.0, y + 2.0, 3.0, lines.len() as f32 * 14.5 - 2.0, 1.0, c);
        for l in &lines {
            s.text_w(X + 12.0, y + 11.0, 10.5, 0, SOFT, l, WW - 16.0);
            y += 14.5;
        }
        y += 8.0;
    }
    if g.s.stake_points >= 1.0 {
        s.text_w(X + 2.0, y + 10.0, 10.0, 2, DIM, &format!("{} {}", if en { "POINTS WITH NO MONETARY VALUE EARNED OVER:" } else { "PUNTOS SIN VALOR MONETARIO, GANADOS DURANTE:" }, format!("{} {}", fmt_int(g.s.stake_points as u64, en), if en { "blocks" } else { "bloques" })), WW - 4.0);
        y += 18.0;
    }
    y + 10.0
}
