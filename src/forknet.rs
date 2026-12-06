//! A very small Bitcoin network, simulated event by event, to show where
//! stale blocks come from.
//!
//! Nothing here is scripted. There is no "chance of collision" anywhere in
//! this file: forks appear, and get resolved, only because of the three rules
//! every Bitcoin node follows.
//!
//! 1. **Every node mines on top of the best block it knows.** A node cannot
//!    build on a block it has not received yet.
//! 2. **A block takes time to travel.** Whoever finds a block knows it at
//!    once; everybody else learns of it `delay` seconds later.
//! 3. **The chain with the most work wins.** Here every block is equally
//!    hard, so that is simply the longest chain. Between two chains of the
//!    same length a node keeps the one it saw first.
//!
//! Put the three together and stale blocks follow by themselves:
//!
//! ```text
//!   t = 0.0 s   node 1 finds block A on top of #10   (A is #11)
//!   t = 0.3 s   node 2 has not heard of A yet. It is still mining on #10,
//!               and it finds block B.                 (B is also #11)
//!   t = 0.5 s   A reaches nodes 2 and 3. Node 3 moves to A. Node 2 already
//!               has a block at that height: it keeps its own, B.
//!   t = 0.8 s   B reaches nodes 1 and 3. Same height as A: both ignore it,
//!               but they keep it in case its branch grows.
//!   t = 2.1 s   node 3 finds C on top of A.           (C is #12)
//!   t = 2.6 s   C reaches node 2. A-C is longer than B, so node 2 switches
//!               branch (a "reorganisation"). B is now stale: real work, by
//!               an honest miner, that ends up in no chain and pays nothing.
//! ```
//!
//! The faster blocks come compared with `delay`, the more often step two
//! happens. That is the whole reason Bitcoin spaces its blocks ten minutes
//! apart: a block crosses the world in a second or so, so races are rare.
//!
//! Each node attempts a real SHA-256d hash of its current parent, miner ID
//! and nonce. Only a hash below the reduced target creates a block. Attempt
//! clocks run at four times the desired block rate: one hash in four passes,
//! so Poisson thinning preserves the original block timing and hash shares.
//! The device computes a few hashes per block, not the represented H/s.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

/// What became of a block.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Fate {
    /// Still in dispute: the nodes do not all agree on this height yet.
    Open,
    /// Every node has it in its chain. It is part of history.
    Kept,
    /// Another block took its place at that height. Its work is lost.
    Stale,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Block {
    pub id: u32,
    /// Winning double SHA-256 of (parent hash, miner, nonce).
    pub hash: [u8; 32],
    /// None for genesis and blocks loaded from the previous simulation.
    #[serde(default)]
    nonce: Option<u64>,
    /// Id of the block it builds on. Block 0 is the genesis block.
    pub parent: u32,
    pub height: u32,
    /// Which node found it.
    pub miner: u8,
    pub found_at: f64,
    pub fate: Fate,
}

/// A block on its way from the node that found it to another node.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flight {
    pub block: u32,
    pub from: u8,
    pub to: u8,
    pub sent: f64,
    pub arrives: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Node {
    /// The best block this node knows: the one it is mining on.
    pub tip: u32,
    /// Blocks this node has received and connected to its tree.
    known: Vec<u32>,
    /// Blocks that arrived before their parent. Real nodes call these
    /// orphans; they wait here until the parent shows up.
    waiting: Vec<u32>,
    /// Times this node had to abandon its branch for a longer one.
    pub reorgs: u32,
}

/// What happened during one call to [`Net::advance`].
#[derive(Clone, Debug, Default)]
pub struct Tick {
    pub found: u32,
    pub stale: u32,
    pub reorgs: u32,
    /// Blocks whose fate was decided, oldest first: (miner, was it stale).
    pub decided: Vec<(u8, bool)>,
}

