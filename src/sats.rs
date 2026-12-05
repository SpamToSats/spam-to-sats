//! Special satoshis: what ordinal theory finds in the blocks you mine.
//!
//! Ordinal theory numbers every satoshi in the order it was mined. A block's
//! new sats go to its coinbase first, then the fee sats, so whoever the
//! coinbase pays holds the block's first sat. Mining solo that is you; in a
//! pool it is the pool (F2Pool split its "uncommon" sats into 546-sat
//! outputs and sold them; ViaBTC auctioned the "epic" sat of block 840,000
//! for 33.3 BTC in April 2024).
//!
//! The counts here are exact for a block's subsidy; the prices are list
//! prices seen on Ordiscan in December 2026 (no method published), turned
//! into satoshis at a round 100,000 dollars per bitcoin. They are small:
//! all the special sats of an ordinary block are worth about two hundredths
//! of a percent of its 3.125 BTC subsidy.

use crate::data::*;
use crate::draw::*;
use crate::game::*;

pub struct Cat {
    pub name: L,
    pub what: L,
    /// List price of one, in satoshis.
    pub value: u64,
    /// 1: named in the ordinals handbook. 2: a marketplace category.
    pub level: u8,
}
pub const UNCOMMON: usize = 0;
pub const RARE: usize = 1;
pub const EPIC: usize = 2;
pub const BLACK: usize = 3;
pub const ALPHA: usize = 4;
pub const OMEGA: usize = 5;
pub static CATS: [Cat; 6] = [
    Cat { name: L { es: "Uncommon", en: "Uncommon" }, what: L { es: "el primero de cada bloque", en: "the first of each block" }, value: 10_700, level: 1 },
    Cat { name: L { es: "Rare", en: "Rare" }, what: L { es: "el primero de cada ajuste de dificultad", en: "the first of each difficulty period" }, value: 8_000_000, level: 1 },
    Cat { name: L { es: "Epic", en: "Epic" }, what: L { es: "el primero tras cada halving", en: "the first after each halving" }, value: 3_330_000_000, level: 1 },
    Cat { name: L { es: "Black uncommon", en: "Black uncommon" }, what: L { es: "el último de cada bloque", en: "the last of each block" }, value: 2_000, level: 2 },
    Cat { name: L { es: "Alfa", en: "Alpha" }, what: L { es: "el primero de cada bitcoin", en: "the first of each bitcoin" }, value: 11_650, level: 2 },
    Cat { name: L { es: "Omega", en: "Omega" }, what: L { es: "el último de cada bitcoin", en: "the last of each bitcoin" }, value: 3_000, level: 2 },
];
/// Giving a sat its own output costs a transaction fee: roughly this much
/// per sat when many are split at once.
pub const SPLIT_COST: u64 = 600;
/// The first inscription, and the month Bitmap appeared (June 2023).
pub const ORDINALS_FROM: u64 = 767_430;
pub const BITMAP_FROM: u64 = 794_000;

/// Number of the first satoshi mined in block `height`.
pub fn first_sat(height: u64) -> u64 {
    let (mut n, mut left, mut sub) = (0u64, height, 50 * 100_000_000u64);
    while left > 0 && sub > 0 {
        let k = left.min(210_000);
        n += k * sub;
        left -= k;
        sub /= 2;
    }
    n
}
/// How many sats of each category the subsidy of block `height` holds.
pub fn in_block(height: u64) -> [u64; 6] {
    let sub = (50 * 100_000_000u64) >> (height / 210_000).min(63);
    if sub == 0 {
        return [0; 6];
    }
    let a = first_sat(height);
    let b = a + sub;
    const BTC: u64 = 100_000_000;
    let epic = height > 0 && height % 210_000 == 0;
    let rare = !epic && height % 2016 == 0;
    [
        (!epic && !rare) as u64,
        rare as u64,
        epic as u64,
        1,
        b.div_ceil(BTC) - a.div_ceil(BTC),
        b / BTC - a / BTC,
    ]
}

