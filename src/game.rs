//! Game state and rules on top of the simulation core.

use crate::data::*;
use crate::fx::{Fx, FxKind};
use crate::sim::{self, Core, Event};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;

pub const SAVE_FORMAT: u32 = 2;
/// Real seconds of offline progress credited when the game is reopened.
pub const OFFLINE_CAP_S: f64 = 24.0 * 3600.0;
pub const MIN_CATCHUP_TICKS: u32 = 32;
/// Price model: a lot pays itself back in this many simulated days at the
/// era's opening network hash rate (before price growth).
/// Blocks kept in the strip of the lab and of mainnet, to slide back over.
pub const RECENT_KEPT: usize = 60;
/// Width of a block of that strip plus the link to the next one.
pub const RACE_STEP: f32 = 41.0;
/// How many of them fit on screen.
pub const RACE_SHOWN: usize = 7;
/// Width of a block of the workshop row plus the link to the next one.
pub const CHAIN_STEP: f32 = 71.0;
/// The block at which the difficulty rose above 1 for the first time.
pub const FIRST_RISE: u64 = 32_256;
pub const PAYBACK_DAYS: f64 = 0.8;
/// Price steepness: price × e^(PRICE_STEEP × your hash rate ÷ the historical
/// hash rate of everyone else).
pub const PRICE_STEEP: f64 = 3.0;
/// A lot is about this fraction of the other miners' current hash rate.
pub const LOT_FRACTION: f64 = 0.01;
/// Competitors react to profitable mining: for each H/s you add, other
/// miners add this many. It caps your share at 1 / (1 + FOLLOW).
pub const FOLLOW: f64 = 1.5;
/// In 2009 almost nobody else mined, so competitors only start reacting later.
pub fn follow_for(era: usize) -> f64 {
    let first = first_mainnet_era();
    // The more industrial mining gets, the harder the rest of the world
    // answers each hash you add: that is what keeps you a small miner.
    let base = if era <= first {
        0.0
    } else if era == first + 1 {
        0.75
    } else {
        FOLLOW
    };
    base / player_scale(era)
}
pub const MAIL_RECIPIENTS: &[&str] = &[
    "alice@mit.edu", "bob@cypherpunks.net", "carol@lists.org", "dave@hashcash.org", "erin@acm.org",
    "frank@eff.org", "grace@crypto.net", "heidi@mail.edu", "ivan@post.com", "judy@remailer.net",
];
/// Example transactions for the workshop blocks, as "payer>payee:amount".
// The only transaction in each workshop block is its coinbase: the 50 BTC
// reward, as in almost every block of 2009.
pub const CHAIN_TX: &[&str] = &["coinbase>miner:50"];
/// Block 2 of the workshop also carries a payment: you paid a shop.
pub const SHOP_TX: &str = "coinbase>miner:50;you>shop:30";
/// The same block rewritten by an attacker: the payment goes back to you.
pub const TAMPER_TX: &str = "coinbase>miner:50;you>you:30";
/// What block `i` of the workshop chain contains when it is first mined.
pub fn chain_tx(i: usize) -> &'static str {
    if i == 1 { SHOP_TX } else { CHAIN_TX[i % CHAIN_TX.len()] }
}
/// The payment a workshop block carries besides its reward, if any:
/// (who receives it, how much).
pub fn block_payment(data: &str) -> Option<(&str, &str)> {
    let pay = data.split(';').nth(1)?;
    let (who, amount) = pay.split_once(':')?;
    Some((who.split_once('>')?.1, amount))
}
/// First 16 hex digits of the real genesis block hash (3 January 2009).
pub const GENESIS_PREFIX: &str = "000000000019d668";
pub const GENESIS_HEADLINE: &str = "The Times 03/Jan/2009 Chancellor on brink of second bailout for banks";

/// The reward a workshop block claims: "coinbase>miner:50" → "50 BTC".
pub fn tx_label(tx: &str) -> String {
    // The reward is the first entry; a payment may follow it.
    let reward = tx.split(';').next().unwrap_or(tx);
    match reward.rsplit_once(':') {
        Some((_, n)) => format!("{} BTC", fmt_int(n.parse().unwrap_or(0), false)),
        None => tx.to_string(),
    }
}
/// The workshop miner stops once the toy chain has this many blocks.
pub const CHAIN_MAX: u32 = 12;

#[derive(Clone, Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct ToyBlock {
    pub data: String,
    pub nonce: u64,
    pub hash: String,
    /// When it was mined (real milliseconds), to say how long ago.
    pub at: i64,
    /// The previous hash written into this block when it was mined. It is
    /// part of the block: it does not change if the block before it does.
    pub prev: String,
}

#[derive(Clone, Copy, Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct BlockRec {
    pub height: u64,
    /// 0 = other miners, 1 = yours (accepted), 2 = yours but stale,
    /// 3 = the genesis block, 4 = your pool's, 5 = yours, found but not yet
    /// built on by the network (it can still lose).
    pub who: u8,
    pub reward: u64,
    pub fee: u64,
    pub interval: f64,
    /// Simulated time at which it was found, to say how long ago.
    pub at: f64,
    /// The node that published it: 0 the player's own, 1 to 4 a pool's.
    pub node: u8,
}

/// A lab that was replayed, kept exactly as it was left.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LabSlot {
    pub era: usize,
    pub json: String,
}

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Save {
    pub format: u32,
    pub era: usize,
    pub saved_at: i64,
    /// Offline time already granted but not yet processed; survives interruption.
    pub catchup: Option<Catchup>,
    pub started_at: i64,
    pub core: String,
    pub core_seq: u64,
    // Hashcash
    pub emails_total: u64,
    pub mail_easy: u64,
    pub mail_hard: u64,
    pub mail_counter: u64,
    pub mail_salt: u64,
    pub mail_to: usize,
    pub replay_done: bool,
    // Workshop chain
    pub chain: Vec<ToyBlock>,
    pub chain_nonce: u64,
    pub tampered: bool,
    pub tamper_done: bool,
    /// The 2010 overflow attack has been carried out (chapter 9).
    pub exploit_done: bool,
    /// Real time at which the attack was sent, and how many blocks the
    /// attack's chain had when the patch arrived.
    pub exploit_at: i64,
    pub bad_pre: u64,
    /// The race against the attack's chain has been announced.
    pub race_started: bool,
    /// The race against the attack's chain: simulated seconds since the
    /// patch, blocks the unaware miners have added since, the work still
    /// missing for their next one, a seed for their luck, and whether the
    /// player has been told the corrected chain is ahead.
    pub race_sim_s: f64,
    pub bad_post: u64,
    pub bad_need: f64,
    pub race_seed: u64,
    pub race_won_told: bool,
    /// The player has been told what going back to the right rules did.
    pub fix_told: bool,
    /// Hash rate of all the other miners when the patch came out, and the
    /// moment (simulated seconds after it) each of them installs it.
    pub race_all_hs: f64,
    pub race_switch: Vec<f64>,
    /// Real time at which the campaign was left to replay a chapter.
    pub home_left_at: i64,
    pub chain_best: u32,
    // Lab
    pub lab_fast: u32,
    pub lab_retarget: bool,
    // Mainnet economy
    pub wallet: u64,
    /// Blocks found solo since pools exist.
    pub solo_among_pools: u64,
    /// Which of the four pool nodes you mine in (1 to 4; 0 = not chosen).
    pub pool_node: u8,
    /// What the fall of Mt. Gox took from the wallet, if anything.
    pub gox_lost: u64,
    /// Bitcoin staking: coins locked and the height they were locked at,
    /// coins on their way back and the height they arrive, what the stake
    /// has earned (in satoshis of BABY), points of the first months, and
    /// how many stakes have run their course.
    pub stake: u64,
    pub stake_at: u64,
    pub unbond: u64,
    pub unbond_at: u64,
    pub stake_earned: f64,
    pub stake_points: f64,
    pub stakes_ended: u32,
    /// Rewards of your own solo blocks that cannot be spent yet: (height
    /// of the block, satoshis). They join the wallet 100 blocks later.
    pub immature: Vec<(u64, u64)>,
    /// Chain height the last time rewards were counted.
    pub immature_h: u64,
    /// Independently found auxiliary rewards, waiting like the
    /// reward itself: (height, value in satoshis when found).
    pub immature_merged: Vec<(u64, f64)>,
    /// The rule has been explained once.
    pub maturity_told: bool,
    pub hw: Vec<u64>,
    pub power: usize,
    pub speeds: Vec<u32>,
    pub speed: u32,
    pub research: Vec<String>,
    pub achievements: Vec<String>,
    pub net_base_time: f64,
    // Per-era counters
    pub era_own: u64,
    pub era_net: u64,
    pub era_stale: u64,
    pub era_retargets: u32,
    pub era_halving: bool,
    pub era_fees: u64,
    pub era_earned: u64,
    /// Your hash rate when the era started (prices scale with growth since).
    pub era_start_rate: f64,
    pub era_lockin: bool,
    pub era_started_at: i64,
    // Totals
    pub total_own: u64,
    pub total_stale: u64,
    pub total_fees: u64,
    pub total_earned: u64,
    pub halvings: u64,
    pub retargets: u64,
    pub manual_hashes: u64,
    pub best_combo: u32,
    pub best_share: f64,
    pub recent: VecDeque<BlockRec>,
    pub done: bool,
    pub era_times: Vec<i64>,
    /// Difficulty after each retarget this era (for the chart).
    pub diff_hist: VecDeque<f64>,
    /// Block intervals this era in buckets of simulated minutes.
    pub interval_hist: Vec<u32>,
    /// Blocks you should have found this era given your share (for luck).
    pub era_expected: f64,
    /// Era ids whose checkpoint question was answered correctly.
    pub quiz: Vec<String>,
    pub total_net: u64,
    /// Revision of the campaign data this save was written with.
    pub data_rev: u32,
    /// Milestones already shown, answered correctly, and waiting to be shown.
    pub ms_done: Vec<String>,
    pub ms_bonus: Vec<String>,
    pub ms_queue: Vec<String>,
    /// Attack lab: successful attacks (exchanges get more careful each time).
    pub attacks_won: u32,
    pub attacks_lost: u32,
    /// Lifetime discoveries by category (overlapping labels), retained for
    /// achievements and old saves. This is not the unsold inventory.
    pub sat_counts: Vec<u64>,
    pub sat_value: u64,
    /// Unique mature sats held by primary category, and their net sale quotes.
    /// Default-empty fields never recreate inventory already sold by old saves.
    pub sat_ready: [u64; 6],
    pub sat_ready_value: [u64; 6],
    /// Newly found sats stay locked until their own coinbase matures.
    pub sat_pending: Vec<crate::sats::SatBatch>,
    /// Proceeds actually received from the new special-sat inventory.
    pub sat_sold: u64,
    pub sat_pool_kept: u64,
    pub sat_told: bool,
    pub bitmaps: u64,
    /// Attacks the BCH network saw and survived: they also cost it value.
    pub attack_scares: u32,
    /// Things done in the Attack lab, for its achievements.
    pub attack_flags: Vec<String>,
    /// Developer tools were used on this campaign.
    pub dev_used: bool,
    /// Merged-mined coins not yet sold, valued in satoshis (it decays).
    pub merged_bag: f64,
    /// BTC obtained by selling merged-mined coins.
    pub total_merged: u64,
    pub merged_seen: Vec<String>,
    /// Remaining normalized work and rewarded block counts, in MERGED order.
    pub merged_pending: [f64; 6],
    pub merged_blocks: [u64; 6],
    /// Reduced-target attempt clocks; old saves stored successful-find clocks.
    pub merged_pow: bool,
    pub merged_nonce: [u64; 6],
    pub merged_tip: [[u8; 32]; 6],
    /// Hardware ids retired for good, and the machines each had.
    pub retired: Vec<String>,
    pub retired_units: Vec<u64>,
    /// BTC (satoshis) spent on each hardware type.
    pub hw_spent: Vec<u64>,
    /// Block 170 (the first person-to-person transaction) was reached.
    pub seen_170: bool,
    // --- Pools ---
    /// Mining in a pool (otherwise solo), and which one.
    pub pool_on: bool,
    pub pool: String,
    /// Fractions of a satoshi owed by the pool.
    pub pool_carry: f64,
    pub total_pool: u64,
    /// Pool blocks that paid you, and blocks your own machines found for it.
    pub pool_blocks: u64,
    /// The first retarget arrived with the difficulty still at its minimum.
    pub floor_seen: bool,
    /// Blocks whose details have been opened.
    pub blocks_viewed: u64,
    /// Encyclopedia questions answered right ("entry#n").
    pub code_done: Vec<String>,
    /// The workshop network of the fast-machine chapter, as it was left.
    pub rush_net: Option<crate::forknet::Net>,
    /// Satoshis locked in a round of the 51 % minigame that is still running.
    pub attack_stake: u64,
    /// Internet: next outage, when the current one ends (simulated ms), and
    /// how many there have been.
    pub next_net_fault: i64,
    pub net_out_until: i64,
    pub net_outages: u64,
    /// What a per-share pool owes you for work since the last network block.
    pub pps_due: f64,
    pub pps_due_fee: f64,
    /// The auto-dumper is owned but switched off.
    pub autodump_off: bool,
    /// This era: blocks found solo, times the node came back, pool blocks
    /// you were in, and whether you joined a pool.
    pub era_solo: u64,
    pub era_node_ups: u64,
    pub era_pool_blocks: u64,
    pub era_pool_joined: bool,
    pub pool_found: u64,
    pub pool_last: u64,
    pub pools_seen: Vec<String>,
    /// Fees this era: your part of the pool's, and those of blocks you found
    /// while in a pool (they went to the pool, not to you).
    pub era_pool_fees: u64,
    pub era_fee_skip: u64,
    pub split_seen: bool,
    // --- Things that go down ---
    pub node_down: bool,
    /// Hardware ids whose miners are down.
    pub dev_down: Vec<String>,
    /// Wall-clock time (ms) of the next node and miner fault; 0 = not armed.
    pub next_node_fault: i64,
    pub next_dev_fault: i64,
    /// Hardware ids with a watchdog.
    pub watchdogs: Vec<String>,
    pub restarts: u64,
    pub auto_restarts: u64,
    /// Real seconds without mining because something was down.
    pub down_seconds: f64,
    pub ops_seed: u64,
    /// When a watchdog will bring the node back (0 = it waits for you), and
    /// the same for each entry of `dev_down`.
    pub node_back_at: i64,
    pub dev_back: Vec<i64>,
    /// Next power cut, and when the current one ends (0 = the power is on).
    pub next_outage: i64,
    pub power_out_until: i64,
    pub outages: u64,
    // --- The fast computer and the block interval (2008 workshop) ---
    pub rush_blocks: u64,
    pub rush_forks: u64,
    pub rush_carry: f64,
    /// Interval being tried (index into TEMPO_INTERVALS) and those tried.
    pub tempo_pick: u8,
    pub tempo_tried: Vec<u8>,
    /// Blocks seen and lost at the interval being tried.
    pub tempo_seen: u64,
    pub tempo_lost: u64,
    pub tempo_carry: f64,
    // --- Replaying the early labs ---
    /// This state is a lab being replayed; the campaign waits in `home`.
    pub visiting: bool,
    /// Era the campaign itself has reached (while visiting).
    pub home_era: usize,
    /// The frozen campaign (JSON) while a lab is being replayed.
    pub home: String,
    /// The state of each replayed lab, frozen where it was left.
    pub slots: Vec<LabSlot>,
    /// Voices from history already heard (ids), and whether a new one waits.
    pub voices: Vec<String>,
    pub voice_new: bool,
    /// Personal record: most leading zero bits achieved in a real manual hash.
    pub best_zero_bits: u32,
    pub best_hash_hex: String,
    /// Own-template mempool strategy (0 standard, 1 max sat/vB, 2 compact/fast).
    pub mempool_policy: u8,
    /// Active-play unlucky-streak counters and randomness quiz popups.
    pub solo_miss_streak: u64,
    pub solo_miss_expected: f64,
    pub solo_streak_asked: bool,
    pub pool_miss_streak: u64,
    pub pool_miss_expected: f64,
    pub active_block_wait: f64,
    pub luck_done: Vec<String>,
    pub luck_bonus: Vec<String>,
    pub luck_queue: Vec<String>,
    pub luck_reason: String,
    /// Historical network hash-rate drops already announced.
    pub drops_seen: Vec<String>,
}
/// Bumped when eras are inserted so older saves can be remapped.
pub const DATA_REV: u32 = 7;
/// Clock multiplier available only from the developer tools.
pub const DEV_SPEED: u32 = 1000;
/// Blocks the attack's chain can grow to before anyone installs the patch.
pub const BAD_PRE_MAX: u64 = 30;
/// Blocks the corrupt chain already has when the patch can be installed.
/// The fix was not written at once: block 74,638 is from 17:05 UTC and
/// Satoshi posted the change at 20:59. No source gives the height at that
/// moment; at the pace of that night (40 blocks by 02:38) it is about 16.
pub const BAD_PRE_START: u64 = 16;
/// The other miners of August 2010 were few, so the race moved in jumps:
/// each of these is one of them, with the share of the others' hash rate
/// they bring. When the patch comes out all of them are still mining on
/// the corrupt chain; each installs it at a moment of its own.
///
/// The pace follows what the forum recorded that night. Satoshi posted the
/// fix at 20:59 UTC; at 22:58 the good chain was still "at 74638"; at
/// 02:16 it had 14 blocks and "more than half" of the nodes he saw had
/// upgraded; it overtook the bad chain around block 74,689 to 74,691.
pub const RACE_MINERS: [f64; 8] = [0.24, 0.18, 0.15, 0.12, 0.10, 0.09, 0.07, 0.05];
/// A chapter in which the network follows two chains for a while and the
/// player has to get the right one ahead.
pub struct Split {
    pub era: &'static str,
    /// The research that puts the player on the right chain.
    pub fix: &'static str,
    /// Height of the first block the two chains disagree about.
    pub first: u64,
    /// The other miners: name (if known), share of their hash rate, and
    /// the moment (simulated seconds from the start of the race) they move
    /// to the right chain. A negative moment is left to the dice: least,
    /// mean and most, below.
    pub miners: &'static [(&'static str, f64, f64)],
    pub switch_min_s: f64,
    pub switch_mean_s: f64,
    pub switch_max_s: f64,
    /// Names on screen: the chain to beat, those still mining it, the
    /// chain to save.
    pub bad: L,
    pub stuck: L,
    pub good: L,
}
pub static SPLITS: &[Split] = &[
    Split {
        era: "overflow", fix: "patch", first: OVERFLOW_BLOCK,
        miners: &[("", 0.24, -1.0), ("", 0.18, -1.0), ("", 0.15, -1.0), ("", 0.12, -1.0), ("", 0.10, -1.0), ("", 0.09, -1.0), ("", 0.07, -1.0), ("", 0.05, -1.0)],
        switch_min_s: RACE_SWITCH_MIN_S, switch_mean_s: RACE_SWITCH_MEAN_S, switch_max_s: RACE_SWITCH_MAX_S,
        bad: L { es: "CADENA CORRUPTA", en: "CORRUPT CHAIN" }, stuck: L { es: "SIN PARCHE", en: "WITHOUT PATCH" }, good: L { es: "CADENA CORREGIDA", en: "CORRECTED CHAIN" },
    },
    Split {
        era: "fork2013", fix: "downgrade", first: FORK_BLOCK,
        miners: FORK_MINERS,
        // The stragglers: hours later than everyone else.
        switch_min_s: 4.0 * 3600.0, switch_mean_s: 2.0 * 3600.0, switch_max_s: 8.0 * 3600.0,
        bad: L { es: "CADENA DE LA 0.8", en: "0.8 CHAIN" }, stuck: L { es: "EN LA 0.8", en: "ON 0.8" }, good: L { es: "CADENA DE LA 0.7", en: "0.7 CHAIN" },
    },
];
/// The other miners on the night of 11 to 12 March 2013 (see
/// `Split::miners`): who was on 0.8, and how long after the split each got
/// back onto the chain every node could read.
///
/// From BIP 50 ("around 60% of the mining hash power" on the 0.8 chain) and
/// the #bitcoin-dev log of that night: BTC Guild was "about half of the 0.8
/// chain fork" and had all its servers on 0.7 by 02:36 UTC; OzCoin turned
/// its 0.8 nodes off at 01:49; Slush's pool, which had mined the big block,
/// was on the 0.7 chain from about 03:15; some of 50BTC's nodes by 05:01;
/// Eligius and EclipseMC were never affected, and Deepbit ran much older
/// code. The split itself is taken as 23:20 UTC. Apart from BTC Guild's
/// half of the 60 %, the individual shares are the game's estimates.
pub const FORK_MINERS: &[(&str, f64, f64)] = &[
    ("BTC Guild", 0.30, 11_000.0),
    ("Slush", 0.12, 14_000.0),
    ("50BTC", 0.08, 20_400.0),
    ("OzCoin", 0.06, 9_000.0),
    ("", 0.04, -1.0),
    ("Deepbit", 0.14, 0.0),
    ("Eligius", 0.10, 0.0),
    ("EclipseMC", 0.06, 0.0),
    ("", 0.10, 0.0),
];
/// Mean time a miner takes to hear of the patch and install it, the least
/// it can take, and the most (simulated seconds).
pub const RACE_SWITCH_MEAN_S: f64 = 5.5 * 3600.0;
pub const RACE_SWITCH_MIN_S: f64 = 600.0;
pub const RACE_SWITCH_MAX_S: f64 = 14.0 * 3600.0;
/// A block reward can only be spent once this many blocks have been built
/// on top of it (COINBASE_MATURITY in Bitcoin's code, since version 0.1).
pub const COINBASE_MATURITY: u64 = 100;
/// Height of the August 2010 overflow block and of the block where the
/// corrected chain overtook the bad one.
pub const OVERFLOW_BLOCK: u64 = 74_638;
/// (In real history the corrected chain got ahead at block 74,691.)
pub const OVERFLOW_FIXED: u64 = 74_691;
/// The March 2013 fork: first diverging block, and where 0.7 pulled ahead.
pub const FORK_BLOCK: u64 = 225_430;
pub const FORK_FIXED: u64 = 225_454;
/// Upper edges (simulated minutes) of the interval histogram buckets.
pub const INTERVAL_EDGES: [f64; 7] = [2.0, 5.0, 10.0, 15.0, 20.0, 30.0, 45.0];


fn default_vo_speed() -> u16 {
    100
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub lang: String,
    pub muted: bool,
    pub reduced: bool,
    pub seen: Vec<String>,
    pub voice: bool,
    /// Film playback speed in percent: 100 (1×), 125 (1.25×), 150 (1.5×).
    #[serde(default = "default_vo_speed")]
    pub vo_speed: u16,
    pub haptics: bool,
    pub awake: bool,
    /// Room tone: fans and machines, following what happens in the room.
    pub ambient: bool,
    /// Background music, outside films.
    pub music: bool,
    /// Hide Android's status and navigation bars.
    pub fullscreen: bool,
    /// 0 automatic, 1 portrait, 2 landscape; absent in older preferences.
    pub orientation: u8,
    /// Developer tools unlocked (tap the version line seven times).
    pub dev: bool,
    /// A chapter's opening film starts by itself. Off: the chapter card
    /// offers it, and the chapter can be played without it.
    pub autofilm: bool,
    /// Maximum number of updates used to settle one absence.
    pub offline_ticks: u32,
    /// Preferred interval between interface updates, in milliseconds.
    pub ui_interval_ms: u16,
}
impl Default for Prefs {
    fn default() -> Self {
        Prefs { lang: "en".into(), muted: false, reduced: false, seen: Vec::new(), voice: true, vo_speed: 100, haptics: true, awake: false, ambient: true, music: true, fullscreen: true, orientation: 0, dev: false, autofilm: true, offline_ticks: 2000, ui_interval_ms: 33 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Mine,
    Rigs,
    Research,
    Chain,
    More,
    Goals,
    Achievements,
    Films,
    Settings,
    Cinema,
    Era,
    Glossary,
    Stats,
    Attack,
    Library,
    Pool,
    Voices,
    Quizzes,
    /// The documents behind each era, one page per era.
    Sources,
    /// Bitcoin staking.
    Stake,
    /// The optional encyclopedia: its index, and one entry.
    Code,
    Lesson,
}

/// Where the player is in the attacker's terminal: which amounts are set,
/// which screen is up (0 build, 1 the network checks it, 2 the aftermath)
/// and when that screen opened.
#[derive(Clone, Copy, Debug, Default)]
pub struct Exploit {
    pub level: usize,
    pub phase: u8,
    pub at: i64,
}

/// Summary shown after the game settles time spent away.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Away {
    pub seconds: f64,
    pub speed: u32,
    pub own: u64,
    pub net: u64,
    pub stale: u64,
    pub earned: u64,
    pub retargets: u32,
    pub emails: u64,
    pub halving: bool,
    /// Real seconds with nothing mining, and with only part of the farm.
    pub down_s: f64,
    pub partial_s: f64,
    pub node_fault: bool,
    pub dev_faults: u32,
    pub auto: u32,
    pub outage: bool,
    /// BTC paid by the pool.
    pub pool: u64,
    /// Blocks found by your pool, and those of them your machines found.
    pub pool_blocks: u64,
    pub found: u64,
    /// Chain height when you left and now.
    pub h0: u64,
    pub h1: u64,
    pub outages: u32,
    pub net_outs: u32,
    /// Whether you were in a pool.
    pub pooled: bool,
}

/// A resumable offline calculation. Baselines keep the final summary accurate
/// even when a save interrupts processing between two frames.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Catchup {
    pub remaining: f64,
    pub total: f64,
    pub ticks_left: u32,
    pub ticks_total: u32,
    pub summary: Away,
    wallet: u64,
    pool: u64,
    pool_blocks: u64,
    found: u64,
    mail_carry: f64,
}

