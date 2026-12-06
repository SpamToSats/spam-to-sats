//! Host side of the simulation core (see `core/src/lib.rs`).
//!
//! On Android and on a desktop the core runs as a WebAssembly module inside
//! an interpreter, sealed off from the rest of the game. In a browser the
//! whole game is already WebAssembly, so the same core is simply linked in
//! and called directly: same code, same numbers.


pub const P_PLAYER_HS: usize = 0;
pub const P_NET_BASE_HS: usize = 1;
pub const P_NET_BASE_TIME: usize = 2;
pub const P_NET_GROWTH: usize = 3;
pub const P_TARGET_S: usize = 4;
pub const P_WINDOW: usize = 5;
pub const P_RETARGET_ON: usize = 6;
pub const P_MIN_DIFF: usize = 7;
pub const P_STALE_P: usize = 8;
pub const P_FEE_MEAN: usize = 9;
pub const P_SUBSIDY_ON: usize = 10;
pub const P_SIGNAL_NET: usize = 11;
pub const P_SIGNAL_ME: usize = 12;
pub const P_FEE_BONUS: usize = 13;
pub const P_NET_CAP_HS: usize = 14;
pub const P_FOLLOW: usize = 15;
pub const P_REACT_HS: usize = 16;
pub const P_LAT_ME: usize = 17;
pub const P_LAT_POOL: usize = 18;
pub const P_MY_NODE: usize = 19;
pub const P_EMPTY_S: usize = 20;
pub const PARAM_COUNT: usize = 32;

pub const EV_BLOCK_NET: u8 = 1;
pub const EV_BLOCK_ME: u8 = 2;
pub const EV_STALE_ME: u8 = 3;
pub const EV_RETARGET: u8 = 4;
pub const EV_HALVING: u8 = 5;
pub const EV_SIGNAL_WINDOW: u8 = 6;
/// The player found a block: it pays once every node has accepted it.
pub const EV_FOUND_ME: u8 = 7;
/// A second block at a height that already had one.
pub const EV_FORK: u8 = 8;

pub const TWO_32: f64 = 4_294_967_296.0;

/// One event produced by the core.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub seq: u64,
    pub kind: u8,
    pub height: u64,
    pub a: f64,
    pub b: f64,
    pub time: f64,
    pub c: f64,
}

#[cfg(not(target_arch = "wasm32"))]
mod host {
    use super::*;
    use wasmi::{Caller, Engine, Linker, Memory, Module, Store, TypedFunc};

    pub struct Core {
        st: Store<()>,
        mem: Memory,
        f_params: u32,
        f_events: u32,
        f_input: u32,
        f_out: u32,
        f_state: u32,
        state_len: u32,
        slots: u32,
        reset: TypedFunc<(i32, i32), ()>,
        set_chain: TypedFunc<(f64, f64, f64), ()>,
        advance: TypedFunc<f64, i32>,
        grind: TypedFunc<(i32, f64, i32, i32), i32>,
        sample: TypedFunc<(f64, i32), f64>,
        get: TypedFunc<i32, f64>,
        seq: TypedFunc<(), f64>,
        check: TypedFunc<(), i32>,
        subsidy: TypedFunc<f64, f64>,
        net_rate: TypedFunc<(), f64>,
        random: TypedFunc<(), f64>,
        clear: TypedFunc<(), ()>,
        rounds: TypedFunc<i32, ()>,
        params: [f64; PARAM_COUNT],
    }

