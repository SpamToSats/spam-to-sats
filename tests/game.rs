use hash_atlas::data::*;
use hash_atlas::game::*;
use hash_atlas::sim;
use hash_atlas::ui;

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const T: i64 = 1_800_000_000_000;

fn fresh(name: &str, lang: &str) -> Game {
    let d = std::env::temp_dir().join(format!("atlas2-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut g = Game::open(d.to_str().unwrap(), lang, WASM, T).unwrap();
    // Nothing breaks unless a test asks for it (see `arm`).
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g
}
/// Let the fault clocks start as they do in a real game.
fn arm(g: &mut Game) {
    g.s.next_node_fault = 0;
    g.s.next_dev_fault = 0;
    g.s.next_outage = 0;
}
fn hit(g: &Game, id: &str) -> (f32, f32) {
    let h = g.hits.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("no hit {id}"));
    (h.x + h.w / 2.0, h.y + h.h / 2.0)
}
fn ready(g: &mut Game) {
    g.page = Page::Mine;
    g.era_card_seen = true;
    g.away = None;
}

#[test]
fn opens_with_the_prologue_and_a_clear_first_goal() {
    let mut g = fresh("start", "es");
    assert!(g.p.autofilm);
    assert_eq!(hash_atlas::startup(&mut g, T), "vo:play:postage");
    assert_eq!(g.page, Page::Cinema);
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "cine:try");
    assert_eq!(ui::press(&mut g, x, y, T), "vo:stop");
    assert_eq!(g.page, Page::Mine);
    g.page = Page::Settings;
    g.scroll = 0.0;
    ui::render(&mut g, 2400.0, T, -1);
    let (x, y) = hit(&g, "autofilm");
    ui::press(&mut g, x, y, T);
    let mut g = Game::open(g.dir.to_str().unwrap(), "es", WASM, T).unwrap();
    assert!(!g.p.autofilm, "the setting stays off after reopening");
    // With autoplay off, the chapter card offers the film or immediate play.
    assert_eq!(hash_atlas::startup(&mut g, T), "");
    assert_eq!(g.page, Page::Mine);
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "Ver el vídeo") && texts.iter().any(|t| t == "Jugar"), "{texts:?}");
    let (x, y) = hit(&g, "film:postage");
    assert_eq!(ui::press(&mut g, x, y, T), "vo:play:postage");
    hash_atlas::cinema::press(&mut g, "cine:close", T);
    g.page = Page::Mine;
    g.p.seen.clear();
    // With the setting on, it starts by itself as before.
    g.p.autofilm = true;
    assert_eq!(hash_atlas::startup(&mut g, T), "vo:play:postage");
    assert_eq!(g.page, Page::Cinema);
    assert_eq!(g.speed(), 1);
    ready(&mut g);
    let i = g.current_goal().unwrap();
    assert_eq!(ERAS[0].goals[i].goal, Goal::Mail { n: 2, bits: MAIL_EASY_BITS });
    let out = ui::render(&mut g, 800.0, T + 10, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Envía 2 correos")));
}

#[test]
fn every_finger_is_one_hash_attempt() {
    let mut g = fresh("multi", "en");
    ready(&mut g);
    ui::render(&mut g, 800.0, T, -1);
    let (x, y) = hit(&g, "hash");
    for dx in [-40.0, 0.0, 40.0] {
        let r = ui::press(&mut g, x + dx, y, T + 1);
        assert!(r == "tap" || r == "reward");
    }
    assert_eq!(g.s.manual_hashes, 3);
    // A press outside the button is not a hash.
    ui::press(&mut g, 5.0, 5.0, T + 2);
    assert_eq!(g.s.manual_hashes, 3);
}

#[test]
fn two_valid_stamps_send_two_emails_without_a_tap_quota() {
    let mut g = fresh("mail", "en");
    ready(&mut g);
    let mut taps = 0;
    let mut now = T;
    while g.s.emails_total < 2 && taps < 3000 {
        now += 120;
        g.tap(195.0, 600.0, now);
        taps += 1;
    }
    assert_eq!(g.s.emails_total, 2, "taps {taps}");
    // Each delivered email had a real stamp: its hash meets the 4-bit target.
    assert!(hash_atlas::sim::leading_zero_bits(&g.last_hash) >= MAIL_EASY_BITS);
    assert!(g.goal_done(Goal::Mail { n: 2, bits: MAIL_EASY_BITS }));
    assert_eq!(g.s.wallet, 0, "no BTC before mainnet");
}

#[test]
fn only_accepted_own_blocks_credit_btc_and_speed_keeps_the_target() {
    let mut g = fresh("main", "en");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    assert_eq!(g.kind(), Kind::Main);
    g.s.speeds = vec![1, 2, 5, 10, 20, 50, 100];
    g.s.speed = 100;
    g.apply_params();
    let before = g.s.wallet;
    let mut now = T;
    for _ in 0..600 {
        now += 1000;
        g.step(1.0, now, true);
    }
    let own = g.s.era_own;
    let net = g.s.era_net;
    assert!(own + net > 25, "blocks {own}+{net}");
    // A reward cannot be spent until 100 blocks are on top of it.
    assert!(g.immature_total() > 0, "the newest rewards are still maturing");
    assert!(g.s.immature.iter().all(|(at, _)| g.core.height() < at + COINBASE_MATURITY));
    let earned = g.s.wallet + g.immature_total() - before;
    // Every BTC came from our own accepted blocks: 50 BTC each plus 2009's negligible fees.
    assert!(earned >= own * 5_000_000_000 && earned < own * 5_001_000_000, "earned {earned} for {own} blocks");
    // Simulated block interval stays around 10 minutes at any clock speed
    // (it can be shorter before the first retarget because we add hash rate).
    let avg = g.core.get(11);
    assert!(avg > 200.0 && avg < 1500.0, "avg {avg}");
}

#[test]
fn save_reload_and_offline_progress() {
    let mut g = fresh("save", "en");
    ready(&mut g);
    for i in 0..40 {
        g.tap(195.0, 600.0, T + i * 100);
    }
    g.save(T + 5000);
    let hashes = g.s.manual_hashes;
    let dir = g.dir.clone();
    drop(g);
    let g2 = Game::open(dir.to_str().unwrap(), "en", WASM, T + 6000).unwrap();
    assert_eq!(g2.s.manual_hashes, hashes);
    // Mainnet keeps mining while the app is closed.
    let mut g3 = g2;
    g3.enter_era(first_mainnet_era(), T + 6000);
    g3.save(T + 6000);
    let dir = g3.dir.clone();
    drop(g3);
    let g4 = Game::open(dir.to_str().unwrap(), "en", WASM, T + 6000 + 6 * 3_600_000).unwrap();
    assert!(g4.s.era_own + g4.s.era_net > 10);
    assert!(g4.away.is_some());
}

#[test]
fn every_page_renders_in_both_languages() {
    for lang in ["en", "es"] {
        let mut g = fresh(&format!("pages-{lang}"), lang);
        for era in [0usize, 1, 2, 3, 6, 10, 15, 17] {
            g.enter_era(era, T);
            ready(&mut g);
            for page in [Page::Library, Page::Attack, Page::Mine, Page::Rigs, Page::Research, Page::Chain, Page::More, Page::Goals, Page::Achievements, Page::Films, Page::Settings, Page::Era, Page::Glossary, Page::Stats] {
                g.page = page;
                for h in [700.0, 850.0] {
                    let out = ui::render(&mut g, h, T + 1000, -1);
                    let (ops, _) = hash_atlas::draw::inspect(&out).expect("well-formed frame");
                    assert!(ops > 20);
                }
            }
            for f in hash_atlas::cinema::all_films() {
                hash_atlas::cinema::open(&mut g, f.id, T);
                for t in [0, 5_000, 30_000, 200_000] {
                    let out = ui::render(&mut g, 800.0, T + t, -1);
                    assert!(hash_atlas::draw::inspect(&out).is_ok());
                }
            }
        }
    }
}

#[test]
fn research_and_clock_purchases_follow_their_rules() {
    let mut g = fresh("rules", "en");
    ready(&mut g);
    // Lab research cannot be bought before its requirement.
    assert!(!g.buy_research("stamper", T));
    g.s.mail_easy = 2;
    assert!(g.buy_research("stamper", T));
    assert!(g.lab_rate() > 0.0);
    // Clock speeds cannot be bought before mainnet.
    assert!(!g.buy_speed(2, T));
    g.enter_era(first_mainnet_era(), T);
    let price = g.speed_price(2).unwrap();
    g.s.wallet = price - 1;
    assert!(!g.buy_speed(2, T));
    g.s.wallet = price;
    assert!(g.buy_speed(2, T));
    assert_eq!(g.speed(), 2);
    assert_eq!(g.s.wallet, 0);
    // ×100 is not for sale in 2009.
    g.s.wallet = u64::MAX / 4;
    assert!(!g.buy_speed(100, T));
}

#[test]
fn a_day_away_in_the_mailroom_settles_quickly() {
    let mut g = fresh("away-mail", "en");
    ready(&mut g);
    g.s.mail_easy = 2;
    g.s.emails_total = 2;
    assert!(g.buy_research("stamper", T));
    g.save(T);
    let dir = g.dir.clone();
    drop(g);
    let t = std::time::Instant::now();
    let g2 = Game::open(dir.to_str().unwrap(), "en", WASM, T + 24 * 3_600_000).unwrap();
    assert!(t.elapsed().as_secs_f64() < 3.0, "{:?}", t.elapsed());
    // 6 tries/s for a day at 1 in 16: about 32,400 emails.
    // (a little more once the mail achievements' perks kick in)
    assert!(g2.s.emails_total > 30_000 && g2.s.emails_total < 45_000, "{}", g2.s.emails_total);
}

#[test]
fn a_day_away_at_x100_settles_quickly() {
    let mut g = fresh("away-main", "en");
    ready(&mut g);
    g.enter_era(era_index("fpga").unwrap(), T);
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    g.save(T);
    let dir = g.dir.clone();
    drop(g);
    let t = std::time::Instant::now();
    let mut g2 = Game::open(dir.to_str().unwrap(), "en", WASM, T + 24 * 3_600_000).unwrap();
    assert!(t.elapsed().as_secs_f64() < 5.0, "{:?}", t.elapsed());
    assert!(g2.core.get(4) > 5_000.0);
}

#[test]
fn checkpoint_questions_explain_and_count() {
    let mut g = fresh("quiz", "en");
    ready(&mut g);
    let q = quiz_for(0).unwrap();
    let wrong = (q.answer + 1) % 3;
    assert!(!g.answer_quiz(wrong, T));
    assert_eq!(g.quiz_note, Some((0, wrong)));
    assert!(g.answer_quiz(q.answer, T));
    assert!(g.quiz_done(0));
    // Answering again does nothing, and it never pays anything.
    assert!(!g.answer_quiz(q.answer, T));
    assert_eq!(g.s.wallet, 0);
    // Every era has a question with a valid answer.
    for (i, e) in ERAS.iter().enumerate() {
        let q = quiz_for(i).unwrap_or_else(|| panic!("no quiz for {}", e.id));
        assert!(q.answer < 3);
    }
    // Every glossary entry belongs to an existing era.
    assert!(GLOSSARY.iter().all(|e| e.era < ERAS.len()));
}

#[test]
fn buy_max_estimates_and_charts() {
    let mut g = fresh("max", "en");
    ready(&mut g);
    g.enter_era(first_mainnet_era() + 2, T);
    let newest = (0..HARDWARE.len()).filter(|&i| g.hw_available(i)).max_by_key(|&i| HARDWARE[i].era).unwrap();
    let price = g.hw_price(newest);
    // Not affordable yet: the estimate exists once there is income.
    g.s.hw[newest] = g.lot_units(newest);
    g.apply_params();
    assert!(g.income_per_second() > 0.0);
    assert!(g.eta_afford(price * 3).unwrap() > 0.0);
    assert_eq!(g.buy_hw_max(newest, T), 0);
    g.s.wallet = price * 40;
    let before = g.s.hw[newest];
    let n = g.buy_hw_max(newest, T);
    assert!(n >= 3, "bought {n}");
    assert!(g.s.hw[newest] > before);
    // Prices rise within the era, so "max" stops by itself.
    assert!(g.hw_price(newest) > price);
    assert!(g.s.wallet < g.hw_price(newest));
    // Charts and luck fill in as blocks arrive.
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    let mut now = T;
    for _ in 0..3000 {
        now += 5000;
        g.step(5.0, now, false);
    }
    assert!(g.s.interval_hist.iter().sum::<u32>() > 100);
    assert!(g.s.diff_hist.len() >= 2, "retargets recorded");
    let luck = g.luck().expect("luck after many blocks");
    assert!(luck > 0.5 && luck < 1.6, "luck {luck}");
    let far = g.core.height() + 1000;
    assert!(g.goal_eta(Goal::Height(far)).unwrap() > 0.0);
}

#[test]
fn buttons_that_cannot_act_say_so() {
    let mut g = fresh("deny", "es");
    ready(&mut g);
    g.page = Page::Research;
    ui::render(&mut g, 800.0, T, -1);
    let (x, y) = hit(&g, "research:stamper");
    assert_eq!(ui::press(&mut g, x, y, T + 1), "deny");
    g.s.mail_easy = 2;
    ui::render(&mut g, 800.0, T + 2, -1);
    let (x, y) = hit(&g, "research:stamper");
    assert_eq!(ui::press(&mut g, x, y, T + 3), "buy");
}

#[test]
fn a_tap_almost_anywhere_is_a_hash_attempt() {
    let mut g = fresh("anywhere", "es");
    ready(&mut g);
    ui::render(&mut g, 845.0, T, -1);
    // Inside the monitor, far from the button.
    for (i, (x, y)) in [(60.0, 300.0), (330.0, 420.0), (20.0, 700.0), (195.0, 650.0)].into_iter().enumerate() {
        let r = ui::press(&mut g, x, y, T + 1 + i as i64);
        assert!(r == "tap" || r == "reward", "({x},{y}) gave {r}");
    }
    assert_eq!(g.s.manual_hashes, 4);
    // The goal card, the header and the tab bar keep their own jobs.
    assert_eq!(ui::press(&mut g, 195.0, 100.0, T + 10), "click");
    assert_eq!(g.page, Page::Goals);
    assert_eq!(g.s.manual_hashes, 4);
}

#[test]
fn the_overflow_chapter_needs_the_patch_and_the_longer_chain() {
    let mut g = fresh("overflow", "en");
    ready(&mut g);
    let era = era_index("overflow").unwrap();
    g.s.hw[2] = 150; // a GPU farm carried over (~3.7 GH/s)
    g.enter_era(era, T);
    // Nothing breaks during this test.
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    assert_eq!(g.core.height(), OVERFLOW_BLOCK - 1);
    assert_eq!(g.current_goal(), Some(0));
    // The chapter opens with the player's own attack, and waits for it.
    g.era_card_seen = true;
    assert!(g.exploit_pending() && g.held());
    assert!(!g.exploit_send(T), "an honest payment is not an attack");
    for _ in 0..3 {
        g.exploit_step(true);
    }
    assert!(g.exploit_send(T));
    g.exploit_finish(T);
    assert!(!g.exploit_pending());
    assert_eq!(g.current_goal(), Some(1));
    // Until the patch there is no corrected chain: the world waits, the
    // chain on screen ends in the attack's block, and its chain grows.
    assert!(g.attack_unanswered() && g.held());
    assert_eq!(g.s.recent.back().map(|b| b.height), Some(OVERFLOW_BLOCK - 1));
    g.last_real = T;
    g.tick(T + 200_000);
    assert_eq!(g.core.height(), OVERFLOW_BLOCK - 1, "nothing is mined on a chain that does not exist");
    // The fix took hours to write: the corrupt chain is well ahead already.
    assert!(g.s.bad_pre > BAD_PRE_START && g.s.bad_pre <= BAD_PRE_MAX, "bad_pre {}", g.s.bad_pre);
    assert!(g.chain_race().is_some_and(|(good, bad, _)| good == 0 && bad == g.s.bad_pre));
    // Without the patch, our blocks land on the bad chain and pay nothing.
    assert!(g.unpatched());
    assert_eq!(g.stale_p(), 1.0);
    let mut now = T;
    for _ in 0..1500 {
        now += 1000;
        g.step(1.0, now, true);
    }
    assert_eq!(g.s.era_own, 0);
    assert_eq!(g.s.wallet, 0);
    assert!(g.s.era_stale > 0, "unpatched blocks were found and rejected");
    let (good, bad) = g.chain_race().map(|(a, b, _)| (a, b)).unwrap();
    assert!(bad >= 1 && good < 53);
    // The patch is free and immediate.
    assert!(g.buy_research("patch", now));
    assert!(!g.unpatched());
    assert!(g.stale_p() < 0.05);
    assert!(!g.held(), "the race is on");
    while !g.era_complete() && now < T + 40_000_000 {
        now += 5000;
        g.step(5.0, now, true);
    }
    assert!(g.era_complete());
    let (good, bad) = g.chain_race().map(|(a, b, _)| (a, b)).unwrap();
    // No fixed distance: it is over when the corrected chain is the longer
    // one, and the attack's chain was as long as the patch found it.
    assert!(good > bad && bad >= g.s.bad_pre, "good {good} bad {bad}");
}

#[test]
fn block_170_unlocks_the_first_transaction_achievement() {
    let mut g = fresh("firsttx", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    let a = ACHIEVEMENTS.iter().find(|a| a.id == "firsttx").unwrap();
    assert_eq!(g.ach_progress(a).0, 0.0);
    let mut now = T;
    while g.core.height() < 170 && now < T + 10_000_000 {
        now += 2000;
        g.step(2.0, now, false);
        g.check_achievements(now);
    }
    assert!(g.s.seen_170);
    assert!(g.s.achievements.iter().any(|x| x == "firsttx"));
    // The milestone card is waiting, with the UTXO lesson.
    let (i, review) = g.ms_current().expect("milestone queued");
    assert_eq!(MILESTONES[i].id, "firsttx");
    assert!(!review);
}

#[test]
fn the_workshop_mines_blocks_at_a_playable_pace_without_optional_research() {
    // Only the mandatory stamper from 1997: the workshop must still work.
    let mut total = 0.0;
    for seed in 0..6i64 {
        let d = std::env::temp_dir().join(format!("atlas2-test-{}-chain{seed}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let t0 = T + seed * 7_777_777;
        let mut g = Game::open(d.to_str().unwrap(), "es", WASM, t0).unwrap();
        ready(&mut g);
        g.s.research.push("stamper".into());
        g.enter_era(1, t0);
        assert!(g.lab_rate() >= WORKSHOP_MIN_RATE);
        let mut now = t0;
        let mut secs = 0.0;
        while g.chain_valid() < 6 && secs < 900.0 {
            now += 32;
            secs += 0.032;
            g.step(0.032, now, false);
        }
        assert_eq!(g.chain_valid(), 6, "seed {seed}: only {} blocks in 15 min", g.chain_valid());
        // Tamper and repair also finishes.
        assert!(g.tamper(now));
        assert!(g.chain_valid() < 6);
        while !g.s.tamper_done && secs < 1800.0 {
            now += 32;
            secs += 0.032;
            g.step(0.032, now, false);
        }
        assert!(g.s.tamper_done, "seed {seed}");
        total += secs;
    }
    // About 11 s per block on average with no taps at all.
    assert!(total / 6.0 < 300.0, "average {} s", total / 6.0);
}

#[test]
fn milestones_show_once_and_reward_only_a_right_first_answer() {
    let mut g = fresh("milestones", "es");
    ready(&mut g);
    // Every milestone lies inside some mainnet era's stretch of history.
    for m in MILESTONES {
        let inside = ERAS.iter().any(|e| e.kind == Kind::Main && e.height <= m.height && era_end_height(e).map_or(e.id == "fees", |end| m.height <= end));
        // ...or in a gap the story skips, and is then told when the next chapter opens.
        let skipped = ERAS.iter().any(|e| e.kind == Kind::Main && e.height > m.height);
        assert!(inside || skipped, "{} at {} is not reachable", m.id, m.height);
        assert!(m.answer < 3);
    }
    // SegWit activates at the first block of its era.
    g.enter_era(era_index("segwit").unwrap(), T);
    g.s.speeds = vec![1, 50];
    g.s.speed = 50;
    let mut now = T;
    for _ in 0..40 {
        now += 1000;
        g.step(1.0, now, false);
    }
    let (i, _) = g.ms_current().expect("segwit milestone");
    let m = &MILESTONES[i];
    assert_eq!(m.id, "segwit");
    // The card takes over the Mine screen and no tap counts as a hash.
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("SegWit")));
    assert!(!ui::immediate(&g));
    let before = g.rig_rate();
    g.s.hw[6] = 1000;
    g.apply_params();
    let base = g.raw_rate();
    // Answering before reading the question does nothing.
    assert!(!g.ms_answer(m.answer, now));
    g.ms_phase = 1;
    assert!(g.ms_answer(m.answer, now));
    assert_eq!(g.s.ms_bonus, vec!["segwit".to_string()]);
    assert!((g.raw_rate() / base - (1.0 + MILESTONE_BONUS)).abs() < 1e-9);
    assert!(MILESTONES.windows(1).all(|m| m[0].bonus() > 0.0));
    // One try only.
    assert!(!g.ms_answer(m.answer, now));
    g.ms_close(now);
    assert!(g.ms_current().is_none());
    for _ in 0..20 {
        now += 1000;
        g.step(1.0, now, false);
    }
    assert!(g.ms_current().is_none(), "does not come back");
    // Re-reading from the timeline gives nothing more.
    g.ms_review = Some(i);
    g.ms_phase = 1;
    g.ms_answer(m.answer, now);
    assert_eq!(g.s.ms_bonus.len(), 1);
    g.ms_close(now);
    // A wrong answer marks it as seen without a bonus.
    let mut g2 = fresh("milestones-wrong", "en");
    ready(&mut g2);
    g2.enter_era(era_index("segwit").unwrap(), T);
    g2.step(1.0, T + 1000, false);
    g2.ms_phase = 1;
    assert!(!g2.ms_answer((m.answer + 1) % 3, T + 2000));
    assert!(g2.s.ms_bonus.is_empty());
    assert!(g2.s.ms_done.contains(&"segwit".to_string()));
    let _ = before;
}

#[test]
fn the_2013_fork_is_resolved_by_going_back_to_0_7() {
    let mut g = fresh("fork2013", "es");
    ready(&mut g);
    g.s.hw[4] = 3000;
    g.enter_era(era_index("fork2013").unwrap(), T);
    g.era_card_seen = true;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.speeds = vec![1, 20];
    g.s.speed = 20;
    g.apply_params();
    // The chapter opens on the last block both versions agree on.
    assert_eq!(g.core.height(), FORK_BLOCK - 1);
    assert!(g.unpatched() && g.split_live());
    let mut now = T;
    for _ in 0..60 {
        now += 1000;
        g.step(1.0, now, true);
    }
    // Both chains run from the first moment, and most miners are on 0.8.
    assert!(g.s.race_started);
    let f0 = g.race_unaware();
    assert!(f0 > 0.5 && f0 < 0.8, "share on 0.8 at first: {f0}");
    // Until the node goes back, your own machines feed the chain to beat.
    assert!(g.feeding_wrong_chain());
    let (bad_hs, good_hs) = g.race_rates();
    assert!(bad_hs > good_hs);
    assert_eq!(g.s.era_own, 0, "0.8 blocks are worthless");
    assert!(g.buy_research("downgrade", now));
    now += 1000;
    g.step(1.0, now, true);
    assert!(!g.feeding_wrong_chain() && g.s.fix_told);
    let mut last = g.race_unaware();
    while !g.era_complete() && now < T + 20_000_000 {
        now += 2000;
        g.step(2.0, now, true);
        assert!(g.race_unaware() <= last + 1e-12, "nobody goes back to 0.8");
        last = g.race_unaware();
    }
    assert!(g.era_complete(), "the chain everyone understands ends up ahead");
    let (good, bad, _) = g.chain_race().unwrap();
    assert!(good > bad && bad >= 1, "good {good} bad {bad}");
    assert_eq!(g.race_unaware(), 0.0);
}

#[test]
fn the_attack_lab_uses_your_own_farm_and_can_be_won_or_lost() {
    use hash_atlas::attack::{self, Phase};
    let mut g = fresh("attack", "es");
    ready(&mut g);
    g.s.hw[6] = 300; // a large 16 nm fleet for one miner in 2017: about 0.05 % of the network
    g.s.power = POWER.len() - 1;
    g.enter_era(era_index("segwit").unwrap(), T);
    // Locked until the 2018 milestone.
    assert!(!attack::unlocked(&g));
    assert!(!attack::start(&mut g, 0, T));
    g.s.ms_done.push("attack51".into());
    g.era_card_seen = true;
    // Nothing breaks during this test.
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.s.data_rev = DATA_REV;
    g.s.wallet = 100_000 * 100_000_000;
    g.page = Page::Attack;
    // Your share of BCH grows with the part of your farm you point at it.
    let q10 = attack::share_on_bch(&mut g, 0.10);
    let q100 = attack::share_on_bch(&mut g, 1.0);
    assert!(q10 < q100 && q100 > 0.5, "q10 {q10} q100 {q100}");
    assert!(q10 < 0.5);
    // The lab runs on the game's clock, on a network of real nodes.
    g.s.speeds = vec![1, 50];
    g.s.speed = 50;
    g.apply_params();
    let w0 = g.s.wallet;
    let full = g.my_rate();
    // The lab's tile turns green when an attack can be launched, and only then.
    assert!(attack::available(&mut g));
    g.page = Page::More;
    let out = ui::render(&mut g, 2000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "Puedes atacar ahora"), "{texts:?}");
    let w = g.s.wallet;
    g.s.wallet = 0;
    assert!(!attack::available(&mut g), "not without the money for a deposit");
    g.s.wallet = w;
    g.page = Page::Attack;
    g.attack.f = 1.0;
    assert_eq!(attack::confirmations(&g, 0), 6);
    assert!(attack::start(&mut g, 0, T));
    assert!(!attack::available(&mut g), "not while one is running");
    let st = g.attack.stake;
    assert_eq!(g.s.wallet, w0 - st as u64, "the BCH is bought up front");
    assert_eq!(g.my_rate(), 0.0, "the whole farm is away: it mines no Bitcoin meanwhile");
    assert!(full > 0.0);
    let mut now = T;
    assert!(!attack::publish(&mut g, now), "a shorter chain cannot be published");
    // Play it properly: wait for the credit and a lead of two, then publish
    // and let the blocks travel.
    let play = |g: &mut Game, now: &mut i64, lead: u32| {
        let mut published = false;
        while g.attack.phase == Phase::Running && *now < T + 3_600_000 * 40 {
            *now += 200;
            g.tick(*now);
            if !published && g.attack.credited && g.attack.secret >= g.attack.public + lead {
                published = attack::publish(g, *now);
            }
            // Fallen hopelessly behind: cut the losses.
            if !published && g.attack.public >= g.attack.secret + 8 {
                attack::abort(g, *now);
            }
        }
    };
    play(&mut g, &mut now, 2);
    assert_ne!(g.attack.phase, Phase::Running);
    assert!(g.attack.forgone > 0.0, "the redirected machines mined no Bitcoin");
    assert!(g.my_rate() > 0.0, "and they are back when it is over");
    // Over many attempts with the whole farm it works most of the time, but
    // not always: the honest chain keeps growing while your blocks travel.
    let (mut won, mut lost) = (0, 0);
    for _ in 0..30 {
        g.attack = Default::default();
        g.attack.f = 1.0;
        g.s.attacks_won = 0;
        g.s.attack_scares = 0;
        g.s.wallet = 100_000 * 100_000_000;
        assert!(attack::start(&mut g, 0, now));
        play(&mut g, &mut now, 2);
        if g.attack.phase == Phase::Won { won += 1 } else { lost += 1 }
    }
    eprintln!("ATTACK q100 {q100:.3} won {won} lost {lost}");
    assert!(won > lost && won >= 15, "with a majority it usually works: {won} of 30");
    assert!(g.s.achievements.iter().any(|a| a == "attacker"));
    // A tenth of the farm: slower than the honest miners, nearly always a loss.
    let (mut won, mut lost) = (0, 0);
    for _ in 0..12 {
        g.attack = Default::default();
        g.attack.f = 0.10;
        g.s.attacks_won = 0;
        g.s.attack_scares = 0;
        g.s.wallet = 100_000 * 100_000_000;
        assert!(attack::start(&mut g, 0, now));
        play(&mut g, &mut now, 1);
        if g.attack.phase == Phase::Won { won += 1 } else { lost += 1 }
        assert!(g.attack.phase != Phase::Lost || g.attack.payout < g.attack.stake, "a failed attack costs money");
    }
    assert!(lost >= 9, "a minority usually fails ({lost}/12 lost, {won} won)");
    // Exchanges react: two more confirmations after each success, and after
    // two the nodes refuse reorganisations deeper than ten blocks.
    g.s.attacks_won = 0;
    g.s.attack_scares = 0;
    let (stake0, honest0) = (attack::stake(&mut g, 0), attack::honest_hs(&mut g));
    assert_eq!(attack::bch_price(&g), 1.0);
    g.s.attacks_won = 1;
    assert_eq!(attack::confirmations(&g, 0), 8);
    assert!(!attack::reorg_limit(&g));
    // Each success leaves a cheaper coin, a thinner market and fewer honest miners.
    assert!((attack::bch_price(&g) - 0.70).abs() < 1e-9);
    assert!(attack::stake(&mut g, 0) < stake0 / 2, "the market takes smaller deposits");
    assert!(attack::honest_hs(&mut g) < honest0 * 0.71);
    g.s.attack_scares = 2;
    assert_eq!(attack::confirmations(&g, 0), 10, "failed attempts the network saw count too");
    g.s.attack_scares = 0;
    g.s.attacks_won = 2;
    assert_eq!(attack::confirmations(&g, 0), 11);
    g.s.attacks_won = 3;
    assert_eq!(attack::confirmations(&g, 0), 15);
    assert!(attack::reorg_limit(&g));
    assert!(attack::sealed(&g, 0) && !attack::start(&mut g, 0, now), "fifteen confirmations cannot be undone under a ten-block limit");
    // Forced through anyway (the limit arrived mid-attack): the nodes refuse it.
    g.s.attacks_won = 2;
    g.attack = Default::default();
    g.attack.f = 1.0;
    g.s.wallet = 100_000 * 100_000_000;
    assert!(attack::start(&mut g, 0, now));
    g.s.attacks_won = 3;
    play(&mut g, &mut now, 2);
    assert_eq!(g.attack.phase, Phase::Lost, "eleven confirmations cannot be undone under a ten-block limit");
    assert_eq!(g.attack.note, 5);
    assert_eq!(g.s.attack_scares, 1, "and the market saw the attempt");
    assert!(g.attack.note == 5 || g.attack.note == 4 || g.attack.note == 2);
}