pub struct Game {
    pub core: Core,
    pub s: Save,
    pub p: Prefs,
    pub dir: PathBuf,
    pub page: Page,
    /// The page drawn last frame and when it came on screen (it slides in).
    pub page_seen: Page,
    pub page_at: i64,
    pub hits: Vec<crate::draw::Hit>,
    pub fx: Vec<Fx>,
    pub last_real: i64,
    pub last_saved: i64,
    pub mail_carry: f64,
    pub manual_pending: f64,
    pub overclock: f64,
    /// Thermal buildup (0..1) while pushing manual overclock near its cap.
    pub overclock_heat: f64,
    /// Real timestamp until which thermal throttling cools the rack.
    pub thermal_until: i64,
    pub combo: u32,
    pub last_tap: i64,
    pub pressed_at: i64,
    pub last_hash: [u8; 32],
    pub last_hash_ok: bool,
    pub last_hash_at: i64,
    pub last_zero_bits: u32,
    pub near_miss_at: i64,
    pub near_miss_bits: u32,
    pub tap_count_session: u64,
    pub toast: Option<(String, i64, u8)>,
    pub away: Option<Away>,
    catchup_started: bool,
    /// The halving that has just happened: (height, subsidy before, after).
    pub halving_card: Option<(u64, u64, u64)>,
    pub replay_note: u8,
    pub cinema: crate::cinema::CinemaState,
    pub reward_pending: bool,
    pub scroll: f32,
    pub goal_flash: i64,
    pub era_card_seen: bool,
    pub save_error: bool,
    pub feed: VecDeque<(String, i64, u8)>,
    pub reset_at: i64,
    pub max_scroll: f32,
    /// Scroll a full-size modal on a short landscape screen. Not saved.
    pub overlay_scroll: f32,
    pub overlay_max_scroll: f32,
    /// Recent attempts for the on-screen log: (counter, hash, valid, manual).
    pub attempts: VecDeque<(u64, [u8; 32], bool, bool)>,
    /// Wallet value shown in the header (eases toward the real one).
    pub wallet_shown: f64,
    /// Hash rate and share shown in the HUD (ease smoothly between updates).
    pub rate_shown: f64,
    pub share_shown: f32,
    /// Expanded card id in long archive lists (Library / Glossary).
    pub expanded_card: Option<String>,
    /// Wrong checkpoint answer to explain: (era, choice).
    pub quiz_note: Option<(usize, u8)>,
    pub buy_flash: i64,
    /// Milestone card: 0 story, 1 question, 2 result.
    pub ms_phase: u8,
    pub ms_choice: Option<u8>,
    pub ms_at: i64,
    /// A milestone being re-read from the timeline (no reward).
    pub ms_review: Option<usize>,
    /// Unlucky-streak quiz card: 0 question, 1 result.
    pub luck_phase: u8,
    pub luck_choice: Option<u8>,
    pub luck_at: i64,
    pub luck_review: Option<usize>,
    pub active_chunk: f64,
    pub attack: crate::attack::Attack,
    pub dev_taps: (u32, i64),
    /// Upgrade whose background text is unfolded on its card.
    pub info_open: Option<String>,
    /// Hardware waiting for the second, confirming tap on «Retire».
    pub retire_ask: Option<(usize, i64)>,
    /// Per-share pool income not yet shown as a floating number, and when
    /// the last one was shown.
    pub pps_acc: f64,
    pub pps_last: i64,
    /// First block shown in the workshop's chain row while the player is
    /// looking back (None = follow the block being mined).
    pub chain_view: Option<usize>,
    /// How many blocks were valid when the player moved the row: the view
    /// stays put until the block being mined changes.
    pub chain_view_valid: u32,
    /// Sideways finger travel not yet turned into a step along the row.
    pub chain_drag: f32,
    /// Where the row is drawn, in blocks: it glides towards where it should
    /// be instead of jumping (negative until the first frame).
    pub chain_pos: f32,
    pub chain_pos_at: i64,
    /// The Sources pages: the era in view, the finger travel not yet turned
    /// into a page, and where the pages are drawn (in eras).
    /// The attacker's terminal of the overflow chapter.
    pub exploit: Exploit,
    /// Share of unaware miners the core's parameters were last set for.
    pub race_f_applied: f64,
    /// Whether the last frame found the replayed chapter finished.
    pub replay_done_cached: bool,
    pub src_view: usize,
    pub src_drag: f32,
    pub src_pos: f32,
    pub src_pos_at: i64,
    /// The strip of the lab and of mainnet: how many blocks back the player
    /// has slid it, the finger travel still unspent, and where it is drawn.
    /// The block whose details are on screen: (workshop block?, height or
    /// index, when it was touched).
    pub block_info: Option<(bool, u64, i64)>,
    /// Set when a block is touched, cleared once its card has been counted.
    pub block_viewed_at: i64,
    /// The player put the node-down box aside (until the next fault).
    pub node_box_hidden: bool,
    /// The clock panel (opened from the top right) is on screen.
    pub clock_open: bool,
    /// The card that explains where your unspendable rewards are.
    pub mature_open: bool,
    /// The card with the author's donation address.
    pub donate_open: bool,
    /// The voice that had just arrived when the Voices page was opened:
    /// the page moves to it (once) and marks it as new.
    pub voice_mark: Option<String>,
    pub voice_jump: bool,
    /// The encyclopedia entry on screen, the state of its bench, and the
    /// last wrong answer (question, choice).
    pub lesson: usize,
    /// The encyclopedia: which half is open (0 concepts, 1 source code)
    /// and whether the entry on screen belongs to the source half.
    pub code_tab: u8,
    pub lesson_src: bool,
    pub lab: crate::code::State,
    pub code_note: Option<(usize, u8)>,
    pub race_view: usize,
    /// Blocks drawn in the strip that are not in `recent` (the corrupt
    /// chain's), and the count of corrected blocks the view last followed.
    pub race_extra: usize,
    pub race_follow: u64,
    pub race_drag: f32,
    pub race_pos: f32,
    pub race_pos_at: i64,
    /// Latest blocks of the workshop experiments: true = it collided.
    pub stream: VecDeque<bool>,
    /// The three workshop computers of the fast-machine chapter.
    pub net: crate::forknet::Net,
    /// Last historical hash-rate drop multiplier pushed to the core.
    pub last_drop_mult: f64,
}

pub fn btc(sat: u64) -> f64 {
    sat as f64 / 1e8
}

impl Game {
    pub fn open(path: &str, lang: &str, wasm: &[u8], now: i64) -> Result<Self, String> {
        let mut g = Self::open_interactive(path, lang, wasm, now)?;
        while g.catchup_active() {
            g.catchup_step(now);
        }
        g.save(now);
        Ok(g)
    }

