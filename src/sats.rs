//! Special satoshis: what ordinal theory finds in the blocks you mine.
//!
//! Ordinal theory numbers every satoshi in the order it was mined. A block's
//! new sats go to its coinbase first, then the fee sats, so whoever the
//! coinbase pays holds the block's first sat. Mining solo that is you; in a
//! pool it is the pool (F2Pool split its "uncommon" sats into 546-sat
//! outputs and sold them; ViaBTC auctioned the "epic" sat of block 840,000
//! for 33.3 BTC in April 2024).
//!
//! Exact block heights determine rarity; overlapping labels describe one sat,
//! held only once. Archived counters may retain overlapping labels. Prices are list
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

/// Unique collectible sats from one coinbase, with one net quote per sat.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SatBatch {
    pub height: u64,
    pub counts: [u64; 6],
    pub values: [u64; 6],
}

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

fn block_inventory(height: u64, level: u8) -> SatBatch {
    let a = first_sat(height);
    let b = first_sat(height.saturating_add(1));
    let mut batch = SatBatch { height, ..Default::default() };
    if a == b || level == 0 { return batch; }
    let priority = [EPIC, RARE, UNCOMMON, ALPHA, OMEGA, BLACK];
    let mut unique: Vec<(u64, usize, u64)> = Vec::new();
    let mut add = |sat: u64, cat: usize| {
        if let Some((_, primary, value)) = unique.iter_mut().find(|(n, _, _)| *n == sat) {
            if priority.iter().position(|i| *i == cat) < priority.iter().position(|i| *i == *primary) {
                *primary = cat;
            }
            *value = (*value).max(CATS[cat].value);
        } else {
            unique.push((sat, cat, CATS[cat].value));
        }
    };
    let rarity = in_block(height);
    add(a, if rarity[EPIC] > 0 { EPIC } else if rarity[RARE] > 0 { RARE } else { UNCOMMON });
    if level >= 2 {
        const BTC: u64 = 100_000_000;
        for n in a.div_ceil(BTC)..b.div_ceil(BTC) { add(n * BTC, ALPHA); }
        for n in a / BTC..b / BTC { add((n + 1) * BTC - 1, OMEGA); }
        add(b - 1, BLACK);
    }
    for (_, cat, value) in unique {
        batch.counts[cat] += 1;
        batch.values[cat] += value.saturating_sub(SPLIT_COST);
    }
    batch
}

