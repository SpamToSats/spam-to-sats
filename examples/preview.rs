//! Dump display lists of key screens to out/previews/*.json for tools/preview.py.
use hash_atlas::data::*;
use hash_atlas::game::*;
use hash_atlas::ui;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
fn main() {
    let lang = std::env::args().nth(1).unwrap_or_else(|| "es".into());
    let out = std::path::Path::new("out/previews");
    std::fs::create_dir_all(out).unwrap();
    let dir = std::env::temp_dir().join("atlas-preview");
    let _ = std::fs::remove_dir_all(&dir);
    let t0: i64 = 1_800_000_000_000;
    let mut g = Game::open(dir.to_str().unwrap(), &lang, WASM, t0).unwrap();
    let h = 845.0;
    let mut dump = |g: &mut Game, name: &str, now: i64| {
        // A page slides in for a fifth of a second: capture it once it has arrived.
        g.page_seen = g.page;
        g.page_at = now - 1000;
        let s = ui::render(g, h, now, -1);
        std::fs::write(out.join(format!("{name}-{lang}.bin")), s).unwrap();
    };
    hash_atlas::startup(&mut g, t0);
    dump(&mut g, "00-cinema", t0 + 9000);
    g.page = Page::Mine;
    dump(&mut g, "01-era-card", t0 + 100);
    g.era_card_seen = true;
    dump(&mut g, "02-mine-start", t0 + 1500);
    let mut now = t0 + 2000;
    for _ in 0..7 { now += 150; g.tap(195.0, 650.0, now); }
    dump(&mut g, "03-mine-taps", now + 60);
    while g.s.emails_total < 1 { now += 150; g.tap(195.0, 650.0, now); }
    dump(&mut g, "04-stamp", now + 350);
    while g.s.emails_total < 2 { now += 150; g.tap(195.0, 650.0, now); }
    g.page = Page::Research; dump(&mut g, "05-research", now + 100);
    g.buy_research("stamper", now); g.page = Page::Mine;
    dump(&mut g, "06-replay", now + 2000);
    g.replay_answer(2, now); now += 4000; g.step(4.0, now, false);
    dump(&mut g, "07-strict", now);
    g.enter_era(1, now); g.era_card_seen = true; g.buy_research("nonces", now);
    for _ in 0..60 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    dump(&mut g, "08-chain", now);
    { let mut t = now; while g.chain_valid() < 7 { t += 1000; g.step(1.0, t, true); } g.tamper(t); g.fx.clear(); g.toast = None; dump(&mut g, "73-chain-tampered", t); g.chain_scroll(1); g.chain_scroll(1); dump(&mut g, "74-chain-scrolled", t); g.chain_view = None; }
    hash_atlas::cinema::open(&mut g, "rush", now); dump(&mut g, "85-cine-desk", now + 9000); hash_atlas::cinema::open(&mut g, "tempo", now); dump(&mut g, "86-cine-desk2", now + 25500); g.page = Page::Mine;
    g.enter_era(era_index("rush").unwrap(), now); g.era_card_seen = false; dump(&mut g, "80-rush-card", now); g.era_card_seen = true;
    for _ in 0..40 { now += 1000; g.step(1.0, now, false); g.last_real = now; } dump(&mut g, "81-rush-slow", now);
    for id in ["cpu2", "cores", "tuned", "pushed"] { g.s.research.push(id.into()); }
    for _ in 0..47 { now += 250; g.step(0.25, now, false); g.last_real = now; } dump(&mut g, "82-rush-fast", now);
    g.enter_era(era_index("tempo").unwrap(), now); g.era_card_seen = true;
    for _ in 0..25 { now += 500; g.step(0.5, now, false); g.last_real = now; } dump(&mut g, "83-tempo-10s", now);
    g.tempo_set(2); for _ in 0..25 { now += 500; g.step(0.5, now, false); g.last_real = now; } dump(&mut g, "84-tempo-10min", now);
    g.enter_era(era_index("lab").unwrap(), now); g.era_card_seen = true;
    for _ in 0..40 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    dump(&mut g, "09-lab", now);
    g.enter_era(first_mainnet_era(), now); g.era_card_seen = true;
    g.s.wallet = 300 * 100_000_000;
    for _ in 0..200 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    dump(&mut g, "10-genesis", now);
    g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::BlockWin { height: 1234, text: "+50 BTC".into() }, now - 500, 3200));
    dump(&mut g, "11-block-win", now);
    { let (w, im) = (g.s.wallet, g.s.immature.clone()); g.s.wallet = 0; g.s.immature = vec![(3, 5_000_000_000), (5, 5_000_000_000), (9, 5_000_000_000)]; g.page = Page::Mine; dump(&mut g, "11-maturing", now); g.mature_open = true; dump(&mut g, "11-maturing-card", now); g.mature_open = false; g.clock_open = true; dump(&mut g, "11-maturing-clock", now); g.clock_open = false; g.s.wallet = w; g.s.immature = im; }
    g.page = Page::Rigs; dump(&mut g, "12-rigs", now);
    g.page = Page::Chain; dump(&mut g, "13-network", now);
    g.enter_era(6, now); g.era_card_seen = true; g.page = Page::Research; g.scroll = 420.0; dump(&mut g, "14-research-long-effect", now); g.scroll = 0.0;
    g.page = Page::Mine; g.s.hw[4] = 3000; g.enter_era(era_index("fork2013").unwrap(), now); g.era_card_seen = true; g.s.speeds = vec![1, 20]; g.s.speed = 20; g.buy_research("downgrade", now);
    for _ in 0..200 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.fx.clear(); dump(&mut g, "36-fork-race", now); g.s.hw[4] = 0;
    g.s.hw[2] = 150; g.enter_era(era_index("overflow").unwrap(), now); g.era_card_seen = true; g.s.speeds = vec![1, 10]; g.s.speed = 10; g.apply_params();
    g.era_card_seen = false; dump(&mut g, "30-overflow-card", now); g.era_card_seen = true;
    for _ in 0..120 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    dump(&mut g, "30a-exploit-honest", now); g.exploit_step(true); dump(&mut g, "30b-exploit-rejected", now); g.exploit_step(true); g.exploit_step(true); dump(&mut g, "30c-exploit-wrapped", now);
    g.exploit_send(now); dump(&mut g, "30d-exploit-nodes", now + 3000); dump(&mut g, "30e-exploit-loot", now + 9000); g.exploit.phase = 2; dump(&mut g, "30f-exploit-twist", now + 9500); g.exploit_finish(now); g.fx.clear(); g.last_real = now;
    dump(&mut g, "31-overflow-unpatched", now);
    g.buy_research("patch", now);
    for _ in 0..1300 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.s.bad_pre = 5; g.fx.clear(); g.s.node_down = false; g.s.dev_down.clear(); g.toast = None; dump(&mut g, "32-overflow-race", now);
    g.s.visiting = true; dump(&mut g, "32b-overflow-race-replay", now); g.s.visiting = false;
    hash_atlas::cinema::open(&mut g, "overflow", now); dump(&mut g, "33-cine-overflow-a", now + 9000); dump(&mut g, "34-cine-overflow-b", now + 17000); dump(&mut g, "35-cine-overflow-c", now + 44000); g.page = Page::Mine;
    hash_atlas::cinema::open(&mut g, "end_overflow", now); g.cinema.travel = true; dump(&mut g, "36-outro-fact", now + 3000); dump(&mut g, "37-outro-patch", now + 20000); dump(&mut g, "38-outro-done", now + 200000); hash_atlas::cinema::open(&mut g, "fork", now); dump(&mut g, "39-fork-chains", now + 12000); g.page = Page::Mine;
    g.enter_era(era_index("taproot").unwrap(), now); g.era_card_seen = true; g.s.hw[7] = 100_000; g.apply_params();
    g.page = Page::Mine;
    g.s.speeds = vec![1, 2, 5, 10, 20, 50]; g.s.speed = 50; g.buy_research("taproot", now);
    for _ in 0..1500 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.s.power = 5; g.apply_params();
    dump(&mut g, "14-taproot", now);
    g.page = Page::Mine;
    for (k, id) in ["firsttx", "pizza", "p2sh", "csv", "segwit", "taproot", "inscription", "rune"].iter().enumerate() {
        g.ms_review = MILESTONES.iter().position(|m| m.id == *id); g.ms_phase = 0; g.ms_at = now - 3600;
        dump(&mut g, &format!("4{k}-ms-{id}"), now);
    }
    for (k, id) in ["address", "pizza", "fee291", "unclaimed", "bigblock", "fee83"].iter().enumerate() {
        g.ms_review = MILESTONES.iter().position(|m| m.id == *id); g.ms_phase = 0; g.ms_at = now - 3600;
        dump(&mut g, &format!("5{k}-ms-{id}"), now);
    }
    g.ms_phase = 1; dump(&mut g, "48-ms-question", now);
    g.ms_review = None; g.s.ms_queue = vec!["rune".into()]; g.ms_phase = 1; g.ms_answer(0, now - 1200); dump(&mut g, "49-ms-right", now); g.ms_close(now);
    g.s.ms_done.push("attack51".into()); g.page = Page::Attack; g.s.power = POWER.len() - 1; g.apply_params(); g.s.wallet = 5000 * 100_000_000;
    g.s.node_down = false; g.s.dev_down.clear(); g.s.dev_back.clear(); g.s.next_node_fault = i64::MAX / 2; g.s.next_dev_fault = i64::MAX / 2; g.s.next_outage = i64::MAX / 2; g.s.next_net_fault = i64::MAX / 2; g.apply_params();
    dump(&mut g, "60-attack-setup", now); g.scroll = 520.0; dump(&mut g, "60-attack-setup-b", now); g.scroll = 0.0;
    g.attack.f = 0.25; hash_atlas::attack::start(&mut g, 1, now);
    for _ in 0..500 { now += 33; g.tick(now); if g.attack.public >= 5 { break; } }
    dump(&mut g, "61-attack-running", now);
    g.attack.credited = true; g.attack.public = 7; g.attack.secret = 9; dump(&mut g, "62-attack-ahead", now);
    g.scroll = 300.0; dump(&mut g, "62-attack-ahead-b", now); g.scroll = 0.0;
    hash_atlas::attack::publish(&mut g, now); dump(&mut g, "63-attack-won", now);
    for _ in 0..4000 { now += 200; g.tick(now); if g.attack.phase != hash_atlas::attack::Phase::Running { break; } }
    dump(&mut g, "63-attack-result", now); g.scroll = 330.0; dump(&mut g, "63-attack-result-b", now); g.scroll = 0.0;
    { let keep = (g.s.attacks_won, g.s.attack_scares); g.s.attacks_won = 3; g.attack = Default::default(); dump(&mut g, "63-attack-setup-after", now); g.scroll = 560.0; dump(&mut g, "63-attack-setup-after-b", now); g.scroll = 0.0; g.s.attacks_won = keep.0; g.s.attack_scares = keep.1; }
    g.page = Page::More; dump(&mut g, "64-more", now);
    g.page = Page::Library; dump(&mut g, "65-library", now);
    g.page = Page::Rigs; g.s.hw_spent = vec![0; HARDWARE.len()]; g.s.hw_spent[2] = 4321 * 100_000_000; g.s.hw_spent[0] = 1920 * 100_000_000; g.retire_hw(0); g.retire_ask = Some((2, now)); g.scroll = 330.0; dump(&mut g, "70-retire", now); g.scroll = 0.0; g.retire_ask = None;
    g.s.research.push("merged".into()); g.s.merged_bag = 3.2e8; g.page = Page::Rigs; g.scroll = 330.0; dump(&mut g, "68-merged", now); g.scroll = 0.0; g.page = Page::Mine; dump(&mut g, "69-mine-merged", now);
    g.page = Page::Research; g.info_open = Some("taproot".into()); dump(&mut g, "66-research-info", now);
    g.page = Page::Rigs; g.scroll = 420.0; g.info_open = Some("asic7".into()); dump(&mut g, "67-rigs-info", now); g.scroll = 0.0;
    g.page = Page::Achievements; dump(&mut g, "15-achievements", now); g.scroll = 900.0; dump(&mut g, "15b-achievements", now); g.scroll = 1900.0; dump(&mut g, "15c-achievements", now); g.scroll = 0.0;
    g.page = Page::Goals; dump(&mut g, "16-goals", now);
    g.scroll = 330.0; dump(&mut g, "16b-quiz", now); g.scroll = 0.0;
    g.page = Page::More; dump(&mut g, "19-more", now);
    g.page = Page::Glossary; dump(&mut g, "20-glossary", now);
    g.page = Page::Stats; dump(&mut g, "21-stats", now);
    g.page = Page::Settings; dump(&mut g, "22-settings", now);
    g.page = Page::Era; dump(&mut g, "23-timeline", now);
    g.page = Page::Research; dump(&mut g, "24-research-main", now);
    g.page = Page::Quizzes; dump(&mut g, "25-questions", now); g.page = Page::More; dump(&mut g, "26-more", now);
    g.page = Page::Chain; g.scroll = 230.0; dump(&mut g, "25-charts", now); g.scroll = 0.0;
    g.page = Page::Rigs; g.s.wallet = 900 * 100_000_000; dump(&mut g, "26-rigs-late", now);
    g.page = Page::Mine;
    g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::Warp { from: "2017".into(), to: "2020".into() }, now - 700, 1800));
    dump(&mut g, "27-warp", now); g.fx.clear();
    g.halving_card = Some((840000, 625_000_000, 312_500_000));
    g.page = Page::Mine; g.s.node_down = false; g.s.dev_down.clear(); g.s.power_out_until = 0; dump(&mut g, "28-halving", now); g.halving_card = None; g.fx.clear();
    hash_atlas::cinema::open(&mut g, "genesis", now);
    dump(&mut g, "17-cinema-genesis", now + 24000);
    g.away = Some(Away { seconds: 8.0 * 3600.0, speed: 20, own: 42, net: 1200, stale: 1, earned: 210 * 100_000_000, retargets: 1, emails: 0, halving: false, ..Default::default() });
    g.page = Page::Mine; dump(&mut g, "18-away", now);
    // Pools and faults.
    g.away = None; g.era_card_seen = true; g.ms_review = None; g.s.ms_queue.clear();
    g.s.node_down = false; g.s.dev_down.clear(); g.s.dev_back.clear(); g.s.power_out_until = 0; g.s.next_node_fault = i64::MAX / 2; g.s.next_dev_fault = i64::MAX / 2; g.s.next_outage = i64::MAX / 2;
    g.enter_era(era_index("fpga").unwrap(), now); g.era_card_seen = true; g.s.ms_queue.clear();
    for id in ["extminer", "watchdog", "relay"] { if !g.has(id) { g.s.research.push(id.into()); } }
    g.s.hw[3] = 60; g.s.hw[4] = 4000; g.s.wallet = 500 * 100_000_000; g.s.speeds = vec![1, 20]; g.s.speed = 20; g.apply_params();
    for _ in 0..120 { now += 1000; g.step(1.0, now, false); g.last_real = now; } g.s.ms_queue.clear();
    g.fx.clear(); dump(&mut g, "50-mine-solo", now);
    g.page = Page::Pool; dump(&mut g, "51-pool-page", now); g.scroll = 420.0; dump(&mut g, "52-pool-list", now); g.scroll = 0.0;
    g.join_pool(0, now); g.page = Page::Mine;
    for _ in 0..200 { now += 1000; g.step(1.0, now, false); g.last_real = now; } g.s.ms_queue.clear();
    g.fx.clear(); dump(&mut g, "53-mine-pool", now);
    g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::PoolBlock { height: 163_400, text: "+0,4083 BTC".into() }, now - 500, 2400)); dump(&mut g, "70-pool-block", now); g.fx.clear();
    g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::BlockWin { height: 163_401, text: "+0,4083 BTC".into() }, now - 700, 3200)); dump(&mut g, "71-pool-mine", now); g.fx.clear();
    g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::BlockWin { height: 163_402, text: String::new() }, now - 700, 3200));
    for k in 0..3 { g.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::PoolTick { text: "+0,00041200 BTC".into(), seed: k * 7 + 1 }, now - 150 - k as i64 * 300, 1100).at(195.0, 560.0)); }
    dump(&mut g, "72-pps", now); g.fx.clear();
    g.page = Page::Pool; dump(&mut g, "54-pool-joined", now);
    g.s.research.retain(|r| r != "watchdog"); g.go_solo(now); g.page = Page::Mine; g.force_fault("node", now); g.fx.clear();
    dump(&mut g, "55-node-down", now + 300);
    g.page = Page::Rigs; dump(&mut g, "56-rigs-node-down", now + 300);
    g.restart_node(now); g.force_fault("miner", now); g.fx.clear(); g.toast = None;
    g.scroll = 1180.0; dump(&mut g, "57-rigs-device-down", now + 300); g.scroll = 0.0;
    g.page = Page::Mine; dump(&mut g, "58-miners-down", now + 300);
    g.away = Some(Away { seconds: 9.0 * 3600.0, speed: 20, own: 3, net: 610, stale: 0, earned: 31 * 100_000_000, retargets: 0, down_s: 5.4 * 3600.0, node_fault: true, ..Default::default() });
    dump(&mut g, "59-away-down", now); g.away = None;
    hash_atlas::cinema::open(&mut g, "pool", now); dump(&mut g, "61-cine-pool-a", now + 12000); dump(&mut g, "62-cine-pool-b", now + 21000); dump(&mut g, "63-cine-pool-c", now + 27000); dump(&mut g, "64-cine-pool-d", now + 44000); g.page = Page::Mine;
    g.s.voices = VOICES.iter().map(|v| v.id.to_string()).collect(); g.page = Page::Voices; dump(&mut g, "65-voices-a", now); g.scroll = 2300.0; dump(&mut g, "66-voices-b", now); g.scroll = 3600.0; dump(&mut g, "67-voices-c", now); g.scroll = 0.0;
    g.page = Page::Mine; g.force_fault("power", now); g.fx.clear(); g.toast = None; dump(&mut g, "68-outage", now + 300);
    g.page = Page::Rigs; dump(&mut g, "69-rigs-outage", now + 300); g.s.power_out_until = 0; g.s.node_down = false; g.s.dev_down.clear(); g.s.dev_back.clear(); g.page = Page::Mine;
    g.p.reduced = true; g.page = Page::Sources; g.src_open(8); dump(&mut g, "73-sources-a", now); g.src_open(6); dump(&mut g, "74-sources-b", now);
    g.src_slide(-150.0, false); dump(&mut g, "75-sources-slide", now); g.src_slide(0.0, true); g.p.reduced = false; g.page = Page::Mine;
    g.ms_review = MILESTONES.iter().position(|m| m.id == "bip110"); g.ms_phase = 0; dump(&mut g, "60-ms-bip110", now + 4000);
    g.away = None; g.ms_review = None; g.s.ms_queue.clear(); g.s.ms_done = MILESTONES.iter().map(|m| m.id.to_string()).collect();
    g.page = Page::Era; g.scroll = 0.0; dump(&mut g, "90-timeline-replay", now);
    g.visit_lab(era_index("chain").unwrap(), false, now);
    for _ in 0..90 { now += 1000; g.step(1.0, now, false); g.last_real = now; } g.fx.clear();
    dump(&mut g, "91-replaying-chain", now);
    g.page = Page::Era; dump(&mut g, "92-timeline-visiting", now);
    g.return_home(now); g.page = Page::Era; dump(&mut g, "93-timeline-kept", now);
    // The pools chapter.
    g.s.hw = vec![0; HARDWARE.len()]; g.s.retired.clear(); g.s.hw[2] = 400; g.s.pool_on = false;
    g.enter_era(era_index("pools").unwrap(), now); g.era_card_seen = false; g.page = Page::Mine; g.fx.clear(); g.away = None;
    dump(&mut g, "95-pools-card", now); g.era_card_seen = true;
    g.page = Page::Goals; dump(&mut g, "96-pools-goals", now);
    g.join_pool(0, now); g.page = Page::Rigs; g.scroll = 0.0; dump(&mut g, "97-pools-no-node", now);
    g.page = Page::Pool; dump(&mut g, "98-pool-page", now); g.scroll = 300.0; dump(&mut g, "99-pool-page-b", now);
    // Welcome back, in a pool, with a few things gone wrong.
    g.fx.clear(); g.page = Page::Mine; g.s.next_net_fault = g.sim_ms() + 600_000; g.s.research.push("extminer".into()); g.s.next_dev_fault = g.sim_ms() + 900_000;
    g.last_real = now; g.settle_away(6.0 * 3600.0, now + 6 * 3_600_000); now += 6 * 3_600_000; g.last_real = now; g.fx.clear();
    dump(&mut g, "94-welcome-back", now);
    // The strip, slid two blocks back.
    g.away = None; g.fx.clear(); g.page = Page::Mine; g.scroll = 0.0;
    dump(&mut g, "94b-strip", now);
    g.race_view = 2; for k in 0..60 { g.race_glide(now + k * 16); } dump(&mut g, "94c-strip-back", now + 960);
    g.race_view = 0; let hh = g.s.recent.iter().rev().nth(2).map(|r| r.height).unwrap_or(0); g.block_info = Some((false, hh, now)); g.last_real = now + 2000; dump(&mut g, "94d-block-info", now + 2000); g.block_info = None;
    // The chain workshop: ready to tamper, and half repaired.
    { let mut c = Game::open(std::env::temp_dir().join("atlas-preview-chain").to_str().unwrap(), &lang, WASM, now).unwrap();
      c.enter_era(era_index("chain").unwrap(), now); c.era_card_seen = true; c.page = Page::Mine;
      let mut t = now; while c.chain_valid() < 6 { t += 100; c.tap(195.0, 600.0, t); } c.fx.clear(); c.toast = None; c.last_real = t;
      dump(&mut c, "74-chain-ready", t + 2000);
      c.tamper(t); while c.chain_valid() < 3 { t += 100; c.tap(195.0, 600.0, t); } c.fx.clear(); c.toast = None; c.last_real = t;
      for k in 0..40 { c.chain_glide(t + k * 16); }
      dump(&mut c, "75-chain-repairing", t + 2000); }
    g.away = None; g.fx.clear(); g.block_info = None; g.page = Page::Mine; g.clock_open = true; g.last_real = now + 2500; dump(&mut g, "94f-clock", now + 2500); g.clock_open = false;
    // The places: garage, hall, a block found in the hall, a power cut.
    for (id, name) in [("gpu", "97a-place-garage"), ("taproot", "97b-place-hall")] {
        let mut c = Game::open(std::env::temp_dir().join(format!("atlas-preview-{id}")).to_str().unwrap(), &lang, WASM, now).unwrap();
        c.enter_era(era_index(id).unwrap(), now); c.era_card_seen = true; c.page = Page::Mine; c.s.hw[0] = c.s.hw[0].max(4);
        c.fx.clear(); c.toast = None; c.last_real = now;
        dump(&mut c, name, now + 3000);
        if id == "taproot" {
            c.fx.push(hash_atlas::fx::Fx::new(hash_atlas::fx::FxKind::Stale { height: 1 }, now + 2900, 3000));
            dump(&mut c, "97c-place-light", now + 3000);
            c.fx.clear(); c.s.power_out_until = i64::MAX / 4; c.node_box_hidden = true;
            dump(&mut c, "97d-place-dark", now + 3000);
        }
    }
    g.away = None; g.fx.clear(); g.block_info = None; g.clock_open = false; g.s.dev_down.clear(); g.s.dev_back.clear(); g.s.node_down = false; g.page = Page::Code; g.scroll = 0.0; dump(&mut g, "96a-code-index", now + 2600);
    hash_atlas::ui_code::press(&mut g, "code:open:9", now); dump(&mut g, "96b-code-lesson", now + 2700); g.scroll = 520.0; dump(&mut g, "96c-code-bench", now + 2800); g.scroll = 0.0; g.page = Page::Mine;
    // New entries: each at the top and scrolled to its bench.
    for (id, sc) in [("reuse", 700.0), ("sha256d", 760.0), ("vote", 0.0), ("cpu", 0.0), ("gpucode", 0.0), ("fpgacode", 0.0), ("asiccode", 520.0), ("boost", 0.0), ("script", 430.0), ("template", 520.0), ("mtp", 620.0), ("utxo", 430.0), ("work", 520.0), ("firsttx", 0.0), ("address", 0.0), ("maturity", 520.0), ("ordinals", 420.0), ("sha", 330.0)] {
        let i = hash_atlas::code::LESSONS.iter().position(|l| l.id == id).unwrap();
        g.lesson = i; g.lab = hash_atlas::code::initial(hash_atlas::code::LESSONS[i].lab); g.page = Page::Lesson; g.scroll = 0.0;
        for _ in 0..3 { hash_atlas::code::act(hash_atlas::code::LESSONS[i].lab, &mut g.lab, 0); }
        dump(&mut g, &format!("96d-{id}-a"), now + 2900);
        if sc > 0.0 { g.scroll = sc; dump(&mut g, &format!("96d-{id}-b"), now + 2900); }
    }
    g.page = Page::Code; g.scroll = 900.0; dump(&mut g, "96e-code-index-b", now + 2900); g.scroll = 2400.0; dump(&mut g, "96e-code-index-c", now + 2900);
    g.scroll = 0.0; g.page = Page::Mine;
    // The node-down box.
    g.away = None; g.fx.clear(); g.block_info = None; g.page = Page::Mine; g.s.pool_on = false; g.s.node_down = true; g.s.node_back_at = 0; g.s.dev_down.clear(); g.s.dev_back.clear(); g.node_box_hidden = false; g.apply_params();
    dump(&mut g, "94e-node-box", now + 3000);
    g.s.node_down = false;
    // Satoshi walks away.
    g.enter_era(era_index("handover").unwrap(), now); g.away = None; g.fx.clear(); g.page = Page::Mine; g.era_card_seen = false; dump(&mut g, "95a-handover-card", now); g.era_card_seen = true;
    for id in ["alert", "majority"] {
        let i = hash_atlas::code::LESSONS.iter().position(|l| l.id == id).unwrap();
        g.lesson = i; g.lab = hash_atlas::code::initial(hash_atlas::code::LESSONS[i].lab); g.page = Page::Lesson; g.scroll = 0.0;
        dump(&mut g, &format!("95b-{id}-a"), now); g.scroll = 560.0; dump(&mut g, &format!("95c-{id}-b"), now); g.scroll = 0.0;
    }
    g.page = Page::Research; dump(&mut g, "95d-handover-research", now);
    for _ in 0..600 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.fx.clear(); g.toast = None; g.s.node_down = false; g.s.dev_down.clear(); g.page = Page::Chain; g.scroll = 150.0; dump(&mut g, "95f-network-a", now); g.scroll = 720.0; dump(&mut g, "95g-network-b", now); g.scroll = 0.0;
    hash_atlas::cinema::open(&mut g, "end_handover", now); dump(&mut g, "95e-end-handover", now + 3000); g.page = Page::Mine;
    // Money matters: popups, staking.
    g.p.reduced = true;
    for id in ["gox", "tether", "swap", "babylon"] {
        g.ms_review = MILESTONES.iter().position(|m| m.id == id); g.ms_phase = 0; g.page = Page::Mine; dump(&mut g, &format!("96-ms-{id}"), now + 4000);
    }
    g.ms_review = None; g.p.reduced = false;
    g.enter_era(era_index("halving4").unwrap(), now); g.page = Page::Mine; dump(&mut g, "95-era-card-film", now); g.era_card_seen = true;
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(850_000, d, tm); }
    g.page = Page::Rigs; g.scroll = 0.0; dump(&mut g, "95-sats-locked", now); g.scroll = g.max_scroll; dump(&mut g, "95-sats-locked", now);
    for r in ["sathunt", "exotics", "bitmap", "autodump"] { if !g.has(r) { g.s.research.push(r.into()); } }
    g.s.recent.clear(); g.s.sat_scan_h = 0;
    g.s.total_earned = 40 * 312_500_000;
    // A rare sat and five uncommons mature; the epic still needs 50 blocks.
    for height in [838_656, 839_880, 839_881, 839_882, 839_883, 839_884, 840_000] {
        let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(height, d, tm);
        g.s.recent.push_back(BlockRec { height, who: 1, reward: 0, fee: 0, interval: 600.0, at: tm, node: 0 });
        g.sats_found(1, true, now);
    }
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(840_050, d, tm); }
    g.mature(false); g.toggle_sats_auto(hash_atlas::sats::OMEGA);
    g.check_achievements(now); g.fx.clear(); g.toast = None;
    g.sats_found(5, false, now);
    g.scroll = 0.0; ui::render(&mut g, 6000.0, now, -1);
    let start = g.hits.iter().find(|b| b.id == "sats:sell:0").unwrap().y;
    g.scroll = (start - 240.0).max(0.0); dump(&mut g, "95-sats-a", now);
    g.scroll += 350.0; dump(&mut g, "95-sats-b", now); g.scroll = 0.0;
    g.page = Page::Code; dump(&mut g, "95-code-late", now); g.page = Page::Mine;
    { let keep = g.s.era; let seen = g.p.seen.clone(); g.enter_era(era_index("pools").unwrap(), now); g.era_card_seen = true; g.away = None; g.fx.clear(); g.p.seen.retain(|x| x != "merged"); g.page = Page::Mine; dump(&mut g, "93-extra-film", now); g.p.seen = seen; g.enter_era(keep, now); g.era_card_seen = true; g.away = None; g.fx.clear(); }
    { let keep = g.s.era; g.enter_era(era_index("fees").unwrap(), now); g.page = Page::Mine; dump(&mut g, "94-last-era-card", now); g.era_card_seen = true;
      for id in ["storm", "twentym", "quantum"] { g.ms_review = MILESTONES.iter().position(|m| m.id == id); g.ms_phase = 0; g.ms_at = now - 3600; dump(&mut g, &format!("94-ms-{id}"), now); }
      g.ms_review = None; g.enter_era(keep, now); g.era_card_seen = true; g.away = None; g.fx.clear(); } g.away = None; g.fx.clear(); g.s.wallet = 40 * 100_000_000;
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(895_000, d, tm); }
    // 2013: two chains, and the real pools.
    g.halving_card = None; g.enter_era(era_index("fork2013").unwrap(), now); g.era_card_seen = true; g.away = None; g.fx.clear(); g.s.hw[4] = 3000; g.s.speeds = vec![1, 20]; g.s.speed = 20; g.apply_params();
    g.s.next_node_fault = i64::MAX / 2; g.s.next_dev_fault = i64::MAX / 2; g.s.next_outage = i64::MAX / 2; g.s.next_net_fault = i64::MAX / 2;
    for _ in 0..200 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.fx.clear(); g.toast = None; g.ms_review = None; g.s.ms_queue.clear(); g.page = Page::Mine; dump(&mut g, "97-fork-on-08", now);
    g.buy_research("downgrade", now);
    for _ in 0..500 { now += 1000; g.step(1.0, now, false); g.last_real = now; }
    g.fx.clear(); g.toast = None; g.s.ms_queue.clear(); dump(&mut g, "97-fork-race", now);
    g.page = Page::Pool; g.scroll = 330.0; dump(&mut g, "97-pools-a", now); g.scroll = 900.0; dump(&mut g, "97-pools-b", now); g.scroll = 0.0;
    // Encyclopedia: the two halves, and a source-code entry.
    g.page = Page::Code; g.code_tab = 0; g.scroll = 0.0; dump(&mut g, "98-ency-concepts", now); g.code_tab = 1; dump(&mut g, "98-ency-source", now);
    g.lesson = 0; g.lesson_src = true; g.page = Page::Lesson; dump(&mut g, "98-ency-src-a", now); g.scroll = 520.0; dump(&mut g, "98-ency-src-b", now); g.scroll = 0.0; g.lesson_src = false; g.code_tab = 0;
    println!("ok");
}
