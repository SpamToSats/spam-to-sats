//! Bitcoin staking as Babylon does it, with its real parameters: coins are
//! locked in a script of your own on the Bitcoin chain, they earn little
//! (nothing at all at first), and getting them back takes days.
//!
//! Sources: Babylon's parameter files (github.com/babylonlabs-io/networks,
//! bbn-1/parameters), its staking-script specification, the parameters a
//! public Babylon Genesis node reports, and mempool.space for the blocks.

use crate::data::*;
use crate::game::*;

/// Staking opened at this Bitcoin block (22 Aug 2024). The first 1,000 BTC
/// were taken in six blocks.
pub const STAKE_OPEN: u64 = 857_910;
/// From here on (the Babylon Genesis chain, April 2025) staking pays
/// something: before it, only "points with no monetary value".
pub const STAKE_PAYS_FROM: u64 = 893_362;
/// The least that can be staked: 0.005 BTC.
pub const STAKE_MIN: u64 = 500_000;
/// A stake lasts a fixed 64,000 blocks (about 15 months), then it is free.
pub const STAKE_BLOCKS: u64 = 64_000;
/// Asking for the coins earlier means waiting this many blocks: 1,008
/// (about 7 days), or 301 (about 50 hours) for stakes made from block
/// 905,634 on.
pub const UNBOND_BLOCKS_OLD: u64 = 1_008;
pub const UNBOND_BLOCKS_NEW: u64 = 301;
pub const UNBOND_NEW_FROM: u64 = 905_634;
/// The unbonding transaction pays a fixed miner fee: 32,000 satoshis, or
/// 9,600 from block 893,362 on.
pub const UNBOND_FEE_OLD: u64 = 32_000;
pub const UNBOND_FEE_NEW: u64 = 9_600;
/// Yearly yield for staked bitcoin, paid in the BABY token and not in
/// bitcoin: "up to 1 % APR" was advertised in June 2025; Babylon's own
/// figure in December 2026 was 0.35 %.
pub const STAKE_APR_2025: f64 = 0.01;
pub const STAKE_APR_2026: f64 = 0.0035;
pub const STAKE_APR_2026_FROM: u64 = 921_312;
/// The 1 % was only the opening figure. Between it and the 0.35 % of late
/// 2026 the game uses a middle step from block 905,634 (July 2025) on;
/// that step is the game's own interpolation, not a published number.
pub const STAKE_APR_MID: f64 = 0.005;
pub const STAKE_APR_MID_FROM: u64 = 905_634;
/// If the validator you delegated to signs two conflicting blocks, this
/// part of the stake is burned. It has not happened on mainnet so far, and
/// the game does not roll dice for it.
pub const SLASH_RATE: f64 = 0.001;

impl Game {
    /// Staking has been researched and already exists at this height.
    pub fn stake_open(&mut self) -> bool {
        self.kind() == Kind::Main && self.effects().any(|e| *e == Effect::Staking) && self.core.height() >= STAKE_OPEN
    }
    pub fn stake_researched(&self) -> bool {
        self.effects().any(|e| *e == Effect::Staking)
    }
    /// Yearly yield right now (zero during the points-only months).
    pub fn stake_apr(&mut self) -> f64 {
        let h = self.core.height();
        if h < STAKE_PAYS_FROM {
            0.0
        } else if h < STAKE_APR_MID_FROM {
            STAKE_APR_2025
        } else if h < STAKE_APR_2026_FROM {
            STAKE_APR_MID
        } else {
            STAKE_APR_2026
        }
    }
    /// Blocks an early withdrawal takes for the current stake, and its fee.
    pub fn unbond_terms(&mut self) -> (u64, u64) {
        let blocks = if self.s.stake_at >= UNBOND_NEW_FROM { UNBOND_BLOCKS_NEW } else { UNBOND_BLOCKS_OLD };
        let fee = if self.core.height() >= STAKE_PAYS_FROM { UNBOND_FEE_NEW } else { UNBOND_FEE_OLD };
        (blocks, fee)
    }
    /// Lock this fraction of the wallet. One stake at a time: adding to it
    /// starts its 64,000 blocks again, as a new staking transaction would.
    pub fn stake_add(&mut self, fraction: f64, now: i64) -> bool {
        if !self.stake_open() || self.s.unbond > 0 {
            return false;
        }
        let amount = (self.s.wallet as f64 * fraction) as u64;
        if amount < STAKE_MIN || amount > self.s.wallet {
            return false;
        }
        self.s.wallet -= amount;
        self.s.stake += amount;
        self.s.stake_at = self.core.height();
        self.save(now);
        true
    }
    /// Ask for the coins back before the 64,000 blocks are over.
    pub fn stake_unbond(&mut self, now: i64) -> bool {
        if self.s.stake == 0 || self.s.unbond > 0 {
            return false;
        }
        let (blocks, fee) = self.unbond_terms();
        self.s.unbond = self.s.stake.saturating_sub(fee);
        self.s.unbond_at = self.core.height() + blocks;
        self.s.stake = 0;
        self.save(now);
        true
    }
    /// Blocks left until the coins being unbonded are back.
    pub fn unbond_left(&mut self) -> u64 {
        self.s.unbond_at.saturating_sub(self.core.height())
    }
    /// Blocks left until the stake ends by itself.
    pub fn stake_left(&mut self) -> u64 {
        (self.s.stake_at + STAKE_BLOCKS).saturating_sub(self.core.height())
    }
    /// What `sim_dt` simulated seconds do to the stake: a trickle of BABY
    /// (handled like any other coin that is not bitcoin: sold, or left in
    /// the bag losing value), and coins coming back when their wait ends.
    pub fn stake_step(&mut self, sim_dt: f64, now: i64) {
        if self.s.stake == 0 && self.s.unbond == 0 {
            return;
        }
        let h = self.core.height();
        if self.s.stake > 0 {
            let apr = self.stake_apr();
            if apr > 0.0 {
                let v = self.s.stake as f64 * apr * sim_dt / (365.25 * 86_400.0);
                self.s.stake_earned += v;
                self.merged_release(v);
            } else {
                // Phase 1: 3,125 points per Bitcoin block, shared by all.
                self.s.stake_points += sim_dt / MAIN_TARGET_S;
            }
            if h >= self.s.stake_at + STAKE_BLOCKS {
                // The timelock is over: the coins are yours again.
                let back = self.s.stake;
                self.s.stake = 0;
                self.s.wallet += back;
                self.s.stakes_ended += 1;
                let msg = self.t("Tu staking ha cumplido sus 64.000 bloques: las monedas vuelven a tu cartera.", "Your stake has done its 64,000 blocks: the coins are back in your wallet.");
                self.feed_push(msg, now, 1);
            }
        }
        if self.s.unbond > 0 && h >= self.s.unbond_at {
            let back = self.s.unbond;
            self.s.unbond = 0;
            self.s.wallet += back;
            self.s.stakes_ended += 1;
            let msg = self.t("La retirada del staking ha terminado: las monedas vuelven a tu cartera.", "Unbonding is over: the coins are back in your wallet.");
            self.feed_push(msg.clone(), now, 1);
            self.toast(msg, now, 0);
        }
    }
}