    /// Product entry point: show the game before processing time spent away.
    pub fn open_interactive(path: &str, lang: &str, wasm: &[u8], now: i64) -> Result<Self, String> {
        let dir = PathBuf::from(path);
        crate::store::init(&dir)?;
        let p: Prefs = crate::store::read(&dir, "prefs.json")
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| Prefs { lang: if lang.starts_with("es") { "es".into() } else { "en".into() }, ..Default::default() });
        let core = Core::new(wasm)?;
        let mut g = Game {
            core,
            s: Save::default(),
            p,
            dir,
            page: Page::Mine,
            page_seen: Page::Mine,
            page_at: 0,
            hits: Vec::new(),
            fx: Vec::new(),
            last_real: now,
            last_saved: now,
            mail_carry: 0.0,
            manual_pending: 0.0,
            overclock: 0.0,
            overclock_heat: 0.0,
            thermal_until: 0,
            combo: 0,
            last_tap: 0,
            pressed_at: 0,
            last_hash: [0xff; 32],
            last_hash_ok: false,
            last_hash_at: 0,
            last_zero_bits: 0,
            near_miss_at: 0,
            near_miss_bits: 0,
            tap_count_session: 0,
            toast: None,
            away: None,
            catchup_started: false,
            halving_card: None,
            replay_note: 0,
            cinema: Default::default(),
            reward_pending: false,
            scroll: 0.0,
            goal_flash: 0,
            era_card_seen: false,
            save_error: false,
            feed: VecDeque::new(),
            reset_at: 0,
            max_scroll: 0.0,
            overlay_scroll: 0.0,
            overlay_max_scroll: 0.0,
            attempts: VecDeque::new(),
            wallet_shown: 0.0,
            rate_shown: 0.0,
            share_shown: 0.0,
            expanded_card: None,
            quiz_note: None,
            buy_flash: 0,
            ms_phase: 0,
            ms_choice: None,
            ms_at: 0,
            ms_review: None,
            luck_phase: 0,
            luck_choice: None,
            luck_at: 0,
            luck_review: None,
            active_chunk: 0.0,
            attack: Default::default(),
            dev_taps: (0, 0),
            info_open: None,
            retire_ask: None,
            pps_acc: 0.0,
            pps_last: 0,
            net: crate::forknet::Net::new(RUSH_NODES, RUSH_DELAY_S, now as u64),
            last_drop_mult: 1.0,
            chain_view: None,
            chain_view_valid: 0,
            chain_drag: 0.0,
            chain_pos: -1.0,
            chain_pos_at: 0,
            exploit: Exploit::default(),
            race_f_applied: 0.0,
            replay_done_cached: false,
            src_view: 0,
            src_drag: 0.0,
            src_pos: 0.0,
            src_pos_at: 0,
            block_info: None,
            block_viewed_at: 0,
            node_box_hidden: false,
            clock_open: false,
            mature_open: false,
            donate_open: false,
            voice_mark: None,
            voice_jump: false,
            lesson: 0,
            code_tab: 0,
            lesson_src: false,
            lab: [0; 4],
            code_note: None,
            race_view: 0,
            race_extra: 0,
            race_follow: u64::MAX,
            race_drag: 0.0,
            race_pos: 0.0,
            race_pos_at: 0,
            stream: VecDeque::new(),
        };
        g.restore(now)?;
        Ok(g)
    }

    /// Whether the interface is in English. One-language builds know the
    /// answer when they are compiled, and the other language's text goes.
    #[cfg(not(any(feature = "only_es", feature = "only_en")))]
    pub fn en(&self) -> bool {
        self.p.lang == "en"
    }
    #[cfg(feature = "only_es")]
    #[inline(always)]
    pub fn en(&self) -> bool {
        false
    }
    #[cfg(all(feature = "only_en", not(feature = "only_es")))]
    #[inline(always)]
    pub fn en(&self) -> bool {
        true
    }
    pub fn t(&self, es: &str, en: &str) -> String {
        if self.en() { en } else { es }.to_string()
    }
    pub fn era(&self) -> &'static EraDef {
        &ERAS[self.s.era.min(ERAS.len() - 1)]
    }
    pub fn kind(&self) -> Kind {
        self.era().kind
    }
    pub fn save_prefs(&mut self) {
        if let Ok(v) = serde_json::to_vec(&self.p) {
            self.save_error |= !crate::store::write(&self.dir, "prefs.json", &v);
        }
    }
    /// Write the campaign to disk. Returns whether it really got there.
    pub fn save(&mut self, now: i64) -> bool {
        self.s.format = SAVE_FORMAT;
        self.s.saved_at = now;
        self.s.core = sim::hex(&self.core.state_bytes());
        self.s.rush_net = if matches!(self.kind(), Kind::Rush | Kind::Tempo) { Some(self.net.clone()) } else { None };
        self.save_error = match serde_json::to_vec(&self.s) {
            Ok(v) => !crate::store::write(&self.dir, "campaign.json", &v),
            Err(_) => true,
        };
        self.last_saved = now;
        !self.save_error
    }
    // -------------------------------------------------------------------
    // Replaying the labs. Only the place that is open moves: the campaign
    // and the other labs stay frozen exactly where they were left.
    // -------------------------------------------------------------------
    /// Era the campaign has reached, wherever the player is right now.
    pub fn campaign_era(&self) -> usize {
        if self.s.visiting { self.s.home_era } else { self.s.era }
    }
    /// The labs before mainnet that the campaign has already left behind.
    pub fn can_replay(&self, era: usize) -> bool {
        // Every chapter the campaign has left behind, labs and mainnet alike:
        // a replay is a copy, the campaign's own chain is never rewound.
        era < ERAS.len() && (era < self.campaign_era() || self.campaign_done()) && !(self.s.visiting && self.s.era == era)
    }
    /// The campaign itself has been finished (also true while visiting).
    pub fn campaign_done(&self) -> bool {
        if self.s.visiting { self.s.home.contains("\"done\":true") } else { self.s.done }
    }
    pub fn has_slot(&self, era: usize) -> bool {
        self.s.slots.iter().any(|x| x.era == era)
    }
    /// This state as JSON, without the places it carries along.
    pub fn snapshot(&mut self, now: i64) -> String {
        self.s.format = SAVE_FORMAT;
        self.s.saved_at = now;
        self.s.core = sim::hex(&self.core.state_bytes());
        self.s.rush_net = if matches!(self.kind(), Kind::Rush | Kind::Tempo) { Some(self.net.clone()) } else { None };
        let home = std::mem::take(&mut self.s.home);
        let slots = std::mem::take(&mut self.s.slots);
        let json = serde_json::to_string(&self.s).unwrap_or_default();
        self.s.home = home;
        self.s.slots = slots;
        json
    }
    /// Leave where you are and open a lab: where it was left, or from scratch.
    pub fn visit_lab(&mut self, era: usize, fresh: bool, now: i64) -> bool {
        if !self.can_replay(era) {
            return false;
        }
        let here = self.snapshot(now);
        let mut slots = std::mem::take(&mut self.s.slots);
        let left_at = if self.s.visiting { self.s.home_left_at } else { now };
        let (home, home_era) = if self.s.visiting {
            // Hopping from one lab to another: park this one.
            let cur = self.s.era;
            slots.retain(|x| x.era != cur);
            slots.push(LabSlot { era: cur, json: here });
            (std::mem::take(&mut self.s.home), self.s.home_era)
        } else {
            (here, self.s.era)
        };
        let achievements = self.s.achievements.clone();
        let saved = if fresh { None } else { slots.iter().find(|x| x.era == era).and_then(|x| serde_json::from_str::<Save>(&x.json).ok()) };
        let resumed = saved.is_some_and(|s| self.accept(s));
        match resumed {
            true => {}
            false => {
                // A clean copy of the lab, with its own research to earn again.
                let Ok(mut base) = serde_json::from_str::<Save>(&home) else { return false };
                base.research.retain(|r| RESEARCH.iter().find(|d| d.id == r).is_none_or(|d| d.era < era));
                base.emails_total = 0;
                base.mail_easy = 0;
                base.mail_hard = 0;
                base.mail_counter = 0;
                base.replay_done = false;
                base.chain.clear();
                base.chain_nonce = 0;
                base.chain_best = 0;
                base.tampered = false;
                base.tamper_done = false;
                if ERAS[era].kind == Kind::Main {
                    // A mainnet chapter as it was then: empty pockets, no
                    // pool, no upgrades of later years, and only machines
                    // that already existed.
                    base.done = false;
                    base.exploit_done = false;
                    base.exploit_at = 0;
                    base.bad_pre = 0;
                    base.bad_post = 0;
                    base.bad_need = 0.0;
                    base.race_started = false;
                    base.race_sim_s = 0.0;
                    base.race_won_told = false;
                    base.race_all_hs = 0.0;
                    base.race_switch.clear();
                    base.wallet = 0;
                    base.immature.clear();
                    base.immature_merged.clear();
                    base.merged_pending = [0.0; 6];
                    base.merged_blocks = [0; 6];
                    base.merged_pow = true;
                    base.merged_nonce = [0; 6];
                    base.merged_tip = [[0; 32]; 6];
                    base.sat_ready = [0; 6];
                    base.sat_ready_value = [0; 6];
                    base.sat_pending.clear();
                    base.sat_sold = 0;
                    base.stake = 0;
                    base.unbond = 0;
                    base.stake_earned = 0.0;
                    base.stake_points = 0.0;
                    base.merged_bag = 0.0;
                    base.pool = String::new();
                    base.pool_on = false;
                    base.pool_carry = 0.0;
                    base.pps_due = 0.0;
                    base.pps_due_fee = 0.0;
                    base.pools_seen.clear();
                    base.power = 0;
                    base.watchdogs.clear();
                    base.retired.clear();
                    base.retired_units.clear();
                    base.node_down = false;
                    base.dev_down.clear();
                    base.dev_back.clear();
                    base.power_out_until = 0;
                    base.net_out_until = 0;
                    if base.hw.len() < HARDWARE.len() {
                        base.hw.resize(HARDWARE.len(), 0);
                    }
                    let mut newest = None;
                    for (i, h) in HARDWARE.iter().enumerate() {
                        if h.era > era {
                            base.hw[i] = 0;
                        } else {
                            newest = Some(i);
                        }
                    }
                    // If the campaign kept none of those machines, a farm of
                    // the time: about a fifth of what the others had. (2009
                    // has no machines on sale: its one PC comes with it.)
                    if let (Some(i), true) = (newest, base.hw.iter().all(|n| *n == 0)) {
                        base.hw[i] = ((ERAS[era].net_hs * 0.2 / HARDWARE[i].hs).ceil() as u64).max(1);
                    }
                    let cap = ERAS[era].max_speed;
                    base.speeds.retain(|s| *s <= cap);
                    if base.speeds.is_empty() {
                        base.speeds.push(1);
                    }
                    base.speed = base.speed.min(cap).max(1);
                    if !base.speeds.contains(&base.speed) {
                        base.speed = *base.speeds.iter().max().unwrap_or(&1);
                    }
                }
                if !self.accept(base) {
                    return false;
                }
                self.enter_era(era, now);
            }
        }
        slots.retain(|x| x.era != era);
        self.s.slots = slots;
        self.s.home = home;
        self.s.home_era = home_era;
        self.s.home_left_at = left_at;
        self.s.visiting = true;
        for a in achievements {
            if !self.s.achievements.contains(&a) {
                self.s.achievements.push(a);
            }
        }
        self.after_travel(now);
        true
    }
    /// Park the lab being replayed and go back to the campaign.
    pub fn return_home(&mut self, now: i64) -> bool {
        if !self.s.visiting {
            return false;
        }
        let Ok(home) = serde_json::from_str::<Save>(&self.s.home) else { return false };
        let here = self.snapshot(now);
        let era = self.s.era;
        let left_at = self.s.home_left_at;
        let mut slots = std::mem::take(&mut self.s.slots);
        let achievements = self.s.achievements.clone();
        let home_json = std::mem::take(&mut self.s.home);
        if !self.accept(home) {
            self.s.home = home_json;
            self.s.slots = slots;
            return false;
        }
        slots.retain(|x| x.era != era);
        slots.push(LabSlot { era, json: here });
        self.s.slots = slots;
        self.s.visiting = false;
        for a in achievements {
            if !self.s.achievements.contains(&a) {
                self.s.achievements.push(a);
            }
        }
        self.after_travel(now);
        // The campaign did not wait: on mainnet the time spent replaying
        // has passed there too, as if the game had been left alone.
        let gone = (now - left_at) as f64 / 1000.0;
        if self.kind() == Kind::Main && left_at > 0 && gone > 1.0 {
            self.queue_away(gone, now);
            self.save(now);
        }
        true
    }
    /// A replayed chapter with all its goals done: there is nothing more to
    /// earn there, so the game stops and points the way out.
    pub fn replay_done(&mut self) -> bool {
        self.s.visiting && self.era_complete()
    }
    fn after_travel(&mut self, now: i64) {
        self.fx.clear();
        self.feed.clear();
        self.attempts.clear();
        self.stream.clear();
        self.chain_view = None;
        self.away = None;
        self.era_card_seen = true;
        self.goal_flash = now;
        self.page = Page::Mine;
        self.scroll = 0.0;
        self.last_real = now;
        self.apply_params();
        self.save(now);
    }
    pub fn export_json(&mut self, now: i64) -> String {
        self.save(now);
        serde_json::to_string(&self.s).unwrap_or_default()
    }

    /// Load the campaign from disk or start a new one, then credit time away.
    pub fn restore(&mut self, now: i64) -> Result<(), String> {
        let loaded = crate::store::read(&self.dir, "campaign.json").and_then(|b| serde_json::from_slice::<Save>(&b).ok());
        match loaded {
            Some(s) if self.accept(s.clone()) => {
                let away = ((now - s.saved_at).max(0) as f64 / 1000.0).min(self.offline_cap());
                self.last_real = now;
                if away >= 30.0 {
                    self.queue_away(away, now);
                }
            }
            _ => {
                // A save this version cannot read is set aside, never
                // overwritten: it can still be recovered by hand.
                if !crate::store::set_aside(&self.dir, "campaign.json", "campaign.rejected.json") {
                    return Err(self.t("No se pudo apartar la partida ilegible; se ha conservado el archivo original.", "Could not preserve the unreadable campaign; the original save has been kept."));
                }
                self.new_campaign(now)
            }
        }
        self.last_real = now;
        if !self.catchup_active() { self.rescue_stranded(now); }
        self.save(now);
        Ok(())
    }
    pub fn accept(&mut self, s: Save) -> bool {
        // Nothing has been published yet: a save from another revision of the
        // campaign simply starts a new one.
        if s.format != SAVE_FORMAT || s.data_rev != DATA_REV || s.era >= ERAS.len() {
            return false;
        }
        let saved_speed = if ERAS[s.era].kind == Kind::Main
            && (s.speeds.contains(&s.speed) || s.dev_used && s.speed == DEV_SPEED) { s.speed.max(1) } else { 1 };
        if s.catchup.as_ref().is_some_and(|c| !c.remaining.is_finite() || !c.total.is_finite()
            || c.remaining <= 0.0 || c.remaining > c.total || c.ticks_left == 0 || c.ticks_left > c.ticks_total
            || c.summary.speed == 0 || c.summary.speed > DEV_SPEED || c.summary.speed != saved_speed
            || !c.mail_carry.is_finite() || !(0.0..1.0).contains(&c.mail_carry)
            || !c.summary.seconds.is_finite() || !c.summary.down_s.is_finite() || !c.summary.partial_s.is_finite()) {
            return false;
        }
        if s.rush_net.as_ref().is_some_and(|net| !net.valid_save(RUSH_NODES)) {
            return false;
        }
        let Some(bytes) = sim::unhex(&s.core) else { return false };
        if !self.core.load_state(&bytes) {
            return false;
        }
        self.s = s;
        self.catchup_started = false;
        // Tables that have changed size since the save was written.
        self.s.power = self.s.power.min(POWER.len() - 1);
        self.s.mempool_policy = self.s.mempool_policy.min(2);
        // Staking is no longer something you do in the game: whatever an
        // older save had locked comes back.
        self.s.wallet += self.s.stake + self.s.unbond;
        self.s.stake = 0;
        self.s.unbond = 0;
        if self.s.hw.len() < HARDWARE.len() {
            self.s.hw.resize(HARDWARE.len(), 0);
        }
        // The workshop computers come back where they were.
        if let Some(net) = self.s.rush_net.take() {
            self.net = net;
        }
        // A round of the minigame does not survive a restart: its deposit
        // is returned rather than lost.
        if self.s.attack_stake > 0 {
            self.s.wallet += self.s.attack_stake;
            self.s.attack_stake = 0;
            self.attack = Default::default();
        }
        // A milestone that was already answered is not asked again.
        let done = self.s.ms_done.clone();
        self.s.ms_queue.retain(|id| !done.contains(id));
        for (old, id) in [("pools#1", "wait2h"), ("pools#2", "flapduck"), ("pools#3", "fast5")] {
            if self.s.quiz.iter().any(|q| q == old) {
                if !self.s.luck_done.iter().any(|x| x == id) {
                    self.s.luck_done.push(id.to_string());
                }
                if !self.s.luck_bonus.iter().any(|x| x == id) {
                    self.s.luck_bonus.push(id.to_string());
                }
            }
        }
        self.s.quiz.retain(|q| !matches!(q.as_str(), "pools#1" | "pools#2" | "pools#3"));
        let ldone = self.s.luck_done.clone();
        self.s.luck_queue.retain(|id| !ldone.contains(id));
        if self.s.chain.iter().any(|b| !b.data.contains('>')) {
            // Blocks from before 2.3 used another header format.
            self.s.chain.clear();
            self.s.tampered = false;
            self.s.chain_nonce = 0;
        }
        self.s.hw.resize(HARDWARE.len(), 0);
        self.s.hw_spent.resize(HARDWARE.len(), 0);
        self.s.interval_hist.resize(INTERVAL_EDGES.len() + 1, 0);
        self.wallet_shown = self.s.wallet as f64;
        self.rate_shown = self.my_rate();
        self.share_shown = self.share() as f32;
        self.overclock_heat = 0.0;
        self.thermal_until = 0;
        if self.s.speeds.is_empty() {
            self.s.speeds.push(1);
        }
        if !self.s.speeds.contains(&self.s.speed) && !(self.s.dev_used && self.s.speed == DEV_SPEED) {
            self.s.speed = 1;
        }
        self.apply_params();
        true
    }
    pub fn import_json(&mut self, json: &str, now: i64) -> bool {
        let Ok(s) = serde_json::from_str::<Save>(json) else { return false };
        let backup = self.s.clone();
        let core_backup = self.core.state_bytes();
        let net_backup = self.net.clone();
        let attack_backup = self.attack.clone();
        let wallet_shown_backup = self.wallet_shown;
        if self.accept(s) && self.save(now) {
            self.fx.clear();
            self.page = Page::Mine;
            true
        } else {
            // Not accepted, or it could not be written: keep what was there.
            self.net = net_backup;
            self.attack = attack_backup;
            self.wallet_shown = wallet_shown_backup;
            self.s = backup;
            self.core.load_state(&core_backup);
            self.apply_params();
            false
        }
    }
    pub fn new_campaign(&mut self, now: i64) {
        let seed = (now as u64) ^ 0x5DEE_CE66_D1CE_4E5B;
        self.core.reset(seed);
        self.wallet_shown = 0.0;
        self.rate_shown = 0.0;
        self.share_shown = 0.0;
        self.overclock_heat = 0.0;
        self.thermal_until = 0;
        self.last_zero_bits = 0;
        self.near_miss_at = 0;
        self.s = Save {
            format: SAVE_FORMAT,
            started_at: now,
            speeds: vec![1],
            speed: 1,
            hw: vec![0; HARDWARE.len()],
            hw_spent: vec![0; HARDWARE.len()],
            mail_salt: seed % 1_000_000,
            data_rev: DATA_REV,
            ..Default::default()
        };
        self.enter_era(0, now);
    }

    // -------------------------------------------------------------------
    // Eras and goals
    // -------------------------------------------------------------------
    pub fn enter_era(&mut self, era: usize, now: i64) {
        // The era's starting difficulty counts your whole farm, even if
        // something happens to be down at this moment.
        let down = (self.s.node_down, std::mem::take(&mut self.s.dev_down), self.s.power_out_until);
        self.s.node_down = false;
        self.s.power_out_until = 0;
        self.enter_era_inner(era, now);
        self.s.node_down = down.0;
        self.s.dev_down = down.1;
        self.s.power_out_until = down.2;
        if down.0 || !self.s.dev_down.is_empty() || down.2 > 0 {
            self.apply_params();
        }
    }
    fn enter_era_inner(&mut self, era: usize, now: i64) {
        // The story jumps ahead: whatever was waiting has long matured.
        self.mature(true);
        let old_pool_name = self.pool().map(|p| pool_names(self.era().id)[self.pool_node_of(p) - 1]);
        if SPLITS.iter().any(|sp| sp.era == ERAS[era.min(ERAS.len() - 1)].id) {
            // A two-chain chapter always starts from the split itself.
            self.s.exploit_done = false;
            self.s.exploit_at = 0;
            self.s.race_started = false;
            self.s.race_won_told = false;
            self.s.fix_told = false;
            self.s.race_sim_s = 0.0;
            self.s.bad_pre = 1;
            self.s.bad_post = 0;
            self.s.bad_need = 0.0;
            self.s.race_all_hs = 0.0;
            self.s.race_switch.clear();
            self.s.race_seed = now as u64 | 1;
        }
        self.s.era = era.min(ERAS.len() - 1);
        self.pool_follow(old_pool_name, now);
        let e = self.era();
        self.s.era_own = 0;
        self.s.era_net = 0;
        self.s.era_stale = 0;
        self.s.era_retargets = 0;
        self.s.era_halving = false;
        self.s.era_fees = 0;
        self.s.era_earned = 0;
        self.s.era_lockin = false;
        self.s.era_solo = 0;
        self.s.era_node_ups = 0;
        self.s.era_pool_blocks = 0;
        self.s.era_pool_joined = false;
        self.s.era_expected = 0.0;
        self.s.era_pool_fees = 0;
        self.s.era_fee_skip = 0;
        self.reset_luck_streaks();
        self.s.diff_hist.clear();
        self.s.interval_hist = vec![0; INTERVAL_EDGES.len() + 1];
        self.quiz_note = None;
        self.s.era_started_at = now;
        self.s.recent.clear();
        self.feed.clear();
        self.attempts.clear();
        self.s.era_times.push(now);
        self.core.clear_counters();
        let time = self.core.time();
        match e.kind {
            Kind::Mail | Kind::Chain => {}
            Kind::Rush => {
                self.s.rush_blocks = 0;
                self.s.rush_forks = 0;
                self.s.rush_carry = 0.0;
                self.net = crate::forknet::Net::new(RUSH_NODES, RUSH_DELAY_S, now as u64 ^ 0x5EED);
            }
            Kind::Tempo => {
                self.s.tempo_pick = 0;
                self.s.tempo_tried = vec![0];
                self.s.tempo_seen = 0;
                self.s.tempo_lost = 0;
                self.net = self.tempo_net(now);
            }
            Kind::Lab => {
                self.s.lab_fast = 0;
                self.s.lab_retarget = false;
                self.core.set_chain(0, e.net_hs * LAB_TARGET_S / sim::TWO_32, time);
            }
            Kind::Main => {
                if era == first_mainnet_era() {
                    // Block 0 was mined by Satoshi: it is already there.
                    self.s.recent.push_back(BlockRec { height: 0, who: 3, reward: 5_000_000_000, fee: 0, interval: 0.0, at: 0.0, node: 0 });
                    self.feed_push(format!("#0 · {}", self.t("bloque génesis, minado por Satoshi", "genesis block, mined by Satoshi")), now, 3);
                }
                if era == first_mainnet_era() && self.s.hw.iter().all(|&n| n == 0) {
                    // In 2009 you mine with the one computer you have.
                    self.s.hw[0] = 1;
                }
                self.core.set_chain(e.height, 1.0, time);
                if era > first_mainnet_era() {
                    // The chain did not start today: its latest blocks are
                    // on screen from the first moment. On the night of the
                    // overflow the tip is the attack's own block, which the
                    // screen draws apart.
                    let tip = e.height;
                    for k in (0..6u64).rev() {
                        let h = tip.saturating_sub(k);
                        self.s.recent.push_back(BlockRec { height: h, who: 0, reward: 0, fee: 0, interval: MAIN_TARGET_S, at: (time - (k as f64 + 1.0) * MAIN_TARGET_S).max(1.0), node: (h % 4) as u8 + 1 });
                    }
                }
            }
        }
        self.s.net_base_time = self.core.time();
        self.apply_params();
        if e.kind == Kind::Main {
            // From 2009's minimum difficulty of 1 onwards, the historical
            // difficulty already includes your carried-over hardware and the
            // competitors it attracted.
            let total = if era == first_mainnet_era() { e.net_hs } else { self.core.network_rate() + self.my_rate() };
            // Until block 32,256 the real difficulty never left its minimum.
            let diff = if e.height < FIRST_RISE { 1.0 } else { (total * MAIN_TARGET_S / sim::TWO_32).max(1.0) };
            self.core.set_chain(e.height, diff, time);
            self.apply_params();
            self.s.era_start_rate = self.raw_rate();
        }
        if matches!(e.kind, Kind::Lab | Kind::Main) {
            let d = self.core.difficulty();
            self.s.diff_hist.push_back(d);
        }
        self.goal_flash = now;
        self.era_card_seen = false;
    }

    pub fn goal_done(&mut self, goal: Goal) -> bool {
        let (v, n) = self.goal_progress(goal);
        v >= n
    }
    /// Progress as (value, needed).
    pub fn goal_progress(&mut self, goal: Goal) -> (f64, f64) {
        if goal == Goal::Overtake {
            if self.s.race_won_told {
                return (1.0, 1.0);
            }
            let (good, bad, _) = self.chain_race().unwrap_or((0, 0, 1));
            // Done only once the race itself has seen the corrected chain
            // ahead (see `race_step`), a moment after the block that does it.
            return (good.min(bad) as f64, bad as f64 + 1.0);
        }
        if let Goal::Height(target) = goal {
            let start = self.era().height as f64;
            let now = self.core.height() as f64;
            return ((now - start).max(0.0), (target as f64 - start).max(1.0));
        }
        let share = if let Goal::Share(_) = goal { self.share() } else { 0.0 };
        let s = &self.s;
        match goal {
            Goal::Mail { n, bits } => (if bits >= MAIL_HARD_BITS { s.mail_hard } else { s.mail_easy + s.mail_hard } as f64, n as f64),
            Goal::Replay => (s.replay_done as u8 as f64, 1.0),
            Goal::Research(id) => (self.has(id) as u8 as f64, 1.0),
            // Once reached it stays reached, even while a tampered chain is being repaired.
            Goal::ChainLen(n) => (self.chain_valid().max(s.chain_best) as f64, n as f64),
            Goal::Tamper => (s.tamper_done as u8 as f64, 1.0),
            Goal::Exploit => ((s.exploit_done || s.research.iter().any(|r| r == "patch")) as u8 as f64, 1.0),
            Goal::LabFast(n) => (s.lab_fast as f64, n as f64),
            Goal::RushRate(x) => (self.rush_bps(), x),
            Goal::RushForks(n) => (s.rush_forks as f64, n as f64),
            Goal::TempoTried(n) => (s.tempo_tried.len() as f64, n as f64),
            Goal::Retargets(n) => (s.era_retargets as f64, n as f64),
            Goal::Height(_) | Goal::Overtake => (0.0, 1.0),
            Goal::OwnBlocks(n) => (s.era_own as f64, n as f64),
            Goal::Share(x) => (share, x),
            Goal::Speed(x) => ((s.speeds.iter().copied().max().unwrap_or(1) >= x) as u8 as f64, 1.0),
            Goal::Halving => (s.era_halving as u8 as f64, 1.0),
            Goal::Fees(x) => (btc((s.era_fees + s.era_pool_fees).saturating_sub(s.era_fee_skip)), x),
            Goal::LockIn => (s.era_lockin as u8 as f64, 1.0),
            Goal::SoloBlocks(n) => (s.era_solo as f64, n as f64),
            Goal::NodeRestart => ((s.era_node_ups > 0) as u8 as f64, 1.0),
            Goal::PoolJoin => (s.era_pool_joined as u8 as f64, 1.0),
            Goal::Popular(n) => (self.popular() as f64, n as f64),
            Goal::PoolBlocks(n) => (s.era_pool_blocks as f64, n as f64),
        }
    }
    /// Index of the first unfinished goal, or None when the era is complete.
    pub fn current_goal(&mut self) -> Option<usize> {
        let goals = self.era().goals;
        (0..goals.len()).find(|&i| !self.goal_done(goals[i].goal))
    }
    pub fn era_complete(&mut self) -> bool {
        self.current_goal().is_none()
    }
    pub fn advance_era(&mut self, now: i64) -> String {
        if !self.era_complete() || self.s.visiting {
            return String::new();
        }
        if self.s.era + 1 >= ERAS.len() {
            if !self.s.done {
                self.s.done = true;
                self.check_achievements(now);
                self.toast(self.t("¡Campaña completada!", "Campaign complete!"), now, 1);
            }
            self.save(now);
            return String::new();
        }
        let next = self.s.era + 1;
        let from = self.era().year.to_string();
        self.enter_era(next, now);
        self.fx.clear();
        self.page = Page::Mine;
        self.scroll = 0.0;
        self.check_achievements(now);
        self.save(now);
        if let (Some(film), true) = (ERAS[next].film, self.p.autofilm) {
            return crate::cinema::open(self, film, now);
        }
        self.fx.push(Fx::new(FxKind::Warp { from, to: ERAS[next].year.to_string() }, now, 1800));
        "era".into()
    }

    // -------------------------------------------------------------------
    // Research, hardware, speed and power
    // -------------------------------------------------------------------
    pub fn has(&self, id: &str) -> bool {
        self.s.research.iter().any(|r| r == id)
    }
    pub fn effects(&self) -> impl Iterator<Item = &'static Effect> + '_ {
        RESEARCH.iter().filter(|r| self.has(r.id)).flat_map(|r| r.effect.iter())
    }
    pub fn research_req_met(&mut self, r: &ResearchDef) -> bool {
        if self.s.era < r.era {
            return false;
        }
        // Nothing to sell until a merged-mined chain exists.
        if r.id == "autodump" && self.kind() == Kind::Main && !MERGED.iter().any(|m| self.core.height() >= m.start) {
            return false;
        }
        // Each of these waits for the day its idea appeared.
        let from = match r.id {
            "sathunt" | "exotics" => crate::sats::ORDINALS_FROM,
            "bitmap" => crate::sats::BITMAP_FROM,
            "auxnodes" => MERGED[0].start,
            "lnchannel" => 513_500,
            "anchors" => 667_000,
            "lnpayout" => 831_000,
            _ => 0,
        };
        if from > 0 && self.kind() == Kind::Main && self.core.height() < from {
            return false;
        }
        let here = self.s.era == r.era;
        match r.req {
            Req::None => true,
            Req::Mail(n, bits) => {
                let v = if bits >= MAIL_HARD_BITS { self.s.mail_hard } else { self.s.mail_easy + self.s.mail_hard };
                !here || v >= n
            }
            Req::Replay => self.s.replay_done,
            Req::ChainLen(n) => !here || self.chain_valid() >= n || self.s.chain_best >= n,
            Req::LabFast(n) => !here || self.s.lab_fast >= n,
            Req::RushBlocks(n) => !here || self.s.rush_blocks >= n,
            Req::TempoTried(n) => !here || self.s.tempo_tried.len() as u32 >= n,
            Req::OwnBlocks(n) => !here || self.s.era_own >= n,
            Req::Stale(n) => !here || self.s.era_stale >= n || self.s.era_own >= 10,
            Req::Research(id) => self.has(id),
        }
    }
    /// Historical baseline mean fees per 10-minute block at this height (BTC).
    pub fn base_fee_btc(&mut self) -> f64 {
        if self.kind() != Kind::Main {
            return 0.0;
        }
        let h = self.core.height().max(self.era().height);
        crate::fees_data::mean_fee_sat(h) / 1e8
    }
    /// Expected simulated seconds per mainnet block at current difficulty and hash rate.
    pub fn expected_block_s(&mut self) -> f64 {
        if self.kind() != Kind::Main {
            return LAB_TARGET_S;
        }
        let total = self.my_rate() + self.others_rate();
        let diff = self.core.difficulty();
        if total > 0.0 && diff > 0.0 {
            diff * sim::TWO_32 / total
        } else {
            MAIN_TARGET_S
        }
    }
    /// Block-pace multiplier on per-block fees: slower blocks gather more
    /// seconds of incoming transactions (more txs per block when space allows,
    /// or higher sat/vB bidding when full), keeping era fees/second steady.
    pub fn fee_pace_mult(&mut self) -> f64 {
        if self.kind() != Kind::Main {
            return 1.0;
        }
        (self.expected_block_s() / MAIN_TARGET_S).clamp(0.5, 2.5)
    }
    /// Mean fees per block right now, from real history scaled by block pace (BTC).
    pub fn fee_btc_now(&mut self) -> f64 {
        self.base_fee_btc() * self.fee_pace_mult()
    }
    /// Whether this mode distributes the chain's rewards (launch/research checked separately).
    pub fn merged_available(&self, id: &str) -> bool {
        match self.pool() {
            Some(p) => {
                let name = pool_names(self.era().id)[self.pool_node_of(p) - 1];
                pool_merged_chains(name).contains(&id)
            }
            // Managed nodes include an automatic watchdog: no separate repair loop.
            None => self.has("auxnodes"),
        }
    }
    /// Expected auxiliary value as a fraction of BTC-equivalent mining work.
    pub fn merged_bonus(&mut self) -> f64 {
        if self.kind() != Kind::Main || !self.has("merged") {
            return 0.0;
        }
        let h = self.core.height();
        MERGED.iter().filter(|m| self.merged_available(m.id)).map(|m| merged_rate(m, h)).sum()
    }
    pub fn autodump(&self) -> bool {
        !self.s.autodump_off && self.autodump_owned()
    }
    pub fn autodump_owned(&self) -> bool {
        self.effects().any(|e| *e == Effect::AutoDump)
    }
    /// The reward of blocks you just found solo: it exists, but it is not
    /// spendable until 100 more blocks are built on top. If the chain
    /// reorganised and your block were left out, coins already spent would
    /// vanish from every payment made with them; the wait makes that
    /// practically impossible.
    fn immature_add(&mut self, sat: u64, now: i64) {
        let h = self.core.height();
        if sat > 0 {
            // Several blocks counted at once (time away): date them halfway.
            let from = self.s.immature_h.clamp(h.saturating_sub(COINBASE_MATURITY), h);
            self.s.immature.push(((from + h).div_ceil(2), sat));
            if !self.s.maturity_told {
                self.s.maturity_told = true;
                let msg = self.t("Tu recompensa existe, pero aún no se puede gastar: madura cuando haya 100 bloques encima. Así nadie cobra monedas de un bloque que luego quede fuera de la cadena.", "Your reward exists but cannot be spent yet: it matures once 100 blocks are on top of it. That way nobody spends coins from a block that later falls out of the chain.");
                self.feed_push(msg.clone(), now, 1);
                self.toast(msg, now, 0);
            }
        }
        self.s.immature_h = h;
    }
    /// Move to the wallet every reward that already has its 100 blocks
    /// (or all of them, when the story jumps years ahead).
    pub fn mature(&mut self, all: bool) -> u64 {
        let h = self.core.height();
        let mut paid = 0;
        self.s.immature.retain(|(at, sat)| {
            if all || h >= at + COINBASE_MATURITY {
                paid += sat;
                false
            } else {
                true
            }
        });
        self.s.wallet += paid;
        // Auxiliary rewards use the same simplified maturity clock in this game.
        let mut merged = 0.0;
        self.s.immature_merged.retain(|(at, v)| {
            if all || h >= at + COINBASE_MATURITY {
                merged += v;
                false
            } else {
                true
            }
        });
        self.merged_release(merged);
        self.mature_sats(all);
        paid
    }
    pub fn immature_merged_total(&self) -> f64 {
        self.s.immature_merged.iter().map(|(_, v)| v).sum()
    }
    pub fn immature_total(&self) -> u64 {
        self.s.immature.iter().map(|(_, s)| s).sum()
    }
    /// Rewards waiting for their hundred blocks: how much, how many blocks
    /// until the first can be spent, and about how long that is for you.
    pub fn maturity_wait(&mut self) -> Option<(u64, u64, f64)> {
        let total = self.immature_total();
        let left = self.immature_next()?;
        if total == 0 {
            return None;
        }
        let secs = left as f64 * self.block_interval() / f64::from(self.speed());
        Some((total, left, secs))
    }
    /// A goal that needs money you have mined but cannot spend yet.
    pub fn goal_maturing(&mut self, goal: Goal) -> Option<String> {
        let price = match goal {
            Goal::Speed(x) if !self.s.speeds.contains(&x) => self.speed_price(x)?,
            Goal::Research(id) if !self.has(id) => {
                let r = RESEARCH.iter().find(|r| r.id == id)?;
                self.research_cost(r)
            }
            _ => return None,
        };
        if self.s.wallet >= price {
            return None;
        }
        let (total, left, secs) = self.maturity_wait()?;
        let en = self.en();
        Some(if en {
            format!("You have mined {} but it is still maturing: the first in {left} blocks (≈ {}).", fmt_btc(total, en), fmt_duration(secs, en))
        } else {
            format!("Has minado {} pero aún maduran: los primeros, en {left} bloques (≈ {}).", fmt_btc(total, en), fmt_duration(secs, en))
        })
    }
    /// Blocks left until the oldest waiting reward can be spent.
    pub fn immature_next(&mut self) -> Option<u64> {
        let h = self.core.height();
        self.s.immature.iter().map(|(at, _)| (at + COINBASE_MATURITY).saturating_sub(h)).min()
    }
    /// Sell the unsold merged-mining coins for BTC at their current value.
    pub fn dump(&mut self) -> u64 {
        let v = self.s.merged_bag.max(0.0) as u64;
        self.s.merged_bag = 0.0;
        self.s.wallet += v;
        self.s.total_merged += v;
        v
    }
    /// Price index: BTC a 10 % share earns in one simulated day this era.
    pub fn price_index(&mut self) -> f64 {
        let e = self.era();
        if e.kind != Kind::Main {
            return 0.0;
        }
        let height = self.core.height().max(e.height);
        let reward = btc(self.core.subsidy_sat(height)) + self.base_fee_btc();
        // Everything is priced for a miner of the size you can be in this era.
        reward * 144.0 * 0.10 * player_scale(self.s.era)
    }
    pub fn research_cost(&mut self, r: &ResearchDef) -> u64 {
        if r.cost <= 0.0 {
            return 0;
        }
        (r.cost * self.price_index() * 1e8 * self.perk_mult(|p| if let crate::perks::Perk::Research(x) = p { Some(x) } else { None })).round() as u64
    }
    pub fn buy_research(&mut self, id: &str, now: i64) -> bool {
        let Some(r) = RESEARCH.iter().find(|r| r.id == id) else { return false };
        if self.has(id) || !self.research_req_met(r) {
            return false;
        }
        let cost = self.research_cost(r);
        if self.s.wallet < cost {
            return false;
        }
        self.s.wallet -= cost;
        self.s.research.push(id.to_string());
        if r.effect.contains(&Effect::Retarget) {
            self.s.lab_retarget = true;
        }
        self.apply_params();
        self.toast(format!("{} ✓", r.title.get(self.en())), now, 1);
        self.check_achievements(now);
        true
    }
    pub fn hw_available(&self, i: usize) -> bool {
        self.kind() == Kind::Main && HARDWARE[i].era <= self.s.era && !self.is_retired(i)
    }
    /// On sale: the newest kind of machine that exists and the one before
    /// it. Counted in generations, not chapters, so a chapter that brings
    /// no new hardware does not empty the shop.
    pub fn hw_on_sale(&self, i: usize) -> bool {
        i < HARDWARE.len() && self.hw_available(i) && (i + 1..HARDWARE.len()).filter(|&j| HARDWARE[j].era <= self.s.era).count() < 2
    }
    pub fn is_retired(&self, i: usize) -> bool {
        self.s.retired.iter().any(|x| x == HARDWARE[i].id)
    }
    /// A type can be retired once a newer generation is on sale.
    pub fn can_retire(&self, i: usize) -> bool {
        // Only once you already own machines of a newer kind: retiring the
        // last thing that hashes would leave you with no way to earn.
        i < HARDWARE.len() && self.s.hw[i] > 0 && !self.is_retired(i) && (i + 1..HARDWARE.len()).any(|j| self.hw_available(j) && self.s.hw[j] > 0)
    }
    /// A newer kind is on sale but the player owns none of it yet.
    pub fn retire_needs_newer(&self, i: usize) -> bool {
        i < HARDWARE.len() && self.s.hw[i] > 0 && !self.is_retired(i) && !self.can_retire(i) && (i + 1..HARDWARE.len()).any(|j| self.hw_available(j))
    }
    /// A campaign with no machine at all and no money for one cannot go on.
    /// It gets one lot of the oldest kind still on sale, so that it can.
    pub fn rescue_stranded(&mut self, now: i64) -> bool {
        if self.kind() != Kind::Main || self.s.hw.iter().any(|n| *n > 0) {
            return false;
        }
        let Some(i) = (0..HARDWARE.len()).find(|&i| self.hw_on_sale(i)).or_else(|| (0..HARDWARE.len()).rev().find(|&i| self.hw_available(i))) else { return false };
        if self.s.wallet + self.immature_total() >= self.hw_price(i) {
            return false;
        }
        self.s.hw[i] = self.lot_units(i);
        self.apply_params();
        let name = HARDWARE[i].name.get(self.en());
        let msg = if self.en() { format!("You had no machines left and no money for one: a fellow miner lends you a lot of {name}.") } else { format!("Te habías quedado sin máquinas y sin dinero para una: otro minero te presta un lote de {name}.") };
        self.feed_push(msg.clone(), now, 3);
        self.toast(msg, now, 1);
        true
    }
    /// Machines per lot: about 1 % of the other miners' hash rate, rounded
    /// to 1, 2 or 5 × 10^n machines.
    pub fn lot_units(&mut self, i: usize) -> u64 {
        let h = &HARDWARE[i];
        let others = self.others_rate().max(self.era().net_hs);
        nice_round((others * LOT_FRACTION * player_scale(self.s.era) / h.hs).max(1.0))
    }
    pub fn hw_price(&mut self, i: usize) -> u64 {
        let e = self.era();
        if e.kind != Kind::Main {
            return u64::MAX;
        }
        let h = &HARDWARE[i];
        let lot_hs = h.hs * self.lot_units(i) as f64;
        let hh = self.core.height().max(e.height);
        let reward = btc(self.core.subsidy_sat(hh)) + self.base_fee_btc();
        let others = self.others_rate().max(e.net_hs).max(1.0);
        let mine = (self.raw_rate() - self.s.era_start_rate).max(0.0);
        let history = self.history_rate().max(1.0);
        let base = PAYBACK_DAYS * 144.0 * reward * lot_hs / others;
        // Older generations get cheaper once they are obsolete.
        let age = self.s.era.saturating_sub(h.era) as i32;
        let discount = self.perk_mult(|p| if let crate::perks::Perk::Hardware(x) = p { Some(x) } else { None }) * self.effects().fold(1.0, |m, e| if let Effect::Hardware(x) = e { m * x } else { m });
        // The curve is counted in lots: one lot is LOT_FRACTION of the network
        // times your size in this era, or a single machine if that is bigger.
        let lot_scale = (lot_hs / (others * LOT_FRACTION)).max(player_scale(self.s.era));
        let price = base * (PRICE_STEEP * mine / history / lot_scale).min(30.0).exp() * 0.8f64.powi(age) * discount;
        (price * 1e8).round().clamp(1.0, 1e17) as u64
    }
    pub fn buy_hw(&mut self, i: usize, now: i64) -> bool {
        if !self.hw_on_sale(i) {
            return false;
        }
        let price = self.hw_price(i);
        if self.s.wallet < price {
            return false;
        }
        // Older machines never stand in the way: the site would switch
        // them off to feed these. Only its own capacity can say no.
        if !self.lot_fits(i) {
            self.toast(self.t("Tu instalación no puede alimentar más máquinas de estas: amplíala.", "Your site cannot feed more of these machines: upgrade it."), now, 2);
            return false;
        }
        self.s.wallet -= price;
        let units = self.lot_units(i);
        self.s.hw[i] += units;
        if let Some(sp) = self.s.hw_spent.get_mut(i) {
            *sp += price;
        }
        self.apply_params();
        self.check_achievements(now);
        true
    }
    /// Buy lots of one type until the wallet or the power limit says stop.
    pub fn buy_hw_max(&mut self, i: usize, now: i64) -> u32 {
        let mut n = 0;
        while n < 200 && self.hw_on_sale(i) && self.s.wallet >= self.hw_price(i) {
            if !self.lot_fits(i) {
                break;
            }
            if !self.buy_hw(i, now) {
                break;
            }
            n += 1;
        }
        n
    }
    /// Average simulated seconds between blocks right now.
    pub fn block_interval(&mut self) -> f64 {
        let avg = self.core.get(11);
        if avg > 0.0 {
            avg
        } else if self.kind() == Kind::Main {
            MAIN_TARGET_S
        } else {
            LAB_TARGET_S
        }
    }
    /// Expected satoshis earned per real second at the current share and clock.
    pub fn income_per_second(&mut self) -> f64 {
        if self.kind() != Kind::Main {
            return 0.0;
        }
        let h = self.core.height() + 1;
        let extra = if self.autodump() {
            let reward = self.core.subsidy_sat(h) as f64 + self.fee_btc_now() * 1e8;
            let keep = self.pool().map(|p| 1.0 - self.pool_fee(p)).unwrap_or(1.0);
            self.my_rate() / (self.core.difficulty() * sim::TWO_32) * reward * self.merged_bonus() * keep
        } else { 0.0 };
        let per_block = match self.pool() {
            Some(p) => self.pool_per_block(p),
            None => {
                let reward = self.core.subsidy_sat(h) as f64 + self.fee_btc_now() * 1e8 * self.fee_mult();
                self.share() * (1.0 - self.stale_p()) * reward
            }
        };
        (per_block / self.block_interval() + extra) * f64::from(self.speed())
    }
    /// Real seconds until `price` is affordable (None if it already is or never).
    pub fn eta_afford(&mut self, price: u64) -> Option<f64> {
        if self.s.wallet >= price {
            return None;
        }
        let inc = self.income_per_second();
        if inc <= 0.0 {
            return None;
        }
        Some(price.saturating_sub(self.s.wallet + self.immature_total()) as f64 / inc)
    }
    /// Rough real-time estimate for goals that are a matter of waiting.
    /// Why the current way of mining can never complete a goal, if so.
    pub fn goal_blocked(&self, goal: Goal) -> Option<String> {
        match goal {
            Goal::Fees(_) if self.pool().is_some_and(|p| p.scheme == Scheme::Pps) => Some(self.t("Tu pool PPS se queda las comisiones: cambia de pool o mina en solitario.", "Your PPS pool keeps the fees: change pool or mine solo.")),
            _ => None,
        }
    }
    pub fn goal_eta(&mut self, goal: Goal) -> Option<f64> {
        let (v, n) = self.goal_progress(goal);
        if v >= n {
            return None;
        }
        let per_block = self.block_interval() / f64::from(self.speed());
        let share = (self.share() * (1.0 - self.stale_p())).max(1e-9);
        match goal {
            Goal::Height(_) | Goal::Overtake => Some((n - v) * per_block),
            Goal::OwnBlocks(_) if self.kind() == Kind::Main => Some((n - v) / share * per_block),
            Goal::Halving => {
                let h = self.core.height();
                let next = (h / 210_000 + 1) * 210_000;
                Some((next - h) as f64 * per_block)
            }
            Goal::Fees(_) => {
                // A pay-per-share pool keeps the fees: waiting there never
                // completes this goal (see `goal_blocked`).
                if self.goal_blocked(goal).is_some() {
                    return None;
                }
                let fee = self.fee_btc_now() * self.fee_mult();
                if fee <= 0.0 { None } else { Some((n - v) / (fee * share) * per_block) }
            }
            Goal::Mail { bits, .. } => {
                let rate = self.lab_rate();
                if rate <= 0.0 { None } else { Some((n - v) * f64::from(1u32 << bits) / rate) }
            }
            Goal::Retargets(_) if self.kind() != Kind::Mail => {
                let window = if self.kind() == Kind::Main { MAIN_WINDOW } else { LAB_WINDOW };
                let h = self.core.height() as f64;
                let to_next = window - (h % window);
                Some((to_next + (n - v - 1.0).max(0.0) * window) * per_block)
            }
            _ => None,
        }
    }
    /// Developer tools. Returns true if the command did something.
    pub fn dev(&mut self, cmd: &str, now: i64) -> bool {
        if !self.p.dev {
            return false;
        }
        self.s.dev_used = true;
        match cmd {
            "h1" | "h24" => {
                let secs = if cmd == "h1" { 3600.0 } else { 86_400.0 };
                self.settle_away(secs, now);
            }
            "btc" => {
                let add = (self.price_index().max(10.0) * 10.0 * 1e8) as u64;
                self.s.wallet += add;
            }
            "x1000" => {
                if self.kind() != Kind::Main {
                    return false;
                }
                self.s.speed = if self.s.speed == DEV_SPEED { self.s.speeds.iter().copied().max().unwrap_or(1) } else { DEV_SPEED };
                self.apply_params();
            }
            "speeds" => {
                self.s.speeds = SPEEDS.iter().map(|s| s.x).collect();
            }
            "era" => {
                if self.s.era + 1 >= ERAS.len() {
                    return false;
                }
                let next = self.s.era + 1;
                self.enter_era(next, now);
                self.page = Page::Mine;
            }
            "goal" => {
                // Jump the chain to the era's target height, or fill counters.
                let Some(i) = self.current_goal() else { return false };
                match self.era().goals[i].goal {
                    Goal::Research(id) => {
                        if !self.has(id) {
                            self.s.research.push(id.to_string());
                            if id == "retarget" {
                                self.s.lab_retarget = true;
                            }
                        }
                    }
                    Goal::Mail { n, bits } => {
                        if bits >= MAIL_HARD_BITS { self.s.mail_hard = n } else { self.s.mail_easy = n }
                        self.s.emails_total += n;
                    }
                    Goal::Replay => self.s.replay_done = true,
                    Goal::Tamper => self.s.tamper_done = true,
                    Goal::Exploit => self.s.exploit_done = true,
                    Goal::Overtake => {
                        self.s.race_started = true;
                        self.s.race_won_told = true;
                    }
                    Goal::LabFast(n) => self.s.lab_fast = n,
                    Goal::RushRate(_) => {
                        for id in ["cpu2", "cores", "tuned", "pushed"] {
                            if !self.has(id) {
                                self.s.research.push(id.to_string());
                            }
                        }
                    }
                    Goal::RushForks(n) => {
                        self.s.rush_forks = n;
                        self.s.rush_blocks = self.s.rush_blocks.max(n * 2);
                    }
                    Goal::TempoTried(_) => self.s.tempo_tried = (0..TEMPO_INTERVALS.len() as u8).collect(),
                    Goal::SoloBlocks(n) => self.s.era_solo = n,
                    Goal::NodeRestart => self.s.era_node_ups = 1,
                    Goal::PoolJoin => self.s.era_pool_joined = true,
                    Goal::Popular(_) => {
                        for id in ["announce", "sendhal", "forum"] {
                            if !self.has(id) {
                                self.s.research.push(id.to_string());
                            }
                        }
                    }
                    Goal::PoolBlocks(n) => self.s.era_pool_blocks = n,
                    Goal::Speed(x) => {
                        if !self.s.speeds.contains(&x) {
                            self.s.speeds.push(x);
                            self.s.speeds.sort_unstable();
                        }
                    }
                    _ => return false,
                }
                self.apply_params();
            }
            "faultnode" => self.force_fault("node", now),
            "faultnet" => self.force_fault("net", now),
            "outage" => self.force_fault("power", now),
            "faultdev" => self.force_fault("miner", now),
            "ms" => {
                let Some(m) = MILESTONES.iter().find(|m| !self.s.ms_done.iter().any(|x| x == m.id) && !self.s.ms_queue.iter().any(|x| x == m.id)) else { return false };
                self.s.ms_queue.push(m.id.to_string());
                self.ms_phase = 0;
                self.ms_at = now;
                self.page = Page::Mine;
                self.era_card_seen = true;
            }
            _ => return false,
        }
        self.check_achievements(now);
        self.save(now);
        true
    }
    /// Luck this era: accepted blocks ÷ expected blocks (None until meaningful).
    pub fn luck(&self) -> Option<f64> {
        if self.s.era_expected >= 3.0 {
            Some(self.s.era_own as f64 / self.s.era_expected)
        } else {
            None
        }
    }
    /// Ways of spreading the word completed.
    pub fn popular(&self) -> u32 {
        self.effects().filter(|e| matches!(e, Effect::Popular(_))).count() as u32
    }
    /// How many times more miners there are thanks to that.
    pub fn popular_mult(&self) -> f64 {
        self.effects().fold(1.0, |m, e| if let Effect::Popular(x) = e { m * x } else { m })
    }
    /// Key under which the `n`-th question of an era is recorded.
    pub fn quiz_key(era: usize, n: usize) -> String {
        let id = ERAS.get(era).map(|e| e.id).unwrap_or("");
        if n == 0 { id.to_string() } else { format!("{id}#{n}") }
    }
    pub fn quiz_done_n(&self, era: usize, n: usize) -> bool {
        let key = Self::quiz_key(era, n);
        self.s.quiz.iter().any(|q| *q == key)
    }
    /// Answer the `n`-th checkpoint question of the current era.
    pub fn answer_quiz_n(&mut self, n: usize, choice: u8, now: i64) -> bool {
        let era = self.s.era;
        let Some(q) = quizzes_for(era).get(n).copied() else { return false };
        if self.quiz_done_n(era, n) {
            return false;
        }
        if choice == q.answer {
            self.s.quiz.push(Self::quiz_key(era, n));
            self.quiz_note = None;
            self.toast(self.t("¡Correcto!", "Correct!"), now, 1);
            self.check_achievements(now);
            true
        } else {
            self.quiz_note = Some((era * 16 + n, choice));
            false
        }
    }
    pub fn quiz_done(&self, era: usize) -> bool {
        ERAS.get(era).is_some_and(|e| self.s.quiz.iter().any(|q| q == e.id))
    }
    pub fn answer_quiz(&mut self, choice: u8, now: i64) -> bool {
        self.answer_quiz_n(0, choice, now)
    }
    /// Retire a hardware generation for good. It cannot be bought again:
    /// what it cost is gone either way.
    pub fn retire_hw(&mut self, i: usize) -> bool {
        if !self.can_retire(i) {
            return false;
        }
        self.s.retired.push(HARDWARE[i].id.to_string());
        self.s.retired_units.push(self.s.hw[i]);
        self.s.hw[i] = 0;
        self.retire_ask = None;
        self.apply_params();
        self.rescue_stranded(self.last_real);
        true
    }
    pub fn power_on(&self) -> bool {
        self.kind() == Kind::Main && self.s.era >= POWER_ERA
    }
    pub fn power_cap(&self) -> f64 {
        POWER[self.s.power.min(POWER.len() - 1)].watts * self.perk_mult(|p| if let crate::perks::Perk::Power(x) = p { Some(x) } else { None })
    }
    pub fn power_price(&mut self) -> Option<u64> {
        let next = POWER.get(self.s.power + 1)?;
        // A bigger site only exists once its time has come.
        if next.era > self.s.era {
            return None;
        }
        Some((next.cost * self.price_index() * 1e8).round() as u64)
    }
    pub fn buy_power(&mut self, now: i64) -> bool {
        let Some(price) = self.power_price() else { return false };
        if !self.power_on() || self.s.wallet < price {
            return false;
        }
        self.s.wallet -= price;
        self.s.power += 1;
        self.apply_params();
        self.check_achievements(now);
        self.toast(format!("{} ✓", POWER[self.s.power].name.get(self.en())), now, 1);
        true
    }
    /// Perks from the achievements unlocked so far.
    pub fn perks(&self) -> impl Iterator<Item = crate::perks::Perk> + '_ {
        crate::perks::PERKS.iter().filter(|p| self.s.achievements.iter().any(|a| a == p.ach)).map(|p| p.perk)
    }
    /// Product of all perk multipliers picked out by `f`.
    pub fn perk_mult(&self, f: impl Fn(crate::perks::Perk) -> Option<f64>) -> f64 {
        self.perks().filter_map(f).product()
    }
    pub fn offline_cap(&self) -> f64 {
        OFFLINE_CAP_S + 3600.0 * self.perks().filter_map(|p| if let crate::perks::Perk::Away(h) = p { Some(h) } else { None }).sum::<f64>()
    }
    pub fn watt_mult(&self) -> f64 {
        self.effects().fold(1.0, |m, e| if let Effect::Watts(x) = e { m * x } else { m }) * self.perk_mult(|p| if let crate::perks::Perk::Watts(x) = p { Some(x) } else { None })
    }
    pub fn reset_luck_streaks(&mut self) {
        self.s.solo_miss_streak = 0;
        self.s.solo_miss_expected = 0.0;
        self.s.pool_miss_streak = 0;
        self.s.pool_miss_expected = 0.0;
        self.s.active_block_wait = 0.0;
    }
    pub fn luck_bonus_total(&self) -> f64 {
        LUCK_QUIZ.iter().filter(|q| self.s.luck_bonus.iter().any(|x| x == q.id)).count() as f64 * LUCK_QUIZ_BONUS
    }
    pub fn pools_memory_bonus(&self) -> f64 {
        self.luck_bonus_total()
    }
    pub fn hash_mult(&self) -> f64 {
        let research = self.effects().fold(1.0, |m, e| if let Effect::HashMult(x) = e { m * x } else { m });
        let perks: f64 = self.perks().filter_map(|p| if let crate::perks::Perk::Hash(x) = p { Some(x) } else { None }).sum();
        research * (1.0 + self.ms_bonus_total() + self.luck_bonus_total() + perks)
    }
    pub fn hw_watts(&self, i: usize) -> f64 {
        HARDWARE[i].watts * self.watt_mult()
    }
    pub fn watts_used(&self) -> f64 {
        (0..HARDWARE.len()).map(|i| self.hw_watts(i) * self.s.hw[i] as f64).sum()
    }
    /// Hash rate of the player's hardware before the overclock (H/s).
    pub fn rig_rate(&self) -> f64 {
        match self.kind() {
            Kind::Mail | Kind::Chain | Kind::Lab => self.lab_rate(),
            Kind::Rush => self.rush_rate(),
            Kind::Tempo => 0.0,
            Kind::Main => {
                if self.mining_blocked() {
                    0.0
                } else {
                    self.gear_rate()
                }
            }
        }
    }
    /// Everything you own, within the power limit, as if nothing were down.
    pub fn installed_rate(&self) -> f64 {
        if self.kind() != Kind::Main {
            return 0.0;
        }
        let on = self.powered();
        let raw: f64 = (0..HARDWARE.len()).map(|i| HARDWARE[i].hs * self.s.hw[i] as f64 * on[i]).sum();
        raw * self.hash_mult()
    }
    /// The part of each kind of machine that has power. A site cannot feed
    /// more than its capacity, and it feeds the most efficient machines
    /// first: the oldest ones are the ones left switched off.
    pub fn powered(&self) -> Vec<f64> {
        let mut on = vec![1.0; HARDWARE.len()];
        if !self.power_on() {
            return on;
        }
        let mut left = self.power_cap();
        let mut order: Vec<usize> = (0..HARDWARE.len()).collect();
        order.sort_by(|&a, &b| (HARDWARE[b].hs / HARDWARE[b].watts).partial_cmp(&(HARDWARE[a].hs / HARDWARE[a].watts)).unwrap());
        for i in order {
            let need = self.hw_watts(i) * self.s.hw[i] as f64;
            if need <= 0.0 {
                continue;
            }
            on[i] = (left / need).clamp(0.0, 1.0);
            left -= need * on[i];
        }
        on
    }
    /// Whether one more lot of kind `i` would get power: only machines at
    /// least as efficient as it are ahead of it in the queue.
    pub fn lot_fits(&mut self, i: usize) -> bool {
        if !self.power_on() {
            return true;
        }
        let eff = |k: usize| HARDWARE[k].hs / HARDWARE[k].watts;
        let ahead: f64 = (0..HARDWARE.len()).filter(|&k| eff(k) >= eff(i)).map(|k| self.hw_watts(k) * self.s.hw[k] as f64).sum();
        ahead + self.hw_watts(i) * self.lot_units(i) as f64 <= self.power_cap() + 1e-6
    }
    /// What the machines that are up produce, whether or not they have work.
    pub fn gear_rate(&self) -> f64 {
        if self.power_out() || self.net_out() {
            return 0.0;
        }
        let on = self.powered();
        let up: f64 = (0..HARDWARE.len()).filter(|&i| !self.dev_down(i)).map(|i| HARDWARE[i].hs * self.s.hw[i] as f64 * on[i]).sum();
        // Machines sent to attack another chain are not mining this one.
        up * self.hash_mult() * (1.0 - self.attack_away())
    }
    /// Part of the farm pointed at Bitcoin Cash while an attack is on.
    pub fn attack_away(&self) -> f64 {
        if self.attack.phase == crate::attack::Phase::Running { self.attack.f.clamp(0.0, 1.0) } else { 0.0 }
    }
    /// Hardware hash rate with research bonuses, ignoring the power limit.
    pub fn raw_rate(&self) -> f64 {
        let raw: f64 = (0..HARDWARE.len()).map(|i| HARDWARE[i].hs * self.s.hw[i] as f64).sum();
        raw * self.hash_mult()
    }
    /// Milestones whose block the chain has reached during this era.
    pub fn check_milestones(&mut self, now: i64) {
        if self.kind() != Kind::Main {
            return;
        }
        let e = self.era();
        let h = self.core.height();
        // The story skips years between chapters. What happened in a gap
        // is told at the start of the next chapter, with its real date.
        let prev_end = if self.s.era > first_mainnet_era() { era_end_height(&ERAS[self.s.era - 1]).unwrap_or(u64::MAX) } else { u64::MAX };
        for m in MILESTONES {
            if (m.height >= e.height || m.height > prev_end) && h >= m.height && !self.s.ms_done.iter().any(|x| x == m.id) && !self.s.ms_queue.iter().any(|x| x == m.id) {
                self.s.ms_queue.push(m.id.to_string());
                if self.s.ms_queue.len() == 1 {
                    self.ms_phase = 0;
                    self.ms_choice = None;
                    self.ms_at = now;
                }
                self.feed_push(format!("#{} · {}", m.height, m.title.get(self.en())), now, 3);
                if m.id == "gox" && self.has("exchange") && !self.effects().any(|e| *e == Effect::Custody) {
                    // What was left on the exchange is gone with it.
                    let lost = self.s.wallet / 10;
                    self.s.wallet -= lost;
                    self.s.gox_lost = lost;
                    let msg = if self.en() { format!("Mt. Gox halts withdrawals: the {} you kept there are gone", fmt_btc(lost, true)) } else { format!("Mt. Gox detiene las retiradas: los {} que tenías allí se han perdido", fmt_btc(lost, false)) };
                    self.feed_push(msg.clone(), now, 2);
                    self.toast(msg, now, 2);
                }
            }
        }
    }
    /// Permanent bonus earned from milestone and curiosity questions.
    pub fn ms_bonus_total(&self) -> f64 {
        MILESTONES.iter().filter(|m| self.s.ms_bonus.iter().any(|x| x == m.id)).map(|m| m.bonus()).sum()
    }
    /// The milestone card to show: (index, is a re-read).
    pub fn ms_current(&self) -> Option<(usize, bool)> {
        if let Some(i) = self.ms_review {
            return Some((i, true));
        }
        let id = self.s.ms_queue.first()?;
        MILESTONES.iter().position(|m| m.id == id).map(|i| (i, false))
    }
    pub fn ms_answer(&mut self, choice: u8, now: i64) -> bool {
        let Some((i, review)) = self.ms_current() else { return false };
        if self.ms_phase != 1 {
            return false;
        }
        let m = &MILESTONES[i];
        let right = choice == m.answer;
        self.ms_choice = Some(choice);
        self.ms_phase = 2;
        self.ms_at = now;
        // One try only: a milestone already on record gives nothing more.
        if !review && !self.s.ms_done.iter().any(|x| x == m.id) {
            self.s.ms_done.push(m.id.to_string());
            if right {
                self.s.ms_bonus.push(m.id.to_string());
                self.apply_params();
            }
            self.check_achievements(now);
            // On disk at once: closing the game here must not give a second try.
            self.save(now);
        }
        right
    }
    pub fn ms_close(&mut self, now: i64) {
        if self.ms_review.take().is_none() {
            if let Some(id) = self.s.ms_queue.first().cloned() {
                // Closing without answering still counts as seen (no bonus).
                if !self.s.ms_done.contains(&id) {
                    self.s.ms_done.push(id);
                }
                self.s.ms_queue.remove(0);
            }
        }
        self.ms_phase = 0;
        self.ms_choice = None;
        self.ms_at = now;
        self.check_achievements(now);
    }
    /// Unlucky-streak randomness card currently open: (index, is a re-read).
    pub fn luck_current(&self) -> Option<(usize, bool)> {
        if let Some(i) = self.luck_review {
            return Some((i, true));
        }
        let id = self.s.luck_queue.first()?;
        LUCK_QUIZ.iter().position(|q| q.id == id).map(|i| (i, false))
    }
    pub fn luck_answer(&mut self, choice: u8, now: i64) -> bool {
        let Some((i, review)) = self.luck_current() else { return false };
        if self.luck_phase != 0 {
            return false;
        }
        let q = &LUCK_QUIZ[i];
        let right = choice == q.answer;
        self.luck_choice = Some(choice);
        self.luck_phase = 1;
        self.luck_at = now;
        if !review && !self.s.luck_done.iter().any(|x| x == q.id) {
            self.s.luck_done.push(q.id.to_string());
            if right {
                self.s.luck_bonus.push(q.id.to_string());
                self.apply_params();
            }
            self.check_achievements(now);
            self.save(now);
        }
        right
    }
    pub fn luck_close(&mut self, now: i64) {
        if self.luck_review.take().is_none() {
            if let Some(id) = self.s.luck_queue.first().cloned() {
                if !self.s.luck_done.contains(&id) {
                    self.s.luck_done.push(id);
                }
                self.s.luck_queue.remove(0);
            }
        }
        self.luck_phase = 0;
        self.luck_choice = None;
        self.luck_at = now;
        self.reset_luck_streaks();
    }
    pub fn can_trigger_luck_quiz(&self, quiet: bool) -> bool {
        if quiet || self.kind() != Kind::Main || !self.s.luck_queue.is_empty() || self.luck_review.is_some() {
            return false;
        }
        let pools_era = era_index("pools").unwrap_or(9);
        self.s.era >= pools_era && LUCK_QUIZ.iter().any(|q| !self.s.luck_done.iter().any(|x| x == q.id))
    }
    pub fn trigger_luck_quiz(&mut self, prefer_id: &str, reason: String, now: i64) -> bool {
        if !self.can_trigger_luck_quiz(false) {
            return false;
        }
        let pick = LUCK_QUIZ
            .iter()
            .find(|q| q.id == prefer_id && !self.s.luck_done.iter().any(|x| x == q.id))
            .or_else(|| LUCK_QUIZ.iter().find(|q| !self.s.luck_done.iter().any(|x| x == q.id)));
        let Some(q) = pick else { return false };
        self.s.luck_queue.push(q.id.to_string());
        self.s.luck_reason = reason.clone();
        self.luck_phase = 0;
        self.luck_choice = None;
        self.luck_at = now;
        self.reset_luck_streaks();
        self.feed_push(reason, now, 3);
        true
    }
    pub fn lab_rate(&self) -> f64 {
        let mut add = 0.0;
        let mut mult = 1.0;
        for e in self.effects() {
            match e {
                Effect::LabRate(x) => add += x,
                Effect::LabMult(x) => mult *= x,
                _ => {}
            }
        }
        let rate = add * mult * self.perk_mult(|p| if let crate::perks::Perk::Lab(x) = p { Some(x) } else { None });
        // The 2008 workshop and lab have their own miner, whatever was
        // researched in the mailroom; research still multiplies it.
        if matches!(self.kind(), Kind::Chain | Kind::Lab) {
            let nonce_mult = if self.has("nonces") { 2.0 } else { 1.0 };
            let lab = self.perk_mult(|p| if let crate::perks::Perk::Lab(x) = p { Some(x) } else { None });
            rate.max(WORKSHOP_MIN_RATE * nonce_mult * lab)
        } else {
            rate
        }
    }
    /// Hashes per second of the workshop computer once it starts being upgraded.
    pub fn rush_rate(&self) -> f64 {
        let lab = self.perk_mult(|p| if let crate::perks::Perk::Lab(x) = p { Some(x) } else { None });
        // The same starting machine for everyone, whatever was researched
        // before: four doublings take it just past three blocks a second.
        let base = 50.0 * lab;
        base * self.effects().fold(1.0, |m, e| if let Effect::RushMult(x) = e { m * x } else { m })
    }
    /// Blocks per second that rate produces at the workshop's fixed difficulty.
    pub fn rush_bps(&self) -> f64 {
        self.rush_rate() / f64::from(1u32 << CHAIN_BITS)
    }
    /// Let the three workshop computers run for `dt` seconds. They are a real
    /// little network (see `forknet`): what is counted here is what happened
    /// in it, not a dice roll.
    fn rush_run(&mut self, dt: f64, now: i64, quiet: bool) -> u64 {
        let bps = self.rush_bps();
        self.net.set_rate(bps);
        // Long absences are played for a minute and the rest follows the
        // proportions that minute showed.
        let live = dt.min(60.0);
        let tick = self.net.advance(live);
        let mut found = u64::from(tick.found);
        let mut stale = u64::from(tick.stale);
        if dt > live {
            let extra = (bps * (dt - live)).floor();
            found += extra as u64;
            stale += (extra * self.net.stale_ratio()).floor() as u64;
        }
        self.s.rush_blocks += found;
        self.s.rush_forks += stale;
        for (_, was_stale) in &tick.decided {
            self.stream.push_back(*was_stale);
        }
        while self.stream.len() > 24 {
            self.stream.pop_front();
        }
        if !quiet && tick.stale > 0 {
            self.fx.push(Fx::new(FxKind::Collide, now, 400));
        }
        found
    }
    /// A block found by hand: it is your computer, node 1, that found it.
    fn rush_block(&mut self, now: i64, manual: bool, quiet: bool) {
        self.net.mine(0);
        self.s.rush_blocks += 1;
        if !quiet && manual {
            self.fx.push(Fx::new(FxKind::ChainLink { index: 0, manual }, now, 900));
        }
    }
    pub fn tempo_interval(&self) -> f64 {
        TEMPO_INTERVALS[(self.s.tempo_pick as usize).min(TEMPO_INTERVALS.len() - 1)]
    }
    pub fn tempo_set(&mut self, i: u8) -> bool {
        if self.kind() != Kind::Tempo || i as usize >= TEMPO_INTERVALS.len() {
            return false;
        }
        self.s.tempo_pick = i;
        self.stream.clear();
        self.s.tempo_seen = 0;
        self.s.tempo_lost = 0;
        // A fresh network for each interval, so the figures are its own.
        self.net = self.tempo_net(self.last_real);
        if !self.s.tempo_tried.contains(&i) {
            self.s.tempo_tried.push(i);
        }
        true
    }
    /// The pace experiment runs the same little network as the fast-machine
    /// chapter: three nodes, twelve seconds for a block to cross the world,
    /// and the interval the player picked. Time is sped up so that about one
    /// block a second goes by whatever the interval; what is lost is counted,
    /// not computed.
    fn tempo_run(&mut self, dt: f64, now: i64, quiet: bool) {
        let interval = self.tempo_interval();
        self.net.set_rate(1.0 / interval);
        let live = dt.min(60.0);
        let tick = self.net.advance(live * 1.2 * interval);
        let mut found = u64::from(tick.found);
        let mut stale = u64::from(tick.stale);
        if dt > live {
            let extra = ((dt - live) * 1.2).floor();
            found += extra as u64;
            stale += (extra * self.net.stale_ratio()).floor() as u64;
        }
        self.s.tempo_seen += found;
        self.s.tempo_lost += stale;
        for (_, was_stale) in &tick.decided {
            self.stream.push_back(*was_stale);
        }
        while self.stream.len() > 24 {
            self.stream.pop_front();
        }
        if !quiet && tick.stale > 0 {
            self.fx.push(Fx::new(FxKind::Collide, now, 400));
        }
    }
    /// A block found by hand in the pace experiment: node 1 found it.
    fn tempo_block(&mut self, _now: i64, _quiet: bool) {
        self.net.mine(0);
        self.s.tempo_seen += 1;
    }
    fn tempo_net(&self, now: i64) -> crate::forknet::Net {
        crate::forknet::Net::new(RUSH_NODES, TEMPO_DELAY_S, now as u64 ^ (0x7E3A << self.s.tempo_pick))
    }
    pub fn overclock_cap(&self) -> f64 {
        self.effects().fold(0.10, |m, e| if let Effect::Overclock(x) = e { m.max(*x) } else { m })
    }
    pub fn stale_p(&self) -> f64 {
        if self.unpatched() {
            return 1.0;
        }
        self.effects().fold(self.era().stale, |m, e| if let Effect::Stale(x) = e { m * x } else { m }) * self.perk_mult(|p| if let crate::perks::Perk::Stale(x) = p { Some(x) } else { None })
    }
    /// The two-chain chapter being played, if this is one.
    pub fn split(&self) -> Option<&'static Split> {
        SPLITS.iter().find(|s| s.era == self.era().id)
    }
    /// The two chains are on screen: always in 2013, and in 2010 once the
    /// player's own attack has been sent.
    pub fn split_live(&self) -> bool {
        match self.split() {
            // (Whoever installs the patch before trying the attack skips it.)
            Some(s) if s.era == "overflow" => self.s.exploit_done || self.has(s.fix),
            Some(_) => true,
            None => false,
        }
    }
    /// The overflow chapter opens with the player's own attack: until it is
    /// carried out the chain waits at block 74,638.
    pub fn exploit_pending(&self) -> bool {
        self.era().id == "overflow" && !self.s.exploit_done && !self.has("patch")
    }
    /// The attack is in the chain and nobody has answered it yet: until
    /// the patch is installed there is no corrected chain to mine on.
    pub fn attack_unanswered(&self) -> bool {
        self.era().id == "overflow" && self.s.exploit_done && !self.has("patch")
    }
    /// Share of the other miners still mining on the chain to beat.
    pub fn race_unaware(&self) -> f64 {
        let Some(sp) = self.split() else { return 0.0 };
        if !self.split_live() || self.s.race_won_told {
            // (Once the right chain is the longest, nobody is left behind.)
            0.0
        } else if !self.s.race_started {
            1.0
        } else {
            let now_s = self.s.race_sim_s;
            sp.miners.iter().zip(&self.s.race_switch).filter(|(_, at)| **at > now_s).map(|(m, _)| m.1).sum()
        }
    }
    /// Miners still on the chain to beat.
    pub fn race_unaware_count(&self) -> usize {
        let Some(sp) = self.split() else { return 0 };
        if !self.split_live() || self.s.race_won_told {
            0
        } else if !self.s.race_started {
            sp.miners.len()
        } else {
            self.s.race_switch.iter().filter(|at| **at > self.s.race_sim_s).count()
        }
    }
    /// The player's own machines are still feeding the chain to beat: in
    /// 2013, until the node goes back to 0.7. (In 2010 the world waits.)
    pub fn feeding_wrong_chain(&self) -> bool {
        self.split().is_some_and(|sp| sp.era != "overflow" && self.s.race_started && !self.s.race_won_told && !self.has(sp.fix))
    }
    /// Hash rate on each side of the race: (chain to beat, chain to save).
    pub fn race_rates(&mut self) -> (f64, f64) {
        let f = self.race_unaware();
        if !self.s.race_started {
            return (self.core.network_rate() * f, 0.0);
        }
        let all = if self.s.race_all_hs > 0.0 { self.s.race_all_hs } else { self.core.network_rate() };
        let me = self.my_rate();
        if self.feeding_wrong_chain() { (all * f + me, all * (1.0 - f)) } else { (all * f, all * (1.0 - f) + me) }
    }
    /// The patch is out: note how much hash rate the others have and decide,
    /// with the chapter's own dice, when each of them will install it.
    fn race_begin(&mut self) {
        self.s.race_started = true;
        self.s.bad_pre = self.s.bad_pre.max(1);
        self.s.race_sim_s = 0.0;
        self.s.race_all_hs = self.core.network_rate();
        let Some(sp) = self.split() else { return };
        self.s.race_switch = sp
            .miners
            .iter()
            .map(|m| {
                if m.2 >= 0.0 {
                    // Known: when this one really moved.
                    return m.2;
                }
                self.s.race_seed = self.s.race_seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let u = ((self.s.race_seed >> 11) as f64 + 1.0) / (1u64 << 53) as f64;
                (sp.switch_min_s - u.ln() * sp.switch_mean_s).min(sp.switch_max_s)
            })
            .collect();
        self.apply_params();
    }
    /// The corrupt chain during `sim_dt` simulated seconds: the miners who
    /// have not installed the patch find blocks at random, at the pace
    /// their hash rate allows. Nothing is scripted: how long their chain
    /// gets depends on when each of them moves over, and on luck.
    fn race_step(&mut self, sim_dt: f64, now: i64) {
        let Some(sp) = self.split() else { return };
        if !self.s.race_started || sim_dt <= 0.0 {
            return;
        }
        let (t0, t1) = (self.s.race_sim_s, self.s.race_sim_s + sim_dt);
        // Until the player's node is on the right rules, its machines add
        // their work to the chain to beat.
        let me_wrong = if self.feeding_wrong_chain() { self.my_rate() } else { 0.0 };
        let all = if self.s.race_all_hs > 0.0 { self.s.race_all_hs } else { self.core.network_rate() };
        let per_hash = 1.0 / (self.core.difficulty() * sim::TWO_32);
        // Their hash rate only changes when one of them moves over: add up
        // the work of each stretch in between.
        let mut cuts: Vec<f64> = self.s.race_switch.iter().copied().filter(|at| *at > t0 && *at <= t1).collect();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap());
        cuts.push(t1);
        let mut work = 0.0;
        let mut t = t0;
        for cut in cuts {
            self.s.race_sim_s = t;
            work += (all * self.race_unaware() + me_wrong) * (cut - t) * per_hash;
            t = cut;
        }
        self.s.race_sim_s = t1;
        while work > 0.0 {
            if self.s.bad_need <= 0.0 {
                // How much of an average block's work the next one takes.
                self.s.race_seed = self.s.race_seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let u = ((self.s.race_seed >> 11) as f64 + 1.0) / (1u64 << 53) as f64;
                self.s.bad_need = -u.ln();
            }
            if work < self.s.bad_need {
                self.s.bad_need -= work;
                break;
            }
            work -= self.s.bad_need;
            self.s.bad_need = 0.0;
            self.s.bad_post += 1;
        }
        // Whoever moved over now mines on the right chain.
        for (m, at) in sp.miners.iter().zip(self.s.race_switch.clone()) {
            if at > t0 && at <= t1 && !self.s.race_won_told {
                let pct = (m.1 * 100.0).round() as u32;
                let left = self.race_unaware_count();
                let en = self.en();
                let who = if m.0.is_empty() { if en { format!("A miner with {pct} % of the hash rate") } else { format!("Un minero con el {pct} % del hash") } } else { format!("{} ({pct} %)", m.0) };
                let msg = if sp.era == "overflow" {
                    if en { format!("{who} installs the patch · {left} left") } else { format!("{who} instala el parche · quedan {left}") }
                } else if en {
                    format!("{who} moves to the 0.7 chain · {left} left on 0.8")
                } else {
                    format!("{who} se pasa a la cadena de la 0.7 · quedan {left} en la 0.8")
                };
                self.feed_push(msg.clone(), now, 1);
                self.toast(msg, now, 0);
            }
        }
        if (self.race_unaware() - self.race_f_applied).abs() > 1e-9 {
            self.apply_params();
        }
        if !self.s.race_won_told {
            if let Some((good, bad, _)) = self.chain_race() {
                if good > bad {
                    self.s.race_won_told = true;
                    self.apply_params();
                    if sp.era == "overflow" {
                        self.feed_push(self.t("La cadena corregida ya es la más larga", "The corrected chain is now the longest"), now, 1);
                        let msg = self.t("La cadena corregida ya es la más larga: todos los nodos la siguen y la corrupta queda atrás. Ha sido fácil: el atacante ni siquiera minó, porque sus monedas no iban a valer nada. Contra alguien que sí ponga hash rate detrás de su cadena será otra historia.", "The corrected chain is now the longest: every node follows it and the attack's chain is left behind. It was easy: the attacker did not even mine, because his coins were going to be worthless. Against someone who does put hash rate behind his chain it will be another story.");
                        self.toast(msg, now, 0);
                    } else {
                        self.feed_push(self.t("La cadena de la 0.7 ya es la más larga", "The 0.7 chain is now the longest"), now, 1);
                        let msg = self.t("La cadena de la 0.7 ya es la más larga. Los nodos de la 0.8 también la entienden, así que se pasan a ella y la otra queda abandonada.", "The 0.7 chain is now the longest. The 0.8 nodes understand it too, so they move to it and the other one is abandoned.");
                        self.toast(msg, now, 0);
                    }
                }
            }
        }
    }
    /// Raise or lower the two outputs of the attack transaction. Returns
    /// the sound to play: what the node thinks of the new amounts.
    pub fn exploit_step(&mut self, up: bool) -> &'static str {
        use crate::ui_exploit::{is_attack, passes_2010, LEVELS};
        let lv = self.exploit.level;
        let next = if up { (lv + 1).min(LEVELS.len() - 1) } else { lv.saturating_sub(1) };
        if next == lv {
            return "deny";
        }
        self.exploit.level = next;
        if is_attack(next) { "buy" } else if passes_2010(next) { "click" } else { "deny" }
    }
    /// Send the transaction: only the one that really creates coins goes out.
    pub fn exploit_send(&mut self, now: i64) -> bool {
        if !self.exploit_pending() || self.exploit.phase != 0 || !crate::ui_exploit::is_attack(self.exploit.level) {
            return false;
        }
        self.exploit.phase = 1;
        self.exploit.at = now;
        self.fx.push(Fx::new(FxKind::Shake, now + 4400, 500));
        true
    }
    /// The attack is over: the chapter goes on from the other chair.
    pub fn exploit_finish(&mut self, now: i64) {
        self.s.exploit_done = true;
        self.s.exploit_at = now;
        self.s.bad_pre = BAD_PRE_START;
        self.s.race_started = false;
        self.s.race_sim_s = 0.0;
        self.s.bad_post = 0;
        self.s.bad_need = 0.0;
        self.s.race_seed = now as u64 | 1;
        self.s.race_won_told = false;
        self.s.race_all_hs = 0.0;
        self.s.race_switch.clear();
        self.exploit = Exploit::default();
        self.goal_flash = now;
        let text = self.t("Tu transacción creó 184.467 millones de BTC en el bloque 74.638", "Your transaction created 184,467 million BTC in block 74,638");
        self.feed_push(text, now, 2);
        self.save(now);
    }
    /// In the overflow chapter, a node without the patch mines on the bad chain.
    pub fn unpatched(&self) -> bool {
        (self.era().id == "overflow" && !self.has("patch")) || (self.era().id == "fork2013" && !self.has("downgrade"))
    }
    /// A chapter where two chains compete: (blocks on the chain that wins,
    /// blocks on the chain that gets abandoned, blocks needed).
    pub fn chain_race(&mut self) -> Option<(u64, u64, u64)> {
        let sp = self.split()?;
        // Not a fixed distance: the chain to beat is as long as it was when
        // the race began, plus what the miners still on it have added. Once
        // the right chain is longer, every node follows it and the other
        // one stops growing. The chapter starts on the block before the
        // first disputed one: every block mined since replaces one of the
        // other chain's.
        let good = self.core.height().saturating_sub(sp.first - 1);
        let bad = self.s.bad_pre.max(1) + self.s.bad_post;
        Some((good, bad, bad + 1))
    }
    pub fn mempool_policy_open(&self) -> bool {
        self.kind() == Kind::Main && self.node_needed() && self.s.era >= era_index("halving2").unwrap_or(13)
    }
    pub fn mempool_fee_mult(&self) -> f64 {
        if !self.mempool_policy_open() {
            return 1.0;
        }
        match self.s.mempool_policy {
            1 => 1.08,
            2 => 0.92,
            _ => 1.0,
        }
    }
    pub fn mempool_lat_delta(&self) -> f64 {
        if !self.mempool_policy_open() {
            return 0.0;
        }
        match self.s.mempool_policy {
            1 => 0.18,
            2 => -0.22,
            _ => 0.0,
        }
    }
    pub fn set_mempool_policy(&mut self, policy: u8) -> bool {
        let p = policy.min(2);
        if self.s.mempool_policy == p {
            return false;
        }
        self.s.mempool_policy = p;
        self.apply_params();
        true
    }
    pub fn fee_mult(&self) -> f64 {
        self.effects().fold(1.0, |m, e| if let Effect::Fees(x) = e { m * x } else { m })
            * self.perk_mult(|p| if let crate::perks::Perk::Fees(x) = p { Some(x) } else { None })
            * self.mempool_fee_mult()
    }
    pub fn signals(&self) -> bool {
        self.effects().any(|e| *e == Effect::Signal)
    }
    pub fn others_rate(&mut self) -> f64 {
        self.core.network_rate()
    }
    /// Other miners following history only (without their reaction to you).
    pub fn history_rate(&mut self) -> f64 {
        let r = self.core.network_rate() - self.core.param(sim::P_FOLLOW) * self.core.param(sim::P_REACT_HS);
        r.max(0.0)
    }
    pub fn my_rate(&self) -> f64 {
        let thermal_boost = if self.overclock_heat > 0.0 { 1.0 + 0.15 * self.overclock_heat * self.overclock_cap() } else { 1.0 };
        self.rig_rate() * (1.0 + self.overclock) * thermal_boost
    }
    pub fn share(&mut self) -> f64 {
        let me = self.my_rate();
        let others = self.others_rate();
        if me + others <= 0.0 {
            0.0
        } else {
            me / (me + others)
        }
    }
    pub fn hash_drop_mult(&mut self) -> f64 {
        if self.kind() == Kind::Main {
            hash_drop_at(self.core.height())
        } else {
            1.0
        }
    }
    pub fn active_hash_drop(&mut self) -> Option<&'static HashDrop> {
        if self.kind() == Kind::Main {
            active_hash_drop(self.core.height())
        } else {
            None
        }
    }
    /// Estimated simulated seconds until the next difficulty retarget based
    /// on the current total hash rate and difficulty.
    pub fn retarget_eta_sim(&mut self) -> f64 {
        let window = if self.kind() == Kind::Main { MAIN_WINDOW } else { LAB_WINDOW } as u64;
        let ws = self.core.get(12) as u64;
        let h = self.core.height();
        let left = (ws / window + 1) * window - h.max(ws);
        let target = if self.kind() == Kind::Main { MAIN_TARGET_S } else { LAB_TARGET_S };
        let total = self.my_rate() + self.others_rate();
        let diff = self.core.difficulty();
        let per_block = if total > 0.0 && diff > 0.0 {
            (diff * sim::TWO_32 / total).clamp(target * 0.1, target * 10.0)
        } else {
            self.block_interval()
        };
        left as f64 * per_block
    }
    pub fn speed_price(&mut self, x: u32) -> Option<u64> {
        let d = SPEEDS.iter().find(|s| s.x == x)?;
        if self.kind() != Kind::Main || self.s.era < d.era || self.era().max_speed < x {
            return None;
        }
        Some((d.cost * self.price_index() * 1e8 * self.perk_mult(|p| if let crate::perks::Perk::Clock(x) = p { Some(x) } else { None })).round() as u64)
    }
    pub fn buy_speed(&mut self, x: u32, now: i64) -> bool {
        if self.s.speeds.contains(&x) {
            if self.kind() == Kind::Main || x == 1 {
                self.s.speed = x;
                self.apply_params();
                return true;
            }
            return false;
        }
        let Some(price) = self.speed_price(x) else { return false };
        if self.s.wallet < price {
            return false;
        }
        self.s.wallet -= price;
        self.s.speeds.push(x);
        self.s.speeds.sort_unstable();
        self.s.speed = x;
        self.toast(format!("{} ×{x} ✓", self.t("Reloj", "Clock")), now, 1);
        self.check_achievements(now);
        true
    }
    pub fn speed(&self) -> u32 {
        if self.kind() == Kind::Main {
            self.s.speed.max(1)
        } else {
            1
        }
    }

    /// Push the current rules into the core.
    pub fn apply_params(&mut self) {
        let e = self.era();
        // Spreading the word brings miners in during the first chapter only;
        // later eras start from their own historical figure.
        let popular = if self.s.era == first_mainnet_era() { self.popular_mult() } else { 1.0 };
        let race_f = if self.s.race_started { self.race_unaware() } else { 0.0 };
        self.race_f_applied = race_f;
        let drop_mult = if e.kind == Kind::Main { hash_drop_at(self.core.height()) } else { 1.0 };
        self.last_drop_mult = drop_mult;
        let c = &mut self.core;
        match e.kind {
            Kind::Mail | Kind::Chain | Kind::Rush | Kind::Tempo => {}
            Kind::Lab => {
                c.set_param(sim::P_TARGET_S, LAB_TARGET_S);
                c.set_param(sim::P_WINDOW, LAB_WINDOW);
                c.set_param(sim::P_RETARGET_ON, if self.s.lab_retarget { 1.0 } else { 0.0 });
                c.set_param(sim::P_MIN_DIFF, 1e-12);
                c.set_param(sim::P_NET_BASE_HS, e.net_hs);
                c.set_param(sim::P_NET_BASE_TIME, self.s.net_base_time);
                // New lab miners keep joining: four times the rate in ~70 s.
                c.set_param(sim::P_NET_GROWTH, (4.0f64).ln() / 70.0);
                c.set_param(sim::P_NET_CAP_HS, e.net_hs * 4.0);
                c.set_param(sim::P_FOLLOW, 0.0);
                c.set_param(sim::P_SUBSIDY_ON, 0.0);
                c.set_param(sim::P_STALE_P, 0.0);
                c.set_param(sim::P_FEE_MEAN, 0.0);
                c.set_param(sim::P_SIGNAL_NET, 0.0);
                c.set_param(sim::P_SIGNAL_ME, 0.0);
                // The lab is the real network in miniature: ten seconds stand
                // for ten minutes, so the twelve seconds a block needs to
                // cross the world shrink by the same sixty. Blocks can lose
                // races here too, and more of them as they speed up.
                let lat = TEMPO_DELAY_S * LAB_TARGET_S / MAIN_TARGET_S / 2.0;
                c.set_param(sim::P_LAT_ME, lat);
                c.set_param(sim::P_LAT_POOL, lat);
                c.set_param(sim::P_MY_NODE, 0.0);
                c.set_param(sim::P_EMPTY_S, 0.0);
            }
            Kind::Main => {
                c.set_param(sim::P_TARGET_S, MAIN_TARGET_S);
                c.set_param(sim::P_WINDOW, MAIN_WINDOW);
                c.set_param(sim::P_RETARGET_ON, 1.0);
                c.set_param(sim::P_MIN_DIFF, 1.0);
                // During the race of 2010 only the miners who have the
                // patch mine on the chain the core simulates.
                let aware = (1.0 - race_f).max(1e-9);
                c.set_param(sim::P_NET_BASE_HS, e.net_hs * popular * aware * drop_mult);
                c.set_param(sim::P_NET_BASE_TIME, self.s.net_base_time);
                c.set_param(sim::P_NET_GROWTH, e.growth_year.max(1e-9).ln() / (365.25 * 86_400.0));
                c.set_param(sim::P_NET_CAP_HS, era_network_cap(e) * popular * aware * drop_mult);
                c.set_param(sim::P_FOLLOW, follow_for(self.s.era) * aware * drop_mult);
                c.set_param(sim::P_SUBSIDY_ON, 1.0);
                c.set_param(sim::P_FEE_MEAN, 0.0);
                c.set_param(sim::P_STALE_P, 0.0);
                c.set_param(sim::P_SIGNAL_NET, 0.0);
                c.set_param(sim::P_SIGNAL_ME, 0.0);
            }
        }
        let rate = self.my_rate() + 0.0;
        let installed = self.installed_rate();
        self.core.set_param(sim::P_REACT_HS, installed);
        self.core.set_param(sim::P_PLAYER_HS, rate);
        self.core.flush_params();
        if e.kind == Kind::Main {
            let stale = if self.pool_active() { self.pool_stale() } else { self.stale_p() };
            // Seconds a block needs to get in or out of each node. The pools'
            // links follow the era; yours follow your own research. The two
            // factors come from measuring the network itself: a lone small
            // miner loses about 0.31 % of its blocks per second of its own
            // delay and 0.05 % per second of the pools'.
            let lat_pool = e.stale * MAIN_TARGET_S * 0.25;
            let own = self.effects().fold(e.stale, |m, x| if let Effect::Stale(v) = x { m * v } else { m }) * self.perk_mult(|p| if let crate::perks::Perk::Stale(v) = p { Some(v) } else { None });
            let lat_me = (((own - 0.0005 * lat_pool) / 0.0031) + self.mempool_lat_delta()).max(0.2);
            // In a pool it is the pool's node that publishes what you find.
            // Mining on headers: a block found right after another is empty.
            // In a pool it is the pool's business, not yours.
            let empty_s = if self.pool_active() { 0.0 } else { self.effects().fold(0.0f64, |m, x| if let Effect::HeaderFirst(v) = x { m.max(*v) } else { m }) };
            let my_node = match self.pool() {
                Some(p) => self.pool_node_of(p) as f64,
                None => 0.0,
            };
            let fees = self.fee_mult();
            let sig = self.signals();
            let ramp = if e.signal.1 > 0.0 {
                let t = ((self.core.time() - self.s.net_base_time) / (60.0 * 86_400.0)).clamp(0.0, 1.0);
                e.signal.0 + (e.signal.1 - e.signal.0) * t
            } else {
                0.0
            };
            let fee_now = self.fee_btc_now() * 1e8;
            let c = &mut self.core;
            c.set_param(sim::P_FEE_MEAN, fee_now);
            // Only a node on the wrong rules loses every block. Ordinary
            // stale blocks are not a probability any more: they come out of
            // how long blocks take to travel between the five nodes.
            c.set_param(sim::P_STALE_P, if stale >= 1.0 { 1.0 } else { 0.0 });
            c.set_param(sim::P_LAT_ME, lat_me);
            c.set_param(sim::P_LAT_POOL, lat_pool);
            c.set_param(sim::P_MY_NODE, my_node);
            c.set_param(sim::P_EMPTY_S, empty_s);
            c.set_param(sim::P_FEE_BONUS, fees);
            c.set_param(sim::P_SIGNAL_NET, ramp);
            c.set_param(sim::P_SIGNAL_ME, if sig { 1.0 } else { 0.0 });
            c.flush_params();
        }
    }

    // -------------------------------------------------------------------
    // Time
    // -------------------------------------------------------------------
    /// Advance by real seconds `dt` while the game is open.
    pub fn step(&mut self, dt: f64, now: i64, quiet: bool) -> Away {
        let mut sum = Away { seconds: dt, speed: self.speed(), ..Default::default() };
        if dt <= 0.0 {
            return sum;
        }
        if let Some(sp) = self.split() {
            // In 2010 the race starts with the patch; in 2013 both chains
            // are already running when the chapter opens.
            if self.split_live() && (sp.era != "overflow" || self.has(sp.fix)) {
                if !self.s.race_started {
                    self.race_begin();
                    if sp.era == "overflow" {
                        if !quiet {
                            self.fx.push(Fx::new(FxKind::Shake, now, 450));
                        }
                        self.feed_push(self.t("Parche instalado: empieza la carrera", "Patch installed: the race begins"), now, 1);
                        let msg = self.t("Parche instalado. De momento eres el único que mina en la cadena corregida: los demás siguen en la corrupta hasta que se enteren.", "Patch installed. For now you are the only one mining on the corrected chain: the others stay on the corrupt one until they hear of it.");
                        self.toast(msg, now, 0);
                    }
                }
                if sp.era != "overflow" && self.has(sp.fix) && !self.s.fix_told {
                    self.s.fix_told = true;
                    self.apply_params();
                    let msg = self.t("Has vuelto a la 0.7: tus máquinas dejan de alimentar la cadena de la 0.8 y empujan la que todos entienden.", "You are back on 0.7: your machines stop feeding the 0.8 chain and push the one everyone understands.");
                    self.feed_push(self.t("De vuelta en la 0.7", "Back on 0.7"), now, 1);
                    self.toast(msg, now, 0);
                }
                self.race_step(dt * f64::from(self.speed()), now);
            }
        }
        // Overclock and thermal stress fade when you stop pushing near the cap.
        let cool = self.perk_mult(|p| if let crate::perks::Perk::Cool(x) = p { Some(x) } else { None });
        self.overclock = (self.overclock - dt * 0.035 * cool).max(0.0);
        self.overclock_heat = (self.overclock_heat - dt * 0.18 * cool).max(0.0);
        match self.kind() {
            Kind::Mail | Kind::Chain => {
                let auto = self.lab_rate() * dt + self.mail_carry;
                let n = auto.floor();
                self.mail_carry = auto - n;
                if n >= 1.0 {
                    sum.emails += self.auto_stamps(n as u64, now, quiet);
                }
            }
            Kind::Rush => {
                // Fixed difficulty: blocks follow the hash rate, like it or not.
                sum.emails += self.rush_run(dt, now, quiet);
            }
            Kind::Tempo => {
                self.tempo_run(dt, now, quiet);
            }
            Kind::Lab | Kind::Main => {
                // Manual taps count as extra attempts in this slice.
                let manual = std::mem::take(&mut self.manual_pending);
                self.apply_params();
                if manual > 0.0 {
                    let rate = self.my_rate() + manual / dt.max(0.05);
                    self.core.set_param(sim::P_PLAYER_HS, rate);
                    self.core.flush_params();
                }
                let sim_dt = dt * f64::from(self.speed());
                if self.kind() == Kind::Main && self.s.merged_bag > 0.0 {
                    let life = self.effects().fold(BAG_HALF_LIFE_DAYS, |m, e| if let Effect::BagLife(x) = e { m * x } else { m });
                    self.s.merged_bag *= 0.5f64.powf(sim_dt / (life * 86_400.0));
                }
                if self.kind() == Kind::Main {
                    self.stake_step(sim_dt, now);
                }
                // Split long settles so parameters (signal ramp) stay fresh.
                let mut left = sim_dt;
                while left > 0.0 {
                    // At most ~100 blocks per chunk so the 256-slot event
                    // ring never overflows between reads.
                    let main = self.kind() == Kind::Main;
                    let target = if main { MAIN_TARGET_S } else { LAB_TARGET_S };
                    let mut chunk = left.min(target * 100.0);
                    if main {
                        // Faults live on the simulated clock: stop this slice
                        // where the next one is due, so whatever goes down
                        // stops mining from that very moment.
                        self.arm_faults(now);
                        self.fire_faults(now, quiet, Some(&mut sum));
                        if let Some(next) = self.next_fault() {
                            let until = (next - self.sim_ms()) as f64 / 1000.0;
                            chunk = chunk.min(until.max(0.0) + 0.002);
                        }
                        let real = chunk / f64::from(self.speed());
                        if self.raw_rate() > 0.0 && self.my_rate() <= 0.0 && self.manual_pending <= 0.0 {
                            sum.down_s += real;
                            self.s.down_seconds += real;
                        } else if !self.s.dev_down.is_empty() {
                            sum.partial_s += real;
                        }
                    }
                    if main {
                        if quiet {
                            self.s.active_block_wait = 0.0;
                        }
                        self.pool_work(chunk, !quiet);
                    }
                    let h_before = self.core.height();
                    self.active_chunk = if quiet { 0.0 } else { chunk };
                    let rate = self.core.param(sim::P_PLAYER_HS);
                    self.core.advance(chunk);
                    if main {
                        // Date offline auxiliary batches at the end: never mature early.
                        self.merged_work(chunk, rate);
                    }
                    left -= chunk;
                    self.consume_events(now, quiet, &mut sum);
                    if main && !quiet && self.core.height() == h_before && (self.my_rate() > 0.0 || self.pool_active()) {
                        self.s.active_block_wait += chunk;
                        let exp_s = self.expected_block_s();
                        let mult = if self.pool().is_some_and(|p| !p.lumpy()) { LUCK_BLOCK_PPS } else { LUCK_BLOCK_ANY };
                        if exp_s > 0.0 && self.s.active_block_wait >= mult * exp_s && self.can_trigger_luck_quiz(false) {
                            let waited = self.s.active_block_wait;
                            let pct = waited / exp_s * 100.0;
                            let en = self.en();
                            let reason = if en {
                                format!("This block has gone {} without landing (~{pct:.0}% of the expected interval).", fmt_duration(waited, true))
                            } else {
                                format!("Este bloque lleva {} sin caer (~{pct:.0} % del intervalo esperado).", fmt_duration(waited, false))
                            };
                            self.trigger_luck_quiz("wait2h", reason, now);
                        }
                    }
                    if main {
                        self.fire_faults(now, quiet, Some(&mut sum));
                    }
                    if left > 0.0 {
                        self.apply_params();
                    }
                }
            }
        }
        sum
    }
    /// Grant time once; unfinished work is saved separately from `saved_at`.
    pub fn queue_away(&mut self, seconds: f64, now: i64) {
        if !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        let seconds = seconds.min(self.offline_cap());
        let ticks = self.p.offline_ticks.clamp(100, 20_000).min(seconds.ceil().max(1.0) as u32);
        if let Some(c) = &mut self.s.catchup {
            c.remaining += seconds;
            c.total += seconds;
            c.summary.seconds += seconds;
            c.ticks_left = c.ticks_left.saturating_add(ticks);
            c.ticks_total = c.ticks_total.saturating_add(ticks);
        } else {
            let summary = Away { seconds, speed: self.speed(), h0: self.core.height(), pooled: self.pool_active(), ..Default::default() };
            self.s.catchup = Some(Catchup {
                remaining: seconds, total: seconds, ticks_left: ticks, ticks_total: ticks, summary,
                wallet: self.s.wallet, pool: self.s.total_pool,
                pool_blocks: self.s.pool_blocks, found: self.s.pool_found,
                mail_carry: self.mail_carry,
            });
        }
        self.away = None;
        self.catchup_started = false;
        self.last_real = now;
    }
    pub fn catchup_active(&self) -> bool {
        self.s.catchup.is_some()
    }
    pub fn catchup_progress(&self) -> f64 {
        self.s.catchup.as_ref().map(|c| (1.0 - c.remaining / c.total).clamp(0.0, 1.0)).unwrap_or(1.0)
    }
    pub fn catchup_ticks(&self) -> u32 {
        self.s.catchup.as_ref().map(|c| c.ticks_left).unwrap_or(0)
    }
    pub fn ui_interval_ms(&self) -> u16 {
        self.p.ui_interval_ms.clamp(16, 250)
    }
    pub fn catchup_boost(&mut self) {
        if let Some(c) = &mut self.s.catchup {
            if c.ticks_left > MIN_CATCHUP_TICKS {
                c.ticks_left = c.ticks_left.div_ceil(2).max(MIN_CATCHUP_TICKS);
            }
        }
    }
    /// A coarser offline update changes sampling, never the time granted.
    fn catchup_step(&mut self, now: i64) {
        let Some(mut c) = self.s.catchup.take() else { return };
        let seconds = if c.ticks_left <= 1 { c.remaining } else { c.remaining / f64::from(c.ticks_left) };
        self.mail_carry = c.mail_carry;
        let part = self.step(seconds, now, true);
        c.mail_carry = self.mail_carry;
        c.remaining = (c.remaining - seconds).max(0.0);
        c.ticks_left = c.ticks_left.saturating_sub(1);
        let sum = &mut c.summary;
        sum.own += part.own;
        sum.net += part.net;
        sum.stale += part.stale;
        sum.retargets += part.retargets;
        sum.emails += part.emails;
        sum.halving |= part.halving;
        sum.down_s += part.down_s;
        sum.partial_s += part.partial_s;
        sum.node_fault |= part.node_fault;
        sum.dev_faults += part.dev_faults;
        sum.auto += part.auto;
        sum.outage |= part.outage;
        sum.outages += part.outages;
        sum.net_outs += part.net_outs;
        sum.h1 = self.core.height();
        sum.pool_blocks = self.s.pool_blocks.saturating_sub(c.pool_blocks);
        sum.found = self.s.pool_found.saturating_sub(c.found);
        sum.earned = self.s.wallet.saturating_sub(c.wallet);
        sum.pool = self.s.total_pool.saturating_sub(c.pool);
        self.pps_acc = 0.0;
        if c.remaining > 0.0 {
            self.s.catchup = Some(c);
        } else {
            let show = sum.seconds >= 20.0 && (self.kind() == Kind::Main
                || sum.own + sum.net + sum.emails + u64::from(sum.retargets) > 0 || sum.seconds >= 300.0);
            if show { self.away = Some(c.summary); }
            self.check_achievements(now);
            self.rescue_stranded(now);
        }
    }
    /// Synchronous entry point for developer tools and deterministic tests.
    /// Product boot/resume uses `queue_away`, then processes it in `tick`.
    pub fn settle_away(&mut self, seconds: f64, now: i64) {
        self.queue_away(seconds, now);
        while self.catchup_active() {
            self.catchup_step(now);
        }
    }
    /// The game stands still while a film is on screen and until the card
    /// that opens a chapter is dismissed.
    pub fn held(&self) -> bool {
        self.page == Page::Cinema || !self.era_card_seen || self.exploit_pending() || self.attack_unanswered()
    }
    pub fn tick(&mut self, now: i64) {
        if self.catchup_active() {
            self.last_real = now;
            if !self.catchup_started {
                self.catchup_started = true;
                return; // Let the progress overlay appear before doing any work.
            }
            for _ in 0..16 {
                self.catchup_step(now);
                if !self.catchup_active() { break; }
            }
            if !self.catchup_active() || now - self.last_saved > 8000 {
                self.save(now);
            }
            return;
        }
        let dt = (now - self.last_real) as f64 / 1000.0;
        if dt < 0.0 {
            self.last_real = now;
            return;
        }
        if self.held() {
            // A film is playing, or the chapter's card has not been
            // dismissed: the world waits. Nothing is mined meanwhile.
            self.last_real = now;
            if self.attack_unanswered() {
                // The corrected chain does not exist yet, but miners who
                // know nothing keep building on the attack's block.
                let sim_s = (now - self.s.exploit_at).max(0) as f64 / 1000.0 * f64::from(self.speed());
                self.s.bad_pre = (BAD_PRE_START + (sim_s / MAIN_TARGET_S) as u64).min(BAD_PRE_MAX).max(self.s.bad_pre);
            }
        } else if self.replay_done() {
            self.last_real = now;
        } else if dt > 5.0 {
            // The UI thread was asleep: treat it as time away.
            self.last_real = now;
            self.queue_away(dt, now);
            self.save(now);
            return;
        } else if dt >= 0.03 {
            self.last_real = now;
            self.step(dt, now, false);
            self.check_achievements(now);
        }
        // What a per-share pool paid at the last block shows up as a number.
        if self.pps_acc >= 1.0 && now - self.pps_last >= 333 {
            let text = format!("+{}", fmt_btc(self.pps_acc as u64, self.en()));
            if self.page == Page::Mine && !self.p.reduced {
                self.fx.push(Fx::new(FxKind::PoolTick { text, seed: (now / 333) as u32 }, now, 1100));
            }
            self.pps_acc = 0.0;
            self.pps_last = now;
        }
        if now - self.last_saved > 8000 {
            self.save(now);
        }
        crate::attack::tick(self, now);
        let target = self.s.wallet as f64;
        if (self.wallet_shown - target).abs() < 1.0 || self.p.reduced {
            self.wallet_shown = target;
        } else {
            self.wallet_shown += (target - self.wallet_shown) * 0.18;
        }
        let rate_target = self.my_rate();
        if self.p.reduced || self.rate_shown <= 0.0 || (self.rate_shown - rate_target).abs() <= rate_target.abs() * 0.003 {
            self.rate_shown = rate_target;
        } else {
            self.rate_shown += (rate_target - self.rate_shown) * 0.22;
        }
        let share_target = self.share() as f32;
        if self.p.reduced || (self.share_shown - share_target).abs() < 0.0005 {
            self.share_shown = share_target;
        } else {
            self.share_shown += (share_target - self.share_shown) * 0.22;
        }
        self.fx.retain(|f| now - f.at < f.life);
        while self.feed.len() > 6 {
            self.feed.pop_front();
        }
    }

    fn consume_events(&mut self, now: i64, quiet: bool, sum: &mut Away) {
        let events = self.core.events_after(self.s.core_seq);
        let last = self.core.event_seq();
        // Counters are authoritative even if the ring wrapped.
        let own_total = self.core.get(3) as u64;
        let net_total = self.core.get(4) as u64;
        let stale_total = self.core.get(5) as u64;
        let earned = self.core.get(6) as u64;
        let fees = self.core.get(7) as u64;
        let retargets = self.core.get(8) as u32;
        let d_own = own_total.saturating_sub(self.s.era_own);
        let d_net = net_total.saturating_sub(self.s.era_net);
        let d_stale = stale_total.saturating_sub(self.s.era_stale);
        let d_earn = earned.saturating_sub(self.s.era_earned);
        let d_fee = fees.saturating_sub(self.s.era_fees);
        let d_ret = retargets.saturating_sub(self.s.era_retargets);
        self.s.era_own = own_total;
        self.s.era_net = net_total;
        self.s.era_stale = stale_total;
        self.s.era_fees = fees;
        self.s.era_retargets = retargets;
        let share_now = self.share();
        self.s.era_expected += share_now * (d_own + d_net) as f64;
        self.s.total_net += d_net;
        sum.own += d_own;
        sum.net += d_net;
        sum.stale += d_stale;
        sum.retargets += d_ret;
        if self.kind() == Kind::Main {
            self.s.total_own += d_own;
            self.s.total_stale += d_stale;
            if self.pool_active() {
                // Blocks your machines found belong to the pool: it pays you
                // your part block by block (see `pool_block`).
                self.s.pool_found += d_own;
                self.s.era_fee_skip += d_fee;
            } else {
                self.s.era_solo += d_own;
                if d_own > 0 && self.pools_open() {
                    self.s.solo_among_pools += d_own;
                }
                self.s.total_fees += d_fee;
                self.s.total_earned += d_earn;
                self.immature_add(d_earn, now);
            }
            self.s.era_earned = earned;
            self.mature(false);
            let h = self.core.height();
            for v in VOICES {
                if h >= v.height && !self.s.voices.iter().any(|x| x == v.id) {
                    self.s.voices.push(v.id.to_string());
                    self.s.voice_new = true;
                    self.feed_push(format!("{} · {} ({})", self.t("Nueva voz", "New voice"), v.who, v.date.get(self.en())), now, 3);
                }
            }
            for p in POOLS {
                if h >= p.height && !self.s.pools_seen.iter().any(|x| x == p.id) {
                    self.s.pools_seen.push(p.id.to_string());
                    let first = self.s.pools_seen.len() == 1;
                    let msg = if first { self.t("Ya existen los pools: puedes minar en equipo.", "Pools exist now: you can mine as a team.") } else { format!("{}: {}", self.t("Nuevo tipo de pool", "New kind of pool"), p.name.get(self.en())) };
                    self.feed_push(msg.clone(), now, 3);
                    if !quiet {
                        self.toast(msg, now, 0);
                    }
                }
            }
        } else if self.kind() == Kind::Lab && !self.s.lab_retarget {
            self.s.lab_fast += (d_own + d_net) as u32;
        }
        self.s.retargets += u64::from(d_ret);
        self.s.core_seq = last;
        if self.kind() == Kind::Main && !self.s.floor_seen && self.s.era == first_mainnet_era() && self.core.height() >= 2016 && self.core.difficulty() <= 1.0 {
            self.s.floor_seen = true;
            self.feed_push(self.t("#2016 · primer reajuste: la dificultad sigue en 1, su mínimo", "#2016 · first retarget: the difficulty stays at 1, its minimum"), now, 3);
        }
        if self.kind() == Kind::Main && !self.s.seen_170 && self.s.era == first_mainnet_era() && self.core.height() >= 170 {
            self.s.seen_170 = true;
        }
        self.check_milestones(now);
        if self.kind() == Kind::Main {
            let h = self.core.height();
            let mult = hash_drop_at(h);
            if (mult - self.last_drop_mult).abs() > 1e-6 || d_ret > 0 {
                self.apply_params();
            }
            if let Some(d) = active_hash_drop(h) {
                if !self.s.drops_seen.iter().any(|x| x == d.id) {
                    self.s.drops_seen.push(d.id.to_string());
                    let label = d.label.get(self.en()).to_string();
                    self.feed_push(format!("#{} · {label}", h), now, 2);
                    if !quiet {
                        self.toast(label, now, 2);
                    }
                }
            }
        }
        if self.kind() == Kind::Main && self.has("merged") {
            let h = self.core.height();
            for m in MERGED {
                if h >= m.start && !self.s.merged_seen.iter().any(|x| x == m.id) {
                    self.s.merged_seen.push(m.id.to_string());
                    let pct = merged_rate(m, h) * 100.0;
                    if pct >= 0.05 {
                        self.feed_push(format!("{} · {} +{pct:.1} %", m.name, self.t("fusión", "merged")), now, 3);
                    }
                }
            }
        }
        // Milestones come from exact counters, never from the event ring.
        let halvings = self.core.get(10) as u64;
        if halvings > 0 && !self.s.era_halving {
            self.s.era_halving = true;
            self.s.halvings += 1;
            sum.halving = true;
        }
        if self.core.get(19) > 0.0 && !self.s.era_lockin {
            self.s.era_lockin = true;
            self.toast(self.t("¡Taproot fijado! 90 % de la ventana señalizó.", "Taproot locked in! 90% of the window signalled."), now, 1);
        }
        let n = events.len();
        let mut accepted_heights = Vec::new();
        for (i, ev) in events.into_iter().enumerate() {
            if ev.kind == sim::EV_BLOCK_ME { accepted_heights.push(ev.height); }
            let animate = !quiet && i + 8 >= n;
            self.on_event(ev, now, quiet, animate, sum);
        }
        if self.kind() == Kind::Main {
            self.sats_found(d_own, !self.pool_active(), &accepted_heights, now);
            self.mature_sats(false);
        }
        let share = self.share();
        if self.kind() == Kind::Main && self.s.era > first_mainnet_era() && share > self.s.best_share {
            self.s.best_share = share;
        }
    }
    fn on_event(&mut self, ev: Event, now: i64, quiet: bool, animate: bool, sum: &mut Away) {
        let en = self.en();
        match ev.kind {
            sim::EV_FOUND_ME => {
                // Found, and on its way to the other nodes (who 5). It pays
                // as soon as they all hold it. Only if another block was
                // found at the same height is there a chain war (who 6),
                // and then the next block decides.
                let rec = BlockRec { height: ev.height, who: 5, reward: ev.a as u64, fee: ev.b as u64, interval: ev.c, at: ev.time, node: self.core.param(sim::P_MY_NODE) as u8 };
                match self.s.recent.iter_mut().find(|r| r.height == ev.height) {
                    // Somebody else already has a block at this height: a race.
                    Some(r) => *r = BlockRec { interval: r.interval, who: 6, ..rec },
                    None => {
                        self.s.recent.push_back(rec);
                        while self.s.recent.len() > RECENT_KEPT {
                            self.s.recent.pop_front();
                        }
                    }
                }
                if animate {
                    self.fx.push(Fx::new(FxKind::NetBlock { height: ev.height }, now, 900));
                    if rec.fee == 0 && !self.pool_active() && self.core.param(sim::P_EMPTY_S) > 0.0 && ev.c < self.core.param(sim::P_EMPTY_S) && ev.c > 0.0 {
                        self.feed_push(format!("#{} · {}", ev.height, self.t("bloque vacío: llegó pegado al anterior, solo lleva el subsidio", "empty block: it came right after the last one, subsidy only")), now, 3);
                    }
                }
            }
            sim::EV_FORK => {
                if let Some(r) = self.s.recent.iter_mut().find(|r| r.height == ev.height && r.who == 5) {
                    r.who = 6;
                }
                if animate {
                    self.feed_push(format!("#{} · {}", ev.height, self.t("dos bloques a la misma altura: el siguiente decide", "two blocks at one height: the next one decides")), now, 2);
                }
            }
            sim::EV_BLOCK_NET | sim::EV_BLOCK_ME | sim::EV_STALE_ME => {
                let who = match ev.kind {
                    sim::EV_BLOCK_ME => 1,
                    sim::EV_STALE_ME => 2,
                    _ => 0,
                };
                // The record of this height may already be on screen: your
                // block waiting for its fate, or the rival it raced against.
                let seen = self.s.recent.iter().position(|r| r.height == ev.height);
                let waiting = seen.map(|k| self.s.recent[k]).filter(|r| r.who == 5 || r.who == 6);
                let mut rec = BlockRec { height: ev.height, who, reward: if who == 0 { 0 } else { ev.a as u64 }, fee: ev.b as u64, interval: if who == 0 { ev.c } else { waiting.map(|r| r.interval).unwrap_or(ev.c) }, at: waiting.map(|r| r.at).unwrap_or(ev.time), node: if who == 0 { ev.a as u8 } else { waiting.map(|r| r.node).unwrap_or(self.core.param(sim::P_MY_NODE) as u8) } };
                if who == 0 && waiting.is_some() {
                    // A rival at the height of your pending block: yours
                    // stays on screen until the network decides.
                    if let Some(k) = seen {
                        self.s.recent[k].who = 6;
                    }
                    if self.kind() == Kind::Main && self.pool_active() {
                        self.pool_block(0, ev.height, now);
                    }
                    return;
                }
                // In a pool, what a block pays you is your part of it.
                let pooled = if self.kind() == Kind::Main && self.pool_active() { Some(self.pool_block(who, ev.height, now)) } else { None };
                if self.kind() == Kind::Main && !quiet {
                    if who != 2 {
                        let waited = (self.s.active_block_wait + self.active_chunk).min(rec.interval);
                        self.s.active_block_wait = 0.0;
                        let exp_s = self.expected_block_s();
                        let mult = if self.pool().is_some_and(|p| !p.lumpy()) { LUCK_BLOCK_PPS } else { LUCK_BLOCK_ANY };
                        if (self.my_rate() > 0.0 || self.pool_active()) && exp_s > 0.0 && waited >= mult * exp_s && self.can_trigger_luck_quiz(false) {
                            let pct = waited / exp_s * 100.0;
                            let reason = if en {
                                format!("This block just took {} (~{pct:.0}% of the expected interval).", fmt_duration(waited, true))
                            } else {
                                format!("Este bloque acaba de tardar {} (~{pct:.0} % del intervalo esperado).", fmt_duration(waited, false))
                            };
                            self.trigger_luck_quiz("wait2h", reason, now);
                        }
                    }
                    if !self.pool_active() {
                        if who == 1 {
                            self.s.solo_miss_streak = 0;
                            self.s.solo_miss_expected = 0.0;
                        } else if who == 0 && self.my_rate() > 0.0 {
                            self.s.solo_miss_streak += 1;
                            self.s.solo_miss_expected += self.share();
                            if self.can_trigger_luck_quiz(false) && (self.s.solo_miss_expected >= LUCK_SOLO_EXP || self.s.solo_miss_streak >= LUCK_SOLO_CAP) {
                                let blks = self.s.solo_miss_streak;
                                let exp_pct = self.s.solo_miss_expected * 100.0;
                                let reason = if self.s.solo_miss_expected >= 0.5 {
                                    if en {
                                        format!("Unlucky solo streak: {blks} blocks in a row without a find (~{exp_pct:.0}% of your average wait).")
                                    } else {
                                        format!("Mala racha en solitario: {blks} bloques seguidos sin encontrar ninguno (~{exp_pct:.0} % de tu espera media).")
                                    }
                                } else if en {
                                    format!("Unlucky solo streak: {blks} network blocks in a row have passed without a find of yours.")
                                } else {
                                    format!("Mala racha en solitario: han pasado {blks} bloques seguidos de la red sin ninguno tuyo.")
                                };
                                self.trigger_luck_quiz("flapduck", reason, now);
                            }
                        }
                    } else if let Some(p) = self.pool().filter(|p| p.lumpy()) {
                        let split = p.scheme == Scheme::Tides && (SPLIT_BLOCK..SPLIT_BLOCK + SPLIT_BLOCKS).contains(&ev.height);
                        if !split && self.gear_rate() > 0.0 && who != 2 {
                            if pooled.is_some_and(|(_, pb)| pb) {
                                self.s.pool_miss_streak = 0;
                                self.s.pool_miss_expected = 0.0;
                            } else {
                                let share = self.gear_share();
                                let p_eff = share + (1.0 - share) * p.share * (1.0 - self.pool_stale());
                                self.s.pool_miss_streak += 1;
                                self.s.pool_miss_expected += p_eff;
                                if self.can_trigger_luck_quiz(false) && self.s.pool_miss_expected >= LUCK_POOL_EXP {
                                    let blks = self.s.pool_miss_streak;
                                    let exp_pct = self.s.pool_miss_expected * 100.0;
                                    let reason = if en {
                                        format!("Unlucky pool streak: {blks} network blocks in a row without a pool find (~{exp_pct:.0}% of its average wait).")
                                    } else {
                                        format!("Mala racha del pool: {blks} bloques seguidos sin premio para tu pool (~{exp_pct:.0} % de su espera media).")
                                    };
                                    self.trigger_luck_quiz("flapduck", reason, now);
                                }
                            }
                        }
                    }
                }
                let per_share = self.pool().is_some_and(|p| !p.lumpy());
                if let Some((pay, pool_block)) = pooled {
                    if who == 1 || pool_block {
                        rec.who = if who == 1 { 1 } else { 4 };
                        rec.reward = pay;
                        rec.fee = 0;
                    }
                }
                let minutes = ev.c / if self.kind() == Kind::Main { 60.0 } else { 1.0 };
                let bucket = INTERVAL_EDGES.iter().position(|e| minutes < *e).unwrap_or(INTERVAL_EDGES.len());
                if let Some(b) = self.s.interval_hist.get_mut(bucket) {
                    *b += 1;
                }
                match seen {
                    Some(k) => self.s.recent[k] = rec,
                    None => {
                        self.s.recent.push_back(rec);
                        while self.s.recent.len() > RECENT_KEPT {
                            self.s.recent.pop_front();
                        }
                    }
                }
                if animate {
                    match who {
                        1 => {
                            let main = self.kind() == Kind::Main;
                            let text = if main && pooled.is_some() && per_share {
                                // A per-share pool has already paid for this work.
                                String::new()
                            } else if main && pooled.is_some() {
                                format!("+{}", fmt_btc(rec.reward, en))
                            } else if main {
                                format!("+{}", fmt_reward(rec.reward + rec.fee, en))
                            } else {
                                self.t("Bloque de laboratorio", "Lab block")
                            };
                            self.fx.push(Fx::new(FxKind::BlockWin { height: ev.height, text }, now, 3200));
                            let line = if pooled.is_some() { self.t("¡lo encontró tu máquina, para el pool!", "your machine found it, for the pool!") } else { self.t("¡TU BLOQUE!", "YOUR BLOCK!") };
                            self.feed_push(format!("#{} · {line}", ev.height), now, 1);
                        }
                        2 => {
                            self.fx.push(Fx::new(FxKind::Stale { height: ev.height }, now, 3000));
                            let msg = if self.unpatched() { self.t("tu bloque fue a la cadena mala: no vale", "your block joined the bad chain: worthless") } else { self.t("tu bloque quedó huérfano", "your block went stale") };
                            self.feed_push(format!("#{} · {msg}", ev.height), now, 2);
                        }
                        _ => {
                            self.fx.push(Fx::new(FxKind::NetBlock { height: ev.height }, now, 900));
                            match pooled {
                                Some((pay, true)) => {
                                    // Found by another member: a smaller celebration.
                                    let text = if per_share { String::new() } else { format!("+{}", fmt_btc(pay, en)) };
                                    let line = if per_share { String::new() } else { format!(" · +{}", fmt_btc(pay, en)) };
                                    self.fx.push(Fx::new(FxKind::PoolBlock { height: ev.height, text }, now, 2400));
                                    self.feed_push(format!("#{} · {}{line}", ev.height, self.t("bloque de tu pool", "your pool's block")), now, 1);
                                }
                                _ => self.feed_push(format!("#{} · {}", ev.height, self.t("bloque de otro minero", "another miner's block")), now, 0),
                            }
                        }
                    }
                }
            }
            sim::EV_RETARGET => {
                let ratio = ev.b / ev.a.max(1e-300);
                self.s.diff_hist.push_back(ev.b);
                while self.s.diff_hist.len() > 30 {
                    self.s.diff_hist.pop_front();
                }
                if animate || true {
                    let txt = format!("{} ×{:.2}", self.t("REAJUSTE", "RETARGET"), ratio);
                    self.fx.push(Fx::new(FxKind::Retarget { ratio }, now, 3500));
                    self.feed_push(format!("#{} · {txt}", ev.height), now, 3);
                }
            }
            sim::EV_HALVING => {
                let _ = &sum;
                // A halving is told with a card, not a flash across the screen.
                self.halving_card = Some((ev.height, ev.a as u64, ev.b as u64));
                self.feed_push(format!("#{} · HALVING", ev.height), now, 3);
            }
            sim::EV_SIGNAL_WINDOW => {
                self.feed_push(format!("#{} · {} {:.0} %", ev.height, self.t("señal", "signal"), ev.a * 100.0), now, 3);
            }
            _ => {}
        }
    }
    pub fn feed_push(&mut self, text: String, now: i64, tone: u8) {
        self.feed.push_back((text, now, tone));
        while self.feed.len() > 6 {
            self.feed.pop_front();
        }
    }
    pub fn toast(&mut self, text: String, now: i64, tone: u8) {
        self.toast = Some((text, now, tone));
    }

    // -------------------------------------------------------------------
    // Manual hashing (one tap = one attempt)
    // -------------------------------------------------------------------
    pub fn tap(&mut self, x: f32, y: f32, now: i64) -> &'static str {
        if self.power_out() {
            self.toast(self.t("No hay luz: nada funciona hasta que vuelva.", "No power: nothing works until it is back."), now, 2);
            return "deny";
        }
        if self.net_out() {
            self.toast(self.t("Sin internet: tus hashes no salen de aquí.", "No internet: your hashes go nowhere."), now, 2);
            return "deny";
        }
        if self.mining_blocked() {
            self.toast(self.t("Nodo caído: sin nodo no hay bloque que minar. Reinícialo.", "Node down: without a node there is no block to mine. Restart it."), now, 2);
            return "deny";
        }
        self.s.manual_hashes += 1;
        self.tap_count_session += 1;
        self.combo = if now - self.last_tap < 400 { self.combo + 1 } else { 1 };
        self.s.best_combo = self.s.best_combo.max(self.combo);
        self.last_tap = now;
        self.pressed_at = now;
        let mut found = false;
        // The counter this tap tried (Hashcash).
        let mut tried = 0u64;
        // 1997 stamps are SHA-1, as Hashcash was; everything after is Bitcoin's double SHA-256.
        self.core.set_rounds(if self.kind() == Kind::Mail { 0 } else { 2 });
        match self.kind() {
            Kind::Mail => {
                let prefix = self.mail_prefix();
                let (hit, hash) = self.core.grind(prefix.as_bytes(), self.s.mail_counter, 1, self.mail_bits());
                self.last_hash = hash;
                tried = self.s.mail_counter;
                if hit.is_some() {
                    found = true;
                    // The stamp is made with the counter that won, before
                    // moving on to the next email.
                    self.deliver_mail(now, true);
                } else {
                    self.s.mail_counter += 1;
                }
            }
            Kind::Chain => {
                let (prefix, _) = self.chain_candidate();
                let (hit, hash) = self.core.grind(prefix.as_bytes(), self.s.chain_nonce, 1, CHAIN_BITS);
                self.last_hash = hash;
                if hit.is_some() {
                    found = true;
                    self.chain_found(self.s.chain_nonce, hash, now, true);
                }
                self.s.chain_nonce += 1;
            }
            Kind::Rush | Kind::Tempo => {
                // One real double SHA-256 at the workshop's difficulty.
                let header = format!("{}|{}|{}", self.s.rush_blocks + self.s.tempo_seen, self.s.manual_hashes, self.s.mail_salt);
                let (hit, hash) = self.core.grind(header.as_bytes(), 0, 1, CHAIN_BITS);
                self.last_hash = hash;
                if hit.is_some() {
                    found = true;
                    if self.kind() == Kind::Rush {
                        self.rush_block(now, true, false);
                    } else {
                        self.tempo_block(now, false);
                    }
                }
            }
            Kind::Lab | Kind::Main => {
                // Show the real hash of this attempt; it joins the work of
                // this tick as one extra trial.
                let header = format!("{}|{}|{}", self.core.height() + 1, self.s.manual_hashes, self.s.mail_salt);
                let (_, hash) = self.core.grind(header.as_bytes(), 0, 1, 256);
                self.last_hash = hash;
                self.manual_pending += 1.0;
                if self.kind() == Kind::Main {
                    if now < self.thermal_until {
                        self.overclock = 0.0;
                        self.overclock_heat = ((self.thermal_until - now) as f64 / 5000.0).clamp(0.0, 1.0);
                    } else {
                        let cap = self.overclock_cap();
                        let push = self.perk_mult(|p| if let crate::perks::Perk::Tap(x) = p { Some(x) } else { None });
                        self.overclock = (self.overclock + 0.012 * push).min(cap);
                        // Pushing relentlessly above 80% of cap builds rack heat for a thermal turbo boost;
                        // hitting 100% heat triggers a 5-second thermal cooldown.
                        if self.overclock >= cap * 0.80 {
                            self.overclock_heat = (self.overclock_heat + 0.055).min(1.0);
                            if self.overclock_heat >= 1.0 {
                                self.overclock = 0.0;
                                self.overclock_heat = 0.0;
                                self.thermal_until = now + 5000;
                                if !self.p.reduced {
                                    self.fx.push(Fx::new(FxKind::Shake, now, 320));
                                }
                                let msg = self.t("Protección térmica: enfriando rack 5 s", "Thermal protection: cooling rack 5 s");
                                self.toast(msg, now, 2);
                            }
                        }
                    }
                }
            }
        }
        self.last_hash_ok = found;
        self.last_hash_at = now;
        let zbits = sim::leading_zero_bits(&self.last_hash);
        self.last_zero_bits = zbits;
        let mut new_record = false;
        if zbits > self.s.best_zero_bits {
            self.s.best_zero_bits = zbits;
            self.s.best_hash_hex = sim::hex(&self.last_hash[..8]);
            new_record = zbits >= 8;
        }
        let near_miss = match self.kind() {
            Kind::Mail => !found && zbits >= 3 && zbits + 1 >= self.mail_bits(),
            Kind::Chain | Kind::Rush | Kind::Tempo => !found && zbits >= 6,
            Kind::Lab | Kind::Main => zbits >= 10,
        };
        if near_miss || new_record {
            self.near_miss_at = now;
            self.near_miss_bits = zbits;
        }
        let counter = match self.kind() {
            Kind::Mail => tried,
            Kind::Chain => self.s.chain_nonce.saturating_sub(1),
            _ => self.s.manual_hashes,
        };
        self.log_attempt(counter, found, true);
        if !self.p.reduced {
            self.fx.push(Fx::new(FxKind::Ripple, now, 520).at(x, y));
            let hex = sim::hex(&self.last_hash[..3]);
            self.fx.push(Fx::new(FxKind::Digits { text: hex, ok: found, seed: self.s.manual_hashes as u32 }, now, 900).at(x, y));
            if found {
                self.fx.push(Fx::new(FxKind::Burst { color: crate::draw::GREEN, count: 14, seed: self.s.manual_hashes as u32 }, now, 620).at(x, y));
            } else if new_record || near_miss {
                self.fx.push(Fx::new(FxKind::Burst { color: crate::draw::AMBER, count: if new_record { 12 } else { 8 }, seed: self.s.manual_hashes as u32 }, now, 540).at(x, y));
                self.fx.push(Fx::new(FxKind::NearMiss { bits: zbits, record: new_record }, now, 1150).at(x, y));
            }
        }
        if self.fx.len() > 90 {
            self.fx.drain(0..20);
        }
        if found {
            self.reward_pending = true;
            "reward"
        } else {
            "tap"
        }
    }

    pub fn log_attempt(&mut self, counter: u64, ok: bool, manual: bool) {
        self.attempts.push_back((counter, self.last_hash, ok, manual));
        while self.attempts.len() > 12 {
            self.attempts.pop_front();
        }
    }

    // ---- Hashcash ------------------------------------------------------
    pub fn mail_bits(&self) -> u32 {
        if self.s.replay_done {
            MAIL_HARD_BITS
        } else {
            MAIL_EASY_BITS
        }
    }
    pub fn mail_recipient(&self) -> &'static str {
        MAIL_RECIPIENTS[self.s.mail_to % MAIL_RECIPIENTS.len()]
    }
    pub fn mail_prefix(&self) -> String {
        format!("1:{}:970328:{}::{:x}:", self.mail_bits(), self.mail_recipient(), self.s.mail_salt)
    }
    fn deliver_mail(&mut self, now: i64, manual: bool) {
        self.s.emails_total += 1;
        if self.mail_bits() >= MAIL_HARD_BITS {
            self.s.mail_hard += 1;
        } else {
            self.s.mail_easy += 1;
        }
        let stamp = format!("{}{}", self.mail_prefix(), self.s.mail_counter);
        self.fx.push(Fx::new(FxKind::Stamp { stamp, manual }, now, 1700));
        self.s.mail_to += 1;
        self.s.mail_counter = 0;
        self.s.mail_salt = (self.s.mail_salt.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)) % 0xFFFFFF;
        self.check_achievements(now);
    }
    /// Automatic attempts from the stamper (mail) or workshop miner (chain).
    fn auto_stamps(&mut self, n: u64, now: i64, quiet: bool) -> u64 {
        let mut left = n;
        let mut found = 0;
        // 1997 stamps are SHA-1, as Hashcash was; everything after is Bitcoin's double SHA-256.
        self.core.set_rounds(if self.kind() == Kind::Mail { 0 } else { 2 });
        if self.kind() == Kind::Mail && quiet && left >= 64 {
            // Offline ticks split long absences into small batches. Sample the
            // larger ones; tiny batches still hash to avoid Poisson clamp bias.
            let k = self.core.sample_successes(left as f64, self.mail_bits());
            for _ in 0..k {
                self.s.emails_total += 1;
                if self.mail_bits() >= MAIL_HARD_BITS { self.s.mail_hard += 1 } else { self.s.mail_easy += 1 }
                self.s.mail_to += 1;
            }
            self.s.mail_counter = 0;
            self.s.mail_salt = (self.s.mail_salt * 31 + 7) % 0xFFFFFF;
            return k;
        }
        if self.kind() == Kind::Chain && !self.s.tampered && self.chain_valid() >= CHAIN_MAX {
            // The workshop chain is complete; the miner rests.
            return 0;
        }
        while left > 0 {
            let batch = left.min(50_000) as u32;
            match self.kind() {
                Kind::Mail => {
                    let prefix = self.mail_prefix();
                    let (hit, hash) = self.core.grind(prefix.as_bytes(), self.s.mail_counter, batch, self.mail_bits());
                    match hit {
                        Some(i) => {
                            self.s.mail_counter += u64::from(i);
                            self.last_hash = hash;
                            self.last_hash_ok = true;
                            self.last_hash_at = now;
                            if !quiet {
                                self.log_attempt(self.s.mail_counter, true, false);
                            }
                            left -= u64::from(i) + 1;
                            found += 1;
                            if quiet {
                                self.s.emails_total += 1;
                                if self.mail_bits() >= MAIL_HARD_BITS { self.s.mail_hard += 1 } else { self.s.mail_easy += 1 }
                                self.s.mail_to += 1;
                                self.s.mail_counter = 0;
                                self.s.mail_salt = (self.s.mail_salt * 31 + 7) % 0xFFFFFF;
                            } else {
                                self.deliver_mail(now, false);
                            }
                        }
                        None => {
                            self.s.mail_counter += u64::from(batch);
                            if !quiet {
                                self.last_hash = hash;
                                self.last_hash_ok = false;
                                self.last_hash_at = now;
                                self.log_attempt(self.s.mail_counter - 1, false, false);
                            }
                            left -= u64::from(batch);
                        }
                    }
                }
                Kind::Chain => {
                    if !self.s.tampered && self.chain_valid() >= CHAIN_MAX {
                        break;
                    }
                    let (prefix, _) = self.chain_candidate();
                    let (hit, hash) = self.core.grind(prefix.as_bytes(), self.s.chain_nonce, batch, CHAIN_BITS);
                    match hit {
                        Some(i) => {
                            let nonce = self.s.chain_nonce + u64::from(i);
                            left -= u64::from(i) + 1;
                            found += 1;
                            self.chain_found(nonce, hash, now, false);
                            self.s.chain_nonce = 0;
                        }
                        None => {
                            self.s.chain_nonce += u64::from(batch);
                            self.last_hash = hash;
                            self.last_hash_ok = false;
                            if !quiet {
                                self.last_hash_at = now;
                                self.log_attempt(self.s.chain_nonce - 1, false, false);
                            }
                            left -= u64::from(batch);
                        }
                    }
                }
                _ => break,
            }
        }
        found
    }

    // ---- Workshop chain -----------------------------------------------
    pub fn chain_prev(&self, i: usize) -> String {
        if i == 0 {
            GENESIS_PREFIX.to_string()
        } else {
            self.s.chain.get(i - 1).map(|b| b.hash[..16.min(b.hash.len())].to_string()).unwrap_or_else(|| GENESIS_PREFIX.to_string())
        }
    }
    /// Your own reward transaction: it makes your block different from
    /// every other miner's, exactly as a coinbase does in Bitcoin.
    pub fn coinbase(&self) -> String {
        format!("coinbase>{:04x}:50", (self.s.started_at as u64) % 0xFFFF)
    }
    /// Digest of the block's transactions (a one-level stand-in for the
    /// Merkle root).
    pub fn tx_root(&self, data: &str) -> String {
        sim::hex(&atlas_core::sha256d(format!("{}\n{}", self.coinbase(), data).as_bytes()))[..16].to_string()
    }
    pub fn block_time(&self, i: usize) -> u64 {
        1_231_006_505 + (i as u64 + 1) * 600
    }
    /// Header without the nonce: previous hash | transaction root | time |.
    pub fn block_prefix(&self, i: usize, data: &str) -> String {
        format!("{}|{}|{}|", self.chain_prev(i), self.tx_root(data), self.block_time(i))
    }
    /// The previous hash this block carries inside it (what it was mined
    /// with), which may no longer be the hash of the block before it.
    pub fn chain_stored_prev(&self, i: usize) -> String {
        match self.s.chain.get(i) {
            Some(b) if !b.prev.is_empty() => b.prev.clone(),
            _ => self.chain_prev(i),
        }
    }
    /// Whether the chapter is at the point where block 2 can be tampered with.
    pub fn can_tamper(&self) -> bool {
        self.kind() == Kind::Chain && !self.s.tampered && !self.s.tamper_done && self.chain_valid() >= 6
    }
    pub fn block_valid(&self, i: usize) -> bool {
        let Some(b) = self.s.chain.get(i) else { return false };
        let prefix = self.block_prefix(i, &b.data);
        let full = format!("{prefix}{}", b.nonce);
        let h = atlas_core::sha256d(full.as_bytes());
        sim::hex(&h) == b.hash && sim::leading_zero_bits(&h) >= CHAIN_BITS
    }
    /// Number of blocks from the start that are valid and properly linked.
    pub fn chain_valid(&self) -> u32 {
        let mut n = 0;
        for i in 0..self.s.chain.len() {
            if !self.block_valid(i) {
                break;
            }
            n += 1;
        }
        n
    }
    /// The block being mined: the first invalid block or a new one.
    /// The workshop row shows five entries of: genesis, your blocks and the
    /// empty slot. Returns (first entry shown, last possible first entry).
    pub fn chain_window(&self) -> (usize, usize) {
        let total = self.s.chain.len() + 2;
        let max_start = total.saturating_sub(5);
        // Keep the block being mined in view, with one block after it; when
        // it is time to tamper, the block to tamper with.
        let focus = if self.can_tamper() { 2 } else { self.chain_valid() as usize + 1 };
        let follow = focus.saturating_sub(3).min(max_start);
        // Where the player moved it, until a block is found and the work moves on.
        let view = self.chain_view.filter(|_| self.chain_view_valid == self.chain_valid());
        (view.unwrap_or(follow).min(max_start), max_start)
    }
    /// A finger sliding along the strip of the lab or of mainnet: dragging it
    /// to the right brings older blocks into view.
    pub fn race_slide(&mut self, dx: f32, done: bool) -> bool {
        if !matches!(self.kind(), Kind::Lab | Kind::Main) {
            return false;
        }
        let max = (self.s.recent.len() + self.race_extra).saturating_sub(RACE_SHOWN);
        self.race_view = self.race_view.min(max);
        self.race_drag += dx;
        let mut moved = false;
        // Whole blocks first; on letting go, more than half a block counts.
        loop {
            let need = if done { RACE_STEP / 2.0 } else { RACE_STEP };
            if self.race_drag.abs() < need.max(1.0) || (done && self.race_drag.abs() < RACE_STEP && self.race_drag.abs() <= RACE_STEP / 2.0) {
                break;
            }
            let back = self.race_drag > 0.0;
            if (back && self.race_view >= max) || (!back && self.race_view == 0) {
                // The end of what is kept: the finger pulls no further.
                self.race_drag = self.race_drag.clamp(-RACE_STEP * 0.25, RACE_STEP * 0.25);
                break;
            }
            self.race_view = if back { self.race_view + 1 } else { self.race_view - 1 };
            let spent = RACE_STEP.min(self.race_drag.abs());
            self.race_drag -= spent * self.race_drag.signum();
            moved = true;
        }
        if done {
            self.race_drag = 0.0;
        }
        moved
    }
    /// Where to draw that strip right now, in blocks back from the newest.
    pub fn race_glide(&mut self, now: i64) -> f32 {
        let max = (self.s.recent.len() + self.race_extra).saturating_sub(RACE_SHOWN);
        self.race_view = self.race_view.min(max);
        let target = (self.race_view as f32 + self.race_drag / RACE_STEP).clamp(-0.25, max as f32 + 0.25);
        let dt = (now - self.race_pos_at).clamp(0, 100) as f32;
        self.race_pos_at = now;
        if self.p.reduced {
            self.race_pos = target;
        } else {
            let tau = if self.race_drag != 0.0 { 22.0 } else { 70.0 };
            self.race_pos += (target - self.race_pos) * (1.0 - (-dt / tau).exp());
            if (target - self.race_pos).abs() < 0.003 {
                self.race_pos = target;
            }
        }
        self.race_pos
    }
    /// Where to draw the workshop row right now, in blocks from the genesis.
    /// It eases towards its target a little every frame, and follows a
    /// dragging finger one to one.
    pub fn chain_glide(&mut self, now: i64) -> f32 {
        let (start, max_start) = self.chain_window();
        let target = (start as f32 - self.chain_drag / CHAIN_STEP).clamp(-0.25, max_start as f32 + 0.25);
        let dt = (now - self.chain_pos_at).clamp(0, 100) as f32;
        self.chain_pos_at = now;
        if self.chain_pos < -0.5 || self.p.reduced {
            self.chain_pos = target;
        } else {
            // Under the finger it keeps up almost at once; on its own it
            // takes about a fifth of a second to settle.
            let tau = if self.chain_drag != 0.0 { 22.0 } else { 70.0 };
            self.chain_pos += (target - self.chain_pos) * (1.0 - (-dt / tau).exp());
            if (target - self.chain_pos).abs() < 0.003 {
                self.chain_pos = target;
            }
        }
        self.chain_pos
    }
    /// The last era whose sources can be read: as far as the campaign got.
    pub fn src_reach(&self) -> usize {
        if self.s.done { ERAS.len() - 1 } else { self.campaign_era().max(self.s.era).min(ERAS.len() - 1) }
    }
    /// Open the Sources pages on one era, without gliding there.
    pub fn src_open(&mut self, era: usize) {
        self.src_view = era.min(self.src_reach());
        self.src_pos = self.src_view as f32;
        self.src_drag = 0.0;
    }
    /// Turn to another era's page. Returns whether there was one.
    pub fn src_go(&mut self, era: i64) -> bool {
        let next = era.clamp(0, self.src_reach() as i64) as usize;
        let moved = next != self.src_view;
        self.src_view = next;
        moved
    }
    /// A finger sliding over the Sources pages: to the left brings the next
    /// era. The page follows the finger and turns when it is let go more
    /// than a fifth of the way across.
    pub fn src_slide(&mut self, dx: f32, done: bool) -> bool {
        const PAGE: f32 = crate::draw::W;
        self.src_drag += dx;
        let reach = self.src_reach();
        // Nothing beyond the first and the last page: the finger pulls little.
        if (self.src_drag > 0.0 && self.src_view == 0) || (self.src_drag < 0.0 && self.src_view >= reach) {
            self.src_drag = self.src_drag.clamp(-PAGE * 0.12, PAGE * 0.12);
        }
        self.src_drag = self.src_drag.clamp(-PAGE, PAGE);
        if !done {
            return false;
        }
        let d = self.src_drag;
        self.src_drag = 0.0;
        if d.abs() > PAGE * 0.2 {
            let moved = self.src_go(self.src_view as i64 + if d < 0.0 { 1 } else { -1 });
            if moved {
                self.scroll = 0.0;
            }
            return moved;
        }
        false
    }
    /// Where to draw the Sources pages right now, in eras.
    pub fn src_glide(&mut self, now: i64) -> f32 {
        let reach = self.src_reach();
        self.src_view = self.src_view.min(reach);
        let target = self.src_view as f32 - self.src_drag / crate::draw::W;
        let dt = (now - self.src_pos_at).clamp(0, 100) as f32;
        self.src_pos_at = now;
        if self.p.reduced {
            self.src_pos = target;
        } else {
            let tau = if self.src_drag != 0.0 { 18.0 } else { 80.0 };
            self.src_pos += (target - self.src_pos) * (1.0 - (-dt / tau).exp());
            if (target - self.src_pos).abs() < 0.002 {
                self.src_pos = target;
            }
        }
        self.src_pos
    }
    /// Look one block back (-1) or forward (+1) in the workshop row.
    pub fn chain_scroll(&mut self, d: i32) -> bool {
        let (start, max_start) = self.chain_window();
        let next = (start as i64 + d as i64).clamp(0, max_start as i64) as usize;
        if next == start {
            return false;
        }
        self.chain_view = Some(next);
        self.chain_view_valid = self.chain_valid();
        true
    }
    /// A finger sliding along the workshop row: dragging it to the right
    /// brings earlier blocks into view. Returns whether the row moved.
    pub fn chain_slide(&mut self, dx: f32, done: bool) -> bool {
        if self.kind() != Kind::Chain {
            return false;
        }
        // One block and its link: the row follows the finger exactly.
        const STEP: f32 = CHAIN_STEP;
        self.chain_drag += dx;
        let mut moved = false;
        while self.chain_drag.abs() >= STEP {
            let dir = if self.chain_drag > 0.0 { -1 } else { 1 };
            if !self.chain_scroll(dir) {
                // The end of the chain: the finger pulls no further.
                self.chain_drag = self.chain_drag.clamp(-STEP * 0.25, STEP * 0.25);
                break;
            }
            self.chain_drag -= STEP * self.chain_drag.signum();
            moved = true;
        }
        if done {
            // Let go more than half way to the next block: finish the step.
            if self.chain_drag.abs() > STEP / 2.0 {
                moved |= self.chain_scroll(if self.chain_drag > 0.0 { -1 } else { 1 });
            }
            self.chain_drag = 0.0;
        }
        moved
    }
    pub fn chain_candidate(&self) -> (String, usize) {
        let i = self.chain_valid() as usize;
        let data = self.s.chain.get(i).map(|b| b.data.clone()).unwrap_or_else(|| chain_tx(i).to_string());
        (self.block_prefix(i, &data), i)
    }
    fn chain_found(&mut self, nonce: u64, hash: [u8; 32], now: i64, manual: bool) {
        let (_, i) = self.chain_candidate();
        let data = self.s.chain.get(i).map(|b| b.data.clone()).unwrap_or_else(|| chain_tx(i).to_string());
        let block = ToyBlock { data, nonce, hash: sim::hex(&hash), at: now, prev: self.chain_prev(i) };
        if i < self.s.chain.len() {
            self.s.chain[i] = block;
        } else {
            self.s.chain.push(block);
        }
        self.last_hash = hash;
        self.last_hash_ok = true;
        self.last_hash_at = now;
        let valid = self.chain_valid();
        self.s.chain_best = self.s.chain_best.max(valid);
        if self.s.tampered && valid as usize >= self.s.chain.len() {
            self.s.tampered = false;
            self.s.tamper_done = true;
            self.toast(self.t("Cadena reparada: rehiciste el trabajo.", "Chain repaired: you redid the work."), now, 1);
        }
        self.fx.push(Fx::new(FxKind::ChainLink { index: i, manual }, now, 1400));
        self.check_achievements(now);
    }
    pub fn tamper(&mut self, now: i64) -> bool {
        if self.kind() != Kind::Chain || self.s.tampered || self.s.tamper_done || self.chain_valid() < 6 {
            return false;
        }
        if let Some(b) = self.s.chain.get_mut(1) {
            b.data = TAMPER_TX.to_string();
        }
        self.s.tampered = true;
        self.s.chain_nonce = 0;
        // Back to block 2: that is where the work starts again.
        self.chain_view = None;
        self.fx.push(Fx::new(FxKind::Shake, now, 500));
        self.toast(self.t("Pago revertido en el bloque 2: los enlaces posteriores ya no cuadran.", "Payment reversed in block 2: every later link is now broken."), now, 2);
        true
    }

    // ---- Replay puzzle -------------------------------------------------
    pub fn replay_answer(&mut self, choice: u8, now: i64) -> bool {
        if self.kind() != Kind::Mail || self.s.replay_done || !self.has("stamper") {
            return false;
        }
        if choice == 2 {
            self.s.replay_done = true;
            self.replay_note = 0;
            self.s.mail_counter = 0;
            self.toast(self.t("Correcto. Además, el filtro sube a 8 bits cero.", "Correct. The filter also rises to 8 zero bits."), now, 1);
            self.fx.push(Fx::new(FxKind::Shake, now, 300));
            true
        } else {
            self.replay_note = choice + 1;
            false
        }
    }

    // -------------------------------------------------------------------
    // Achievements
    // -------------------------------------------------------------------
    pub fn ach_progress(&mut self, a: &AchDef) -> (f64, f64) {
        if let Ach::FirstTx = a.kind {
            let first = first_mainnet_era();
            let v = if self.s.seen_170 || self.s.era > first {
                170.0
            } else if self.s.era == first {
                (self.core.height() as f64).min(170.0)
            } else {
                0.0
            };
            return (v, 170.0);
        }
        let s = &self.s;
        match a.kind {
            Ach::Emails(n) => (s.emails_total as f64, n as f64),
            Ach::ManualHashes(n) => (s.manual_hashes as f64, n as f64),
            Ach::ChainLen(n) => (s.chain_best as f64, n as f64),
            Ach::Tamper => (s.tamper_done as u8 as f64, 1.0),
            Ach::Retargets(n) => (s.retargets as f64, n as f64),
            Ach::FirstBlock => (s.total_own.min(1) as f64, 1.0),
            Ach::TotalBlocks(n) => (s.total_own as f64, n as f64),
            Ach::Wallet(x) => (btc(s.wallet), x),
            Ach::Speed(x) => ((s.speeds.iter().copied().max().unwrap_or(1) >= x) as u8 as f64, 1.0),
            Ach::Share(x) => (s.best_share, x),
            Ach::Halvings(n) => (s.halvings as f64, n as f64),
            Ach::Stale(n) => (s.total_stale as f64, n as f64),
            Ach::Fees(x) => (btc(s.total_fees), x),
            Ach::LockIn => (s.era_lockin as u8 as f64 + (s.era > era_index("taproot").unwrap_or(usize::MAX - 1)) as u8 as f64, 1.0),
            Ach::Era(e) => {
                if e == usize::MAX {
                    (s.done as u8 as f64, 1.0)
                } else {
                    ((s.era >= e) as u8 as f64, 1.0)
                }
            }
            Ach::Research(n) => (s.research.len() as f64, n as f64),
            Ach::Combo(n) => (s.best_combo as f64, n as f64),
            Ach::Quiz(n) => (s.quiz.len() as f64, n as f64),
            Ach::FirstTx => (0.0, 1.0),
            Ach::Milestone(id) => ((s.ms_done.iter().any(|x| x == id) || s.ms_queue.iter().any(|x| x == id)) as u8 as f64, 1.0),
            Ach::MsBonus(n) => (s.ms_bonus.len() as f64, n as f64),
            Ach::Attacks(n) => (s.attacks_won as f64, n as f64),
            Ach::Sats(n) => (s.sat_counts.iter().sum::<u64>() as f64, n as f64),
            Ach::SatCategory(category, n) => (s.sat_counts.get(category).copied().unwrap_or(0) as f64, n as f64),
            Ach::AttackDid(id) => (s.attack_flags.iter().any(|x| x == id) as u8 as f64, 1.0),
            Ach::Retired(n) => (s.retired.len() as f64, n as f64),
            Ach::PoolPays(n) => ((s.total_pool > 0) as u8 as f64 * n as f64, n as f64),
            Ach::Restarts(n) => (s.restarts as f64, n as f64),
            Ach::Outages(n) => (s.outages as f64, n as f64),
            Ach::NetOutages(n) => (s.net_outages as f64, n as f64),
            Ach::Popular(n) => (self.popular() as f64, n as f64),
            Ach::Floor => (s.floor_seen as u8 as f64, 1.0),
            Ach::BlocksViewed(n) => (s.blocks_viewed as f64, n as f64),
            Ach::Code(n) => (crate::ui_code::completed(self) as f64, n as f64),
            Ach::Voices(n) => (s.voices.len() as f64, n as f64),
            Ach::Did(id) => (s.research.iter().any(|r| r == id) as u8 as f64, 1.0),
            Ach::SoloAmongPools(n) => (s.solo_among_pools as f64, n as f64),
            Ach::StakesEnded(n) => (s.stakes_ended as f64, n as f64),
            Ach::Site(n) => (s.power as f64, n as f64),
            Ach::MsSeen(n) => ((s.ms_done.len() + s.ms_queue.iter().filter(|q| !s.ms_done.contains(q)).count()) as f64, n as f64),
        }
    }
    pub fn check_achievements(&mut self, now: i64) {
        for a in ACHIEVEMENTS {
            if self.s.achievements.iter().any(|x| x == a.id) {
                continue;
            }
            let (v, n) = self.ach_progress(a);
            if v >= n {
                self.s.achievements.push(a.id.to_string());
                let mut title = a.title.get(self.en()).to_string();
                if let Some(p) = crate::perks::perk_for(a.id) {
                    title = format!("{title} · {}", p.text.get(self.en()));
                }
                self.fx.push(Fx::new(FxKind::Achievement { title }, now, 3600));
            }
        }
    }
}

