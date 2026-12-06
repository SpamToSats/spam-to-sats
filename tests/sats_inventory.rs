use hash_atlas::{
    data::era_index,
    game::{BlockRec, Game, COINBASE_MATURITY},
    sats::{ALPHA, BLACK, CATS, EPIC, OMEGA, ORDINALS_FROM, RARE, SPLIT_COST, UNCOMMON},
    sim,
};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn fresh(name: &str) -> Game {
    let path = std::env::temp_dir().join(format!("spam-sats-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let mut g = Game::open(path.to_str().unwrap(), "en", WASM, T).unwrap();
    g.enter_era(era_index("halving4").unwrap(), T);
    g.era_card_seen = true;
    g.s.research = vec!["sathunt".into(), "exotics".into()];
    g.s.recent.clear();
    g.s.wallet = 0;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g
}

fn height(g: &mut Game, h: u64) {
    let (difficulty, time) = (g.core.difficulty(), g.core.time());
    g.core.set_chain(h, difficulty, time);
}

fn found(g: &mut Game, h: u64, solo: bool) {
    height(g, h);
    g.s.recent.push_back(BlockRec { height: h, who: if solo { 1 } else { 4 }, ..Default::default() });
    g.sats_found(1, solo, &[h], T);
}

fn held(g: &mut Game) -> u64 {
    (0..CATS.len()).map(|i| { let (ready, pending, _) = g.sat_inventory(i); ready + pending }).sum()
}

#[test]
fn accepted_core_events_use_their_exact_height_for_rare_and_epic_sats() {
    for (target, category) in [(840_000, EPIC), (846_720, RARE)] {
        let mut g = fresh(&format!("accepted-{target}"));
        g.core.reset(42);
        g.core.set_chain(target - 1, 1e13, 0.0);
        for p in 0..sim::PARAM_COUNT { g.core.set_param(p, 0.0); }
        // Mine a real accepted core event at the boundary, without another miner.
        g.core.set_param(sim::P_PLAYER_HS, 1e13 * sim::TWO_32);
        g.core.set_param(sim::P_SUBSIDY_ON, 1.0);
        g.core.flush_params();
        for _ in 0..120 {
            g.core.advance(0.25);
            if g.core.get(3) > 0.0 { break; }
        }
        assert!(g.core.events_after(0).iter().any(|e| e.kind == sim::EV_BLOCK_ME && e.height == target));
        // The game drains that event in its normal step; discovery must happen
        // after the accepted block has been added to recent history.
        g.step(1e-9, T, true);
        assert_eq!(g.s.sat_counts[category], 1);
        assert_eq!(g.sat_inventory(category).1, 1);
        assert_eq!(g.s.sat_sold, 0);
        let counts = g.s.sat_counts.clone();
        let inventory = held(&mut g);
        let json = g.export_json(T);
        assert!(g.import_json(&json, T));
        g.step(1e-9, T, true);
        assert_eq!(g.s.sat_counts, counts, "persisted core_seq prevents replaying accepted events");
        assert_eq!(held(&mut g), inventory);
    }
}

#[test]
fn new_sats_survive_chapter_rewinds_and_legacy_visual_history() {
    for (name, old_cursor, pending) in [
        ("rewound", 800_000, 0),
        ("pending", 767_429, 5),
        ("racing", 767_429, 6),
        ("same-height", 767_432, 0),
    ] {
        let mut g = fresh(name);
        g.enter_era(era_index("taproot").unwrap(), T);
        height(&mut g, 800_000);
        g.enter_era(era_index("halving4").unwrap(), T);
        assert_eq!(g.core.height(), 766_080, "the next chapter starts before the old cursor");
        height(&mut g, 767_431);
        g.s.recent.clear();
        if pending > 0 {
            g.s.recent.push_back(BlockRec { height: 767_430, who: pending, ..Default::default() });
        }
        let visible_height = if old_cursor == 767_432 { old_cursor } else { 767_431 };
        g.s.recent.push_back(BlockRec { height: visible_height, who: 0, ..Default::default() });
        g.s.sat_counts = vec![7, 0, 0, 0, 0, 0];
        let mut legacy: serde_json::Value = serde_json::from_str(&g.export_json(T)).unwrap();
        for key in ["sat_ready", "sat_ready_value", "sat_pending", "sat_sold"] {
            legacy.as_object_mut().unwrap().remove(key);
        }
        legacy["sat_scan_h"] = serde_json::json!(old_cursor);
        assert!(g.import_json(&legacy.to_string(), T));
        assert_eq!(held(&mut g), 0, "already valued legacy finds are not recreated");

        let mut accepted = 0;
        for _ in 0..3 {
            let before = g.core.get(3);
            let seq = g.core.event_seq();
            let difficulty = g.core.difficulty();
            for p in 0..sim::PARAM_COUNT { g.core.set_param(p, 0.0); }
            g.core.set_param(sim::P_PLAYER_HS, difficulty * sim::TWO_32);
            g.core.set_param(sim::P_SUBSIDY_ON, 1.0);
            g.core.flush_params();
            for _ in 0..120 {
                g.core.advance(0.25);
                if g.core.get(3) > before { break; }
            }
            let new = g.core.events_after(seq).iter().filter(|e| e.kind == sim::EV_BLOCK_ME).count() as u64;
            assert!(new > 0, "the native core must really accept a new solo block");
            accepted += new;
            g.step(1e-9, T, true);
            assert_eq!(g.s.sat_counts[UNCOMMON], 7 + accepted, "{name}: count every accepted block");
            assert_eq!(g.sat_inventory(UNCOMMON).1, accepted, "{name}: new finds appear while maturing");
        }
        let saved: serde_json::Value = serde_json::from_str(&g.export_json(T)).unwrap();
        assert!(saved.get("sat_scan_h").is_none(), "the obsolete cursor is not saved again");
        let mature_at = g.core.height() + COINBASE_MATURITY;
        height(&mut g, mature_at);
        g.mature(false);
        assert_eq!(g.sat_inventory(UNCOMMON).0, accepted);
        assert_eq!(g.sat_inventory(UNCOMMON).1, 0);
    }
}

#[test]
fn pre_ordinals_events_are_not_mistaken_for_missing_ring_events() {
    for (accepted_count, expected) in [(2, 1), (3, 2)] {
        let mut g = fresh(&format!("ordinal-boundary-{accepted_count}"));
        height(&mut g, ORDINALS_FROM + 1);
        g.sats_found(accepted_count, true, &[ORDINALS_FROM - 1, ORDINALS_FROM], T);
        assert_eq!(g.s.sat_counts[UNCOMMON], expected);
        assert_eq!(g.sat_inventory(UNCOMMON).1, expected);
        assert!(g.s.sat_pending.iter().all(|b| b.height >= ORDINALS_FROM));
        assert_eq!(g.s.sat_pending[0].height, ORDINALS_FROM);
        assert_eq!(g.s.sat_counts[RARE], 0);
        assert_eq!(g.s.sat_counts[EPIC], 0);
    }
}

#[test]
fn holdings_are_unique_mature_at_100_blocks_and_can_only_be_sold_once() {
    let mut g = fresh("manual");
    found(&mut g, 850_000, true);
    // The first sat is also alpha: it is one holding, valued once at its best quote.
    assert_eq!(held(&mut g), 8);
    assert_eq!(g.sat_inventory(UNCOMMON), (0, 1, 0));
    assert_eq!(g.sat_inventory(ALPHA).1, 3);
    assert_eq!(g.sat_inventory(OMEGA).1, 3);
    assert_eq!(g.sat_inventory(BLACK).1, 1);
    assert_eq!(g.sat_maturity_left(), Some(COINBASE_MATURITY));
    assert_eq!(g.sell_sats(UNCOMMON), 0, "coinbase sats cannot be sold early");
    height(&mut g, 850_099);
    g.mature(false);
    assert_eq!(g.sat_maturity_left(), Some(1));
    assert_eq!(g.sell_sats(UNCOMMON), 0);
    height(&mut g, 850_100);
    g.mature(false);
    let quote = CATS[ALPHA].value.max(CATS[UNCOMMON].value) - SPLIT_COST;
    assert_eq!(g.sat_inventory(UNCOMMON), (1, 0, quote));
    assert_eq!(g.sat_maturity_left(), None);
    assert_eq!(g.s.wallet, 0, "maturity alone keeps the inventory");
    assert_eq!(g.sell_sats(UNCOMMON), quote);
    assert_eq!(g.s.wallet, quote);
    assert_eq!(g.s.sat_sold, quote);
    assert_eq!(g.sell_sats(UNCOMMON), 0, "sold inventory cannot pay again");
    assert_eq!(held(&mut g), 7, "selling a category leaves the others held");
    assert_eq!(g.s.sat_counts[UNCOMMON], 1, "selling preserves lifetime discoveries");
    assert!(g.s.immature_merged.is_empty(), "new sats never enter the altcoin payout queue");

    let before = held(&mut g);
    found(&mut g, 850_101, false);
    assert_eq!(held(&mut g), before, "the pool owns its coinbase sats");
    assert_eq!(g.s.sat_pool_kept, 1);
    let mut last = fresh("last-overlap");
    found(&mut last, 850_007, true);
    assert_eq!(held(&mut last), 8);
    assert_eq!(last.sat_inventory(BLACK).1, 0, "a final sat that is also omega is not a second holding");
    assert_eq!(last.sat_inventory(OMEGA).1, 4);
}

#[test]
fn sats_require_manual_sales_regardless_of_the_altcoin_auto_dumper() {
    for (owned, off) in [(false, false), (true, true), (true, false)] {
        let mut g = fresh(&format!("altcoin-auto-{owned}-{off}"));
        found(&mut g, 850_000, true);
        if owned { g.s.research.push("autodump".into()); }
        g.s.autodump_off = off;
        assert_eq!(g.autodump(), owned && !off);
        height(&mut g, 850_100);
        g.mature(false);
        assert_eq!(g.s.wallet, 0, "maturity never sells special sats automatically");
        assert_eq!(held(&mut g), 8);
        assert_eq!(g.sat_inventory(UNCOMMON).0, 1);
        g.s.merged_bag = 12_345.0;
        assert_eq!(g.dump(), 12_345);
        assert_eq!(held(&mut g), 8, "the altcoin sell button does not sell sats");
        let proceeds = CATS[ALPHA].value.max(CATS[UNCOMMON].value) - SPLIT_COST;
        assert_eq!(g.sell_sats(UNCOMMON), proceeds);
        assert_eq!(g.s.wallet, 12_345 + proceeds);
        assert_eq!(held(&mut g), 7, "a manual sale affects only the chosen category");
        assert_eq!(g.sat_inventory(ALPHA).0, 3);
        assert_eq!(g.sell_sats(CATS.len()), 0);
    }
}

#[test]
fn inventory_round_trips_and_legacy_proceeds_do_not_become_sellable_twice() {
    let mut g = fresh("save");
    found(&mut g, 850_000, true);
    g.s.research.push("autodump".into());
    let mut json: serde_json::Value = serde_json::from_str(&g.export_json(T)).unwrap();
    // An older build could have saved enabled sat switches; they must be ignored.
    json["sat_auto"] = serde_json::json!([true, true, true, true, true, true]);
    let mut loaded = fresh("loaded");
    assert!(loaded.import_json(&json.to_string(), T));
    assert_eq!(held(&mut loaded), 8);
    assert_eq!(loaded.sell_sats(ALPHA), 0);
    height(&mut loaded, 850_100);
    loaded.mature(false);
    assert_eq!(loaded.s.wallet, 0, "obsolete auto flags cannot trigger a sale after import");
    assert_eq!(held(&mut loaded), 8);
    let quote = loaded.sat_inventory(ALPHA).2;
    assert_eq!(loaded.sell_sats(ALPHA), quote);
    let paid = loaded.s.wallet;
    let sold_json = loaded.export_json(T);
    assert!(loaded.import_json(&sold_json, T));
    assert_eq!(loaded.sell_sats(ALPHA), 0);
    assert_eq!(loaded.s.wallet, paid);

    let mut old = fresh("old");
    height(&mut old, 850_000);
    old.s.research.push("autodump".into());
    old.s.sat_counts = vec![7, 1, 0, 0, 0, 0];
    old.s.sat_value = 99_000;
    old.s.wallet = 500;
    old.s.immature_merged.push((850_000, 3_210.0));
    let mut legacy: serde_json::Value = serde_json::from_str(&old.export_json(T)).unwrap();
    for key in ["sat_ready", "sat_ready_value", "sat_pending", "sat_sold"] {
        legacy.as_object_mut().unwrap().remove(key);
    }
    legacy["sat_auto"] = serde_json::json!([true, true, true, true, true, true]);
    assert!(loaded.import_json(&legacy.to_string(), T));
    assert_eq!(held(&mut loaded), 0, "legacy discoveries were already valued by the old system");
    assert_eq!(loaded.s.sat_counts[UNCOMMON], 7);
    assert_eq!(loaded.sell_sats(UNCOMMON), 0);
    height(&mut loaded, 850_100);
    loaded.mature(false);
    assert_eq!(loaded.s.wallet, 3_710, "legacy pending payment is preserved exactly once");
    loaded.mature(false);
    assert_eq!(loaded.s.wallet, 3_710);
    assert_eq!(held(&mut loaded), 0);
}

#[test]
fn rarity_achievements_count_finds_before_maturity_and_survive_sales() {
    let mut g = fresh("achievements");
    found(&mut g, 840_000, true);
    g.check_achievements(T);
    assert!(g.s.achievements.iter().any(|id| id == "epic_sat"));
    assert_eq!(g.sat_inventory(EPIC).1, 1);
    found(&mut g, 846_720, true);
    g.check_achievements(T);
    assert!(g.s.achievements.iter().any(|id| id == "rare_sat"));
    assert_eq!(g.s.sat_counts[RARE], 1);
    for h in 850_000..850_004 { found(&mut g, h, true); }
    g.check_achievements(T);
    assert!(!g.s.achievements.iter().any(|id| id == "uncommon_collection"));
    found(&mut g, 850_004, true);
    g.check_achievements(T);
    assert!(g.s.achievements.iter().any(|id| id == "uncommon_collection"));
    assert_eq!(g.s.sat_sold, 0, "finding, not selling, unlocks the achievements");
    height(&mut g, 850_104);
    for category in 0..CATS.len() { g.sell_sats(category); }
    assert_eq!(held(&mut g), 0);
    let json = g.export_json(T);
    assert!(g.import_json(&json, T));
    for id in ["epic_sat", "rare_sat", "uncommon_collection"] {
        assert!(g.s.achievements.iter().any(|found| found == id));
    }
    assert_eq!((g.s.sat_counts[EPIC], g.s.sat_counts[RARE], g.s.sat_counts[UNCOMMON]), (1, 1, 5));
}