#[test]
fn developer_tools_are_hidden_until_unlocked() {
    let mut g = fresh("dev", "es");
    ready(&mut g);
    assert!(!g.dev("btc", T), "locked by default");
    g.page = Page::Settings;
    g.scroll = 400.0;
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "devtap");
    for i in 0..7 {
        ui::press(&mut g, x, y, T + i * 100);
    }
    assert!(g.p.dev);
    // Finish the mailroom goals and jump eras.
    assert!(g.dev("goal", T + 1000));
    assert!(g.goal_done(Goal::Mail { n: 2, bits: MAIL_EASY_BITS }));
    for _ in 0..first_mainnet_era() {
        assert!(g.dev("era", T + 2000));
    }
    assert_eq!(g.kind(), Kind::Main);
    assert!(g.dev("btc", T + 3000));
    assert!(g.s.wallet > 0);
    assert!(g.dev("x1000", T + 3000));
    assert_eq!(g.speed(), DEV_SPEED);
    let h = g.core.height();
    assert!(g.dev("h1", T + 4000));
    assert!(g.core.height() > h + 1500, "an hour at ×1000 is thousands of blocks");
    assert!(g.s.dev_used);
    // The fast clock survives a reload.
    g.save(T + 5000);
    let dir = g.dir.clone();
    drop(g);
    let g2 = Game::open(dir.to_str().unwrap(), "es", WASM, T + 5001).unwrap();
    assert_eq!(g2.speed(), DEV_SPEED);
}

#[test]
fn every_upgrade_has_background_reading() {
    for r in RESEARCH {
        assert!(learn(r.id).is_some(), "research {} has no text", r.id);
    }
    for h in HARDWARE {
        assert!(learn(h.id).is_some(), "hardware {} has no text", h.id);
    }
    for (id, l) in LEARN {
        assert!(RESEARCH.iter().any(|r| r.id == *id) || HARDWARE.iter().any(|h| h.id == *id), "orphan text {id}");
        assert!(l.es.len() > 120 && l.en.len() > 120);
    }
    // The card unfolds its text, and the Library lists what has been reached.
    let mut g = fresh("learn", "es");
    ready(&mut g);
    // The SSE2 miner came with version 0.3.10, in August 2010.
    g.enter_era(era_index("overflow").unwrap(), T);
    g.page = Page::Research;
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "info:sse2");
    ui::press(&mut g, x, y, T + 1);
    let out = ui::render(&mut g, 845.0, T + 2, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("SSE2 es un juego de instrucciones")));
    g.page = Page::Library;
    let out = ui::render(&mut g, 845.0, T + 3, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Minero SSE2")));
    assert!(!texts.iter().any(|t| t.contains("Stratum V2")), "later eras stay hidden");
}

#[test]
fn fees_follow_real_history() {
    use hash_atlas::fees_data::mean_fee_sat;
    // No fees to speak of in 2009; the December 2017 frenzy; tiny fees in 2026.
    assert!(mean_fee_sat(1000) < 0.001e8, "2009: practically nothing");
    assert!(mean_fee_sat(500_000) > 3.0e8, "late 2017: several BTC per block");
    assert!(mean_fee_sat(840_500) > 0.5e8, "the 2024 halving window");
    assert!(mean_fee_sat(970_000) < 0.1e8);
    assert!(mean_fee_sat(2_000_000) > 0.0, "beyond the data there is still a tail");
    // The simulation pays them: your blocks in the frenzy carry real-sized fees.
    let mut g = fresh("fees", "es");
    ready(&mut g);
    g.s.hw[6] = 200_000;
    g.s.power = POWER.len() - 1;
    g.enter_era(era_index("segwit").unwrap(), T);
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    let mut now = T;
    while g.core.height() < 500_500 && now < T + 400_000_000 {
        now += 20_000;
        g.step(20.0, now, true);
    }
    let h = g.core.height();
    assert!(h >= 500_500);
    assert!(g.fee_btc_now() > 2.0, "fee level at {h}: {}", g.fee_btc_now());
    let per_block = g.s.era_fees as f64 / 1e8 / g.s.era_own.max(1) as f64;
    assert!(per_block > 0.5 && per_block < 6.0, "average fees per own block {per_block}");
}

#[test]
fn merged_mining_is_a_fading_extra_that_must_be_sold() {
    let mut g = fresh("merged", "es");
    ready(&mut g);
    g.s.hw[4] = 400_000;
    g.s.power = POWER.len() - 1;
    g.enter_era(era_index("fpga").unwrap(), T);
    // Nothing breaks during this test.
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.speeds = vec![1, 20];
    g.s.speed = 20;
    assert_eq!(g.merged_bonus(), 0.0, "nothing without the research");
    g.s.research.push("merged".into());
    g.s.research.push("auxnodes".into());
    let b0 = g.merged_bonus();
    assert!(b0 > 0.03 && b0 < 0.09, "Namecoin in 2012: {b0}");
    let mut now = T;
    let w0 = g.s.wallet;
    for _ in 0..600 {
        now += 5000;
        g.step(5.0, now, true);
    }
    let mined = g.s.wallet + g.immature_total() - w0;
    assert!(mined > 0);
    // Mined solo, the merged coins wait 100 blocks like the reward itself.
    assert!(g.immature_merged_total() > 0.0, "the newest ones are still maturing");
    assert!(g.s.immature_merged.iter().all(|(at, _)| g.core.height() < at + COINBASE_MATURITY));
    while g.s.merged_bag <= 0.0 && now < T + 40_000_000 {
        now += 5000;
        g.step(5.0, now, true);
    }
    let mined = g.s.wallet + g.immature_total() - w0;
    // Unsold: nothing reached the wallet, and the bag is worth less than it was.
    assert!(g.s.merged_bag > 0.0);
    assert!(g.s.merged_bag < mined as f64 * b0, "it decays while it waits");
    assert_eq!(g.s.total_merged, 0);
    let sold = g.dump();
    assert!(sold > 0 && g.s.merged_bag == 0.0);
    assert_eq!(g.s.wallet + g.immature_total(), w0 + mined + sold);
    // With the auto-dumper everything is sold at full value.
    // (Start clean: nothing left maturing from before.)
    g.mature(true);
    g.dump();
    g.s.research.push("autodump".into());
    let (w1, t1) = (g.s.wallet + g.immature_total(), g.s.total_merged);
    for _ in 0..600 {
        now += 5000;
        g.step(5.0, now, true);
    }
    // (Counting what is still maturing on both sides.)
    g.mature(true);
    let extra = g.s.total_merged - t1;
    assert!(extra > 0, "independent auxiliary finds are sold once mature");
    assert!(g.s.wallet > w1, "BTC and auxiliary mining both advance");
    assert_eq!(g.s.merged_bag, 0.0);
    // The extra fades with the chain's history, and Fractal burns out fast.
    let nmc = &MERGED[0];
    assert!(merged_rate(nmc, 163_296) > 4.0 * merged_rate(nmc, 400_000));
    let fractal = MERGED.iter().find(|m| m.id == "fractal").unwrap();
    assert_eq!(merged_rate(fractal, 859_999), 0.0);
    assert!(merged_rate(fractal, 860_000) > 0.09);
    assert!(merged_rate(fractal, 900_000) < 0.02);
}

#[test]
fn retiring_hardware_is_final_and_takes_two_taps() {
    let mut g = fresh("retire", "es");
    ready(&mut g);
    g.s.hw[0] = 4;
    g.enter_era(first_mainnet_era() + 1, T); // quad towers on sale, desktop PCs outdated
    g.s.wallet = 1_000_000 * 100_000_000;
    // The only machines you have cannot be retired, however old: with
    // nothing else hashing there would be no way to earn another.
    assert!(g.s.hw[0] > 0 && !g.can_retire(0) && g.retire_needs_newer(0));
    assert!(!g.retire_hw(0));
    assert!(!g.can_retire(1), "nothing owned of the newest type");
    assert!(g.buy_hw(1, T));
    assert!(g.can_retire(0) && !g.retire_needs_newer(0), "with a tower running, the desktops can go");
    assert!(g.s.hw_spent[1] > 0);
    assert!(!g.can_retire(1), "the newest generation cannot be retired");
    g.page = Page::Rigs;
    g.scroll = 300.0;
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "retire:0");
    // One tap only asks.
    assert_eq!(ui::press(&mut g, x, y, T + 100), "click");
    assert!(g.s.hw[0] > 0);
    let out = ui::render(&mut g, 845.0, T + 200, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("para siempre")));
    // The second tap is final.
    let (x, y) = hit(&g, "retire:0");
    assert_eq!(ui::press(&mut g, x, y, T + 300), "buy");
    assert_eq!(g.s.hw[0], 0);
    assert!(g.is_retired(0));
    assert!(!g.hw_available(0));
    assert!(!g.buy_hw(0, T + 400), "it cannot be bought again");
    assert!(g.s.achievements.iter().any(|a| a == "sunk"));
    let out = ui::render(&mut g, 845.0, T + 500, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "RETIRADO"));
    // Waiting too long cancels the question.
    g.enter_era(first_mainnet_era() + 2, T + 600);
    g.retire_ask = Some((1, T));
    g.page = Page::Rigs;
    ui::render(&mut g, 845.0, T + 60_000, -1);
    if let Some(h) = g.hits.iter().find(|b| b.id == "retire:1").cloned() {
        assert_eq!(ui::press(&mut g, h.x + 2.0, h.y + 2.0, T + 60_001), "click");
        assert!(g.s.hw[1] > 0);
    }
}

#[test]
fn every_achievement_unlocks_a_perk_that_really_applies() {
    use hash_atlas::perks::{perk_for, Perk, PERKS};
    for a in ACHIEVEMENTS {
        assert!(perk_for(a.id).is_some(), "achievement {} has no perk", a.id);
    }
    for p in PERKS {
        assert!(ACHIEVEMENTS.iter().any(|a| a.id == p.ach), "orphan perk {}", p.ach);
    }
    let mut g = fresh("perks", "es");
    ready(&mut g);
    g.s.hw[0] = 4;
    g.enter_era(first_mainnet_era() + 1, T);
    g.s.wallet = 0;
    let (hash, stale, fees, watts) = (g.raw_rate(), g.stale_p(), g.fee_mult(), g.watt_mult());
    let (hw, clock, cap, away) = (g.hw_price(1), g.speed_price(5).unwrap(), g.power_cap(), g.offline_cap());
    let research = g.research_cost(RESEARCH.iter().find(|r| r.id == "sse2").unwrap());
    for id in ["thousand", "stale", "pizza", "scrapyard", "wallet", "fast", "sunk", "historian", "scholar"] {
        g.s.achievements.push(id.into());
    }
    g.apply_params();
    assert!((g.raw_rate() / hash - 1.03).abs() < 1e-9);
    assert!((g.stale_p() / stale - 0.85).abs() < 1e-9);
    assert!((g.fee_mult() / fees - 1.05).abs() < 1e-9);
    assert!((g.watt_mult() / watts - 0.95).abs() < 1e-9);
    // (the hash perk also nudges the price curve, so only the direction is exact)
    let ratio = g.hw_price(1) as f64 / hw as f64;
    assert!(ratio > 0.90 && ratio < 1.10, "hardware price ratio {ratio}");
    assert!((g.speed_price(5).unwrap() as f64 / clock as f64 - 0.85).abs() < 1e-6);
    assert!((g.power_cap() / cap - 1.05).abs() < 1e-9);
    assert!((g.offline_cap() - away - 6.0 * 3600.0).abs() < 1e-6);
    let r2 = g.research_cost(RESEARCH.iter().find(|r| r.id == "sse2").unwrap());
    assert!((r2 as f64 / research as f64 - 0.85).abs() < 1e-6);
    // Tap perks.
    g.overclock = 0.0;
    g.tap(195.0, 600.0, T + 10);
    let plain = g.overclock;
    g.overclock = 0.0;
    g.s.achievements.push("finger".into());
    g.tap(195.0, 600.0, T + 20);
    assert!((g.overclock / plain - 1.5).abs() < 1e-9);
    assert!(PERKS.iter().any(|p| matches!(p.perk, Perk::Lab(_))));
}

#[test]
fn every_milestone_links_to_its_real_block() {
    let hex64 = |s: &str| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit());
    for m in MILESTONES {
        let l = LINKS.iter().find(|l| l.0 == m.id).unwrap_or_else(|| panic!("no link for {}", m.id));
        assert!(hex64(l.1), "block hash of {}", m.id);
        assert!(l.2.is_empty() || hex64(l.2), "txid of {}", m.id);
        assert!(block_url(m.id).unwrap().starts_with("https://mempool.space/block/0000"));
    }
    assert!(tx_url("pizza").unwrap().ends_with("a1075db55d416d3ca199f55b6084e2115b9345e16c5cf302fc80e9d5fbf5d48d?mode=details"));
    assert!(tx_url("segwit").is_none());
    // The card offers the links and pressing one asks the bridge to open it.
    let mut g = fresh("links", "es");
    ready(&mut g);
    g.ms_review = MILESTONES.iter().position(|m| m.id == "pizza");
    ui::render(&mut g, 845.0, T, -1);
    let h = g.hits.iter().find(|b| b.id.starts_with("url:https://mempool.space/tx/")).expect("tx link").clone();
    let r = ui::press(&mut g, h.x + 4.0, h.y + 4.0, T + 1);
    assert!(r.starts_with("url:https://mempool.space/tx/a1075db5"));
}

#[test]
fn found_block_shows_a_third_decimal_only_when_it_is_not_zero() {
    use hash_atlas::game::fmt_reward;
    assert_eq!(fmt_reward(5_000_000_000, true), "50.00 BTC");
    assert_eq!(fmt_reward(5_000_400_000, true), "50.004 BTC");
    assert_eq!(fmt_reward(5_012_000_000, false), "50,12 BTC");
    assert_eq!(fmt_reward(1_250_000_000, true), "12.50 BTC");
    assert_eq!(fmt_reward(312_500_000, false), "3,125 BTC");
    assert_eq!(fmt_reward(625_000_000, true), "6.25 BTC");
    assert_eq!(fmt_reward(631_740_000, true), "6.317 BTC");
}

/// A farm in the FPGA era (2012) holding about a tenth of the network.
fn farm(name: &str) -> Game {
    let mut g = fresh(name, "es");
    ready(&mut g);
    g.s.research.push("relay".into());
    g.enter_era(era_index("fpga").unwrap(), T);
    g.s.hw[4] = 1500;
    g.s.speeds = vec![1, 20];
    g.s.speed = 20;
    g.apply_params();
    g.era_card_seen = true;
    // Milestone cards are not what these tests are about.
    g.s.ms_done = MILESTONES.iter().map(|m| m.id.to_string()).collect();
    g
}
fn run(g: &mut Game, now: &mut i64, seconds: i64) {
    for _ in 0..seconds {
        *now += 1000;
        g.step(1.0, *now, true);
        g.last_real = *now;
    }
}

#[test]
fn pools_appear_when_they_first_existed() {
    let mut g = fresh("pools-open", "es");
    ready(&mut g);
    g.s.hw[2] = 10;
    g.enter_era(era_index("gpu").unwrap(), T);
    assert!(!g.pools_open(), "no pools in mid 2010");
    assert!(!g.join_pool(0, T));
    assert!(g.pool().is_none());
    g.enter_era(era_index("pools").unwrap(), T);
    assert!(g.pools_open(), "the first pool dates from December 2010");
    let pps = POOLS.iter().position(|p| p.id == "pps").unwrap();
    assert!(!g.pool_unlocked(pps), "PPS came later, in February 2011");
    // Only Slush exists, and it pays by score: nothing else can be picked.
    assert!(!g.join_offer(1, 0, T) && !g.join_offer(4, pps, T));
    assert!(g.join_offer(4, 0, T));
    assert_eq!((g.pool().unwrap().id, pool_names(g.era().id)[g.s.pool_node as usize - 1]), ("prop", "Slush"));
    assert_eq!(g.pool_fee(&POOLS[0]), 0.02);
    // In 2011 there are four pools; DeepBit offers PPS at its real 10 %.
    g.enter_era(era_index("handover").unwrap(), T);
    assert_eq!(pool_names(g.era().id)[g.s.pool_node as usize - 1], "Slush", "you stay with your pool while it is among the big ones");
    assert!(g.pool_unlocked(pps));
    assert!(g.join_offer(1, pps, T));
    assert_eq!(g.pool_fee(&POOLS[pps]), 0.10);
    assert!(!g.join_offer(2, pps, T), "BTC Guild did not pay per share yet in 2011");
    // Every model on offer in an era belongs to a pool that really had it,
    // and every model that already exists is offered by someone.
    for e in ERAS.iter().filter(|e| e.kind == Kind::Main) {
        let roster = pool_roster(e.id);
        for (name, offers) in roster.iter() {
            assert_eq!(name.is_empty(), offers.is_empty(), "{}", e.id);
        }
        if e.id == "halving4" || e.id == "fees" {
            assert!(roster.iter().any(|r| r.1.iter().any(|o| o.scheme == Scheme::Tides)), "{}", e.id);
        }
    }
    assert!(g.join_pool(0, T));
    assert_eq!(g.pool().unwrap().id, "prop");
    g.go_solo(T);
    assert!(g.pool().is_none());
    // Each kind of pool opens at its own height, in order.
    for w in POOLS.windows(2) {
        assert!(w[0].height < w[1].height);
    }
}

#[test]
fn solo_earns_a_little_more_than_a_pool_but_not_by_much() {
    let mut g = farm("pool-ev");
    let solo = g.solo_per_block();
    assert!(solo > 0.0);
    for (i, p) in POOLS.iter().enumerate() {
        if !g.pool_unlocked(i) {
            continue;
        }
        // The best fee on offer for this model among the era's real pools.
        let best = pool_roster(g.era().id).iter().flat_map(|r| r.1.iter()).filter(|o| o.scheme == p.scheme).map(|o| o.fee).fold(f64::MAX, f64::min);
        let ratio = solo / g.pool_per_block_at(p, best);
        assert!(ratio > 1.0 && ratio < 1.07, "{}: solo/pool = {ratio}", p.id);
    }
    // Later on, with the big fee-paying pools, the gap stays small too.
    g.enter_era(era_index("halving3").unwrap(), T);
    g.s.hw[7] = 3000;
    g.apply_params();
    let solo = g.solo_per_block();
    let fpps = POOLS.iter().find(|p| p.id == "fpps").unwrap();
    let ratio = solo / g.pool_per_block(fpps);
    assert!(ratio > 1.0 && ratio < 1.05, "fpps: {ratio}");
    // Without the relay network the gap almost closes: more races lost solo.
    let mut g = fresh("pool-ev2", "es");
    ready(&mut g);
    g.s.hw[3] = 50;
    g.enter_era(era_index("handover").unwrap(), T);
    // (Against Slush's 2 %. Pools that charged nothing, like BTC Guild in
    // 2011, did pay a little more than mining alone.)
    let ratio = g.solo_per_block() / g.pool_per_block_at(&POOLS[0], 0.02);
    assert!(ratio > 1.0 && ratio < 1.015, "no relay: {ratio}");
    assert!(g.solo_per_block() < g.pool_per_block_at(&POOLS[0], 0.0));
    assert!(g.pool_stale() < g.stale_p());
}