impl Game {
    /// Mature count, pending count, and the mature net sale quote.
    pub fn sat_inventory(&self, category: usize) -> (u64, u64, u64) {
        if category >= CATS.len() { return (0, 0, 0); }
        (self.s.sat_ready[category], self.s.sat_pending.iter().map(|b| b.counts[category]).sum(), self.s.sat_ready_value[category])
    }
    pub fn sat_maturity_left(&mut self) -> Option<u64> {
        let h = self.core.height();
        self.s.sat_pending.iter().map(|b| b.height.saturating_add(COINBASE_MATURITY).saturating_sub(h)).min()
    }
    pub fn sats_auto(&self, category: usize) -> bool {
        category < CATS.len() && self.s.sat_auto[category] && self.autodump_owned()
    }
    pub fn toggle_sats_auto(&mut self, category: usize) -> bool {
        if category >= CATS.len() || !self.autodump_owned() { return false; }
        self.s.sat_auto[category] = !self.s.sat_auto[category];
        if self.s.sat_auto[category] { self.sell_sats(category); }
        true
    }
    fn promote_sats(&mut self, all: bool) {
        let h = self.core.height();
        let mut pending = Vec::new();
        for batch in std::mem::take(&mut self.s.sat_pending) {
            if all || h >= batch.height.saturating_add(COINBASE_MATURITY) {
                for i in 0..CATS.len() {
                    self.s.sat_ready[i] = self.s.sat_ready[i].saturating_add(batch.counts[i]);
                    self.s.sat_ready_value[i] = self.s.sat_ready_value[i].saturating_add(batch.values[i]);
                }
            } else { pending.push(batch); }
        }
        self.s.sat_pending = pending;
    }
    /// Only mature holdings are sold. Lifetime discoveries remain unchanged.
    pub fn sell_sats(&mut self, category: usize) -> u64 {
        if category >= CATS.len() { return 0; }
        self.promote_sats(false);
        let value = self.s.sat_ready_value[category];
        self.s.sat_ready[category] = 0;
        self.s.sat_ready_value[category] = 0;
        self.s.wallet = self.s.wallet.saturating_add(value);
        self.s.sat_sold = self.s.sat_sold.saturating_add(value);
        value
    }
    pub fn mature_sats(&mut self, all: bool) {
        self.promote_sats(all);
        for i in 0..CATS.len() {
            if self.sats_auto(i) { self.sell_sats(i); }
        }
    }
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
    /// Accepted own blocks counted since the last event batch. Pools keep
    /// their coinbase sats; solo miners keep them in a separate inventory.
    pub fn sats_found(&mut self, d_own: u64, solo: bool, now: i64) {
        let h = self.core.height();
        let from = self.s.sat_scan_h;
        let ceiling = self.s.recent.iter().filter(|b| b.who == 5 || b.who == 6)
            .map(|b| b.height.saturating_sub(1)).min().unwrap_or(h);
        let seen = self.s.recent.iter().filter(|b| b.who <= 4 && b.height <= ceiling)
            .map(|b| b.height).max().unwrap_or(ceiling).max(from);
        let mut heights: Vec<u64> = self.s.recent.iter()
            .filter(|b| b.who == 1 && b.height > from && b.height <= ceiling && b.height >= ORDINALS_FROM)
            .map(|b| b.height).collect();
        heights.sort_unstable();
        heights.dedup();
        // Old saves scanned before recording events. Never resurrect their
        // leftover older block when the current batch only found one new one.
        let skip = heights.len().saturating_sub(d_own.min(usize::MAX as u64) as usize);
        heights.drain(..skip);
        self.s.sat_scan_h = seen;
        if d_own == 0 || h < ORDINALS_FROM || seen <= from { return; }
        let level = self.sat_level();
        if !solo {
            if level > 0 { self.s.sat_pool_kept += d_own; }
            return;
        }
        let missing = d_own.saturating_sub(heights.len() as u64);
        if self.bitmap_on() {
            self.s.bitmaps += heights.iter().filter(|h| **h >= BITMAP_FROM).count() as u64
                + if h >= BITMAP_FROM { missing } else { 0 };
        }
        if level == 0 { return; }
        self.s.sat_counts.resize(CATS.len(), 0);
        let mut batches: Vec<(u64, u64, u64)> = heights.into_iter().map(|at| (at, 1, at)).collect();
        if missing > 0 {
            // shortcut: if the event ring wrapped, estimate only ordinary
            // blocks at today's subsidy; exact archival heights would replace this.
            let mut estimate = h;
            while estimate > 0 && (estimate % 2016 == 0 || estimate % 210_000 == 0) { estimate -= 1; }
            batches.push((estimate, missing, h));
        }
        let (mut rare, mut epic) = (0, 0);
        for (height, n, maturity_height) in batches {
            let mut labels = in_block(height);
            if level < 2 { labels[BLACK..].fill(0); }
            rare += labels[RARE] * n;
            epic += labels[EPIC] * n;
            let mut batch = block_inventory(height, level);
            batch.height = maturity_height;
            for i in 0..CATS.len() {
                self.s.sat_counts[i] += labels[i] * n;
                batch.counts[i] *= n;
                batch.values[i] *= n;
                self.s.sat_value += batch.values[i];
            }
            if batch.counts.iter().any(|n| *n > 0) { self.s.sat_pending.push(batch); }
        }
        if epic > 0 {
            let m = self.t("¡Tu bloque abre una era de halving! Su primer satoshi es «epic»: ViaBTC subastó el del bloque 840.000 por 33,3 BTC.", "Your block opens a halving era! Its first satoshi is “epic”: ViaBTC auctioned the one from block 840,000 for 33.3 BTC.");
            self.feed_push(m.clone(), now, 1);
            self.toast(m, now, 1);
        } else if rare > 0 {
            let m = format!("{} {}", self.t("Tu bloque abre un periodo de dificultad: su primer satoshi es «rare». Precio de lista:", "Your block opens a difficulty period: its first satoshi is “rare”. List price:"), fmt_btc(CATS[RARE].value, self.en()));
            self.feed_push(m.clone(), now, 1);
            self.toast(m, now, 1);
        } else if !self.s.sat_told {
            self.s.sat_told = true;
            let m = self.t("Primer satoshi «uncommon» localizado en tu coinbase. Quedará guardado cuando madure; tú eliges si venderlo.", "First “uncommon” satoshi located in your coinbase. It will be kept when it matures; you choose whether to sell it.");
            self.feed_push(m, now, 1);
        }
    }
    pub fn sats_total(&self) -> u64 {
        self.s.sat_counts.iter().sum()
    }
}

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

