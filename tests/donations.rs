use hash_atlas::{data::DONATION_BTC, draw::{self, Scene}, game::{Game, Page}, ui, ui_pages};
#[cfg(not(feature = "no_donations"))]
use hash_atlas::donation_qr;

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

#[test]
#[cfg(not(feature = "no_donations"))]
fn donations_show_the_same_address_in_qr_copy_and_wallet_on_small_screens() {
    assert_eq!(donation_qr::ADDRESS, DONATION_BTC, "regenerate the QR after changing the address");
    assert!(!DONATION_BTC.is_empty());
    for lang in ["es", "en"] {
        let dir = std::env::temp_dir().join(format!("atlas-donations-{}-{lang}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
        g.page = Page::More;
        g.era_card_seen = true;
        g.away = None;
        let mut scene = Scene::new();
        ui_pages::more(&mut g, &mut scene, T);
        assert!(scene.hits.iter().any(|hit| hit.id == "donate"));
        assert!(scene.hits.iter().any(|hit| hit.id == "url:https://github.com/SpamToSats/spam-to-sats"));
        for h in [680.0, 844.0, 980.0] {
            g.donate_open = true;
            let bytes = ui::render(&mut g, h, T, -1);
            draw::inspect(&bytes).unwrap();
            for (id, expected) in [
                ("donate:copy", format!("copy:{DONATION_BTC}")),
                ("donate:pay", format!("url:bitcoin:{DONATION_BTC}")),
                ("donate:ok", "click".to_string()),
            ] {
                let hit = g.hits.iter().find(|hit| hit.id == id).expect("donation control is present").clone();
                assert!(hit.y >= 0.0 && hit.y + hit.h <= h, "{lang} {id} is outside {h}");
                assert_eq!(ui::press(&mut g, hit.x + hit.w / 2.0, hit.y + hit.h / 2.0, T), expected);
            }
            assert!(!g.donate_open);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
#[cfg(feature = "no_donations")]
fn store_builds_have_no_donation_entry_modal_or_payment_actions() {
    assert!(DONATION_BTC.is_empty());
    for lang in ["es", "en"] {
        let dir = std::env::temp_dir().join(format!("atlas-no-donations-{}-{lang}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
        g.page = Page::More;
        g.era_card_seen = true;
        g.away = None;
        let mut scene = Scene::new();
        ui_pages::more(&mut g, &mut scene, T);
        assert!(scene.hits.iter().any(|hit| hit.id == "settings"));
        assert!(!scene.hits.iter().any(|hit| hit.id.starts_with("donate")));
        assert!(scene.hits.iter().any(|hit| hit.id == "url:https://github.com/SpamToSats/spam-to-sats"));
        assert!(scene.hits.iter().any(|hit| hit.id == "url:https://spamtosats.com"));
        assert!(scene.hits.iter().any(|hit| hit.id == "url:https://github.com/SpamToSats/spam-to-sats/blob/main/PRIVACY.md"));
        g.donate_open = true;
        let bytes = ui::render(&mut g, 680.0, T, -1);
        draw::inspect(&bytes).unwrap();
        assert!(!g.hits.iter().any(|hit| hit.id.starts_with("donate")));
        g.donate_open = false;
        for id in ["donate", "donate:copy", "donate:pay"] {
            g.hits = vec![draw::Hit { x: 0.0, y: 0.0, w: 20.0, h: 20.0, id: id.into(), label: String::new() }];
            assert_eq!(ui::press(&mut g, 10.0, 10.0, T), "");
            assert!(!g.donate_open);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
