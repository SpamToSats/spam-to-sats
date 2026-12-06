use hash_atlas::{draw, game::{Game, Page}, ui, ui_pages};

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const T: i64 = 1_800_000_000_000;

fn fresh(name: &str, lang: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("sts-catchup-ui-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.enter_era(19, T);
    g.s.speed = 100;
    g.s.speeds.push(100);
    g.p.offline_ticks = 10000;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.era_card_seen = true;
    g
}

#[test]
fn catchup_screen_fits_both_languages_and_captures_every_input_path() {
    for lang in ["en", "es"] {
        let mut g = fresh(lang, lang);
        g.page = Page::Settings;
        g.scroll = 50.0;
        g.max_scroll = 100.0;
        g.queue_away(3600.0, T);
        for (w, h) in [(390.0, 680.0), (780.0, 320.0), (1200.0, 800.0), (390.0, 240.0)] {
            let bytes = ui::render_viewport(&mut g, w, h, T, 0);
            let (_, text) = draw::inspect(&bytes).unwrap();
            assert!(text.iter().any(|s| s.contains(if lang == "en" { "Simulating" } else { "Simulando" })));
            assert!(text.iter().any(|s| s.contains('%')));
            assert_eq!(g.hits.len(), 1, "no underlying controls during catch-up");
            let hit = g.hits[0].clone();
            assert_eq!(hit.id, "catchup_boost");
            assert!(hit.x >= 0.0 && hit.y >= 0.0 && hit.x + hit.w <= w && hit.y + hit.h <= h);
            assert!(!ui::immediate(&g));
            assert!(!ui::begin_slide(&mut g, 20.0, 20.0));
            assert_eq!(ui::slide(&mut g, 100.0, true, T), "");
            ui::drag(&mut g, 30.0);
            assert_eq!(g.scroll, 50.0);
            assert!(ui::back(&mut g, T).0);
            assert_eq!(g.page, Page::Settings);
            let before = g.catchup_ticks();
            assert_eq!(ui::press(&mut g, hit.x + hit.w / 2.0, hit.y + hit.h / 2.0, T), "click");
            assert!(g.catchup_ticks() <= (before + 1) / 2);
            assert_eq!(g.p.offline_ticks, 10000, "the temporary button does not change preferences");
        }
    }
}

#[test]
fn completing_catchup_during_a_click_cannot_trigger_a_stale_control() {
    let mut g = fresh("stale", "en");
    g.page = Page::Settings;
    g.queue_away(0.01, T);
    ui::render(&mut g, 680.0, T, 0); // First tick paints before doing work.
    let hit = g.hits[0].clone();
    assert_eq!(ui::press(&mut g, hit.x + 1.0, hit.y + 1.0, T), "");
    assert!(!g.catchup_active());
    assert_eq!(g.page, Page::Settings);
    assert_eq!(g.p.offline_ticks, 10000);
}

#[test]
fn simulation_and_ui_settings_cycle_and_persist_independently() {
    let mut g = fresh("settings", "en");
    g.page = Page::Settings;
    g.p.offline_ticks = 100;
    g.p.ui_interval_ms = 16;
    for (id, expected) in [("offline_ticks", 500), ("offline_ticks", 2000), ("offline_ticks", 10000), ("offline_ticks", 20000), ("offline_ticks", 100), ("ui_interval", 33), ("ui_interval", 50), ("ui_interval", 100), ("ui_interval", 250), ("ui_interval", 16)] {
        let mut s = draw::Scene::new();
        ui_pages::settings(&mut g, &mut s, T);
        let (_, hits) = s.finish();
        g.hits = hits;
        let hit = g.hits.iter().find(|h| h.id == id).unwrap().clone();
        assert_eq!(ui::press(&mut g, hit.x + 2.0, hit.y + 2.0, T), if id == "ui_interval" { "settings" } else { "click" });
        let saved = std::fs::read(g.dir.join("prefs.json")).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(json[if id == "ui_interval" { "ui_interval_ms" } else { "offline_ticks" }], expected);
        if id == "offline_ticks" { assert_eq!(g.p.ui_interval_ms, 16); }
        else { assert_eq!(g.p.offline_ticks, 100); }
    }
}