    impl Core {
        pub fn new(wasm: &[u8]) -> Result<Self, String> {
            let engine = Engine::default();
            let module = Module::new(&engine, wasm).map_err(|e| e.to_string())?;
            let mut st = Store::new(&engine, ());
            let mut linker = Linker::<()>::new(&engine);
            linker.func_wrap("env", "sha256", |mut caller: Caller<'_, ()>, input: i32, len: i32, output: i32| -> Result<(), wasmi::Error> {
                let memory = caller.get_export("memory").and_then(|e| e.into_memory()).ok_or_else(|| wasmi::Error::new("hash memory missing"))?;
                let start = input as u32 as usize;
                let len = len as u32 as usize;
                // The core hashes at most its 512-byte input buffer.
                if len > 512 {
                    return Err(wasmi::Error::new("hash input too large"));
                }
                let end = start.checked_add(len).ok_or_else(|| wasmi::Error::new("hash input overflow"))?;
                let data = memory.data(&caller).get(start..end).ok_or_else(|| wasmi::Error::new("hash input out of bounds"))?;
                let hash = atlas_core::sha256(data);
                memory.write(&mut caller, output as u32 as usize, &hash).map_err(|_| wasmi::Error::new("hash output out of bounds"))
            }).map_err(|e| e.to_string())?;
            let inst = linker
                .instantiate(&mut st, &module)
                .and_then(|i| i.start(&mut st))
                .map_err(|e| e.to_string())?;
            macro_rules! f {
                ($n:literal) => {
                    inst.get_typed_func(&st, $n).map_err(|e| format!("{}: {e}", $n))?
                };
            }
            let mem = inst.get_memory(&st, "memory").ok_or("core memory missing")?;
            let p: TypedFunc<(), i32> = f!("params_ptr");
            let e: TypedFunc<(), i32> = f!("events_ptr");
            let i: TypedFunc<(), i32> = f!("input_ptr");
            let o: TypedFunc<(), i32> = f!("out_ptr");
            let s: TypedFunc<(), i32> = f!("state_ptr");
            let sl: TypedFunc<(), i32> = f!("state_len");
            let es: TypedFunc<(), i32> = f!("event_slots");
            let mut core = Core {
                f_params: p.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                f_events: e.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                f_input: i.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                f_out: o.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                f_state: s.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                state_len: sl.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                slots: es.call(&mut st, ()).map_err(|e| e.to_string())? as u32,
                reset: f!("reset"),
                set_chain: f!("set_chain"),
                advance: f!("advance"),
                grind: f!("grind"),
                sample: f!("sample_successes"),
                get: f!("get"),
                seq: f!("event_seq"),
                check: f!("state_check"),
                subsidy: f!("subsidy"),
                net_rate: f!("network_rate"),
                random: f!("random_unit"),
                clear: f!("clear_counters"),
                rounds: f!("set_rounds"),
                params: [0.0; PARAM_COUNT],
                mem,
                st,
            };
            core.params[13] = 1.0;
            core.flush_params();
            Ok(core)
        }