#[test]
fn a_pool_pays_your_part_of_every_block_and_solo_only_your_own() {
    let mut g = farm("pool-pay");
    g.s.speed = DEV_SPEED;
    g.apply_params();
    g.s.research.push("watchdog3".into());
    g.s.research.push("watchdog".into());
    g.s.next_outage = i64::MAX / 2;
    let mut now = T;
    let pps = POOLS.iter().position(|p| p.id == "pps").unwrap();
    assert!(g.join_pool(pps, now));
    let per_block = g.pool_per_block(&POOLS[pps]);
    let (w0, own0, net0) = (g.s.wallet, g.s.total_own, g.s.total_net);
    run(&mut g, &mut now, 300);
    let blocks = (g.s.total_own - own0) + (g.s.total_net - net0);
    assert!(blocks > 150, "blocks {blocks}");
    let got = (g.s.wallet - w0) as f64;
    let want = per_block * blocks as f64;
    assert!((got / want - 1.0).abs() < 0.12, "paid {got}, expected about {want}");
    assert!(g.s.pool_blocks > 0 && g.s.pool_blocks < blocks, "only some blocks are the pool's");
    assert!(g.pps_acc > 0.0 || g.s.total_pool > 0, "per-share income trickles in");
    assert_eq!(g.s.total_pool, g.s.wallet - w0);
    assert!(g.s.pool_found > 0, "your machines found blocks for the pool");
    // A proportional pool pays only when the pool finds the block.
    assert!(g.join_pool(0, now));
    let (paid0, own1, net1) = (g.s.pool_blocks, g.s.total_own, g.s.total_net);
    run(&mut g, &mut now, 300);
    let blocks = (g.s.total_own - own1) + (g.s.total_net - net1);
    let paid = g.s.pool_blocks - paid0;
    assert!(paid > 0 && paid < blocks, "pool blocks {paid} of {blocks}");
    assert!(g.s.recent.iter().any(|b| b.who == 4), "pool blocks are marked on the chain strip");
    // Back to solo: only your own accepted blocks pay.
    g.go_solo(now);
    let (pool_total, w1, own2) = (g.s.total_pool, g.s.wallet, g.s.total_own);
    run(&mut g, &mut now, 200);
    assert_eq!(g.s.total_pool, pool_total);
    assert!(g.s.total_own > own2 && g.s.wallet > w1);
    assert!(g.s.achievements.iter().any(|a| a == "teamwork") || { g.check_achievements(now); g.s.achievements.iter().any(|a| a == "teamwork") });
}

#[test]
fn late_in_the_campaign_you_are_one_miner_among_thousands() {
    let mut g = fresh("small", "es");
    ready(&mut g);
    g.enter_era(era_index("fees").unwrap(), T);
    let i = HARDWARE.len() - 1;
    let lot = HARDWARE[i].hs * g.lot_units(i) as f64;
    let part = lot / g.others_rate();
    assert!(part < 0.0001, "one lot is {part} of the network");
    g.s.wallet = u64::MAX / 4;
    g.s.power = POWER.len() - 1;
    for _ in 0..12 {
        g.buy_hw(i, T);
    }
    let share = g.share();
    assert!(share > 0.00003 && share < 0.0003, "share {share}");
    // At that size a pool pays every few blocks and solo once in thousands.
    let tides = POOLS.iter().find(|p| p.id == "fpps").unwrap();
    assert_eq!(g.pool_blocks_per_pay(tides), 1.0);
    assert!(1.0 / share > 500.0);
    // Prices follow your size: research stays affordable for a small miner.
    let sv2 = g.research_cost(RESEARCH.iter().find(|r| r.id == "sv2").unwrap());
    let per_day = g.solo_per_block() * 144.0;
    assert!((sv2 as f64) < per_day * 60.0, "sv2 {sv2} vs {per_day} a day");
}

#[test]
fn the_pool_that_followed_the_minority_chain_paid_nothing_meanwhile() {
    let mut g = fresh("split", "es");
    ready(&mut g);
    g.enter_era(era_index("fees").unwrap(), T);
    g.s.hw[HARDWARE.len() - 1] = 5000;
    g.s.power = POWER.len() - 1;
    g.apply_params();
    let tides = POOLS.iter().position(|p| p.id == "tides").unwrap();
    assert!(g.join_pool(tides, T));
    assert_eq!(g.pool_fee(&POOLS[tides]), 0.02);
    g.s.research.push("sv2".into());
    assert_eq!(g.pool_fee(&POOLS[tides]), TEMPLATE_FEE, "own templates halve the fee");
    g.s.node_down = true;
    assert_eq!(g.pool_fee(&POOLS[tides]), 0.02, "no node, no templates of your own");
    g.s.node_down = false;
    let (pay, _) = g.pool_block(1, SPLIT_BLOCK - 1, T);
    assert!(pay > 0);
    let w = g.s.wallet;
    assert_eq!(g.pool_block(1, SPLIT_BLOCK + 5, T), (0, false));
    assert_eq!(g.s.wallet, w);
    assert!(g.s.split_seen);
    assert!(g.pool_block(1, SPLIT_BLOCK + SPLIT_BLOCKS, T).0 > 0);
    // The card that tells the story links to the real block.
    let m = MILESTONES.iter().find(|m| m.id == "bip110").unwrap();
    assert_eq!(m.height, SPLIT_BLOCK);
    assert!(block_url("bip110").is_some());
}

#[test]
fn voices_from_history_appear_at_their_height_with_a_link_to_the_original() {
    assert!(VOICES.len() >= 12);
    for w in VOICES.windows(2) {
        assert!(w[0].height <= w[1].height, "{} is out of order", w[1].id);
    }
    for v in VOICES {
        assert!(v.url.starts_with("https://"), "{}", v.id);
        assert!(!v.text.es.is_empty() && !v.text.en.is_empty() && !v.context.es.is_empty());
    }
    let mut g = fresh("voices", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.speed = DEV_SPEED;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    let mut now = T;
    run(&mut g, &mut now, 240);
    assert!(g.core.height() >= 78);
    assert!(g.s.voices.iter().any(|v| v == "running") && g.s.voice_new);
    assert!(!g.s.voices.iter().any(|v| v == "pizza"), "the pizza post is from 2010");
    g.page = Page::Voices;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Ejecutando bitcoin")));
    assert!(g.hits.iter().any(|h| h.id == "url:https://x.com/halfin/status/1110302988") || g.max_scroll > 0.0);
    assert!(!g.s.voice_new, "opening the page clears the badge");
}

const FAR: i64 = i64::MAX / 2;
/// Switch off every fault clock except the ones a test sets itself.
fn calm(g: &mut Game) {
    g.s.next_node_fault = FAR;
    g.s.next_dev_fault = FAR;
    g.s.next_outage = FAR;
    g.s.next_net_fault = FAR;
}

#[test]
fn a_node_crash_stops_solo_mining_until_you_restart_it() {
    let mut g = farm("node-down");
    arm(&mut g);
    let mut now = T + 1000;
    g.tick(now);
    let sim = g.sim_ms();
    assert!(g.s.next_node_fault >= sim + 20 * 60_000, "faults are armed, never right away");
    assert_eq!(g.s.next_dev_fault, 0, "one risk until the miner leaves the node");
    // It crashes while you watch.
    calm(&mut g);
    g.force_fault("node", now);
    assert!(g.s.node_down && g.mining_blocked());
    assert_eq!(g.s.node_back_at, 0, "no watchdog: it waits for you");
    assert_eq!(g.my_rate(), 0.0);
    assert!(g.gear_rate() > 0.0);
    assert_eq!(g.tap(195.0, 600.0, now), "deny");
    let (own, hashes) = (g.s.total_own, g.s.manual_hashes);
    run(&mut g, &mut now, 120);
    assert_eq!(g.s.total_own, own, "nothing mines without the node");
    assert_eq!(g.s.manual_hashes, hashes);
    // In a pool the pool hands out the work.
    assert!(g.join_pool(0, now));
    assert!(!g.mining_blocked() && g.my_rate() > 0.0);
    // In a pool there is no node of your own: nothing of it is down, and
    // nothing of it can fail.
    assert!(!g.node_needed() && !g.s.node_down && g.s.next_node_fault == 0);
    assert_eq!(g.node_alert(), "");
    g.force_fault("node", now);
    assert!(!g.s.node_down, "no node, no node fault");
    // Back solo, your node starts up fresh, and can fail again.
    g.go_solo(now);
    assert!(g.node_needed() && !g.s.node_down && g.s.next_node_fault > g.sim_ms());
    calm(&mut g);
    g.force_fault("node", now);
    assert!(g.s.node_down && g.mining_blocked());
    // With the big box put aside, the alarm on the Mine screen restarts it.
    g.page = Page::Mine;
    g.node_box_hidden = true;
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    let (x, y) = hit(&g, "fix:all");
    assert_eq!(ui::press(&mut g, x, y, now), "buy");
    assert!(!g.s.node_down && g.my_rate() > 0.0);
    assert_eq!(g.s.restarts, 1);
    assert!(g.s.next_node_fault > g.sim_ms());
    calm(&mut g);
    g.s.speed = DEV_SPEED;
    run(&mut g, &mut now, 120);
    assert!(g.s.total_own > own);
}

#[test]
fn faults_run_on_the_simulated_clock_so_a_faster_clock_shortens_the_wait() {
    // The same crash, an hour of simulated time from now, at two clock speeds.
    let mut seen = Vec::new();
    for speed in [20u32, 100] {
        let mut g = farm(&format!("simclock-{speed}"));
        g.s.speeds = vec![1, speed];
        g.s.speed = speed;
        g.s.research.push("extminer".into());
        g.s.research.push("watchdog".into());
        g.apply_params();
        let mut now = T + 1000;
        g.tick(now);
        calm(&mut g);
        g.s.next_node_fault = g.sim_ms() + 3_600_000;
        let mut secs = 0;
        while !g.s.node_down && secs < 400 {
            run(&mut g, &mut now, 1);
            secs += 1;
        }
        // One simulated hour is 180 real seconds at ×20 and 36 at ×100.
        let want = 3600 / speed as i64;
        assert!((secs - want).abs() <= 2, "x{speed}: crashed after {secs} s, expected {want}");
        // The watchdog needs 30 simulated minutes: 90 real seconds at ×20, 18 at ×100.
        let wait = g.real_seconds_until(g.s.node_back_at);
        let want = 1800.0 / speed as f64;
        assert!((wait - want).abs() <= 1.5, "x{speed}: watchdog in {wait} s, expected {want}");
        let mut back = 0;
        while g.s.node_down && back < 200 {
            run(&mut g, &mut now, 1);
            back += 1;
        }
        assert!((back as f64 - want).abs() <= 2.5, "x{speed}: back after {back} s");
        assert_eq!(g.s.auto_restarts, 1);
        seen.push(secs);
    }
    assert!(seen[0] > seen[1] * 4);
}

#[test]
fn a_crash_while_away_costs_the_rest_of_the_absence_unless_a_watchdog_restarts() {
    // No watchdog: the node falls one simulated hour into a ten-hour absence.
    let mut g = farm("away-down");
    let t0 = T + 1000;
    g.tick(t0);
    calm(&mut g);
    g.s.next_node_fault = g.sim_ms() + 3_600_000;
    let back = t0 + 10 * 3_600_000;
    g.last_real = back;
    g.settle_away(10.0 * 3600.0, back);
    let a = g.away.clone().unwrap();
    assert!(g.s.node_down && a.node_fault);
    // At ×20 that hour is three real minutes: the rest of the ten hours is lost.
    assert!((a.down_s - (36_000.0 - 180.0)).abs() < 10.0, "down for {} s", a.down_s);
    let lost = a.own;
    // Same absence with the node watchdog.
    let mut g = farm("away-watchdog");
    g.s.research.push("watchdog".into());
    g.apply_params();
    g.tick(t0);
    calm(&mut g);
    g.s.next_node_fault = g.sim_ms() + 3_600_000;
    assert_eq!(g.watchdog_minutes(), 30.0, "the first watchdog is a slow home-made script");
    g.last_real = back;
    g.settle_away(10.0 * 3600.0, back);
    let a = g.away.clone().unwrap();
    assert!(a.auto >= 1 && g.s.auto_restarts >= 1);
    // Each crash costs half a simulated hour; the node keeps crashing and
    // coming back for the 200 simulated hours you were away.
    assert!(a.down_s > 60.0 && a.down_s < 0.2 * 36_000.0, "down for {} s", a.down_s);
    assert!(a.own > lost * 10, "with watchdog {} blocks, without {}", a.own, lost);
    // Better watchdogs are faster, down to what a person on call would manage.
    g.s.research.push("watchdog2".into());
    assert_eq!(g.watchdog_minutes(), 10.0);
    g.s.research.push("watchdog3".into());
    assert_eq!(g.watchdog_minutes(), 3.0);
    assert!(RESEARCH.iter().flat_map(|r| r.effect.iter()).all(|e| !matches!(e, Effect::WatchdogDelay(m) if *m < 3.0)));
    // Linux and a proper server make the node crash less often.
    let base = g.node_fault_mean();
    assert_eq!(g.node_os(), "Windows");
    g.s.research.push("linux".into());
    assert_eq!(g.node_os(), "Linux");
    assert!((g.node_fault_mean() / base - 2.0).abs() < 1e-9);
}

#[test]
fn miners_fail_on_their_own_once_they_run_outside_the_node() {
    let mut g = farm("dev-down");
    g.s.hw[3] = 40;
    g.s.research.push("extminer".into());
    g.s.wallet = 1_000_000 * 100_000_000;
    // (A site big enough for both kinds of machine to have power.)
    g.s.power = POWER.len() - 1;
    g.apply_params();
    arm(&mut g);
    let mut now = T + 1000;
    g.tick(now);
    assert!(g.s.next_dev_fault > g.sim_ms(), "a second risk: the miners");
    calm(&mut g);
    let full = g.my_rate();
    g.force_fault("miner", now);
    assert_eq!(g.s.dev_down.len(), 1);
    assert!(!g.s.node_down && !g.mining_blocked());
    let i = HARDWARE.iter().position(|h| h.id == g.s.dev_down[0]).unwrap();
    assert!(i == 3 || i == 4);
    assert!(g.my_rate() < full && g.my_rate() > 0.0, "only that kind of miner stops");
    // Device watchdogs come after the node's.
    assert!(!g.buy_watchdog(i, now));
    g.s.research.push("watchdog".into());
    g.page = Page::Rigs;
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    assert!(g.hits.iter().any(|h| h.id == format!("fix:dev:{i}")) || g.max_scroll > 0.0);
    assert!(g.restart_dev(i, now));
    assert!((g.my_rate() / full - 1.0).abs() < 1e-9);
    assert!(g.buy_watchdog(i, now));
    assert!(g.has_watchdog(i) && !g.buy_watchdog(i, now));
    // From now on a fault of that kind comes back by itself, after a while.
    let other = if i == 3 { 4 } else { 3 };
    assert!(g.buy_watchdog(other, now));
    calm(&mut g);
    g.force_fault("miner", now);
    assert_eq!(g.s.dev_down.len(), 1, "it still goes down");
    assert_eq!(g.s.auto_restarts, 0);
    let k = HARDWARE.iter().position(|h| h.id == g.s.dev_down[0]).unwrap();
    let wait = g.real_seconds_until(g.dev_back_at(k));
    assert!((wait - 90.0).abs() < 1.0, "30 simulated minutes at x20 are 90 s, got {wait}");
    calm(&mut g);
    run(&mut g, &mut now, 95);
    assert!(g.s.dev_down.is_empty() && g.s.dev_back.is_empty());
    assert_eq!(g.s.auto_restarts, 1);
}

#[test]
fn a_power_cut_stops_everything_and_a_battery_or_generator_softens_it() {
    // No backup: nothing runs while it lasts, and then it all needs starting.
    let mut g = farm("outage");
    g.s.research.push("extminer".into());
    g.apply_params();
    arm(&mut g);
    let mut now = T + 1000;
    g.tick(now);
    assert!(g.s.next_outage >= g.sim_ms() + 20 * 86_400_000, "power cuts are rare");
    calm(&mut g);
    g.force_fault("power", now);
    assert!(g.power_out() && g.anything_down());
    assert_eq!(g.s.outages, 1);
    assert_eq!(g.my_rate(), 0.0);
    assert_eq!(g.tap(195.0, 600.0, now), "deny");
    assert!(!g.restart_node(now), "you cannot restart anything without power");
    assert!(g.join_pool(0, now));
    assert_eq!(g.my_rate(), 0.0, "a pool cannot help machines that are off");
    g.go_solo(now);
    // 2 to 8 simulated hours: at ×20 that is 6 to 24 real minutes.
    let wait = g.real_seconds_until(g.s.power_out_until);
    assert!((359.0..=1441.0).contains(&wait), "lasts {wait} real seconds");
    g.check_achievements(now);
    assert!(g.s.achievements.iter().any(|a| a == "blackout"));
    calm(&mut g);
    run(&mut g, &mut now, wait as i64 + 3);
    assert!(!g.power_out());
    assert!(g.s.node_down && g.s.dev_down.len() == 1, "a hard cut leaves everything off");
    assert_eq!(g.restart_all(now), 2);
    assert!(g.my_rate() > 0.0);
    assert!(g.s.next_outage > g.sim_ms());
    // With a battery everything comes back by itself.
    let mut g = farm("outage-ups");
    g.s.research.push("ups".into());
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    g.force_fault("power", now);
    assert!(g.power_out());
    let wait = g.real_seconds_until(g.s.power_out_until);
    calm(&mut g);
    run(&mut g, &mut now, wait as i64 + 3);
    assert!(!g.anything_down() && g.my_rate() > 0.0);
    // With a generator the farm never stops.
    let mut g = farm("outage-gen");
    g.s.research.push("ups".into());
    g.s.research.push("generator".into());
    let now = T + 1000;
    g.tick(now);
    g.force_fault("power", now);
    assert!(!g.power_out() && g.my_rate() > 0.0);
    assert_eq!(g.s.outages, 1);
}

#[test]
fn a_new_era_counts_your_whole_farm_even_if_the_node_is_down() {
    let mut up = farm("era-up");
    let mut down = farm("era-down");
    up.tick(T + 1000);
    down.tick(T + 1000);
    calm(&mut up);
    calm(&mut down);
    down.force_fault("node", T + 1000);
    assert!(down.s.node_down);
    let next = era_index("halving1").unwrap();
    up.enter_era(next, T + 2000);
    down.enter_era(next, T + 2000);
    assert!(down.s.node_down, "it is still down afterwards");
    let ratio = down.core.difficulty() / up.core.difficulty();
    assert!((ratio - 1.0).abs() < 1e-6, "difficulty ratio {ratio}");
}

#[test]
fn pool_blocks_celebrate_according_to_who_found_them_and_how_the_pool_pays() {
    use hash_atlas::fx::FxKind;
    // Proportional pool: every pool block shows your part, never the whole reward.
    let mut g = farm("pool-fx");
    g.s.speed = DEV_SPEED;
    assert!(g.join_pool(0, T));
    let mut now = T;
    let (mut mine, mut theirs) = (0, 0);
    for _ in 0..400 {
        now += 1000;
        g.step(1.0, now, false);
        g.last_real = now;
        let fx: Vec<_> = g.fx.drain(..).collect();
        for f in fx {
            match f.kind {
                FxKind::BlockWin { text, .. } => {
                    mine += 1;
                    assert!(text.starts_with('+') && !text.starts_with("+50"), "your part, not 50 BTC: {text}");
                }
                FxKind::PoolBlock { text, .. } => {
                    theirs += 1;
                    // The banner shows what reached your wallet, not the pool's 50 BTC.
                    assert_eq!(text, format!("+{}", fmt_btc(g.s.pool_last, false)));
                    let part = g.pool_part(&POOLS[0]);
                    let want = 50.0e8 * part * 0.98;
                    assert!((g.s.pool_last as f64 / want - 1.0).abs() < 0.05, "paid {} of an expected {want}", g.s.pool_last);
                    assert!(g.s.pool_last < 25_0000_0000, "{text}");
                }
                _ => {}
            }
        }
    }
    assert!(mine > 0 && theirs > 0, "mine {mine}, theirs {theirs}");
    // Per-share pool: every network block pays for the work done since the last one.
    let pps = POOLS.iter().position(|p| p.id == "pps").unwrap();
    assert!(g.join_pool(pps, now));
    let (mut mine, mut theirs, mut ticks) = (0, 0, 0);
    let w0 = g.s.wallet;
    for _ in 0..1200 {
        now += 333;
        g.tick(now);
        for f in g.fx.drain(..) {
            match f.kind {
                FxKind::BlockWin { text, .. } => {
                    mine += 1;
                    assert!(text.is_empty(), "no amount on a PPS block: {text}");
                }
                FxKind::PoolBlock { text, .. } => {
                    theirs += 1;
                    assert!(text.is_empty());
                }
                FxKind::PoolTick { text, .. } => {
                    ticks += 1;
                    assert!(text.starts_with('+') && text.ends_with("BTC"));
                }
                _ => {}
            }
        }
    }
    assert!(mine > 0 && theirs > 0);
    assert!(ticks > 100 && ticks < 1000, "one payment per network block, not a drizzle: got {ticks} in 400 s");
    assert!(g.s.wallet > w0);
}

#[test]
fn competitors_answer_harder_in_industrial_eras_so_you_stay_small() {
    for (era, cap) in [("gpu", 0.30), ("handover", 0.08), ("asic", 0.012), ("fees", 0.0006)] {
        let mut g = fresh(era, "es");
        ready(&mut g);
        let e = era_index(era).unwrap();
        g.enter_era(e, T);
        let i = (0..HARDWARE.len()).filter(|&i| g.hw_available(i)).max().unwrap();
        // Even an absurdly large farm cannot pass the era's ceiling.
        g.s.hw[i] = (g.others_rate() * 50.0 / HARDWARE[i].hs) as u64;
        g.s.power = POWER.len() - 1;
        let unlimited = g.raw_rate() / (g.raw_rate() * (1.0 + follow_for(e)));
        assert!(unlimited < cap, "{era}: ceiling {unlimited}");
        assert!((1.0 / (1.0 + follow_for(e)) - unlimited).abs() < 1e-9);
    }
    // The node going down does not make the rest of the network vanish.
    let mut g = farm("react");
    g.tick(T + 1000);
    g.apply_params();
    let before = g.others_rate();
    g.force_fault("node", T + 1000);
    assert!(g.s.node_down && g.my_rate() == 0.0);
    let after = g.others_rate();
    assert!((after / before - 1.0).abs() < 1e-6, "others {before} -> {after}, installed {}", g.installed_rate());
}

#[test]
fn the_workshop_goes_back_to_block_2_to_repair_and_lets_you_look_at_the_past() {
    let mut g = fresh("chain-view", "es");
    ready(&mut g);
    g.enter_era(1, T);
    g.era_card_seen = true;
    g.buy_research("nonces", T);
    let mut now = T;
    while g.chain_valid() < 8 && now < T + 3_600_000 {
        now += 1000;
        g.step(1.0, now, true);
    }
    assert!(g.chain_valid() >= 8);
    // Once there is a chain to cheat on, the row waits on block 2: that is
    // the block the chapter asks you to touch.
    let (start, max_start) = g.chain_window();
    assert!(max_start > 0 && start == 0, "block 2 in view: {start}");
    // Tampering breaks block 2: the row stays on it.
    assert!(g.tamper(now));
    assert_eq!(g.chain_candidate().1, 1, "block 2 is mined again");
    let (start, _) = g.chain_window();
    assert_eq!(start, 0, "genesis, block 1 and the broken block 2 are in view");
    // Arrows (or a sideways slide) walk along the chain.
    g.page = Page::Mine;
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    assert!(!g.hits.iter().any(|h| h.id == "chain:left"));
    let (x, y) = hit(&g, "chain:right");
    assert_eq!(ui::press(&mut g, x, y, now), "click");
    assert_eq!(g.chain_window().0, 1);
    assert!(g.chain_scroll(1) && g.chain_scroll(1));
    assert_eq!(g.chain_window().0, 3);
    assert!(g.chain_scroll(-1));
    assert_eq!(g.chain_window().0, 2);
    // The view stays where the player left it until the block being mined
    // changes; then it follows the work again.
    let valid = g.chain_valid();
    g.tap(195.0, 650.0, now + 10);
    if g.chain_valid() == valid {
        assert_eq!(g.chain_window().0, 2);
    }
    // As the repair advances, the row follows the block being re-mined.
    while g.s.tampered && now < T + 7_200_000 {
        now += 1000;
        g.step(1.0, now, true);
    }
    assert!(g.s.tamper_done);
    let (start, max_start) = g.chain_window();
    assert_eq!(start, max_start);
}

#[test]
fn a_save_from_another_campaign_revision_starts_a_new_campaign() {
    let mut g = farm("old-save");
    let mut old = g.s.clone();
    old.data_rev = DATA_REV - 1;
    assert!(!g.accept(old), "nothing is published yet: no migrations");
    let same = g.s.clone();
    assert!(g.accept(same));
}

#[test]
fn a_faster_computer_breaks_the_workshop_and_ten_minutes_fixes_it() {
    // The chapters come right after the chain workshop and before the lab.
    let rush = era_index("rush").unwrap();
    assert_eq!(rush, era_index("chain").unwrap() + 1);
    assert_eq!(era_index("tempo").unwrap(), rush + 1);
    assert_eq!(era_index("lab").unwrap(), rush + 2);
    assert_eq!(ERAS[rush].film, Some("rush"));
    assert!(hash_atlas::cinema::film("rush").is_some() && hash_atlas::cinema::film("tempo").is_some());
    let mut g = fresh("rush", "es");
    ready(&mut g);
    g.enter_era(rush, T);
    g.era_card_seen = true;
    let mut now = T;
    // Slow at first: a block every several seconds, hardly any collisions.
    let slow = g.rush_bps();
    assert!(slow < 0.25, "starts at {slow} blocks/s");
    assert!(collision_chance(1.0 / slow, RUSH_DELAY_S) < 0.15);
    assert!(!g.buy_research("cpu2", now), "first watch the old machine mine a few blocks");
    let mut secs = 0.0;
    let mut stages = Vec::new();
    for _ in 0..4000 {
        now += 500;
        secs += 0.5;
        g.step(0.5, now, true);
        for id in ["cpu2", "cores", "tuned", "pushed"] {
            if g.buy_research(id, now) {
                stages.push((id, secs, g.s.rush_forks));
            }
        }
        if g.era_complete() {
            break;
        }
    }
    assert_eq!(stages.len(), 4, "four upgrades, each doubling the pace: {stages:?}");
    // Each stage lasts long enough to see what changes.
    for w in stages.windows(2) {
        assert!(w[1].1 - w[0].1 >= 12.0, "stages too close: {stages:?}");
    }
    assert!(secs >= 150.0 && secs <= 420.0, "the chapter takes {secs} s without tapping");
    assert!(g.rush_bps() >= 3.0 && g.rush_bps() < 3.3, "{} blocks/s", g.rush_bps());
    assert!(g.s.rush_forks >= 250 && g.s.rush_forks < g.s.rush_blocks);
    assert!(collision_chance(1.0 / g.rush_bps(), RUSH_DELAY_S) > 0.7, "at 3 a second most blocks collide");
    assert!(g.era_complete());
    // One tap is still one real hash attempt.
    let h = g.s.manual_hashes;
    g.tap(195.0, 650.0, now);
    assert_eq!(g.s.manual_hashes, h + 1);
    // The screen shows the two computers and the cost.
    g.page = Page::Mine;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("BLOQUES POR SEGUNDO")));
    // Next chapter: choose the pace.
    g.advance_era(now);
    assert_eq!(g.era().id, "tempo");
    // (Without the film, the journey to the new year plays first.)
    g.fx.clear();
    g.page = Page::Mine;
    g.era_card_seen = true;
    assert!(!g.buy_research("tenmin", now), "try them first");
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    for i in 1..4 {
        let (x, y) = hit(&g, &format!("tempo:{i}"));
        assert_eq!(ui::press(&mut g, x, y, now), "click");
        for _ in 0..200 {
            now += 500;
            g.step(0.5, now, true);
        }
        let seen = g.s.tempo_seen as f64;
        let lost = g.s.tempo_lost as f64 / seen;
        let want = collision_chance(TEMPO_INTERVALS[i], TEMPO_DELAY_S);
        assert!((lost - want).abs() < 0.12, "interval {i}: lost {lost}, expected {want}");
    }
    // Ten minutes: about 2 % lost and an hour for six confirmations.
    let p10 = collision_chance(600.0, TEMPO_DELAY_S);
    assert!(p10 > 0.01 && p10 < 0.03);
    assert!(collision_chance(10.0, TEMPO_DELAY_S) > 0.6);
    assert!(g.buy_research("tenmin", now));
    assert!(g.era_complete());
    g.advance_era(now);
    assert_eq!(g.era().id, "lab");
}

