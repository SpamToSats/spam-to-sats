//! Black-box UI polish and layout regression tests (`v1.0.18`).
use hash_atlas::{cinema, data::*, draw::Hit, game::*, ui};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

#[derive(Clone, Debug)]
struct TextOp {
    x: f32,
    y: f32,
    size: f32,
    maxw: f32,
    text: String,
}

#[derive(Clone, Debug)]
struct RectOp {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy)]
struct Xform {
    tx: f32,
    ty: f32,
    scale: f32,
}

fn read_f32(data: &[u8], i: usize) -> f32 {
    f32::from_le_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]])
}

fn decode_ops(data: &[u8]) -> (Vec<TextOp>, Vec<RectOp>) {
    let mut texts = Vec::new();
    let mut rects = Vec::new();
    let mut stack = vec![Xform { tx: 0.0, ty: 0.0, scale: 1.0 }];
    let mut i = 0;
    while i < data.len() {
        let op = data[i];
        i += 1;
        let cur = *stack.last().unwrap();
        match op {
            1 => {
                let x = cur.tx + cur.scale * read_f32(data, i);
                let y = cur.ty + cur.scale * read_f32(data, i + 4);
                let w = cur.scale * read_f32(data, i + 8);
                let h = cur.scale * read_f32(data, i + 12);
                rects.push(RectOp { x, y, w, h });
                i += 24;
            }
            2 => i += 28,
            3 => i += 24,
            4 => i += 20,
            5 => i += 16,
            6 => i += 28,
            7 => i += 24,
            8 => {
                let x = cur.tx + cur.scale * read_f32(data, i);
                let y = cur.ty + cur.scale * read_f32(data, i + 4);
                let size = cur.scale * read_f32(data, i + 8);
                let maxw = cur.scale * read_f32(data, i + 12);
                let len = u16::from_le_bytes([data[i + 21], data[i + 22]]) as usize;
                let text = String::from_utf8_lossy(&data[i + 23..i + 23 + len]).into_owned();
                texts.push(TextOp { x, y, size, maxw, text });
                i += 23 + len;
            }
            9 => {
                let tx = read_f32(data, i);
                let ty = read_f32(data, i + 4);
                let scale = read_f32(data, i + 12);
                stack.push(Xform {
                    tx: cur.tx + cur.scale * tx,
                    ty: cur.ty + cur.scale * ty,
                    scale: cur.scale * scale,
                });
                i += 16;
            }
            10 => {
                stack.pop();
            }
            11 => {
                let n = data[i] as usize;
                i += 1 + n * 8 + 4;
            }
            12 => {
                stack.push(cur);
                i += 16;
            }
            other => panic!("unknown draw op {other}"),
        }
    }
    (texts, rects)
}

