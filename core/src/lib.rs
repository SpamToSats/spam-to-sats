//! Spam to Sats simulation core.
//!
//! This crate is compiled to `wasm32-unknown-unknown` and executed by the game
//! through the `wasmi` interpreter. It owns the parts of the simulation that
//! must follow fixed rules no matter what the user interface does:
//!
//! * real SHA-256 hash trials (one manual tap = one attempt),
//! * reduced-work SHA-256d mining: candidate attempts follow the virtual
//!   hashrate; only a hash below the two-bit target finds a block,
//! * difficulty retargeting at a fixed window (2,016 blocks on mainnet),
//! * subsidy halvings every 210,000 blocks and per-block fees,
//! * five nodes (the player's and four pools) that each mine on the best
//!   block they have received, so that stale blocks come out of propagation
//!   delays and the longest-chain rule instead of a dice roll,
//! * version-bit signalling windows.
//!
//! Hashes are attempts, never money: the only thing that credits the player's
//! wallet is a player block that the simulated network accepts.
//!
//! The interface is deliberately tiny and uses only numbers plus two shared
//! memory regions (a parameter block and an event ring), so the host can save
//! the entire state as raw bytes.

use core::cell::UnsafeCell;

pub const STATE_VERSION: u64 = 3;
pub const HALVING_INTERVAL: u64 = 210_000;
pub const COIN: f64 = 100_000_000.0;
const TWO_32: f64 = 4_294_967_296.0;
const EVENT_SLOTS: usize = 256;
const EVENT_WIDTH: usize = 8;

/// A quarter of SHA-256d hashes meet the game's reduced target. Scheduling
/// four attempts per expected block keeps the block rate and variance intact.
pub const POW_TRIALS_PER_BLOCK: f64 = 4.0;
const POW_MARKER: usize = 1;
const POW_NONCE: usize = 2;
const POW_NAMESPACE: usize = 3;
const POW_PARENT: usize = 4;
const POW_NODE: usize = 5;
const POW_LAST_NONCE: usize = 6;
const POW_HEIGHT: usize = 7;
const EXACT_INTEGER_MAX: u64 = (1u64 << 53) - 1;

// ---------------------------------------------------------------------------
// Parameters written by the host before each `advance` call.
// ---------------------------------------------------------------------------
pub const P_PLAYER_HS: usize = 0; // player's effective hash rate (H/s)
pub const P_NET_BASE_HS: usize = 1; // other miners' rate at P_NET_BASE_TIME
pub const P_NET_BASE_TIME: usize = 2; // simulated time the base rate refers to
pub const P_NET_GROWTH: usize = 3; // continuous growth rate of others (1/s)
pub const P_TARGET_S: usize = 4; // target block interval (600 on mainnet)
pub const P_WINDOW: usize = 5; // retarget window in blocks (2016 on mainnet)
pub const P_RETARGET_ON: usize = 6; // 1 = retarget rule active
pub const P_MIN_DIFF: usize = 7; // difficulty floor
pub const P_STALE_P: usize = 8; // chance a player block is on a chain nobody follows (unpatched node)
pub const P_FEE_MEAN: usize = 9; // mean fees per block in satoshis
pub const P_SUBSIDY_ON: usize = 10; // 1 = BTC subsidy applies (mainnet)
pub const P_SIGNAL_NET: usize = 11; // share of other miners signalling (0..1)
pub const P_SIGNAL_ME: usize = 12; // 1 = player's blocks signal
pub const P_FEE_BONUS: usize = 13; // multiplier for fees in player blocks
pub const P_NET_CAP_HS: usize = 14; // upper bound for others' growth (0 = none)
pub const P_FOLLOW: usize = 15; // others add this many H/s per H/s of P_REACT_HS
pub const P_REACT_HS: usize = 16; // the player's installed hash rate that others react to
pub const P_LAT_ME: usize = 17; // seconds a block needs to get in or out of the player's node
pub const P_LAT_POOL: usize = 18; // the same for each pool's node
pub const P_MY_NODE: usize = 19; // whose node publishes the player's blocks: 0 own, 1..4 that pool
pub const P_EMPTY_S: usize = 20; // a player block found this soon after the last one carries no transactions
pub const PARAM_COUNT: usize = 32;

// Event kinds written to the ring.
pub const EV_BLOCK_NET: f64 = 1.0; // block by other miners accepted
pub const EV_BLOCK_ME: f64 = 2.0; // player's block is in the chain every node follows (pays)
pub const EV_STALE_ME: f64 = 3.0; // player's block lost the race (pays nothing)
pub const EV_RETARGET: f64 = 4.0; // difficulty adjusted
pub const EV_HALVING: f64 = 5.0; // subsidy halved at this height
pub const EV_SIGNAL_WINDOW: f64 = 6.0; // a signalling window closed
pub const EV_FOUND_ME: f64 = 7.0; // the player found a block: not paid until every node has accepted it
pub const EV_FORK: f64 = 8.0; // a second block appeared at a height that already had one

// ---------------------------------------------------------------------------
// The network: five nodes, each mining on the best block it has received.
//
// Node 0 is the player's own node (it only mines while the player is solo).
// Nodes 1 to 4 are four pools that share all the other hash rate. A block is
// known at once by the node that found it and reaches node `b` from node `a`
// `lat[a] + lat[b]` seconds later. A node moves to a block only if it makes a
// longer chain than the one it has, so between two blocks at the same height
// each node keeps the one it saw first, and the next block decides.
//
// Nothing below computes a probability of losing a race. The player's block
// goes stale exactly when another node found a block at the same height
// before hearing of it (or the other way round) and the rest of the network
// then built on the other one.
// ---------------------------------------------------------------------------
pub const NODES: usize = 5;
/// How the other miners' hash rate is split among the four pools.
pub const POOL_SHARE: [f64; 4] = [0.34, 0.28, 0.22, 0.16];
const RING: usize = 32;
const FLIGHTS: usize = 64;
const OPEN: f64 = 0.0;
const KEPT: f64 = 1.0;
const STALE: f64 = 2.0;

