//! Short-lived visual effects. They are visual only: sounds are triggered by
//! explicit player actions, never by automatic mining.

#[derive(Clone, Debug)]
pub enum FxKind {
    Ripple,
    Digits { text: String, ok: bool, seed: u32 },
    Stamp { stamp: String, manual: bool },
    ChainLink { index: usize, manual: bool },
    BlockWin { height: u64, text: String },
    Stale { height: u64 },
    NetBlock { height: u64 },
    /// A workshop block collided with the previous one on the way.
    Collide,
    /// Your pool found a block and someone else's machine did it.
    PoolBlock { height: u64, text: String },
    /// A per-share payment trickling in (PPS pools).
    PoolTick { text: String, seed: u32 },
    Retarget { ratio: f64 },
    Halving { height: u64, from: u64, to: u64 },
    Achievement { title: String },
    Shake,
    Buy,
    /// Cheap geometric radial spark burst for milestones, records, and wins.
    Burst { color: &'static str, count: u8, seed: u32 },
    /// Floating highlight when a real manual hash gets many leading zero bits.
    NearMiss { bits: u32, record: bool },
    /// Time-travel transition between eras.
    Warp { from: String, to: String },
}

#[derive(Clone, Debug)]
pub struct Fx {
    pub kind: FxKind,
    pub at: i64,
    pub life: i64,
    pub x: f32,
    pub y: f32,
}

impl Fx {
    pub fn new(kind: FxKind, at: i64, life: i64) -> Self {
        Fx { kind, at, life, x: 195.0, y: 400.0 }
    }
    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.x = x;
        self.y = y;
        self
    }
    /// Progress 0..1.
    pub fn t(&self, now: i64) -> f32 {
        ((now - self.at) as f32 / self.life as f32).clamp(0.0, 1.0)
    }
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
pub fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}
pub fn ease_in(t: f32) -> f32 {
    t * t * t
}
/// Deterministic pseudo-random in 0..1 from an integer.
pub fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}
