//! Attack lab: a 51 % double-spend against Bitcoin Cash, played from the
//! attacker's side so the defence makes sense.
//!
//! BCH uses SHA-256 like Bitcoin, so a large Bitcoin miner needs to rent
//! nothing: pointing part of its own farm at the smaller chain is enough.
//! (Bitcoin Gold, attacked for real in May 2018, uses another algorithm, so
//! its attacker had to rent hash rate.)
//!
//! You buy BCH with BTC, deposit it at an exchange, mine a secret chain where
//! that deposit never happened, wait until the exchange credits you, and
//! publish the secret chain if it is longer.
//!
//! Nothing here is drawn from a formula. The BCH side is a small network of
//! real nodes (`forknet`): three honest pools that pass blocks to each
//! other, and yours, which keeps what it finds until you publish it. When
//! you do, your blocks travel to the others like any block, and each node
//! decides by the usual rule. It all runs on the game's own clock, and the
//! machines you send there really stop mining Bitcoin meanwhile: the core
//! simply sees less of your hash rate.

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::HEADER_H;

/// BCH hash rate as a fraction of the other Bitcoin miners'. Its real share
/// swung a lot (around 8 % through much of 2018, far more for a few days in
/// November 2017); this figure gives your whole farm a narrow majority and
/// nothing more, so that the outcome is a fight and not a formality.
pub const BCH_FRACTION: f64 = 0.134;
/// The honest side: three pools and the part of BCH's hash rate each has.
/// The first one is also where the exchange's node listens.
pub const HONEST: [f64; 3] = [0.45, 0.35, 0.20];
/// Seconds a block takes between two BCH nodes.
const DELAY_S: f64 = 8.0;
/// After this many successful attacks the nodes stop accepting
/// reorganisations deeper than `MAX_REORG`, as Bitcoin Cash's own software
/// did in November 2018.
pub const REORG_AFTER: u32 = 3;
pub const MAX_REORG: u32 = 10;
/// What you get back when you sell normally: buying and selling a large
/// amount costs about 10 % in spread and fees.
const SELL_BACK: f64 = 0.90;
/// After a successful reorg you still hold the BCH, but its price has crashed.
const KEEP_VALUE: f64 = 0.45;
/// A coin whose history has been rewritten is worth less: what is left of
/// its price after each successful attack, and after each attempt that the
/// network saw and survived.
pub const PRICE_HIT: f64 = 0.70;
pub const PRICE_SCARE: f64 = 0.94;
pub const REDIRECT: [f64; 4] = [0.10, 0.25, 0.50, 1.00];
/// Deposit sizes in price-index units, and the confirmations each one gets.
pub const DEPOSITS: [(f64, u32); 3] = [(0.5, 6), (1.5, 9), (4.0, 12)];
/// Width of one column of the chain strip.
const COL: f32 = 41.0;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Phase {
    #[default]
    Setup,
    Running,
    Won,
    Lost,
}

#[derive(Clone, Debug)]
pub struct Attack {
    pub phase: Phase,
    /// Fraction of your farm to send to BCH, fixed once the attack starts.
    pub f: f64,
    /// Your share of the BCH hash rate.
    pub q: f64,
    /// Highest actual BCH share, including the temporary boost from tapping.
    pub peak_q: f64,
    /// Width of the captured slider in the host's logical coordinates.
    pub slider_width: Option<f32>,
    /// BTC spent on the BCH you deposited (satoshis).
    pub stake: f64,
    /// Bitcoin income not earned because the machines were elsewhere.
    pub forgone: f64,
    pub forgone_per_s: f64,
    pub public: u32,
    pub secret: u32,
    pub credited: bool,
    pub need: u32,
    pub last: i64,
    pub boost: f64,
    pub note: u8,
    pub last_block: (i64, bool),
    pub payout: f64,
    /// The BCH network of this attack: node 0 is yours.
    pub net: Option<crate::forknet::Net>,
    /// Your chain has been published and is on its way to the other nodes
    /// (the network time at which the last of it lands).
    pub publishing: Option<f64>,
    /// Hash rate of each side when it began (H/s): yours on BCH, the honest pools'.
    pub hs: (f64, f64),
    /// Price of BCH before and after this attack (1 = before any attack).
    pub price: (f64, f64),
    /// Columns the strip has been slid back by hand (0 follows the tip).
    pub view: f32,
}

impl Default for Attack {
    fn default() -> Self {
        Self {
            phase: Phase::Setup, f: REDIRECT[0], q: 0.0, peak_q: 0.0,
            slider_width: None, stake: 0.0, forgone: 0.0, forgone_per_s: 0.0,
            public: 0, secret: 0, credited: false, need: 0, last: 0,
            boost: 0.0, note: 0, last_block: (0, false), payout: 0.0,
            net: None, publishing: None, hs: (0.0, 0.0), price: (0.0, 0.0), view: 0.0,
        }
    }
}

/// More travel near zero lets a large farm send a tiny fraction of its rigs.
pub fn slider_position(f: f64) -> f64 {
    (1.0 + 9999.0 * f.clamp(0.0, 1.0)).ln() / 10000.0f64.ln()
}
pub fn select_slider(g: &mut Game, position: f64) -> bool {
    if g.attack.phase != Phase::Setup || !position.is_finite() {
        return false;
    }
    g.attack.f = ((10000.0f64.powf(position.clamp(0.0, 1.0)) - 1.0) / 9999.0).clamp(0.0, 1.0);
    true
}
fn effective_share(q: f64, boost: f64) -> f64 {
    q * (1.0 + boost) / (1.0 + q * boost)
}

