use hash_atlas::{data::*, draw, game::{Game, Page}, ui};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

fn fresh(name: &str, lang: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("spam-responsive-{}-{name}-{lang}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.era_card_seen = true;
    g.p.reduced = true;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g
}

fn tap(g: &mut Game, id: &str, now: i64) -> String {
    let hit = g.hits.iter().rev().find(|h| h.id == id).unwrap_or_else(|| panic!("missing {id}"));
    ui::press(g, hit.x + hit.w / 2.0, hit.y + hit.h / 2.0, now)
}

#[test]
fn resizing_preserves_actions_and_the_scrolled_page() {
    let mut g = fresh("resize", "en");
    for (w, h) in [(390.0, 680.0), (800.0, 430.0), (800.0, 768.0), (390.0, 844.0)] {
        g.page = Page::Mine;
        draw::inspect(&ui::render_viewport(&mut g, w, h, T, -1)).unwrap();
        let before = g.s.manual_hashes;
        let hash = g.hits.iter().find(|hit| hit.id == "hash" && hit.w < 390.0).unwrap();
        let (x, y) = (hash.x + hash.w / 2.0, hash.y + hash.h / 2.0);
        ui::press(&mut g, x, y, T + 1);
        assert_eq!(g.s.manual_hashes, before + 1);
        tap(&mut g, "tab:more", T + 2);
        draw::inspect(&ui::render_viewport(&mut g, w, h, T + 3, -1)).unwrap();
        assert_eq!(g.page, Page::More);
        if w > 390.0 {
            assert!(g.hits.iter().filter(|hit| hit.id == "settings").all(|hit| hit.x >= 410.0));
            assert!(!g.hits.iter().any(|hit| hit.id == "hash"));
        }
        ui::drag(&mut g, -1000.0);
        ui::render_viewport(&mut g, w, h, T + 4, -1);
        tap(&mut g, "settings", T + 5);
        assert_eq!(g.page, Page::Settings);
    }
}

#[test]
fn centered_modal_captures_both_columns_and_its_controls_work() {
    for lang in ["en", "es"] {
        let mut g = fresh("modal", lang);
        for h in [430.0, 600.0, 980.0] {
            g.era_card_seen = false;
            draw::inspect(&ui::render_viewport(&mut g, 800.0, h, T, -1)).unwrap();
            assert!(!g.hits.iter().any(|hit| hit.id == "hash" || hit.id.starts_with("tab:")));
            assert!(g.hits.iter().all(|hit| hit.x >= 0.0 && hit.x + hit.w <= 800.0 && hit.y >= 0.0 && hit.y + hit.h <= h));
            let before = g.s.manual_hashes;
            ui::press(&mut g, 20.0, 220.0, T + 1);
            ui::press(&mut g, 780.0, 220.0, T + 1);
            assert_eq!(g.s.manual_hashes, before);
            ui::drag(&mut g, -1000.0);
            ui::render_viewport(&mut g, 800.0, h, T + 1, -1);
            tap(&mut g, "era_card_ok", T + 2);
            assert!(g.era_card_seen);
            #[cfg(not(feature = "no_donations"))]
            {
                g.donate_open = true;
                ui::render_viewport(&mut g, 800.0, h, T + 3, -1);
                assert!(g.hits.iter().all(|hit| hit.id.starts_with("donate:")));
                assert!(g.hits.iter().all(|hit| hit.y >= 0.0 && hit.y + hit.h <= h));
                ui::drag(&mut g, -1000.0);
                ui::render_viewport(&mut g, 800.0, h, T + 3, -1);
                assert_eq!(tap(&mut g, "donate:copy", T + 4), format!("copy:{DONATION_BTC}"));
                ui::drag(&mut g, -1000.0);
                ui::render_viewport(&mut g, 800.0, h, T + 4, -1);
                tap(&mut g, "donate:ok", T + 5);
                assert!(!g.donate_open);
            }
        }
    }
}