#[test]
fn labs_can_be_replayed_each_keeps_its_state_and_only_the_open_one_moves() {
    // A campaign that has reached mainnet, with some BTC and a few blocks.
    let mut g = fresh("replay", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.wallet = 123 * 100_000_000;
    let mut now = T;
    for _ in 0..30 {
        now += 1000;
        g.step(1.0, now, true);
    }
    g.last_real = now;
    let (height, wallet, era) = (g.core.height(), g.s.wallet, g.s.era);
    assert!(!g.can_replay(era), "only what has been left behind");
    let chain = era_index("chain").unwrap();
    let rush = era_index("rush").unwrap();
    assert!(g.can_replay(chain) && g.can_replay(0) && !g.has_slot(chain));
    // The Timeline offers it.
    g.page = Page::Era;
    ui::render(&mut g, 845.0, now, -1);
    let (x, y) = hit(&g, &format!("lab:go:{chain}"));
    assert_eq!(ui::press(&mut g, x, y, now), "era");
    assert!(g.s.visiting && g.era().id == "chain" && g.page == Page::Mine);
    assert_eq!(g.campaign_era(), era);
    assert_eq!(g.chain_valid(), 0, "a clean workshop");
    assert!(!g.has("nonces"), "its research is earned again");
    // Play it for a while, including some time away: only this lab moves.
    now += 600_000;
    g.last_real = now;
    g.settle_away(600.0, now);
    let blocks = g.chain_valid();
    assert!(blocks >= 3, "the workshop miner worked while away: {blocks}");
    assert!(g.buy_research("nonces", now));
    assert!(g.advance_era(now).is_empty() && g.era().id == "chain", "a replay does not move the campaign");
    // Hop to another lab, then home.
    assert!(g.visit_lab(rush, false, now));
    assert!(g.s.visiting && g.era().id == "rush" && g.has_slot(chain));
    for _ in 0..40 {
        now += 1000;
        g.step(1.0, now, true);
    }
    let rush_blocks = g.s.rush_blocks;
    assert!(rush_blocks > 0);
    g.page = Page::Mine;
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    let (x, y) = hit(&g, "lab:home");
    assert_eq!(ui::press(&mut g, x, y, now), "era");
    // The campaign is exactly where it was: no blocks, no BTC, no time.
    assert!(!g.s.visiting && g.s.era == era);
    assert_eq!((g.core.height(), g.s.wallet), (height, wallet));
    assert!(g.has_slot(chain) && g.has_slot(rush));
    // It survives a save and reload, and each lab is as it was left.
    let json = g.export_json(now);
    assert!(g.import_json(&json, now));
    assert!(g.visit_lab(chain, false, now));
    assert_eq!(g.chain_valid(), blocks);
    assert!(g.has("nonces"));
    assert!(g.visit_lab(rush, false, now));
    assert_eq!(g.s.rush_blocks, rush_blocks);
    // Starting over wipes only that lab.
    assert!(g.return_home(now));
    assert!(g.visit_lab(chain, true, now));
    assert_eq!(g.chain_valid(), 0);
    assert!(g.return_home(now));
    assert_eq!((g.core.height(), g.s.wallet), (height, wallet));
}

#[test]
fn the_phone_is_told_when_the_node_will_need_a_hand() {
    let mut g = farm("node-alert");
    arm(&mut g);
    let now = T + 1000;
    g.tick(now);
    let alert = g.node_alert();
    let secs: f64 = alert.lines().next().unwrap().parse().unwrap();
    assert!(secs >= 59.0, "the alarm waits for the fault (20 simulated minutes at ×20): {alert}");
    assert_eq!(alert.lines().count(), 3, "seconds, title and text");
    calm(&mut g);
    g.force_fault("node", now);
    assert!(g.node_alert().starts_with("0\n"), "already down: tell them now");
    g.restart_node(now);
    // With a watchdog it comes back by itself: nothing to say.
    g.s.research.push("extminer".into());
    g.s.research.push("watchdog".into());
    assert!(g.node_watchdog());
    assert_eq!(g.node_alert(), "");
}

#[test]
fn texts_in_fixed_slots_fit_without_being_cut() {
    use hash_atlas::draw::wrap;
    for e in ERAS.iter() {
        for gd in e.goals {
            for t in [gd.why.es, gd.why.en] {
                assert!(wrap(t, 54).len() <= 2, "goal text too long for its card: {t}");
            }
        }
    }
}

#[test]
fn a_simple_site_fails_less() {
    let mut g = farm("simple");
    g.s.research.push("extminer".into());
    assert_eq!(g.kinds_running(), 1);
    let one = g.miner_fault_mean();
    g.s.hw[3] = 10;
    let two = g.miner_fault_mean();
    g.s.hw[2] = 10;
    let three = g.miner_fault_mean();
    assert!((two - hash_atlas::ops::FAULT_MEAN_S).abs() < 1e-6, "two kinds is the reference");
    assert!(one > two && two > three, "{one} {two} {three}");
    // Retiring the oldest brings the faults back down.
    g.enter_era(HARDWARE[5].era, T);
    assert!(g.retire_hw(2));
    assert!((g.miner_fault_mean() - two).abs() < 1e-6);
}

#[test]
fn every_era_has_an_opening_and_a_closing_film() {
    use hash_atlas::cinema;
    for e in ERAS.iter() {
        let f = e.film.unwrap_or_else(|| panic!("era {} has no opening film", e.id));
        let f = cinema::film(f).unwrap_or_else(|| panic!("film {f} missing"));
        assert_eq!(f.era, e.id);
        assert!(!cinema::is_outro(f.id));
        let o = cinema::outro_for(e.id).unwrap_or_else(|| panic!("era {} has no closing film", e.id));
        assert_eq!(o.id, format!("end_{}", e.id));
        assert!(matches!(o.lines.last().unwrap().beat, cinema::Beat::Done));
        assert!(o.lines.len() >= 4);
    }
    // Every film has narration cues for each of its lines in both languages.
    for f in cinema::all_films() {
        for en in [true, false] {
            let t = cinema::timings_for(f, en);
            assert_eq!(t.len(), f.lines.len());
            assert!(t.windows(2).all(|w| w[1].0 >= w[0].1), "{}: lines overlap", f.id);
        }
    }
}

#[test]
fn finishing_an_era_plays_its_closing_film_and_then_travels() {
    let mut g = fresh("outro", "es");
    ready(&mut g);
    g.p.dev = true;
    for _ in 0..20 {
        if g.era_complete() {
            break;
        }
        g.dev("goal", T);
    }
    assert!(g.era_complete());
    g.page = Page::Goals;
    g.scroll = 0.0;
    ui::render(&mut g, 2400.0, T, -1);
    let (x, y) = hit(&g, "next_era");
    let r = ui::press(&mut g, x, y, T + 10);
    assert_eq!(r, "vo:play:end_hashcash");
    assert_eq!(g.page, Page::Cinema);
    assert_eq!(g.era().id, "hashcash", "still here while the film plays");
    let out = ui::render(&mut g, 845.0, T + 400_000, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Viajar a la siguiente era")), "{texts:?}");
    // Its end (or skipping it) moves on, straight into the next opening film.
    g.p.autofilm = true;
    let r = hash_atlas::cinema::press(&mut g, "cine:try", T + 400_100);
    assert_eq!(g.era().id, "chain");
    assert_eq!(r, "vo:play:chain");
    assert_eq!(g.cinema.id, "chain");
    // From the screening room it only plays.
    hash_atlas::cinema::press(&mut g, "cine:close", T + 400_200);
    hash_atlas::cinema::open(&mut g, "end_hashcash", T + 400_300);
    hash_atlas::cinema::press(&mut g, "cine:try", T + 400_400);
    assert_eq!(g.era().id, "chain");
}

#[test]
fn the_pools_chapter_makes_you_mine_solo_keep_a_node_and_join_a_pool() {
    let mut g = fresh("pools-era", "es");
    ready(&mut g);
    let pools = era_index("pools").unwrap();
    assert_eq!(pools + 1, era_index("handover").unwrap(), "between the overflow and the handover");
    assert_eq!(ERAS[pools].film, Some("pool"));
    g.s.hw[2] = 400;
    g.enter_era(pools, T);
    g.era_card_seen = true;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    assert!(g.pools_open(), "the first pool exists from the first block of the chapter");
    let goals = g.era().goals;
    assert_eq!(goals[0].goal, Goal::SoloBlocks(1));
    // A block found solo counts; the next goal makes the node go down soon.
    g.s.era_solo = 1;
    assert_eq!(g.current_goal(), Some(1));
    let mut now = T + 1000;
    g.tick(now);
    g.s.next_node_fault = 0;
    g.s.next_outage = FAR;
    g.arm_faults(now);
    let wait = (g.s.next_node_fault - g.sim_ms()) as f64 / 1000.0;
    assert!(wait > 0.0 && wait <= hash_atlas::ops::FAULT_MIN_S + 1.0, "the lesson does not wait for luck: {wait}");
    let mut secs = 0;
    while !g.s.node_down && secs < 600 {
        run(&mut g, &mut now, 1);
        secs += 1;
    }
    assert!(g.s.node_down, "the node went down");
    assert!(g.restart_node(now));
    assert_eq!(g.current_goal(), Some(2), "it came back: on to improving it");
    g.s.research.push("linux".into());
    assert_eq!(g.current_goal(), Some(3));
    // Joining the pool: no node any more, and its blocks start counting.
    assert!(g.join_pool(0, now));
    assert_eq!(g.current_goal(), Some(4));
    assert!(!g.node_needed());
    g.page = Page::Rigs;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Sin nodo propio")), "{texts:?}");
    g.s.era_pool_blocks = 3;
    assert_eq!(g.current_goal(), Some(5));
    // The page of the pool says what you gain and what you give up.
    g.page = Page::Pool;
    g.last_real = now;
    let out = ui::render(&mut g, 2400.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("LO QUE CEDES")) && texts.iter().any(|t| t.contains("LO QUE GANAS")));
}

#[test]
fn merged_mining_is_an_idea_of_2010_that_pays_nothing_until_namecoin_uses_it() {
    let mut g = fresh("auxpow", "es");
    ready(&mut g);
    g.s.hw[2] = 400;
    g.enter_era(era_index("pools").unwrap(), T);
    g.s.wallet = 1_000_000 * 100_000_000;
    g.s.era_own = 1;
    assert!(g.buy_research("merged", T), "the idea is from December 2010");
    assert_eq!(g.merged_bonus(), 0.0, "no chain uses it yet");
    assert!(!g.buy_research("autodump", T), "nothing to sell yet");
    g.enter_era(era_index("fpga").unwrap(), T);
    g.s.research.push("auxnodes".into());
    assert!(g.merged_bonus() > 0.0, "Namecoin is live from block 150,000");
    assert!(g.buy_research("autodump", T));
}

#[test]
fn a_per_share_pool_pays_once_per_network_block() {
    let mut g = farm("pps-block");
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    let pps = POOLS.iter().position(|p| p.id == "pps").unwrap();
    assert!(g.join_pool(pps, now));
    let (wallet, h) = (g.s.wallet, g.core.height());
    // Work is counted as it is done, but nothing arrives between blocks.
    g.pool_work(120.0, false);
    assert!(g.s.pps_due > 0.0);
    assert_eq!(g.s.wallet, wallet);
    let mut secs = 0;
    while g.core.height() == h && secs < 600 {
        run(&mut g, &mut now, 1);
        secs += 1;
    }
    assert!(g.core.height() > h);
    assert!(g.s.wallet > wallet, "paid at the block");
    assert!(g.s.pps_due < 1e9, "and the count starts again");
    // Leaving the pool pays what was pending.
    g.pool_work(120.0, false);
    let w = g.s.wallet;
    g.go_solo(now);
    assert!(g.s.wallet > w && g.s.pps_due == 0.0);
    // The auto-dumper can be switched off once owned.
    g.s.research.push("merged".into());
    g.s.research.push("auxnodes".into());
    g.s.research.push("autodump".into());
    assert!(g.autodump());
    g.s.autodump_off = true;
    assert!(!g.autodump() && g.autodump_owned());
}

#[test]
fn the_internet_drops_now_and_then_and_better_lines_help() {
    use hash_atlas::ops::*;
    let mut g = farm("internet");
    let mut now = T + 1000;
    g.tick(now);
    let base = g.net_fault_mean();
    assert!((base - 3.0 * 86_400.0).abs() < 1e-6, "about every three simulated days at first");
    calm(&mut g);
    let full = g.my_rate();
    assert!(full > 0.0);
    g.force_fault("net", now);
    assert!(g.net_out() && g.anything_down());
    assert_eq!(g.my_rate(), 0.0, "cut off: nothing mines");
    assert_eq!(g.tap(195.0, 600.0, now), "deny");
    // In a pool it is the same: no work comes in.
    assert!(g.join_pool(0, now));
    assert_eq!(g.gear_rate(), 0.0);
    g.go_solo(now);
    calm(&mut g);
    // It comes back by itself, within an hour and a half of simulated time.
    let until = g.s.net_out_until;
    let dur = (until - g.sim_ms()) as f64 / 1000.0;
    assert!(dur >= NET_MIN_DUR_S - 1.0 && dur <= NET_MAX_DUR_S + 1.0, "{dur}");
    let mut secs = 0;
    while g.net_out() && secs < 600 {
        run(&mut g, &mut now, 1);
        secs += 1;
    }
    assert!(!g.net_out() && g.my_rate() > 0.0);
    assert_eq!(g.s.net_outages, 1);
    // Better lines: rarer, shorter, and finally a backup that keeps you up.
    g.s.research.push("router".into());
    assert!((g.net_fault_mean() / base - 2.0).abs() < 1e-9);
    g.s.research.push("leased".into());
    assert!((g.net_fault_mean() / base - 6.0).abs() < 1e-9);
    assert!((g.net_short() - 0.5).abs() < 1e-9);
    g.s.research.push("failover".into());
    calm(&mut g);
    g.force_fault("net", now);
    assert!(!g.net_out() && g.my_rate() > 0.0, "the backup line takes over");
    g.force_fault("net", now);
    assert_eq!(g.s.net_outages, 3);
    g.check_achievements(now);
    assert!(g.s.achievements.iter().any(|a| a == "offline"));
}

#[test]
fn coming_back_gets_a_welcome_with_what_happened() {
    let mut g = farm("welcome");
    let now = T + 1000;
    g.tick(now);
    calm(&mut g);
    g.s.next_net_fault = g.sim_ms() + 60_000;
    let h0 = g.core.height();
    g.last_real = now;
    g.settle_away(1800.0, now + 1_800_000);
    let a = g.away.clone().expect("a welcome card");
    assert_eq!((a.h0, a.h1), (h0, g.core.height()));
    assert!(a.h1 > a.h0 && a.net_outs == 1);
    g.page = Page::Mine;
    g.last_real = now + 1_800_000;
    let out = ui::render(&mut g, 845.0, now + 1_800_100, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    for want in ["BIENVENIDO DE VUELTA", "BLOQUES QUE PASARON", "TRANSACCIONES", "Cortes de internet", "BTC QUE GANASTE"] {
        assert!(texts.iter().any(|t| t.contains(want)), "missing {want}: {texts:?}");
    }
    // The chain's transaction count follows the real one, roughly.
    assert!(chain_txs(0) < 2.0);
    assert!((chain_txs(501_961) - 288.0e6).abs() < 1.0);
    assert!(chain_txs(900_000) > 1.1e9 && chain_txs(1_050_000) > chain_txs(930_000));
    // Even a short absence is greeted on mainnet.
    g.away = None;
    g.settle_away(30.0, now + 1_900_000);
    assert!(g.away.is_some());
}

#[test]
fn sliding_across_a_film_moves_it_back_and_forth() {
    use hash_atlas::cinema;
    let mut g = fresh("scrub", "es");
    ready(&mut g);
    assert_eq!(cinema::scrub(&mut g, 100.0, true, T), "", "only films are scrubbed");
    cinema::open(&mut g, "postage", T);
    let f = cinema::film("postage").unwrap();
    let total = cinema::total_ms_for(f, g.en());
    let line_at = |g: &mut Game, now: i64, vo: i64| {
        let out = ui::render(g, 845.0, now, vo);
        let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
        texts.iter().find_map(|t| t.split_once('/').and_then(|(a, _)| a.parse::<usize>().ok())).unwrap()
    };
    // The narration is at 2 s: first line.
    assert_eq!(line_at(&mut g, T + 2000, 2000), 1);
    // Slide right while the finger is down: the film follows, the audio waits.
    assert_eq!(cinema::scrub(&mut g, 150.0, false, T + 2100), "");
    assert_eq!(cinema::scrub(&mut g, 150.0, false, T + 2200), "");
    let shown = line_at(&mut g, T + 2300, 2300);
    assert!(shown > 1, "30 s further on: {shown}");
    let out = ui::render(&mut g, 845.0, T + 2300, 2300);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("DESLIZA")));
    // Lifting the finger sends the narration there and carries on.
    let r = cinema::scrub(&mut g, 0.0, true, T + 2400);
    assert_eq!(r, "vo:seek:1:32000");
    assert_eq!(line_at(&mut g, T + 2500, 2400), shown, "the old audio position is ignored for a moment");
    assert_eq!(line_at(&mut g, T + 3500, 33_100), shown.max(line_at(&mut g, T + 3500, 33_100)));
    // Back to the start, and never past either end.
    cinema::scrub(&mut g, -5000.0, false, T + 4000);
    assert_eq!(cinema::scrub(&mut g, 0.0, true, T + 4100), "vo:seek:1:0");
    cinema::scrub(&mut g, 50_000.0, false, T + 5000);
    assert_eq!(cinema::scrub(&mut g, 0.0, true, T + 5100), format!("vo:seek:1:{total}"));
    // Paused films stay paused after a slide.
    cinema::press(&mut g, "cine:pause", T + 6000);
    cinema::scrub(&mut g, -100.0, false, T + 6100);
    assert!(cinema::scrub(&mut g, 0.0, true, T + 6200).starts_with("vo:seek:0:"));
}

#[test]
fn the_workshop_row_stays_where_you_slide_it_until_a_block_is_found() {
    let mut g = fresh("row", "es");
    ready(&mut g);
    g.enter_era(era_index("chain").unwrap(), T);
    g.era_card_seen = true;
    let mut now = T;
    while g.chain_valid() < 6 {
        now += 100;
        g.tap(195.0, 600.0, now);
    }
    assert!(g.tamper(now));
    // The row starts on the block that has to be mined again: block 2.
    let (start, max_start) = g.chain_window();
    assert!(max_start >= 2 && start <= 2 && start + 5 > 2, "block 2 in view: {start}");
    // Slide a finger to the left: later blocks come into view, and stay.
    assert!(g.chain_slide(-150.0, true));
    let moved = g.chain_window().0;
    assert_eq!(moved, start + 2);
    // Tapping no longer throws the row back, unless that tap finds the block.
    let valid = g.chain_valid();
    for _ in 0..3 {
        now += 100;
        g.tap(195.0, 600.0, now);
        if g.chain_valid() != valid {
            break;
        }
        assert_eq!(g.chain_window().0, moved, "it stays where you left it");
    }
    // And back again with the opposite slide; other screens ignore it.
    if g.chain_valid() == valid {
        assert!(g.chain_slide(150.0, true));
        assert_eq!(g.chain_window().0, start);
    }
    g.enter_era(era_index("lab").unwrap(), now);
    assert!(!g.chain_slide(-200.0, true));
}

#[test]
fn the_settings_page_shows_the_version_of_the_build() {
    let v = hash_atlas::ui_pages::app_version();
    assert!(v.split('.').count() == 3 && v.split('.').all(|p| p.parse::<u32>().is_ok()), "{v}");
    assert!(include_str!("../android/AndroidManifest.xml").contains(&format!("versionName=\"{v}\"")));
    // No screen carries a version number typed by hand.
    for (name, src) in [("ui.rs", include_str!("../src/ui.rs")), ("ui_pages.rs", include_str!("../src/ui_pages.rs")), ("ui_mine.rs", include_str!("../src/ui_mine.rs")), ("ui_ops.rs", include_str!("../src/ui_ops.rs"))] {
        let hand = src.match_indices("SPAM TO SATS ").any(|(i, m)| src[i + m.len()..].starts_with(|c: char| c.is_ascii_digit()));
        assert!(!hand, "{name} has a hand-written version number");
    }
}

#[test]
fn a_block_you_find_is_yours_once_every_node_has_it_and_amber_only_in_a_chain_war() {
    // Solo, with half the network: plenty of blocks of your own.
    let mut g = fresh("pending", "es");
    ready(&mut g);
    g.enter_era(era_index("handover").unwrap(), T);
    g.era_card_seen = true;
    g.s.hw[2] = 2_000;
    g.s.speed = DEV_SPEED;
    g.apply_params();
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    let (mut seen_pending, mut seen_paid, mut seen_lost) = (0u32, 0u32, 0u32);
    let mut seen_contested = 0u32;
    let mut wallet = g.s.wallet;
    for _ in 0..40_000 {
        now += 500;
        g.step(0.5, now, false);
        g.last_real = now;
        let pending = g.s.recent.iter().filter(|r| r.who == 5 || r.who == 6).count();
        seen_contested += g.s.recent.iter().filter(|r| r.who == 6).count() as u32;
        if pending > 0 {
            seen_pending += 1;
            // While a block of yours waits, it has not been paid.
            if g.s.recent.back().is_some_and(|r| r.who == 5 || r.who == 6) && g.s.recent.iter().filter(|r| r.who == 1).count() == 0 {
                assert_eq!(g.s.wallet, wallet, "no reward before every node has it");
            }
        }
        if g.s.wallet > wallet {
            seen_paid += 1;
            wallet = g.s.wallet;
        }
        seen_lost = g.s.total_stale as u32;
        if seen_paid >= 60 && seen_lost >= 1 {
            break;
        }
    }
    assert!(seen_pending > 0 && seen_paid >= 60, "pending {seen_pending}, paid {seen_paid}");
    assert!(seen_contested > 0, "a chain war shows your block as contested");
    assert!(seen_lost >= 1, "with real delays some of your blocks lose the race");
    // Stale blocks are a small minority, near what the era says to expect.
    let ratio = g.s.total_stale as f64 / (g.s.total_own + g.s.total_stale) as f64;
    assert!(ratio < 0.12, "stale ratio {ratio}");
    // The row never shows two records for one height.
    let mut heights: Vec<u64> = g.s.recent.iter().map(|r| r.height).collect();
    heights.dedup();
    assert_eq!(heights.len(), g.s.recent.len());
    // The lab is the same network in miniature: ten seconds for ten minutes,
    // and the delay shrunk by the same sixty. Blocks wait for a confirmation
    // there too, and now and then one loses.
    // A block with no rival is paid without waiting for the next one.
    let mut quick = fresh("pending-quick", "es");
    ready(&mut quick);
    quick.enter_era(era_index("genesis").unwrap(), T);
    quick.era_card_seen = true;
    quick.s.hw[0] = 400;
    quick.apply_params();
    calm(&mut quick);
    let (mut t, mut paid_at_tip) = (T, false);
    for _ in 0..4000 {
        t += 1000;
        quick.step(1.0, t, false);
        quick.last_real = t;
        if quick.s.recent.back().is_some_and(|r| r.who == 1) {
            // Green while it is still the newest block of the chain.
            paid_at_tip = true;
            break;
        }
    }
    assert!(paid_at_tip, "an uncontested block is yours before anything is built on it");
    let mut lab = fresh("pending-lab", "es");
    ready(&mut lab);
    lab.enter_era(era_index("lab").unwrap(), T);
    lab.era_card_seen = true;
    let lat = lab.core.param(sim::P_LAT_ME);
    assert!((lat - 0.1).abs() < 1e-9 && lab.core.param(sim::P_LAT_POOL) == lat, "12 s / 60, half at each end");
    let mut t = T;
    let mut waited = false;
    for _ in 0..1200 {
        t += 500;
        lab.step(0.5, t, false);
        lab.last_real = t;
        waited |= lab.s.recent.iter().any(|r| r.who == 1 || r.who == 5 || r.who == 6);
    }
    assert!(lab.s.recent.len() > 3 && waited, "the lab finds blocks of yours with the same rules");
}

