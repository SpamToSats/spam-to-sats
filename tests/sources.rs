use hash_atlas::data::ERAS;
use hash_atlas::game::Game;
use hash_atlas::ui_sources::{doc_kind, host};

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const T: i64 = 1_800_000_000_000;

#[test]
fn every_era_has_sources_with_a_readable_site() {
    for e in ERAS.iter() {
        assert!(!e.sources.is_empty(), "{} has no sources", e.id);
        for (label, url) in e.sources.iter() {
            assert!(!label.is_empty() && host(url).contains('.'), "{url}");
            assert!(!doc_kind(url, false).0.is_empty());
        }
    }
    assert_eq!(host("https://www.metzdowd.com/pipermail/x.html"), "metzdowd.com");
    assert_eq!(doc_kind("https://bitcoin.org/bitcoin.pdf", true).0, "PDF");
}

#[test]
fn sliding_turns_one_page_and_stops_at_the_ends() {
    let d = std::env::temp_dir().join(format!("atlas2-test-{}-sources", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut g = Game::open(d.to_str().unwrap(), "es", WASM, T).unwrap();
    g.s.era = 3;
    g.src_open(3);
    // A short slide springs back.
    g.src_slide(-40.0, false);
    assert!(!g.src_slide(0.0, true));
    assert_eq!(g.src_view, 3);
    // A long one to the right goes to the previous era.
    g.src_slide(200.0, false);
    assert!(g.src_slide(0.0, true));
    assert_eq!(g.src_view, 2);
    // Nothing beyond the era the campaign has reached.
    g.src_open(3);
    g.src_slide(-300.0, false);
    assert!(!g.src_slide(0.0, true));
    assert_eq!(g.src_view, 3);
}