/// A recent block. `id == 0` marks an empty slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Blk {
    pub id: f64,
    pub parent: f64,
    pub height: f64,
    /// Node that found it, and whether it was the player's hash rate.
    pub node: f64,
    pub mine: f64,
    pub at: f64,
    pub subsidy: f64,
    pub fee: f64,
    pub fate: f64,
}
/// A block on its way to a node. `block == 0` marks an empty slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flight {
    pub block: f64,
    pub to: f64,
    pub arrives: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Net {
    pub next_id: f64,
    /// Every node agrees on the chain up to here.
    pub settled_h: f64,
    pub settled_id: f64,
    /// The block each node is mining on (0 = the settled block).
    pub tip: [f64; NODES],
    /// Bit `s` set: the node has received the block in ring slot `s`.
    pub known: [u64; NODES],
    pub blocks: [Blk; RING],
    pub flights: [Flight; FLIGHTS],
}
impl Net {
    const fn empty() -> Self {
        Net {
            next_id: 1.0,
            settled_h: 0.0,
            settled_id: 0.0,
            tip: [0.0; NODES],
            known: [0; NODES],
            blocks: [Blk { id: 0.0, parent: 0.0, height: 0.0, node: 0.0, mine: 0.0, at: 0.0, subsidy: 0.0, fee: 0.0, fate: OPEN }; RING],
            flights: [Flight { block: 0.0, to: 0.0, arrives: 0.0 }; FLIGHTS],
        }
    }
    fn slot(&self, id: f64) -> Option<usize> {
        if id < 1.0 {
            return None;
        }
        let s = (id as u64 % RING as u64) as usize;
        if self.blocks[s].id == id { Some(s) } else { None }
    }
    /// Height of a block. Anything no longer in the ring is settled history.
    fn height(&self, id: f64) -> f64 {
        self.slot(id).map(|s| self.blocks[s].height).unwrap_or(self.settled_h)
    }
    /// The ancestor of `id` at height `h`.
    fn ancestor(&self, mut id: f64, h: f64) -> f64 {
        while let Some(s) = self.slot(id) {
            if self.blocks[s].height <= h {
                break;
            }
            id = self.blocks[s].parent;
        }
        id
    }
    fn knows(&self, node: usize, id: f64) -> bool {
        match self.slot(id) {
            Some(s) => self.known[node] >> s & 1 == 1,
            None => true,
        }
    }
    /// A block reaches a node: it moves there only for a longer chain.
    fn deliver(&mut self, node: usize, id: f64) {
        let Some(s) = self.slot(id) else { return };
        if self.knows(node, id) {
            return;
        }
        self.known[node] |= 1 << s;
        if self.blocks[s].height > self.height(self.tip[node]) {
            self.tip[node] = id;
        }
    }
    /// When the next block in flight lands, and which flight it is.
    fn next_landing(&self) -> (usize, f64) {
        let mut best = (usize::MAX, f64::INFINITY);
        for (k, f) in self.flights.iter().enumerate() {
            if f.block >= 1.0 && f.arrives < best.1 {
                best = (k, f.arrives);
            }
        }
        best
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct State {
    pub version: u64,
    pub rng: [u64; 4],
    pub sim_time: f64,
    pub height: u64,
    pub difficulty: f64,
    pub window_start_time: f64,
    pub window_start_height: u64,
    /// Remaining expected-block mass before the next candidate attempt.
    pub pending: f64,
    pub last_block_time: f64,
    /// Exponential moving average of block intervals (simulated seconds).
    pub interval_avg: f64,
    pub blocks_me: u64,
    pub blocks_net: u64,
    pub stale_me: u64,
    pub earned_sat: u64,
    pub fees_sat: u64,
    pub retargets: u64,
    pub last_ratio: f64,
    pub halvings: u64,
    pub window_signal: u64,
    pub last_signal_ratio: f64,
    pub event_seq: u64,
    pub hash_trials: f64,
    /// Slot 0 counts lock-ins; slots 1..7 hold reduced-work PoW state.
    pub reserved: [f64; 8],
    pub net: Net,
}

impl State {
    const fn empty() -> Self {
        State {
            version: STATE_VERSION,
            rng: [0x9E37_79B9_7F4A_7C15, 0xBF58_476D_1CE4_E5B9, 0x94D0_49BB_1331_11EB, 0x2545_F491_4F6C_DD1D],
            sim_time: 0.0,
            height: 0,
            difficulty: 1.0,
            window_start_time: 0.0,
            window_start_height: 0,
            pending: 1.0,
            last_block_time: 0.0,
            interval_avg: 600.0,
            blocks_me: 0,
            blocks_net: 0,
            stale_me: 0,
            earned_sat: 0,
            fees_sat: 0,
            retargets: 0,
            last_ratio: 1.0,
            halvings: 0,
            window_signal: 0,
            last_signal_ratio: 0.0,
            event_seq: 0,
            hash_trials: 0.0,
            reserved: [0.0; 8],
            net: Net::empty(),
        }
    }
}

struct Globals {
    state: State,
    params: [f64; PARAM_COUNT],
    events: [[f64; EVENT_WIDTH]; EVENT_SLOTS],
    input: [u8; 512],
    out: [u8; 32],
    /// 0 = SHA-1 (Hashcash stamps), 1 = SHA-256, 2 = double SHA-256 (Bitcoin headers).
    rounds: u32,
}

struct Cell(UnsafeCell<Globals>);
// The core is single threaded (wasm32 without threads, and the host keeps it
// behind a mutex when compiled natively for tests).
unsafe impl Sync for Cell {}
static G: Cell = Cell(UnsafeCell::new(Globals {
    state: State::empty(),
    params: [0.0; PARAM_COUNT],
    events: [[0.0; EVENT_WIDTH]; EVENT_SLOTS],
    input: [0; 512],
    out: [0; 32],
    rounds: 1,
}));
#[allow(clippy::mut_from_ref)]
fn g() -> &'static mut Globals {
    unsafe { &mut *G.0.get() }
}

// ---------------------------------------------------------------------------
// Random numbers: xoshiro256** seeded with splitmix64.
// ---------------------------------------------------------------------------
fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
fn next_u64(s: &mut [u64; 4]) -> u64 {
    let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
    let t = s[1] << 17;
    s[2] ^= s[0];
    s[3] ^= s[1];
    s[1] ^= s[2];
    s[0] ^= s[3];
    s[2] ^= t;
    s[3] = s[3].rotate_left(45);
    result
}
/// Uniform in (0, 1].
fn unit(s: &mut [u64; 4]) -> f64 {
    ((next_u64(s) >> 11) as f64 + 1.0) / 9_007_199_254_740_992.0
}
fn exp1(s: &mut [u64; 4]) -> f64 {
    -unit(s).ln()
}

// ---------------------------------------------------------------------------
// SHA-256 (FIPS 180-4), small and dependency free.
// ---------------------------------------------------------------------------
#[cfg(not(all(target_arch = "wasm32", feature = "host_hash")))]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];
// The interpreter delegates only the compression work to the same Rust
// implementation compiled natively; the browser links that implementation in.
#[cfg(all(target_arch = "wasm32", feature = "host_hash"))]
#[link(wasm_import_module = "env")]
extern "C" {
    #[link_name = "sha256"]
    fn host_sha256(input: *const u8, len: usize, output: *mut u8);
}

#[cfg(all(target_arch = "wasm32", feature = "host_hash"))]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    unsafe { host_sha256(data.as_ptr(), data.len(), out.as_mut_ptr()) };
    out
}