pub fn unlocked(g: &Game) -> bool {
    g.s.ms_done.iter().any(|x| x == "attack51") || g.s.era > era_index("segwit").unwrap_or(usize::MAX - 1)
}
/// Whether an attack could be launched right now: the lab is open, none is
/// running, your machines are mining, and you can pay for a deposit the
/// exchange still accepts.
pub fn available(g: &mut Game) -> bool {
    if !unlocked(g) || g.kind() != Kind::Main || g.attack.phase == Phase::Running || g.rig_rate() <= 0.0
        || !g.attack.f.is_finite() || g.attack.f <= 0.0 || g.attack.f > 1.0 {
        return false;
    }
    (0..DEPOSITS.len()).any(|i| !sealed(g, i) && g.s.wallet >= stake(g, i))
}
/// What is left of the price of BCH after your attacks (1 = untouched).
pub fn bch_price(g: &Game) -> f64 {
    (PRICE_HIT.powi(g.s.attacks_won.min(12) as i32) * PRICE_SCARE.powi(g.s.attack_scares.min(8) as i32)).max(0.03)
}
/// Hash rate of the honest BCH miners (H/s). Miners follow the price: a coin
/// worth half pays for half the machines.
pub fn honest_hs(g: &mut Game) -> f64 {
    // The scenario is sized for the miner you can be in this era.
    g.history_rate().max(1.0) * BCH_FRACTION * player_scale(g.s.era) * bch_price(g)
}
/// Your whole farm, wherever it is pointed right now (H/s).
pub fn farm_hs(g: &Game) -> f64 {
    g.rig_rate() / (1.0 - g.attack_away()).max(1e-6)
}
/// Your share of BCH's hash rate if you point fraction `f` of your farm at it.
pub fn share_on_bch(g: &mut Game, f: f64) -> f64 {
    let mine = farm_hs(g) * f;
    let bch = honest_hs(g);
    mine / (mine + bch)
}
/// Exchanges get more careful after each attack, and each time by more:
/// 2, then 3, then 4 extra confirmations for every success, and one more
/// for every attempt they saw fail.
pub fn confirmations(g: &Game, size: usize) -> u32 {
    let w = g.s.attacks_won.min(8);
    DEPOSITS[size.min(2)].1 + w * (w + 3) / 2 + g.s.attack_scares.min(6)
}
/// Whether the nodes already refuse deep reorganisations.
pub fn reorg_limit(g: &Game) -> bool {
    g.s.attacks_won >= REORG_AFTER
}
/// A deposit that needs more confirmations than the deepest reorganisation
/// the nodes accept can no longer be undone.
pub fn sealed(g: &Game, size: usize) -> bool {
    reorg_limit(g) && confirmations(g, size) > MAX_REORG
}
/// What the exchange takes in one deposit. A coin that has lost value has
/// lost far more of its market: the buyers on the other side leave first.
pub fn stake(g: &mut Game, size: usize) -> u64 {
    (DEPOSITS[size.min(2)].0 * g.price_index().max(1.0) * bch_price(g).powf(2.5) * 1e8) as u64
}
/// Bitcoin income (satoshis) you can expect to give up per block interval
/// (ten minutes of the game's clock) with fraction `f` of the farm away.
fn forgone_rate(g: &mut Game, f: f64) -> f64 {
    let h = g.core.height() + 1;
    let reward = g.core.subsidy_sat(h) as f64 + g.fee_btc_now() * 1e8;
    let away = g.attack_away();
    // (Your share of Bitcoin with the whole farm on it.)
    let share = g.share() / (1.0 - away).max(1e-6);
    share.min(1.0) * f * reward
}
/// What a successful attack leaves, before counting the Bitcoin not mined.
pub fn prize(stake: f64) -> f64 {
    stake * (SELL_BACK + KEEP_VALUE - 1.0)
}
/// Bitcoin you can expect not to mine during a whole attack: the exchange's
/// confirmations, and a block or two more to get ahead and publish.
pub fn expected_cost(g: &mut Game, f: f64, need: u32) -> f64 {
    forgone_rate(g, f) * (f64::from(need) + 1.5)
}
/// Blocks per second of each BCH node: yours, then the honest pools. The
/// chain's difficulty is set for the honest miners alone, so they find a
/// block every ten minutes between them and you add yours on top.
fn rates(q: f64, boost: f64) -> [f64; 4] {
    let honest = 1.0 / MAIN_TARGET_S;
    let me = honest * q / (1.0 - q).max(1e-6) * (1.0 + boost);
    [me, honest * HONEST[0], honest * HONEST[1], honest * HONEST[2]]
}

pub fn start(g: &mut Game, size: usize, now: i64) -> bool {
    if !unlocked(g) || g.attack.phase == Phase::Running || g.kind() != Kind::Main || size > 2 || sealed(g, size) {
        return false;
    }
    let f = g.attack.f;
    if !f.is_finite() || f <= 0.0 || f > 1.0 {
        return false;
    }
    let invest = stake(g, size);
    if g.s.wallet < invest || g.rig_rate() <= 0.0 {
        return false;
    }
    let q = share_on_bch(g, f);
    let per_block = forgone_rate(g, f);
    let hs = (farm_hs(g) * f, honest_hs(g));
    g.s.wallet -= invest;
    // On record with the save: if the game closes mid-round it is returned.
    g.s.attack_stake = invest;
    // The BCH network: your node, mining in secret, and three honest pools.
    // The deposit goes into the first block the honest side finds.
    let mut net = crate::forknet::Net::new(4, DELAY_S, now as u64 ^ 0x9E37_79B9_7F4A_7C15);
    net.withhold(0);
    net.set_rates(&rates(q, 0.0));
    let p = bch_price(g);
    g.attack = Attack {
        phase: Phase::Running,
        f,
        q,
        peak_q: q,
        stake: invest as f64,
        forgone_per_s: per_block / MAIN_TARGET_S,
        need: confirmations(g, size),
        last: now,
        net: Some(net),
        hs,
        price: (p, p),
        ..Default::default()
    };
    // From this moment those machines are not mining Bitcoin.
    g.apply_params();
    true
}
fn flag(g: &mut Game, id: &str) {
    if !g.s.attack_flags.iter().any(|x| x == id) {
        g.s.attack_flags.push(id.to_string());
    }
}
fn finish(g: &mut Game, won: bool, note: u8, now: i64) {
    // The network saw a reorganisation, or an attempt at one: the price
    // pays for it. (Giving up in silence leaves no trace.)
    let seen = note != 2;
    let a = &mut g.attack;
    // What the BCH turns back into. The Bitcoin not mined meanwhile is not
    // subtracted here: it was simply never earned.
    a.payout = a.stake * if won { SELL_BACK + KEEP_VALUE } else if seen { SELL_BACK * PRICE_SCARE } else { SELL_BACK };
    a.net = None;
    a.publishing = None;
    a.note = note;
    let (stake, payout, forgone, peak_q) = (a.stake, a.payout, a.forgone, a.peak_q);
    g.s.attack_stake = 0;
    g.s.wallet += payout as u64;
    if won {
        g.s.attacks_won += 1;
        g.attack.phase = Phase::Won;
        if payout - stake - forgone < 0.0 {
            flag(g, "pyrrhic");
        }
        if peak_q < 0.5 {
            flag(g, "minority");
        }
        if reorg_limit(g) {
            flag(g, "checkpoint");
        }
    } else {
        g.s.attacks_lost += 1;
        g.attack.phase = Phase::Lost;
        if seen {
            g.s.attack_scares += 1;
        }
        if note == 4 {
            flag(g, "late");
        }
    }
    g.attack.price.1 = bch_price(g);
    if bch_price(g) < 0.40 {
        flag(g, "shitcoin");
    }
    g.attack.last = now;
    // The machines go back to Bitcoin.
    g.apply_params();
    g.check_achievements(now);
    g.save(now);
}
/// Publish the secret chain: its blocks set off for the other nodes. What
/// comes of it is decided when they land (see `tick`). Returns whether
/// there was anything worth publishing.
pub fn publish(g: &mut Game, _now: i64) -> bool {
    let a = &mut g.attack;
    if a.phase != Phase::Running || a.publishing.is_some() || a.secret <= a.public {
        return false;
    }
    let Some(net) = a.net.as_mut() else { return false };
    net.release(0);
    a.publishing = Some(net.time + net.delay + 1.0);
    true
}
pub fn abort(g: &mut Game, now: i64) {
    if g.attack.phase == Phase::Running && g.attack.publishing.is_none() {
        finish(g, false, 2, now);
    }
}

