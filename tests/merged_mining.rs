use hash_atlas::{data::*, game::*, sim, ui};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn fresh(name: &str) -> Game {
    let path = std::env::temp_dir().join(format!("spam-merged-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    let mut g = Game::open(path.to_str().unwrap(), "en", WASM, T).unwrap();
    g.enter_era(era_index("fees").unwrap(), T);
    g.page = Page::Mine;
    g.era_card_seen = true;
    g.away = None;
    g.s.research.extend(["merged".into(), "auxnodes".into()]);
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.merged_pending = [1e100; 6];
    g
}
fn chain(id: &str) -> usize {
    MERGED.iter().position(|m| m.id == id).unwrap()
}
fn fpps() -> usize {
    POOLS.iter().position(|p| p.scheme == Scheme::Fpps).unwrap()
}
fn duration(g: &mut Game, me: f64, i: usize, work: f64) -> f64 {
    let hashes = if let Some(p) = g.pool() { me + g.others_rate() * p.share } else { me };
    work * g.core.difficulty() * sim::TWO_32 / (hashes * MERGED[i].work_factor)
}
fn one_find(g: &mut Game, id: &str) {
    let i = chain(id);
    g.s.merged_pending = [1e100; 6];
    g.s.merged_pending[i] = 1e-8;
    let me = g.core.difficulty() * sim::TWO_32;
    let dt = duration(g, me, i, 2e-8);
    g.merged_work(dt, me);
}

#[test]
fn an_auxiliary_find_needs_no_bitcoin_block_and_awards_only_its_chain() {
    for pooled in [false, true] {
        let mut g = fresh(&format!("independent-{pooled}"));
        if pooled { assert!(g.join_offer(3, fpps(), T)); } // F2Pool
        let h = g.core.height();
        let btc_blocks = (g.s.total_own, g.s.pool_blocks, g.s.total_pool);
        one_find(&mut g, "fractal");
        assert_eq!(g.core.height(), h, "no Bitcoin block was produced");
        assert_eq!((g.s.total_own, g.s.pool_blocks, g.s.total_pool), btc_blocks);
        assert_eq!(g.s.merged_blocks[chain("fractal")], 1);
        assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), 1, "one find is not a basket of coins");
        if pooled {
            assert!(g.s.merged_bag > 0.0, "the pool credits its auxiliary block independently");
            assert_eq!(g.immature_merged_total(), 0.0);
        } else {
            assert!(g.immature_merged_total() > 0.0);
            assert_eq!(g.s.merged_bag, 0.0, "solo still waits for maturity");
            let difficulty = g.core.difficulty();
            let time = g.core.time();
            g.core.set_chain(h + COINBASE_MATURITY, difficulty, time);
            g.mature(false);
            let bag = g.s.merged_bag;
            assert!(bag > 0.0);
            g.mature(false);
            assert_eq!(g.s.merged_bag, bag, "maturity credits each find once");
        }
    }
}

#[test]
fn payout_policy_follows_the_named_pool_not_the_bitcoin_scheme() {
    let mut g = fresh("policy");
    assert!(g.join_offer(1, fpps(), T)); // Foundry USA
    assert_eq!(g.merged_bonus(), 0.0);
    one_find(&mut g, "fractal");
    assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), 0);
    assert_eq!(g.s.merged_bag, 0.0);
    assert!(g.join_offer(3, fpps(), T)); // Same FPPS scheme, F2Pool
    assert!(g.merged_available("fractal"));
    assert!(!g.merged_available("syscoin"));
    assert!(g.merged_bonus() > 0.0);
    one_find(&mut g, "syscoin");
    assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), 0, "unsupported chains do not pay");
    one_find(&mut g, "fractal");
    assert_eq!(g.s.merged_blocks[chain("fractal")], 1);
    assert!(g.s.merged_bag > 0.0);
}

#[test]
fn auxiliary_work_requires_research_hashrate_and_a_live_chain() {
    let mut g = fresh("gates");
    g.s.merged_pending = [1e-8; 6];
    let pending = g.s.merged_pending;
    g.merged_work(1000.0, 0.0);
    assert_eq!(g.s.merged_pending, pending);
    g.s.research.retain(|r| r != "merged");
    g.merged_work(1000.0, 1e30);
    assert_eq!(g.s.merged_pending, pending);
    g.s.research.push("merged".into());
    let difficulty = g.core.difficulty();
    let time = g.core.time();
    g.core.set_chain(149_999, difficulty, time);
    g.merged_work(1000.0, 1e30);
    assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), 0);
    assert_eq!(g.s.merged_pending, pending);
}

#[test]
fn long_auxiliary_work_is_processed_without_btc_or_unbounded_maturity_entries() {
    let mut g = fresh("long");
    let i = chain("namecoin");
    g.s.merged_pending[i] = 1.0;
    let me = g.core.difficulty() * sim::TWO_32;
    let dt = duration(&mut g, me, i, 1000.0);
    let h = g.core.height();
    g.merged_work(dt, me);
    assert_eq!(g.core.height(), h);
    assert!(g.s.merged_blocks[i] > 800 && g.s.merged_blocks[i] < 1200);
    assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), g.s.merged_blocks[i]);
    assert_eq!(g.s.immature_merged.len(), 1, "finds at the same height share one maturity entry");
    assert!(g.s.merged_pending.iter().all(|n| n.is_finite() && *n > 0.0));
}

