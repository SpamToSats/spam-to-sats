use hash_atlas::{
    data::era_index,
    game::{BlockRec, Game, COINBASE_MATURITY},
    sats::{self, ALPHA, BLACK, CATS, EPIC, OMEGA, RARE, SPLIT_COST, UNCOMMON},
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
    g.s.sat_scan_h = sats::ORDINALS_FROM - 1;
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
    g.sats_found(1, solo, T);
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
    g.sats_found(1, true, T);
    assert_eq!(held(&mut g), 8, "rescanning the accepted block cannot duplicate holdings");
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
fn optional_sats_auto_sales_are_per_category_and_independent_of_altcoins() {
    let mut g = fresh("auto");
    found(&mut g, 850_000, true);
    assert!(!g.toggle_sats_auto(UNCOMMON), "automation must be owned first");
    g.s.research.push("autodump".into());
    g.s.autodump_off = true;
    assert!(g.toggle_sats_auto(UNCOMMON));
    assert!(g.sats_auto(UNCOMMON));
    assert!(!g.autodump(), "enabling one sat category leaves altcoin automation off");
    assert!(!g.sats_auto(ALPHA));
    assert_eq!(g.s.wallet, 0, "automation cannot bypass maturity");
    g.s.merged_bag = 12_345.0;
    height(&mut g, 850_100);
    g.mature(false);
    let proceeds = CATS[ALPHA].value.max(CATS[UNCOMMON].value) - SPLIT_COST;
    assert_eq!(g.s.wallet, proceeds);
    assert_eq!(g.sat_inventory(UNCOMMON).0, 0);
    assert_eq!(held(&mut g), 7, "unselected categories remain in inventory");
    assert_eq!(g.s.merged_bag, 12_345.0);
    assert_eq!(g.dump(), 12_345);
    assert_eq!(held(&mut g), 7, "the altcoin sell button does not sell sats");
    assert!(g.toggle_sats_auto(UNCOMMON));
    assert!(!g.sats_auto(UNCOMMON));
    g.s.autodump_off = false;
    found(&mut g, 850_101, true);
    height(&mut g, 850_201);
    g.mature(false);
    assert_eq!(g.sat_inventory(UNCOMMON).0, 1, "global auto-dumper does not sell disabled sats");
    let before = g.s.wallet;
    assert!(g.toggle_sats_auto(UNCOMMON));
    assert!(g.s.wallet > before, "enabling automation sells already-mature holdings");
    assert!(!g.toggle_sats_auto(CATS.len()));
    assert_eq!(g.sell_sats(CATS.len()), 0);
}

#[test]
fn inventory_round_trips_and_legacy_proceeds_do_not_become_sellable_twice() {
    let mut g = fresh("save");
    found(&mut g, 850_000, true);
    g.s.research.push("autodump".into());
    assert!(g.toggle_sats_auto(UNCOMMON));
    let json = g.export_json(T);
    let mut loaded = fresh("loaded");
    assert!(loaded.import_json(&json, T));
    assert_eq!(held(&mut loaded), 8);
    assert!(loaded.sats_auto(UNCOMMON));
    assert!(!loaded.sats_auto(ALPHA));
    assert_eq!(loaded.sell_sats(ALPHA), 0);
    height(&mut loaded, 850_100);
    loaded.mature(false);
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
    for key in ["sat_ready", "sat_ready_value", "sat_pending", "sat_auto", "sat_sold"] {
        legacy.as_object_mut().unwrap().remove(key);
    }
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