pub fn tick(g: &mut Game, now: i64) {
    if g.attack.phase != Phase::Running {
        return;
    }
    let dt = ((now - g.attack.last) as f64 / 1000.0).clamp(0.0, 5.0);
    g.attack.last = now;
    // A film or a card on screen: this waits like everything else.
    if dt <= 0.0 || g.held() {
        return;
    }
    // The lab runs on the same clock as the rest of the game.
    let sim_dt = dt * f64::from(g.speed());
    let limit = reorg_limit(g);
    let a = &mut g.attack;
    a.boost = (a.boost - dt * 0.05).max(0.0);
    a.peak_q = a.peak_q.max(effective_share(a.q, a.boost));
    let Some(net) = a.net.as_mut() else { return };
    if a.publishing.is_none() {
        net.set_rates(&rates(a.q, a.boost));
    }
    net.advance(sim_dt);
    // What each side has: the exchange listens to the first honest pool.
    let (mine, theirs) = (net.nodes[0].tip, net.nodes[1].tip);
    let (secret, public) = (net.height(mine), net.height(theirs));
    if public > a.public {
        a.last_block = (now, false);
    }
    if secret > a.secret {
        a.last_block = (now, true);
    }
    a.forgone += a.forgone_per_s * sim_dt;
    if let Some(lands) = a.publishing {
        if net.time < lands {
            return;
        }
        // Your blocks have reached everybody. Did the exchange's node move
        // onto your chain? Only if it was longer than what it had by then.
        let taken = mine != 0 && net.contains(theirs, mine);
        let depth = a.public;
        let credited = a.credited;
        let note = if !taken {
            4
        } else if limit && depth > MAX_REORG {
            5
        } else if !credited {
            1
        } else {
            0
        };
        finish(g, note == 0, note, now);
        return;
    }
    a.public = public;
    a.secret = secret;
    if a.public >= a.need {
        a.credited = true;
    }
}

/// A finger sliding along the chain strip.
pub fn slide(g: &mut Game, dx: f32, done: bool) -> bool {
    if g.attack.phase == Phase::Setup {
        if let Some(width) = g.attack.slider_width {
            if width > 0.0 && dx.is_finite() {
                select_slider(g, slider_position(g.attack.f) + f64::from(dx / width));
            }
            if done {
                g.attack.slider_width = None;
            }
            return true;
        }
        return false;
    }
    let a = &mut g.attack;
    if a.phase != Phase::Running {
        return false;
    }
    let max = (a.public.max(a.secret) as f32 - 5.0).max(0.0);
    a.view = (a.view + dx / COL).clamp(0.0, max);
    if done {
        a.view = a.view.round();
    }
    true
}

pub fn press(g: &mut Game, id: &str, now: i64) -> String {
    let done = match id {
        "atk:f:0" | "atk:f:1" | "atk:f:2" | "atk:f:3" => {
            if g.attack.phase == Phase::Setup {
                g.attack.f = REDIRECT[(id.as_bytes()[6] - b'0') as usize];
                return "click".into();
            }
            false
        }
        "atk:less" | "atk:more" if g.attack.phase == Phase::Setup => {
            g.attack.f = if id == "atk:less" { g.attack.f / 1.05 } else { (g.attack.f * 1.05).max(0.000001).min(1.0) };
            return "click".into();
        }
        "atk:minority" if g.attack.phase == Phase::Setup => {
            let farm = farm_hs(g);
            let f = (0.4 / 0.6) * honest_hs(g) / farm;
            if farm > 0.0 && f > 0.0 && f <= 1.0 {
                g.attack.f = f;
                return "click".into();
            }
            false
        }
        "atk:go:0" | "atk:go:1" | "atk:go:2" => start(g, (id.as_bytes()[7] - b'0') as usize, now),
        "atk:publish" => {
            return if publish(g, now) { "reward".into() } else { "deny".into() };
        }
        "atk:abort" => {
            abort(g, now);
            true
        }
        "atk:again" => {
            let f = g.attack.f;
            g.attack = Attack { f, ..Default::default() };
            g.scroll = 0.0;
            true
        }
        "atk:tap" => {
            if g.attack.phase == Phase::Running && g.attack.publishing.is_none() {
                g.attack.boost = (g.attack.boost + 0.03).min(0.30);
                g.attack.peak_q = g.attack.peak_q.max(effective_share(g.attack.q, g.attack.boost));
                return "tap".into();
            }
            false
        }
        _ => false,
    };
    if done { "buy" } else { "deny" }.to_string()
}

// ---------------------------------------------------------------------------
const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn hashrate_control(g: &mut Game, s: &mut Scene, y: f32) -> f32 {
    let en = g.en();
    let f = g.attack.f;
    let farm = farm_hs(g);
    let q = share_on_bch(g, f);
    let percent = if f > 0.0 && f < 0.000001 { "<0.0001".to_string() } else {
        format!("{:.4}", f * 100.0).trim_end_matches('0').trim_end_matches('.').to_string()
    };
    s.card(X, y, WW, 232.0, CYAN);
    s.text(X + 14.0, y + 21.0, 9.0, 2, CYAN, if en { "YOUR HASHRATE SENT TO BCH" } else { "TU POTENCIA ENVIADA A BCH" });
    s.text_w(X + 14.0, y + 47.0, 24.0, 1, TEXT, &fmt_rate(farm * f), WW - 28.0);
    s.text_w(X + 14.0, y + 64.0, 10.5, 0, SOFT, &format!("{percent}% {}", if en { "of your farm · the rest keeps mining Bitcoin" } else { "de tu granja · el resto sigue minando Bitcoin" }), WW - 28.0);
    s.button(X + 12.0, y + 76.0, 36.0, 36.0, "−", "atk:less", Btn::Plain);
    s.button(X + WW - 48.0, y + 76.0, 36.0, 36.0, "+", "atk:more", Btn::Plain);
    for h in s.hits.iter_mut().rev().take(2) {
        h.label = if h.id == "atk:less" {
            if en { "Decrease selected hashrate" } else { "Reducir hashrate seleccionado" }
        } else if en { "Increase selected hashrate" } else { "Aumentar hashrate seleccionado" }.to_string();
    }
    let (tx, tw, cy) = (X + 62.0, WW - 124.0, y + 94.0);
    let pos = slider_position(f) as f32;
    s.rect(tx, cy - 3.0, tw, 6.0, 3.0, EDGE);
    s.rect(tx, cy - 3.0, tw * pos, 6.0, 3.0, CYAN);
    s.dot(tx + tw * pos, cy, 10.0, CYAN);
    s.hit_named(tx, y + 72.0, tw, 44.0, "atk:hashrate", if en { "Custom hashrate: drag to adjust" } else { "Hashrate personalizado: arrastra para ajustar" });
    s.text_w(X + 14.0, y + 132.0, 12.0, 1, if q > 0.5 { GREEN } else { AMBER }, &format!("{} {:.2}%", if en { "Your share of total BCH hash rate:" } else { "Tu cuota del hashrate total de BCH:" }, q * 100.0), WW - 28.0);
    s.text_w(X + 14.0, y + 148.0, 10.0, 0, SOFT, &format!("{} {}", if en { "Still mining Bitcoin:" } else { "Siguen minando Bitcoin:" }, fmt_rate(farm * (1.0 - f))), WW - 28.0);
    let cw = (WW - 42.0) / 4.0;
    for (i, preset) in REDIRECT.iter().enumerate() {
        s.button(X + 12.0 + i as f32 * (cw + 6.0), y + 158.0, cw, 26.0,
            &format!("{:.0}% {}", preset * 100.0, if en { "farm" } else { "granja" }),
            &format!("atk:f:{i}"), if (f - preset).abs() < 1e-9 { Btn::Hot } else { Btn::Plain });
    }
    let can_minority = farm > 0.0 && share_on_bch(g, 1.0) >= 0.4;
    s.button(X + 12.0, y + 192.0, WW - 24.0, 30.0,
        if en { "Use just enough for 40% of BCH" } else { "Usar solo lo necesario para el 40 % de BCH" },
        "atk:minority", if can_minority { Btn::Plain } else { Btn::Off });
    y + 240.0
}