/// The whole network can be saved and loaded: closing the game in the middle
/// of a fork leaves the fork exactly where it was.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Net {
    /// Simulated seconds since the network started.
    pub time: f64,
    /// Seconds a block needs to go from one node to another.
    pub delay: f64,
    pub nodes: Vec<Node>,
    pub blocks: HashMap<u32, Block>,
    pub flights: Vec<Flight>,
    /// Expected blocks per second, and the next hash attempt of each node.
    rate: Vec<f64>,
    next_find: Vec<f64>,
    /// Every node agrees on the chain up to this height.
    pub settled: u32,
    /// The agreed block at `settled`.
    pub settled_id: u32,
    pub found: u64,
    pub stale: u64,
    pub kept: u64,
    pub reorgs: u64,
    pub deepest_reorg: u32,
    /// The latest decided blocks, for drawing: (height, miner, stale).
    pub history: VecDeque<(u32, u8, bool)>,
    next_id: u32,
    seed: u64,
    #[serde(default)]
    nonce: u64,
    /// Old saves scheduled discoveries; new saves schedule hash attempts.
    #[serde(default)]
    pow_clock: bool,
    /// Nodes that keep what they find to themselves and ignore everyone
    /// else's blocks (somebody mining a chain in secret), and the blocks
    /// they are holding back, oldest first.
    #[serde(default)]
    hold: Vec<bool>,
    #[serde(default)]
    held: Vec<u32>,
}

/// "Never", as a time that can still be written to a save file.
const NEVER: f64 = 1.0e300;
/// How far below the settled height blocks are kept, for drawing only.
const KEEP: u32 = 24;

impl Net {
    /// Check the workshop's untrusted save before any indexing or chain walk.
    pub fn valid_save(&self, nodes: usize) -> bool {
        let finite_time = |t: f64| t.is_finite() && (0.0..=NEVER).contains(&t);
        if nodes == 0 || nodes > 256 || self.nodes.len() != nodes
            || self.rate.len() != nodes || self.next_find.len() != nodes
            || self.hold.len() > nodes || self.hold.iter().any(|held| *held) || !self.held.is_empty()
            || !finite_time(self.time) || self.time == NEVER || !finite_time(self.delay)
            || self.rate.iter().any(|r| !r.is_finite() || *r < 0.0)
            || self.next_find.iter().any(|t| !finite_time(*t) || *t < self.time)
            || self.seed == 0 || self.next_id == 0
            // Leave room for every event in one advance, including its counters.
            || self.next_id.checked_add(200_000).is_none()
            || self.found != u64::from(self.next_id - 1)
            || self.stale.checked_add(self.kept).is_none_or(|n| n > self.found)
            || self.reorgs > self.found * nodes as u64
            || u64::from(self.deepest_reorg) > self.found
        {
            return false;
        }
        let floor = self.settled.saturating_sub(KEEP);
        for (&id, b) in &self.blocks {
            if id != b.id || id >= self.next_id || b.height < floor
                || u64::from(b.height) > self.found || b.miner as usize >= nodes
                || !finite_time(b.found_at) || b.found_at > self.time
            {
                return false;
            }
            if id == 0 {
                if b.parent != 0 || b.height != 0 {
                    return false;
                }
            } else {
                // IDs and heights decrease towards the root: cycles cannot pass.
                if b.parent >= id || b.height == 0 {
                    return false;
                }
                if b.nonce.is_some() && !atlas_core::pow_valid(&b.hash) {
                    return false;
                }
                match self.blocks.get(&b.parent) {
                    Some(parent) if parent.height.checked_add(1) == Some(b.height) => {
                        if let Some(nonce) = b.nonce {
                            if atlas_core::pow_hash(&parent.hash, b.miner as u64, nonce) != b.hash {
                                return false;
                            }
                        }
                    }
                    // Pruning legitimately removes parents below the retained floor.
                    None if floor > 0 && b.height == floor => {}
                    _ => return false,
                }
            }
        }
        if !self.blocks.get(&self.settled_id).is_some_and(|b| b.height == self.settled) {
            return false;
        }
        for n in &self.nodes {
            if !self.blocks.contains_key(&n.tip) || !n.known.contains(&n.tip)
                || n.known.iter().chain(&n.waiting).any(|id| !self.blocks.contains_key(id))
                || u64::from(n.reorgs) > self.found || self.height(n.tip) < self.settled
                || self.ancestor(n.tip, self.settled) != self.settled_id
            {
                return false;
            }
        }
        self.flights.iter().all(|f| {
            self.blocks.contains_key(&f.block) && (f.from as usize) < nodes && (f.to as usize) < nodes
                && f.from != f.to && finite_time(f.sent) && f.sent <= self.time
                && finite_time(f.arrives) && f.arrives >= self.time && f.arrives >= f.sent
        }) && self.history.iter().all(|(h, miner, _)| *h <= self.settled && (*miner as usize) < nodes)
    }