impl Game {
    /// 0: nothing; 1: the handbook's rarities; 2: marketplace categories too.
    pub fn sat_level(&self) -> u8 {
        if self.effects().any(|e| *e == Effect::SatExotic) && self.effects().any(|e| *e == Effect::SatIndex) {
            2
        } else if self.effects().any(|e| *e == Effect::SatIndex) {
            1
        } else {
            0
        }
    }
    pub fn bitmap_on(&self) -> bool {
        self.effects().any(|e| *e == Effect::Bitmap)
    }
    /// `d_own` blocks of yours have just been counted. `solo`: their
    /// coinbase is yours, and so are the sats in it.
    pub fn sats_found(&mut self, d_own: u64, solo: bool, now: i64) {
        let h = self.core.height();
        // Which of your blocks opened a difficulty period or a halving era:
        // read from the blocks themselves.
        let (mut rare, mut epic) = (0u64, 0u64);
        let mut seen = self.s.sat_scan_h;
        for b in self.s.recent.iter() {
            if b.height > self.s.sat_scan_h && (b.who == 1 || b.who == 0 || b.who == 4) {
                seen = seen.max(b.height);
                if b.who == 1 && !self.s.recent.iter().any(|w| (w.who == 5 || w.who == 6) && w.height < b.height) {
                    let c = in_block(b.height);
                    rare += c[RARE];
                    epic += c[EPIC];
                }
            }
        }
        // A block of yours still waiting to be built on is looked at later.
        if let Some(wait) = self.s.recent.iter().filter(|b| b.who == 5 || b.who == 6).map(|b| b.height).min() {
            seen = seen.min(wait.saturating_sub(1)).max(self.s.sat_scan_h);
        }
        self.s.sat_scan_h = seen;
        let level = self.sat_level();
        if d_own == 0 || h < ORDINALS_FROM {
            return;
        }
        if !solo {
            if level > 0 {
                self.s.sat_pool_kept += d_own;
            }
            return;
        }
        if self.bitmap_on() && h >= BITMAP_FROM {
            self.s.bitmaps += d_own;
        }
        if level == 0 {
            return;
        }
        if self.s.sat_counts.len() < CATS.len() {
            self.s.sat_counts.resize(CATS.len(), 0);
        }
        let plain = d_own.saturating_sub(rare + epic);
        // Whole-bitcoin boundaries inside the sats of those blocks, counted
        // as if they were the latest ones.
        const BTC: u64 = 100_000_000;
        let (a, b) = (first_sat((h + 1).saturating_sub(d_own)), first_sat(h + 1));
        let mut add = [plain, rare.min(d_own), epic.min(d_own), d_own, b.div_ceil(BTC) - a.div_ceil(BTC), b / BTC - a / BTC];
        if level < 2 {
            add[BLACK] = 0;
            add[ALPHA] = 0;
            add[OMEGA] = 0;
        }
        let mut value = 0u64;
        for (i, n) in add.iter().enumerate() {
            self.s.sat_counts[i] += n;
            value += n * CATS[i].value.saturating_sub(SPLIT_COST);
        }
        if value > 0 {
            self.s.sat_value += value;
            // They sit in a coinbase: nothing can be split off, or sold,
            // until the block has its hundred confirmations.
            self.s.immature_merged.push((h, value as f64));
        }
        let en = self.en();
        if epic > 0 {
            let m = self.t("¡Tu bloque abre una era de halving! Su primer satoshi es «epic»: ViaBTC subastó el del bloque 840.000 por 33,3 BTC.", "Your block opens a halving era! Its first satoshi is “epic”: ViaBTC auctioned the one from block 840,000 for 33.3 BTC.");
            self.feed_push(m.clone(), now, 1);
            self.toast(m, now, 1);
        } else if rare > 0 {
            let m = format!("{} {}", self.t("Tu bloque abre un periodo de dificultad: su primer satoshi es «rare». Precio de lista:", "Your block opens a difficulty period: its first satoshi is “rare”. List price:"), fmt_btc(CATS[RARE].value, en));
            self.feed_push(m.clone(), now, 1);
            self.toast(m, now, 1);
        } else if !self.s.sat_told {
            self.s.sat_told = true;
            let m = self.t("Primer satoshi «uncommon» localizado en tu coinbase. Se podrá separar y vender cuando el bloque madure.", "First “uncommon” satoshi located in your coinbase. It can be split off and sold once the block matures.");
            self.feed_push(m, now, 1);
        }
    }
    pub fn sats_total(&self) -> u64 {
        self.s.sat_counts.iter().sum()
    }
}

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