        pub fn reset(&mut self, seed: u64) {
            let _ = self.reset.call(&mut self.st, (seed as u32 as i32, (seed >> 32) as u32 as i32));
        }
        pub fn set_chain(&mut self, height: u64, difficulty: f64, time: f64) {
            let _ = self.set_chain.call(&mut self.st, (height as f64, difficulty, time));
        }
        pub fn param(&self, i: usize) -> f64 {
            self.params[i]
        }
        pub fn set_param(&mut self, i: usize, v: f64) {
            self.params[i] = if v.is_finite() { v } else { 0.0 };
        }
        pub fn flush_params(&mut self) {
            let bytes: Vec<u8> = self.params.iter().flat_map(|x| x.to_le_bytes()).collect();
            let _ = self.mem.write(&mut self.st, self.f_params as usize, &bytes);
        }
        /// Advance simulated time. Parameters must have been flushed.
        pub fn advance(&mut self, dt: f64) -> u32 {
            self.advance.call(&mut self.st, dt).unwrap_or(0) as u32
        }
        pub fn get(&mut self, i: u32) -> f64 {
            self.get.call(&mut self.st, i as i32).unwrap_or(0.0)
        }
        pub fn time(&mut self) -> f64 {
            self.get(0)
        }
        pub fn height(&mut self) -> u64 {
            self.get(1) as u64
        }
        pub fn difficulty(&mut self) -> f64 {
            self.get(2)
        }
        pub fn subsidy_sat(&mut self, height: u64) -> u64 {
            self.subsidy.call(&mut self.st, height as f64).unwrap_or(0.0) as u64
        }
        pub fn network_rate(&mut self) -> f64 {
            self.net_rate.call(&mut self.st, ()).unwrap_or(0.0)
        }
        pub fn random(&mut self) -> f64 {
            self.random.call(&mut self.st, ()).unwrap_or(0.5)
        }
        /// 0 = SHA-1, 1 = SHA-256, 2 = double SHA-256 for the next `grind` calls.
        pub fn set_rounds(&mut self, n: u32) {
            let _ = self.rounds.call(&mut self.st, n as i32);
        }
        pub fn clear_counters(&mut self) {
            let _ = self.clear.call(&mut self.st, ());
        }
        pub fn event_seq(&mut self) -> u64 {
            self.seq.call(&mut self.st, ()).unwrap_or(0.0) as u64
        }
        /// Events with sequence number greater than `after`, oldest first. If the
        /// ring wrapped, only the most recent `slots` events are returned.
        pub fn events_after(&mut self, after: u64) -> Vec<Event> {
            let last = self.event_seq();
            if last <= after {
                return Vec::new();
            }
            let first = after.max(last.saturating_sub(u64::from(self.slots))) + 1;
            let data = self.mem.data(&self.st);
            let mut out = Vec::with_capacity((last - first + 1) as usize);
            for seq in first..=last {
                let slot = ((seq - 1) % u64::from(self.slots)) as usize;
                let base = self.f_events as usize + slot * 8 * 8;
                let r = |k: usize| {
                    let o = base + k * 8;
                    f64::from_le_bytes(data[o..o + 8].try_into().unwrap())
                };
                if r(0) as u64 != seq {
                    continue;
                }
                out.push(Event { seq, kind: r(1) as u8, height: r(2) as u64, a: r(3), b: r(4), time: r(5), c: r(6) });
            }
            out
        }
        /// Hash `prefix` + decimal counter for `count` counters starting at
        /// `start`. Returns the winning offset (if any) and the last hash.
        pub fn grind(&mut self, prefix: &[u8], start: u64, count: u32, bits: u32) -> (Option<u32>, [u8; 32]) {
            let len = prefix.len().min(480);
            let _ = self.mem.write(&mut self.st, self.f_input as usize, &prefix[..len]);
            let r = self.grind.call(&mut self.st, (len as i32, start as f64, count as i32, bits as i32)).unwrap_or(-1);
            let mut out = [0u8; 32];
            let _ = self.mem.read(&self.st, self.f_out as usize, &mut out);
            (if r >= 0 { Some(r as u32) } else { None }, out)
        }
        pub fn sample_successes(&mut self, trials: f64, bits: u32) -> u64 {
            self.sample.call(&mut self.st, (trials, bits as i32)).unwrap_or(0.0) as u64
        }
        pub fn state_bytes(&mut self) -> Vec<u8> {
            let mut v = vec![0u8; self.state_len as usize];
            let _ = self.mem.read(&self.st, self.f_state as usize, &mut v);
            v
        }
        /// Restore a saved state; the core migrates older version-3 attempt clocks.
        /// Returns false (and keeps the old one) if invalid.
        pub fn load_state(&mut self, bytes: &[u8]) -> bool {
            if bytes.len() != self.state_len as usize {
                return false;
            }
            let old = self.state_bytes();
            let _ = self.mem.write(&mut self.st, self.f_state as usize, bytes);
            if self.check.call(&mut self.st, ()).unwrap_or(0) == 1 {
                true
            } else {
                let _ = self.mem.write(&mut self.st, self.f_state as usize, &old);
                false
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod host {
    use super::*;
    use atlas_core as c;

    /// The core linked into this module. There is one game per page, so its
    /// single global state is all that is needed.
    pub struct Core {
        params: [f64; PARAM_COUNT],
    }

    impl Core {
        pub fn new(_wasm: &[u8]) -> Result<Self, String> {
            let mut core = Core { params: [0.0; PARAM_COUNT] };
            core.params[13] = 1.0;
            core.flush_params();
            Ok(core)
        }
        pub fn reset(&mut self, seed: u64) {
            c::reset(seed as u32, (seed >> 32) as u32);
        }
        pub fn set_chain(&mut self, height: u64, difficulty: f64, time: f64) {
            c::set_chain(height as f64, difficulty, time);
        }
        pub fn param(&self, i: usize) -> f64 {
            self.params[i]
        }
        pub fn set_param(&mut self, i: usize, v: f64) {
            self.params[i] = if v.is_finite() { v } else { 0.0 };
        }
        pub fn flush_params(&mut self) {
            unsafe { std::ptr::copy_nonoverlapping(self.params.as_ptr(), c::params_ptr(), PARAM_COUNT) };
        }
        /// Advance simulated time. Parameters must have been flushed.
        pub fn advance(&mut self, dt: f64) -> u32 {
            c::advance(dt)
        }
        pub fn get(&mut self, i: u32) -> f64 {
            c::get(i)
        }
        pub fn time(&mut self) -> f64 {
            self.get(0)
        }
        pub fn height(&mut self) -> u64 {
            self.get(1) as u64
        }
        pub fn difficulty(&mut self) -> f64 {
            self.get(2)
        }
        pub fn subsidy_sat(&mut self, height: u64) -> u64 {
            c::subsidy(height as f64) as u64
        }
        pub fn network_rate(&mut self) -> f64 {
            c::network_rate()
        }
        pub fn random(&mut self) -> f64 {
            c::random_unit()
        }
        /// 0 = SHA-1, 1 = SHA-256, 2 = double SHA-256 for the next `grind` calls.
        pub fn set_rounds(&mut self, n: u32) {
            c::set_rounds(n);
        }
        pub fn clear_counters(&mut self) {
            c::clear_counters();
        }
        pub fn event_seq(&mut self) -> u64 {
            c::event_seq() as u64
        }
        /// Events with sequence number greater than `after`, oldest first.
        pub fn events_after(&mut self, after: u64) -> Vec<Event> {
            let last = self.event_seq();
            if last <= after {
                return Vec::new();
            }
            let slots = u64::from(c::event_slots());
            let first = after.max(last.saturating_sub(slots)) + 1;
            let base = c::events_ptr();
            let mut out = Vec::with_capacity((last - first + 1) as usize);
            for seq in first..=last {
                let slot = ((seq - 1) % slots) as usize;
                let r = |k: usize| unsafe { *base.add(slot * 8 + k) };
                if r(0) as u64 != seq {
                    continue;
                }
                out.push(Event { seq, kind: r(1) as u8, height: r(2) as u64, a: r(3), b: r(4), time: r(5), c: r(6) });
            }
            out
        }
        /// Hash `prefix` + decimal counter for `count` counters starting at
        /// `start`. Returns the winning offset (if any) and the last hash.
        pub fn grind(&mut self, prefix: &[u8], start: u64, count: u32, bits: u32) -> (Option<u32>, [u8; 32]) {
            let len = prefix.len().min(480);
            let mut out = [0u8; 32];
            let r = unsafe {
                std::ptr::copy_nonoverlapping(prefix.as_ptr(), c::input_ptr(), len);
                let r = c::grind(len as u32, start as f64, count, bits);
                std::ptr::copy_nonoverlapping(c::out_ptr(), out.as_mut_ptr(), 32);
                r
            };
            (if r >= 0 { Some(r as u32) } else { None }, out)
        }
        pub fn sample_successes(&mut self, trials: f64, bits: u32) -> u64 {
            c::sample_successes(trials, bits) as u64
        }
        pub fn state_bytes(&mut self) -> Vec<u8> {
            let n = c::state_len() as usize;
            unsafe { std::slice::from_raw_parts(c::state_ptr(), n).to_vec() }
        }
        /// Restore a saved state; the core migrates older version-3 attempt clocks.
        /// Returns false (and keeps the old one) if invalid.
        pub fn load_state(&mut self, bytes: &[u8]) -> bool {
            if bytes.len() != c::state_len() as usize {
                return false;
            }
            let old = self.state_bytes();
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), c::state_ptr(), bytes.len()) };
            if c::state_check() == 1 {
                true
            } else {
                unsafe { std::ptr::copy_nonoverlapping(old.as_ptr(), c::state_ptr(), old.len()) };
                false
            }
        }
    }
}

pub use host::Core;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}
pub fn leading_zero_bits(h: &[u8; 32]) -> u32 {
    let mut n = 0;
    for b in h {
        if *b == 0 {
            n += 8;
        } else {
            n += b.leading_zeros();
            break;
        }
    }
    n
}

/// How the other miners' hash rate is split among the four pool nodes of the
/// core (the same figures as in `core/src/lib.rs`).
pub const POOL_SHARE: [f64; 4] = [0.34, 0.28, 0.22, 0.16];