#[cfg(not(all(target_arch = "wasm32", feature = "host_hash")))]
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut block = [0u8; 64];
    let mut chunks = data.chunks_exact(64);
    for c in &mut chunks {
        block.copy_from_slice(c);
        compress(&mut h, &block);
    }
    let rest = chunks.remainder();
    block = [0u8; 64];
    block[..rest.len()].copy_from_slice(rest);
    block[rest.len()] = 0x80;
    if rest.len() >= 56 {
        compress(&mut h, &block);
        block = [0u8; 64];
    }
    block[56..].copy_from_slice(&bit_len.to_be_bytes());
    compress(&mut h, &block);
    let mut out = [0u8; 32];
    for (i, w) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
    }
    out
}
#[cfg(not(all(target_arch = "wasm32", feature = "host_hash")))]
fn compress(h: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut gg, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & gg);
        let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);
        hh = gg;
        gg = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, gg, hh]) {
        *x = x.wrapping_add(y);
    }
}
pub fn leading_zero_bits(hash: &[u8; 32]) -> u32 {
    let mut n = 0;
    for b in hash {
        if *b == 0 {
            n += 8;
        } else {
            n += b.leading_zeros();
            break;
        }
    }
    n
}

// ---------------------------------------------------------------------------
// Exported interface.
// ---------------------------------------------------------------------------
#[no_mangle]
pub extern "C" fn params_ptr() -> *mut f64 {
    g().params.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn events_ptr() -> *mut f64 {
    g().events.as_mut_ptr() as *mut f64
}
#[no_mangle]
pub extern "C" fn event_slots() -> u32 {
    EVENT_SLOTS as u32
}
#[no_mangle]
pub extern "C" fn input_ptr() -> *mut u8 {
    g().input.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn out_ptr() -> *mut u8 {
    g().out.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn state_ptr() -> *mut u8 {
    &mut g().state as *mut State as *mut u8
}
#[no_mangle]
pub extern "C" fn state_len() -> u32 {
    core::mem::size_of::<State>() as u32
}
/// Validate a state blob the host has just copied into `state_ptr`.
#[no_mangle]
pub extern "C" fn state_check() -> u32 {
    let s = &mut g().state;
    let ok = s.version == STATE_VERSION
        && s.sim_time.is_finite()
        && s.difficulty.is_finite()
        && s.difficulty > 0.0
        && s.pending.is_finite()
        && s.pending > 0.0
        && s.rng.iter().any(|x| *x != 0)
        && (s.reserved[POW_MARKER] == 0.0 || s.reserved[POW_MARKER] == 1.0)
        && s.reserved[2..].iter().all(|x| x.is_finite() && *x >= 0.0 && *x <= EXACT_INTEGER_MAX as f64 && x.fract() == 0.0);
    if ok {
        enable_pow(s);
    }
    ok as u32
}

#[no_mangle]
pub extern "C" fn reset(seed_lo: u32, seed_hi: u32) {
    let gl = g();
    gl.state = State::empty();
    let mut x = (u64::from(seed_hi) << 32) | u64::from(seed_lo);
    for r in gl.state.rng.iter_mut() {
        *r = splitmix(&mut x);
    }
    gl.state.pending = exp1(&mut gl.state.rng).max(f64::EPSILON);
    enable_pow(&mut gl.state);
}

/// Load a chain snapshot: height, difficulty and the simulated clock.
#[no_mangle]
pub extern "C" fn set_chain(height: f64, difficulty: f64, sim_time: f64) {
    let s = &mut g().state;
    s.height = height.max(0.0) as u64;
    s.difficulty = difficulty.max(1e-12);
    s.sim_time = sim_time;
    s.last_block_time = sim_time;
    s.window_start_time = sim_time;
    s.window_start_height = s.height;
    s.window_signal = 0;
    s.interval_avg = 0.0;
    enable_pow(s);
    s.pending = attempt_gap(&mut s.rng);
    s.reserved[POW_PARENT..].fill(0.0);
    // A fresh snapshot: every node starts on the same block.
    s.net = Net::empty();
    s.net.settled_h = s.height as f64;
}

/// Count of the most recent window boundary already passed (used by the UI).
#[no_mangle]
pub extern "C" fn window_start() -> f64 {
    g().state.window_start_height as f64
}

pub fn subsidy_sat(height: u64) -> u64 {
    let halvings = height / HALVING_INTERVAL;
    if halvings >= 64 {
        0
    } else {
        5_000_000_000u64 >> halvings
    }
}
#[no_mangle]
pub extern "C" fn subsidy(height: f64) -> f64 {
    subsidy_sat(height.max(0.0) as u64) as f64
}

fn others_rate(p: &[f64; PARAM_COUNT], t: f64) -> f64 {
    let mut r = p[P_NET_BASE_HS] * (p[P_NET_GROWTH] * (t - p[P_NET_BASE_TIME])).exp();
    if p[P_NET_CAP_HS] > 0.0 {
        r = r.min(p[P_NET_CAP_HS]);
    }
    // Competitors react to what the player has installed, not to whether
    // it happens to be running this minute.
    r += p[P_FOLLOW].max(0.0) * p[P_REACT_HS].max(0.0);
    if r.is_finite() {
        r.max(0.0)
    } else {
        0.0
    }
}
#[no_mangle]
pub extern "C" fn network_rate() -> f64 {
    let gl = g();
    others_rate(&gl.params, gl.state.sim_time)
}

fn push(ev: &mut [[f64; EVENT_WIDTH]; EVENT_SLOTS], st: &mut State, row: [f64; 7]) {
    let slot = (st.event_seq % EVENT_SLOTS as u64) as usize;
    st.event_seq += 1;
    ev[slot][0] = st.event_seq as f64;
    ev[slot][1..8].copy_from_slice(&row);
}
#[no_mangle]
pub extern "C" fn event_seq() -> f64 {
    g().state.event_seq as f64
}

/// Seconds a block needs to travel between two nodes.
fn link(p: &[f64; PARAM_COUNT], a: usize, b: usize) -> f64 {
    let lat = |n: usize| if n == 0 { p[P_LAT_ME] } else { p[P_LAT_POOL] }.max(0.0);
    lat(a) + lat(b)
}

/// Decide the fate of every height the whole network now agrees on: the
/// block every node has accepted is final. While two blocks share a height
/// (a chain war) nothing is decided until the next block makes one branch
/// longer and the nodes on the other one switch. The player is paid here,
/// and only here.
fn settle(st: &mut State, ev: &mut [[f64; EVENT_WIDTH]; EVENT_SLOTS], confirm: bool, now: f64) {
    loop {
        let net = &st.net;
        let h = net.settled_h + 1.0;
        // Every node has a block at this height. A node only mines on top
        // of its own tip, so once they all hold the same one, and no rival
        // is still travelling, nothing can replace it.
        let _ = confirm;
        if (0..NODES).any(|n| net.height(net.tip[n]) < h) {
            return;
        }
        let agreed = net.ancestor(net.tip[0], h);
        if (1..NODES).any(|n| net.ancestor(net.tip[n], h) != agreed) {
            return;
        }
        // A block still travelling could yet pull a node onto another branch.
        if net.flights.iter().any(|f| f.block >= 1.0 && net.height(f.block) >= h && net.ancestor(f.block, h) != agreed) {
            return;
        }
        for k in 0..RING {
            let b = st.net.blocks[k];
            if b.id < 1.0 || b.height != h || b.fate != OPEN {
                continue;
            }
            let kept = b.id == agreed;
            st.net.blocks[k].fate = if kept { KEPT } else { STALE };
            if kept && b.mine > 0.5 {
                st.blocks_me += 1;
                st.earned_sat += (b.subsidy + b.fee) as u64;
                st.fees_sat += b.fee as u64;
                push(ev, st, [EV_BLOCK_ME, h, b.subsidy, b.fee, now, 0.0, b.id]);
            } else if kept {
                st.blocks_net += 1;
            } else if b.mine > 0.5 {
                st.stale_me += 1;
                push(ev, st, [EV_STALE_ME, h, 0.0, 0.0, now, 0.0, b.id]);
            }
        }
        st.net.settled_h = h;
        st.net.settled_id = agreed;
    }
}

/// Land every block in flight that arrives by `until`, oldest first.
fn land(st: &mut State, ev: &mut [[f64; EVENT_WIDTH]; EVENT_SLOTS], confirm: bool, until: f64) {
    loop {
        let (k, at) = st.net.next_landing();
        if k == usize::MAX || at > until {
            return;
        }
        let f = st.net.flights[k];
        st.net.flights[k].block = 0.0;
        st.net.deliver(f.to as usize, f.block);
        settle(st, ev, confirm, at);
    }
}

/// A node finds a block on top of the best block it knows, adopts it at
/// once and sends it to the others. Returns (block id, its height).
fn found(st: &mut State, p: &[f64; PARAM_COUNT], node: usize, mine: bool, at: f64, subsidy: f64, fee: f64) -> (f64, f64) {
    let id = st.net.next_id;
    st.net.next_id += 1.0;
    let slot = (id as u64 % RING as u64) as usize;
    let parent = st.net.tip[node];
    let height = st.net.height(parent) + 1.0;
    for n in 0..NODES {
        st.net.known[n] &= !(1 << slot);
    }
    st.net.blocks[slot] = Blk { id, parent, height, node: node as f64, mine: if mine { 1.0 } else { 0.0 }, at, subsidy, fee, fate: OPEN };
    st.net.known[node] |= 1 << slot;
    st.net.tip[node] = id;
    for to in 0..NODES {
        if to == node {
            continue;
        }
        let arrives = at + link(p, node, to);
        match st.net.flights.iter().position(|f| f.block < 1.0) {
            Some(k) => st.net.flights[k] = Flight { block: id, to: to as f64, arrives },
            None => st.net.deliver(to, id),
        }
    }
    (id, height)
}

/// Advance the simulated clock by `dt` seconds. Returns the number of blocks
/// that were found. Events are written to the ring; counters are always exact
/// even if the ring wraps during a long offline settle.
#[no_mangle]
pub extern "C" fn advance(dt: f64) -> u32 {
    let gl = g();
    let p = gl.params;
    let st = &mut gl.state;
    let ev = &mut gl.events;
    if !(dt > 0.0) || !dt.is_finite() {
        return 0;
    }
    enable_pow(st);
    let me = p[P_PLAYER_HS].max(0.0);
    let target = if p[P_TARGET_S] > 0.0 { p[P_TARGET_S] } else { 600.0 };
    let window = (p[P_WINDOW].max(1.0)) as u64;
    let my_node = (p[P_MY_NODE].max(0.0) as usize).min(NODES - 1);
    // With no delay nothing can fork, and a block is final when it is found.
    let confirm = p[P_LAT_ME] > 0.0 || p[P_LAT_POOL] > 0.0;
    let end = st.sim_time + dt;
    let mut blocks = 0u32;
    // Integrate in slices so the growing network rate is followed closely.
    while st.sim_time < end && blocks < 2_000_000 {
        let slice = (end - st.sim_time).min(target * 0.25).max(1e-6);
        let t_mid = st.sim_time + slice * 0.5;
        let others = others_rate(&p, t_mid);
        let total = me + others;
        let rate = total / (st.difficulty * TWO_32); // blocks per second
        if rate <= 0.0 {
            st.sim_time += slice;
            land(st, ev, confirm, st.sim_time);
            continue;
        }
        let mass = rate * slice;
        if mass < st.pending {
            st.pending -= mass;
            st.sim_time += slice;
            land(st, ev, confirm, st.sim_time);
            continue;
        }
        // A candidate attempt is due. Deliver earlier blocks first so this
        // hash commits to the branch its miner actually knows at that moment.
        let at = st.sim_time + st.pending / rate;
        land(st, ev, confirm, at);
        st.sim_time = at;
        st.pending = attempt_gap(&mut st.rng);
        let mine = unit(&mut st.rng) * total < me;
        // Whose hash rate made this attempt: the player or another miner.
        let node = if mine {
            my_node
        } else {
            let mut u = unit(&mut st.rng);
            let mut k = POOL_SHARE.len() - 1;
            for (i, share) in POOL_SHARE.iter().enumerate() {
                if u < *share {
                    k = i;
                    break;
                }
                u -= share;
            }
            k + 1
        };
        let slot = (st.net.next_id as u64 % RING as u64) as usize;
        if st.net.blocks[slot].id >= 1.0 && st.net.blocks[slot].fate == OPEN {
            // shortcut: extreme delays can fill the fixed ring; settle it
            // before hashing so the proof still commits to the selected tip.
            land(st, ev, false, f64::INFINITY);
            settle(st, ev, false, at);
        }
        if !try_pow(st, node) {
            continue;
        }
        blocks += 1;
        if mine && unit(&mut st.rng) < p[P_STALE_P] {
            // A valid proof can still belong to an unpatched, invalid chain.
            st.stale_me += 1;
            push(ev, st, [EV_STALE_ME, (st.height + 1) as f64, 0.0, 0.0, at, 0.0, 0.0]);
            continue;
        }
        let tip_height = st.net.height(st.net.tip[node]) as u64 + 1;
        // Mining on a header that has only just arrived: the node does not
        // know yet which transactions that block spent, so it mines an empty
        // block. Subsidy only.
        let empty = at - st.last_block_time < p[P_EMPTY_S];
        let (subsidy, fee) = if mine && p[P_SUBSIDY_ON] > 0.5 {
            let fee = if p[P_FEE_MEAN] > 0.0 && !empty { (p[P_FEE_MEAN] * p[P_FEE_BONUS].max(0.0) * (0.35 + 1.3 * unit(&mut st.rng))).round() } else { 0.0 };
            (subsidy_sat(tip_height) as f64, fee)
        } else {
            (0.0, 0.0)
        };
        let (id, height) = found(st, &p, node, mine, at, subsidy, fee);
        let h = height as u64;
        if h <= st.height {
            // A second block at a height that already has one: a fork. It
            // does not make the chain any longer.
            if mine {
                push(ev, st, [EV_FOUND_ME, height, subsidy, fee, at, 0.0, id]);
            }
            push(ev, st, [EV_FORK, height, node as f64, 0.0, at, 0.0, id]);
            settle(st, ev, confirm, at);
            continue;
        }
        // The chain grows by one block.
        let interval = at - st.last_block_time;
        st.last_block_time = at;
        st.interval_avg = if st.interval_avg <= 0.0 { interval } else { st.interval_avg * 0.9 + interval * 0.1 };
        st.height = h;
        if mine {
            push(ev, st, [EV_FOUND_ME, height, subsidy, fee, at, interval, id]);
        } else {
            push(ev, st, [EV_BLOCK_NET, height, node as f64, 0.0, at, interval, id]);
        }
        let signalled = if mine { p[P_SIGNAL_ME] > 0.5 } else { unit(&mut st.rng) < p[P_SIGNAL_NET] };
        if signalled {
            st.window_signal += 1;
        }
        if h > 0 && h % HALVING_INTERVAL == 0 && p[P_SUBSIDY_ON] > 0.5 {
            st.halvings += 1;
            push(ev, st, [EV_HALVING, h as f64, subsidy_sat(h - 1) as f64, subsidy_sat(h) as f64, at, 0.0, 0.0]);
        }
        if h % window == 0 && h > st.window_start_height {
            let counted = (h - st.window_start_height) as f64;
            let ratio_sig = st.window_signal as f64 / counted;
            st.last_signal_ratio = ratio_sig;
            if p[P_SIGNAL_NET] > 0.0 || p[P_SIGNAL_ME] > 0.5 {
                push(ev, st, [EV_SIGNAL_WINDOW, h as f64, ratio_sig, counted, at, 0.0, 0.0]);
                // reserved[0] counts lock-ins the player's blocks helped with.
                if ratio_sig >= 0.9 && p[P_SIGNAL_ME] > 0.5 {
                    st.reserved[0] += 1.0;
                }
            }
            if p[P_RETARGET_ON] > 0.5 && counted >= window as f64 {
                let actual = (at - st.window_start_time).max(1e-6);
                let expected = window as f64 * target;
                let ratio = (expected / actual).clamp(0.25, 4.0);
                let old = st.difficulty;
                st.difficulty = (st.difficulty * ratio).max(p[P_MIN_DIFF].max(1e-12));
                st.last_ratio = st.difficulty / old;
                st.retargets += 1;
                push(ev, st, [EV_RETARGET, h as f64, old, st.difficulty, at, actual / window as f64, 0.0]);
            }
            st.window_start_time = at;
            st.window_start_height = h;
            st.window_signal = 0;
        }
        settle(st, ev, confirm, at);
    }
    land(st, ev, confirm, st.sim_time);
    blocks
}

/// Player blocks found but not yet decided: (how many, satoshis at stake).
#[no_mangle]
pub extern "C" fn pending_blocks() -> f64 {
    g().state.net.blocks.iter().filter(|b| b.id >= 1.0 && b.fate == OPEN && b.mine > 0.5).count() as f64
}

/// Hash `len` bytes from the input buffer followed by the decimal counter
/// `start + i`, for `count` counters. Returns the first index whose hash has
/// at least `bits` leading zero bits, or -1. The output buffer always holds
/// the last hash computed (the winner, if any).
#[no_mangle]
pub extern "C" fn grind(len: u32, start: f64, count: u32, bits: u32) -> i32 {
    let gl = g();
    let len = (len as usize).min(480);
    let mut buf = [0u8; 512];
    buf[..len].copy_from_slice(&gl.input[..len]);
    let start = start.max(0.0) as u64;
    for i in 0..count {
        let n = start + u64::from(i);
        let digits = write_decimal(&mut buf[len..], n);
        let mut hash = if gl.rounds == 0 { sha1_wide(&buf[..len + digits]) } else { sha256(&buf[..len + digits]) };
        if gl.rounds >= 2 {
            hash = sha256(&hash);
        }
        gl.out = hash;
        gl.state.hash_trials += 1.0;
        if leading_zero_bits(&hash) >= bits {
            return i as i32;
        }
    }
    -1
}
fn write_decimal(out: &mut [u8], mut n: u64) -> usize {
    let mut tmp = [0u8; 20];
    let mut i = 0;
    loop {
        tmp[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
        if n == 0 {
            break;
        }
    }
    for j in 0..i {
        out[j] = tmp[i - 1 - j];
    }
    i
}

/// Which hash `grind` computes: 0 = SHA-1 (Hashcash, 1997), 1 = SHA-256,
/// 2 = double SHA-256 (Bitcoin headers).
#[no_mangle]
pub extern "C" fn set_rounds(n: u32) {
    g().rounds = n.min(2);
}
/// SHA-1 (FIPS 180-1), the hash Hashcash used in 1997. Broken for
/// collisions since 2017, which is no obstacle to showing how a stamp worked.
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let block = |h: &mut [u32; 5], chunk: &[u8]| {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6u32),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    };
    let mut chunks = data.chunks_exact(64);
    for chunk in &mut chunks {
        block(&mut h, chunk);
    }
    // The tail, the 0x80 marker and the length: one or two more blocks.
    let rest = chunks.remainder();
    let mut last = [0u8; 128];
    last[..rest.len()].copy_from_slice(rest);
    last[rest.len()] = 0x80;
    let total = if rest.len() < 56 { 64 } else { 128 };
    last[total - 8..total].copy_from_slice(&bit_len.to_be_bytes());
    for chunk in last[..total].chunks_exact(64) {
        block(&mut h, chunk);
    }
    let mut out = [0u8; 20];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}
/// SHA-1 in the 32-byte shape the rest of the core works with: its 20 bytes
/// first, then zeros that are not part of the hash.
pub fn sha1_wide(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[..20].copy_from_slice(&sha1(data));
    out
}
pub fn sha256d(data: &[u8]) -> [u8; 32] {
    sha256(&sha256(data))
}

/// A compact game candidate, not an 80-byte Bitcoin mainnet header.
pub fn pow_hash(parent: &[u8; 32], miner: u64, nonce: u64) -> [u8; 32] {
    let mut candidate = [0u8; 48];
    candidate[..32].copy_from_slice(parent);
    candidate[32..40].copy_from_slice(&miner.to_le_bytes());
    candidate[40..].copy_from_slice(&nonce.to_le_bytes());
    sha256d(&candidate)
}

pub fn pow_valid(hash: &[u8; 32]) -> bool {
    hash[0] & 0xc0 == 0
}

fn attempt_gap(rng: &mut [u64; 4]) -> f64 {
    exp1(rng).max(f64::EPSILON) / POW_TRIALS_PER_BLOCK
}

/// Version 3 saves have spare slots, so their layout and balances stay intact.
fn enable_pow(s: &mut State) {
    if s.reserved[POW_MARKER] == 0.0 {
        s.pending = s.pending.max(f64::EPSILON) / POW_TRIALS_PER_BLOCK;
        s.reserved[POW_MARKER] = 1.0;
        s.reserved[POW_NONCE] = 0.0;
        s.reserved[POW_NAMESPACE] = (s.rng[0] >> 11) as f64;
        s.reserved[POW_PARENT..].fill(0.0);
    }
}

fn pow_parent(parent: u64, height: u64, namespace: u64) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[..8].copy_from_slice(&parent.to_le_bytes());
    out[8..16].copy_from_slice(&height.to_le_bytes());
    out[16..24].copy_from_slice(&namespace.to_le_bytes());
    out[24..].copy_from_slice(b"STS-core");
    out
}

/// Unlike a post-hoc block ID, this hash decides whether a block exists.
fn try_pow(s: &mut State, node: usize) -> bool {
    let nonce = ((s.reserved[POW_NONCE] as u64).wrapping_add(1)) & EXACT_INTEGER_MAX;
    s.reserved[POW_NONCE] = nonce as f64;
    let parent = s.net.tip[node] as u64;
    let height = s.net.height(s.net.tip[node]) as u64;
    let hash = pow_hash(&pow_parent(parent, height, s.reserved[POW_NAMESPACE] as u64), node as u64, nonce);
    if !pow_valid(&hash) {
        return false;
    }
    // Keep the latest successful candidate reproducible across a save/load.
    s.reserved[POW_PARENT] = parent as f64;
    s.reserved[POW_NODE] = node as f64;
    s.reserved[POW_LAST_NONCE] = nonce as f64;
    s.reserved[POW_HEIGHT] = height as f64;
    true
}

/// Statistical shortcut for large automatic batches: number of successes in
/// `trials` attempts with probability 2^-bits, sampled exactly enough for a
/// game (Poisson for rare events, normal approximation for frequent ones).
#[no_mangle]
pub extern "C" fn sample_successes(trials: f64, bits: u32) -> f64 {
    let st = &mut g().state;
    let p = 0.5f64.powi(bits as i32);
    let mean = trials.max(0.0) * p;
    st.hash_trials += trials.max(0.0);
    if mean <= 0.0 {
        return 0.0;
    }
    if mean < 30.0 {
        // Count Poisson arrivals by summing exponential gaps.
        let mut t = 0.0;
        let mut k = 0.0;
        loop {
            t += exp1(&mut st.rng);
            if t > mean {
                return k;
            }
            k += 1.0;
        }
    }
    let u1 = unit(&mut st.rng);
    let u2 = unit(&mut st.rng);
    let z = (-2.0 * u1.ln()).sqrt() * (core::f64::consts::TAU * u2).cos();
    (mean + z * mean.sqrt()).round().max(0.0)
}

#[no_mangle]
pub extern "C" fn random_unit() -> f64 {
    unit(&mut g().state.rng)
}

/// Read a numeric field of the state for the host.
#[no_mangle]
pub extern "C" fn get(i: u32) -> f64 {
    let s = &g().state;
    match i {
        0 => s.sim_time,
        1 => s.height as f64,
        2 => s.difficulty,
        3 => s.blocks_me as f64,
        4 => s.blocks_net as f64,
        5 => s.stale_me as f64,
        6 => s.earned_sat as f64,
        7 => s.fees_sat as f64,
        8 => s.retargets as f64,
        9 => s.last_ratio,
        10 => s.halvings as f64,
        11 => s.interval_avg,
        12 => s.window_start_height as f64,
        13 => s.window_start_time,
        14 => s.last_signal_ratio,
        15 => s.window_signal as f64,
        16 => s.last_block_time,
        17 => s.hash_trials,
        18 => s.event_seq as f64,
        19 => s.reserved[0],
        20 => s.net.settled_h,
        21 => s.net.blocks.iter().filter(|b| b.id >= 1.0 && b.fate == OPEN && b.mine > 0.5).map(|b| b.subsidy + b.fee).sum(),
        _ => 0.0,
    }
}
/// Spend from the earned balance is tracked by the host; this lets the host
/// clear lab counters when a new era starts without touching the RNG.
#[no_mangle]
pub extern "C" fn clear_counters() {
    let s = &mut g().state;
    s.blocks_me = 0;
    s.blocks_net = 0;
    s.stale_me = 0;
    s.earned_sat = 0;
    s.fees_sat = 0;
    s.retargets = 0;
    s.halvings = 0;
    s.last_ratio = 1.0;
    s.last_signal_ratio = 0.0;
    s.reserved[0] = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(h: &[u8; 32]) -> String {
        h.iter().map(|b| format!("{b:02x}")).collect()
    }
    #[test]
    fn sha1_vectors() {
        let h = |d: &[u8]| sha1(d).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(h(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(h(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(h(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
        assert_eq!(h(&[b'a'; 1000]), "291e9a6c66994949b57ba5e650361e98fc36b1ba");
        // A real Hashcash stamp of 2004: twenty zero bits.
        let stamp = b"1:20:040806:foo::65f460d0726f420d:13a6b8";
        assert_eq!(h(stamp), "00000f91d51a9c213f9b7420c35c62b5e818c23e");
        assert!(leading_zero_bits(&sha1_wide(stamp)) >= 20);
        // The game's first chapter grinds with it.
        reset(1, 1);
        set_rounds(0);
        g().input[..4].copy_from_slice(b"1:4:");
        grind(4, 7.0, 1, 0);
        assert_eq!(g().out, sha1_wide(b"1:4:7"));
        set_rounds(2);
    }
    #[test]
    fn sha256_vectors() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = [b'a'; 1000];
        assert_eq!(hex(&sha256(&long)), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }
    #[test]
    fn reduced_pow_rejections_do_not_create_or_credit_blocks() {
        network(1.0, 0.0, 0.0, 0.0, 31);
        let namespace = g().state.reserved[POW_NAMESPACE] as u64;
        let parent = pow_parent(0, 100_000, namespace);
        let rejected = (1..1000).find(|n| !pow_valid(&pow_hash(&parent, 0, *n))).unwrap();
        g().state.reserved[POW_NONCE] = (rejected - 1) as f64;
        g().state.pending = 0.1;
        assert_eq!(advance(60.0), 0);
        assert_eq!(g().state.reserved[POW_NONCE], rejected as f64);
        assert_eq!(get(1), 100_000.0);
        assert_eq!(get(6), 0.0);
        assert_eq!(event_seq(), 0.0);

        let accepted = (rejected + 1..rejected + 1000).find(|n| pow_valid(&pow_hash(&parent, 0, *n))).unwrap();
        g().state.reserved[POW_NONCE] = (accepted - 1) as f64;
        g().state.pending = 0.1;
        assert_eq!(advance(60.0), 1);
        assert_eq!(get(1), 100_001.0);
        assert_eq!(get(6), 50.0 * COIN);
        let s = g().state;
        let proof = pow_hash(&pow_parent(s.reserved[POW_PARENT] as u64, s.reserved[POW_HEIGHT] as u64, s.reserved[POW_NAMESPACE] as u64), s.reserved[POW_NODE] as u64, s.reserved[POW_LAST_NONCE] as u64);
        assert_eq!(proof, pow_hash(&parent, 0, accepted));
        assert!(pow_valid(&proof));
        assert_ne!(proof, pow_hash(&parent, 1, accepted), "proof commits to its miner");
        assert_ne!(proof, pow_hash(&pow_parent(1, 100_000, namespace), 0, accepted), "proof commits to its parent");
    }

    #[test]
    fn reduced_pow_stays_bound_to_parent_when_the_ring_fills() {
        network(0.3, 1e9, 1e9, 0.0, 19);
        for _ in 0..1000 {
            let before = g().state.net.next_id;
            advance(60.0);
            let s = &g().state;
            if s.net.next_id > before {
                let last = &s.net.blocks[((s.net.next_id as u64 - 1) % RING as u64) as usize];
                assert_eq!(last.parent, s.reserved[POW_PARENT]);
                assert_eq!(last.height, s.reserved[POW_HEIGHT] + 1.0);
                assert_eq!(last.node, s.reserved[POW_NODE]);
            }
        }
        assert!(g().state.net.next_id > RING as f64);
    }

    #[test]
    fn version_three_save_keeps_progress_and_migrates_only_once() {
        network(0.3, 0.0, 0.0, 0.0, 13);
        advance(600.0 * 20.0);
        let s = &mut g().state;
        s.reserved[1..].fill(0.0); // The spare slots of a pre-PoW version 3 save.
        s.pending = 1.25;
        let old = *s;
        assert_eq!(state_check(), 1);
        assert_eq!(g().state.pending, old.pending / POW_TRIALS_PER_BLOCK);
        assert_eq!(g().state.height, old.height);
        assert_eq!(g().state.earned_sat, old.earned_sat);
        assert_eq!(g().state.sim_time, old.sim_time);
        assert_eq!(g().state.rng, old.rng);
        assert_eq!(g().state.net.next_id, old.net.next_id);
        assert_eq!(g().state.reserved[POW_MARKER], 1.0);
        assert_eq!(state_check(), 1);
        assert_eq!(g().state.pending, old.pending / POW_TRIALS_PER_BLOCK);
        g().state.reserved[POW_NONCE] = f64::NAN;
        assert_eq!(state_check(), 0);
    }

    #[test]
    fn reduced_pow_keeps_attempts_across_frame_boundaries_and_reload() {
        network(0.3, 0.0, 0.0, 0.0, 42);
        let initial = g().state;
        advance(600.0 * 100.0);
        let whole = g().state;
        g().state = initial;
        for _ in 0..600 {
            advance(100.0);
            assert_eq!(state_check(), 1); // Same path used by host save/load.
        }
        let split = g().state;
        assert_eq!(whole.height, split.height);
        assert_eq!(whole.blocks_me, split.blocks_me);
        assert_eq!(whole.earned_sat, split.earned_sat);
        assert_eq!(whole.rng, split.rng);
        assert_eq!(whole.reserved, split.reserved);
        assert!((whole.pending - split.pending).abs() < 1e-10);
    }

    #[test]
    fn reduced_pow_keeps_poisson_variance_not_just_average_rate() {
        network(0.3, 0.0, 0.0, 0.0, 51);
        let mut sum = 0.0;
        let mut squares = 0.0;
        let n = 400;
        for _ in 0..n {
            let found = advance(600.0 * 100.0) as f64;
            sum += found;
            squares += found * found;
        }
        let mean = sum / n as f64;
        let variance = squares / n as f64 - mean * mean;
        assert!((mean - 100.0).abs() < 3.0, "mean {mean}");
        assert!((variance / mean - 1.0).abs() < 0.25, "mean {mean}, variance {variance}");
        let actual_share = get(3) / (get(3) + get(4));
        assert!((actual_share - 0.3).abs() < 0.01, "share {actual_share}");
    }

    #[test]
    fn mainnet_mean_interval_is_ten_minutes() {
        reset(7, 9);
        let p = &mut g().params;
        *p = [0.0; PARAM_COUNT];
        p[P_TARGET_S] = 600.0;
        p[P_WINDOW] = 2016.0;
        p[P_RETARGET_ON] = 1.0;
        p[P_NET_BASE_HS] = 1e15;
        p[P_SUBSIDY_ON] = 1.0;
        p[P_FEE_BONUS] = 1.0;
        set_chain(0.0, 1e15 * 600.0 / TWO_32, 0.0);
        let n = advance(600.0 * 20_000.0);
        assert!((n as f64 - 20_000.0).abs() < 600.0, "{n}");
        assert!(get(8) >= 9.0);
    }
    #[test]
    fn retarget_follows_hash_rate() {
        reset(1, 2);
        let p = &mut g().params;
        *p = [0.0; PARAM_COUNT];
        p[P_TARGET_S] = 600.0;
        p[P_WINDOW] = 2016.0;
        p[P_RETARGET_ON] = 1.0;
        p[P_NET_BASE_HS] = 4e15; // four times what the difficulty expects
        set_chain(0.0, 1e15 * 600.0 / TWO_32, 0.0);
        advance(600.0 * 2016.0);
        // The first window arrived ~4x too fast; difficulty must rise ~4x.
        assert!(get(9) > 3.0 && get(9) <= 4.0, "{}", get(9));
    }
    #[test]
    fn only_player_blocks_pay_and_halving_is_reported() {
        reset(3, 4);
        let p = &mut g().params;
        *p = [0.0; PARAM_COUNT];
        p[P_TARGET_S] = 600.0;
        p[P_WINDOW] = 2016.0;
        p[P_RETARGET_ON] = 1.0;
        p[P_NET_BASE_HS] = 1e12;
        p[P_PLAYER_HS] = 1e12;
        p[P_SUBSIDY_ON] = 1.0;
        p[P_FEE_BONUS] = 1.0;
        set_chain(209_900.0, 2e12 * 600.0 / TWO_32, 0.0);
        advance(600.0 * 300.0);
        assert!(get(1) >= 210_000.0);
        assert_eq!(get(10), 1.0);
        let me = get(3) as u64;
        let earned = get(6) as u64;
        assert!(me > 50);
        assert!(earned >= me * 1_250_000_000 && earned <= me * 5_000_000_000);
    }
    #[test]
    fn grind_finds_leading_zeros() {
        reset(5, 6);
        let msg = b"1:8:970328:alice@example.org::";
        unsafe { core::ptr::copy_nonoverlapping(msg.as_ptr(), input_ptr(), msg.len()) };
        let i = grind(msg.len() as u32, 0.0, 100_000, 8);
        assert!(i >= 0);
        assert!(leading_zero_bits(&g().out) >= 8);
    }

    /// Mainnet with real delays, for the network tests below.
    fn network(share: f64, lat_me: f64, lat_pool: f64, my_node: f64, seed: u32) {
        reset(seed, 77);
        let p = &mut g().params;
        *p = [0.0; PARAM_COUNT];
        p[P_TARGET_S] = 600.0;
        p[P_WINDOW] = 2016.0;
        p[P_RETARGET_ON] = 0.0;
        p[P_NET_BASE_HS] = 1e15 * (1.0 - share);
        p[P_PLAYER_HS] = 1e15 * share;
        p[P_SUBSIDY_ON] = 1.0;
        p[P_FEE_BONUS] = 1.0;
        p[P_LAT_ME] = lat_me;
        p[P_LAT_POOL] = lat_pool;
        p[P_MY_NODE] = my_node;
        set_chain(100_000.0, 1e15 * 600.0 / TWO_32, 0.0);
    }
    /// (accepted, stale) player blocks after `n` block intervals.
    fn play(n: f64) -> (f64, f64) {
        let mut left = n * 600.0;
        while left > 0.0 {
            advance(left.min(600.0 * 50.0));
            left -= 600.0 * 50.0;
        }
        (get(3), get(5))
    }
    #[test]
    fn invalid_player_blocks_do_not_advance_the_valid_chain() {
        network(1.0, 0.0, 0.0, 0.0, 7);
        g().params[P_STALE_P] = 1.0;
        g().params[P_RETARGET_ON] = 1.0;
        g().params[P_WINDOW] = 10.0;
        g().params[P_SIGNAL_ME] = 1.0;
        let difficulty = get(2);
        let found = advance(600.0 * 100.0);
        assert!(found > 0);
        assert_eq!(get(0), 600.0 * 100.0, "invalid work still consumes simulated time");
        assert_eq!(get(1), 100_000.0);
        assert_eq!(get(20), 100_000.0);
        assert_eq!(get(2), difficulty);
        assert_eq!(get(5), f64::from(found));
        for field in [3, 4, 6, 7, 8, 10, 15, 16] {
            assert_eq!(get(field), 0.0, "invalid blocks changed field {field}");
        }
        assert_eq!(g().state.event_seq, u64::from(found));
        assert!((found as usize) < EVENT_SLOTS);
        for row in &g().events[..found as usize] {
            assert_eq!(row[1], EV_STALE_ME);
            assert_eq!(row[2], 100_001.0);
            assert_eq!((row[3], row[4]), (0.0, 0.0));
        }
    }
    #[test]
    fn other_miners_keep_mining_while_player_blocks_are_invalid() {
        network(0.5, 0.0, 0.0, 0.0, 7);
        g().params[P_STALE_P] = 1.0;
        let found = advance(600.0 * 100.0);
        assert_eq!(get(0), 600.0 * 100.0);
        assert!(get(4) > 0.0 && get(5) > 0.0);
        assert_eq!(f64::from(found), get(4) + get(5));
        assert_eq!(get(1), 100_000.0 + get(4));
        assert_eq!(get(20), get(1));
        assert_eq!(get(3), 0.0);
        assert_eq!(get(6), 0.0);
    }
    #[test]
    fn no_delay_means_no_forks_and_blocks_are_final_at_once() {
        network(0.1, 0.0, 0.0, 0.0, 3);
        let (mine, stale) = play(20_000.0);
        assert_eq!(stale, 0.0);
        assert!((mine / 20_000.0 - 0.1).abs() < 0.01, "{mine}");
        assert_eq!(pending_blocks(), 0.0);
        assert_eq!(get(1), get(20), "every block is settled the moment it is found");
    }
    #[test]
    fn stale_blocks_come_out_of_the_delay_and_the_player_is_paid_once_every_node_agrees() {
        // Six seconds each way against ten minutes: about 2 % of races.
        network(0.05, 6.0, 6.0, 0.0, 11);
        let before = get(6);
        let (mine, stale) = play(60_000.0);
        let ratio = stale / (mine + stale);
        assert!(ratio > 0.008 && ratio < 0.035, "stale ratio {ratio}");
        assert!((mine + stale) / 60_000.0 > 0.045, "found about its share");
        assert!(get(6) - before >= mine * 50.0 * COIN / 8.0, "only accepted blocks pay");
        // A block is final once every node holds it: twelve seconds after
        // it is found, unless a rival shares its height.
        assert!(get(1) - get(20) >= 0.0 && get(1) - get(20) <= 3.0, "{} vs {}", get(1), get(20));
        // Left alone for an hour with nothing found, nothing stays pending.
        network(0.05, 6.0, 6.0, 0.0, 11);
        g().params[P_PLAYER_HS] = 0.0;
        g().params[P_NET_BASE_HS] = 0.0;
        advance(3600.0);
        assert_eq!(pending_blocks(), 0.0);
        // Twice the delay, about twice the stale blocks.
        network(0.05, 12.0, 12.0, 0.0, 11);
        let (m2, s2) = play(60_000.0);
        let r2 = s2 / (m2 + s2);
        assert!(r2 > ratio * 1.4, "{ratio} -> {r2}");
    }
    #[test]
    fn a_big_pool_loses_fewer_races_than_a_lone_node() {
        // Same hash rate, same delays: alone, or publishing through pool 1.
        network(0.02, 10.0, 10.0, 0.0, 5);
        let (m, s) = play(150_000.0);
        let solo = s / (m + s);
        network(0.02, 10.0, 10.0, 1.0, 5);
        let (m, s) = play(150_000.0);
        let pooled = s / (m + s);
        assert!(pooled < solo, "solo {solo}, in the pool {pooled}");
    }
    #[test]
    fn a_block_found_right_after_another_is_empty() {
        let fees = |empty_s: f64| {
            network(0.3, 2.0, 2.0, 0.0, 31);
            g().params[P_FEE_MEAN] = 1.0e8;
            g().params[P_EMPTY_S] = empty_s;
            let (mine, _) = play(40_000.0);
            get(7) / mine
        };
        let (full, quick) = (fees(0.0), fees(60.0));
        // One block in ten comes within a minute of the last: those pay no fees.
        let lost = 1.0 - quick / full;
        assert!(lost > 0.06 && lost < 0.14, "fees lost {lost}");
    }
    #[test]
    fn a_found_block_is_announced_first_and_paid_later() {
        network(0.5, 5.0, 5.0, 0.0, 21);
        let seq0 = g().state.event_seq;
        advance(600.0 * 40.0);
        let gl = g();
        let (mut found, mut paid, mut lost) = (0, 0, 0);
        for k in seq0..gl.state.event_seq {
            let row = gl.events[(k % EVENT_SLOTS as u64) as usize];
            if row[1] == EV_FOUND_ME { found += 1 }
            if row[1] == EV_BLOCK_ME { paid += 1 }
            if row[1] == EV_STALE_ME { lost += 1 }
        }
        assert!(found > 5);
        assert!(paid + lost <= found && found - paid - lost <= 3, "found {found}, paid {paid}, lost {lost}");
        assert_eq!(found - paid - lost, pending_blocks() as i32);
    }
}
