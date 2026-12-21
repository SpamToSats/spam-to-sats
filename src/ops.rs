//! Pools, and the node and the miners going down.
//!
//! Solo mining needs your own node: if it is down, nothing mines. In a pool
//! the pool hands out the work, so only the machines that are down stop.
//! Faults happen on average every sixteen simulated hours, whether or not the
//! game is open. A watchdog turns a fault into a short automatic restart.
//!
//! All of it runs on the simulated clock of the core, like the chain itself:
//! a faster clock makes the whole world go faster, faults included. Timers
//! are simulated milliseconds (`sim_ms`).

use crate::data::*;
use crate::fx::{Fx, FxKind};
use crate::game::*;

/// Mean simulated time between faults of each kind (seconds).
pub const FAULT_MEAN_S: f64 = 16.0 * 3600.0;
/// Shortest gap between two faults of the same kind.
/// Extra miner faults for each kind of machine beyond the first.
pub const MIXED_FAULTS: f64 = 0.25;
pub const FAULT_MIN_S: f64 = 20.0 * 60.0;
/// Power cuts: about three a simulated year, a little more often than a
/// real site suffers.
pub const OUTAGE_MEAN_S: f64 = 120.0 * 86_400.0;
pub const OUTAGE_MIN_S: f64 = 20.0 * 86_400.0;
/// How long the power stays out (simulated seconds).
pub const OUTAGE_MIN_DUR_S: f64 = 2.0 * 3600.0;
pub const OUTAGE_MAX_DUR_S: f64 = 8.0 * 3600.0;
/// Internet outages: about one every three simulated days at first.
pub const NET_MEAN_S: f64 = 3.0 * 86_400.0;
pub const NET_MIN_S: f64 = 6.0 * 3600.0;
/// How long the connection stays down (simulated seconds).
pub const NET_MIN_DUR_S: f64 = 20.0 * 60.0;
pub const NET_MAX_DUR_S: f64 = 90.0 * 60.0;
/// Price of a device watchdog, in price-index units.
pub const WATCHDOG_COST: f64 = 0.25;

