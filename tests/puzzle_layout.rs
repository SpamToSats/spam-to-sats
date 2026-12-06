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