/// Other miners stop growing once they reach the hash rate history had at
/// the era's final height (plus a margin), so a slow era never becomes
/// impossible.
/// Extra income a merged-mined chain gives at a Bitcoin height.
pub fn merged_rate(m: &MergedDef, height: u64) -> f64 {
    if height < m.start {
        0.0
    } else {
        m.peak * 0.5f64.powf((height - m.start) as f64 / m.half_life)
    }
}

pub fn nice_round(x: f64) -> u64 {
    if x <= 1.0 {
        return 1;
    }
    let p = 10f64.powf(x.log10().floor());
    let m = x / p;
    let k = if m >= 5.0 { 5.0 } else if m >= 2.0 { 2.0 } else { 1.0 };
    (k * p).round() as u64
}

pub fn era_network_cap(e: &EraDef) -> f64 {
    let end = era_end_height(e).unwrap_or(e.height + 140_000);
    let years = (end.saturating_sub(e.height)) as f64 * MAIN_TARGET_S / (365.25 * 86_400.0);
    e.net_hs * e.growth_year.max(1.0).powf(years) * 1.3
}

pub fn fmt_btc(sat: u64, en: bool) -> String {
    let v = btc(sat);
    let s = if v >= 1000.0 {
        format!("{:.0}", v)
    } else if v >= 10.0 {
        format!("{:.2}", v)
    } else if v >= 0.01 {
        format!("{:.4}", v)
    } else {
        format!("{:.8}", v)
    };
    let s = group(&s, en);
    format!("{s} BTC")
}
/// Amount paid by a found block: two decimals, or three when the third one
/// is not zero (50.00, 12.50, 3.125, 50.004). Tiny amounts keep full detail.
pub fn fmt_reward(sat: u64, en: bool) -> String {
    if sat < 1_000_000 {
        return fmt_btc(sat, en);
    }
    let milli = (sat + 50_000) / 100_000; // thousandths of a BTC, rounded
    let s = if milli % 10 == 0 { format!("{}.{:02}", milli / 1000, milli % 1000 / 10) } else { format!("{}.{:03}", milli / 1000, milli % 1000) };
    format!("{} BTC", group(&s, en))
}
fn group(s: &str, en: bool) -> String {
    let (int, frac) = match s.find('.') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    };
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            out.push(if en { ',' } else { '.' });
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push(if en { '.' } else { ',' });
        out.push_str(frac);
    }
    out
}
pub fn fmt_int(n: u64, en: bool) -> String {
    group(&n.to_string(), en)
}
pub fn fmt_rate(hs: f64) -> String {
    let units = [(1e21, "ZH/s"), (1e18, "EH/s"), (1e15, "PH/s"), (1e12, "TH/s"), (1e9, "GH/s"), (1e6, "MH/s"), (1e3, "kH/s")];
    for (n, u) in units {
        if hs >= n {
            return format!("{:.2} {u}", hs / n);
        }
    }
    format!("{:.0} H/s", hs)
}
pub fn fmt_big(x: f64) -> String {
    let units = [(1e18, "E"), (1e15, "P"), (1e12, "T"), (1e9, "G"), (1e6, "M"), (1e3, "k")];
    for (n, u) in units {
        if x >= n {
            return format!("{:.2}{u}", x / n);
        }
    }
    if x >= 10.0 {
        format!("{:.0}", x)
    } else {
        format!("{:.2}", x)
    }
}
pub fn fmt_watts(w: f64) -> String {
    if w >= 1e9 {
        format!("{:.2} GW", w / 1e9)
    } else if w >= 1e6 {
        format!("{:.1} MW", w / 1e6)
    } else if w >= 1e3 {
        format!("{:.1} kW", w / 1e3)
    } else {
        format!("{:.0} W", w)
    }
}
pub fn fmt_duration(s: f64, en: bool) -> String {
    let s = s.max(0.0);
    if s < 60.0 {
        format!("{:.0} s", s)
    } else if s < 3600.0 {
        format!("{:.0} min", s / 60.0)
    } else if s < 86_400.0 {
        format!("{:.1} h", s / 3600.0)
    } else {
        format!("{:.1} {}", s / 86_400.0, if en { "days" } else { "días" })
    }
}