/// Lifetime finds and the spendable inventory, grouped by category.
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
        "Keep the special sats from your solo blocks, or sell each category when its coinbase matures after 100 blocks. Auto sells that category as soon as it matures. It starts off: you choose what to keep."
    } else {
        "Guarda los sats especiales de tus bloques en solitario o vende cada categoría cuando su coinbase madure tras 100 bloques. Auto vende esa categoría en cuanto madura. Empieza desactivado: tú eliges qué guardar."
    }) + 8.0;
    let groups: [(&str, &str, &[usize], bool); 2] = [
        (if en { "ORDINALS HANDBOOK" } else { "MANUAL DE ORDINALES" }, CYAN, &[UNCOMMON, RARE, EPIC], true),
        (if en { "MARKETPLACE «EXOTICS»" } else { "«EXÓTICOS» DE LOS MERCADOS" }, PURPLE, &[BLACK, ALPHA, OMEGA], level >= 2),
    ];
    for (title, col, ids, open) in groups {
        if !open {
            s.card(X, y, WW, 48.0, DIM);
            s.text(X + 14.0, y + 19.0, 9.0, 2, DIM, title);
            s.text_w(X + 14.0, y + 36.0, 10.0, 0, SOFT, if en { "Research «Exotics catalogue» to collect these too." } else { "Investiga «Catálogo de exóticos» para coleccionarlos." }, WW - 28.0);
            y += 56.0;
            continue;
        }
        let ch = 30.0 + ids.len() as f32 * 102.0;
        s.card(X, y, WW, ch, col);
        s.text(X + 14.0, y + 20.0, 9.0, 2, col, title);
        let mut yy = y + 30.0;
        for &i in ids {
            let c = &CATS[i];
            let (ready, pending, value) = g.sat_inventory(i);
            let found = g.s.sat_counts.get(i).copied().unwrap_or(0);
            s.text_w(X + 14.0, yy + 12.0, 13.0, 1, TEXT, c.name.get(en), 150.0);
            s.text_w(X + WW - 14.0, yy + 12.0, 9.0, 7, SOFT, &format!("{} {}", fmt_int(found, en), if en { "found" } else { "encontrados" }), 160.0);
            s.text_w(X + 14.0, yy + 28.0, 9.5, 0, SOFT, c.what.get(en), WW - 28.0);
            s.text_w(X + 14.0, yy + 44.0, 10.0, 0, if ready > 0 { GREEN } else { SOFT }, &if en {
                format!("{} ready · {} maturing", fmt_int(ready, en), fmt_int(pending, en))
            } else {
                format!("{} disponibles · {} madurando", fmt_int(ready, en), fmt_int(pending, en))
            }, WW - 28.0);
            let bw = (WW - 36.0) / 2.0;
            let sell = if ready > 0 { format!("{} · {}", if en { "Sell" } else { "Vender" }, fmt_btc(value, en)) } else { (if en { "Sell" } else { "Vender" }).to_string() };
            s.button(X + 14.0, yy + 51.0, bw, 40.0, &sell, &format!("sats:sell:{i}"), if ready > 0 { Btn::Hot } else { Btn::Off });
            let auto = g.sats_auto(i);
            let label = if auto { "Auto: ON" } else { "Auto: OFF" };
            s.button(X + 22.0 + bw, yy + 51.0, bw, 40.0, label, &format!("sats:auto:{i}"), if !g.autodump_owned() { Btn::Off } else if auto { Btn::Hot } else { Btn::Plain });
            yy += 102.0;
        }
        y += ch + 8.0;
    }
    if !g.autodump_owned() {
        y = s.para(X + 2.0, y + 6.0, 10.5, 15.0, 58, 3, AMBER, if en {
            "Research «Auto-dumper» to enable automatic sales. You can always sell mature sats manually."
        } else {
            "Investiga «Autodumpeador» para activar la venta automática. Siempre puedes vender a mano los sats maduros."
        }) + 6.0;
    }
    let (ready, pending, value) = (0..CATS.len()).map(|i| g.sat_inventory(i)).fold((0u64, 0u64, 0u64), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
    s.card(X, y, WW, 88.0, PURPLE);
    s.text_w(X + 14.0, y + 20.0, 10.0, 2, PURPLE, &if en {
        format!("INVENTORY · {} READY · {} MATURING", fmt_int(ready, en), fmt_int(pending, en))
    } else {
        format!("INVENTARIO · {} DISPONIBLES · {} MADURANDO", fmt_int(ready, en), fmt_int(pending, en))
    }, WW - 28.0);
    s.text_w(X + 14.0, y + 40.0, 11.0, 1, GREEN, &format!("{} {}", if en { "Ready to sell, net:" } else { "Venta disponible, neto:" }, fmt_btc(value, en)), WW - 28.0);
    s.text_w(X + 14.0, y + 58.0, 10.0, 0, SOFT, &format!("{} {}", if en { "Sold so far:" } else { "Vendido hasta ahora:" }, fmt_btc(g.s.sat_sold, en)), WW - 28.0);
    let wait = g.sat_maturity_left().map(|n| if en { format!("Next maturity in {} blocks", fmt_int(n, en)) } else { format!("Próxima maduración en {} bloques", fmt_int(n, en)) }).unwrap_or_else(|| (if en { "No sats waiting to mature" } else { "No hay sats pendientes de madurar" }).to_string());
    s.text_w(X + 14.0, y + 76.0, 10.0, 0, AMBER, &wait, WW - 28.0);
    y += 96.0;
    y = s.para(X + 2.0, y + 6.0, 10.0, 15.0, 60, 5, DIM, if en {
        "A sat can match several categories. The inventory holds it once, under its primary rarity, at the highest matching price. Prices are fixed in this simulation; selling deducts 600 sats per sat for splitting."
    } else {
        "Un sat puede encajar en varias categorías. El inventario lo guarda una vez, bajo su rareza principal y al mayor precio que le corresponda. Los precios son fijos en esta simulación; vender descuenta 600 sats por sat por separarlo."
    }) + 6.0;
    if g.bitmap_on() {
        s.card(X, y, WW, 50.0, AMBER);
        s.text(X + 14.0, y + 20.0, 9.0, 2, AMBER, "BITMAP");
        s.text(X + WW - 14.0, y + 20.0, 12.0, 7, TEXT, &format!("× {}", fmt_int(g.s.bitmaps, en)));
        s.text_w(X + 14.0, y + 38.0, 10.0, 0, SOFT, if en { "Blocks of yours claimed as parcels. No reliable price: counted at zero." } else { "Bloques tuyos reclamados como parcelas. Sin precio fiable: cuentan cero." }, WW - 28.0);
        y += 56.0;
    }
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