pub fn page(g: &mut Game, s: &mut Scene, bottom: f32, now: i64) -> f32 {
    let en = g.en();
    let y0 = HEADER_H + 6.0;
    s.text(X + 2.0, y0 + 20.0, 9.5, 2, RED, &if en { format!("ATTACK LAB · CLOCK ×{}", g.speed()) } else { format!("LABORATORIO DE ATAQUE · RELOJ ×{}", g.speed()) });
    s.text_w(X + 2.0, y0 + 48.0, 23.0, 1, TEXT, if en { "51% attack on Bitcoin Cash" } else { "Ataque del 51 % a Bitcoin Cash" }, WW);
    let mut y = y0 + 60.0;
    if !unlocked(g) || g.kind() != Kind::Main {
        s.card(X, y, WW, 90.0, DIM);
        s.icon(Icon::Lock, X + 26.0, y + 30.0, 16.0, DIM);
        s.para(X + 46.0, y + 28.0, 12.0, 17.0, 44, 3, SOFT, if en { "It unlocks at Bitcoin block 523,000 (May 2018), when a small coin really was attacked this way." } else { "Se desbloquea en el bloque 523.000 de Bitcoin (mayo de 2018), cuando una moneda pequeña sufrió de verdad este ataque." });
        return y + 100.0;
    }
    match g.attack.phase {
        Phase::Setup => {
            y = market(g, s, y + 4.0, now);
            if crate::cinema::film("attack").is_some() {
                let seen = g.p.seen.iter().any(|x| x == "attack");
                s.button(X, y, WW, 34.0, if en { "Watch the film: the same algorithm" } else { "Ver el vídeo: el mismo algoritmo" }, "film:attack", if seen { Btn::Plain } else { Btn::Go });
                y += 44.0;
            }
            y = s.para(X + 2.0, y + 6.0, 11.5, 16.0, 56, 8, SOFT, if en {
                "Bitcoin Cash uses SHA-256, like Bitcoin, but has under a tenth of its hash rate. A big Bitcoin miner needs to rent nothing: pointing part of its own farm there is enough. You play the attacker to see why confirmations matter. BCH has not suffered a theft like this; in real life it would be fraud."
            } else {
                "Bitcoin Cash usa SHA-256, como Bitcoin, pero tiene menos de una décima parte de su hash. Un gran minero de Bitcoin no necesita alquilar nada: le basta con apuntar allí parte de su propia granja. Haces de atacante para entender por qué importan las confirmaciones. BCH no ha sufrido un robo así; en la vida real sería un fraude."
            }) + 2.0;
            let steps = if en {
                ["Buy BCH with BTC and deposit it at an exchange.", "In secret, mine another chain where that deposit never happened.", "Wait for the exchange to credit you and sell for BTC.", "Publish your chain if it is longer: the deposit vanishes."]
            } else {
                ["Compras BCH con BTC y lo depositas en un exchange.", "En secreto minas otra cadena donde ese depósito no existe.", "Esperas a que el exchange te lo abone y vendes por BTC.", "Publicas tu cadena si es más larga: el depósito desaparece."]
            };
            for (i, t) in steps.iter().enumerate() {
                s.rect(X + 2.0, y, 18.0, 18.0, 4.0, "#2A1016");
                s.text(X + 11.0, y + 13.5, 11.0, 8, RED, &format!("{}", i + 1));
                s.text_w(X + 28.0, y + 13.5, 11.5, 0, TEXT, t, WW - 30.0);
                y += 22.0;
            }
            y = s.para(X + 2.0, y + 12.0, 10.5, 15.0, 58, 6, DIM, &if en {
                format!("It runs on the game's clock: a BCH block takes about 10 simulated minutes, {} of yours at ×{}. The machines you send there really stop mining Bitcoin while it lasts.", fmt_duration(MAIN_TARGET_S / f64::from(g.speed()), en), g.speed())
            } else {
                format!("Corre con el reloj del juego: un bloque de BCH tarda unos 10 minutos simulados, {} tuyos a ×{}. Las máquinas que mandes allí dejan de minar Bitcoin de verdad mientras dure.", fmt_duration(MAIN_TARGET_S / f64::from(g.speed()), en), g.speed())
            }) + 2.0;
            if reorg_limit(g) {
                y = s.para(X + 2.0, y + 8.0, 10.5, 15.0, 58, 5, RED, if en { "After your attacks the BCH nodes reject any reorganisation deeper than 10 blocks, however much work it carries. A deposit that needs more confirmations than that can no longer be undone." } else { "Tras tus ataques, los nodos de BCH rechazan cualquier reorganización de más de 10 bloques, traiga el trabajo que traiga. Un depósito que exige más confirmaciones que esas ya no se puede deshacer." });
            }
            y += 6.0;
            s.text(X + 2.0, y + 8.0, 9.5, 2, GREEN, if en { "A · CUSTOM HASHRATE" } else { "A · HASHRATE PERSONALIZADO" });
            y = hashrate_control(g, s, y + 16.0);
            let f = g.attack.f;
            let q = share_on_bch(g, f);
            let lost = forgone_rate(g, f);
            s.text_w(X + 2.0, y + 10.0, 10.5, 0, if q > 0.5 { GREEN } else { AMBER }, &if q > 0.5 {
                if en { format!("With {:.0}% you mine faster than everyone else on BCH put together.", q * 100.0) } else { format!("Con el {:.0} % minas más rápido que todos los demás de BCH juntos.", q * 100.0) }
            } else if (q - 0.5).abs() < 1e-9 {
                (if en { "At 50% both sides mine at the same rate: there is no guaranteed win." } else { "Al 50 % ambos lados minan al mismo ritmo: ganar no está garantizado." }).to_string()
            } else if en {
                format!("With {:.1}% you are slower than the honest miners: you will need luck.", q * 100.0)
            } else {
                format!("Con el {:.0} % vas más lento que los mineros honestos: necesitarás suerte.", q * 100.0)
            }, WW - 4.0);
            s.text_w(X + 2.0, y + 26.0, 10.5, 0, SOFT, &format!("{} {} {}", if en { "Meanwhile you stop earning about" } else { "Mientras tanto dejas de ganar unos" }, fmt_btc(lost as u64, en), if en { "in Bitcoin per block." } else { "en Bitcoin por bloque." }), WW - 4.0);
            y += 38.0;
            // Step B: how much to deposit.
            s.text(X + 2.0, y + 8.0, 9.5, 2, GREEN, if en { "B · HOW MUCH DO YOU DEPOSIT?" } else { "B · ¿CUÁNTO DEPOSITAS?" });
            y += 16.0;
            let names = if en { ["Small", "Medium", "Large"] } else { ["Pequeño", "Mediano", "Grande"] };
            for (i, name) in names.iter().enumerate() {
                let st = stake(g, i);
                let need = confirmations(g, i);
                let shut = sealed(g, i);
                let afford = g.s.wallet >= st && !shut && f > 0.0 && farm_hs(g) > 0.0;
                let win = prize(st as f64);
                let cost = expected_cost(g, f, need);
                let net = win - cost;
                s.card(X, y, WW, 76.0, if shut { DIM } else if net < 0.0 { RED } else if afford { AMBER } else { DIM });
                s.text_w(X + 14.0, y + 22.0, 13.0, 1, TEXT, &format!("{name} · {need} {}", if en { "confirmations" } else { "confirmaciones" }), WW - 170.0);
                s.text_w(X + 14.0, y + 40.0, 9.5, 2, SOFT, &format!("{} +{} · {} −{}", if en { "win" } else { "ganas" }, crate::ui::short_btc(win as u64, en), if en { "fail" } else { "fallas" }, crate::ui::short_btc((st as f64 * (1.0 - SELL_BACK)) as u64, en)), WW - 170.0);
                s.text_w(X + 14.0, y + 54.0, 9.5, 2, SOFT, &format!("{} ≈ −{}", if en { "bitcoin not mined" } else { "bitcoin sin minar" }, crate::ui::short_btc(cost as u64, en)), WW - 170.0);
                if shut {
                    s.text_w(X + 14.0, y + 68.0, 9.5, 2, DIM, if en { "MORE THAN 10 BLOCKS DEEP: CANNOT BE UNDONE" } else { "MÁS DE 10 BLOQUES: YA NO SE PUEDE DESHACER" }, WW - 28.0);
                } else {
                    s.text_w(X + 14.0, y + 68.0, 9.5, 2, if net < 0.0 { RED } else { GREEN }, &format!("{} {}{}", if en { "NET IF IT WORKS" } else { "NETO SI SALE BIEN" }, if net < 0.0 { "−" } else { "+" }, crate::ui::short_btc(net.abs() as u64, en)), WW - 28.0);
                }
                s.button(X + WW - 150.0, y + 12.0, 138.0, 34.0, &if shut { (if en { "Sealed" } else { "Blindado" }).to_string() } else { format!("{} {}", if en { "Invest" } else { "Invertir" }, crate::ui::short_btc(st, en)) }, &format!("atk:go:{i}"), if afford { Btn::Hot } else { Btn::Off });
                y += 82.0;
            }
            s.text_w(X + 2.0, y + 10.0, 9.5, 2, DIM, if en { "PLUS THE BITCOIN YOU DO NOT MINE MEANWHILE, WIN OR LOSE" } else { "MÁS EL BITCOIN QUE NO MINAS MIENTRAS TANTO, GANES O PIERDAS" }, WW - 4.0);
            y += 18.0;
            if g.s.attacks_won + g.s.attacks_lost > 0 {
                s.text(X + 2.0, y + 10.0, 9.5, 2, DIM, &format!("{} {} · {} {}", g.s.attacks_won, if en { "successful" } else { "con éxito" }, g.s.attacks_lost, if en { "failed" } else { "fallidos" }));
                y += 18.0;
            }
            y + 10.0
        }
        Phase::Running => running(g, s, y, bottom, now),
        Phase::Won | Phase::Lost => {
            let won = g.attack.phase == Phase::Won;
            let col = if won { GREEN } else { RED };
            let a = g.attack.clone();
            s.card(X, y, WW, 296.0, col);
            s.dot(W / 2.0, y + 52.0, 32.0, &alpha(col, 0.15));
            s.ring(W / 2.0, y + 52.0, 32.0, 3.0, col);
            s.icon(if won { Icon::Check } else { Icon::Cross }, W / 2.0, y + 52.0, 32.0, col);
            let head = if won { if en { "The deposit vanished" } else { "El depósito ha desaparecido" } } else if en { "The attack failed" } else { "El ataque ha fallado" };
            s.text(W / 2.0, y + 108.0, 19.0, 3, col, head);
            let why = match a.note {
                0 => if en { "Your longer chain replaced the public one. The exchange paid you BTC for coins that, in the new history, you never sent. You still hold them, though their price has collapsed." } else { "Tu cadena, más larga, sustituyó a la pública. El exchange te pagó BTC por unas monedas que, en la nueva historia, nunca enviaste. Las conservas, aunque su precio se ha hundido." },
                1 => if en { "You published too early: the exchange had not credited the deposit yet, so there was nothing to keep." } else { "Publicaste demasiado pronto: el exchange aún no había abonado el depósito, así que no había nada que quedarse." },
                2 => if en { "You gave up. The honest chain keeps your deposit: you just bought and sold coins, paying the spread." } else { "Abandonaste. La cadena honesta conserva tu depósito: solo compraste y vendiste monedas, pagando el margen." },
                4 => if en { "Your blocks reached the other nodes too late: by then the public chain was at least as long, and a node keeps the chain it saw first. All that work was for nothing." } else { "Tus bloques llegaron tarde a los demás nodos: para entonces la cadena pública era al menos igual de larga, y un nodo se queda con la que vio primero. Todo ese trabajo no ha servido de nada." },
                5 => if en { "The nodes refused it: after your earlier attacks they no longer accept a reorganisation deeper than 10 blocks, however much work it carries." } else { "Los nodos la han rechazado: tras tus ataques anteriores ya no aceptan una reorganización de más de 10 bloques, por mucho trabajo que lleve." },
                _ => if en { "Your chain never got ahead." } else { "Tu cadena nunca se puso por delante." },
            };
            s.para_center(W / 2.0, y + 132.0, 11.5, 16.0, 52, TEXT, why);
            let rows = [
                (if en { "Invested in BCH" } else { "Invertido en BCH" }, format!("−{}", fmt_btc(a.stake as u64, en)), SOFT),
                (if en { "Bitcoin not mined meanwhile (about)" } else { "Bitcoin no minado mientras tanto (aprox.)" }, format!("−{}", fmt_btc(a.forgone as u64, en)), SOFT),
                (if en { "You get back" } else { "Recuperas" }, format!("+{}", fmt_btc(a.payout as u64, en)), TEXT),
            ];
            let mut yy = y + 214.0;
            for (l, v, c) in rows {
                s.text(X + 16.0, yy, 11.0, 0, SOFT, l);
                s.text(X + WW - 16.0, yy, 11.0, 7, c, &v);
                yy += 17.0;
            }
            let net = a.payout - a.stake - a.forgone;
            s.text_w(W / 2.0, y + 284.0, 22.0, 9, if net >= 0.0 { GREEN } else { RED }, &format!("{} {}{}", if en { "NET" } else { "NETO" }, if net >= 0.0 { "+" } else { "−" }, fmt_btc(net.abs() as u64, en)), WW - 30.0);
            y += 308.0;
            // What it has done to the coin, and to the next attempt.
            s.card(X, y, WW, 112.0, if a.price.1 < a.price.0 { RED } else { DIM });
            s.text(X + 14.0, y + 20.0, 9.0, 2, RED, if en { "THE MARKET HAS SEEN IT" } else { "EL MERCADO LO HA VISTO" });
            let seen = a.price.1 < a.price.0;
            let next = confirmations(g, 0);
            let rows = [
                (if en { "BCH price" } else { "Precio de BCH" }, if seen { format!("{:.0} % → {:.0} %", a.price.0 * 100.0, a.price.1 * 100.0) } else { format!("{:.0} % ({})", a.price.1 * 100.0, if en { "nobody noticed" } else { "nadie se ha enterado" }) }),
                (if en { "Confirmations for a small deposit" } else { "Confirmaciones para un depósito pequeño" }, format!("{next}")),
                (if en { "Largest deposit the market takes" } else { "Mayor depósito que admite el mercado" }, crate::ui::short_btc(stake(g, 2), en)),
            ];
            let mut yy = y + 40.0;
            for (l, v) in rows {
                s.text(X + 14.0, yy, 11.0, 0, SOFT, l);
                s.text(X + WW - 14.0, yy, 11.0, 7, TEXT, &v);
                yy += 17.0;
            }
            s.text_w(X + 14.0, y + 100.0, 10.5, 1, TEXT, exchange_says(g, en), WW - 28.0);
            y += 122.0;
            y = s.para(X + 2.0, y, 11.5, 16.0, 56, 7, SOFT, if won && net < 0.0 {
                if en { "You won and lost money: the Bitcoin you did not mine was worth more than what you took. Each attack leaves a cheaper coin, a thinner market and a more suspicious exchange. This is why the attack that is always possible is so rarely worth it." } else { "Has ganado y has perdido dinero: el Bitcoin que no minaste valía más que lo que te llevaste. Cada ataque deja una moneda más barata, un mercado más estrecho y un exchange más desconfiado. Por eso el ataque que siempre es posible casi nunca compensa." }
            } else if won {
                if en { "It paid, this time. But the coin is cheaper now, its market takes smaller deposits, and exchanges ask for more confirmations: the next one lasts longer, costs more Bitcoin not mined, and steals less." } else { "Esta vez ha compensado. Pero la moneda vale menos, su mercado admite depósitos más pequeños y los exchanges piden más confirmaciones: el siguiente dura más, cuesta más Bitcoin sin minar y roba menos." }
            } else if en {
                "This is the defence working: every confirmation is one more block the attacker must redo while earning nothing elsewhere."
            } else {
                "Así funciona la defensa: cada confirmación es un bloque más que el atacante debe rehacer mientras no gana nada en otro sitio."
            }) + 6.0;
            s.button(X, y, WW, 44.0, if en { "Back to the lab" } else { "Volver al laboratorio" }, "atk:again", Btn::Plain);
            y + 56.0
        }
    }
}