fn fresh(name: &str, lang: &str) -> Game {
    let dir = std::env::temp_dir().join(format!("spam-ui-polish-{}-{name}-{lang}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
    g.p.reduced = true;
    g.p.seen = cinema::FILMS
        .iter()
        .chain(cinema::OUTROS.iter())
        .map(|f| f.id.to_string())
        .collect();
    g.era_card_seen = true;
    g.away = None;
    g.page = Page::Mine;
    g.s.next_node_fault = i64::MAX / 2;
    g.s.next_dev_fault = i64::MAX / 2;
    g.s.next_outage = i64::MAX / 2;
    g.s.next_net_fault = i64::MAX / 2;
    g
}

fn tap(g: &mut Game, id: &str, now: i64) -> String {
    let h = g
        .hits
        .iter()
        .rev()
        .find(|b| b.id == id)
        .unwrap_or_else(|| panic!("missing hit {id}; hits: {:?}", g.hits.iter().map(|h| &h.id).collect::<Vec<_>>()))
        .clone();
    ui::press(g, h.x + h.w / 2.0, h.y + h.h / 2.0, now)
}

fn unobscured(g: &Game, b: &Hit, w: f32, h: f32, modal: bool) -> bool {
    let (top, bottom) = if modal { (0.0, h) } else { (ui::HEADER_H, h - ui::NAV_H) };
    b.w > 0.0
        && b.h > 0.0
        && b.x >= -0.1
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

fn boxes_overlap(a: &Hit, b: &Hit, margin: f32) -> bool {
    a.x < b.x + b.w + margin
        && a.x + a.w + margin > b.x
        && a.y < b.y + b.h + margin
        && a.y + a.h + margin > b.y
}

#[test]
fn back_dismisses_luck_node_box_and_halving_modals() {
    let mut g = fresh("back-modals", "en");
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.ms_queue.clear();

    // 1. Luck modal in review mode closes cleanly on Back and resets overlay_scroll.
    g.page = Page::Quizzes;
    g.luck_review = Some(0);
    g.luck_phase = 0;
    g.overlay_scroll = 42.0;
    let (handled, ev) = ui::back(&mut g, T);
    assert!(handled && ev.is_empty());
    assert!(g.luck_current().is_none());
    assert_eq!(g.page, Page::Quizzes, "Back must close modal, not navigate away");
    assert_eq!(g.overlay_scroll, 0.0);

    // 2. Luck modal in post-answer result phase closes cleanly on Back.
    g.page = Page::Mine;
    g.s.luck_queue = vec![LUCK_QUIZ[0].id.to_string()];
    g.luck_phase = 1;
    g.luck_choice = Some(LUCK_QUIZ[0].answer);
    g.overlay_scroll = 30.0;
    let (handled, ev) = ui::back(&mut g, T);
    assert!(handled && ev.is_empty());
    assert!(g.luck_current().is_none());
    assert_eq!(g.overlay_scroll, 0.0);

    // 3. Active 1-try luck popup cannot be bypassed on Back and blocks background tab navigation.
    g.page = Page::Rigs;
    g.s.luck_queue = vec![LUCK_QUIZ[1].id.to_string()];
    g.luck_phase = 0;
    g.luck_review = None;
    let (handled, _) = ui::back(&mut g, T);
    assert!(handled, "on non-Mine pages, Back must consume event instead of changing tab");
    assert_eq!(g.page, Page::Rigs);
    assert!(g.luck_current().is_some());

    // On Mine, active 1-try luck popup still stays open (cannot be skipped).
    g.page = Page::Mine;
    let (handled, _) = ui::back(&mut g, T);
    assert!(!handled);
    assert!(g.luck_current().is_some());

    // 4. node_box has higher visual priority than luck_modal and halving_card: Back hides node_box first.
    g.s.node_down = true;
    g.node_box_hidden = false;
    g.halving_card = Some((210_000, 5_000_000_000, 2_500_000_000));
    g.overlay_scroll = 25.0;
    let (handled, ev) = ui::back(&mut g, T);
    assert!(handled && ev.is_empty());
    assert!(g.node_box_hidden);
    assert_eq!(g.overlay_scroll, 0.0);
    assert!(g.halving_card.is_some(), "only the topmost modal closes");
    assert!(g.luck_current().is_some());

    // Clear luck_queue so halving_card becomes visible on Mine, then verify Back dismisses halving_card.
    g.s.luck_queue.clear();
    g.overlay_scroll = 18.0;
    let (handled, ev) = ui::back(&mut g, T);
    assert!(handled && ev.is_empty());
    assert!(g.halving_card.is_none());
    assert_eq!(g.overlay_scroll, 0.0);
}

#[test]
fn overlay_scroll_persists_during_in_modal_taps_at_800x430() {
    // 1. Overflow exploit modal at 800x430 preserves overlay_scroll on exploit:up / exploit:down.
    let mut g = fresh("scroll-exploit", "en");
    g.enter_era(era_index("overflow").unwrap(), T);
    g.era_card_seen = true;
    g.s.ms_queue.clear();
    g.exploit.phase = 0;
    g.exploit.level = 2;
    g.overlay_scroll = 0.0;

    loop {
        ui::render_viewport(&mut g, 800.0, 430.0, T, -1);
        if g.hits.iter().any(|b| b.id == "exploit:up" && b.h >= 24.0 && unobscured(&g, b, 800.0, 430.0, true))
            && g.overlay_scroll > 0.0
        {
            break;
        }
        assert!(g.overlay_scroll < g.overlay_max_scroll, "exploit:up should be reachable by scrolling");
        ui::drag(&mut g, -24.0);
    }
    let scrolled = g.overlay_scroll;
    assert!(scrolled > 0.0);
    assert_eq!(tap(&mut g, "exploit:up", T + 1), "buy");
    assert_eq!(g.exploit.level, 3);
    assert!((g.overlay_scroll - scrolled).abs() < 1e-3, "scroll jumped from {scrolled} to {}", g.overlay_scroll);

    ui::render_viewport(&mut g, 800.0, 430.0, T + 2, -1);
    assert_eq!(tap(&mut g, "exploit:down", T + 3), "deny");
    assert_eq!(g.exploit.level, 2);
    assert!((g.overlay_scroll - scrolled).abs() < 1e-3);

    // Phase transition resets overlay_scroll to 0.
    tap(&mut g, "exploit:up", T + 4);
    ui::render_viewport(&mut g, 800.0, 430.0, T + 5, -1);
    while !g.hits.iter().any(|b| b.id == "exploit:send" && b.h >= 24.0 && unobscured(&g, b, 800.0, 430.0, true)) {
        ui::drag(&mut g, -24.0);
        ui::render_viewport(&mut g, 800.0, 430.0, T + 5, -1);
    }
    tap(&mut g, "exploit:send", T + 6);
    assert_eq!(g.exploit.phase, 1);
    assert_eq!(g.overlay_scroll, 0.0);

    // 2. Clock modal at 800x430 preserves overlay_scroll on speed:* taps.
    let mut g = fresh("scroll-clock", "en");
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.ms_queue.clear();
    g.s.wallet = 1_000_000 * 100_000_000;
    g.clock_open = true;
    g.overlay_scroll = 0.0;
    loop {
        ui::render_viewport(&mut g, 800.0, 430.0, T, -1);
        if g.hits.iter().any(|b| b.id == "speed:2" && b.h >= 24.0 && unobscured(&g, b, 800.0, 430.0, true))
            && g.overlay_scroll > 0.0
        {
            break;
        }
        assert!(g.overlay_scroll < g.overlay_max_scroll, "speed:2 should be reachable by scrolling");
        ui::drag(&mut g, -24.0);
    }
    let clock_scroll = g.overlay_scroll;
    assert_eq!(tap(&mut g, "speed:2", T + 1), "buy");
    assert_eq!(g.speed(), 2);
    assert!((g.overlay_scroll - clock_scroll).abs() < 1e-3, "clock scroll reset on speed purchase");

    ui::render_viewport(&mut g, 800.0, 430.0, T + 2, -1);
    assert_eq!(tap(&mut g, "speed:1", T + 3), "click");
    assert_eq!(g.speed(), 1);
    assert!((g.overlay_scroll - clock_scroll).abs() < 1e-3);

    tap(&mut g, "clock:close", T + 4);
    assert!(!g.clock_open);
    assert_eq!(g.overlay_scroll, 0.0);

    // 3. Short portrait viewport (< 680) also allows scrolling tall modals.
    let mut g = fresh("scroll-portrait-short", "en");
    g.enter_era(first_mainnet_era(), T);
    g.era_card_seen = true;
    g.s.ms_queue.clear();
    g.clock_open = true;
    ui::render_viewport(&mut g, 390.0, 520.0, T, -1);
    assert!(g.overlay_max_scroll > 0.0, "portrait viewport < 680 should make 680-tall modals scrollable");
}

#[test]
fn settings_dev_tools_text_below_buttons_and_section_headers() {
    for lang in ["en", "es"] {
        let mut g = fresh("settings-dev", lang);
        g.p.dev = true;
        g.page = Page::Settings;
        g.scroll = 0.0;
        let out = ui::render_viewport(&mut g, 390.0, 2600.0, T, -1);
        let (texts, _) = decode_ops(&out);

        let dev_hits: Vec<&Hit> = g.hits.iter().filter(|h| h.id.starts_with("dev:")).collect();
        assert_eq!(dev_hits.len(), 11, "{lang}: expected 11 dev tool buttons, got {}", dev_hits.len());
        let max_btn_bottom = dev_hits.iter().map(|h| h.y + h.h).fold(0.0f32, f32::max);

        let hint = texts
            .iter()
            .find(|t| t.text.contains("«Cumplir objetivo»") || t.text.contains("«Complete goal»"))
            .unwrap_or_else(|| panic!("{lang}: missing dev tools explanatory text"));
        assert!(
            hint.y > max_btn_bottom + 4.0,
            "{lang}: dev tools note at y={} overlaps dev buttons ending at {max_btn_bottom}",
            hint.y
        );

        for expected in ["language", "orientation", "audio", "music", "ambient", "autofilm", "voice", "haptics", "awake", "fullscreen", "motion", "offline_ticks", "ui_interval", "export", "import", "reset_ask", "devtap"] {
            assert!(g.hits.iter().any(|h| h.id == expected), "{lang}: missing settings hit {expected}");
        }
        assert!(texts.iter().any(|t| t.text == "AUDIO"));
    }
}

#[test]
fn milestone_and_luck_explanations_not_truncated_at_390x680() {
    for lang in ["en", "es"] {
        let mut g = fresh("modal-explain", lang);
        g.enter_era(era_index("pools").unwrap(), T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();

        for (idx, m) in MILESTONES.iter().enumerate() {
            g.ms_review = Some(idx);
            g.ms_phase = 2;
            g.ms_choice = Some(m.answer);
            g.overlay_scroll = 0.0;
            let out = ui::render_viewport(&mut g, 390.0, 680.0, T, -1);
            let (texts, _) = decode_ops(&out);
            let truncated: Vec<&str> = texts
                .iter()
                .filter(|t| t.text.ends_with('…') && t.size >= 11.0)
                .map(|t| t.text.as_str())
                .collect();
            assert!(truncated.is_empty(), "{lang} milestone {}: truncated explanation {truncated:?}", m.id);
            let close = g.hits.iter().find(|h| h.id == "ms:close").unwrap();
            assert!(unobscured(&g, close, 390.0, 680.0, true));
        }
        g.ms_review = None;

        for (idx, q) in LUCK_QUIZ.iter().enumerate() {
            // Phase 0 in review mode: 3 answers + Close button must not overlap.
            g.luck_review = Some(idx);
            g.luck_phase = 0;
            g.luck_choice = None;
            g.overlay_scroll = 0.0;
            ui::render_viewport(&mut g, 390.0, 680.0, T, -1);
            let close0 = g.hits.iter().find(|h| h.id == "luck:close").unwrap().clone();
            assert!(unobscured(&g, &close0, 390.0, 680.0, true));
            for i in 0..q.options.len() {
                let opt = g.hits.iter().find(|h| h.id == format!("luck:a:{i}")).unwrap();
                assert!(unobscured(&g, opt, 390.0, 680.0, true));
                assert!(!boxes_overlap(opt, &close0, 1.0), "{lang} luck {} opt {i} overlaps Close", q.id);
            }

            // Phase 1 result: explanation must not be truncated with ellipsis.
            g.luck_phase = 1;
            g.luck_choice = Some(q.answer);
            g.overlay_scroll = 0.0;
            let out = ui::render_viewport(&mut g, 390.0, 680.0, T, -1);
            let (texts, _) = decode_ops(&out);
            let truncated: Vec<&str> = texts
                .iter()
                .filter(|t| t.text.ends_with('…') && t.size >= 11.0)
                .map(|t| t.text.as_str())
                .collect();
            assert!(truncated.is_empty(), "{lang} luck {}: truncated explanation {truncated:?}", q.id);
            let close1 = g.hits.iter().find(|h| h.id == "luck:close").unwrap();
            assert!(unobscured(&g, close1, 390.0, 680.0, true));
        }
    }
}

#[test]
fn header_maturing_badge_legible_and_omits_redundant_btc() {
    for (lang, needle) in [("es", "MADURAN"), ("en", "MATURING")] {
        let mut g = fresh("header-mature", lang);
        g.enter_era(first_mainnet_era(), T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();

        // When waiting == 0, "BTC" label is present in the balance badge.
        g.s.immature.clear();
        let out_idle = ui::render_viewport(&mut g, 390.0, 844.0, T, -1);
        let (texts_idle, _) = decode_ops(&out_idle);
        assert!(texts_idle.iter().any(|t| t.y < ui::HEADER_H && t.text == "BTC"));

        // When waiting > 0, "+... MADURAN/MATURING" gets expanded maxw and "BTC" is omitted in the badge.
        g.s.immature = vec![(3, 50 * 100_000_000)];
        let out = ui::render_viewport(&mut g, 390.0, 844.0, T, -1);
        let (texts, _) = decode_ops(&out);
        let badge = g.hits.iter().find(|h| h.id == "mature:open").unwrap();
        let maturing = texts
            .iter()
            .find(|t| t.y < ui::HEADER_H && t.text.starts_with('+') && t.text.contains(needle))
            .unwrap_or_else(|| panic!("{lang}: missing maturing header text"));
        assert!(maturing.maxw >= 70.0, "{lang}: expected maxw >= 70.0, got {}", maturing.maxw);
        assert!(
            !texts.iter().any(|t| t.text == "BTC" && t.x >= badge.x && t.x <= badge.x + badge.w && t.y < ui::HEADER_H),
            "{lang}: redundant BTC label should be omitted inside maturing badge"
        );
    }
}

#[test]
fn status_bar_wraps_without_overlapping_restart_button() {
    for lang in ["en", "es"] {
        for mode in ["node_down", "dev_down", "power_out", "net_out"] {
            let mut g = fresh(&format!("statusbar-{mode}"), lang);
            g.enter_era(era_index("pools").unwrap(), T);
            g.era_card_seen = true;
            g.s.ms_queue.clear();
            g.s.hw[3] = 40;
            g.s.power = POWER.len() - 1;
            g.s.research.push("extminer".into());
            g.s.research.push("watchdog".into());
            g.apply_params();
            g.node_box_hidden = true;
            match mode {
                "node_down" => {
                    g.s.node_down = true;
                    g.s.node_back_at = g.sim_ms() + 1_800_000;
                }
                "dev_down" => {
                    g.s.node_down = false;
                    g.s.dev_down = vec![HARDWARE[3].id.to_string()];
                }
                "power_out" => {
                    g.s.power_out_until = g.sim_ms() + 1_800_000;
                }
                _ => {
                    g.s.net_out_until = g.sim_ms() + 1_800_000;
                }
            }
            g.page = Page::Mine;
            let out = ui::render_viewport(&mut g, 390.0, 844.0, T, -1);
            let (texts, rects) = decode_ops(&out);
            let bar = rects
                .iter()
                .find(|r| r.y >= ui::HEADER_H && r.w > 350.0 && (r.h - 56.0).abs() < 0.5)
                .unwrap_or_else(|| panic!("{lang} {mode}: missing 56px status_bar"));
            if mode == "node_down" || mode == "dev_down" {
                let fix = g.hits.iter().find(|h| h.id == "fix:all").expect("Restart button");
                for t in texts.iter().filter(|t| t.y >= bar.y && t.y <= bar.y + bar.h && t.x < fix.x) {
                    assert!(
                        t.x + t.maxw <= fix.x - 4.0,
                        "{lang} {mode}: status text {:?} (x={}, maxw={}) collides with Restart at x={}",
                        t.text,
                        t.x,
                        t.maxw,
                        fix.x
                    );
                }
            } else {
                for t in texts.iter().filter(|t| t.y >= bar.y && t.y <= bar.y + bar.h) {
                    assert!(t.y <= bar.y + bar.h - 4.0, "{lang} {mode}: text {:?} overflows status_bar", t.text);
                    assert!(t.x + t.maxw <= bar.x + bar.w - 40.0, "{lang} {mode}: text {:?} hits right icon", t.text);
                }
            }
        }
    }
}

#[test]
fn voices_button_keeps_comfortable_height_and_bottom_margin() {
    for lang in ["en", "es"] {
        let mut g = fresh("voices-margin", lang);
        g.enter_era(ERAS.len() - 1, T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();
        g.tick(T + 100);
        g.page = Page::Voices;
        g.voice_jump = false;
        g.scroll = 0.0;
        let out = ui::render_viewport(&mut g, 390.0, 8000.0, T + 200, -1);
        let (_, rects) = decode_ops(&out);
        let url_hits: Vec<&Hit> = g.hits.iter().filter(|h| h.id.starts_with("url:")).collect();
        assert!(!url_hits.is_empty(), "{lang}: expected voice url buttons");
        for h in url_hits {
            assert!(h.h >= 28.0, "{lang}: voice button {} too short ({})", h.id, h.h);
            // Card background rect strictly encloses the button with >= 8.0 bottom margin.
            let card = rects
                .iter()
                .filter(|r| r.w > 340.0 && r.h > 80.0 && r.x <= h.x && r.x + r.w >= h.x + h.w && r.y <= h.y && r.y + r.h >= h.y + h.h)
                .min_by(|a, b| a.h.total_cmp(&b.h))
                .unwrap_or_else(|| panic!("{lang}: missing enclosing card for {}", h.id));
            let bottom_margin = (card.y + card.h) - (h.y + h.h);
            assert!(bottom_margin >= 8.0, "{lang}: voice button {} bottom margin {bottom_margin}", h.id);
        }
    }
}

#[test]
fn more_questions_tile_counts_luck_done() {
    for lang in ["en", "es"] {
        let mut g = fresh("more-questions", lang);
        g.s.quiz = vec!["0".into(), "1".into()];
        g.s.ms_done = vec!["genesis".into()];
        g.s.luck_done = vec![LUCK_QUIZ[0].id.into(), LUCK_QUIZ[1].id.into()];
        g.page = Page::More;
        let out = ui::render_viewport(&mut g, 390.0, 844.0, T, -1);
        let (texts, _) = decode_ops(&out);
        let tile = g.hits.iter().find(|h| h.id == "quizzes").unwrap();
        let in_tile: Vec<&str> = texts
            .iter()
            .filter(|t| t.x >= tile.x && t.x <= tile.x + tile.w && t.y >= tile.y && t.y <= tile.y + tile.h)
            .map(|t| t.text.as_str())
            .collect();
        assert!(in_tile.iter().any(|t| t.starts_with("5 ")), "{lang}: expected 5 in {in_tile:?}");

        g.s.luck_done.push(LUCK_QUIZ[2].id.into());
        let out2 = ui::render_viewport(&mut g, 390.0, 844.0, T + 1, -1);
        let (texts2, _) = decode_ops(&out2);
        let tile2 = g.hits.iter().find(|h| h.id == "quizzes").unwrap();
        let in_tile2: Vec<&str> = texts2
            .iter()
            .filter(|t| t.x >= tile2.x && t.x <= tile2.x + tile2.w && t.y >= tile2.y && t.y <= tile2.y + tile2.h)
            .map(|t| t.text.as_str())
            .collect();
        assert!(in_tile2.iter().any(|t| t.starts_with("6 ")), "{lang}: expected 6 in {in_tile2:?}");
    }
}

#[test]
fn rigs_research_merged_and_network_cards_have_clean_spacing_and_no_overlap() {
    for lang in ["en", "es"] {
        // 1. Rigs + Merged mining + device_row + unfolded info_block
        let mut g = fresh("rigs-spacing", lang);
        g.enter_era(era_index("handover").unwrap(), T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();
        g.s.power = POWER.len() - 1;
        g.s.wallet = 1_000_000 * 100_000_000;
        g.s.hw[3] = 20;
        g.s.hw[4] = 20;
        g.s.merged_bag = 1.0e7;
        g.s.research = vec!["extminer".into(), "watchdog".into(), "merged".into(), "auxnodes".into(), "autodump".into()];
        g.s.dev_down = vec![HARDWARE[3].id.to_string()];
        g.node_box_hidden = true;
        g.s.autodump_off = true;
        g.info_open = Some(HARDWARE[3].id.to_string());
        g.page = Page::Rigs;
        ui::render_viewport(&mut g, 390.0, 4000.0, T, -1);

        assert!(g.hits.iter().any(|h| h.id == "fix:dev:3"), "{lang}: expected fix:dev:3");
        assert!(g.hits.iter().any(|h| h.id == "wd:4"), "{lang}: expected wd:4");

        let dump = g.hits.iter().find(|h| h.id == "dump").expect("dump button");
        let autodump = g.hits.iter().find(|h| h.id == "autodump:toggle").expect("autodump button");
        assert!(dump.h >= 30.0 && autodump.h >= 28.0);
        assert!(dump.y + dump.h <= autodump.y - 4.0, "{lang}: dump overlaps autodump");

        let rigs_controls: Vec<&Hit> = g
            .hits
            .iter()
            .filter(|h| !h.id.starts_with("tab:") && h.id != "clock:open" && h.id != "mature:open")
            .collect();
        for h in &rigs_controls {
            if h.id.starts_with("hw:") || h.id.starts_with("hwmax:") || h.id.starts_with("retire:") {
                assert!(h.h >= 32.0, "{lang}: button {} too small ({})", h.id, h.h);
            } else if h.id.starts_with("wd:") || h.id.starts_with("fix:dev:") {
                assert!(h.h >= 26.0, "{lang}: device_row button {} too small ({})", h.id, h.h);
            }
        }
        for (i, a) in rigs_controls.iter().enumerate() {
            for b in &rigs_controls[i + 1..] {
                assert!(!boxes_overlap(a, b, 0.5), "{lang} Rigs: {} overlaps {}", a.id, b.id);
            }
        }

        // 2. Research cards with unfolded info_block
        let mut g = fresh("research-spacing", lang);
        g.enter_era(era_index("overflow").unwrap(), T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();
        g.s.wallet = 1_000_000 * 100_000_000;
        g.info_open = Some("sse2".into());
        g.page = Page::Research;
        ui::render_viewport(&mut g, 390.0, 4000.0, T, -1);

        let res_controls: Vec<&Hit> = g
            .hits
            .iter()
            .filter(|h| h.id.starts_with("research:") || h.id.starts_with("info:"))
            .collect();
        for h in &res_controls {
            if h.id.starts_with("research:") {
                assert!(h.h >= 32.0, "{lang}: research button {} too small ({})", h.id, h.h);
            }
        }
        for (i, a) in res_controls.iter().enumerate() {
            for b in &res_controls[i + 1..] {
                assert!(!boxes_overlap(a, b, 0.5), "{lang} Research: {} overlaps {}", a.id, b.id);
            }
        }

        // 3. Network page (`pool` button height and non-overlap)
        let mut g = fresh("network-spacing", lang);
        g.enter_era(era_index("pools").unwrap(), T);
        g.era_card_seen = true;
        g.s.ms_queue.clear();
        g.page = Page::Chain;
        ui::render_viewport(&mut g, 390.0, 4000.0, T, -1);
        let pool_btn = g.hits.iter().find(|h| h.id == "pool").expect("pool button");
        assert!(pool_btn.h >= 32.0, "{lang}: pool button too small ({})", pool_btn.h);
        let net_controls: Vec<&Hit> = g
            .hits
            .iter()
            .filter(|h| !h.id.starts_with("tab:") && h.id != "clock:open" && h.id != "mature:open")
            .collect();
        for (i, a) in net_controls.iter().enumerate() {
            for b in &net_controls[i + 1..] {
                assert!(!boxes_overlap(a, b, 0.5), "{lang} Network: {} overlaps {}", a.id, b.id);
            }
        }
    }
}