#[test]
fn mining_on_headers_trades_fees_for_fewer_stale_blocks() {
    let mut g = fresh("headerfirst", "es");
    ready(&mut g);
    g.enter_era(era_index("halving2").unwrap(), T);
    g.s.research.push("compact".into());
    g.s.wallet = 1_000_000 * 100_000_000;
    // Achievements that also cut stale blocks are settled first.
    g.check_achievements(T);
    g.apply_params();
    let stale = g.stale_p();
    let lat = g.core.param(sim::P_LAT_ME);
    assert_eq!(g.core.param(sim::P_EMPTY_S), 0.0);
    g.s.wallet = 1_000_000 * 100_000_000;
    assert!(g.buy_research("headerfirst", T));
    assert!((g.stale_p() / stale - 0.65).abs() < 1e-9, "{} -> {} with {:?}", stale, g.stale_p(), g.s.achievements);
    assert!(g.core.param(sim::P_LAT_ME) < lat, "your blocks travel faster");
    assert_eq!(g.core.param(sim::P_EMPTY_S), 30.0);
    // In a pool the pool decides what goes in the block.
    assert!(g.join_pool(0, T));
    assert_eq!(g.core.param(sim::P_EMPTY_S), 0.0);
}

// ---------------------------------------------------------------------------
// Findings of the 2.27.2 audit, each reproduced here.
// ---------------------------------------------------------------------------
fn reopen(g: &Game) -> Game {
    Game::open(g.dir.to_str().unwrap(), "es", WASM, T + 5_000).unwrap()
}

#[test]
fn an_import_that_cannot_be_written_is_not_reported_as_done() {
    let mut donor = fresh("import-donor", "es");
    ready(&mut donor);
    for k in 0..52 {
        donor.tap(195.0, 600.0, T + 100 * k);
    }
    donor.s.attack_stake = 9;
    let json = donor.export_json(T + 9_000);
    let mut g = fresh("import-target", "es");
    ready(&mut g);
    g.s.wallet = 100;
    g.wallet_shown = 100.0;
    g.s.attack_stake = 7;
    g.attack.phase = hash_atlas::attack::Phase::Running;
    assert!(g.save(T));
    // The disk refuses the write: the folder is gone.
    let real = g.dir.clone();
    g.dir = real.join("no-such-folder");
    assert!(!g.import_json(&json, T + 10_000), "not written, so not imported");
    assert_eq!(g.s.manual_hashes, 0, "the campaign that was there is kept");
    assert_eq!((g.s.wallet, g.s.attack_stake, g.wallet_shown), (100, 7, 100.0));
    assert_eq!(g.attack.phase, hash_atlas::attack::Phase::Running, "the running minigame was not reset by the rejected import");
    // With the disk back it works, and it is really in the file.
    g.dir = real;
    assert!(g.import_json(&json, T + 11_000));
    assert_eq!(reopen(&g).s.manual_hashes, 52);
}

#[test]
fn a_save_this_version_cannot_read_is_set_aside_not_overwritten() {
    let mut g = fresh("rejected", "es");
    ready(&mut g);
    g.s.data_rev = DATA_REV - 1;
    g.s.emails_total = 2;
    let path = g.dir.join("save.json");
    let _ = g.save(T);
    let path = if path.exists() { path } else { std::fs::read_dir(&g.dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.extension().is_some_and(|x| x == "json") && !p.ends_with("prefs.json")).unwrap() };
    let old = std::fs::read(&path).unwrap();
    let again = reopen(&g);
    assert_eq!(again.s.emails_total, 0, "an older revision starts a new campaign");
    let kept = path.with_extension("rejected.json");
    assert_eq!(std::fs::read(kept).unwrap(), old, "and the old file is still there, untouched");
}

#[test]
fn the_minigame_deposit_comes_back_if_the_game_closes_mid_round() {
    let mut g = farm("stake");
    g.s.wallet = 300_000_000;
    // A round in progress, as `attack::start` leaves it.
    g.s.wallet -= 50_000_000;
    g.s.attack_stake = 50_000_000;
    assert!(g.save(T));
    let back = reopen(&g);
    assert_eq!(back.s.attack_stake, 0);
    assert_eq!(back.s.wallet, 300_000_000, "the 0.5 BTC is returned");
}

#[test]
fn the_workshop_computers_come_back_where_they_were() {
    let mut g = fresh("rush-keep", "es");
    ready(&mut g);
    g.enter_era(era_index("rush").unwrap(), T);
    g.era_card_seen = true;
    for id in ["cpu2", "cores", "tuned", "pushed"] {
        g.s.research.push(id.into());
    }
    let mut now = T;
    for _ in 0..240 {
        now += 500;
        g.step(0.5, now, false);
        g.last_real = now;
    }
    let tips: Vec<u32> = g.net.nodes.iter().map(|n| g.net.height(n.tip)).collect();
    assert!(tips.iter().all(|h| *h > 50), "{tips:?}");
    assert!(g.save(now));
    let back = Game::open(g.dir.to_str().unwrap(), "es", WASM, now + 1).unwrap();
    let again: Vec<u32> = back.net.nodes.iter().map(|n| back.net.height(n.tip)).collect();
    assert_eq!(again, tips, "the three nodes are still at their blocks");
    assert_eq!((back.s.rush_blocks, back.s.rush_forks), (g.s.rush_blocks, g.s.rush_forks));
    assert_eq!(back.net.flights.len(), g.net.flights.len(), "blocks on their way are still on their way");
}

#[test]
fn invalid_workshop_imports_preserve_the_campaign_and_its_file() {
    use serde_json::json;
    let mut g = fresh("invalid-workshop-import", "es");
    g.enter_era(era_index("rush").unwrap(), T);
    g.net.mine(0);
    let original: serde_json::Value = serde_json::from_str(&g.export_json(T)).unwrap();
    let before_save = serde_json::to_value(&g.s).unwrap();
    let before_core = g.core.state_bytes();
    let before_net = serde_json::to_value(&g.net).unwrap();
    let before_file = std::fs::read(g.dir.join("campaign.json")).unwrap();
    for (path, value) in [
        ("/rush_net/nodes", json!([])),
        ("/rush_net/rate", json!([])),
        ("/rush_net/next_find", json!([])),
        ("/rush_net/nodes/0/tip", json!(999)),
        ("/rush_net/nodes/0/known/0", json!(999)),
        ("/rush_net/flights/0/to", json!(255)),
        ("/rush_net/blocks/1/parent", json!(1)),
        ("/rush_net/blocks/1/height", json!(u32::MAX)),
        ("/rush_net/next_id", json!(u32::MAX)),
        ("/rush_net/time", json!(-1)),
        ("/rush_net/delay", json!(-1)),
        ("/rush_net/rate/0", json!(-1)),
        ("/rush_net/next_find/0", json!(1e301)),
        ("/rush_net/settled", json!(u32::MAX)),
    ] {
        let mut bad = original.clone();
        *bad.pointer_mut(path).unwrap() = value;
        assert!(!g.import_json(&bad.to_string(), T + 1000), "accepted {path}");
        assert_eq!(serde_json::to_value(&g.s).unwrap(), before_save, "{path}");
        assert_eq!(g.core.state_bytes(), before_core, "{path}");
        assert_eq!(serde_json::to_value(&g.net).unwrap(), before_net, "{path}");
        assert_eq!(std::fs::read(g.dir.join("campaign.json")).unwrap(), before_file, "{path}");
    }
    let mut bad = original;
    bad["rush_net"]["blocks"].as_object_mut().unwrap().remove("0");
    assert!(!g.import_json(&bad.to_string(), T + 1000), "unpruned parent missing");
    let back = Game::open(g.dir.to_str().unwrap(), "es", WASM, T + 60_000).unwrap();
    assert!(back.net.valid_save(RUSH_NODES), "the rejected import did not poison the next boot");
}

#[test]
fn pruned_workshop_saves_still_import_and_continue() {
    let mut g = fresh("pruned-workshop-import", "es");
    g.enter_era(era_index("rush").unwrap(), T);
    g.net.set_rate(4.0);
    g.net.advance(300.0);
    assert!(!g.net.blocks.contains_key(&0), "the network has pruned old parents");
    assert!(g.net.valid_save(RUSH_NODES));
    let mut json: serde_json::Value = serde_json::from_str(&g.export_json(T)).unwrap();
    // These fields have serde defaults for saves written before withholding existed.
    json["rush_net"].as_object_mut().unwrap().remove("hold");
    json["rush_net"].as_object_mut().unwrap().remove("held");
    let mut expected = g.net.clone();
    expected.advance(10.0);
    assert!(g.import_json(&json.to_string(), T));
    g.net.advance(10.0);
    assert_eq!((g.net.found, g.net.stale, g.net.settled), (expected.found, expected.stale, expected.settled));
    assert!(g.net.valid_save(RUSH_NODES));
}

#[test]
fn replay_snapshots_include_the_latest_rush_and_tempo_networks() {
    for id in ["rush", "tempo"] {
        let mut g = fresh(&format!("replay-network-{id}"), "es");
        g.enter_era(first_mainnet_era(), T);
        let era = era_index(id).unwrap();
        assert!(g.visit_lab(era, true, T));
        if id == "rush" {
            g.s.research.extend(["cpu2", "cores", "tuned", "pushed"].map(String::from));
        }
        g.step(6.0, T + 6000, true);
        assert!(g.net.found > 0);
        // Compare with the same JSON round trip used by a replay slot.
        let network: serde_json::Value = serde_json::from_str(&serde_json::to_string(&g.net).unwrap()).unwrap();
        let counters = (g.s.rush_blocks, g.s.rush_forks, g.s.tempo_seen, g.s.tempo_lost);
        // Travel before the eight-second autosave, then resume this exact slot.
        assert!(g.return_home(T + 6000));
        assert!(g.visit_lab(era, false, T + 6001));
        assert_eq!(serde_json::to_value(&g.net).unwrap(), network, "{id}");
        assert_eq!((g.s.rush_blocks, g.s.rush_forks, g.s.tempo_seen, g.s.tempo_lost), counters, "{id}");
    }
}

#[test]
fn an_unreadable_campaign_is_not_replaced_when_its_backup_cannot_be_written() {
    let g = fresh("rejected-backup-fails", "es");
    let path = g.dir.join("campaign.json");
    let original = b"this campaign cannot be read";
    std::fs::write(&path, original).unwrap();
    std::fs::create_dir(g.dir.join("campaign.rejected.json")).unwrap();
    assert!(Game::open(g.dir.to_str().unwrap(), "es", WASM, T + 60_000).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), original);
}

#[test]
fn the_winning_hashcash_counter_is_the_one_on_the_stamp_and_in_the_log() {
    use hash_atlas::fx::FxKind;
    let mut g = fresh("stamp", "es");
    ready(&mut g);
    let mut now = T;
    let mut checked = 0;
    for _ in 0..4000 {
        now += 100;
        let counter = g.s.mail_counter;
        let bits = g.mail_bits();
        if g.tap(195.0, 600.0, now) != "reward" {
            continue;
        }
        // The stamp shown is the one that was hashed, and it meets the target.
        let stamp = g.fx.iter().rev().find_map(|f| if let FxKind::Stamp { stamp, .. } = &f.kind { Some(stamp.clone()) } else { None }).unwrap();
        assert!(stamp.ends_with(&counter.to_string()), "{stamp} should end in {counter}");
        // Hashcash stamps are SHA-1, as in 1997.
        let hash = atlas_core::sha1_wide(stamp.as_bytes());
        assert!(atlas_core::leading_zero_bits(&hash) >= bits, "the stamp on screen is not valid: {stamp}");
        assert_eq!(hash, g.last_hash);
        // The history row carries the same counter and is marked as a hit.
        let row = g.attempts.back().unwrap();
        assert_eq!((row.0, row.2), (counter, true));
        assert_eq!(g.s.mail_counter, 0, "the next email starts counting again");
        checked += 1;
        if checked == 3 {
            break;
        }
    }
    assert_eq!(checked, 3);
}

#[test]
fn a_one_try_question_stays_answered_after_closing_the_game() {
    let mut g = farm("one-try");
    g.s.ms_done.clear();
    g.s.ms_bonus.clear();
    let m = &MILESTONES[0];
    g.s.ms_queue = vec![m.id.to_string()];
    g.ms_phase = 1;
    let wrong = (m.answer + 1) % 3;
    assert!(!g.ms_answer(wrong, T));
    assert!(g.s.ms_done.iter().any(|x| x == m.id));
    // The game closes before the card is dismissed.
    let mut back = reopen(&g);
    assert!(back.s.ms_done.iter().any(|x| x == m.id), "the answer was written at once");
    assert!(back.s.ms_queue.is_empty(), "it is not asked again");
    // Even if the card were still there, a second answer earns nothing.
    back.s.ms_queue = vec![m.id.to_string()];
    back.ms_phase = 1;
    back.ms_answer(m.answer, T + 6_000);
    assert!(back.s.ms_bonus.is_empty(), "no bonus on a second try");
}

#[test]
fn a_fee_goal_under_a_pay_per_share_pool_says_it_cannot_be_done_that_way() {
    let mut g = farm("pps-fees");
    let goal = Goal::Fees(0.25);
    assert!(g.goal_blocked(goal).is_none());
    assert!(g.goal_eta(goal).is_some(), "solo, fees do come in");
    let pps = POOLS.iter().position(|p| p.id == "pps").unwrap();
    assert!(g.join_pool(pps, T));
    assert!(g.goal_blocked(goal).is_some());
    assert!(g.goal_eta(goal).is_none(), "no promise of a date that never comes");
    assert!(g.goal_blocked(Goal::Height(1)).is_none());
}

#[test]
fn drawn_buttons_carry_a_name_for_screen_readers() {
    let mut g = fresh("a11y", "es");
    ready(&mut g);
    g.page = Page::More;
    ui::render(&mut g, 845.0, T, -1);
    g.page = Page::Settings;
    g.scroll = 0.0;
    ui::render(&mut g, 2400.0, T, -1);
    let named: Vec<&str> = g.hits.iter().filter(|h| !h.label.is_empty()).map(|h| h.label.as_str()).collect();
    assert!(named.iter().any(|l| l.contains("Exportar")) && named.iter().any(|l| l.contains("Importar")), "{named:?}");
}

#[test]
fn keyboards_and_screen_readers_reach_the_mailroom_and_the_tabs() {
    let mut g = fresh("a11y-nav", "es");
    ready(&mut g);
    ui::render(&mut g, 845.0, T, -1);
    let named: Vec<(usize, String)> = ui::a11y_controls(&g).into_iter().map(|(i, l)| (i, l.to_string())).collect();
    let labels: Vec<&str> = named.iter().map(|(_, l)| l.as_str()).collect();
    for want in ["Hash", "Minar", "Más"] {
        assert!(labels.contains(&want), "{want} missing: {labels:?}");
    }
    // Each named control can be pressed: a point on it reaches that control.
    for (i, label) in &named {
        let (x, y) = ui::a11y_point(&g, *i).unwrap_or_else(|| panic!("{label} is covered"));
        assert_eq!(g.hits.iter().rposition(|b| b.has(x, y)), Some(*i), "{label}");
    }
    // Pressing a tab through it opens that page.
    let (more, _) = named.iter().find(|(_, l)| l == "Más").unwrap();
    let (x, y) = ui::a11y_point(&g, *more).unwrap();
    ui::press(&mut g, x, y, T);
    assert_eq!(g.page, Page::More);
}

#[test]
fn the_workshop_row_glides_instead_of_jumping() {
    let mut g = fresh("glide", "es");
    ready(&mut g);
    g.enter_era(era_index("chain").unwrap(), T);
    g.era_card_seen = true;
    let mut now = T;
    while g.chain_valid() < 6 {
        now += 100;
        g.tap(195.0, 600.0, now);
    }
    assert!(g.tamper(now));
    // Let it come to rest on block 2.
    for _ in 0..60 {
        now += 16;
        g.chain_glide(now);
    }
    let rest = g.chain_glide(now);
    assert_eq!(rest, g.chain_window().0 as f32);
    // Under the finger it follows every pixel, not block by block.
    g.chain_slide(-20.0, false);
    assert_eq!(g.chain_window().0 as f32, rest, "20 px is not a whole block yet");
    for _ in 0..30 {
        now += 16;
        g.chain_glide(now);
    }
    let dragged = g.chain_glide(now);
    assert!((dragged - (rest + 20.0 / CHAIN_STEP)).abs() < 0.02, "{dragged}");
    // An arrow moves one block: the row passes through the positions between.
    g.chain_slide(0.0, true);
    for _ in 0..60 {
        now += 16;
        g.chain_glide(now);
    }
    assert!(g.chain_scroll(1));
    now += 16;
    let a = g.chain_glide(now);
    now += 16;
    let b = g.chain_glide(now);
    let target = g.chain_window().0 as f32;
    assert!(a > rest && a < b && b < target, "eases in: {rest} {a} {b} {target}");
    for _ in 0..60 {
        now += 16;
        g.chain_glide(now);
    }
    assert_eq!(g.chain_glide(now), target, "and settles exactly on the block");
    // Letting go past half a block finishes the step.
    g.chain_slide(-(CHAIN_STEP * 0.6), true);
    assert_eq!(g.chain_window().0 as f32, target + 1.0);
    // With reduced motion there is no animation at all.
    g.p.reduced = true;
    assert!(g.chain_scroll(-1));
    assert_eq!(g.chain_glide(now + 16), g.chain_window().0 as f32);
}

#[test]
fn the_mainnet_strip_slides_back_and_says_how_long_ago_each_block_was() {
    let mut g = farm("strip");
    g.s.speed = DEV_SPEED;
    g.apply_params();
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    for _ in 0..40 {
        now += 500;
        g.step(0.5, now, false);
        g.last_real = now;
    }
    assert!(g.s.recent.len() > RACE_SHOWN + 5 && g.s.recent.len() <= RECENT_KEPT);
    assert!(g.s.recent.iter().all(|r| r.at > 0.0), "every block knows when it was found");
    g.s.speed = 20;
    g.apply_params();
    g.page = Page::Mine;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.starts_with("hace ")), "{texts:?}");
    let newest = g.s.recent.back().unwrap().height;
    assert!(texts.iter().any(|t| *t == newest.to_string()));
    // Slide three blocks back: the newest ones leave, older ones come in.
    assert_eq!(ui::slide(&mut g, RACE_STEP * 3.0 + 4.0, false, now), "click");
    assert_eq!(g.race_view, 3);
    let mid = g.race_glide(now + 16);
    assert!(mid > 0.0 && mid < 3.2, "it glides there: {mid}");
    ui::slide(&mut g, 0.0, true, now);
    for k in 0..80 {
        g.race_glide(now + 32 + k * 16);
    }
    assert_eq!(g.race_glide(now + 2000), 3.0);
    // It cannot go past the oldest block kept, nor before the newest.
    g.race_slide(1.0e6, true);
    assert_eq!(g.race_view, g.s.recent.len() - RACE_SHOWN);
    g.race_slide(-1.0e6, true);
    assert_eq!(g.race_view, 0);
}

#[test]
fn the_pace_experiment_measures_its_lost_blocks_on_the_real_network() {
    let mut g = fresh("tempo-net", "es");
    ready(&mut g);
    g.enter_era(era_index("tempo").unwrap(), T);
    g.era_card_seen = true;
    let mut now = T;
    let mut lost = Vec::new();
    for pick in 0..4u8 {
        assert!(g.tempo_set(pick));
        assert_eq!(g.net.nodes.len(), 3);
        assert_eq!(g.net.delay, TEMPO_DELAY_S);
        assert_eq!(g.net.found, 0, "each interval starts its own network");
        for _ in 0..1200 {
            now += 500;
            g.step(0.5, now, true);
            g.last_real = now;
        }
        // What the screen counts is what happened in the network.
        assert!(g.s.tempo_seen > 500 && g.s.tempo_seen < 1000, "about 1.2 blocks a second: {}", g.s.tempo_seen);
        assert_eq!(g.s.tempo_lost, g.net.stale);
        lost.push(g.s.tempo_lost as f64 / g.s.tempo_seen as f64);
    }
    assert!(lost[0] > 0.25 && lost[0] < 0.48, "10 s: {:?}", lost);
    assert!(lost[1] > 0.05 && lost[1] < 0.18, "1 min: {:?}", lost);
    assert!(lost[2] < 0.04 && lost[3] < 0.02, "10 min and 1 h: {:?}", lost);
    assert!(lost[0] > lost[1] && lost[1] > lost[2]);
    // It survives closing the game, like the fast-machine network.
    assert!(g.save(now));
    let back = Game::open(g.dir.to_str().unwrap(), "es", WASM, now + 1).unwrap();
    assert_eq!((back.net.found, back.net.stale, back.net.delay), (g.net.found, g.net.stale, TEMPO_DELAY_S));
}

#[test]
fn the_hash_field_says_how_many_hashes_a_dot_stands_for() {
    use hash_atlas::ui_mine::count_words;
    assert_eq!(count_words(113.67e9, false), "114 mil millones");
    assert_eq!(count_words(3.2e12, false), "3,2 billones");
    assert_eq!(count_words(3.2e12, true), "3.2 trillion");
    assert_eq!(count_words(4.0e6, false), "4 millones");
    assert_eq!(count_words(52_000.0, false), "52 mil");
    let mut g = farm("dots");
    g.page = Page::Mine;
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.starts_with("CADA PUNTO ≈ ") && t.ends_with("HASHES PROBADOS")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("MUCHOS")));
}