/// What the exchange says about BCH, harsher after every attack.
fn exchange_says(g: &Game, en: bool) -> &'static str {
    match g.s.attacks_won + g.s.attack_scares / 2 {
        0 => if en { "\"The usual confirmations.\"" } else { "«Las confirmaciones de siempre.»" },
        1 => if en { "\"There has been a reorganisation on BCH. We are raising confirmations.\"" } else { "«Ha habido una reorganización en BCH. Subimos las confirmaciones.»" },
        2 => if en { "\"Again. This is no longer bad luck. More confirmations.\"" } else { "«Otra vez. Esto ya no es mala suerte. Más confirmaciones.»" },
        _ => if en { "\"It is a shitcoin. Whoever wants to deposit it can wait.\"" } else { "«Es una shitcoin. Quien quiera depositarla, que espere.»" },
    }
}

/// The BCH market as your attacks have left it.
fn market(g: &mut Game, s: &mut Scene, y: f32, now: i64) -> f32 {
    let en = g.en();
    let p = bch_price(g);
    let (sx, sy, sw, _) = s.monitor(10.0, y, W - 20.0, 132.0, if en { "BITCOIN CASH · MARKET" } else { "BITCOIN CASH · MERCADO" }, "SHA-256", RED, (now / 600) % 2 == 0);
    let tw = (sw - 28.0) / 3.0;
    let x = sx + 6.0;
    let honest = honest_hs(g);
    s.lcd(x, sy + 6.0, tw, 46.0, if en { "BCH PRICE" } else { "PRECIO DE BCH" }, &format!("{:.0} %", p * 100.0), if p > 0.75 { GREEN } else if p > 0.4 { AMBER } else { RED });
    s.lcd(x + tw + 8.0, sy + 6.0, tw, 46.0, if en { "HONEST HASH" } else { "HASH HONESTO" }, &fmt_rate(honest), CYAN);
    s.lcd(x + 2.0 * (tw + 8.0), sy + 6.0, tw, 46.0, if en { "CONFIRMATIONS" } else { "CONFIRMACIONES" }, &format!("{}+", confirmations(g, 0)), if g.s.attacks_won > 0 { RED } else { CYAN });
    s.text_w(x + 2.0, sy + 70.0, 10.5, 1, TEXT, exchange_says(g, en), sw - 16.0);
    let line = if g.s.attacks_won + g.s.attack_scares == 0 {
        (if en { "Nobody has attacked it yet. Price 100 = before you." } else { "Nadie la ha atacado todavía. Precio 100 = antes de ti." }).to_string()
    } else if en {
        format!("{} successful, {} failed. Miners leave as the price falls.", g.s.attacks_won, g.s.attacks_lost)
    } else {
        format!("{} con éxito, {} fallidos. Con el precio se van mineros.", g.s.attacks_won, g.s.attacks_lost)
    };
    s.text_w(x + 2.0, sy + 88.0, 10.0, 0, SOFT, &line, sw - 16.0);
    y + 140.0
}

