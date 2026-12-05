use hash_atlas::{data::*, draw::Scene, game::*, ui, ui_pages};

const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");
const T: i64 = 1_800_000_000_000;

fn pools(name: &str, lang: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("atlas-research-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.enter_era(era_index("pools").unwrap(), T);
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g
}

fn press_research(g: &mut Game, id: &str) -> String {
    g.page = Page::Research;
    g.era_card_seen = true;
    g.away = None;
    let mut scene = Scene::new();
    ui_pages::research(g, &mut scene, T);
    let button = scene.hits.iter().find(|h| h.id == format!("research:{id}")).expect("research is offered");
    g.scroll = (button.y - 350.0).max(0.0);
    ui::render(g, 844.0, T, -1);
    let button = g.hits.iter().find(|h| h.id == format!("research:{id}")).expect("button is reachable by scrolling");
    ui::press(g, button.x + button.w / 2.0, button.y + button.h / 2.0, T)
}

#[test]
fn a_saved_pools_campaign_can_buy_missed_linux_from_the_notebook() {
    for lang in ["es", "en"] {
        let mut g = pools(lang, lang);
        g.s.research = RESEARCH.iter().filter(|r| r.era <= g.s.era && r.id != "linux").map(|r| r.id.to_owned()).collect();
        let linux = RESEARCH.iter().find(|r| r.id == "linux").unwrap();
        let cost = g.research_cost(linux);
        g.s.wallet = cost - 1;
        assert!(g.save(T));
        let mut g = Game::open(g.dir.to_str().unwrap(), lang, WASM, T).unwrap();

        assert!(!ui_pages::research_ready(&mut g));
        assert_ne!(press_research(&mut g, "linux"), "buy");
        assert!(!g.has("linux"));
        g.s.wallet = cost;
        assert!(ui_pages::research_ready(&mut g));
        assert_eq!(press_research(&mut g, "linux"), "buy");
        assert_eq!(g.s.wallet, 0);
        assert!(g.goal_done(Goal::Research("linux")));
        assert!(!ui_pages::research_ready(&mut g));

        let mut scene = Scene::new();
        ui_pages::research(&mut g, &mut scene, T);
        assert!(!scene.hits.iter().any(|h| h.id == "research:linux"), "an owned upgrade cannot be bought again");
        assert!(g.save(T));
        let back = Game::open(g.dir.to_str().unwrap(), lang, WASM, T).unwrap();
        assert!(back.has("linux"));
        assert!(!back.s.dev_used);
    }
}

#[test]
fn past_research_keeps_dependencies_and_future_projects_stay_hidden() {
    let mut g = pools("dependencies", "es");
    g.s.wallet = 1_000_000 * 100_000_000;
    let mut scene = Scene::new();
    ui_pages::research(&mut g, &mut scene, T);
    for r in RESEARCH {
        let offered = scene.hits.iter().any(|h| h.id == format!("research:{}", r.id));
        assert_eq!(offered, r.era <= g.s.era, "{}", r.id);
    }
    assert_ne!(press_research(&mut g, "watchdog"), "buy", "the older dependency is still required");
    assert_eq!(press_research(&mut g, "extminer"), "buy");
    assert_eq!(press_research(&mut g, "watchdog"), "buy");
    assert!(!g.buy_research("release", T), "future research stays locked even outside the UI");
}