#[test]
fn in_2009_you_mine_alone_with_one_pc_and_the_difficulty_stays_at_one() {
    let mut g = fresh("y2009", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    // One computer, nothing to buy, and a network too small for ten minutes.
    assert_eq!(g.s.hw.iter().sum::<u64>(), 1);
    g.s.wallet = 1_000_000 * 100_000_000;
    assert!(!g.buy_hw(0, T), "nobody sells mining machines in 2009");
    let total = g.my_rate() + g.others_rate();
    let minutes = 4_294_967_296.0 / total / 60.0;
    assert!(minutes > 15.0 && minutes < 30.0, "a block every {minutes:.0} min at the start");
    assert_eq!(g.core.difficulty(), 1.0);
    // Software is how the PC gets faster.
    let base = g.my_rate();
    g.s.era_own = 12;
    assert!(g.buy_research("priority", T) && g.buy_research("build", T));
    assert!((g.my_rate() / base - 1.15 * 1.2).abs() < 1e-6);
    // Spreading the word brings miners in, and costs you no blocks: at
    // difficulty 1 your own blocks per day depend only on your hashes.
    let others = g.others_rate();
    for id in ["announce", "sendhal", "forum"] {
        assert!(g.buy_research(id, T), "{id}");
    }
    assert_eq!(g.popular(), 3);
    assert!((g.others_rate() / others - 1.25f64.powi(3)).abs() < 0.02);
    assert!(g.goal_done(Goal::Popular(3)));
    g.check_achievements(T);
    assert!(g.s.achievements.iter().any(|a| a == "evangelist"));
    // Even with everything, the network cannot beat ten minutes a block.
    assert!(g.my_rate() * 1.4 + g.others_rate() < 4_294_967_296.0 / 600.0, "still under the rate difficulty 1 needs");
    // Through the first retarget the difficulty does not move.
    g.s.speed = DEV_SPEED;
    g.apply_params();
    calm(&mut g);
    let mut now = T;
    while g.core.height() < 2100 && now < T + 3_600_000 {
        now += 500;
        g.step(0.5, now, true);
        g.last_real = now;
    }
    assert!(g.core.height() >= 2100);
    assert_eq!(g.core.difficulty(), 1.0, "its minimum");
    assert!(g.s.floor_seen);
    g.check_achievements(now);
    assert!(g.s.achievements.iter().any(|a| a == "floor"));
    // The next chapter starts on the window that ends at block 32,256, still
    // at difficulty 1, and that is where it first rises.
    g.enter_era(first_mainnet_era() + 1, now);
    assert_eq!(g.core.height(), 30_240);
    assert_eq!(g.core.difficulty(), 1.0);
    assert!(g.hw_available(0), "now there are machines to add");
    while g.core.height() < 32_300 && now < T + 20_000_000 {
        now += 500;
        g.step(0.5, now, true);
        g.last_real = now;
    }
    let d = g.core.difficulty();
    assert!(d > 1.0 && d < 2.5, "the first rise, at block 32,256: {d}");
}

#[test]
fn an_era_can_ask_more_than_one_question() {
    let mut g = fresh("quizzes", "es");
    ready(&mut g);
    let era = first_mainnet_era();
    g.enter_era(era, T);
    let qs = quizzes_for(era);
    assert_eq!(qs.len(), 3);
    assert!(!g.answer_quiz_n(1, (qs[1].answer + 1) % 3, T), "a wrong answer can be tried again");
    assert!(g.answer_quiz_n(1, qs[1].answer, T));
    assert!(g.quiz_done_n(era, 1) && !g.quiz_done_n(era, 0) && !g.quiz_done_n(era, 2));
    assert!(!g.answer_quiz_n(1, qs[1].answer, T), "once only");
    assert!(g.answer_quiz_n(0, qs[0].answer, T) && g.answer_quiz_n(2, qs[2].answer, T));
    assert_eq!(g.s.quiz.len(), 3);
    // The goals page offers each one with its own buttons.
    let mut g = fresh("quizzes-ui", "es");
    ready(&mut g);
    g.enter_era(era, T);
    g.era_card_seen = true;
    g.page = Page::Goals;
    ui::render(&mut g, 3000.0, T, -1);
    for n in 0..3 {
        assert!(g.hits.iter().any(|h| h.id == format!("quiz:{n}:0")), "question {n}");
    }
    let (x, y) = hit(&g, &format!("quiz:2:{}", qs[2].answer));
    assert_eq!(ui::press(&mut g, x, y, T + 10), "reward");
    assert!(g.quiz_done_n(era, 2));
}

#[test]
fn a_broken_block_shows_the_old_hash_it_was_built_on() {
    let mut g = fresh("stored-prev", "es");
    ready(&mut g);
    g.enter_era(era_index("chain").unwrap(), T);
    g.era_card_seen = true;
    let mut now = T;
    while g.chain_valid() < 6 {
        now += 100;
        g.tap(195.0, 600.0, now);
    }
    // Every block carries the hash of the block it was built on.
    for i in 0..6 {
        assert_eq!(g.s.chain[i].prev, g.chain_prev(i));
    }
    // When it is time to cheat, block 2 is in view and can be touched.
    assert!(g.can_tamper());
    assert!(g.chain_window().0 <= 2);
    g.page = Page::Mine;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("pagaste 30 BTC")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "30 → tienda"), "block 2 carries the payment: {texts:?}");
    let (x, y) = hit(&g, "tamper");
    assert_eq!(ui::press(&mut g, x, y, now), "buy");
    assert!(g.s.tampered && !g.can_tamper());
    // Re-mine block 2: it gets a new hash. Block 3 still carries the old one.
    let old2 = g.s.chain[1].hash.clone();
    while g.chain_valid() < 2 {
        now += 100;
        g.tap(195.0, 600.0, now);
    }
    assert_ne!(g.s.chain[1].hash, old2);
    assert_eq!(g.chain_stored_prev(2), old2[..16], "block 3 keeps what was written into it");
    assert_ne!(g.chain_stored_prev(2), g.chain_prev(2), "which is no longer the hash of block 2");
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    let shown = format!("ant {} ≠", &old2[8..13]);
    assert!(texts.iter().any(|t| *t == shown), "the red block shows {shown}: {texts:?}");
    assert!(texts.iter().any(|t| t.starts_with("El pago cambió")), "the guide line says what happened");
    assert!(texts.iter().any(|t| t == "30 → tú"), "the payment now goes back to the cheat: {texts:?}");
    assert_eq!(block_payment(&g.s.chain[1].data), Some(("you", "30")));
    assert_eq!(block_payment(&g.s.chain[0].data), None);
}

#[test]
fn nothing_is_mined_while_a_film_or_the_chapter_card_is_on_screen() {
    let mut g = farm("held");
    g.s.speed = DEV_SPEED;
    g.apply_params();
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    // Playing: blocks go by.
    let h0 = g.core.height();
    for _ in 0..40 {
        now += 100;
        g.tick(now);
    }
    assert!(g.core.height() > h0);
    // A film opens: the world waits, however long it lasts.
    hash_atlas::cinema::open(&mut g, "power", now);
    assert!(g.held());
    let (h1, wallet, t1) = (g.core.height(), g.s.wallet, g.core.time());
    for _ in 0..600 {
        now += 100;
        g.tick(now);
    }
    assert_eq!((g.core.height(), g.s.wallet, g.core.time()), (h1, wallet, t1), "a minute of film, nothing mined");
    // Its end hands over to the chapter card: still waiting.
    hash_atlas::cinema::press(&mut g, "cine:close", now);
    g.page = Page::Mine;
    g.era_card_seen = false;
    for _ in 0..100 {
        now += 100;
        g.tick(now);
    }
    assert_eq!(g.core.height(), h1);
    assert!(g.away.is_none(), "and that wait is not counted as time away");
    // "Let's go": now it runs.
    g.era_card_seen = true;
    for _ in 0..40 {
        now += 100;
        g.tick(now);
    }
    assert!(g.core.height() > h1);
}

#[test]
fn touching_a_block_shows_what_is_known_about_it() {
    let mut g = farm("block-info");
    g.s.speed = DEV_SPEED;
    g.apply_params();
    let mut now = T + 1000;
    g.tick(now);
    calm(&mut g);
    for _ in 0..40 {
        now += 500;
        g.step(0.5, now, false);
        g.last_real = now;
    }
    g.s.speed = 20;
    g.apply_params();
    g.fx.clear();
    g.page = Page::Mine;
    ui::render(&mut g, 845.0, now, -1);
    let target = g.hits.iter().rev().find(|h| h.id.starts_with("blk:")).cloned().expect("blocks can be touched");
    let height: u64 = target.id[4..].parse().unwrap();
    assert_eq!(ui::press(&mut g, target.x + 5.0, target.y + 5.0, now), "click");
    assert_eq!(g.block_info.map(|b| (b.0, b.1)), Some((false, height)));
    // Not yet: the finger may be starting a slide.
    assert!(!ui::block_shown(&g, now + 50));
    assert!(ui::immediate(&g) == false, "taps stop counting as hashes while it is open");
    now += 300;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(!texts.iter().any(|t| t.contains("Grupo de mineros")), "nobody can tell early miners apart");
    for want in ["LO ENCONTRÓ", "CONFIRMACIONES", "SUBSIDIO", "TRANSACCIONES"] {
        assert!(texts.iter().any(|t| t == want), "missing {want}: {texts:?}");
    }
    assert!(texts.iter().any(|t| t.contains(&format!("#{}", hash_atlas::game::fmt_int(height, false)))));
    assert_eq!(g.s.blocks_viewed, 1, "counted when the card opens");
    ui::render(&mut g, 845.0, now, -1);
    assert_eq!(g.s.blocks_viewed, 1, "and only once");
    // Five of them earn the achievement and its perk.
    g.s.blocks_viewed = 4;
    g.block_info = None;
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    let again = g.hits.iter().rev().find(|h| h.id.starts_with("blk:")).cloned().unwrap();
    ui::press(&mut g, again.x + 5.0, again.y + 5.0, now);
    g.last_real = now + 300;
    ui::render(&mut g, 845.0, now + 300, -1);
    assert_eq!(g.s.blocks_viewed, 5);
    assert!(g.s.achievements.iter().any(|a| a == "explorer"));
    // Closing it, by its button or by the back key.
    let (x, y) = hit(&g, "blk:close");
    ui::press(&mut g, x, y, now);
    assert!(g.block_info.is_none());
    // A slide that starts on a block cancels the card before it shows.
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    let b = g.hits.iter().rev().find(|h| h.id.starts_with("blk:")).cloned().unwrap();
    ui::press(&mut g, b.x + 5.0, b.y + 5.0, now);
    ui::slide(&mut g, 20.0, false, now + 60);
    assert!(g.block_info.is_none());
    let seen = g.s.blocks_viewed;
    g.last_real = now + 900;
    ui::render(&mut g, 845.0, now + 900, -1);
    assert_eq!(g.s.blocks_viewed, seen, "a slide is not a look");
    // Workshop blocks have their own card.
    let mut c = fresh("toy-info", "es");
    ready(&mut c);
    c.enter_era(era_index("chain").unwrap(), T);
    c.era_card_seen = true;
    let mut t = T;
    while c.chain_valid() < 3 {
        t += 100;
        c.tap(195.0, 600.0, t);
    }
    c.fx.clear();
    c.page = Page::Mine;
    c.last_real = t;
    ui::render(&mut c, 845.0, t, -1);
    let (x, y) = hit(&c, "toy:1");
    ui::press(&mut c, x, y, t);
    c.last_real = t + 400;
    let out = ui::render(&mut c, 845.0, t + 400, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|x| x == "BLOQUE #2") && texts.iter().any(|x| x == "ANTERIOR QUE GUARDA") && texts.iter().any(|x| x.contains("tú → tienda")), "{texts:?}");
}

#[test]
fn a_node_that_goes_down_fills_the_screen_with_one_big_restart_button() {
    let mut g = farm("node-box");
    let now = T + 1000;
    g.tick(now);
    calm(&mut g);
    g.page = Page::Mine;
    assert!(!ui::node_box_shown(&g));
    g.force_fault("node", now);
    assert!(ui::node_box_shown(&g));
    assert!(!ui::immediate(&g), "taps go to the box, not to the hash button");
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "NODO CAÍDO") && texts.iter().any(|t| t == "REINICIAR EL NODO") && texts.iter().any(|t| t == "NO ESTÁS MINANDO"), "{texts:?}");
    // It is there on the other tabs too.
    g.page = Page::Rigs;
    assert!(ui::node_box_shown(&g));
    // "Not now" puts it aside until the next fault.
    g.page = Page::Mine;
    let (x, y) = hit(&g, "node:later");
    ui::press(&mut g, x, y, now);
    assert!(!ui::node_box_shown(&g) && g.s.node_down);
    assert!(g.restart_node(now));
    calm(&mut g);
    g.force_fault("node", now);
    assert!(ui::node_box_shown(&g), "a new fault brings it back");
    // The big button restarts the node and the box is gone.
    g.last_real = now;
    ui::render(&mut g, 845.0, now, -1);
    let (x, y) = hit(&g, "fix:all");
    assert_eq!(ui::press(&mut g, x, y, now), "buy");
    assert!(!g.s.node_down && !ui::node_box_shown(&g) && g.my_rate() > 0.0);
    // Miners that stop get the same box, with their own button.
    g.s.research.push("extminer".into());
    g.s.hw[3] = 10;
    // (A site big enough for both kinds of machine to have power.)
    g.s.power = POWER.len() - 1;
    g.apply_params();
    calm(&mut g);
    g.force_fault("miner", now);
    assert!(!g.s.dev_down.is_empty() && ui::node_box_shown(&g));
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "MINEROS PARADOS") && texts.iter().any(|t| t == "REINICIAR LOS MINEROS"), "{texts:?}");
    assert!(texts.iter().any(|t| t.starts_with("MINAS CON UN ")), "only part of the farm stopped: {texts:?}");
    // Both at once: one button for everything.
    calm(&mut g);
    g.force_fault("node", now);
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "NODO Y MINEROS PARADOS") && texts.iter().any(|t| t == "REINICIAR TODO"), "{texts:?}");
    let (x, y) = hit(&g, "fix:all");
    assert_eq!(ui::press(&mut g, x, y, now), "buy");
    assert!(!g.s.node_down && g.s.dev_down.is_empty() && !ui::node_box_shown(&g));
    // In a pool there is no node, so no box for it; stopped miners still show.
    assert!(g.join_pool(0, now));
    g.force_fault("node", now);
    assert!(!ui::node_box_shown(&g));
    calm(&mut g);
    g.force_fault("miner", now);
    assert!(ui::node_box_shown(&g));
}

#[test]
fn the_phone_is_also_told_about_stopped_miners_and_power_cuts() {
    let mut g = farm("phone-alerts");
    let now = T + 1000;
    g.tick(now);
    calm(&mut g);
    assert_eq!(g.node_alert(), "", "nothing due within a day");
    // A power cut, with no generator to ride it out.
    g.force_fault("power", now);
    let a = g.node_alert();
    assert!(a.starts_with("0\n") && a.contains("Apagón"), "{a}");
    g.s.power_out_until = 0;
    g.s.node_down = false;
    g.s.dev_down.clear();
    g.s.dev_back.clear();
    calm(&mut g);
    // Miners with no watchdog of their own.
    g.s.research.push("extminer".into());
    g.force_fault("miner", now);
    let a = g.node_alert();
    assert!(a.starts_with("0\n") && a.contains("Mineros parados"), "{a}");
    // In a pool the node is not yours to worry about, but the miners are.
    g.restart_all(now);
    calm(&mut g);
    assert!(g.join_pool(0, now));
    g.s.next_dev_fault = g.sim_ms() + 3_600_000;
    let a = g.node_alert();
    assert!(a.contains("Mineros parados") && !a.starts_with("0\n"), "{a}");
    // There is no button to test the alert, not even with the developer tools.
    g.page = Page::Settings;
    g.scroll = 0.0;
    g.last_real = now;
    g.p.dev = true;
    ui::render(&mut g, 3000.0, now, -1);
    assert!(!g.hits.iter().any(|h| h.id == "notify_test"));
}

#[test]
fn the_clock_is_chosen_from_the_top_right_not_from_the_rigs_page() {
    let mut g = fresh("clock-top", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.wallet = 1_000_000 * 100_000_000;
    // The rigs page no longer carries the clocks.
    g.page = Page::Rigs;
    g.last_real = T;
    ui::render(&mut g, 3000.0, T, -1);
    assert!(!g.hits.iter().any(|h| h.id.starts_with("speed:")));
    // The clock at the top right opens them, from any tab.
    let (x, y) = hit(&g, "clock:open");
    assert!(x > 300.0 && y < 60.0, "top right: {x},{y}");
    assert_eq!(ui::press(&mut g, x, y, T), "click");
    assert!(ui::clock_shown(&g) && !ui::immediate(&g));
    g.last_real = T;
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "RELOJ DE LA SIMULACIÓN") && texts.iter().any(|t| t == "×2"), "{texts:?}");
    // Buy and select a speed there; the panel stays open for the next one.
    let (x, y) = hit(&g, "speed:2");
    assert_eq!(ui::press(&mut g, x, y, T), "buy");
    assert_eq!(g.speed(), 2);
    assert!(ui::clock_shown(&g));
    g.last_real = T;
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "speed:1");
    assert_eq!(ui::press(&mut g, x, y, T), "click");
    assert_eq!(g.speed(), 1);
    // "Done", a touch outside or the back key close it.
    let (handled, _) = ui::back(&mut g, T);
    assert!(handled && !g.clock_open);
    // The goal that asks for a clock points up there.
    g.page = Page::Mine;
    g.s.era_own = 1;
    g.s.speeds = vec![1];
    g.last_real = T;
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "RELOJ ↗"), "{texts:?}");
}

#[test]
fn a_campaign_left_with_no_machines_and_no_money_is_given_a_way_on() {
    // As it could happen before: every desktop retired, no tower bought.
    let mut g = fresh("stranded", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era() + 1, T);
    g.era_card_seen = true;
    g.s.retired.push("cpu".into());
    g.s.retired_units.push(1);
    g.s.hw = vec![0; HARDWARE.len()];
    g.s.wallet = 0;
    g.apply_params();
    assert_eq!(g.my_rate(), 0.0);
    assert!(g.save(T));
    // Opening the game puts one lot of what is on sale in your hands.
    let back = Game::open(g.dir.to_str().unwrap(), "es", WASM, T + 5_000).unwrap();
    assert!(back.s.hw[1] > 0, "a lot of quad towers: {:?}", back.s.hw);
    assert!(back.my_rate() > 0.0);
    // Someone who can pay for a machine is not handed one.
    let mut rich = fresh("stranded-rich", "es");
    ready(&mut rich);
    rich.enter_era(first_mainnet_era() + 1, T);
    rich.s.hw = vec![0; HARDWARE.len()];
    rich.s.wallet = 1_000_000 * 100_000_000;
    assert!(!rich.rescue_stranded(T));
    // And with any machine at all, nothing happens.
    let mut ok = farm("stranded-ok");
    assert!(!ok.rescue_stranded(T));
}

#[test]
fn the_code_section_is_optional_reachable_from_the_bar_and_pays_little() {
    use hash_atlas::code::LESSONS;
    let mut g = fresh("code", "es");
    ready(&mut g);
    // The bottom bar carries Code and Achievements.
    g.page = Page::Mine;
    ui::render(&mut g, 845.0, T, -1);
    for id in ["tab:code", "tab:achievements", "tab:more", "tab:mine"] {
        assert!(g.hits.iter().any(|h| h.id == id), "{id} in the bar");
    }
    let (x, y) = hit(&g, "tab:achievements");
    ui::press(&mut g, x, y, T);
    assert_eq!(g.page, Page::Achievements);
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "tab:code");
    ui::press(&mut g, x, y, T);
    assert_eq!(g.page, Page::Code);
    // In the first chapter only its own entries are open; the rest of
    // history is listed as still to come, one line per era.
    let out = ui::render(&mut g, 4000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "ENCICLOPEDIA · OPCIONAL"));
    assert!(g.hits.iter().any(|h| h.id == "code:open:0"));
    let mine = LESSONS.iter().filter(|l| l.era == "hashcash").count();
    assert!(mine >= 2, "1997 already has more than one thing to study");
    assert!(g.hits.iter().any(|h| h.id == format!("code:open:{}", mine - 1)));
    assert!(!g.hits.iter().any(|h| h.id == format!("code:open:{mine}")), "later entries wait for their era");
    assert!(texts.iter().any(|t| t.starts_with("POR LLEGAR")));
    assert!(texts.iter().any(|t| t.starts_with("NUEVO · ERA 01")));
    // Having seen the index, the tab stops announcing new entries; the
    // next era brings them back.
    assert!(!hash_atlas::ui_code::fresh(&g));
    let mut later = fresh("code-later", "es");
    ready(&mut later);
    later.enter_era(era_index("genesis").unwrap(), T);
    assert!(hash_atlas::ui_code::fresh(&later));
    later.page = Page::Code;
    ui::render(&mut later, 12000.0, T, -1);
    let open = later.hits.iter().filter(|h| h.id.starts_with("code:open:")).count();
    assert!(open >= 18, "by 2009 the encyclopedia is already dense: {open}");
    assert!(open < LESSONS.len(), "and it keeps growing afterwards");
    let (x, y) = hit(&g, "code:open:0");
    assert_eq!(ui::press(&mut g, x, y, T), "click");
    assert_eq!(g.page, Page::Lesson);
    // The entry shows real code, a bench that answers, and questions.
    let out = ui::render(&mut g, 6000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("hashlib.sha1")), "the code is on screen");
    assert!(texts.iter().any(|t| t == "BANCO DE PRUEBAS"));
    let before = g.lab;
    let (x, y) = hit(&g, "code:lab:0");
    ui::press(&mut g, x, y, T);
    assert_ne!(g.lab, before, "the bench reacts");
    // A wrong answer costs nothing; the right one is recorded once.
    let q = &LESSONS[0].qs[0];
    let wrong = (q.answer + 1) % 3;
    let wallet = g.s.wallet;
    let (x, y) = hit(&g, &format!("code:q:0:{wrong}"));
    assert_eq!(ui::press(&mut g, x, y, T), "deny");
    assert!(g.s.code_done.is_empty() && g.s.wallet == wallet);
    ui::render(&mut g, 6000.0, T, -1);
    let (x, y) = hit(&g, &format!("code:q:0:{}", q.answer));
    assert_eq!(ui::press(&mut g, x, y, T), "reward");
    assert_eq!(g.s.code_done, vec!["stamp#0".to_string()]);
    ui::render(&mut g, 6000.0, T, -1);
    let (x, y) = hit(&g, &format!("code:q:1:{}", LESSONS[0].qs[1].answer));
    ui::press(&mut g, x, y, T);
    assert_eq!(hash_atlas::ui_code::completed(&g), 1);
    assert!(g.s.achievements.iter().any(|a| a == "hello"));
    // Nothing in the campaign asks for it.
    for e in ERAS.iter() {
        for gd in e.goals {
            assert!(!format!("{:?}", gd.goal).contains("Code"));
        }
    }
    // Back goes entry -> index -> the game.
    assert!(ui::back(&mut g, T).0);
    assert_eq!(g.page, Page::Code);
    // Every era that has entries opens them when it is reached.
    g.enter_era(ERAS.len() - 1, T);
    g.page = Page::Code;
    ui::render(&mut g, 8000.0, T, -1);
    for i in 0..LESSONS.len() {
        assert!(g.hits.iter().any(|h| h.id == format!("code:open:{i}")), "entry {i} open at the end");
        assert!(era_index(LESSONS[i].era).is_some(), "{} names a real era", LESSONS[i].id);
    }
}

#[test]
fn pool_blocks_carry_the_names_of_the_pools_of_their_time() {
    assert_eq!(pool_names("pools"), ["", "", "", "Slush"]);
    assert_eq!(pool_names("handover")[0], "DeepBit");
    assert_eq!(pool_names("asic")[1], "GHash.IO");
    assert_eq!(pool_names("halving4")[0], "Foundry USA");
    assert_eq!(pool_names("genesis"), ["", "", "", ""], "nobody signed blocks in 2009");
    // On the card of a block found by a pool's node.
    let mut g = farm("pool-names");
    let now = T + 1000;
    g.tick(now);
    g.s.recent.push_back(BlockRec { height: 999_999, who: 0, reward: 0, fee: 0, interval: 600.0, at: 1.0, node: 1 });
    g.block_info = Some((false, 999_999, now - 1000));
    g.page = Page::Mine;
    g.last_real = now;
    let out = ui::render(&mut g, 845.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "DeepBit · firma sus bloques"), "{texts:?}");
    // The new upgrades exist where history puts them, each with its text.
    for (id, era) in [("electrum", "fpga"), ("gbt", "halving1"), ("pruned", "halving2"), ("mempoolspace", "halving3"), ("asicboost", "halving3"), ("sparrow", "taproot")] {
        let r = RESEARCH.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("{id} missing"));
        assert_eq!(r.era, era_index(era).unwrap(), "{id}");
        assert!(learn(id).is_some(), "{id} has its story");
    }
}

#[test]
fn in_2009_the_desktop_pc_is_shown_but_cannot_be_bought() {
    let mut g = fresh("no-sale-2009", "es");
    ready(&mut g);
    g.enter_era(era_index("genesis").unwrap(), T);
    g.era_card_seen = true;
    g.s.wallet = 1_000_000 * 100_000_000;
    g.page = Page::Rigs;
    let out = ui::render(&mut g, 4000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    // The card is there, with a switched-off button that says why.
    assert!(texts.iter().any(|t| t == "PC de sobremesa"));
    assert!(texts.iter().any(|t| t == "Aún no se vende: es tu propio PC"));
    assert!(texts.iter().any(|t| t.contains("la dificultad sigue en 1")));
    assert!(!g.hits.iter().any(|h| h.id == "hw:0"), "no live buy button, however rich you are");
    let owned = g.s.hw[0];
    assert!(!g.buy_hw(0, T) && g.s.hw[0] == owned);
    // One chapter later machines are on sale.
    g.enter_era(era_index("difficulty").unwrap(), T);
    g.era_card_seen = true;
    g.s.wallet = 1_000_000 * 100_000_000;
    g.page = Page::Rigs;
    ui::render(&mut g, 4000.0, T, -1);
    assert!(g.hits.iter().any(|h| h.id == "hw:0" || h.id == "hw:1"));
}

#[test]
fn the_arrow_and_the_dots_only_point_at_something_you_can_act_on() {
    // A research goal you cannot pay for yet: no arrow over Research.
    let mut g = fresh("coach", "es");
    ready(&mut g);
    let mut checked = 0;
    for era in 0..ERAS.len() {
        g.enter_era(era, T);
        g.era_card_seen = true;
        let Some(k) = g.current_goal() else { continue };
        let Goal::Research(id) = ERAS[era].goals[k].goal else { continue };
        let r = RESEARCH.iter().find(|r| r.id == id).unwrap();
        if !g.research_req_met(r) || g.research_cost(r) == 0 {
            continue;
        }
        g.s.wallet = 0;
        assert_eq!(ui::coach_tab(&mut g), None, "{id}: nothing to research with an empty wallet");
        g.s.wallet = u64::MAX / 4;
        assert_eq!(ui::coach_tab(&mut g), Some(Page::Research), "{id}");
        checked += 1;
    }
    assert!(checked > 0, "some chapter opens with a research goal");
    // A new voice lights the More tab, and inside, the tile that caused it.
    g.s.voice_new = true;
    g.page = Page::More;
    let out = ui::render(&mut g, 2000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("¡nueva!")));
    // Transaction links open the explorer on its detailed view.
    assert!(hash_atlas::code::LESSONS.iter().filter_map(|l| l.link).filter(|l| l.1.contains("/tx/")).all(|l| l.1.ends_with("?mode=details")));
}