/// One block of the strip.
#[allow(clippy::too_many_arguments)]
fn block(s: &mut Scene, x: f32, y: f32, bs: f32, fill: &str, edge: &str, mark: &str, lit: bool) {
    s.rect(x, y, bs, bs, 5.0, if lit { edge } else { fill });
    s.stroke_rect(x + 0.5, y + 0.5, bs - 1.0, bs - 1.0, 5.0, 1.2, edge);
    if !mark.is_empty() {
        s.text(x + bs / 2.0, y + bs / 2.0 + 5.5, 15.0, 9, if lit { INK } else { edge }, mark);
    }
}

fn running(g: &mut Game, s: &mut Scene, y0: f32, _bottom: f32, now: i64) -> f32 {
    let en = g.en();
    let a = g.attack.clone();
    let mut y = y0 + 4.0;
    let fresh = now - a.last_block.0 < 350;
    let ahead = a.secret > a.public;
    let blocks = |n: u32| format!("{n} {}", if en { if n == 1 { "BLOCK" } else { "BLOCKS" } } else if n == 1 { "BLOQUE" } else { "BLOQUES" });
    // --- The machine: BCH as your node sees it ------------------------------
    let (sx, sy, sw, sh) = s.monitor(10.0, y, W - 20.0, 240.0, "BITCOIN CASH · 10 min · SHA-256", &format!("×{}", g.speed()), RED, (now / 600) % 2 == 0);
    // The whole machine is tappable: push your machines a little harder.
    s.hit(sx, sy, sw, sh, "atk:tap");
    let x = sx + 6.0;
    let w = sw - 12.0;
    let bs = 34.0;
    // One strip, two lanes: every column is a height. Above, the chain
    // everybody sees; below, the one only you know about.
    let top = sy + 20.0;
    let low = top + bs + 26.0;
    s.text_w(x, top - 6.0, 8.5, 2, CYAN, &format!("{} · {}", if en { "PUBLIC CHAIN (THE EXCHANGE SEES IT)" } else { "CADENA PÚBLICA (LA VE EL EXCHANGE)" }, blocks(a.public)), w);
    s.text_w(x, low - 6.0, 8.5, 2, RED, &format!("{} · {}", if en { "YOUR SECRET CHAIN" } else { "TU CADENA SECRETA" }, blocks(a.secret)), w);
    let tip = a.public.max(a.secret).max(a.need.min(a.public + 4)) + 1;
    // Column k sits this far from the right edge; sliding moves them all.
    let col_x = |k: u32| x + w - bs - (tip as f32 - k as f32) * COL + a.view * COL;
    let pulse = 0.35 + 0.35 * ((now as f32) / 250.0).sin().abs();
    s.clip(x, top - 2.0, w, low + bs + 16.0 - top);
    // Where the exchange credits the deposit.
    if a.need <= tip {
        let lx = col_x(a.need) + bs + (COL - bs) / 2.0;
        s.line(lx, top - 2.0, lx, low + bs + 2.0, 1.0, &alpha(GREEN, if a.credited { 0.9 } else { 0.45 }));
    }
    // The block both chains grow from.
    let ax = col_x(0);
    s.rect(ax, top, bs, low + bs - top, 5.0, "#162238");
    s.stroke_rect(ax + 0.5, top + 0.5, bs - 1.0, low + bs - top - 1.0, 5.0, 1.2, "#3C5170");
    s.text(ax + bs / 2.0, (top + low + bs) / 2.0 + 4.0, 9.0, 8, SOFT, if en { "BEFORE" } else { "ANTES" });
    for k in 1..=tip {
        let bx = col_x(k);
        if bx < x - bs || bx > x + w {
            continue;
        }
        // Public lane.
        if k <= a.public {
            s.line(bx - (COL - bs), top + bs / 2.0, bx, top + bs / 2.0, 2.0, "#2B3D58");
            let done = k >= a.need;
            block(s, bx, top, bs, "#0C2530", if done { GREEN } else { CYAN }, if k == 1 { "D" } else { "" }, fresh && !a.last_block.1 && k == a.public);
            if k > 1 {
                s.text(bx + bs / 2.0, top + bs / 2.0 + 4.0, 10.0, 8, if fresh && !a.last_block.1 && k == a.public { INK } else if done { GREEN } else { CYAN }, &format!("{k}"));
            }
        } else if k == a.public + 1 && a.publishing.is_none() {
            s.stroke_rect(bx + 0.5, top + 0.5, bs - 1.0, bs - 1.0, 5.0, 1.2, &alpha(CYAN, pulse));
            s.text(bx + bs / 2.0, top + bs / 2.0 + 5.0, 14.0, 9, &alpha(CYAN, pulse), "?");
        }
        // Secret lane.
        if k <= a.secret {
            s.line(bx - (COL - bs), low + bs / 2.0, bx, low + bs / 2.0, 2.0, "#4A2530");
            block(s, bx, low, bs, "#2A0E14", RED, if k == 1 { "X" } else { "" }, fresh && a.last_block.1 && k == a.secret);
        } else if k == a.secret + 1 && a.publishing.is_none() {
            s.stroke_rect(bx + 0.5, low + 0.5, bs - 1.0, bs - 1.0, 5.0, 1.2, &alpha(RED, pulse));
            s.text(bx + bs / 2.0, low + bs / 2.0 + 5.0, 14.0, 9, &alpha(RED, pulse), "?");
        }
    }
    s.pop();
    s.text_w(x, low + bs + 13.0, 8.5, 2, DIM, if en { "D = YOUR DEPOSIT · X = THE SAME COINS, BACK TO YOU" } else { "D = TU DEPÓSITO · X = LAS MISMAS MONEDAS, PARA TI" }, w);
    s.text_w(x, low + bs + 25.0, 8.5, 2, &alpha(GREEN, 0.8), &if en { format!("GREEN LINE = {} CONFIRMATIONS: THE EXCHANGE CREDITS YOU", a.need) } else { format!("LÍNEA VERDE = {} CONFIRMACIONES: EL EXCHANGE ABONA", a.need) }, w);
    // --- Who mines what: the hash rate of BCH, split ------------------------
    let py = low + bs + 34.0;
    s.rect(x, py, w, 50.0, 5.0, "#0B0F18");
    let eff = effective_share(a.q, a.boost);
    s.text_w(x + 6.0, py + 12.0, 8.5, 2, RED, &format!("{} · {}", if en { "YOU" } else { "TÚ" }, fmt_rate(a.hs.0 * (1.0 + a.boost))), w * 0.5);
    s.text_w(x + w - 6.0, py + 12.0, 8.5, 7, CYAN, &format!("{} · {}", fmt_rate(a.hs.1), if en { "3 HONEST POOLS" } else { "3 POOLS HONESTOS" }), w * 0.48);
    let bw = w - 12.0;
    s.rect(x + 6.0, py + 18.0, bw, 9.0, 3.0, CYAN);
    let beat = 0.75 + 0.25 * ((now as f32) / 400.0).sin().abs();
    s.rect(x + 6.0, py + 18.0, bw * eff as f32, 9.0, 3.0, &alpha(RED, beat));
    s.line(x + 6.0 + bw / 2.0, py + 14.0, x + 6.0 + bw / 2.0, py + 18.0, 1.5, TEXT);
    s.line(x + 6.0 + bw / 2.0, py + 27.0, x + 6.0 + bw / 2.0, py + 31.0, 1.5, TEXT);
    let pct = (eff * 100.0).round() as u32;
    s.text_w(x + w / 2.0, py + 25.5, 7.5, 4, INK, &format!("HASH · {pct} % / {} %", 100 - pct.min(100)), bw);
    let behind = (a.public + 1).saturating_sub(a.secret);
    let p_catch = if eff >= 0.5 { 1.0 } else { (eff / (1.0 - eff)).powi(behind as i32) };
    let odds = if a.publishing.is_some() {
        (if en { "YOUR BLOCKS ARE TRAVELLING TO THE OTHER NODES" } else { "TUS BLOQUES VIAJAN HACIA LOS DEMÁS NODOS" }).to_string()
    } else if ahead {
        format!("{} {}", if en { "YOU ARE AHEAD BY" } else { "VAS POR DELANTE:" }, blocks(a.secret - a.public))
    } else {
        format!("{} {} · {} {:.0} %", if en { "BEHIND BY" } else { "POR DETRÁS:" }, blocks(behind - 1), if en { "ODDS OF CATCHING UP" } else { "PROB. DE ALCANZAR" }, p_catch * 100.0)
    };
    s.text_w(x + w / 2.0, py + 43.0, 8.5, 4, if ahead { GREEN } else { AMBER }, &odds, bw);
    y += 248.0;
    // --- The exchange --------------------------------------------------------
    let conf = a.public.min(a.need);
    s.rect(X, y, WW, 72.0, 8.0, if a.credited { "#0F2418" } else { "#0A111C" });
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 71.0, 8.0, 1.0, if a.credited { GREEN } else { CYAN });
    s.text(X + 12.0, y + 18.0, 9.0, 2, if a.credited { GREEN } else { CYAN }, "EXCHANGE");
    s.text_w(X + WW - 12.0, y + 18.0, 9.0, 7, DIM, &format!("{} {:.0} %", if en { "BCH PRICE" } else { "PRECIO DE BCH" }, a.price.0 * 100.0), 150.0);
    let msg = if a.credited {
        format!("{} {}", if en { "Deposit credited: sold for" } else { "Depósito abonado: vendido por" }, fmt_btc((a.stake * SELL_BACK) as u64, en))
    } else {
        format!("{} {conf}/{}", if en { "Waiting for confirmations:" } else { "Esperando confirmaciones:" }, a.need)
    };
    s.text_w(X + 12.0, y + 38.0, 12.5, 1, TEXT, &msg, WW - 24.0);
    s.seg_bar(X + 12.0, y + 44.0, WW - 24.0, 5.0, conf as f32 / a.need as f32, a.need.min(48) as usize, if a.credited { GREEN } else { CYAN });
    s.text_w(X + 12.0, y + 64.0, 9.5, 0, SOFT, exchange_says(g, en), WW - 24.0);
    y += 80.0;
    // --- What it is costing --------------------------------------------------
    let tw = (WW - 16.0) / 3.0;
    let net = prize(a.stake) - a.forgone;
    s.lcd(X, y, tw, 46.0, if en { "BITCOIN NOT MINED" } else { "BITCOIN NO MINADO" }, &crate::ui::short_btc(a.forgone as u64, en), RED);
    s.lcd(X + tw + 8.0, y, tw, 46.0, if en { "PRIZE IF IT WORKS" } else { "PREMIO SI SALE BIEN" }, &crate::ui::short_btc(prize(a.stake) as u64, en), GREEN);
    s.lcd(X + 2.0 * (tw + 8.0), y, tw, 46.0, if en { "NET RIGHT NOW" } else { "NETO AHORA MISMO" }, &format!("{}{}", if net < 0.0 { "−" } else { "+" }, crate::ui::short_btc(net.abs() as u64, en)), if net < 0.0 { RED } else { GREEN });
    y += 54.0;
    // Your farm, split between the two chains.
    let on_btc = fmt_rate(g.rig_rate());
    s.rect(X, y, WW, 34.0, 6.0, "#0A111C");
    s.rect(X + 6.0, y + 20.0, WW - 12.0, 7.0, 3.0, AMBER);
    s.rect(X + 6.0, y + 20.0, (WW - 12.0) * a.f as f32, 7.0, 3.0, RED);
    s.text_w(X + 6.0, y + 13.0, 8.5, 2, RED, &format!("{:.0} % {}", a.f * 100.0, if en { "OF YOUR FARM ON BCH" } else { "DE TU GRANJA EN BCH" }), WW * 0.5);
    s.text_w(X + WW - 6.0, y + 13.0, 8.5, 7, AMBER, &if a.f >= 0.999 { (if en { "NOTHING MINES BITCOIN" } else { "NADA MINA BITCOIN" }).to_string() } else { format!("{on_btc} {}", if en { "STILL ON BITCOIN" } else { "SIGUEN EN BITCOIN" }) }, WW * 0.48);
    y += 40.0;
    let per_block = fmt_duration(MAIN_TARGET_S / f64::from(g.speed()), en);
    s.text_w(W / 2.0, y + 8.0, 9.0, 4, DIM, &if en { format!("ONE BCH BLOCK ≈ {per_block} OF YOURS · TAP THE MACHINE TO PUSH IT +{:.0} %", a.boost * 100.0) } else { format!("UN BLOQUE DE BCH ≈ {per_block} TUYOS · TOCA LA MÁQUINA PARA FORZARLA +{:.0} %", a.boost * 100.0) }, WW);
    y += 18.0;
    let limit = a.stake * SELL_BACK;
    let label = if a.publishing.is_some() {
        (if en { "Published: your blocks are on their way" } else { "Publicada: tus bloques van de camino" }).to_string()
    } else if !ahead {
        (if en { "Publish (your chain must be longer)" } else { "Publicar (tu cadena debe ser más larga)" }).to_string()
    } else if !a.credited {
        (if en { "Publish now (too early: not credited yet!)" } else { "Publicar ya (pronto: ¡aún no abonado!)" }).to_string()
    } else {
        (if en { "PUBLISH THE SECRET CHAIN" } else { "PUBLICAR LA CADENA SECRETA" }).to_string()
    };
    s.button(X, y, WW, 48.0, &label, "atk:publish", if a.publishing.is_some() { Btn::Off } else if ahead && a.credited { Btn::Go } else if ahead { Btn::Danger } else { Btn::Off });
    y += 58.0;
    s.button(X, y, WW, 40.0, &format!("{} · {} {}", if en { "Give up" } else { "Abandonar" }, if en { "you get back" } else { "recuperas" }, crate::ui::short_btc(limit as u64, en)), "atk:abort", if a.publishing.is_some() { Btn::Off } else { Btn::Plain });
    y + 52.0
}
