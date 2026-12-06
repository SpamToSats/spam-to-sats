//! Required answers and controls must remain reachable at the smallest supported layouts.
use hash_atlas::{attack, cinema, data::*, draw::Hit, game::*, ui};
use std::collections::HashSet;

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const VIEWS: &[(f32, f32)] = &[
    (390.0, 680.0),
    (390.0, 760.0),
    (390.0, 980.0),
    (800.0, 430.0),
    (800.0, 600.0),
    (800.0, 980.0),
];

fn fresh(name: &str, lang: &str) -> Game {
    let dir =
        std::env::temp_dir().join(format!("spam-puzzles-{}-{name}-{lang}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.p.reduced = true;
    g.p.seen = cinema::FILMS
        .iter()
        .chain(cinema::OUTROS.iter())
        .map(|f| f.id.to_string())
        .collect();
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    ready(&mut g);
    g
}
fn ready(g: &mut Game) {
    g.page = Page::Mine;
    g.era_card_seen = true;
    g.away = None;
    g.fx.clear();
    g.last_real = T;
}
fn unobscured(g: &Game, b: &Hit, w: f32, h: f32, modal: bool) -> bool {
    let (top, bottom) = if modal {
        (0.0, h)
    } else {
        (ui::HEADER_H, h - ui::NAV_H)
    };
    b.w > 0.0
        && b.h > 0.0
        && b.x >= 0.0
        && b.x + b.w <= w + 0.1
        && b.y >= top - 0.1
        && b.y + b.h <= bottom + 0.1
        && g.hits
            .iter()
            .rev()
            .find(|a| a.has(b.x + b.w / 2.0, b.y + b.h / 2.0))
            .map(|a| a.id.as_str())
            == Some(b.id.as_str())
}
fn control(g: &Game, id: &str, w: f32, h: f32, modal: bool) -> (f32, f32) {
    let b = g
        .hits
        .iter()
        .find(|b| b.id == id && unobscured(g, b, w, h, modal))
        .unwrap_or_else(|| {
            panic!(
                "{} {w}x{h}: missing/covered {id}; hits {:?}",
                g.era().id,
                g.hits
            )
        });
    (b.x + b.w / 2.0, b.y + b.h / 2.0)
}
fn modal_control(g: &mut Game, id: &str, w: f32, h: f32) -> (f32, f32) {
    g.overlay_scroll = 0.0;
    loop {
        ui::render_viewport(g, w, h, T, -1);
        // A clipped sliver is not a usable answer; scroll until its body is visible.
        if let Some(b) = g
            .hits
            .iter()
            .find(|b| b.id == id && b.h >= 30.0 && unobscured(g, b, w, h, true))
        {
            return (b.x + b.w / 2.0, b.y + b.h / 2.0);
        }
        assert!(
            g.overlay_scroll < g.overlay_max_scroll,
            "{} {w}x{h}: inaccessible modal control {id}",
            g.era().id
        );
        ui::drag(g, -24.0);
    }
}
fn scroll_controls(g: &mut Game, w: f32, h: f32) -> HashSet<String> {
    g.scroll = 0.0;
    let mut found = HashSet::new();
    loop {
        ui::render_viewport(g, w, h, T, -1);
        found.extend(
            g.hits
                .iter()
                .filter(|b| unobscured(g, b, w, h, false))
                .map(|b| b.id.clone()),
        );
        if g.scroll >= g.max_scroll {
            break;
        }
        g.scroll = (g.scroll + 24.0).min(g.max_scroll);
    }
    found
}

#[test]
fn replay_filter_always_shows_all_answers_and_accepts_the_correct_one() {
    for lang in ["en", "es"] {
        for &(w, h) in VIEWS {
            for visiting in [false, true] {
                let mut g = fresh("replay", lang);
                g.s.mail_easy = 2;
                g.s.emails_total = 2;
                assert!(g.buy_research("stamper", T));
                g.s.visiting = visiting;
                for wrong in [0, 1] {
                    ui::render_viewport(&mut g, w, h, T, -1);
                    for i in 0..3 {
                        let id = format!("replay:{i}");
                        control(&g, &id, w, h, false);
                        let hit = g.hits.iter().find(|b| b.id == id).unwrap();
                        assert!(
                            hit.h >= 30.0,
                            "{lang} {w}x{h} visiting={visiting}: {id} too small ({})",
                            hit.h
                        );
                    }
                    let (x, y) = control(&g, &format!("replay:{wrong}"), w, h, false);
                    ui::press(&mut g, x, y, T);
                    assert!(!g.s.replay_done);
                }
                ui::render_viewport(&mut g, w, h, T, -1);
                let (x, y) = control(&g, "replay:2", w, h, false);
                ui::press(&mut g, x, y, T);
                assert!(g.s.replay_done);
            }
        }
    }
}

#[test]
fn every_tempo_interval_is_visible_and_selectable() {
    for lang in ["en", "es"] {
        let mut g = fresh("tempo", lang);
        g.enter_era(era_index("tempo").unwrap(), T);
        ready(&mut g);
        for &(w, h) in VIEWS {
            for i in 0..TEMPO_INTERVALS.len() {
                ui::render_viewport(&mut g, w, h, T, -1);
                let (x, y) = control(&g, &format!("tempo:{i}"), w, h, false);
                assert_eq!(ui::press(&mut g, x, y, T), "click");
                assert_eq!(g.s.tempo_pick as usize, i);
            }
        }
    }
}

#[test]
fn chain_payment_can_be_reversed_at_every_size() {
    for lang in ["en", "es"] {
        let mut g = fresh("chain", lang);
        g.enter_era(era_index("chain").unwrap(), T);
        ready(&mut g);
        for _ in 0..50_000 {
            if g.chain_valid() >= 6 {
                break;
            }
            g.tap(195.0, 600.0, T);
        }
        assert!(g.can_tamper());
        g.fx.clear();
        for &(w, h) in VIEWS {
            ui::render_viewport(&mut g, w, h, T, -1);
            control(&g, "tamper", w, h, false);
        }
    }
}

#[test]
fn every_milestone_retains_all_three_answers() {
    for lang in ["en", "es"] {
        let mut g = fresh("milestones", lang);
        for (idx, m) in MILESTONES.iter().enumerate() {
            g.ms_review = Some(idx);
            g.ms_phase = 1;
            for &(w, h) in VIEWS {
                for i in 0..m.options.len() {
                    modal_control(&mut g, &format!("ms:a:{i}"), w, h);
                }
            }
        }
    }
}

#[test]
fn checkpoint_answers_in_every_chapter_can_be_reached_by_scrolling() {
    for lang in ["en", "es"] {
        let mut g = fresh("checkpoints", lang);
        for era in 0..ERAS.len() {
            g.enter_era(era, T);
            ready(&mut g);
            g.page = Page::Goals;
            g.s.ms_queue.clear();
            for &(w, h) in VIEWS {
                let ids = scroll_controls(&mut g, w, h);
                for (qn, q) in quizzes_for(era).iter().enumerate() {
                    for i in 0..q.options.len() {
                        let id = format!("quiz:{qn}:{i}");
                        assert!(ids.contains(&id), "{} {lang} {w}x{h}: {id}", ERAS[era].id);
                    }
                }
            }
        }
    }
}

#[test]
fn overflow_controls_remain_available_in_each_phase() {
    for lang in ["en", "es"] {
        let mut g = fresh("overflow", lang);
        g.enter_era(era_index("overflow").unwrap(), T);
        ready(&mut g);
        for &(w, h) in VIEWS {
            g.exploit.phase = 0;
            g.exploit.level = 2;
            modal_control(&mut g, "exploit:down", w, h);
            modal_control(&mut g, "exploit:up", w, h);
            g.exploit.level = 3;
            modal_control(&mut g, "exploit:send", w, h);
            g.exploit.phase = 1;
            modal_control(&mut g, "exploit:next", w, h);
            g.exploit.phase = 2;
            modal_control(&mut g, "exploit:done", w, h);
        }
    }
}

#[test]
fn attack_lab_choices_and_exit_controls_can_be_reached() {
    for lang in ["en", "es"] {
        let mut g = fresh("attack", lang);
        g.enter_era(ERAS.len() - 1, T);
        ready(&mut g);
        g.page = Page::Attack;
        g.s.wallet = u64::MAX / 4;
        g.s.hw[6] = 100;
        for &(w, h) in VIEWS {
            g.attack.phase = attack::Phase::Setup;
            let ids = scroll_controls(&mut g, w, h);
            for i in 0..attack::REDIRECT.len() {
                assert!(ids.contains(&format!("atk:f:{i}")));
            }
            for id in ["atk:hashrate", "atk:less", "atk:more"] {
                assert!(ids.contains(id), "{lang} {w}x{h}: {id}");
            }
            g.scroll = 0.0;
            let slider = loop {
                ui::render_viewport(&mut g, w, h, T, -1);
                if let Some(hit) = g.hits.iter().find(|b| b.id == "atk:hashrate" && unobscured(&g, b, w, h, false)) {
                    break hit.clone();
                }
                assert!(g.scroll < g.max_scroll);
                g.scroll = (g.scroll + 24.0).min(g.max_scroll);
            };
            let y = slider.y + slider.h / 2.0;
            assert!(ui::begin_slide(&mut g, slider.x + slider.w * 0.25, y));
            assert!((attack::slider_position(g.attack.f) - 0.25).abs() < 1e-6);
            let scroll = g.scroll;
            ui::slide(&mut g, slider.w * 0.5, false, T);
            assert!((attack::slider_position(g.attack.f) - 0.75).abs() < 1e-6);
            assert_eq!(g.scroll, scroll);
            ui::slide(&mut g, 0.0, true, T);
            assert_eq!(g.attack.slider_width, None);
            ui::slide(&mut g, slider.w, true, T);
            assert!((attack::slider_position(g.attack.f) - 0.75).abs() < 1e-6, "outside slider: no change");
            ui::press(&mut g, slider.x + slider.w * 0.2, y, T);
            assert!((attack::slider_position(g.attack.f) - 0.2).abs() < 1e-6);
            for i in 0..attack::DEPOSITS.len() {
                assert!(ids.contains(&format!("atk:go:{i}")));
            }
            g.attack.phase = attack::Phase::Running;
            g.attack.need = 6;
            g.attack.secret = 8;
            g.attack.public = 7;
            g.attack.credited = true;
            let ids = scroll_controls(&mut g, w, h);
            for id in ["atk:tap", "atk:publish", "atk:abort"] {
                assert!(ids.contains(id), "{lang} {w}x{h}: {id}");
            }
            for phase in [attack::Phase::Won, attack::Phase::Lost] {
                g.attack.phase = phase;
                let ids = scroll_controls(&mut g, w, h);
                assert!(ids.contains("atk:again"));
            }
        }
    }
}

fn sats_fixture(name: &str, lang: &str) -> Game {
    let mut g = fresh(name, lang);
    g.enter_era(era_index("halving4").unwrap(), T);
    ready(&mut g);
    g.page = Page::Rigs;
    g.s.ms_queue.clear();
    g.s.research = vec!["sathunt".into(), "exotics".into(), "autodump".into()];
    let (difficulty, time) = (g.core.difficulty(), g.core.time());
    g.core.set_chain(850_000, difficulty, time);
    g.s.sat_ready = [1, 2, 3, 4, 5, 6];
    g.s.sat_ready_value = [10_000, 20_000, 30_000, 40_000, 50_000, 60_000];
    g
}

fn scrolled_control(g: &mut Game, id: &str, w: f32, h: f32) -> (f32, f32) {
    g.scroll = 0.0;
    loop {
        ui::render_viewport(g, w, h, T, -1);
        if let Some(b) = g.hits.iter().find(|b| {
            b.id == id && b.h >= 30.0 && unobscured(g, b, w, h, false)
        }) {
            return (b.x + b.w / 2.0, b.y + b.h / 2.0);
        }
        assert!(g.scroll < g.max_scroll, "{w}x{h}: inaccessible control {id}");
        g.scroll = (g.scroll + 24.0).min(g.max_scroll);
    }
}

#[test]
fn sats_sale_and_auto_controls_reach_only_the_selected_category_at_every_size() {
    for lang in ["en", "es"] {
        for &(w, h) in VIEWS {
            let mut g = sats_fixture("sats-controls", lang);
            let counts = g.s.sat_ready;
            let values = g.s.sat_ready_value;
            let ids = scroll_controls(&mut g, w, h);
            for i in 0..counts.len() {
                for action in ["sell", "auto"] {
                    assert!(ids.contains(&format!("sats:{action}:{i}")), "{lang} {w}x{h}: {action}:{i}");
                }
                let sell_id = format!("sats:sell:{i}");
                let auto_id = format!("sats:auto:{i}");
                let (x, y) = scrolled_control(&mut g, &sell_id, w, h);
                let wallet = g.s.wallet;
                assert_eq!(ui::press(&mut g, x, y, T), "buy");
                let mut remaining_counts = counts;
                let mut remaining_values = values;
                remaining_counts[i] = 0;
                remaining_values[i] = 0;
                assert_eq!(g.s.sat_ready, remaining_counts);
                assert_eq!(g.s.sat_ready_value, remaining_values);
                assert_eq!(g.s.wallet, wallet + values[i]);

                // Disabled Scene buttons retain their hit region; the action must deny resale.
                ui::render_viewport(&mut g, w, h, T, -1);
                let (x, y) = control(&g, &sell_id, w, h, false);
                assert_eq!(ui::press(&mut g, x, y, T), "deny");
                assert_eq!(g.s.wallet, wallet + values[i]);

                g.s.sat_ready = counts;
                g.s.sat_ready_value = values;
                ui::render_viewport(&mut g, w, h, T, -1);
                let (x, y) = control(&g, &auto_id, w, h, false);
                assert_eq!(ui::press(&mut g, x, y, T), "click");
                let mut automatic = [false; 6];
                automatic[i] = true;
                assert_eq!(g.s.sat_auto, automatic);
                assert_eq!(g.s.sat_ready, remaining_counts);
                assert_eq!(g.s.sat_ready_value, remaining_values);
                assert_eq!(g.s.wallet, wallet + 2 * values[i]);

                let resumed = Game::open(g.dir.to_str().unwrap(), lang, WASM, T).unwrap();
                assert_eq!(resumed.s.sat_auto, automatic, "the UI action must save its choice");
                assert_eq!(resumed.s.sat_ready, remaining_counts);
                assert_eq!(resumed.s.sat_ready_value, remaining_values);

                ui::render_viewport(&mut g, w, h, T, -1);
                let (x, y) = control(&g, &auto_id, w, h, false);
                assert_eq!(ui::press(&mut g, x, y, T), "click");
                assert_eq!(g.s.sat_auto, [false; 6]);
                assert_eq!(g.s.wallet, wallet + 2 * values[i]);
                g.s.sat_ready = counts;
                g.s.sat_ready_value = values;
            }
            let resumed = Game::open(g.dir.to_str().unwrap(), lang, WASM, T).unwrap();
            assert_eq!(resumed.s.sat_auto, [false; 6], "turning Auto off must also persist");
        }
    }
}

#[test]
fn disabled_sats_controls_do_not_sell_or_enable_auto_without_research() {
    for lang in ["en", "es"] {
        for &(w, h) in VIEWS {
            let mut g = sats_fixture("sats-disabled", lang);
            g.s.research.retain(|r| r != "autodump");
            g.s.sat_ready = [0; 6];
            g.s.sat_ready_value = [0; 6];
            let wallet = g.s.wallet;
            for i in 0..6 {
                let (x, y) = scrolled_control(&mut g, &format!("sats:sell:{i}"), w, h);
                assert_eq!(ui::press(&mut g, x, y, T), "deny");
                let (x, y) = control(&g, &format!("sats:auto:{i}"), w, h, false);
                assert_eq!(ui::press(&mut g, x, y, T), "deny");
                assert_eq!(g.s.wallet, wallet);
                assert_eq!(g.s.sat_ready, [0; 6]);
                assert_eq!(g.s.sat_ready_value, [0; 6]);
                assert_eq!(g.s.sat_auto, [false; 6]);
            }
        }
    }
}