#[test]
fn the_night_of_the_overflow_can_be_relived_from_later_eras() {
    let mut g = fresh("relive", "es");
    ready(&mut g);
    let overflow = era_index("overflow").unwrap();
    let later = era_index("fpga").unwrap();
    g.s.exploit_done = true;
    g.s.research.push("patch".into());
    g.s.hw[4] = 400;
    g.enter_era(later, T);
    g.era_card_seen = true;
    g.s.wallet = 77 * 100_000_000;
    g.last_real = T;
    assert!(g.can_replay(overflow));
    assert!(g.can_replay(overflow + 1) && !g.can_replay(later), "everything left behind, not the present");
    assert!(g.visit_lab(overflow, false, T));
    assert!(g.s.visiting && g.era().id == "overflow");
    assert_eq!(g.core.height(), OVERFLOW_BLOCK - 1);
    // The attack is to be made again, with machines of the time and no patch.
    assert!(g.exploit_pending() && !g.has("patch"));
    assert_eq!(g.s.hw[4], 0);
    assert!(g.my_rate() > 0.0);
    assert_eq!(g.current_goal(), Some(0));
    // Back home nothing has changed.
    assert!(g.return_home(T + 1000));
    assert_eq!(g.s.era, later);
    assert_eq!(g.s.wallet, 77 * 100_000_000);
    assert!(g.has("patch") && g.s.hw[4] == 400);
}

#[test]
fn a_solo_reward_matures_after_100_blocks_and_a_pool_pays_at_once() {
    let mut g = fresh("maturity", "es");
    ready(&mut g);
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    g.apply_params();
    let mut now = T;
    while g.s.era_own == 0 && now < T + 4_000_000 {
        now += 1000;
        g.step(1.0, now, true);
    }
    assert!(g.s.era_own > 0);
    let found_at = g.s.immature[0].0;
    assert_eq!(g.s.wallet, 0, "found, but not spendable");
    assert!(g.s.maturity_told && g.immature_total() >= 50 * 100_000_000);
    assert!(g.immature_next().is_some_and(|n| n > 0 && n <= COINBASE_MATURITY));
    while g.core.height() < found_at + COINBASE_MATURITY && now < T + 40_000_000 {
        now += 1000;
        g.step(1.0, now, true);
    }
    assert!(g.s.wallet >= 50 * 100_000_000, "spendable 100 blocks later");
    // A new chapter is years later: nothing is left waiting.
    g.enter_era(first_mainnet_era() + 1, now);
    assert_eq!(g.immature_total(), 0);
}

#[test]
fn the_shop_sells_the_two_newest_generations_even_in_a_chapter_without_new_hardware() {
    let mut g = fresh("shop", "es");
    ready(&mut g);
    g.enter_era(era_index("pools").unwrap(), T);
    let gpu = HARDWARE.iter().position(|h| h.id == "gpu").unwrap();
    assert!(g.hw_on_sale(gpu) && g.hw_on_sale(gpu - 1) && !g.hw_on_sale(gpu - 2));
    g.s.wallet = g.hw_price(gpu);
    assert!(hash_atlas::ui_pages::something_affordable(&mut g));
    assert!(g.buy_hw(gpu, T), "the dot on the tab never points at an empty shop");
}

#[test]
fn the_attack_chain_is_mined_by_unaware_miners_who_fade_away() {
    let mut g = fresh("unaware", "es");
    ready(&mut g);
    g.s.hw[2] = 150;
    g.enter_era(era_index("overflow").unwrap(), T);
    g.era_card_seen = true;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    let all = g.core.network_rate();
    for _ in 0..3 {
        g.exploit_step(true);
    }
    assert!(g.exploit_send(T));
    g.exploit_finish(T);
    // Before the patch every other miner is on the corrupt chain.
    assert_eq!(g.race_unaware(), 1.0);
    assert!(g.buy_research("patch", T));
    let mut now = T + 1000;
    g.step(1.0, now, true);
    assert!(g.s.race_started);
    // At first the player mines the corrected chain alone.
    let (bad0, good0) = g.race_rates();
    assert!((bad0 / all - 1.0).abs() < 0.01 && (good0 - g.my_rate()).abs() < 1.0, "at first {bad0} of {all}, good {good0}");
    assert_eq!(g.race_unaware_count(), RACE_MINERS.len());
    assert!(g.s.race_switch.iter().all(|t| *t >= RACE_SWITCH_MIN_S && *t <= RACE_SWITCH_MAX_S));
    // The others move over one at a time, in jumps, and never back.
    let (mut jumps, mut last, mut most_bad) = (0, g.race_unaware(), 0);
    while !g.era_complete() && now < T + 40_000_000 {
        now += 5000;
        g.step(5.0, now, true);
        let f = g.race_unaware();
        assert!(f <= last + 1e-12);
        if f < last - 0.04 {
            jumps += 1;
        }
        last = f;
        most_bad = most_bad.max(g.chain_race().unwrap().1);
    }
    assert!(g.era_complete(), "the corrected chain always ends up ahead");
    assert!(jumps >= 3, "hash rate crosses in jumps: {jumps}");
    let (good, bad, _) = g.chain_race().unwrap();
    assert!(good > bad && bad == g.s.bad_pre + g.s.bad_post && g.s.bad_post >= 3, "good {good} bad {bad}");
    assert_eq!(g.race_unaware(), 0.0, "once it is the longest, nobody stays on the other");
    assert!(g.s.race_won_told);
    let _ = most_bad;
}

#[test]
fn the_campaign_keeps_mining_while_a_lab_is_replayed_and_a_finished_replay_stops() {
    let mut g = fresh("meanwhile", "es");
    ready(&mut g);
    g.s.hw[2] = 150;
    g.enter_era(era_index("pools").unwrap(), T);
    g.era_card_seen = true;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    g.last_real = T;
    let h0 = g.core.height();
    assert!(g.visit_lab(0, false, T));
    assert!(!g.replay_done());
    // Two hours in the lab.
    let back = T + 2 * 3_600_000;
    g.last_real = back;
    assert!(g.return_home(back));
    assert!(g.catchup_active(), "returning shows progress before settling the campaign");
    assert_eq!(g.core.height(), h0, "returning does not block on the whole absence");
    for _ in 0..2000 {
        if !g.catchup_active() { break; }
        g.tick(back);
    }
    assert!(!g.catchup_active(), "queued campaign progress finishes");
    assert!(g.core.height() > h0 + 50, "mainnet moved on: {} -> {}", h0, g.core.height());
    assert!(g.away.is_some(), "and says what happened meanwhile");
    // A replay with every goal done stands still and offers the way out.
    g.away = None;
    assert!(g.visit_lab(0, true, back));
    while let Some(_) = g.current_goal() {
        g.p.dev = true;
        assert!(g.dev("goal", back));
    }
    assert!(g.replay_done());
    g.page = Page::Mine;
    g.era_card_seen = true;
    ui::render(&mut g, 845.0, back + 100, -1);
    assert!(g.hits.iter().any(|b| b.id == "lab:home") && g.hits.iter().any(|b| b.id == "eralog"));
}

#[test]
fn every_chapter_left_behind_can_be_replayed_as_it_was_then() {
    let mut g = fresh("all", "es");
    ready(&mut g);
    let later = era_index("fpga").unwrap();
    g.s.hw[4] = 400;
    g.s.research.push("patch".into());
    g.enter_era(later, T);
    g.era_card_seen = true;
    g.s.wallet = 500 * 100_000_000;
    g.s.pool_on = true;
    g.last_real = T;
    for era in 0..later {
        assert!(g.can_replay(era), "era {era}");
    }
    // 2009: one PC, difficulty 1, nothing in the pocket.
    let genesis = first_mainnet_era();
    assert!(g.visit_lab(genesis, true, T));
    assert_eq!(g.era().id, "genesis");
    assert_eq!(g.s.hw.iter().sum::<u64>(), 1);
    assert_eq!((g.s.wallet, g.s.pool_on), (0, false));
    assert_eq!(g.core.difficulty(), 1.0);
    // The graphics-card year: only machines that existed, and they mine.
    let gpu = era_index("gpu").unwrap();
    assert!(g.visit_lab(gpu, true, T));
    assert!(g.s.hw[4] == 0 && g.my_rate() > 0.0);
    let share = g.share();
    assert!(share > 0.05 && share < 0.5, "a farm of the time: {share}");
    assert!(g.return_home(T + 1000));
    assert_eq!((g.s.era, g.s.wallet >= 500 * 100_000_000, g.s.hw[4]), (later, true, 400));
}

#[test]
fn the_chapter_after_the_pools_is_satoshi_walking_away() {
    let mut g = fresh("handover", "es");
    ready(&mut g);
    let era = era_index("handover").unwrap();
    g.s.hw[2] = 400;
    g.enter_era(era, T);
    g.era_card_seen = true;
    assert_eq!(ERAS[era].goals[0].goal, Goal::Research("release"));
    assert!(!g.s.achievements.iter().any(|a| a == "torch"));
    // The release is free and nobody imposes it.
    assert!(g.buy_research("release", T));
    g.check_achievements(T);
    assert!(g.s.achievements.iter().any(|a| a == "torch"));
    assert_eq!(g.current_goal(), Some(1));
    // Mining solo once pools exist counts towards spreading the hash rate.
    g.s.speeds = vec![1, 100];
    g.s.speed = 100;
    g.apply_params();
    let mut now = T;
    while g.s.solo_among_pools < 5 && now < T + 60_000_000 {
        now += 2000;
        g.step(2.0, now, true);
    }
    g.check_achievements(now);
    assert!(g.s.achievements.iter().any(|a| a == "plural"), "solo blocks: {}", g.s.solo_among_pools);
    // The encyclopedia has its two entries, and their benches say what they should.
    use hash_atlas::code::*;
    assert_eq!(LESSONS.iter().filter(|l| l.era == "handover").count(), 2);
    assert_eq!(majority_success(0.51, 12), 1.0);
    assert!(majority_success(0.10, 6) < 0.001 && majority_success(0.45, 1) > 0.5);
    assert_eq!(WHO_CASES.iter().filter(|c| !c.2).count(), 3, "three things nobody can do");
    // His last words are among the voices.
    assert!(VOICES.iter().any(|v| v.id == "movedon") && VOICES.windows(2).all(|w| w[0].height <= w[1].height));
}

#[test]
fn pool_or_solo_is_chosen_on_the_network_tab_which_describes_every_node() {
    let mut g = fresh("nodes", "es");
    ready(&mut g);
    g.s.hw[2] = 400;
    g.enter_era(era_index("handover").unwrap(), T);
    g.era_card_seen = true;
    g.page = Page::Chain;
    g.scroll = 0.0;
    ui::render(&mut g, 3000.0, T + 10, -1);
    assert!(g.hits.iter().any(|b| b.id == "pool"), "the choice is offered on the Network tab");
    // (The film that explains pools has already been seen.)
    g.p.seen.push("pool".into());
    let (x, y) = hit(&g, "pool");
    ui::press(&mut g, x, y, T + 20);
    assert_eq!(g.page, Page::Pool);
    assert_eq!(ui::back(&mut g, T + 40).0, true);
    assert_eq!(g.page, Page::Chain, "and back leads to the Network tab");
    // Every pool that names a node in this era has its own description.
    for name in pool_names("handover") {
        assert!(pool_fact(name).is_some(), "{name}");
    }
    assert!(pool_fact("").is_none());
}

#[test]
fn coins_left_on_mt_gox_are_lost_unless_you_hold_your_own_keys() {
    for (own_keys, expect_loss) in [(false, true), (true, false)] {
        let mut g = fresh(if own_keys { "gox-keys" } else { "gox" }, "es");
        ready(&mut g);
        g.s.hw[6] = 300;
        g.s.research.push("exchange".into());
        if own_keys {
            g.s.research.push("selfcustody".into());
        }
        // 2014 falls in the years the story skips: it is told when the
        // chapter of 2016 opens.
        g.enter_era(era_index("halving2").unwrap(), T);
        g.era_card_seen = true;
        g.s.wallet = 200 * 100_000_000;
        g.s.speeds = vec![1, 20];
        g.s.speed = 20;
        g.apply_params();
        let mut now = T;
        while !g.s.ms_queue.iter().any(|m| m == "gox") && now < T + 400_000 {
            now += 2000;
            g.step(2.0, now, true);
        }
        assert!(g.s.ms_queue.iter().any(|m| m == "tether"), "and so is the birth of Tether");
        assert!(g.s.ms_queue.iter().any(|m| m == "gox"));
        assert_eq!(g.s.gox_lost > 0, expect_loss, "own keys: {own_keys}");
        if expect_loss {
            assert_eq!(g.s.gox_lost, 20 * 100_000_000);
        }
    }
    // The exchange makes hardware cheaper while it lasts.
    let mut g = fresh("gox-price", "es");
    ready(&mut g);
    g.s.hw[2] = 100;
    g.enter_era(era_index("handover").unwrap(), T);
    let p0 = g.hw_price(3);
    g.s.research.push("exchange".into());
    let p1 = g.hw_price(3);
    assert!((p1 as f64 / p0 as f64 - 0.95).abs() < 0.001);
}

#[test]
fn installing_the_patch_before_attacking_still_lets_the_chapter_end() {
    let mut g = fresh("patch-first", "es");
    ready(&mut g);
    g.s.hw[2] = 150;
    g.enter_era(era_index("overflow").unwrap(), T);
    g.era_card_seen = true;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    assert!(g.buy_research("patch", T));
    assert!(!g.exploit_pending() && g.split_live());
    let mut now = T;
    while !g.era_complete() && now < T + 60_000_000 {
        now += 5000;
        g.step(5.0, now, true);
    }
    assert!(g.era_complete(), "the race runs and is won even without the attack screen");
}

#[test]
fn the_site_feeds_the_most_efficient_machines_first_so_old_ones_go_dark() {
    let mut g = fresh("power-order", "es");
    ready(&mut g);
    // Graphics cards and rigs carried into the year electricity starts to count.
    g.s.hw[2] = 600;
    g.s.hw[3] = 30;
    g.enter_era(era_index("fpga").unwrap(), T);
    g.era_card_seen = true;
    assert!(g.power_on() && g.watts_used() > g.power_cap() * 10.0, "far more machines than a garage can feed");
    let on = g.powered();
    assert!(on[3] > 0.0 && on[3] < 1.0 && on[2] == 0.0, "rigs first, cards last: {on:?}");
    // A bigger site only exists in its own year.
    assert_eq!(POWER[1].era, era_index("fpga").unwrap());
    assert!(POWER.windows(2).all(|w| w[0].era <= w[1].era && w[0].watts < w[1].watts));
    g.s.wallet = 100_000 * 100_000_000;
    assert!(g.buy_power(T));
    assert!(!g.buy_power(T), "the next size is not available yet in 2011");
    // New, efficient machines can always be bought while the site can feed
    // them: the old ones are what gets switched off.
    let fpga = HARDWARE.iter().position(|h| h.id == "fpga").unwrap();
    let (before, rigs_before) = (g.my_rate(), g.powered()[3]);
    assert!(g.buy_hw(fpga, T));
    assert!(g.my_rate() > before);
    assert!(g.powered()[fpga] == 1.0 && g.powered()[3] < rigs_before);
    // Until even those fill it.
    while g.lot_fits(fpga) {
        assert!(g.buy_hw(fpga, T));
    }
    assert!(!g.buy_hw(fpga, T));
    assert!(g.powered()[3] < 0.05, "next to nothing is left for the rigs: time to retire them");
    assert!(g.can_retire(3));
}

#[test]
fn special_sats_are_counted_exactly_and_belong_to_whoever_owns_the_coinbase() {
    use hash_atlas::sats::{self, ALPHA, BLACK, EPIC, OMEGA, RARE, UNCOMMON};
    // The numbering of ordinal theory: 50 BTC a block for the first 210,000.
    assert_eq!(sats::first_sat(0), 0);
    assert_eq!(sats::first_sat(1), 5_000_000_000);
    assert_eq!(sats::first_sat(210_000), 1_050_000_000_000_000);
    // The epic sat ViaBTC auctioned: the first of block 840,000.
    assert_eq!(sats::first_sat(840_000), 1_968_750_000_000_000);
    let c = sats::in_block(840_000);
    assert_eq!((c[UNCOMMON], c[RARE], c[EPIC], c[BLACK]), (0, 0, 1, 1));
    // 3.125 BTC hold three or four whole-bitcoin boundaries.
    let c = sats::in_block(850_000);
    assert_eq!((c[UNCOMMON], c[RARE], c[EPIC]), (1, 0, 0));
    assert!((3..=4).contains(&c[ALPHA]) && (3..=4).contains(&c[OMEGA]), "{c:?}");
    let c = sats::in_block(2016 * 420);
    assert_eq!((c[UNCOMMON], c[RARE]), (0, 1));

    let mut g = fresh("sats", "es");
    ready(&mut g);
    g.enter_era(era_index("halving4").unwrap(), T);
    g.era_card_seen = true;
    let sathunt = RESEARCH.iter().find(|r| r.id == "sathunt").unwrap();
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(sats::ORDINALS_FROM - 10, d, tm); }
    assert!(!g.research_req_met(sathunt), "not before the first inscription");
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(850_000, d, tm); }
    assert!(g.research_req_met(sathunt));
    let mine = |g: &mut Game, heights: &[u64], solo: bool| {
        let (d, tm) = (g.core.difficulty(), g.core.time());
        g.core.set_chain(*heights.last().unwrap(), d, tm);
        for &height in heights {
            g.s.recent.push_back(BlockRec { height, who: if solo { 1 } else { 4 }, ..Default::default() });
        }
        g.sats_found(heights.len() as u64, solo, heights, T);
    };
    // Without the index nothing is found.
    mine(&mut g, &[850_000, 850_001, 850_002], true);
    assert_eq!(g.sats_total(), 0);
    g.s.research.push("sathunt".into());
    assert_eq!(g.sat_level(), 1);
    mine(&mut g, &[850_003, 850_004], true);
    assert_eq!(g.s.sat_counts[UNCOMMON], 2);
    assert_eq!(g.s.sat_counts[ALPHA], 0, "marketplace categories need their own research");
    let v1 = g.s.sat_value;
    assert_eq!(v1, 2 * (sats::CATS[UNCOMMON].value - sats::SPLIT_COST));
    // They stay in their own inventory until mature and explicitly sold.
    assert_eq!(g.sat_inventory(UNCOMMON), (0, 2, 0));
    assert_eq!(g.immature_merged_total(), 0.0);
    g.s.research.push("exotics".into());
    assert_eq!(g.sat_level(), 2);
    mine(&mut g, &[850_005], true);
    assert_eq!(g.s.sat_counts[BLACK], 1);
    assert!(g.s.sat_counts[ALPHA] >= 3 && g.s.sat_counts[OMEGA] >= 3);
    // Mined for a pool, the coinbase is the pool's: nothing for you.
    let before = g.sats_total();
    mine(&mut g, &[850_006, 850_007, 850_008, 850_009], false);
    assert_eq!(g.sats_total(), before);
    assert_eq!(g.s.sat_pool_kept, 4);
    // It is small change next to the subsidy.
    let per_block = (g.s.sat_value - v1) as f64;
    assert!(per_block < 312_500_000.0 * 0.001, "all of a block's special sats are under a thousandth of its subsidy: {per_block}");
    // Bitmap is counted, and worth nothing.
    g.s.research.push("bitmap".into());
    let v = g.s.sat_value;
    mine(&mut g, &[850_010], true);
    assert_eq!(g.s.bitmaps, 1);
    assert_eq!(g.s.sat_value - v, per_block as u64);
    // The page shows them grouped.
    g.page = Page::Rigs;
    let out = ui::render(&mut g, 6000.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    for want in ["MANUAL DE ORDINALES", "«EXÓTICOS» DE LOS MERCADOS", "BITMAP", "Black uncommon", "Alfa", "Omega"] {
        assert!(texts.iter().any(|t| t.contains(want)), "{want}: {texts:?}");
    }
}

#[test]
fn every_attack_leaves_bch_cheaper_until_winning_loses_money() {
    use hash_atlas::attack::{self, Phase};
    let mut g = fresh("attack2", "es");
    ready(&mut g);
    g.s.hw[6] = 300;
    g.s.power = POWER.len() - 1;
    g.enter_era(era_index("segwit").unwrap(), T);
    g.era_card_seen = true;
    g.s.ms_done.push("attack51".into());
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.s.data_rev = DATA_REV;
    g.s.wallet = 100_000 * 100_000_000;
    g.s.speeds = vec![1, 50];
    g.s.speed = 50;
    g.apply_params();
    // The prize shrinks faster than the cost grows.
    let mut last = f64::MAX;
    for w in 0..3 {
        g.s.attacks_won = w;
        let st = attack::stake(&mut g, 0) as f64;
        let need = attack::confirmations(&g, 0);
        let net = attack::prize(st) - attack::expected_cost(&mut g, 1.0, need);
        assert!(net < last, "attack {w}: {net} after {last}");
        last = net;
    }
    assert!(last < 0.0, "by the third attack the whole farm costs more than the theft pays: {last}");
    // Play the third one with the whole farm, on a page other than the lab:
    // it runs wherever you are.
    g.s.attacks_won = 2;
    g.page = Page::Mine;
    let mut now = T;
    let mut tries = 0;
    loop {
        g.attack = Default::default();
        g.attack.f = 1.0;
        g.s.attacks_won = 2;
        assert!(attack::start(&mut g, 0, now));
        let mut published = false;
        while g.attack.phase == Phase::Running {
            now += 200;
            g.tick(now);
            if !published && g.attack.credited && g.attack.secret >= g.attack.public + 2 {
                published = attack::publish(&mut g, now);
            }
        }
        tries += 1;
        if g.attack.phase == Phase::Won || tries > 20 {
            break;
        }
    }
    assert_eq!(g.attack.phase, Phase::Won);
    let a = g.attack.clone();
    assert!(a.payout - a.stake - a.forgone < 0.0, "won, and lost money");
    assert!(g.s.attack_flags.iter().any(|x| x == "pyrrhic"));
    assert!(g.s.attack_flags.iter().any(|x| x == "checkpoint"), "three successes: the nodes now refuse deep reorganisations");
    assert!(a.price.1 < a.price.0 && attack::bch_price(&g) < 0.40);
    for id in ["serial", "pyrrhic", "shitcoin", "checkpoint"] {
        assert!(g.s.achievements.iter().any(|x| x == id), "{id}");
    }
    // The screens draw, with the exchange's opinion of the coin.
    g.page = Page::Attack;
    let out = ui::render(&mut g, 2400.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("shitcoin")), "{texts:?}");
    hash_atlas::attack::press(&mut g, "atk:again", now);
    let out = ui::render(&mut g, 2400.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Blindado")), "every deposit is sealed now: {texts:?}");
}