#[test]
fn reload_preserves_auxiliary_work_and_old_saves_default_without_losing_inventory() {
    let mut g = fresh("reload");
    one_find(&mut g, "fractal");
    assert!(g.save(T));
    let mut reopened = Game::open(g.dir.to_str().unwrap(), "en", WASM, T).unwrap();
    assert_eq!(g.s.merged_pending, reopened.s.merged_pending);
    assert_eq!(g.s.merged_blocks, reopened.s.merged_blocks);
    assert_eq!(g.s.immature_merged, reopened.s.immature_merged);
    let i = chain("fractal");
    let me = g.core.difficulty() * sim::TWO_32;
    let dt = duration(&mut g, me, i, 10.0);
    g.merged_work(dt, me);
    reopened.merged_work(dt, me);
    assert_eq!(g.s.merged_blocks, reopened.s.merged_blocks, "loading does not reroll the next find");
    assert_eq!(g.s.merged_pending, reopened.s.merged_pending);
    let mut old: serde_json::Value = serde_json::from_str(&g.snapshot(T)).unwrap();
    old.as_object_mut().unwrap().remove("merged_pending");
    old.as_object_mut().unwrap().remove("merged_blocks");
    let old: Save = serde_json::from_value(old).unwrap();
    assert!(reopened.accept(old));
    assert_eq!(reopened.s.merged_pending, [0.0; 6]);
    assert_eq!(reopened.s.merged_blocks, [0; 6]);
    assert_eq!(reopened.s.immature_merged, g.s.immature_merged, "old pending rewards survive");
}

#[test]
fn bitcoin_payouts_do_not_credit_auxiliary_rewards_again() {
    let mut g = fresh("no-double-credit");
    assert!(g.join_offer(3, fpps(), T));
    one_find(&mut g, "fractal");
    let bag = g.s.merged_bag;
    let blocks = g.s.merged_blocks;
    g.s.pps_due = 1e8;
    g.pps_settle();
    let h = g.core.height();
    g.pool_block(1, h, T);
    assert_eq!(g.s.merged_bag, bag);
    assert_eq!(g.s.merged_blocks, blocks);
}

#[test]
fn pool_and_equipment_pages_explain_payouts_in_both_languages() {
    for lang in ["en", "es"] {
        let mut g = fresh(&format!("ui-{lang}"));
        g.p.lang = lang.into();
        g.page = Page::Pool;
        let out = ui::render(&mut g, 10_000.0, T, -1);
        let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
        assert!(texts.iter().any(|t| t.contains(if lang == "en" { "no auxiliary payouts" } else { "sin reparto auxiliar" })), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("Fractal Bitcoin")), "{texts:?}");
        assert!(g.join_offer(1, fpps(), T));
        g.page = Page::Rigs;
        let out = ui::render(&mut g, 10_000.0, T, -1);
        let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
        assert!(texts.iter().any(|t| t == if lang == "en" { "NOT PAID" } else { "NO REPARTE" }), "{texts:?}");
        assert!(!texts.iter().any(|t| t.contains("No chain uses it yet") || t.contains("Todavía ninguna cadena")));
    }
}

#[test]
fn solo_needs_auxiliary_nodes_but_pools_supply_their_own() {
    let mut g = fresh("auxnodes");
    g.s.research.retain(|r| r != "auxnodes");
    one_find(&mut g, "fractal");
    assert_eq!(g.s.merged_blocks.iter().sum::<u64>(), 0);
    assert_eq!(g.merged_bonus(), 0.0);
    assert!(g.join_offer(3, fpps(), T));
    one_find(&mut g, "fractal");
    assert_eq!(g.s.merged_blocks[chain("fractal")], 1, "pool supplies its own nodes");
    g.go_solo(T);
    g.s.wallet = 1_000_000_000_000_000;
    let difficulty = g.core.difficulty();
    let time = g.core.time();
    g.core.set_chain(149_999, difficulty, time);
    assert!(!g.buy_research("auxnodes", T), "no auxiliary nodes before Namecoin exists");
    g.core.set_chain(150_000, difficulty, time);
    assert!(g.buy_research("auxnodes", T), "buying nodes unlocks solo auxiliary work");
    one_find(&mut g, "namecoin");
    assert_eq!(g.s.merged_blocks[chain("namecoin")], 1);
}

#[test]
fn extreme_legacy_hashrate_batches_do_not_loop_once_per_auxiliary_block() {
    let mut g = fresh("extreme-batch");
    let i = chain("namecoin");
    g.s.merged_pending[i] = 1.0;
    let me = g.core.difficulty() * sim::TWO_32;
    let dt = duration(&mut g, me, i, 1e12);
    g.merged_work(dt, me);
    assert!((g.s.merged_blocks[i] as f64 - 1e12).abs() < 1e8);
    assert_eq!(g.s.immature_merged.len(), 1);
    assert!(g.s.merged_pending[i].is_finite() && g.s.merged_pending[i] > 0.0);
}
