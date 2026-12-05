//! Pacing bot: plays the whole campaign like a "normal" player and reports how
//! many real days each era takes. Run: cargo run --release --example pacing
use hash_atlas::data::*;
use hash_atlas::game::*;

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn act(g: &mut Game, now: i64) {
    for _ in 0..400 {
        let mut did = false;
        if g.page == Page::Cinema {
            g.page = Page::Mine;
        }
        g.era_card_seen = true;
        g.away = None;
        if g.era_complete() && !g.s.done {
            g.advance_era(now);
            g.page = Page::Mine;
            did = true;
        }
        if g.restart_all(now) > 0 {
            did = true;
        }
        for i in 0..HARDWARE.len() {
            if g.buy_watchdog(i, now) {
                did = true;
            }
        }
        // The pools chapter: solo first, then the pool when the goals ask.
        let lesson = if g.era().id == "pools" { g.current_goal() } else { None };
        let want_pool = match lesson {
            Some(i) if i < 3 => false,
            Some(3) | Some(4) => true,
            _ => std::env::var("POOL").is_ok(),
        };
        if g.kind() == Kind::Main && g.s.pool_on && !want_pool && (lesson.is_some() || std::env::var("POOL").is_err()) {
            g.go_solo(now);
            did = true;
        }
        if want_pool && g.kind() == Kind::Main && !g.s.pool_on {
            let best = (0..POOLS.len()).rev().find(|&i| g.pool_unlocked(i) && POOLS[i].id != "pps");
            if let Some(i) = best {
                g.join_pool(i, now);
            }
        }
        let era_now = g.s.era;
        for r in RESEARCH.iter().filter(|r| r.era <= era_now) {
            if g.buy_research(r.id, now) {
                did = true;
            }
        }
        if g.kind() == Kind::Mail && g.has("stamper") && !g.s.replay_done {
            did |= g.replay_answer(2, now);
        }
        if g.kind() == Kind::Tempo && (g.s.tempo_tried.len() as usize) < TEMPO_INTERVALS.len() {
            let next = g.s.tempo_tried.len() as u8;
            did |= g.tempo_set(next);
        }
        if g.exploit_pending() {
            g.exploit_finish(now);
            did = true;
        }
        if g.kind() == Kind::Chain {
            did |= g.tamper(now);
        }
        if g.kind() == Kind::Main {
            for sd in SPEEDS {
                if !g.s.speeds.contains(&sd.x) {
                    if let Some(p) = g.speed_price(sd.x) {
                        if p <= g.s.wallet && g.buy_speed(sd.x, now) {
                            did = true;
                        }
                    }
                }
            }
            let best = *g.s.speeds.iter().max().unwrap();
            if g.s.speed != best {
                g.buy_speed(best, now);
            }
            // Newest hardware first.
            let newest = (0..HARDWARE.len()).filter(|&i| g.hw_on_sale(i)).max_by_key(|&i| HARDWARE[i].era);
            if let Some(i) = newest {
                if g.power_on() {
                    // Machines left without power only break down: out.
                    let on = g.powered();
                    for j in 0..HARDWARE.len() {
                        if j != i && g.s.hw[j] > 0 && on[j] < 0.5 && g.can_retire(j) {
                            g.retire_hw(j);
                            did = true;
                        }
                    }
                    if !g.lot_fits(i) && g.buy_power(now) {
                        did = true;
                    }
                }
                if g.buy_hw(i, now) {
                    did = true;
                }
            }
        }
        if !did {
            break;
        }
    }
}

fn main() {
    let dir = std::env::temp_dir().join("atlas-pacing");
    let _ = std::fs::remove_dir_all(&dir);
    let mut now: i64 = 1_800_000_000_000 + 8 * 3_600_000;
    let start = now - 8 * 3_600_000;
    let mut g = Game::open(dir.to_str().unwrap(), "en", WASM, now).unwrap();
    g.page = Page::Mine;
    let mut era_start = now;
    let mut last_era = 0;
    let day = 86_400_000i64;
    let sessions = [8 * 3600, 13 * 3600, 19 * 3600, 23 * 3600];
    let taps_per_s = 3.0;
    'outer: for d in 0..400 {
        for (si, sess) in sessions.iter().enumerate() {
            let at = start + d * day + *sess as i64 * 1000;
            if at > now {
                // Offline until the session.
                let gap = (at - now) as f64 / 1000.0;
                now = at;
                g.last_real = now;
                g.settle_away(gap, now);
            }
            // 10 minutes active, in 1 s steps (taps only matter early on).
            let early = g.kind() != Kind::Main;
            let active = if d == 0 && si == 0 { 60 * 60 } else { 10 * 60 };
            let mut t = 0;
            while t < active {
                let step = if early { 1 } else { 15 };
                now += step as i64 * 1000;
                if early {
                    for _ in 0..(taps_per_s * step as f64) as u32 {
                        g.tap(195.0, 600.0, now);
                    }
                }
                g.step(step as f64, now, true);
                g.last_real = now;
                if t % 60 == 0 {
                    act(&mut g, now);
                }
                if g.s.era != last_era {
                    let dt = (now - era_start) as f64 / day as f64;
                    let (sh, w, sp, pw) = (g.share(), g.s.wallet as f64 / 1e8, g.speed(), g.s.power);
                    println!("era {:2} {:10} done in {:7.2} days (total {:6.1}) wallet {:.1} BTC speed x{} power {} share {:.5}", last_era, ERAS[last_era].id, dt, (now - start) as f64 / day as f64, w, sp, pw, sh);
                    if std::env::var("WATTS").is_ok() {
                        let hw: Vec<String> = g.s.hw.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, n)| format!("{}×{}={:.0}kW", HARDWARE[i].id, n, g.hw_watts(i) * *n as f64 / 1e3)).collect();
                        println!("      watts {:.0} kW of {:.0} kW · {}", g.watts_used() / 1e3, g.power_cap() / 1e3, hw.join(" "));
                    }
                    era_start = now;
                    last_era = g.s.era;
                }
                if g.s.done {
                    break 'outer;
                }
                t += step;
            }
            act(&mut g, now);
        }
        if d % 10 == 9 {
            let cur = g.current_goal();
            let gl = cur.map(|i| format!("{:?} {:?}", ERAS[g.s.era].goals[i].goal, g.goal_progress(ERAS[g.s.era].goals[i].goal))).unwrap_or_default();
            let sh = g.share();
            println!("  day {:3}: era {} share {:.3} wallet {:.2} speed x{} goal {gl}", d + 1, g.s.era, sh, g.s.wallet as f64 / 1e8, g.speed());
        }
    }
    println!("TOTAL: {:.1} days, done={}", (now - start) as f64 / day as f64, g.s.done);
}