impl Game {
    pub fn rand01(&mut self) -> f64 {
        let mut x = self.s.ops_seed;
        if x == 0 {
            x = (self.s.started_at as u64) ^ 0x9E37_79B9_7F4A_7C15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.s.ops_seed = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    // ---------------------------------------------------------------
    // State
    // ---------------------------------------------------------------
    /// The miner runs apart from the node, so each can fail on its own.
    pub fn ext_miner(&self) -> bool {
        self.effects().any(|e| *e == Effect::ExtMiner)
    }
    pub fn node_watchdog(&self) -> bool {
        self.effects().any(|e| *e == Effect::Watchdog)
    }
    pub fn has_watchdog(&self, i: usize) -> bool {
        self.s.watchdogs.iter().any(|x| x == HARDWARE[i].id)
    }
    pub fn dev_down(&self, i: usize) -> bool {
        !self.s.dev_down.is_empty() && self.s.dev_down.iter().any(|x| x == HARDWARE[i].id)
    }
    pub fn anything_down(&self) -> bool {
        self.kind() == Kind::Main && (self.s.node_down || !self.s.dev_down.is_empty() || self.s.power_out_until > 0 || self.s.net_out_until > 0)
    }
    /// Solo you run your own node. In a pool there is none: the pool runs it.
    /// The exception is a pool where you build your own block templates.
    pub fn node_needed(&self) -> bool {
        match self.pool() {
            None => true,
            Some(p) => p.scheme == Scheme::Tides && self.has("sv2"),
        }
    }
    /// Solo with the node down: there is no block template to work on.
    pub fn mining_blocked(&self) -> bool {
        self.kind() == Kind::Main && self.s.node_down && !self.pool_active()
    }

    // ---------------------------------------------------------------
    // Faults
    // ---------------------------------------------------------------
    /// Mean real seconds between node crashes with what you have installed.
    pub fn node_fault_mean(&self) -> f64 {
        FAULT_MEAN_S * self.effects().fold(1.0, |m, e| if let Effect::NodeStable(x) = e { m * x } else { m })
    }
    pub fn miner_fault_mean(&self) -> f64 {
        FAULT_MEAN_S * self.simplicity() * self.effects().fold(1.0, |m, e| if let Effect::MinerStable(x) = e { m * x } else { m })
    }
    /// Kinds of machine running: each has its own drivers, firmware, spares
    /// and quirks.
    pub fn kinds_running(&self) -> usize {
        (0..HARDWARE.len()).filter(|&i| self.s.hw[i] > 0 && !self.is_retired(i)).count()
    }
    /// A simple site fails less: every kind of machine beyond the first adds
    /// a quarter more miner faults. Two kinds is the reference (×1).
    pub fn simplicity(&self) -> f64 {
        let n = self.kinds_running().max(1) as f64;
        (1.0 + MIXED_FAULTS) / (1.0 + MIXED_FAULTS * (n - 1.0))
    }
    /// Minutes a watchdog needs to bring something back.
    pub fn watchdog_minutes(&self) -> f64 {
        self.effects().fold(30.0, |m, e| if let Effect::WatchdogDelay(x) = e { m.min(*x) } else { m })
    }
    fn watchdog_ms(&self) -> i64 {
        (self.watchdog_minutes() * 60_000.0) as i64
    }
    /// The connection is down: no new work comes in and no block goes out.
    pub fn net_out(&self) -> bool {
        self.kind() == Kind::Main && self.s.net_out_until > 0
    }
    pub fn net_fault_mean(&self) -> f64 {
        NET_MEAN_S * self.effects().fold(1.0, |m, e| if let Effect::NetStable(x) = e { m * x } else { m })
    }
    pub fn net_short(&self) -> f64 {
        self.effects().fold(1.0, |m, e| if let Effect::NetShort(x) = e { m * x } else { m })
    }
    pub fn net_backup(&self) -> bool {
        self.effects().any(|e| *e == Effect::NetBackup)
    }
    pub fn has_ups(&self) -> bool {
        self.effects().any(|e| *e == Effect::Ups)
    }
    pub fn has_generator(&self) -> bool {
        self.effects().any(|e| *e == Effect::Generator)
    }
    /// The power is out and nothing at the site runs.
    pub fn power_out(&self) -> bool {
        self.kind() == Kind::Main && self.s.power_out_until > 0
    }
    /// The node runs on the Windows PC of 2009 until you move it.
    pub fn node_os(&self) -> &'static str {
        if self.has("linux") { "Linux" } else { "Windows" }
    }
    fn delay_ms(&mut self, mean_s: f64, min_s: f64) -> i64 {
        let u = self.rand01().max(1e-12);
        ((-u.ln() * mean_s).max(min_s) * 1000.0) as i64
    }
    /// The simulated clock, in milliseconds. Every fault timer uses it.
    pub fn sim_ms(&mut self) -> i64 {
        (self.core.time() * 1000.0) as i64
    }
    /// Real seconds until simulated time `at`, at the current clock speed.
    pub fn real_seconds_until(&mut self, at: i64) -> f64 {
        ((at - self.sim_ms()).max(0) as f64 / 1000.0) / f64::from(self.speed())
    }
    /// Make something fail right now (developer tools and tests):
    /// "node", "miner" or "power".
    pub fn force_fault(&mut self, what: &str, wall: i64) {
        let sim = self.sim_ms();
        match what {
            "node" => {
                self.s.node_down = false;
                self.s.node_back_at = 0;
                self.s.next_node_fault = sim;
            }
            "miner" => self.s.next_dev_fault = sim,
            "net" => self.s.next_net_fault = sim,
            _ => self.s.next_outage = sim,
        }
        self.fire_faults(wall, false, None);
    }
    /// Start the fault clocks that should be running and are not.
    pub fn arm_faults(&mut self, _wall: i64) {
        if self.kind() != Kind::Main {
            return;
        }
        let now = self.sim_ms();
        if !self.node_needed() {
            self.s.next_node_fault = 0;
        } else if self.s.next_node_fault == 0 && !self.s.node_down {
            let mean = self.node_fault_mean();
            self.s.next_node_fault = now + self.delay_ms(mean, FAULT_MIN_S);
        }
        // The pools chapter teaches it: the node goes down soon after the
        // goal asks you to bring it back.
        if self.era().id == "pools" && !self.s.visiting && self.node_needed() && !self.s.node_down && self.s.era_node_ups == 0 {
            let goals = self.era().goals;
            if self.current_goal().is_some_and(|i| goals[i].goal == Goal::NodeRestart) {
                let soon = now + (FAULT_MIN_S * 1000.0) as i64;
                if self.s.next_node_fault == 0 || self.s.next_node_fault > soon {
                    self.s.next_node_fault = soon;
                }
            }
        }
        if self.s.next_dev_fault == 0 && self.ext_miner() {
            let mean = self.miner_fault_mean();
            self.s.next_dev_fault = now + self.delay_ms(mean, FAULT_MIN_S);
        }
        if self.s.next_net_fault == 0 && self.s.net_out_until == 0 {
            let mean = self.net_fault_mean();
            self.s.next_net_fault = now + self.delay_ms(mean, NET_MIN_S);
        }
        if self.s.next_outage == 0 && self.s.power_out_until == 0 {
            self.s.next_outage = now + self.delay_ms(OUTAGE_MEAN_S, OUTAGE_MIN_S);
        }
    }
    /// When the next thing happens: a fault, a watchdog restart or the power
    /// coming back (simulated ms).
    pub fn next_fault(&self) -> Option<i64> {
        let s = &self.s;
        [s.next_node_fault, s.next_dev_fault, s.next_outage, s.node_back_at, s.power_out_until, s.next_net_fault, s.net_out_until].into_iter().chain(s.dev_back.iter().copied()).filter(|t| *t > 0).min()
    }
    /// Apply everything due by now on the simulated clock, in order. `wall`
    /// is only the real time stamped on the messages.
    pub fn fire_faults(&mut self, wall: i64, quiet: bool, mut sum: Option<&mut Away>) {
        if self.kind() != Kind::Main {
            return;
        }
        let upto = self.sim_ms();
        let mut changed = false;
        for _ in 0..256 {
            let Some(t) = self.next_fault().filter(|t| *t <= upto) else { break };
            self.fire_one(t, wall, quiet, sum.as_deref_mut());
            changed = true;
        }
        if changed {
            self.apply_params();
        }
    }
    fn fire_one(&mut self, t: i64, wall: i64, quiet: bool, mut sum: Option<&mut Away>) {
        let wd = self.watchdog_ms();
        let mins = self.watchdog_minutes();
        if self.s.net_out_until == t {
            self.s.net_out_until = 0;
            let mean = self.net_fault_mean();
            self.s.next_net_fault = t + self.delay_ms(mean, NET_MIN_S);
            if !quiet {
                self.feed_push(self.t("Vuelve internet: otra vez conectado a la red", "Internet is back: connected to the network again"), wall, 1);
            }
        } else if self.s.next_net_fault == t {
            self.s.next_net_fault = 0;
            self.s.net_outages += 1;
            if let Some(a) = sum.as_deref_mut() {
                a.net_outs += 1;
            }
            if self.net_backup() {
                let mean = self.net_fault_mean();
                self.s.next_net_fault = t + self.delay_ms(mean, NET_MIN_S);
                if !quiet {
                    self.feed_push(self.t("Corte de internet: la línea de respaldo toma el relevo", "Internet outage: the backup line takes over"), wall, 3);
                }
            } else {
                let dur = (NET_MIN_DUR_S + self.rand01() * (NET_MAX_DUR_S - NET_MIN_DUR_S)) * self.net_short();
                self.s.net_out_until = t + (dur * 1000.0) as i64;
                if !quiet {
                    self.alarm(self.t("¡Sin internet! Tus máquinas siguen encendidas, pero aisladas de la red.", "No internet! Your machines are on, but cut off from the network."), wall);
                }
            }
        } else if self.s.power_out_until == t {
            // The power is back.
            self.s.power_out_until = 0;
            self.s.next_outage = t + self.delay_ms(OUTAGE_MEAN_S, OUTAGE_MIN_S);
            if self.has_ups() {
                if !quiet {
                    self.feed_push(self.t("Vuelve la luz: todo arranca solo", "Power is back: everything starts by itself"), wall, 1);
                }
            } else {
                // A hard cut: everything has to be started again.
                self.node_box_hidden = false;
                if self.node_needed() {
                    self.s.node_down = true;
                    self.s.next_node_fault = 0;
                    self.s.node_back_at = if self.node_watchdog() { t + wd } else { 0 };
                }
                if self.ext_miner() {
                    for i in 0..HARDWARE.len() {
                        if self.s.hw[i] > 0 && !self.is_retired(i) && !self.dev_down(i) {
                            self.s.dev_down.push(HARDWARE[i].id.to_string());
                            self.s.dev_back.push(if self.has_watchdog(i) { t + wd } else { 0 });
                        }
                    }
                }
                if !quiet {
                    self.alarm(self.t("Vuelve la luz, pero todo quedó apagado.", "Power is back, but everything stayed off."), wall);
                }
            }
        } else if self.s.node_back_at == t {
            self.s.node_down = false;
            self.s.node_back_at = 0;
            self.s.auto_restarts += 1;
            self.s.era_node_ups += 1;
            if let Some(a) = sum.as_deref_mut() {
                a.auto += 1;
            }
            self.arm_faults(wall);
            if !quiet {
                self.feed_push(self.t("El watchdog ha reiniciado el nodo", "The watchdog has restarted the node"), wall, 1);
            }
        } else if let Some(k) = self.s.dev_back.iter().position(|b| *b == t) {
            let id = self.s.dev_down.remove(k);
            self.s.dev_back.remove(k);
            self.s.auto_restarts += 1;
            if let Some(a) = sum.as_deref_mut() {
                a.auto += 1;
            }
            if !quiet {
                let name = HARDWARE.iter().find(|h| h.id == id).map(|h| h.name.get(self.en())).unwrap_or("");
                self.feed_push(format!("{name}: {}", self.t("el watchdog lo ha reiniciado", "restarted by the watchdog")), wall, 1);
            }
        } else if self.s.next_node_fault == t {
            if !self.node_needed() {
                self.s.next_node_fault = 0;
                return;
            }
            if self.power_out() || self.s.node_down {
                let mean = self.node_fault_mean();
                self.s.next_node_fault = t + self.delay_ms(mean, FAULT_MIN_S);
                return;
            }
            self.s.node_down = true;
            self.s.next_node_fault = 0;
            if let Some(a) = sum.as_deref_mut() {
                a.node_fault = true;
            }
            self.node_box_hidden = false;
            if self.node_watchdog() {
                self.s.node_back_at = t + wd;
                if !quiet {
                    self.alarm(format!("{} {mins:.0} min.", self.t("El nodo se ha caído: el watchdog lo levanta en", "The node went down: the watchdog brings it back in")), wall);
                }
            } else {
                self.s.node_back_at = 0;
                if !quiet {
                    self.alarm(self.t("¡El nodo se ha caído!", "The node has gone down!"), wall);
                }
            }
        } else if self.s.next_dev_fault == t {
            let mean = self.miner_fault_mean();
            self.s.next_dev_fault = t + self.delay_ms(mean, FAULT_MIN_S);
            if self.power_out() {
                return;
            }
            let up: Vec<usize> = (0..HARDWARE.len()).filter(|&i| self.s.hw[i] > 0 && !self.is_retired(i) && !self.dev_down(i)).collect();
            if up.is_empty() {
                return;
            }
            let i = up[((self.rand01() * up.len() as f64) as usize).min(up.len() - 1)];
            let name = HARDWARE[i].name.get(self.en());
            self.s.dev_down.push(HARDWARE[i].id.to_string());
            self.s.dev_back.push(if self.has_watchdog(i) { t + wd } else { 0 });
            if let Some(a) = sum.as_deref_mut() {
                a.dev_faults += 1;
            }
            self.node_box_hidden = false;
            if !quiet {
                let tail = if self.has_watchdog(i) { format!("{} {mins:.0} min", self.t("parado: el watchdog lo levanta en", "stopped: the watchdog brings it back in")) } else { self.t("los mineros se han parado", "the miners have stopped") };
                self.alarm(format!("{name}: {tail}"), wall);
            }
        } else if self.s.next_outage == t {
            self.s.next_outage = 0;
            self.s.outages += 1;
            if let Some(a) = sum.as_deref_mut() {
                a.outage = true;
                a.outages += 1;
            }
            if self.has_generator() {
                self.s.next_outage = t + self.delay_ms(OUTAGE_MEAN_S, OUTAGE_MIN_S);
                if !quiet {
                    self.feed_push(self.t("Apagón en la zona: el generador arranca y sigues minando", "Power cut in the area: the generator starts and you keep mining"), wall, 3);
                }
            } else {
                let dur = OUTAGE_MIN_DUR_S + self.rand01() * (OUTAGE_MAX_DUR_S - OUTAGE_MIN_DUR_S);
                self.s.power_out_until = t + (dur * 1000.0) as i64;
                if !quiet {
                    self.alarm(self.t("¡Apagón! Se ha ido la luz en toda la instalación.", "Power cut! The whole site has lost power."), wall);
                }
            }
        } else {
            // Unknown timer: drop it so the loop cannot spin.
            self.s.dev_back.retain(|b| *b != t);
        }
    }
    /// For the phone notification while the game is closed: real seconds
    /// until something at the farm needs the player, then the title and the
    /// text, one per line. Empty when nothing will need them: no fault within
    /// the time the game settles while away, or watchdogs that deal with it.
    pub fn node_alert(&mut self) -> String {
        if self.kind() != Kind::Main {
            return String::new();
        }
        // Everything that can stop and wait for a hand: (when, title, text).
        let mut due: Vec<(f64, String, String)> = Vec::new();
        if self.node_needed() && !self.node_watchdog() {
            let text = if self.pool_active() {
                self.t("Sin tu nodo no construyes tus propias plantillas. Entra y reinícialo.", "Without your node you cannot build your own templates. Come back and restart it.")
            } else {
                self.t("Sin nodo no minas: la red sigue sin ti. Entra y reinícialo.", "No node, no mining: the network goes on without you. Come back and restart it.")
            };
            let title = self.t("El nodo se ha caído", "Your node is down");
            if self.s.node_down {
                due.push((0.0, title, text));
            } else if self.s.next_node_fault > 0 {
                due.push((self.real_seconds_until(self.s.next_node_fault), title, text));
            }
        }
        // A kind of miner with no watchdog of its own.
        let unwatched = (0..HARDWARE.len()).any(|i| self.s.hw[i] > 0 && !self.is_retired(i) && !self.has_watchdog(i));
        if self.ext_miner() && unwatched {
            let title = self.t("Mineros parados", "Miners stopped");
            let text = self.t("Parte de tu granja ha dejado de hacer hashes. Entra y reiníciala.", "Part of your farm has stopped hashing. Come back and restart it.");
            if self.s.dev_back.iter().any(|b| *b == 0) && !self.s.dev_down.is_empty() {
                due.push((0.0, title, text));
            } else if self.s.next_dev_fault > 0 {
                due.push((self.real_seconds_until(self.s.next_dev_fault), title, text));
            }
        }
        // A power cut with nothing to ride it out.
        if !self.has_generator() {
            let title = self.t("Apagón en tu instalación", "Power cut at your site");
            let text = if self.has_ups() {
                self.t("No hay luz: nada mina hasta que vuelva. Arrancará todo solo.", "No power: nothing mines until it is back. Everything will start by itself.")
            } else {
                self.t("No hay luz. Cuando vuelva habrá que arrancarlo todo a mano.", "No power. When it returns everything will need starting by hand.")
            };
            if self.power_out() {
                due.push((0.0, title, text));
            } else if self.s.next_outage > 0 {
                due.push((self.real_seconds_until(self.s.next_outage), title, text));
            }
        }
        let cap = self.offline_cap();
        match due.into_iter().filter(|d| d.0 <= cap).min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)) {
            Some((secs, title, text)) => format!("{secs:.0}\n{title}\n{text}"),
            None => String::new(),
        }
    }
    /// Whether the big "your node is down" box should be on screen.
    pub fn node_box(&self) -> bool {
        self.kind() == Kind::Main && (self.s.node_down || !self.s.dev_down.is_empty()) && !self.power_out() && !self.node_box_hidden
    }
    fn alarm(&mut self, text: String, now: i64) {
        self.fx.push(Fx::new(FxKind::Shake, now, 450));
        self.feed_push(text.clone(), now, 2);
        self.toast(text, now, 2);
    }
    pub fn restart_node(&mut self, now: i64) -> bool {
        if !self.s.node_down || self.power_out() {
            return false;
        }
        self.s.node_down = false;
        self.s.node_back_at = 0;
        self.s.next_node_fault = 0;
        self.s.restarts += 1;
        self.s.era_node_ups += 1;
        self.arm_faults(now);
        self.apply_params();
        self.feed_push(self.t("Nodo reiniciado: sincronizado y minando", "Node restarted: in sync and mining"), now, 1);
        true
    }
    pub fn restart_dev(&mut self, i: usize, now: i64) -> bool {
        if i >= HARDWARE.len() || self.power_out() {
            return false;
        }
        let Some(k) = self.s.dev_down.iter().position(|x| x == HARDWARE[i].id) else { return false };
        self.s.dev_down.remove(k);
        if k < self.s.dev_back.len() {
            self.s.dev_back.remove(k);
        }
        self.s.restarts += 1;
        self.apply_params();
        self.feed_push(format!("{}: {}", HARDWARE[i].name.get(self.en()), self.t("otra vez en marcha", "running again")), now, 1);
        true
    }
    /// When the watchdog will bring this kind of miner back, if it has one.
    pub fn dev_back_at(&self, i: usize) -> i64 {
        self.s.dev_down.iter().position(|x| x == HARDWARE[i].id).and_then(|k| self.s.dev_back.get(k).copied()).unwrap_or(0)
    }
    /// Restart everything that is down. Returns how many things came back.
    pub fn restart_all(&mut self, now: i64) -> u32 {
        let mut n = self.restart_node(now) as u32;
        for i in 0..HARDWARE.len() {
            n += self.restart_dev(i, now) as u32;
        }
        if n > 0 {
            self.check_achievements(now);
        }
        n
    }
    pub fn watchdog_price(&mut self) -> u64 {
        ((WATCHDOG_COST * self.price_index() * 1e8).round() as u64).max(1)
    }
    pub fn can_buy_watchdog(&self, i: usize) -> bool {
        i < HARDWARE.len() && self.node_watchdog() && self.s.hw[i] > 0 && !self.is_retired(i) && !self.has_watchdog(i)
    }
    pub fn buy_watchdog(&mut self, i: usize, now: i64) -> bool {
        if !self.can_buy_watchdog(i) {
            return false;
        }
        let price = self.watchdog_price();
        if self.s.wallet < price {
            return false;
        }
        self.s.wallet -= price;
        self.s.watchdogs.push(HARDWARE[i].id.to_string());
        self.toast(format!("Watchdog · {} ✓", HARDWARE[i].name.get(self.en())), now, 1);
        true
    }

    // ---------------------------------------------------------------
    // Pools
    // ---------------------------------------------------------------
    pub fn pool_unlocked(&mut self, i: usize) -> bool {
        self.kind() == Kind::Main && i < POOLS.len() && self.core.height() >= POOLS[i].height
    }
    pub fn pools_open(&mut self) -> bool {
        self.pool_unlocked(0)
    }
    /// The pool you are mining in, if any.
    pub fn pool(&self) -> Option<&'static PoolDef> {
        if self.s.pool_on && self.kind() == Kind::Main {
            POOLS.iter().find(|p| p.id == self.s.pool)
        } else {
            None
        }
    }
    pub fn pool_active(&self) -> bool {
        self.pool().is_some()
    }
    pub fn go_solo(&mut self, now: i64) {
        if self.s.pool_on {
            self.pps_settle();
            self.s.pool_on = false;
            self.reset_luck_streaks();
            // Back to your own node: it starts up fresh.
            self.s.node_down = false;
            self.s.node_back_at = 0;
            self.s.next_node_fault = 0;
            self.arm_faults(now);
            self.apply_params();
            self.feed_push(self.t("Minas en solitario con tu nodo", "You mine solo with your node"), now, 3);
        }
    }
    /// The pool node (1 to 4) that publishes your blocks under this scheme.
    pub fn pool_node_of(&self, p: &PoolDef) -> usize {
        let n = self.s.pool_node as usize;
        let roster = pool_roster(self.era().id);
        if (1..=4).contains(&n) && roster[n - 1].1.iter().any(|o| o.scheme == p.scheme) {
            return n;
        }
        // Not chosen by name: the first pool of the era that offers it, or
        // (if none does) a node by the order of the schemes.
        roster.iter().position(|r| r.1.iter().any(|o| o.scheme == p.scheme)).map(|k| k + 1).unwrap_or_else(|| POOLS.iter().position(|q| q.id == p.id).unwrap_or(0) % 4 + 1)
    }
    /// What the pool you are in (or would be in) charges for this scheme
    /// in this era, if a real pool offers it.
    pub fn offer_of(&self, p: &PoolDef) -> Option<&'static Offer> {
        let roster = pool_roster(self.era().id);
        roster[self.pool_node_of(p) - 1].1.iter().find(|o| o.scheme == p.scheme)
    }
    /// Join one of the era's real pools (node 1 to 4) under scheme `i`, if
    /// that pool offers it.
    pub fn join_offer(&mut self, node: usize, i: usize, now: i64) -> bool {
        let roster = pool_roster(self.era().id);
        if !(1..=4).contains(&node) || i >= POOLS.len() || !roster[node - 1].1.iter().any(|o| o.scheme == POOLS[i].scheme) || !self.pool_unlocked(i) {
            return false;
        }
        self.s.pool_node = node as u8;
        self.join_pool(i, now)
    }
    /// A new chapter brings other pools. Stay with yours if it is still
    /// among the big ones and still pays the same way; otherwise move to
    /// one that does, or go back to your own node.
    pub fn pool_follow(&mut self, old_name: Option<&'static str>, now: i64) {
        let Some(p) = self.pool() else { return };
        let roster = pool_roster(self.era().id);
        let offers = |k: usize| roster[k].1.iter().any(|o| o.scheme == p.scheme);
        let same = (0..4).find(|&k| Some(roster[k].0) == old_name && !roster[k].0.is_empty() && offers(k));
        match same.or_else(|| (0..4).find(|&k| offers(k))) {
            Some(k) => {
                self.s.pool_node = k as u8 + 1;
                if same.is_none() && !roster[k].0.is_empty() {
                    let msg = if self.en() { format!("Years have passed: you now mine in {}, which pays the same way", roster[k].0) } else { format!("Han pasado años: ahora minas en {}, que paga del mismo modo", roster[k].0) };
                    self.feed_push(msg, now, 3);
                }
            }
            None if roster.iter().any(|r| !r.1.is_empty()) => {
                // No big pool pays that way any more.
                self.s.pool_on = false;
                self.s.pool_node = 0;
                self.reset_luck_streaks();
                let msg = self.t("Ningún pool grande paga ya como el tuyo: vuelves a minar en solitario hasta que elijas otro.", "No big pool pays the way yours did any more: you are back to solo mining until you pick another.");
                self.feed_push(msg, now, 2);
            }
            None => {}
        }
    }
    pub fn join_pool(&mut self, i: usize, now: i64) -> bool {
        if !self.pool_unlocked(i) {
            return false;
        }
        self.pps_settle();
        self.s.pool_on = true;
        self.s.pool = POOLS[i].id.to_string();
        self.s.era_pool_joined = true;
        self.reset_luck_streaks();
        if !self.node_needed() {
            // No node of your own in a pool: nothing of it can be down.
            self.s.node_down = false;
            self.s.node_back_at = 0;
            self.s.next_node_fault = 0;
        }
        self.apply_params();
        self.feed_push(format!("{} {}", self.t("Minas en", "You mine in"), POOLS[i].name.get(self.en())), now, 3);
        true
    }
    /// You build the block template yourself (needs your node up).
    pub fn own_templates(&self, p: &PoolDef) -> bool {
        p.scheme == Scheme::Tides && self.has("sv2") && !self.s.node_down
    }
    pub fn pool_fee(&self, p: &PoolDef) -> f64 {
        self.pool_fee_with(p, self.offer_of(p).map(|o| o.fee))
    }
    /// The fee under scheme `p` in a pool that charges `fee` for it (the
    /// scheme's usual fee if no real pool is given).
    pub fn pool_fee_with(&self, p: &PoolDef, fee: Option<f64>) -> f64 {
        let fee = fee.unwrap_or(p.fee);
        if self.own_templates(p) { TEMPLATE_FEE.min(fee) } else { fee }
    }
    /// Chance that work done through the pool ends in a block that loses.
    pub fn pool_stale(&self) -> f64 {
        if self.unpatched() {
            return 1.0;
        }
        self.stale_p() * self.effects().fold(POOL_STALE, |m, e| if let Effect::PoolLink(x) = e { m * x } else { m })
    }
    /// Subsidy and fee part (satoshis) of a block at `height`, as this pool
    /// shares it out.
    pub fn pool_block_value(&mut self, p: &PoolDef, height: u64) -> (f64, f64) {
        let sub = self.core.subsidy_sat(height) as f64;
        let fee = self.fee_btc_now() * 1e8;
        let fee = match p.scheme {
            Scheme::Pps => 0.0,
            _ if self.own_templates(p) => fee * self.fee_mult(),
            _ => fee,
        };
        (sub, fee)
    }
    /// Your share of the network with the machines that are up, even if the
    /// node is down (for comparing pool and solo).
    pub fn gear_share(&mut self) -> f64 {
        let me = self.gear_rate() * (1.0 + self.overclock);
        let others = self.others_rate();
        if me + others <= 0.0 { 0.0 } else { me / (me + others) }
    }
    /// Expected satoshis per network block in pool `p`.
    pub fn pool_per_block(&mut self, p: &PoolDef) -> f64 {
        let h = self.core.height() + 1;
        let (sub, fee) = self.pool_block_value(p, h);
        self.gear_share() * (sub + fee) * (1.0 - self.pool_fee(p)) * (1.0 - self.pool_stale())
    }
    /// The same, in a pool that charges `pool_fee` for this scheme.
    pub fn pool_per_block_at(&mut self, p: &PoolDef, pool_fee: f64) -> f64 {
        let h = self.core.height() + 1;
        let (sub, fee) = self.pool_block_value(p, h);
        self.gear_share() * (sub + fee) * (1.0 - self.pool_fee_with(p, Some(pool_fee))) * (1.0 - self.pool_stale())
    }
    /// Expected satoshis per network block mining solo.
    pub fn solo_per_block(&mut self) -> f64 {
        let h = self.core.height() + 1;
        let reward = self.core.subsidy_sat(h) as f64 + self.fee_btc_now() * 1e8 * self.fee_mult();
        self.gear_share() * (1.0 - self.stale_p()) * reward
    }
    /// Your part of the pool's hash rate.
    pub fn pool_part(&mut self, p: &PoolDef) -> f64 {
        let me = self.gear_rate() * (1.0 + self.overclock);
        let others = self.others_rate();
        if me <= 0.0 { 0.0 } else { me / (me + p.share * others) }
    }
    /// Network blocks between two payments, on average.
    pub fn pool_blocks_per_pay(&mut self, p: &PoolDef) -> f64 {
        if !p.lumpy() {
            return 1.0;
        }
        let share = self.gear_share();
        1.0 / (share + (1.0 - share) * p.share).max(1e-12)
    }
    /// One network block seen from inside the pool. `who`: 0 another miner's
    /// block, 1 found by your machines, 2 found by yours but stale.
    /// Returns (satoshis paid to you, whether it was a block of the pool).
    pub fn pool_block(&mut self, who: u8, height: u64, now: i64) -> (u64, bool) {
        let Some(p) = self.pool() else { return (0, false) };
        let me = self.gear_rate() * (1.0 + self.overclock);
        let others = self.others_rate();
        if me <= 0.0 || me + others <= 0.0 {
            return (0, false);
        }
        if p.scheme == Scheme::Tides && (SPLIT_BLOCK..SPLIT_BLOCK + SPLIT_BLOCKS).contains(&height) {
            // August 2026: the pool spent some 18 hours on the minority chain.
            if !self.s.split_seen {
                self.s.split_seen = true;
                let msg = self.t("Tu pool está minando la cadena minoritaria: ese trabajo no cobra.", "Your pool is mining the minority chain: that work earns nothing.");
                self.feed_push(msg.clone(), now, 2);
                self.toast(msg, now, 2);
            }
            return (0, false);
        }
        let lost = self.pool_stale();
        // Whose block was it? Yours, another member's, or not the pool's.
        let pool_block = who == 1 || (who == 0 && self.rand01() < p.share * (1.0 - lost));
        if pool_block {
            self.s.pool_blocks += 1;
            self.s.era_pool_blocks += 1;
        }
        if !p.lumpy() {
            // Per-share pools pay for the work done since the last network
            // block (`pool_work`), whoever found this one.
            self.pps_settle();
            return (0, pool_block);
        }
        if !pool_block {
            return (0, false);
        }
        let (sub, fee) = self.pool_block_value(p, height);
        let keep = 1.0 - self.pool_fee(p);
        let part = me / (me + p.share * others);
        let pay = (sub + fee) * part * keep;
        self.pool_credit(pay, fee * part * keep);
        (pay as u64, true)
    }
    /// A per-share pool pays for `sim_dt` simulated seconds of your hashing:
    /// what that work is worth on average, block or no block.
    pub fn pool_work(&mut self, sim_dt: f64, show: bool) {
        let Some(p) = self.pool() else { return };
        if p.lumpy() || sim_dt <= 0.0 {
            return;
        }
        let me = self.gear_rate() * (1.0 + self.overclock);
        let diff = self.core.difficulty();
        if me <= 0.0 || diff <= 0.0 {
            return;
        }
        let blocks = me * sim_dt / (diff * crate::sim::TWO_32);
        let h = self.core.height() + 1;
        let (sub, fee) = self.pool_block_value(p, h);
        let keep = (1.0 - self.pool_fee(p)) * (1.0 - self.pool_stale());
        // The pool keeps count of the work; it pays at the next network block.
        let _ = show;
        self.s.pps_due += blocks * (sub + fee) * keep;
        self.s.pps_due_fee += blocks * fee * keep;
    }
    /// Pay out what a per-share pool owes for the work done since the last
    /// network block. Returns the satoshis paid.
    pub fn pps_settle(&mut self) -> u64 {
        let (pay, fee) = (self.s.pps_due, self.s.pps_due_fee);
        self.s.pps_due = 0.0;
        self.s.pps_due_fee = 0.0;
        if pay <= 0.0 {
            return 0;
        }
        self.pool_credit(pay, fee);
        self.pps_acc += pay;
        pay as u64
    }
    fn pool_credit(&mut self, pay: f64, fee_part: f64) {
        // Paid over Lightning, nothing is lost to on-chain payout costs.
        let pay = pay * self.effects().fold(1.0, |m, e| if let Effect::PoolPay(x) = e { m * x } else { m });
        self.s.pool_carry += pay;
        let whole = self.s.pool_carry.floor();
        self.s.pool_carry -= whole;
        let sat = whole as u64;
        self.s.wallet += sat;
        self.s.total_earned += sat;
        self.s.total_pool += sat;
        self.s.total_fees += fee_part as u64;
        self.s.era_pool_fees += fee_part as u64;
        self.s.pool_last = pay as u64;
    }
    /// SHA-256d attempts per auxiliary chain; no BTC block or payout is required.
    pub fn merged_work(&mut self, sim_dt: f64, me: f64) {
        if self.kind() != Kind::Main || !self.has("merged") || sim_dt <= 0.0 || me <= 0.0 {
            return;
        }
        let difficulty = self.core.difficulty() * crate::sim::TWO_32;
        if !difficulty.is_finite() || difficulty <= 0.0 || !me.is_finite() || !sim_dt.is_finite() {
            return;
        }
        if !self.s.merged_pow {
            for pending in &mut self.s.merged_pending {
                *pending /= atlas_core::POW_TRIALS_PER_BLOCK;
            }
            self.s.merged_pow = true;
        }
        let h = self.core.height();
        let reward = self.core.subsidy_sat(h + 1) as f64 + self.fee_btc_now() * 1e8;
        let pool = self.pool();
        let (hashes, part) = match pool {
            Some(p) => {
                let total = me + self.others_rate() * p.share;
                (total, me / total * (1.0 - self.pool_fee(p)))
            }
            None => (me, 1.0),
        };
        for (i, m) in MERGED.iter().enumerate() {
            let bonus = merged_rate(m, h);
            if bonus <= 0.0 || !self.merged_available(m.id) {
                continue;
            }
            // shortcut: calibrated work ratios replace full auxiliary networks;
            // use per-chain difficulty histories if those networks become playable.
            let mut work = hashes * sim_dt / difficulty * m.work_factor;
            if !work.is_finite() || work <= 0.0 {
                continue;
            }
            let mut need = self.s.merged_pending[i];
            if !need.is_finite() || need <= 0.0 {
                need = -(1.0 - self.rand01().max(f64::EPSILON)).ln() / atlas_core::POW_TRIALS_PER_BLOCK;
            }
            let mut found = 0u64;
            while work >= need {
                work -= need;
                if self.s.merged_tip[i] == [0; 32] {
                    self.s.merged_tip[i] = atlas_core::sha256d(&self.s.started_at.to_le_bytes());
                }
                let nonce = self.s.merged_nonce[i];
                self.s.merged_nonce[i] = nonce.wrapping_add(1);
                let hash = atlas_core::pow_hash(&self.s.merged_tip[i], i as u64, nonce);
                if atlas_core::pow_valid(&hash) {
                    self.s.merged_tip[i] = hash;
                    found = found.saturating_add(1);
                }
                // shortcut: extreme legacy batches aggregate counts; replay every
                // proof instead if auxiliary chain history becomes player-visible.
                if work >= 10_000.0 {
                    let u = (1.0 - self.rand01()).max(f64::EPSILON);
                    let z = (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * self.rand01()).cos();
                    found = found.saturating_add((work + work.sqrt() * z).round().max(0.0) as u64);
                    work = 0.0;
                }
                need = -(1.0 - self.rand01().max(f64::EPSILON)).ln() / atlas_core::POW_TRIALS_PER_BLOCK;
            }
            self.s.merged_pending[i] = need - work;
            if found == 0 {
                continue;
            }
            self.s.merged_blocks[i] = self.s.merged_blocks[i].saturating_add(found);
            let value = found as f64 * reward * bonus / m.work_factor * part;
            if pool.is_some() {
                // Auxiliary payouts are proportional even if BTC uses PPS/FPPS.
                self.merged_release(value);
            } else if let Some((_, amount)) = self.s.immature_merged.last_mut().filter(|(at, _)| *at == h) {
                *amount += value;
            } else {
                self.s.immature_merged.push((h, value));
            }
        }
    }
    /// Merged-mined coins worth `v` satoshis that can be sold now: the
    /// auto-dumper sells them at once, otherwise they wait in the bag.
    pub fn merged_release(&mut self, v: f64) {
        if v <= 0.0 {
            return;
        }
        if self.autodump() {
            self.s.wallet += v as u64;
            self.s.total_merged += v as u64;
        } else {
            self.s.merged_bag += v;
        }
    }
}
