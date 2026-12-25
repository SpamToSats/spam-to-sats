use hash_atlas::{cinema, draw, game::{Game, Page}, sim, ui};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn fresh(name: &str, lang: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("spam-enhancements-{}-{name}-{lang}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.era_card_seen = true;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g
}

fn tap(g: &mut Game, id: &str, now: i64) -> String {
    let hit = g.hits.iter().rev().find(|h| h.id == id).unwrap_or_else(|| panic!("missing {id}"));
    ui::press(g, hit.x + hit.w / 2.0, hit.y + hit.h / 2.0, now)
}

#[test]
fn cinema_speed_cycles_and_persists_with_compat_events() {
    let mut g = fresh("cine_speed", "es");
    assert_eq!(cinema::open(&mut g, "postage", T), "vo:play:postage");
    draw::inspect(&ui::render(&mut g, 800.0, T, -1)).unwrap();
    assert_eq!(tap(&mut g, "cine:speed", T + 10), "vo:rate:125");
    assert_eq!(g.p.vo_speed, 125);
    assert_eq!(tap(&mut g, "cine:speed", T + 20), "vo:rate:150");
    assert_eq!(g.p.vo_speed, 150);
    assert_eq!(tap(&mut g, "cine:speed", T + 30), "vo:rate:100");
    assert_eq!(g.p.vo_speed, 100);
    let _ = std::fs::remove_dir_all(&g.dir);
}

#[test]
fn manual_hashes_record_best_leading_zeros_and_persist() {
    let mut g = fresh("best_hash", "en");
    let dir = g.dir.clone();
    draw::inspect(&ui::render(&mut g, 800.0, T, -1)).unwrap();
    for i in 0..80 {
        g.tap(195.0, 620.0, T + i * 50);
    }
    assert!(g.s.best_zero_bits > 0, "real hashing records leading zero bits");
    assert_eq!(g.s.best_hash_hex.len(), 16);
    let best_bits = g.s.best_zero_bits;
    let best_hex = g.s.best_hash_hex.clone();
    g.save(T + 5000);
    let reloaded = Game::open(dir.to_str().unwrap(), "en", WASM, T + 5100).unwrap();
    assert_eq!(reloaded.s.best_zero_bits, best_bits);
    assert_eq!(reloaded.s.best_hash_hex, best_hex);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn thermal_overclock_boosts_without_cooldown_lockout() {
    let mut g = fresh("thermal_oc", "en");
    // Enter first mainnet era (genesis) with one PC.
    g.s.era = 5;
    g.s.hw[0] = 1;
    g.apply_params();
    let base_rate = g.my_rate();
    assert!(base_rate > 0.0);
    let mut saw_heat = false;
    for i in 0..80 {
        let now = T + i * 25;
        g.tap(195.0, 620.0, now);
        if g.overclock_heat > 0.0 {
            saw_heat = true;
            assert!(g.my_rate() > base_rate * (1.0 + g.overclock), "thermal boost adds above normal overclock");
        }
        assert_eq!(g.thermal_until, 0, "sustained tapping never triggers thermal cooldown");
    }
    assert!(saw_heat, "sustained peak taps build thermal heat");
    assert_eq!(g.overclock, g.overclock_cap(), "overclock stays at cap under sustained tapping");
    assert_eq!(g.overclock_heat, 1.0, "thermal boost caps cleanly at 1.0 without resetting");
    let _ = std::fs::remove_dir_all(&g.dir);
}

#[test]
fn mempool_policy_trades_fees_for_latency_on_own_templates() {
    let mut g = fresh("mempool_pol", "en");
    // Reach halving2 (2016) in solo mode where own templates are active.
    g.s.era = hash_atlas::data::era_index("halving2").unwrap();
    g.s.pool_on = false;
    g.s.hw[4] = 5;
    g.apply_params();
    assert!(g.mempool_policy_open());
    let base_fee = g.fee_mult();
    let base_lat = g.core.param(sim::P_LAT_ME);
    assert!(g.set_mempool_policy(1));
    assert!(g.fee_mult() > base_fee);
    assert!(g.core.param(sim::P_LAT_ME) > base_lat);
    assert!(g.set_mempool_policy(2));
    assert!(g.fee_mult() < base_fee);
    assert!(g.core.param(sim::P_LAT_ME) <= base_lat);
    // Render Network page and verify selector controls are present and valid.
    g.page = Page::Chain;
    draw::inspect(&ui::render(&mut g, 800.0, T, -1)).unwrap();
    let _ = std::fs::remove_dir_all(&g.dir);
}

#[test]
fn glossary_cards_toggle_expansion_cleanly() {
    let mut g = fresh("glossary_toggle", "es");
    g.s.era = 5;
    g.page = Page::Glossary;
    draw::inspect(&ui::render(&mut g, 800.0, T, -1)).unwrap();
    let toggle_id = g.hits.iter().find(|h| h.id.starts_with("card:toggle:")).map(|h| h.id.clone()).expect("at least one collapsible glossary card");
    assert_eq!(tap(&mut g, &toggle_id, T + 10), "click");
    assert!(g.expanded_card.is_some());
    draw::inspect(&ui::render(&mut g, 800.0, T + 20, -1)).unwrap();
    assert_eq!(tap(&mut g, &toggle_id, T + 30), "click");
    assert!(g.expanded_card.is_none());
    let _ = std::fs::remove_dir_all(&g.dir);
}

#[test]
fn bilingual_narration_cues_cover_all_films_in_es_and_en() {
    let mut g_es = fresh("vo_es", "es");
    assert_eq!(cinema::open(&mut g_es, "postage", T), "vo:play:postage");
    assert_eq!(g_es.cinema.lang, "es");
    let mut g_en = fresh("vo_en", "en");
    assert_eq!(cinema::open(&mut g_en, "postage", T), "vo:play:postage");
    assert_eq!(g_en.cinema.lang, "en");
    let mut count = 0usize;
    for f in cinema::all_films() {
        count += 1;
        let ts_es = cinema::timings_for(f, false);
        let ts_en = cinema::timings_for(f, true);
        assert_eq!(ts_es.len(), f.lines.len(), "missing es cues for {}", f.id);
        assert_eq!(ts_en.len(), f.lines.len(), "missing en cues for {}", f.id);
        // Real cue tables start at LEAD_MS (450), whereas estimated fallback starts at 600.
        assert_eq!(ts_es[0].0, 450, "expected real es cue table for {}", f.id);
        assert_eq!(ts_en[0].0, 450, "expected real en cue table for {}", f.id);
    }
    assert_eq!(count, 45);
    let _ = std::fs::remove_dir_all(&g_es.dir);
    let _ = std::fs::remove_dir_all(&g_en.dir);
}