    pub fn new(nodes: usize, delay: f64, seed: u64) -> Net {
        let genesis = Block { id: 0, hash: atlas_core::sha256d(b"genesis"), nonce: None, parent: 0, height: 0, miner: 0, found_at: 0.0, fate: Fate::Kept };
        let mut blocks = HashMap::new();
        blocks.insert(0, genesis);
        Net {
            time: 0.0,
            delay,
            nodes: (0..nodes).map(|_| Node { tip: 0, known: vec![0], waiting: Vec::new(), reorgs: 0 }).collect(),
            blocks,
            flights: Vec::new(),
            rate: vec![0.0; nodes],
            next_find: vec![NEVER; nodes],
            settled: 0,
            settled_id: 0,
            found: 0,
            stale: 0,
            kept: 0,
            reorgs: 0,
            deepest_reorg: 0,
            history: VecDeque::new(),
            next_id: 1,
            seed: seed | 1,
            nonce: seed,
            pow_clock: true,
            hold: vec![false; nodes],
            held: Vec::new(),
        }
    }

    /// A number in (0, 1], from a small xorshift generator.
    fn uniform(&mut self) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        ((x >> 11) as f64 + 1.0) / (1u64 << 53) as f64
    }

    /// Seconds until the next reduced-difficulty hash attempt.
    fn wait(&mut self, rate: f64) -> f64 {
        if rate <= 0.0 {
            return NEVER;
        }
        (-self.uniform().ln()).max(f64::EPSILON) / (rate * atlas_core::POW_TRIALS_PER_BLOCK)
    }

    fn migrate_pow_clock(&mut self) {
        if !self.pow_clock {
            for at in &mut self.next_find {
                if *at < NEVER {
                    *at = self.time + (*at - self.time) / atlas_core::POW_TRIALS_PER_BLOCK;
                }
            }
            self.nonce = self.seed;
            self.pow_clock = true;
        }
    }

    fn set_node_rate(&mut self, m: usize, rate: f64) {
        let rate = if rate.is_finite() { rate.max(0.0) } else { 0.0 };
        if self.rate[m] == rate {
            return;
        }
        // Retain work towards the pending attempt when hash rate changes.
        let wait = if rate <= 0.0 {
            NEVER
        } else if self.rate[m] > 0.0 && self.next_find[m] < NEVER {
            (self.next_find[m] - self.time).max(0.0) * self.rate[m] / rate
        } else {
            self.wait(rate)
        };
        self.rate[m] = rate;
        self.next_find[m] = (self.time + wait).min(NEVER);
    }

    /// Share `total` expected blocks per second equally among the nodes.
    pub fn set_rate(&mut self, total: f64) {
        self.migrate_pow_clock();
        let each = total / self.nodes.len() as f64;
        for m in 0..self.nodes.len() {
            self.set_node_rate(m, each);
        }
    }

    /// Give each node its own pace, in expected blocks per second.
    pub fn set_rates(&mut self, rates: &[f64]) {
        self.migrate_pow_clock();
        for (m, rate) in rates.iter().take(self.nodes.len()).enumerate() {
            self.set_node_rate(m, *rate);
        }
    }
    /// From now on node `m` mines in secret: it tells nobody what it finds
    /// and pays no attention to anybody else's blocks.
    pub fn withhold(&mut self, m: usize) {
        if self.hold.len() < self.nodes.len() {
            self.hold.resize(self.nodes.len(), false);
        }
        self.hold[m] = true;
        self.flights.retain(|f| f.to as usize != m);
    }
    fn holding(&self, m: usize) -> bool {
        self.hold.get(m).copied().unwrap_or(false)
    }
    /// Node `m` publishes everything it kept to itself: its blocks set off
    /// for every other node, oldest first. Whether they take them is theirs
    /// to decide, by the usual rule: a longer chain, or nothing.
    pub fn release(&mut self, m: usize) {
        if !self.holding(m) {
            return;
        }
        self.hold[m] = false;
        let held = std::mem::take(&mut self.held);
        for (k, id) in held.into_iter().enumerate() {
            for to in 0..self.nodes.len() {
                if to != m {
                    // A hair apart, so that they land in order.
                    self.flights.push(Flight { block: id, from: m as u8, to: to as u8, sent: self.time, arrives: self.time + self.delay + k as f64 * 1e-6 });
                }
            }
        }
    }
    /// Whether the chain ending in `tip` contains block `id`.
    pub fn contains(&self, tip: u32, id: u32) -> bool {
        self.ancestor(tip, self.height(id)) == id
    }
    pub fn height(&self, id: u32) -> u32 {
        self.blocks.get(&id).map(|b| b.height).unwrap_or(0)
    }

    /// The ancestor of block `id` at height `h` (or `id` itself if it is not
    /// above `h`).
    pub fn ancestor(&self, mut id: u32, h: u32) -> u32 {
        while let Some(b) = self.blocks.get(&id) {
            if b.height <= h {
                break;
            }
            id = b.parent;
        }
        id
    }

    /// The interactive labs call this after earning a block with manual work.
    /// Bind that block to its parent with a valid reduced-difficulty proof.
    pub fn mine(&mut self, m: usize) -> u32 {
        self.migrate_pow_clock();
        loop {
            if let Some(id) = self.try_mine(m) {
                return id;
            }
        }
    }

    /// One actual attempt; a failed hash cannot create or publish a block.
    fn try_mine(&mut self, m: usize) -> Option<u32> {
        let parent = self.nodes[m].tip;
        let (parent_hash, height) = self.blocks.get(&parent).map(|b| (b.hash, b.height + 1)).unwrap_or(([0; 32], 1));
        let nonce = self.nonce;
        self.nonce = self.nonce.wrapping_add(1);
        let hash = atlas_core::pow_hash(&parent_hash, m as u64, nonce);
        if !atlas_core::pow_valid(&hash) {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let block = Block { id, hash, nonce: Some(nonce), parent, height, miner: m as u8, found_at: self.time, fate: Fate::Open };
        self.blocks.insert(id, block);
        self.found += 1;
        self.connect(m, id);
        if self.holding(m) {
            // Mined in secret: nobody hears of it until it is released.
            self.held.push(id);
            return Some(id);
        }
        for to in 0..self.nodes.len() {
            if to != m && !self.holding(to) {
                self.flights.push(Flight { block: id, from: m as u8, to: to as u8, sent: self.time, arrives: self.time + self.delay });
            }
        }
        Some(id)
    }

    /// A block reaches node `m`.
    fn receive(&mut self, m: usize, id: u32) -> u32 {
        if self.nodes[m].known.contains(&id) {
            return 0;
        }
        let Some(parent) = self.blocks.get(&id).map(|b| b.parent) else { return 0 };
        if !self.nodes[m].known.contains(&parent) {
            // Its parent has not arrived yet: it cannot be checked. Wait.
            self.nodes[m].waiting.push(id);
            return 0;
        }
        let mut depth = self.connect(m, id);
        // Blocks that were waiting for this one can now be connected too.
        loop {
            let ready = self.nodes[m].waiting.iter().position(|w| self.blocks.get(w).is_some_and(|b| self.nodes[m].known.contains(&b.parent)));
            let Some(k) = ready else { break };
            let child = self.nodes[m].waiting.remove(k);
            depth = depth.max(self.connect(m, child));
        }
        depth
    }

    /// Add a block to node `m`'s tree, and move its tip there if that makes
    /// a longer chain. Returns how many blocks of its old branch the node
    /// had to abandon (0 when the block simply extends its chain).
    fn connect(&mut self, m: usize, id: u32) -> u32 {
        self.nodes[m].known.push(id);
        let tip = self.nodes[m].tip;
        let (new_h, tip_h) = (self.height(id), self.height(tip));
        if new_h <= tip_h {
            // Not longer than what it has: first seen wins. Kept aside.
            return 0;
        }
        // Does the new block build on the node's current tip, or on another
        // branch? Walk the new chain down to the tip's height and compare.
        let mut depth = 0;
        if self.ancestor(id, tip_h) != tip {
            let (mut a, mut b) = (self.ancestor(id, tip_h), tip);
            while a != b {
                depth += 1;
                a = self.blocks.get(&a).map(|x| x.parent).unwrap_or(0);
                b = self.blocks.get(&b).map(|x| x.parent).unwrap_or(0);
            }
            self.nodes[m].reorgs += 1;
            self.reorgs += 1;
            self.deepest_reorg = self.deepest_reorg.max(depth);
        }
        self.nodes[m].tip = id;
        depth
    }

    /// Decide the fate of every height all nodes now agree on.
    fn settle(&mut self, tick: &mut Tick) {
        loop {
            let h = self.settled + 1;
            if self.nodes.iter().any(|n| self.height(n.tip) < h) {
                return;
            }
            let agreed = self.ancestor(self.nodes[0].tip, h);
            if self.nodes.iter().any(|n| self.ancestor(n.tip, h) != agreed) {
                return;
            }
            // A block still travelling, or waiting for its parent, could
            // still pull a node onto another branch. Only when everything
            // that exists builds on `agreed` is this height truly final.
            let pending = self.flights.iter().map(|f| f.block).chain(self.nodes.iter().flat_map(|n| n.waiting.iter().copied()));
            for id in pending {
                if self.height(id) >= h && self.ancestor(id, h) != agreed {
                    return;
                }
            }
            let mut at_h: Vec<(u32, u8, f64)> = self.blocks.values().filter(|b| b.height == h).map(|b| (b.id, b.miner, b.found_at)).collect();
            at_h.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
            for (id, miner, _) in at_h {
                let stale = id != agreed;
                if let Some(b) = self.blocks.get_mut(&id) {
                    b.fate = if stale { Fate::Stale } else { Fate::Kept };
                }
                if stale {
                    self.stale += 1;
                    tick.stale += 1;
                } else {
                    self.kept += 1;
                }
                tick.decided.push((miner, stale));
                self.history.push_back((h, miner, stale));
            }
            while self.history.len() > 64 {
                self.history.pop_front();
            }
            self.settled = h;
            self.settled_id = agreed;
            // Forget what is far behind: nobody will ask for it again.
            if h > KEEP {
                let floor = h - KEEP;
                self.blocks.retain(|_, b| b.height >= floor);
                let blocks = &self.blocks;
                for n in &mut self.nodes {
                    n.known.retain(|id| blocks.contains_key(id));
                }
            }
        }
    }

    /// Let `dt` seconds go by: blocks are found and blocks arrive, in the
    /// exact order in which they happen.
    pub fn advance(&mut self, dt: f64) -> Tick {
        self.migrate_pow_clock();
        let mut tick = Tick::default();
        let until = self.time + dt.max(0.0);
        for _ in 0..200_000 {
            // Deliveries can change the parent before the next hash attempt.
            let (finder, find_at) = self.next_find.iter().copied().enumerate().fold((0, f64::INFINITY), |best, (m, t)| if t < best.1 { (m, t) } else { best });
            let landing = self.flights.iter().enumerate().fold((usize::MAX, f64::INFINITY), |best, (k, f)| if f.arrives < best.1 { (k, f.arrives) } else { best });
            let next = find_at.min(landing.1);
            if next > until {
                break;
            }
            self.time = next;
            if landing.1 <= find_at {
                let f = self.flights.swap_remove(landing.0);
                if self.receive(f.to as usize, f.block) > 0 {
                    tick.reorgs += 1;
                }
            } else {
                if self.try_mine(finder).is_some() {
                    tick.found += 1;
                }
                self.next_find[finder] = (self.time + self.wait(self.rate[finder])).min(NEVER);
            }
            self.settle(&mut tick);
        }
        self.time = until;
        tick
    }

    /// How many incompatible versions of the chain the nodes hold right now.
    /// One means the network agrees. A node that simply has not received the
    /// newest block yet is behind, not on another branch: its tip is an
    /// ancestor of somebody else's, so it does not count as a version.
    pub fn versions(&self) -> usize {
        let mut tips: Vec<u32> = self.nodes.iter().map(|n| n.tip).collect();
        tips.sort_unstable();
        tips.dedup();
        tips.iter().filter(|&&t| !tips.iter().any(|&other| other != t && self.height(other) > self.height(t) && self.ancestor(other, self.height(t)) == t)).count()
    }
    /// Whether node `m` is on a branch that conflicts with the longest one
    /// (rather than merely a block or two behind it).
    pub fn off_branch(&self, m: usize) -> bool {
        let best = self.nodes.iter().map(|n| n.tip).max_by_key(|t| self.height(*t)).unwrap_or(0);
        let tip = self.nodes[m].tip;
        self.ancestor(best, self.height(tip)) != tip
    }

    /// Fraction of decided blocks that ended up stale.
    pub fn stale_ratio(&self) -> f64 {
        let n = self.stale + self.kept;
        if n == 0 { 0.0 } else { self.stale as f64 / n as f64 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_hash_cannot_publish_and_winning_proof_binds_parent_and_miner() {
        let mut net = Net::new(3, 0.5, 7);
        let parent = net.blocks[&0].hash;
        net.nonce = (0..).find(|&n| !atlas_core::pow_valid(&atlas_core::pow_hash(&parent, 0, n))).unwrap();
        assert!(net.try_mine(0).is_none());
        assert_eq!((net.found, net.next_id, net.blocks.len(), net.flights.len()), (0, 1, 1, 0));
        assert_eq!(net.nodes[0].tip, 0);
        let id = net.mine(0);
        let b = &net.blocks[&id];
        let nonce = b.nonce.unwrap();
        assert!(atlas_core::pow_valid(&b.hash));
        assert_eq!(b.hash, atlas_core::pow_hash(&parent, 0, nonce));
        assert_ne!(b.hash, atlas_core::pow_hash(&parent, 1, nonce));
        assert_ne!(b.hash, atlas_core::pow_hash(&[0; 32], 0, nonce));
        assert!(net.valid_save(3));
        net.blocks.get_mut(&id).unwrap().nonce = Some(nonce.wrapping_add(1));
        assert!(!net.valid_save(3), "a changed proof must not survive validation");
    }

    #[test]
    fn actual_hashes_preserve_block_rate_and_hashrate_shares() {
        let mut net = Net::new(3, 0.0, 91);
        net.set_rates(&[0.52, 0.48, 0.0]);
        let tick = net.advance(6000.0);
        let mut finds = [0; 3];
        for (miner, stale) in tick.decided {
            assert!(!stale);
            finds[miner as usize] += 1;
        }
        assert!((net.found as f64 / 6000.0 - 1.0).abs() < 0.04, "{} blocks", net.found);
        assert!((finds[0] as f64 / net.found as f64 - 0.52).abs() < 0.025, "{finds:?}");
        assert_eq!(finds[2], 0);
        assert!(net.valid_save(3));
        for b in net.blocks.values().filter(|b| b.id != 0) {
            assert!(b.nonce.is_some() && atlas_core::pow_valid(&b.hash));
        }
    }

    #[test]
    fn proof_mining_is_identical_across_frames_and_save_reload() {
        let mut whole = Net::new(3, 0.5, 29);
        whole.set_rates(&[0.52, 0.3, 0.18]);
        let mut framed = whole.clone();
        whole.advance(100.0);
        for _ in 0..50 {
            framed.advance(1.0);
        }
        let mut framed: Net = serde_json::from_str(&serde_json::to_string(&framed).unwrap()).unwrap();
        for _ in 0..50 {
            framed.advance(1.0);
        }
        assert_eq!(serde_json::to_value(&whole).unwrap(), serde_json::to_value(&framed).unwrap());
    }

    #[test]
    fn old_save_converts_discovery_clocks_once_without_changing_blocks() {
        let mut original = Net::new(3, 0.5, 37);
        original.set_rates(&[0.3, 0.4, 0.3]);
        original.advance(10.0);
        let mut json = serde_json::to_value(&original).unwrap();
        let obj = json.as_object_mut().unwrap();
        obj.remove("pow_clock");
        obj.remove("nonce");
        for block in obj["blocks"].as_object_mut().unwrap().values_mut() {
            block.as_object_mut().unwrap().remove("nonce");
        }
        for at in obj["next_find"].as_array_mut().unwrap() {
            *at = serde_json::json!(original.time + (at.as_f64().unwrap() - original.time) * atlas_core::POW_TRIALS_PER_BLOCK);
        }
        let mut back: Net = serde_json::from_value(json).unwrap();
        assert!(back.valid_save(3));
        let before = (back.found, back.kept, back.stale, back.blocks.len());
        back.advance(0.0);
        for (&actual, &expected) in back.next_find.iter().zip(&original.next_find) {
            assert!((actual - expected).abs() < 1e-12);
        }
        let clocks = back.next_find.clone();
        back.advance(0.0);
        assert_eq!(back.next_find, clocks, "do not rescale clocks twice");
        assert_eq!((back.found, back.kept, back.stale, back.blocks.len()), before);
        assert!(back.pow_clock && back.valid_save(3));
    }

    #[test]
    fn changing_rate_preserves_work_towards_pending_hash() {
        let mut net = Net::new(3, 0.5, 17);
        net.set_rates(&[1.0, 2.0, 0.0]);
        let before = net.next_find.clone();
        let seed = net.seed;
        net.set_rates(&[2.0, 4.0, 0.0]);
        assert_eq!(net.seed, seed, "no reroll when rates change");
        assert_eq!(net.next_find[0], before[0] / 2.0);
        assert_eq!(net.next_find[1], before[1] / 2.0);
        assert_eq!(net.next_find[2], NEVER);
    }

    /// The story at the top of this file, played by hand.
    #[test]
    fn two_blocks_at_one_height_and_the_longer_chain_wins() {
        let mut net = Net::new(3, 0.5, 7);
        let a = net.mine(0);
        // A is still travelling: the others are behind, not on another chain.
        assert_eq!(net.versions(), 1, "one block on its way is not a fork");
        assert!(!net.off_branch(1));
        net.advance(0.3);
        // Node 2 (index 1) has not heard of A: it mines on the same parent.
        assert_eq!(net.nodes[1].tip, 0);
        let b = net.mine(1);
        assert_eq!(net.height(a), net.height(b));
        net.advance(0.6);
        // Everybody has both blocks now, and each keeps the one it saw first.
        assert_eq!(net.nodes[0].tip, a);
        assert_eq!(net.nodes[1].tip, b);
        assert_eq!(net.nodes[2].tip, a);
        assert_eq!(net.versions(), 2, "the chain is forked");
        assert!(net.off_branch(1) && !net.off_branch(0));
        assert_eq!(net.settled, 0, "nothing is decided while they disagree");
        // Node 3 extends A. When that block lands, node 2 changes branch.
        let c = net.mine(2);
        let tick = net.advance(0.6);
        assert_eq!(net.nodes[1].tip, c);
        assert_eq!(net.nodes[1].reorgs, 1);
        assert_eq!(tick.stale, 1, "B is stale");
        assert_eq!(net.blocks[&b].fate, Fate::Stale);
        assert_eq!(net.blocks[&a].fate, Fate::Kept);
        assert_eq!(net.versions(), 1);
    }

    /// Rare blocks hardly ever collide; blocks faster than they can travel
    /// collide most of the time. Nobody told the simulation so.
    #[test]
    fn stale_blocks_grow_as_blocks_get_closer_than_the_delay() {
        let run = |per_second: f64| {
            let mut net = Net::new(3, 0.5, 99);
            net.set_rate(per_second);
            net.advance(4000.0 / per_second);
            assert!(net.found > 3000);
            net.stale_ratio()
        };
        let (slow, fast) = (run(0.02), run(4.0));
        assert!(slow < 0.02, "one block every 50 s, half a second to travel: {slow}");
        assert!(fast > 0.35, "four blocks a second: {fast}");
        // Whatever happens, the nodes end up on one chain once blocks stop.
        let mut net = Net::new(3, 0.5, 5);
        net.set_rate(4.0);
        net.advance(60.0);
        net.set_rate(0.0);
        net.advance(5.0);
        assert_eq!(net.versions(), 1);
        assert_eq!(net.found, net.stale + net.kept, "every block got its fate");
    }

    /// A network saved in the middle of a fork comes back as it was.
    #[test]
    fn a_saved_network_comes_back_identical() {
        let mut net = Net::new(3, 0.5, 42);
        net.set_rate(4.0);
        net.advance(30.3);
        let json = serde_json::to_string(&net).unwrap();
        let mut back: Net = serde_json::from_str(&json).unwrap();
        assert_eq!(back.nodes.iter().map(|n| n.tip).collect::<Vec<_>>(), net.nodes.iter().map(|n| n.tip).collect::<Vec<_>>());
        assert_eq!((back.found, back.stale, back.settled, back.flights.len()), (net.found, net.stale, net.settled, net.flights.len()));
        // And both carry on in exactly the same way.
        net.advance(10.0);
        back.advance(10.0);
        assert_eq!((back.found, back.stale, back.settled), (net.found, net.stale, net.settled));
        // A network at rest (nobody mining) can be saved too.
        let idle = Net::new(3, 0.5, 1);
        let again: Net = serde_json::from_str(&serde_json::to_string(&idle).unwrap()).unwrap();
        assert_eq!(again.versions(), 1);
    }
}