/// The card under the auto-dumper: what has been found, grouped.
pub fn card(g: &mut Game, s: &mut Scene, y0: f32) -> f32 {
    let en = g.en();
    let mut y = y0;
    let level = g.sat_level();
    if level == 0 {
        s.card(X, y, WW, 70.0, DIM);
        s.icon(Icon::Lock, X + 24.0, y + 28.0, 13.0, DIM);
        s.para(X + 42.0, y + 23.0, 11.0, 15.0, 48, 3, SOFT, if en {
            "Research «Satoshi index» to find the numbered satoshis collectors pay for in the blocks you mine solo."
        } else {
            "Investiga «Índice de satoshis» para localizar, en los bloques que minas en solitario, los satoshis numerados por los que pagan los coleccionistas."
        });
        return y + 78.0;
    }
    y = s.para(X + 2.0, y + 6.0, 11.0, 15.0, 56, 6, SOFT, if en {
        "Ordinal theory numbers every satoshi. A few numbers are scarce, and some people pay for them. They sit in the coinbase: yours when you mine solo, the pool's when you do not. Splitting one off costs a fee, and it is sold with the rest: the auto-dumper does it for you."
    } else {
        "La teoría de ordinales numera cada satoshi. Algunos números son escasos y hay quien paga por ellos. Están en la coinbase: tuya si minas en solitario, del pool si no. Separar uno cuesta una comisión, y se vende con lo demás: el autodumpeador lo hace por ti."
    }) + 4.0;
    let counts = |g: &Game, i: usize| g.s.sat_counts.get(i).copied().unwrap_or(0);
    let groups: [(&str, &str, &[usize], bool); 2] = [
        (if en { "ORDINALS HANDBOOK" } else { "MANUAL DE ORDINALES" }, CYAN, &[UNCOMMON, RARE, EPIC], true),
        (if en { "MARKETPLACE «EXOTICS»" } else { "«EXÓTICOS» DE LOS MERCADOS" }, PURPLE, &[BLACK, ALPHA, OMEGA], level >= 2),
    ];
    for (title, col, ids, open) in groups {
        let ch = 30.0 + ids.len() as f32 * 31.0 + 6.0;
        s.card(X, y, WW, ch, if open { col } else { DIM });
        let n: u64 = ids.iter().map(|i| counts(g, *i)).sum();
        let v: u64 = ids.iter().map(|i| counts(g, *i) * CATS[*i].value.saturating_sub(SPLIT_COST)).sum();
        s.text(X + 14.0, y + 20.0, 9.0, 2, if open { col } else { DIM }, title);
        s.text_w(X + WW - 14.0, y + 20.0, 9.0, 7, if open { TEXT } else { DIM }, &if open { format!("{} · {}", fmt_int(n, en), fmt_btc(v, en)) } else { (if en { "RESEARCH «EXOTICS CATALOGUE»" } else { "INVESTIGA «CATÁLOGO DE EXÓTICOS»" }).to_string() }, 190.0);
        let mut yy = y + 30.0;
        for i in ids {
            let c = &CATS[*i];
            s.text_w(X + 14.0, yy + 12.0, 12.0, 1, if open { TEXT } else { DIM }, c.name.get(en), 130.0);
            s.text_w(X + 14.0, yy + 25.0, 9.5, 0, if open { SOFT } else { DIM }, c.what.get(en), WW - 150.0);
            if open {
                s.text(X + WW - 14.0, yy + 12.0, 12.0, 7, if counts(g, *i) > 0 { GREEN } else { SOFT }, &format!("× {}", fmt_int(counts(g, *i), en)));
                s.text(X + WW - 14.0, yy + 25.0, 9.0, 7, DIM, &format!("{} {}", if c.value >= 1_000_000 { fmt_btc(c.value, en) } else { format!("{} sat", fmt_int(c.value, en)) }, if en { "each" } else { "cada uno" }));
            }
            yy += 31.0;
        }
        y += ch + 6.0;
    }
    if g.bitmap_on() {
        s.card(X, y, WW, 50.0, AMBER);
        s.text(X + 14.0, y + 20.0, 9.0, 2, AMBER, "BITMAP");
        s.text(X + WW - 14.0, y + 20.0, 12.0, 7, TEXT, &format!("× {}", fmt_int(g.s.bitmaps, en)));
        s.text_w(X + 14.0, y + 38.0, 10.0, 0, SOFT, if en { "Blocks of yours claimed as parcels. No reliable price: counted at zero." } else { "Bloques tuyos reclamados como parcelas. Sin precio fiable: cuentan cero." }, WW - 28.0);
        y += 56.0;
    }
    // The bottom line, and what cannot come out of a block of yours.
    s.rect(X, y, WW, 62.0, 8.0, "#171230");
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 61.0, 8.0, 1.0, PURPLE);
    let total = g.sats_total();
    s.text_w(X + 14.0, y + 20.0, 9.0, 2, PURPLE, &format!("{} · {} {}", if en { "TOTAL" } else { "TOTAL" }, fmt_int(total, en), if en { "SPECIAL SATS SPLIT OFF" } else { "SATS ESPECIALES SEPARADOS" }), WW - 28.0);
    s.text_w(X + 14.0, y + 38.0, 11.5, 1, GREEN, &format!("{} {}", if en { "Worth, after splitting fees:" } else { "Valen, pagada la separación:" }, fmt_btc(g.s.sat_value, en)), WW - 28.0);
    let earned = g.s.total_earned.max(1);
    s.text_w(X + 14.0, y + 54.0, 9.5, 0, SOFT, &format!("{} {:.3} % {}", if en { "That is" } else { "Es un" }, g.s.sat_value as f64 / earned as f64 * 100.0, if en { "of everything you have mined solo." } else { "de todo lo que has minado en solitario." }), WW - 28.0);
    y += 68.0;
    if g.s.sat_pool_kept > 0 {
        y = s.para(X + 2.0, y + 6.0, 10.5, 15.0, 58, 3, AMBER, &if en {
            format!("{} blocks of yours were found for a pool: their special sats are in the pool's coinbase, not in yours.", fmt_int(g.s.sat_pool_kept, en))
        } else {
            format!("{} bloques tuyos fueron para un pool: sus sats especiales están en la coinbase del pool, no en la tuya.", fmt_int(g.s.sat_pool_kept, en))
        }) + 2.0;
    }
    y = s.para(X + 2.0, y + 6.0, 10.5, 15.0, 58, 5, DIM, if en {
        "Not in any block you can mine today: «Nakamoto» (sats mined by Satoshi; what some call patoshi), «vintage» (the first 1,000 blocks), «pizza» (the 10,000 BTC of May 2010), «block 9» and «block 78» (Hal Finney's)."
    } else {
        "No salen de ningún bloque que puedas minar hoy: «Nakamoto» (sats minados por Satoshi; lo que algunos llaman patoshi), «vintage» (los 1.000 primeros bloques), «pizza» (los 10.000 BTC de mayo de 2010), «bloque 9» y «bloque 78» (el de Hal Finney)."
    }) + 4.0;
    y
}
