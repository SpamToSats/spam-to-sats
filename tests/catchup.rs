use hash_atlas::{data::era_index, game::*};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn fresh(name: &str) -> Game {
    let path = std::env::temp_dir().join(format!("spam-catchup-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let mut g = Game::open(path.to_str().unwrap(), "en", WASM, T).unwrap();
    g.enter_era(era_index("fpga").unwrap(), T);
    g.s.hw[0] = 1;
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.era_card_seen = true;
    g.apply_params();
    g
}

fn finish(g: &mut Game, now: i64) {
    for _ in 0..2000 {
        if !g.catchup_active() { return; }
        g.tick(now);
    }
    panic!("catchup did not finish");
}

#[test]
fn interactive_open_shows_progress_before_processing_and_preserves_elapsed_time() {
    let mut g = fresh("interactive");
    let before = g.core.time();
    g.save(T);
    let mut resumed = Game::open_interactive(g.dir.to_str().unwrap(), "en", WASM, T + 600_000).unwrap();
    assert!(resumed.catchup_active());
    assert_eq!(resumed.core.time(), before, "opening must not do the heavy work");
    assert_eq!(resumed.catchup_progress(), 0.0);
    resumed.tick(T + 600_000);
    assert_eq!(resumed.core.time(), before, "first frame displays the progress overlay");
    finish(&mut resumed, T + 600_000);
    assert!((resumed.core.time() - before - 600.0 * 100.0).abs() < 1e-5);
    assert_eq!(resumed.away.as_ref().unwrap().seconds, 600.0);
    assert_eq!(resumed.catchup_progress(), 1.0);
}

#[test]
fn faster_catchup_halves_remaining_steps_without_creating_time() {
    let mut g = fresh("boost");
    let before = g.core.time();
    g.queue_away(600.0, T);
    let remaining = g.s.catchup.as_ref().unwrap().remaining;
    let initial_ticks = g.catchup_ticks();
    g.catchup_boost();
    assert_eq!(g.catchup_ticks(), initial_ticks.div_ceil(2));
    assert_eq!(g.s.catchup.as_ref().unwrap().remaining, remaining);
    assert_eq!(g.p.offline_ticks, 2000, "temporary speedup does not overwrite preferences");
    for _ in 0..20 { g.catchup_boost(); }
    assert_eq!(g.catchup_ticks(), MIN_CATCHUP_TICKS, "keep enough steps for a responsive overlay");
    finish(&mut g, T);
    assert!((g.core.time() - before - 600.0 * 100.0).abs() < 1e-5);
    assert_eq!(g.away.as_ref().unwrap().seconds, 600.0);
}

#[test]
fn partial_catchup_reload_matches_uninterrupted_results() {
    let mut uninterrupted = fresh("whole");
    let mut interrupted = fresh("partial");
    uninterrupted.queue_away(600.0, T);
    interrupted.queue_away(600.0, T);
    interrupted.tick(T);
    interrupted.tick(T);
    let remaining = interrupted.s.catchup.as_ref().unwrap().remaining;
    assert!(remaining < 600.0 && remaining > 0.0);
    assert!(interrupted.save(T));
    let mut resumed = Game::open_interactive(interrupted.dir.to_str().unwrap(), "en", WASM, T).unwrap();
    assert_eq!(resumed.s.catchup.as_ref().unwrap().remaining, remaining);
    assert_eq!(resumed.catchup_ticks(), interrupted.catchup_ticks());
    finish(&mut uninterrupted, T);
    finish(&mut resumed, T);
    assert_eq!(uninterrupted.core.state_bytes(), resumed.core.state_bytes());
    assert_eq!(uninterrupted.s.wallet, resumed.s.wallet);
    assert_eq!(uninterrupted.s.immature, resumed.s.immature);
    assert_eq!(uninterrupted.s.merged_blocks, resumed.s.merged_blocks);
    assert_eq!(serde_json::to_string(&uninterrupted.away).unwrap(), serde_json::to_string(&resumed.away).unwrap());
}

#[test]
fn reopening_adds_only_new_capped_absence_to_existing_debt() {
    let mut g = fresh("new-absence");
    g.queue_away(600.0, T);
    g.tick(T);
    g.tick(T);
    let remaining = g.s.catchup.as_ref().unwrap().remaining;
    let time = g.core.time();
    g.save(T);
    let mut resumed = Game::open_interactive(g.dir.to_str().unwrap(), "en", WASM, T + 3 * 86_400_000).unwrap();
    assert_eq!(resumed.core.time(), time, "pending time has not been credited again");
    assert_eq!(resumed.s.catchup.as_ref().unwrap().remaining, remaining + resumed.offline_cap());
    assert_eq!(resumed.s.catchup.as_ref().unwrap().total, 600.0 + resumed.offline_cap());
}

#[test]
fn old_preferences_default_and_invalid_catchup_cannot_replace_the_save() {
    let prefs: Prefs = serde_json::from_str("{}").unwrap();
    assert_eq!(prefs.offline_ticks, 2000);
    assert_eq!(prefs.ui_interval_ms, 33);
    let mut g = fresh("invalid");
    g.queue_away(600.0, T);
    let mut bad = g.s.clone();
    bad.catchup.as_mut().unwrap().ticks_left = 0;
    assert!(!g.accept(bad));
    assert_eq!(g.catchup_ticks(), 600);
    g.p.ui_interval_ms = 0;
    assert_eq!(g.ui_interval_ms(), 16);
    g.p.ui_interval_ms = u16::MAX;
    assert_eq!(g.ui_interval_ms(), 250);
}