#[test]
fn the_last_chapter_tells_2026_in_order_with_real_blocks() {
    use hash_atlas::cinema;
    let fees = era_index("fees").unwrap();
    // Its milestones sit on real blocks, in the order things happened.
    let ids = ["storm", "twentym", "bip110", "quantum"];
    let hs: Vec<u64> = ids.iter().map(|id| MILESTONES.iter().find(|m| m.id == *id).unwrap_or_else(|| panic!("{id}")).height).collect();
    assert!(hs.windows(2).all(|w| w[0] < w[1]), "{hs:?}");
    assert!(hs[0] > ERAS[fees].height && *hs.last().unwrap() < 1_050_000);
    // The twenty-millionth bitcoin: everything issued through block 939,999.
    assert_eq!(hash_atlas::sats::first_sat(939_999 + 1), 20_000_000 * 100_000_000);
    assert_eq!(MILESTONES.iter().find(|m| m.id == "twentym").unwrap().height, 939_999);
    // Both films are there, and the closing one ends on the question, not on a promise.
    let intro = cinema::film("tail").unwrap();
    let outro = cinema::film("end_fees").unwrap();
    assert!(intro.lines.len() >= 7 && outro.lines.len() >= 10);
    // What 2026 brought (the fall, the miners' winter, the runes' return) is told afterwards.
    for late in ["cayó", "Marathon", "ruinas", "inteligencia artificial"] {
        assert!(!intro.lines.iter().any(|l| l.es.contains(late)), "{late} belongs to the closing film");
    }
    // SegWit: activation opens its chapter; the closing film tells what came after.
    let (si, so) = (cinema::film("fees").unwrap(), cinema::film("end_segwit").unwrap());
    assert!(si.lines.iter().any(|l| l.es.contains("481.824")) && !so.lines.iter().any(|l| l.es.contains("481.824")));
    assert!(so.lines[0].es.contains("acuerdo de Nueva York"));
    assert!(outro.lines.iter().any(|l| l.es.contains("¿Está Bitcoin acabado esta vez?")));
    assert!(outro.lines.iter().any(|l| l.es.contains("BIP-110")) && outro.lines.iter().any(|l| l.es.contains("cuántico")));
    assert!(!intro.lines.iter().any(|l| l.es.contains("BLAKE2b")), "the opening film does not give the ending away");
    // The encyclopedia covers each thread of the chapter, with questions.
    for id in ["subsat", "corework", "bip110", "mara", "quantum", "spam"] {
        let l = hash_atlas::code::LESSONS.iter().find(|l| l.id == id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(l.era, "fees");
        assert!(l.qs.len() >= 2 && l.notes.len() >= 6, "{id}");
    }
    // And the voices of the time appear at their height.
    for id in ["subsat", "sunset", "powchange", "feeshare", "pqfirst"] {
        assert!(VOICES.iter().any(|v| v.id == id && v.url.starts_with("https://")), "{id}");
    }
    // The cards draw.
    let mut g = fresh("lastchapter", "es");
    ready(&mut g);
    g.enter_era(fees, T);
    g.era_card_seen = true;
    for id in ["storm", "twentym", "quantum"] {
        g.ms_review = MILESTONES.iter().position(|m| m.id == id);
        g.ms_phase = 0;
        g.ms_at = T - 3600;
        let out = ui::render(&mut g, 845.0, T, -1);
        assert!(hash_atlas::draw::inspect(&out).is_ok(), "{id}");
    }
}

#[test]
fn the_rigs_page_draws_in_every_era() {
    for e in 0..ERAS.len() {
        for variant in 0..6u64 {
            let mut g = fresh(&format!("rigs{e}_{variant}"), "es");
            ready(&mut g);
            g.enter_era(e, T);
            g.era_card_seen = true;
            // States an old save can bring: any site, any mix of machines.
            g.s.power = [0, 1, POWER.len() - 1, 3, 5, 2][variant as usize].min(POWER.len() - 1);
            if g.s.hw.len() < HARDWARE.len() { g.s.hw.resize(HARDWARE.len(), 0); }
            for i in 0..HARDWARE.len() {
                g.s.hw[i] = if (i as u64 + variant) % 3 == 0 { 0 } else { 1 + variant * 37 * (i as u64 + 1) };
            }
            if variant >= 3 { g.s.research.push("merged".into()); g.s.research.push("auxnodes".into()); g.s.research.push("autodump".into()); g.s.merged_bag = 1.0e7; }
            if variant == 4 { g.join_pool(0, T); }
            g.apply_params();
            g.page = Page::Rigs;
            for (k, now) in [T, T + 500, T + 1000].into_iter().enumerate() {
                g.tick(now);
                g.scroll = k as f32 * 700.0;
                let out = ui::render(&mut g, 845.0, now, -1);
                assert!(hash_atlas::draw::inspect(&out).is_ok(), "era {e} variant {variant}");
            }
        }
    }
}

#[test]
fn a_save_from_when_there_were_more_sites_still_opens_the_rigs_page() {
    let mut g = fresh("oldsite", "es");
    ready(&mut g);
    g.enter_era(era_index("asic").unwrap(), T);
    g.era_card_seen = true;
    // Written when the table of sites had eight entries.
    g.s.power = 7;
    g.page = Page::Rigs;
    let out = ui::render(&mut g, 845.0, T, -1);
    assert!(hash_atlas::draw::inspect(&out).is_ok());
    // Loading such a save brings the site back inside the table.
    let mut old: Save = serde_json::from_str(&g.snapshot(T)).unwrap();
    old.power = 7;
    assert!(g.accept(old));
    assert_eq!(g.s.power, POWER.len() - 1);
}

#[test]
fn every_film_can_be_dragged_back_and_forth_without_breaking() {
    use hash_atlas::cinema;
    let ids: Vec<&str> = cinema::all_films().map(|f| f.id).collect();
    for (n, id) in ids.iter().enumerate() {
        for voice in [true, false] {
            let mut g = fresh(&format!("scrub{n}{voice}"), "es");
            ready(&mut g);
            g.p.voice = voice;
            g.p.muted = !voice;
            let mut now = T;
            cinema::open(&mut g, id, now);
            let total = cinema::total_ms_for(cinema::film(id).unwrap(), g.en());
            let mut vo: i64 = 0;
            for step in 0..400i64 {
                now += 33;
                vo += 33;
                let dx = match step % 40 { 0..=5 => 37.0, 6..=9 => -410.0, 10..=12 => 9999.0, 13 => -99999.0, _ => 0.0 };
                if dx != 0.0 {
                    ui::slide(&mut g, dx, false, now);
                    if step % 3 == 0 {
                        let r = ui::slide(&mut g, 0.0, true, now);
                        if let Some(ms) = r.strip_prefix("vo:seek:").and_then(|v| v.split(':').nth(1)).and_then(|v| v.parse::<i64>().ok()) {
                            assert!((0..=total).contains(&ms), "{id}: seek to {ms} of {total}");
                            vo = ms;
                        }
                    }
                }
                let pos = if voice { [vo, -1, 0, 1_000_000_000][(step % 4) as usize] } else { -1 };
                let out = ui::render(&mut g, 845.0, now, pos);
                assert!(hash_atlas::draw::inspect(&out).is_ok(), "{id} step {step}");
            }
        }
    }
}

#[test]
fn maturing_rewards_are_shown_wherever_the_money_is_missed() {
    let mut g = fresh("matureux", "es");
    ready(&mut g);
    g.enter_era(era_index("genesis").unwrap(), T);
    g.era_card_seen = true;
    g.s.wallet = 0;
    g.s.immature = vec![(3, 50 * 100_000_000), (9, 50 * 100_000_000)];
    // The rule stands: nothing can be bought with coins that are maturing.
    assert!(g.speed_price(2).is_some());
    assert!(!g.buy_speed(2, T), "not even the clock");
    let (total, left, secs) = g.maturity_wait().unwrap();
    assert_eq!(total, 100 * 100_000_000);
    assert!(left > 0 && left <= 103 && secs > 0.0);
    // The goal card says why the goal is stuck.
    assert!(g.goal_maturing(Goal::Speed(2)).unwrap().contains("maduran"));
    g.page = Page::Mine;
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("MADURAN") && t.starts_with('+')), "next to the balance: {texts:?}");
    assert!(texts.iter().any(|t| t.contains("QUE AÚN NO PUEDES GASTAR")));
    // Touching the balance opens the whole story, reward by reward.
    let (x, y) = hit(&g, "mature:open");
    assert_eq!(ui::press(&mut g, x, y, T), "click");
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("GASTABLE YA")) && texts.iter().any(|t| t.contains("#103")), "{texts:?}");
    let (x, y) = hit(&g, "mature:ok");
    ui::press(&mut g, x, y, T);
    assert!(!g.mature_open);
    // With the money in the wallet the warning is gone.
    g.s.wallet = 1_000 * 100_000_000;
    assert!(g.goal_maturing(Goal::Speed(2)).is_none());
}

#[test]
fn opening_voices_goes_straight_to_the_one_that_just_arrived() {
    let mut g = fresh("voicejump", "es");
    ready(&mut g);
    g.enter_era(era_index("halving2").unwrap(), T);
    g.era_card_seen = true;
    g.tick(T + 100);
    assert!(g.s.voices.len() >= 5 && g.s.voice_new);
    let newest = g.s.voices.last().unwrap().clone();
    g.page = Page::More;
    ui::render(&mut g, 845.0, T + 200, -1);
    let (x, y) = hit(&g, "voices");
    ui::press(&mut g, x, y, T + 300);
    assert_eq!(g.page, Page::Voices);
    ui::render(&mut g, 845.0, T + 400, -1);
    assert!(g.scroll > 200.0, "it has moved down to the new one: {}", g.scroll);
    let out = ui::render(&mut g, 845.0, T + 500, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t == "NUEVA"), "{texts:?}");
    assert_eq!(g.voice_mark.as_deref(), Some(newest.as_str()));
    // It moves once: after that the page is the reader's.
    g.scroll = 0.0;
    ui::render(&mut g, 845.0, T + 600, -1);
    assert_eq!(g.scroll, 0.0);
    // Opened again with nothing new, it starts at the top with no mark.
    g.page = Page::More;
    ui::render(&mut g, 845.0, T + 700, -1);
    let (x, y) = hit(&g, "voices");
    ui::press(&mut g, x, y, T + 800);
    assert!(g.voice_mark.is_none());
}

#[test]
fn lightning_has_research_questions_achievements_and_entries() {
    // Three upgrades, each waiting for its day.
    let mut g = fresh("ln", "es");
    ready(&mut g);
    g.enter_era(era_index("segwit").unwrap(), T);
    g.era_card_seen = true;
    let ln = RESEARCH.iter().find(|r| r.id == "lnchannel").unwrap();
    g.s.research.push("segwit".into());
    assert!(!g.research_req_met(ln), "not before the first mainnet release");
    { let (d, tm) = (g.core.difficulty(), g.core.time()); g.core.set_chain(513_600, d, tm); }
    assert!(g.research_req_met(ln));
    for id in ["anchors", "lnpayout"] {
        assert!(RESEARCH.iter().any(|r| r.id == id) && LEARN.iter().any(|(k, _)| *k == id), "{id}");
    }
    // Buying them gives the achievements.
    for id in ["lnchannel", "anchors", "lnpayout"] {
        g.s.research.push(id.into());
    }
    g.check_achievements(T);
    for id in ["preimage", "anchored", "nominimum"] {
        assert!(g.s.achievements.iter().any(|a| a == id), "{id}");
    }
    // Checkpoint questions from SegWit on.
    let n = QUIZ.iter().filter(|q| q.q.es.contains("Lightning")).count();
    assert!(n >= 4, "{n}");
    // The encyclopedia has the real scripts.
    let ch = hash_atlas::code::LESSONS.iter().find(|l| l.id == "lnchannel").unwrap();
    assert!(ch.code.contains("2 <pubkey1> <pubkey2> 2 OP_CHECKMULTISIG") && ch.code.contains("OP_CHECKSEQUENCEVERIFY"));
    let h = hash_atlas::code::LESSONS.iter().find(|l| l.id == "htlc").unwrap();
    assert!(h.code.contains("<RIPEMD160(payment_hash)>") && h.qs.len() >= 3);
    assert!(hash_atlas::code::LESSONS.iter().any(|l| l.id == "lnminer"));
    assert!(VOICES.iter().any(|v| v.id == "lnpizza"));
    // The film the player disliked is gone.
    assert!(hash_atlas::cinema::film("offline").is_none());
}

#[test]
fn extra_films_are_offered_by_the_goals_until_seen() {
    use hash_atlas::cinema;
    let mut g = fresh("extras", "es");
    ready(&mut g);
    // Only three extras are left, each in its chapter.
    for (era, id) in [("pools", "merged"), ("halving2", "headers")] {
        g.enter_era(era_index(era).unwrap(), T);
        g.era_card_seen = true;
        g.page = Page::Mine;
        assert_eq!(cinema::pending_extra(&g).map(|f| f.id), Some(id));
        let out = ui::render(&mut g, 845.0, T, -1);
        let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
        assert!(texts.iter().any(|t| t == "VÍDEO NUEVO"), "{era}: {texts:?}");
        let (x, y) = hit(&g, &format!("film:{id}"));
        assert_eq!(ui::press(&mut g, x, y, T), format!("vo:play:{id}"));
        cinema::press(&mut g, "cine:close", T);
        g.page = Page::Mine;
        assert!(cinema::pending_extra(&g).is_none(), "once watched it is not offered again");
    }
    // The attack film waits for the lab to open, and can be waved away.
    g.enter_era(era_index("segwit").unwrap(), T);
    g.era_card_seen = true;
    g.page = Page::Mine;
    assert!(cinema::pending_extra(&g).is_none());
    g.s.ms_done.push("attack51".into());
    assert_eq!(cinema::pending_extra(&g).map(|f| f.id), Some("attack"));
    ui::render(&mut g, 845.0, T, -1);
    let (x, y) = hit(&g, "filmskip:attack");
    ui::press(&mut g, x, y, T);
    assert!(cinema::pending_extra(&g).is_none());
    // Other chapters have none.
    g.enter_era(era_index("gpu").unwrap(), T);
    assert!(cinema::pending_extra(&g).is_none());
}

#[test]
fn small_controls_answer_a_fingertip_without_taking_taps_from_their_neighbours() {
    use hash_atlas::draw::Hit;
    let hit = |x: f32, y: f32, w: f32, h: f32, id: &str| Hit { x, y, w, h, id: id.into(), label: String::new() };
    // A screen-wide background, a card, and on the card a "Watch" chip next
    // to a small "x" chip, as the film notice on the mining page draws them.
    let hits = vec![
        hit(0.0, 0.0, 390.0, 800.0, "hash"),
        hit(10.0, 100.0, 370.0, 60.0, "goal"),
        hit(286.0, 172.0, 62.0, 22.0, "film"),
        hit(352.0, 172.0, 24.0, 22.0, "skip"),
    ];
    let at = |x: f32, y: f32| ui::hit_index(&hits, x, y).map(|i| hits[i].id.as_str());
    // On a control, nothing changes.
    assert_eq!(at(364.0, 183.0), Some("skip"));
    assert_eq!(at(300.0, 183.0), Some("film"));
    assert_eq!(at(100.0, 130.0), Some("goal"));
    // Just outside a small one, over its own background, it still answers.
    assert_eq!(at(364.0, 200.0), Some("skip"), "below the chip");
    assert_eq!(at(380.0, 183.0), Some("skip"), "right of the chip");
    assert_eq!(at(300.0, 203.0), Some("film"), "below the wide chip");
    assert!(ui::MIN_TOUCH >= 48.0);
    // The gap between two chips goes to the one that needs the margin;
    // the wide chip is wide enough already and keeps exactly its own width.
    assert_eq!(at(347.0, 183.0), Some("film"));
    assert_eq!(at(349.0, 183.0), Some("skip"));
    // Where both margins reach, the nearer one wins.
    assert_eq!(at(349.0, 200.0), Some("skip"));
    assert_eq!(at(330.0, 200.0), Some("film"));
    // A neighbour keeps its own taps: the card just above is not the chip's background.
    assert_eq!(at(364.0, 159.0), Some("goal"));
    // Far from everything small, the background answers as before.
    assert_eq!(at(100.0, 400.0), Some("hash"));
    assert_eq!(at(364.0, 215.0), Some("hash"), "past the fingertip margin");
    // A small control under a full-screen layer drawn later stays unreachable.
    let mut covered = hits.clone();
    covered.push(hit(0.0, 0.0, 390.0, 800.0, "modal:close"));
    assert_eq!(ui::hit_index(&covered, 364.0, 200.0).map(|i| covered[i].id.as_str()), Some("modal:close"));
}

#[test]
fn background_music_follows_its_setting_and_rests_during_films() {
    use hash_atlas::ambience::music;
    let mut g = fresh("music", "es");
    g.page = Page::Mine;
    assert!(g.p.music, "on by default");
    assert!(music(&g) > 0);
    // A film has its own sound.
    g.page = Page::Cinema;
    assert_eq!(music(&g), 0);
    // The switch in Settings turns it off, and it stays off.
    g.page = Page::Settings;
    g.scroll = 0.0;
    ui::render(&mut g, 2400.0, T, -1);
    let (x, y) = hit(&g, "music");
    ui::press(&mut g, x, y, T);
    assert!(!g.p.music);
    g.page = Page::Mine;
    assert_eq!(music(&g), 0);
    let mut g = Game::open(g.dir.to_str().unwrap(), "es", WASM, T).unwrap();
    assert!(!g.p.music, "the setting stays off after reopening");
    // Silencing all sound silences the music too.
    g.p.music = true;
    g.p.muted = true;
    assert_eq!(music(&g), 0);
}

#[test]
fn pools_memorylessness_and_flapduck_quizzes() {
    let pools = era_index("pools").unwrap();
    let qs = quizzes_for(pools);
    assert_eq!(qs.len(), 1, "pools chapter keeps its single static checkpoint question");
    assert_eq!(LUCK_QUIZ.len(), 3, "three unlucky-streak randomness popups");
    for (i, q) in LUCK_QUIZ.iter().enumerate() {
        assert!(q.answer < 3, "luck quiz {i} answer out of range");
        assert!(!q.explain.es.is_empty() && !q.explain.en.is_empty(), "luck quiz {i} missing explanation");
    }
    assert!(LUCK_QUIZ[0].q.es.contains("2 horas") && LUCK_QUIZ[0].options[LUCK_QUIZ[0].answer as usize].es.contains("10 minutos"));
    assert!(LUCK_QUIZ[1].q.es.contains("solitario") && LUCK_QUIZ[1].options[LUCK_QUIZ[1].answer as usize].es.starts_with("No:"));
    assert!(LUCK_QUIZ[2].q.es.contains("5 bloques") && LUCK_QUIZ[2].options[LUCK_QUIZ[2].answer as usize].es.contains("10 minutos"));

    let mut g = fresh("flapduck", "es");
    ready(&mut g);
    g.core.reset(42);
    g.enter_era(pools, T);
    g.era_card_seen = true;
    g.s.ms_done = MILESTONES.iter().map(|m| m.id.to_string()).collect();
    g.s.era_node_ups = 1;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    // In pools, `follow_for(9) = 7.5` caps player share at ~11.8%.
    g.s.hw[3] = 200;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    g.apply_params();
    g.check_achievements(T);
    let research = g.effects().fold(1.0, |m, e| if let Effect::HashMult(x) = e { m * x } else { m });

    // Offline (`quiet = true`) play NEVER triggers or accumulates unlucky streaks.
    let mut now = T;
    for _ in 0..500 {
        now += 1000;
        g.step(20.0, now, true);
    }
    assert!(g.luck_current().is_none() && g.s.luck_done.is_empty(), "offline play must not trigger luck popup");

    // 1) Active solo play (`quiet = false`): triggers ONE popup on >=200% solo miss streak (or >=460% block drought).
    for _ in 0..3_000 {
        now += 1000;
        g.step(10.0, now, false);
        if g.luck_current().is_some() {
            break;
        }
    }
    let (idx1, rev1) = g.luck_current().expect("expected 1st active unlucky-streak popup");
    assert!(!rev1 && g.s.luck_queue.len() == 1, "only 1 question pops up per streak");
    g.last_real = now;
    let out = ui::render(&mut g, 680.0, now, -1);
    assert!(hash_atlas::draw::inspect(&out).is_ok());
    assert!(g.hits.iter().any(|h| h.id == "luck:a:0") && g.hits.iter().any(|h| h.id == "luck:a:2"));
    g.check_achievements(now);
    let base_mult = g.hash_mult();
    assert!(g.luck_answer(LUCK_QUIZ[idx1].answer, now));
    assert!((g.luck_bonus_total() - 0.02).abs() < 1e-12);
    assert!((g.hash_mult() - base_mult - 0.02 * research).abs() < 1e-9);
    g.luck_close(now);
    assert!(g.luck_current().is_none());

    // 2) Move to Chapter 11 (`handover`) and join a Proportional pool: proves triggers continue AFTER Chapter 10
    // and work in Proportional pools (`300%` pool miss streak or `460%` slow block), awarding another +2% (+4% total).
    let handover = era_index("handover").unwrap();
    g.enter_era(handover, now);
    g.era_card_seen = true;
    g.s.ms_done = MILESTONES.iter().map(|m| m.id.to_string()).collect();
    g.s.era_node_ups = 1;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.hw[3] = 2_000;
    g.s.speeds = vec![1, 10];
    g.s.speed = 10;
    assert!(g.join_pool(0, now)); // Proportional scheme
    g.apply_params();
    for _ in 0..4_000 {
        now += 1000;
        g.step(10.0, now, false);
        if g.luck_current().is_some() {
            break;
        }
    }
    let (idx2, _) = g.luck_current().expect("expected 2nd active unlucky-streak popup in later chapter");
    assert_ne!(idx2, idx1);
    g.check_achievements(now);
    let mult_before_2 = g.hash_mult();
    let res2 = g.effects().fold(1.0, |m, e| if let Effect::HashMult(x) = e { m * x } else { m });
    assert!(g.luck_answer(LUCK_QUIZ[idx2].answer, now));
    assert!((g.luck_bonus_total() - 0.04).abs() < 1e-12);
    assert!((g.hash_mult() - mult_before_2 - 0.02 * res2).abs() < 1e-9);
    g.luck_close(now);

    // 3) Join a PPS pool (`410%` slow-block drought): 3rd unlucky streak pops up the final unseen question (+6% total).
    assert!(g.join_pool(1, now)); // PPS scheme
    g.apply_params();
    for _ in 0..4_000 {
        now += 1000;
        g.step(10.0, now, false);
        if g.luck_current().is_some() {
            break;
        }
    }
    let (idx3, _) = g.luck_current().expect("expected 3rd active unlucky-streak popup in PPS pool");
    assert!(idx3 != idx1 && idx3 != idx2);
    g.check_achievements(now);
    let mult_before_3 = g.hash_mult();
    let res3 = g.effects().fold(1.0, |m, e| if let Effect::HashMult(x) = e { m * x } else { m });
    assert!(g.luck_answer(LUCK_QUIZ[idx3].answer, now));
    assert!((g.luck_bonus_total() - 0.06).abs() < 1e-12);
    assert!((g.hash_mult() - mult_before_3 - 0.02 * res3).abs() < 1e-9);
    g.luck_close(now);
    assert_eq!(g.s.luck_done.len(), 3);

    // Seen unlucky-streak questions can be reviewed in More -> Questions.
    g.scroll = 0.0;
    g.last_real = now;
    g.page = Page::Quizzes;
    let out = ui::render(&mut g, 4000.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("PREGUNTAS DE MALA RACHA")), "{texts:?}");
}

#[test]
fn historical_hash_drops_slow_blocks_stretch_retarget_eta_and_lower_difficulty() {
    let taproot = era_index("taproot").unwrap();
    let mut g = fresh("hashdrops", "es");
    ready(&mut g);
    g.enter_era(taproot, T);
    g.era_card_seen = true;
    g.s.hw[7] = 100;
    g.s.speeds = vec![1, 50];
    g.s.speed = 50;
    g.apply_params();

    // Verify all drops lie on retarget boundaries and recover smoothly after `end`.
    for d in HASH_DROPS {
        assert_eq!(d.start % 2016, 0, "{}", d.id);
        assert_eq!(d.end, d.start + 2016, "{}", d.id);
        assert!(d.factor > 0.5 && d.factor < 1.0, "{}", d.id);
    }
    assert!((hash_drop_at(687_455) - 1.0).abs() < 1e-3);
    assert!((hash_drop_at(687_456) - 0.72).abs() < 1e-9);
    assert!(hash_drop_at(689_472 + 2016) > 0.72 && hash_drop_at(689_472 + 2016) < 1.0);

    // Measure baseline right before the record China ban wave 2 drop (block 687,455).
    let base_rate = g.my_rate() + g.others_rate();
    let diff0 = base_rate * MAIN_TARGET_S / hash_atlas::sim::TWO_32;
    let t0 = g.core.time();
    g.core.set_chain(687_455, diff0, t0);
    g.apply_params();
    let others_before = g.others_rate();
    let eta_before = g.retarget_eta_sim();

    // Immediately after retarget at 687,456, miners shut off rigs (-28% hash).
    g.core.set_chain(687_456, diff0, t0);
    g.apply_params();
    let others_after = g.others_rate();
    let eta_after = g.retarget_eta_sim();
    assert!((g.hash_drop_mult() - 0.72).abs() < 1e-9);
    assert!((others_after / others_before - 0.72).abs() < 0.02, "{others_after} / {others_before}");
    assert!(eta_after > eta_before * 1.25 && eta_after > 18.0 * 86_400.0, "before={eta_before} after={eta_after}");

    // Slower blocks pack more waiting transactions/fees per block while keeping
    // network fees per simulated second invariant for the epoch.
    let block_s_drop = eta_after / 2016.0;
    let base_fee = g.base_fee_btc();
    let fee_drop = g.fee_btc_now();
    assert!(base_fee > 0.0);
    assert!((g.fee_pace_mult() - block_s_drop / MAIN_TARGET_S).abs() < 1e-9);
    assert!(fee_drop > base_fee * 1.35, "base={base_fee} drop={fee_drop}");
    assert!((g.core.param(sim::P_FEE_MEAN) - fee_drop * 1e8).abs() < 1e-3, "P_FEE_MEAN must use freshly flushed network rate");
    let fee_per_sec_base = base_fee / MAIN_TARGET_S;
    let fee_per_sec_drop = fee_drop / block_s_drop;
    assert!(((fee_per_sec_drop - fee_per_sec_base) / fee_per_sec_base).abs() < 1e-9, "base/s={fee_per_sec_base} drop/s={fee_per_sec_drop}");

    // The Mine screen shows the stretched retarget ETA.
    g.page = Page::Mine;
    let out = ui::render(&mut g, 845.0, T, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("Reajuste en")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("días") && t.contains("blq")), "{texts:?}");

    // Advance through the full 2,016-block window to 689,472.
    let mut now = T;
    for _ in 0..2_000 {
        if g.core.height() >= 689_472 {
            break;
        }
        now += 1000;
        g.step(100.0, now, true);
    }
    assert!(g.core.height() >= 689_472, "height={}", g.core.height());
    assert!(g.s.drops_seen.iter().any(|x| x == "china2"), "{:?}", g.s.drops_seen);
    assert!(g.core.difficulty() < diff0 * 0.9, "diff {} should have dropped below {}", g.core.difficulty(), diff0);
    // Once difficulty retargets downward to match the lower hash rate, block pace
    // and per-block fee multiplier return close to 10-minute normal (~1.0).
    assert!((g.fee_pace_mult() - 1.0).abs() < 0.08, "pace after retarget={}", g.fee_pace_mult());
    assert!(g.s.ms_queue.iter().any(|x| x == "chinaban") || g.s.ms_done.iter().any(|x| x == "chinaban"));

    // Both Pizza-style difficulty-drop popups can be re-read in Timeline and Questions.
    for id in ["capitulation2011", "chinaban"] {
        if !g.s.ms_done.iter().any(|x| x == id) {
            g.s.ms_done.push(id.to_string());
        }
    }
    g.s.ms_queue.clear();
    g.ms_review = None;
    g.scroll = 0.0;
    g.last_real = now;
    g.page = Page::Era;
    let out = ui::render(&mut g, 4000.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("2011")), "missing capitulation2011 in timeline");
    assert!(texts.iter().any(|t| t.contains("27,94")), "missing chinaban in timeline");

    g.scroll = 0.0;
    g.last_real = now;
    g.page = Page::Quizzes;
    let out = ui::render(&mut g, 4000.0, now, -1);
    let (_, texts) = hash_atlas::draw::inspect(&out).unwrap();
    assert!(texts.iter().any(|t| t.contains("2011")), "missing capitulation2011 in quizzes");
    assert!(texts.iter().any(|t| t.contains("27,94")), "missing chinaban in quizzes");
}
