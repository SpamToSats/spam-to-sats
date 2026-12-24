//! Frame composition and input routing.

use crate::data::*;
use crate::draw::*;
use crate::fx::{ease_out, ease_out_back, hash01, FxKind};
use crate::game::*;

pub const HEADER_H: f32 = 58.0;
pub const NAV_H: f32 = 64.0;

pub fn render(g: &mut Game, h: f32, now: i64, vo_ms: i64) -> Vec<u8> {
    render_viewport(g, W, h, now, vo_ms)
}

/// Compose the shared 390-unit panels; hosts only choose the viewport and scale.
pub fn render_viewport(g: &mut Game, w: f32, h: f32, now: i64, vo_ms: i64) -> Vec<u8> {
    g.tick(now);
    let wide = w >= 780.0;
    let width = if wide { w } else { W };
    let right = width - W;
    let mut s = Scene::new();
    if g.catchup_active() {
        catchup_screen(g, &mut s, width, h);
        let (out, hits) = s.finish();
        g.hits = hits;
        return out;
    }
    crate::ambience::backdrop(g, &mut s, h, now);
    if wide {
        let mut backdrop = Scene::new();
        crate::ambience::backdrop(g, &mut backdrop, h, now);
        s.append_at(backdrop, right, 0.0, 1.0);
    }
    if g.page == Page::Cinema {
        g.overlay_scroll = 0.0;
        g.overlay_max_scroll = 0.0;
        crate::cinema::render_viewport(g, &mut s, width, h, now, vo_ms);
        let (out, hits) = s.finish();
        g.hits = hits;
        return out;
    }
    let shake = shake_offset(g, now);
    let shaking = shake != (0.0, 0.0);
    if shaking {
        s.push(shake.0, shake.1, 0.0, 1.0);
    }
    let body_bottom = h - NAV_H;
    let scrolling = g.page != Page::Mine;
    let first_hit = s.hits.len();
    if wide && scrolling {
        s.push(right, 0.0, 0.0, 1.0);
    }
    // A page that has just come on screen rises into place.
    if g.page != g.page_seen {
        g.page_seen = g.page;
        g.page_at = now;
    }
    let arriving = if g.p.reduced { 1.0 } else { ((now - g.page_at) as f32 / 145.0).clamp(0.0, 1.0) };
    let arriving = crate::fx::ease_out(arriving);
    if arriving < 1.0 {
        s.push(0.0, (1.0 - arriving) * 10.0, 0.0, 1.0);
    }
    if scrolling {
        s.clip(0.0, HEADER_H, W, body_bottom - HEADER_H);
        s.push(0.0, -g.scroll, 0.0, 1.0);
    }
    let end = match g.page {
        Page::Mine => {
            if wide {
                crate::ui_mine::mine_wide(g, &mut s, h, right, now);
            } else {
                crate::ui_mine::mine(g, &mut s, h, now);
            }
            h
        }
        Page::Rigs => crate::ui_pages::rigs(g, &mut s, now),
        Page::Research => crate::ui_pages::research(g, &mut s, now),
        Page::Chain => crate::ui_pages::chain(g, &mut s, now),
        Page::More => crate::ui_pages::more(g, &mut s, now),
        Page::Goals => crate::ui_pages::goals(g, &mut s, now),
        Page::Achievements => crate::ui_pages::achievements(g, &mut s, now),
        Page::Films => crate::ui_pages::films(g, &mut s, now),
        Page::Settings => crate::ui_pages::settings(g, &mut s, now),
        Page::Era => crate::ui_pages::era_log(g, &mut s, now),
        Page::Glossary => crate::ui_pages::glossary(g, &mut s, now),
        Page::Stats => crate::ui_pages::stats(g, &mut s, now),
        Page::Attack => crate::attack::page(g, &mut s, body_bottom, now),
        Page::Library => crate::ui_pages::library(g, &mut s, now),
        Page::Quizzes => crate::ui_pages::quizzes(g, &mut s, now),
        Page::Code => crate::ui_code::index(g, &mut s, now),
        Page::Lesson => crate::ui_code::lesson(g, &mut s, now),
        Page::Pool => crate::ui_ops::pool_page(g, &mut s, now),
        Page::Voices => crate::ui_voices::page(g, &mut s, now),
        Page::Sources => crate::ui_sources::page(g, &mut s, now),
        Page::Stake => crate::ui_stake::page(g, &mut s, now),
        Page::Cinema => h,
    };
    if scrolling {
        s.pop();
        s.pop();
        let off = g.scroll;
        for hit in s.hits[first_hit..].iter_mut() {
            hit.y -= off;
        }
        let keep: Vec<_> = s.hits.drain(first_hit..).filter(|b| b.y + b.h * 0.5 > HEADER_H && b.y + b.h * 0.5 < body_bottom).collect();
        s.hits.extend(keep);
        g.max_scroll = (end - body_bottom + 16.0).max(0.0);
        if g.scroll > g.max_scroll {
            g.scroll = g.max_scroll;
        }
        if g.max_scroll > 0.0 {
            let track = body_bottom - HEADER_H - 8.0;
            let thumb = (track * (body_bottom - HEADER_H) / (end - HEADER_H)).max(24.0);
            let ty = HEADER_H + 4.0 + (track - thumb) * (g.scroll / g.max_scroll);
            s.rect(W - 4.0, ty, 2.5, thumb, 1.0, "#3A4E70");
        }
    } else {
        g.max_scroll = 0.0;
    }
    if arriving < 1.0 {
        s.pop();
        s.rect(0.0, HEADER_H, W, body_bottom - HEADER_H, 0.0, &alpha("#05070B", 0.45 * (1.0 - arriving)));
    }
    if wide && scrolling {
        s.pop();
        for hit in &mut s.hits[first_hit..] {
            hit.x += right;
        }
        crate::ui_mine::overview(g, &mut s, h, now);
    }
    if wide {
        s.rect(0.0, 0.0, width, HEADER_H, 0.0, "#0A1019");
        s.line(0.0, HEADER_H, width, HEADER_H, 1.0, EDGE);
        s.text(right + 14.0, 36.0, 18.0, 2, AMBER, "SPAM TO SATS");
        s.line(W + (right - W) / 2.0, HEADER_H + 8.0, W + (right - W) / 2.0, body_bottom - 8.0, 1.0, EDGE);
    }
    header(g, &mut s, now);
    nav(g, &mut s, width, h, now);
    crate::ambience::lights(g, &mut s, h, now);
    global_fx(g, &mut s, h, now);
    toast(g, &mut s, h, now);
    if shaking {
        s.pop();
    }
    let mut modal = Scene::new();
    let mh = h.max(680.0);
    // Modal layers capture all input.
    if g.away.is_some() {
        modal.hits.clear();
        away_modal(g, &mut modal, mh, now);
    } else if !g.era_card_seen && g.page == Page::Mine {
        modal.hits.clear();
        era_card(g, &mut modal, mh, now);
    }
    g.replay_done_cached = g.replay_done();
    if g.page == Page::Mine && g.away.is_none() && g.era_card_seen && g.replay_done_cached {
        modal.hits.clear();
        replay_done_card(g, &mut modal, mh, now);
    }
    if g.halving_card.is_some() && g.page == Page::Mine && g.away.is_none() && g.era_card_seen && g.ms_current().is_none() {
        modal.hits.clear();
        halving_card(g, &mut modal, mh, now);
    }
    #[cfg(not(feature = "no_donations"))]
    if g.donate_open && !DONATION_BTC.is_empty() {
        modal.hits.clear();
        donate_card(g, &mut modal, mh);
    }
    if g.mature_open && g.kind() == Kind::Main && g.away.is_none() {
        modal.hits.clear();
        mature_card(g, &mut modal, mh, now);
    }
    if exploit_shown(g) {
        modal.hits.clear();
        crate::ui_exploit::modal(g, &mut modal, mh, now);
    }
    if g.away.is_none() && g.era_card_seen && g.page == Page::Mine && g.ms_current().is_some() {
        modal.hits.clear();
        crate::ui_ms::modal(g, &mut modal, mh, now);
    }
    if g.away.is_none() && g.era_card_seen && g.page != Page::Cinema && !exploit_shown(g) && g.ms_current().is_none() && g.halving_card.is_none() && g.luck_current().is_some() {
        modal.hits.clear();
        crate::ui_ms::luck_modal(g, &mut modal, mh, now);
    }
    if block_shown(g, now) && g.away.is_none() && g.era_card_seen && g.ms_current().is_none() {
        if g.block_viewed_at != 0 {
            // Counted once, when the card really opens.
            g.block_viewed_at = 0;
            g.s.blocks_viewed += 1;
            g.check_achievements(now);
        }
        modal.hits.clear();
        block_modal(g, &mut modal, mh, now);
    }
    if clock_shown(g) {
        modal.hits.clear();
        clock_modal(g, &mut modal, mh, now);
    }
    if node_box_shown(g) {
        modal.hits.clear();
        node_box(g, &mut modal, mh, now);
    }
    if warp(g, &mut modal, mh, now) {
        modal.hits.clear();
    }
    if !modal.out.is_empty() {
        s.hits.clear();
        if wide {
            s.rect(0.0, 0.0, width, h, 0.0, "#B8000000");
        }
        g.overlay_max_scroll = (mh - h).max(0.0);
        g.overlay_scroll = g.overlay_scroll.clamp(0.0, g.overlay_max_scroll);
        let x = (width - W) / 2.0;
        s.clip(x, 0.0, W, h);
        s.append_at(modal, x, -g.overlay_scroll, 1.0);
        s.pop();
        s.hits.retain_mut(|hit| {
            let bottom = (hit.y + hit.h).min(h);
            hit.y = hit.y.max(0.0);
            hit.h = bottom - hit.y;
            hit.h > 0.0
        });
        if g.overlay_max_scroll > 0.0 {
            let thumb = (h * h / mh).max(24.0);
            let y = (h - thumb) * g.overlay_scroll / g.overlay_max_scroll;
            s.rect(x + W - 4.0, 0.0, 3.0, h, 1.0, EDGE);
            s.rect(x + W - 4.0, y, 3.0, thumb, 1.0, AMBER);
        }
    } else {
        g.overlay_scroll = 0.0;
        g.overlay_max_scroll = 0.0;
    }
    let (out, hits) = s.finish();
    g.hits = hits;
    out
}

fn shake_offset(g: &Game, now: i64) -> (f32, f32) {
    if g.p.reduced {
        return (0.0, 0.0);
    }
    for f in &g.fx {
        if let FxKind::Shake = f.kind {
            let t = f.t(now);
            if t < 1.0 {
                let a = (1.0 - t) * 5.0;
                let k = ((now - f.at) / 16) as u32;
                return ((hash01(k) - 0.5) * a * 2.0, (hash01(k + 77) - 0.5) * a * 2.0);
            }
        }
    }
    (0.0, 0.0)
}

/// Catching up is a blocking screen so purchases cannot change past work.
fn catchup_screen(g: &mut Game, s: &mut Scene, w: f32, h: f32) {
    g.overlay_scroll = 0.0;
    g.overlay_max_scroll = 0.0;
    g.attack.slider_width = None;
    s.rect(0.0, 0.0, w, h, 0.0, BG);
    let en = g.en();
    let progress = g.catchup_progress().clamp(0.0, 1.0) as f32;
    let mut card = Scene::new();
    card.panel(0.0, 0.0, W, 260.0);
    card.text(W / 2.0, 38.0, 23.0, 3, AMBER, if en { "Simulating…" } else { "Simulando…" });
    card.para(24.0, 58.0, 12.0, 17.0, 46, 3, SOFT, if en {
        "Working through what happened while you were away."
    } else {
        "Calculando lo que ocurrió mientras no estabas."
    });
    card.bar(24.0, 108.0, W - 48.0, 10.0, progress, AMBER);
    card.text(W / 2.0, 148.0, 24.0, 3, TEXT, &format!("{:.0}%", (progress * 100.0).floor()));
    let at_max = g.catchup_ticks() <= MIN_CATCHUP_TICKS;
    card.button(24.0, 166.0, W - 48.0, 44.0,
        if at_max { if en { "Maximum catch-up speed" } else { "Velocidad máxima de simulación" } }
        else if en { "Simulate faster" } else { "Simular más rápido" },
        "catchup_boost", if at_max { Btn::Off } else { Btn::Hot });
    card.para(24.0, 226.0, 10.0, 14.0, 57, 2, DIM, if en {
        "Half the remaining steps: less precision, same elapsed time."
    } else {
        "La mitad de pasos: menos precisión, el mismo tiempo simulado."
    });
    let scale = ((w - 24.0) / W).min((h - 24.0) / 260.0).min(1.0).max(0.1);
    s.append_at(card, (w - W * scale) / 2.0, (h - 260.0 * scale) / 2.0, scale);
}

/// CRT scanlines drawn over a region.
pub fn scanlines(s: &mut Scene, x: f32, y: f32, w: f32, h: f32) {
    let mut yy = y + 1.0;
    while yy < y + h {
        s.line(x + 1.0, yy, x + w - 1.0, yy, 1.0, "#12000000");
        yy += 3.0;
    }
}

/// The tab a goal sends the player to, if it is not solved on the Mine screen.
pub fn goal_tab(goal: Goal) -> Option<Page> {
    match goal {
        Goal::Research(_) | Goal::RushRate(_) | Goal::Popular(_) => Some(Page::Research),
        Goal::Share(_) => Some(Page::Rigs),
        // Pool or solo is chosen where the nodes are: on the Network tab.
        Goal::PoolJoin => Some(Page::Chain),
        _ => None,
    }
}

fn header(g: &mut Game, s: &mut Scene, now: i64) {
    let en = g.en();
    let e = g.era();
    s.rect(0.0, 0.0, W, HEADER_H, 0.0, "#0A1019");
    s.line(0.0, HEADER_H, W, HEADER_H, 1.0, EDGE);
    // Era badge.
    s.rect(12.0, 14.0, 36.0, 36.0, 7.0, &mix(AMBER, "#000000", 0.5));
    s.rect(12.0, 11.0, 36.0, 36.0, 7.0, AMBER);
    s.text(30.0, 39.0, 30.0, 9, INK, &format!("{:02}", g.s.era + 1));
    let room = if e.kind == Kind::Main { 162.0 } else { 214.0 };
    let place = crate::ambience::name(crate::ambience::place(g), en);
    s.text_w(56.0, 25.0, 9.5, 2, AMBER, &format!("{} · ERA {:02}/{} · {}", e.year, g.s.era + 1, ERAS.len(), place), room + 8.0);
    s.text_w(56.0, 44.0, 14.0, 1, TEXT, e.title.get(en), room);
    s.hit_named(0.0, 0.0, 56.0 + room, HEADER_H, "goals", &g.t("Objetivos", "Goals"));
    // Wallet / counter chip.
    let (label, value, col) = match e.kind {
        Kind::Mail => (g.t("CORREOS", "EMAILS"), fmt_int(g.s.emails_total, en), CYAN),
        Kind::Chain => (g.t("CADENA", "CHAIN"), format!("{}", g.chain_valid()), CYAN),
        Kind::Rush => (g.t("BLOQUES", "BLOCKS"), fmt_int(g.s.rush_blocks, en), CYAN),
        Kind::Tempo => (g.t("PROBADOS", "TRIED"), format!("{}/{}", g.s.tempo_tried.len(), TEMPO_INTERVALS.len()), CYAN),
        Kind::Lab => (g.t("BLOQUES LAB", "LAB BLOCKS"), format!("{}", g.s.era_own + g.s.era_net), CYAN),
        Kind::Main => ("BTC".to_string(), short_btc(g.wallet_shown.max(0.0) as u64, en), AMBER),
    };
    let pulse = g.fx.iter().any(|f| matches!(f.kind, FxKind::BlockWin { .. } | FxKind::Stamp { .. }) && now - f.at < 700) || now - g.buy_flash < 250;
    let cw = 98.0;
    let cx = if e.kind == Kind::Main { W - cw - 58.0 } else { W - cw - 12.0 };
    s.rect(cx, 11.0, cw, 36.0, 7.0, if pulse { "#2A2410" } else { "#0C1420" });
    s.stroke_rect(cx + 0.5, 11.5, cw - 1.0, 35.0, 7.0, 1.0, &alpha(col, if pulse { 0.95 } else { 0.35 }));
    let waiting = if e.kind == Kind::Main { g.immature_total() } else { 0 };
    if e.kind == Kind::Main {
        s.coin(cx + 12.0, 21.0, 6.5);
        if waiting == 0 {
            s.text(cx + 22.0, 24.0, 7.5, 2, DIM, &label);
        }
    } else {
        s.text(cx + 7.0, 22.0, 7.5, 2, DIM, &label);
    }
    s.text_w(cx + cw - 7.0, 42.0, 23.0, 11, col, &value, cw - 14.0);
    if waiting > 0 {
        // What has been mined and cannot be spent yet, right by the balance.
        s.text_w(cx + cw - 7.0, 24.0, 7.5, 7, AMBER, &format!("+{} {}", short_btc(waiting, en), if en { "MATURING" } else { "MADURAN" }), cw - 26.0);
        s.hit_named(cx, 6.0, cw, 46.0, "mature:open", if en { "Maturing rewards" } else { "Recompensas madurando" });
    }
    if e.kind == Kind::Main {
        let sp = g.speed();
        s.rect(W - 54.0, 11.0, 42.0, 36.0, 7.0, "#0E2420");
        s.stroke_rect(W - 53.5, 11.5, 41.0, 35.0, 7.0, 1.0, &alpha(GREEN, 0.4));
        s.text(W - 47.0, 22.0, 7.5, 2, &alpha(GREEN, 0.7), if en { "CLOCK" } else { "RELOJ" });
        s.text_w(W - 33.0, 42.0, 23.0, 9, GREEN, &format!("×{sp}"), 36.0);
        // It is a control: touch it to choose or buy a speed. It beats when
        // the goal asks for a clock or a faster one can be afforded.
        let wants = g.current_goal().is_some_and(|i| matches!(g.era().goals[i].goal, Goal::Speed(_))) || crate::ui_pages::clock_affordable(g);
        if wants && !g.clock_open {
            let beat = if g.p.reduced { 1.0 } else { 0.5 + 0.5 * ((now as f32) / 260.0).sin().abs() };
            s.stroke_rect(W - 55.5, 9.5, 45.0, 39.0, 9.0, 2.0, &alpha(AMBER, beat));
            s.dot(W - 13.0, 12.0, 4.0, AMBER);
        }
        s.hit_named(W - 58.0, 6.0, 52.0, 46.0, "clock:open", if en { "Simulation clock" } else { "Reloj de la simulación" });
    }
}

pub fn short_btc(sat: u64, en: bool) -> String {
    let v = btc(sat);
    let s = if v >= 1e6 {
        format!("{:.2}M", v / 1e6)
    } else if v >= 10_000.0 {
        format!("{:.1}k", v / 1e3)
    } else if v >= 100.0 {
        format!("{:.0}", v)
    } else if v >= 1.0 {
        format!("{:.2}", v)
    } else {
        format!("{:.4}", v)
    };
    if en {
        s
    } else {
        s.replace('.', ",")
    }
}

/// The tab the bouncing arrow points at: where the current goal is solved,
/// and only while there is something to do there right now.
pub fn coach_tab(g: &mut Game) -> Option<Page> {
    let goal = g.era().goals[g.current_goal()?].goal;
    let tab = goal_tab(goal)?;
    let doable = match goal {
        Goal::Research(id) => RESEARCH.iter().find(|r| r.id == id).is_some_and(|r| !g.has(r.id) && g.research_req_met(r) && g.s.wallet >= g.research_cost(r)),
        Goal::RushRate(_) | Goal::Popular(_) => crate::ui_pages::research_ready(g),
        _ => true,
    };
    doable.then_some(tab)
}

fn nav(g: &mut Game, s: &mut Scene, width: f32, h: f32, now: i64) {
    let y = h - NAV_H;
    s.rect(0.0, y, width, NAV_H, 0.0, "#0A1019");
    s.line(0.0, y, width, y, 1.0, EDGE);
    let main = g.kind() == Kind::Main;
    let items: [(&str, Option<Icon>, String, Page); 7] = [
        ("tab:mine", None, g.t("Minar", "Mine"), Page::Mine),
        ("tab:rigs", Some(Icon::Chip), g.t("Equipo", "Rigs"), Page::Rigs),
        ("tab:research", Some(Icon::Flask), g.t("Investigar", "Research"), Page::Research),
        ("tab:chain", Some(Icon::Net), g.t("Red", "Network"), Page::Chain),
        ("tab:code", Some(Icon::Book), g.t("Enciclopedia", "Encyclopedia"), Page::Code),
        ("tab:achievements", Some(Icon::Trophy), g.t("Logros", "Awards"), Page::Achievements),
        ("tab:more", Some(Icon::Menu), g.t("Más", "More"), Page::More),
    ];
    let wslot = width / items.len() as f32;
    let research_ready = crate::ui_pages::research_ready(g);
    let affordable = main && crate::ui_pages::something_affordable(g);
    // Where does the current goal want the player to go?
    let wanted = coach_tab(g);
    for (j, (id, icon, label, page)) in items.iter().enumerate() {
        let x = j as f32 * wslot;
        let sel = g.page == *page
            || (*page == Page::More && matches!(g.page, Page::Films | Page::Settings | Page::Era | Page::Glossary | Page::Stats | Page::Attack | Page::Library | Page::Quizzes | Page::Voices | Page::Sources | Page::Stake))
            || (*page == Page::Mine && g.page == Page::Goals)
            || (*page == Page::Code && g.page == Page::Lesson)
            || (*page == Page::Chain && g.page == Page::Pool);
        if sel {
            s.rect(x + 3.0, y + 6.0, wslot - 6.0, NAV_H - 13.0, 9.0, "#14213A");
            s.rect(x + wslot / 2.0 - 15.0, y, 30.0, 3.0, 1.5, AMBER);
        }
        let col = if sel { AMBER } else { SOFT };
        match icon {
            Some(ic) => s.icon(*ic, x + wslot / 2.0, y + 23.0, 18.0, col),
            None => s.text(x + wslot / 2.0, y + 32.0, 27.0, 9, col, "#"),
        }
        s.text_w(x + wslot / 2.0, y + 50.0, 9.5, 6, if sel { TEXT } else { SOFT }, label, wslot - 3.0);
        let broken = *page == Page::Rigs && g.anything_down();
        let badge = match *page {
            Page::More => g.s.voice_new,
            Page::Research => research_ready,
            Page::Code => crate::ui_code::fresh(g) && g.page != Page::Code,
            Page::Rigs => affordable || broken,
            _ => false,
        };
        if badge {
            s.dot(x + wslot / 2.0 + 13.0, y + 13.0, 4.5, "#07090E");
            s.dot(x + wslot / 2.0 + 13.0, y + 13.0, 3.5, if broken { RED } else { GREEN });
        }
        // Coach arrow: bounce above the tab that solves the current goal.
        if wanted == Some(*page) && g.page != *page && g.era_card_seen {
            let b = if g.p.reduced { 0.0 } else { ((now % 900) as f32 / 900.0 * std::f32::consts::TAU).sin() * 4.0 };
            let ax = x + wslot / 2.0;
            let ay = y - 12.0 + b;
            s.poly(&[(ax - 9.0, ay - 10.0), (ax + 9.0, ay - 10.0), (ax, ay + 2.0)], AMBER);
            s.rect(ax - 3.5, ay - 22.0, 7.0, 13.0, 2.0, AMBER);
        }
        s.hit_named(x, y, wslot, NAV_H, id, label);
    }
}

fn toast(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let Some((text, at, tone)) = g.toast.clone() else { return };
    let age = now - at;
    if age > 3400 {
        g.toast = None;
        return;
    }
    let t_in = ease_out((age as f32 / 220.0).min(1.0));
    let fade = if age > 3000 { 1.0 - (age - 3000) as f32 / 400.0 } else { 1.0 };
    let lines = wrap(&text, 44);
    let hgt = if lines.len() > 1 { 52.0 } else { 40.0 };
    let y = h - NAV_H - hgt - 14.0 + (1.0 - t_in) * 30.0;
    let col = match tone {
        1 => GREEN,
        2 => RED,
        _ => CYAN,
    };
    s.rect(18.0, y, W - 36.0, hgt, 10.0, &alpha("#0C1420", 0.97 * fade));
    s.stroke_rect(18.5, y + 0.5, W - 37.0, hgt - 1.0, 10.0, 1.2, &alpha(col, fade));
    s.rect(18.0, y + 8.0, 3.0, hgt - 16.0, 1.5, &alpha(col, fade));
    if lines.len() > 1 {
        s.text_w(W / 2.0, y + 21.0, 12.0, 6, &alpha(TEXT, fade), &lines[0], W - 60.0);
        s.text_w(W / 2.0, y + 39.0, 12.0, 6, &alpha(TEXT, fade), &lines[1..].join(" "), W - 60.0);
    } else {
        s.text_w(W / 2.0, y + 25.0, 13.0, 3, &alpha(TEXT, fade), &text, W - 60.0);
    }
}

/// Celebrations that sit above any page.
fn global_fx(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let reduced = g.p.reduced;
    let en = g.en();
    let fx = g.fx.clone();
    for f in &fx {
        let t = f.t(now);
        match &f.kind {
            FxKind::BlockWin { height, text } if g.page == Page::Mine => {
                let y0 = HEADER_H + 150.0;
                let k = if reduced { 1.0 } else { ease_out_back((t * 3.0).min(1.0)) };
                let fade = if t > 0.8 { 1.0 - (t - 0.8) / 0.2 } else { 1.0 };
                if !reduced {
                    // Light rays behind the banner.
                    for i in 0..12 {
                        let a = i as f32 * 30.0 + (now % 6000) as f32 * 0.03;
                        s.push(W / 2.0, y0 + 46.0, a, 1.0);
                        s.poly(&[(0.0, 0.0), (230.0, -16.0), (230.0, 16.0)], &alpha("#FFD98A", 0.06 * fade * k));
                        s.pop();
                    }
                }
                s.push(W / 2.0, y0 + 46.0, if reduced { 0.0 } else { (1.0 - k) * -8.0 }, k.max(0.01));
                s.rect(-165.0, -46.0, 330.0, 100.0, 14.0, &alpha(&mix(AMBER, "#000000", 0.6), fade));
                s.rect(-165.0, -52.0, 330.0, 100.0, 14.0, &alpha("#1B1405", 0.98 * fade));
                s.stroke_rect(-164.0, -51.0, 328.0, 98.0, 14.0, 2.5, &alpha(AMBER, fade));
                let head = if en { format!("BLOCK FOUND · #{}", fmt_int(*height, en)) } else { format!("¡BLOQUE ENCONTRADO! · #{}", fmt_int(*height, en)) };
                s.text_w(0.0, -22.0, 12.0, 8, &alpha(AMBER, fade), &head, 300.0);
                if text.is_empty() {
                    // Per-share pool: the work was already paid, no amount.
                    s.text_w(0.0, 14.0, 22.0, 3, &alpha(TEXT, fade), if en { "By your machines" } else { "Por tus máquinas" }, 300.0);
                    s.text_w(0.0, 34.0, 10.5, 4, &alpha(SOFT, fade), if en { "for the pool · your shares are already paid" } else { "para el pool · tu trabajo ya está pagado" }, 300.0);
                } else {
                    s.text_w(0.0, if g.pool_active() { 20.0 } else { 28.0 }, if g.pool_active() { 34.0 } else { 50.0 }, 9, &alpha(TEXT, fade), text, 300.0);
                    if g.pool_active() {
                        s.text_w(0.0, 38.0, 10.0, 4, &alpha(SOFT, fade), if en { "your part of the pool's block" } else { "tu parte del bloque del pool" }, 300.0);
                    }
                }
                s.pop();
                if !reduced {
                    for i in 0..26u32 {
                        let a = hash01(i * 7 + *height as u32) * std::f32::consts::TAU;
                        let sp = 60.0 + hash01(i * 13 + 3) * 150.0;
                        let tt = (t * 1.5).min(1.0);
                        let x = W / 2.0 + a.cos() * sp * ease_out(tt);
                        let y = y0 + 40.0 + a.sin() * sp * ease_out(tt) + 190.0 * tt * tt;
                        let r = 3.0 + hash01(i + 99) * 3.5;
                        let c = if i % 3 == 0 { "#FFE08A" } else { AMBER };
                        s.dot(x, y, r, &alpha(c, (1.0 - tt) * fade));
                        s.dot(x - r * 0.3, y - r * 0.3, r * 0.35, &alpha("#FFFFFF", 0.6 * (1.0 - tt) * fade));
                    }
                }
            }
            FxKind::PoolBlock { height, text } if g.page == Page::Mine => {
                // Another member found it: a quiet banner, no rays or confetti.
                let fade = if t > 0.8 { 1.0 - (t - 0.8) / 0.2 } else { (t * 6.0).min(1.0) };
                let y0 = HEADER_H + 172.0;
                let hh = if text.is_empty() { 44.0 } else { 62.0 };
                s.rect(46.0, y0, W - 92.0, hh, 11.0, &alpha("#0A1D26", 0.97 * fade));
                s.stroke_rect(46.5, y0 + 0.5, W - 93.0, hh - 1.0, 11.0, 1.5, &alpha(CYAN, fade));
                s.icon(Icon::Net, 68.0, y0 + hh / 2.0, 16.0, &alpha(CYAN, fade));
                s.text_w(W / 2.0 + 10.0, y0 + if text.is_empty() { 27.0 } else { 23.0 }, 11.0, 8, &alpha(CYAN, fade), &format!("{} · #{}", if en { "YOUR POOL FOUND A BLOCK" } else { "TU POOL ENCONTRÓ UN BLOQUE" }, fmt_int(*height, en)), W - 150.0);
                if !text.is_empty() {
                    s.text_w(W / 2.0 + 10.0, y0 + 49.0, 22.0, 9, &alpha(TEXT, fade), text, W - 150.0);
                }
            }
            FxKind::Stale { height } if g.page == Page::Mine => {
                let fade = if t > 0.8 { 1.0 - (t - 0.8) / 0.2 } else { (t * 8.0).min(1.0) };
                let y0 = HEADER_H + 160.0;
                s.rect(30.0, y0, W - 60.0, 72.0, 12.0, &alpha("#24090E", 0.97 * fade));
                s.stroke_rect(30.5, y0 + 0.5, W - 61.0, 71.0, 12.0, 2.0, &alpha(RED, fade));
                s.text_w(W / 2.0, y0 + 28.0, 13.0, 8, &alpha(RED, fade), &format!("{} #{}", if en { "STALE BLOCK" } else { "BLOQUE HUÉRFANO" }, fmt_int(*height, en)), W - 80.0);
                let why = if g.unpatched() {
                    if en { "Your node mined on the chain that gets abandoned. Check Research." } else { "Tu nodo minó en la cadena que se abandona. Mira Investigar." }
                } else if en {
                    "Another block at this height reached the network first."
                } else {
                    "Otro bloque a esta altura llegó antes a la red."
                };
                s.text_w(W / 2.0, y0 + 52.0, 11.5, 6, &alpha(TEXT, fade), why, W - 80.0);
            }
            FxKind::Halving { height, from, to } => {
                let fade = if t > 0.85 { 1.0 - (t - 0.85) / 0.15 } else { (t * 6.0).min(1.0) };
                let y0 = h * 0.30;
                s.rect(0.0, y0, W, 130.0, 0.0, &alpha("#140F22", 0.96 * fade));
                s.line(0.0, y0, W, y0, 2.0, &alpha(PURPLE, fade));
                s.line(0.0, y0 + 130.0, W, y0 + 130.0, 2.0, &alpha(PURPLE, fade));
                s.text(W / 2.0, y0 + 46.0, 52.0, 9, &alpha(PURPLE, fade), "HALVING");
                s.text(W / 2.0, y0 + 68.0, 11.0, 4, &alpha(SOFT, fade), &format!("{} #{}", if en { "BLOCK" } else { "BLOQUE" }, fmt_int(*height, en)));
                // The reward bar splits in two.
                let split = if reduced { 1.0 } else { ease_out(((t - 0.15) * 3.0).clamp(0.0, 1.0)) };
                let bw = 150.0;
                s.rect(W / 2.0 - bw, y0 + 82.0, bw - 4.0 * split, 10.0, 3.0, &alpha(PURPLE, fade));
                s.rect(W / 2.0 + 4.0 * split, y0 + 82.0, bw - 4.0 * split, 10.0, 3.0, &alpha(PURPLE, fade * (1.0 - 0.8 * split)));
                s.text(W / 2.0, y0 + 116.0, 16.0, 3, &alpha(TEXT, fade), &format!("{} → {}", fmt_btc(*from, en), fmt_btc(*to, en)));
            }
            FxKind::Achievement { title } => {
                let k = ease_out((t * 5.0).min(1.0));
                let fade = if t > 0.85 { 1.0 - (t - 0.85) / 0.15 } else { 1.0 };
                let y = 5.0 - (1.0 - k) * 60.0;
                s.rect(34.0, y, W - 68.0, 48.0, 24.0, &alpha("#10241A", 0.98 * fade));
                s.stroke_rect(34.5, y + 0.5, W - 69.0, 47.0, 24.0, 1.5, &alpha(GREEN, fade));
                s.icon(Icon::Trophy, 60.0, y + 24.0, 22.0, &alpha(GREEN, fade));
                s.text(84.0, y + 19.0, 8.5, 2, &alpha(GREEN, fade), if en { "ACHIEVEMENT UNLOCKED" } else { "LOGRO DESBLOQUEADO" });
                s.text_w(84.0, y + 37.0, 14.0, 1, &alpha(TEXT, fade), title, W - 130.0);
            }
            FxKind::Retarget { ratio } if g.page == Page::Mine => {
                let fade = if t > 0.8 { 1.0 - (t - 0.8) / 0.2 } else { (t * 6.0).min(1.0) };
                let y0 = HEADER_H + 160.0;
                s.rect(40.0, y0, W - 80.0, 70.0, 10.0, &alpha("#0B1E26", 0.97 * fade));
                s.stroke_rect(40.5, y0 + 0.5, W - 81.0, 69.0, 10.0, 1.5, &alpha(CYAN, fade));
                s.text(W / 2.0, y0 + 24.0, 11.0, 8, &alpha(CYAN, fade), if en { "DIFFICULTY RETARGET" } else { "REAJUSTE DE DIFICULTAD" });
                let txt = if *ratio >= 1.0 {
                    format!("{} ×{:.2}", if en { "HARDER" } else { "MÁS DIFÍCIL" }, ratio)
                } else {
                    format!("{} ×{:.2}", if en { "EASIER" } else { "MÁS FÁCIL" }, ratio)
                };
                s.text(W / 2.0, y0 + 56.0, 30.0, 9, &alpha(TEXT, fade), &txt);
            }
            _ => {}
        }
    }
}

/// Era-to-era time travel overlay. Returns true while it covers the screen.
fn warp(g: &mut Game, s: &mut Scene, h: f32, now: i64) -> bool {
    let Some((from, to, t)) = g.fx.iter().find_map(|f| if let FxKind::Warp { from, to } = &f.kind { Some((from.clone(), to.clone(), f.t(now))) } else { None }) else {
        return false;
    };
    if t >= 1.0 {
        return false;
    }
    let fade = if t > 0.8 { 1.0 - (t - 0.8) / 0.2 } else { (t * 8.0).min(1.0) };
    s.rect(0.0, 0.0, W, h, 0.0, &alpha("#05070B", 0.97 * fade));
    if !g.p.reduced {
        for i in 0..40u32 {
            let y = hash01(i * 17) * h;
            let sp = 200.0 + hash01(i * 3 + 1) * 900.0;
            let x = (hash01(i * 29) * W + t * sp) % (W + 80.0) - 40.0;
            let len = 20.0 + hash01(i + 5) * 60.0;
            s.line(x, y, x + len, y, 1.5, &alpha(AMBER, 0.25 * fade));
        }
    }
    let a: f64 = from.parse().unwrap_or(2009.0);
    let b: f64 = to.parse().unwrap_or(a);
    let k = ease_out(((t - 0.1) / 0.6).clamp(0.0, 1.0)) as f64;
    let year = (a + (b - a) * k).round() as i64;
    s.text(W / 2.0, h * 0.44, 12.0, 4, &alpha(SOFT, fade), if g.en() { "TRAVELLING TO" } else { "VIAJANDO A" });
    s.text(W / 2.0, h * 0.44 + 78.0, 110.0, 9, &alpha(AMBER, fade), &year.to_string());
    true
}

fn era_card(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let en = g.en();
    let e = g.era();
    s.rect(0.0, 0.0, W, h, 0.0, "#EA050709");
    let y = 64.0;
    let ph = (h - 130.0).min(640.0);
    s.rect(16.0, y, W - 32.0, ph, 12.0, "#0D1522");
    s.stroke_rect(16.5, y + 0.5, W - 33.0, ph - 1.0, 12.0, 1.5, AMBER);
    s.text(32.0, y + 66.0, 76.0, 10, AMBER, e.year);
    s.text(W - 32.0, y + 34.0, 10.0, 7, DIM, &format!("ERA {:02}/{}", g.s.era + 1, ERAS.len()));
    let kind = match e.kind {
        Kind::Mail => "HASHCASH",
        Kind::Chain | Kind::Rush | Kind::Tempo => if en { "WORKSHOP" } else { "TALLER" },
        Kind::Lab => if en { "TEST LAB" } else { "LABORATORIO" },
        Kind::Main => "MAINNET",
    };
    s.text(W - 32.0, y + 52.0, 10.0, 7, GREEN, kind);
    let mut yy = s.para(32.0, y + 100.0, 21.0, 25.0, 28, 2, TEXT, e.title.get(en)) + 2.0;
    let room = ((y + ph - 62.0 - e.goals.len() as f32 * 23.0 - 50.0 - yy) / 17.0).floor().max(4.0) as usize;
    yy = s.para(32.0, yy, 12.0, 17.0, 52, room, SOFT, e.story.get(en)) + 10.0;
    s.line(32.0, yy - 8.0, W - 32.0, yy - 8.0, 1.0, EDGE);
    s.text(32.0, yy + 8.0, 9.5, 2, GREEN, if en { "YOUR GOALS" } else { "TUS OBJETIVOS" });
    yy += 28.0;
    let by = y + ph - 62.0;
    for (i, gd) in e.goals.iter().enumerate() {
        if yy > by - 10.0 {
            break;
        }
        s.rect(32.0, yy - 12.0, 18.0, 18.0, 4.0, AMBER_D);
        s.text(41.0, yy + 2.0, 12.0, 8, AMBER, &format!("{}", i + 1));
        s.text_w(58.0, yy + 2.0, 12.5, 1, TEXT, gd.title.get(en), W - 92.0);
        yy += 23.0;
    }
    let _ = now;
    match e.film {
        Some(f) => {
            // The film is there for whoever wants it; the chapter does not wait for it.
            let half = (W - 64.0 - 8.0) / 2.0;
            let seen = g.p.seen.iter().any(|x| x == f);
            s.button(32.0, by, half, 46.0, if en { "Watch the film" } else { "Ver el vídeo" }, &format!("film:{f}"), if seen { Btn::Plain } else { Btn::Go });
            s.button(32.0 + half + 8.0, by, half, 46.0, if en { "Play" } else { "Jugar" }, "era_card_ok", Btn::Hot);
        }
        None => s.button(32.0, by, W - 64.0, 46.0, if en { "Let's go" } else { "Empezar" }, "era_card_ok", Btn::Hot),
    }
}

fn away_modal(g: &mut Game, s: &mut Scene, h: f32, _now: i64) {
    let en = g.en();
    let Some(a) = g.away.clone() else { return };
    s.rect(0.0, 0.0, W, h, 0.0, "#E6050709");
    let main = g.kind() == Kind::Main;
    let broke = a.down_s >= 60.0 || a.partial_s >= 60.0;
    // Figures, two to a row.
    let mut tiles: Vec<(String, String, &str)> = Vec::new();
    // What went wrong, one line each.
    let mut log: Vec<(Icon, String, String, &str)> = Vec::new();
    if main {
        let passed = a.h1.saturating_sub(a.h0);
        tiles.push((g.t("BLOQUES QUE PASARON", "BLOCKS THAT WENT BY"), fmt_int(passed, en), TEXT));
        tiles.push((g.t("TRANSACCIONES ≈", "TRANSACTIONS ≈"), fmt_int((chain_txs(a.h1) - chain_txs(a.h0)).max(0.0) as u64, en), CYAN));
        if a.pooled || a.pool_blocks > 0 {
            tiles.push((g.t("BLOQUES DE TU POOL", "YOUR POOL'S BLOCKS"), fmt_int(a.pool_blocks, en), CYAN));
            tiles.push((g.t("LOS ENCONTRASTE TÚ", "FOUND BY YOU"), fmt_int(a.found, en), AMBER));
        } else {
            tiles.push((g.t("TUS BLOQUES", "YOUR BLOCKS"), fmt_int(a.own, en), AMBER));
            tiles.push((g.t("HUÉRFANOS", "STALE"), fmt_int(a.stale, en), if a.stale > 0 { RED } else { SOFT }));
        }
        tiles.push((g.t("REAJUSTES", "RETARGETS"), a.retargets.to_string(), PURPLE));
        tiles.push((g.t("ALTURA", "HEIGHT"), format!("#{}", fmt_int(a.h1, en)), SOFT));
        if a.outages > 0 || a.outage {
            log.push((Icon::Bolt, g.t("Apagones", "Power cuts"), a.outages.max(1).to_string(), RED));
        }
        if a.net_outs > 0 {
            log.push((Icon::Net, g.t("Cortes de internet", "Internet outages"), a.net_outs.to_string(), RED));
        }
        if a.node_fault {
            log.push((Icon::Net, g.t("El nodo se cayó", "The node went down"), if g.s.node_down { g.t("sigue caído", "still down") } else { g.t("ya en marcha", "back up") }, RED));
        }
        if a.dev_faults > 0 {
            log.push((Icon::Chip, g.t("Mineros que se pararon", "Miners that stopped"), a.dev_faults.to_string(), RED));
        }
        if a.auto > 0 {
            log.push((Icon::Shield, g.t("Reinicios del watchdog", "Watchdog restarts"), a.auto.to_string(), GREEN));
        }
        if a.down_s >= 60.0 {
            log.push((Icon::Clock, g.t("Tiempo sin minar nada", "Time with nothing mining"), fmt_duration(a.down_s, en), RED));
        }
        if a.partial_s >= 60.0 {
            log.push((Icon::Clock, g.t("Tiempo con mineros parados", "Time with miners stopped"), fmt_duration(a.partial_s, en), RED));
        }
        if a.seconds >= g.offline_cap() - 1.0 {
            log.push((Icon::Clock, g.t("Límite: tus máquinas solo trabajan un tiempo sin ti", "Limit: your machines only work so long without you"), String::new(), "#E0A070"));
        }
        if log.is_empty() {
            log.push((Icon::Check, g.t("Sin averías: todo siguió en marcha", "No faults: everything kept running"), String::new(), GREEN));
        }
    } else {
        tiles.push((g.t("SELLOS / BLOQUES AUTOMÁTICOS", "AUTOMATIC STAMPS / BLOCKS"), fmt_int(a.emails.max(a.own + a.net), en), CYAN));
        tiles.push((g.t("REAJUSTES", "RETARGETS"), a.retargets.to_string(), PURPLE));
    }
    let rows = tiles.len().div_ceil(2) as f32;
    let ph = 128.0 + rows * 52.0 + if main { 12.0 + log.len() as f32 * 22.0 + 12.0 + 66.0 } else { 0.0 } + if a.halving { 26.0 } else { 0.0 } + 62.0;
    let y = ((h - ph) / 2.0).max(24.0);
    let (px, pw) = (18.0, W - 36.0);
    let edge = if broke { RED } else { GREEN };
    s.rect(px, y + 4.0, pw, ph, 14.0, "#03050A");
    s.rect(px, y, pw, ph, 14.0, "#0D1522");
    s.stroke_rect(px + 0.5, y + 0.5, pw - 1.0, ph - 1.0, 14.0, 1.5, edge);
    s.rect(px, y, pw, 5.0, 3.0, edge);
    s.text(W / 2.0, y + 30.0, 10.0, 4, edge, if en { "WELCOME BACK" } else { "BIENVENIDO DE VUELTA" });
    s.text(W / 2.0, y + 74.0, 44.0, 9, TEXT, &fmt_duration(a.seconds, en));
    let sub = if !main {
        (if en { "the workshop kept going" } else { "el taller siguió funcionando" }).to_string()
    } else {
        format!("{} · {} ×{} · {}", if en { "away" } else { "fuera" }, if en { "clock" } else { "reloj" }, a.speed, if broke { if en { "something went down" } else { "algo se cayó" } } else if en { "your machines kept working" } else { "tus máquinas siguieron trabajando" })
    };
    s.text_w(W / 2.0, y + 96.0, 10.5, 4, SOFT, &sub, pw - 30.0);
    let mut yy = y + 112.0;
    let tw = (pw - 28.0 - 8.0) / 2.0;
    for (i, (label, value, col)) in tiles.iter().enumerate() {
        let tx = px + 14.0 + (i % 2) as f32 * (tw + 8.0);
        s.lcd(tx, yy + (i / 2) as f32 * 52.0, tw, 46.0, label, value, col);
    }
    yy += rows * 52.0;
    if main {
        yy += 6.0;
        s.line(px + 14.0, yy, px + pw - 14.0, yy, 1.0, "#1D2B42");
        yy += 18.0;
        for (icon, label, value, col) in &log {
            s.icon(*icon, px + 24.0, yy - 4.0, 11.0, col);
            s.text_w(px + 38.0, yy, 11.5, 0, if value.is_empty() { col } else { SOFT }, label, pw - 150.0);
            s.text(px + pw - 16.0, yy, 12.0, 7, col, value);
            yy += 22.0;
        }
        yy += 4.0;
    }
    if a.halving {
        s.text(W / 2.0, yy + 8.0, 13.0, 3, PURPLE, if en { "A halving happened!" } else { "¡Hubo un halving!" });
        yy += 26.0;
    }
    if main {
        s.rect(px + 14.0, yy, pw - 28.0, 58.0, 8.0, "#151006");
        s.stroke_rect(px + 14.5, yy + 0.5, pw - 29.0, 57.0, 8.0, 1.0, &alpha(AMBER, 0.5));
        s.coin(px + 32.0, yy + 29.0, 11.0);
        s.text(W / 2.0, yy + 17.0, 8.5, 4, &alpha(AMBER, 0.8), if a.pool > 0 && a.pool * 2 >= a.earned { if en { "BTC PAID BY YOUR POOL" } else { "BTC QUE TE PAGÓ EL POOL" } } else if en { "BTC YOU EARNED" } else { "BTC QUE GANASTE" });
        s.text_w(W / 2.0, yy + 48.0, 32.0, 9, AMBER, &format!("+{}", fmt_btc(a.earned, en)), pw - 90.0);
        yy += 66.0;
    }
    s.button(px + 14.0, yy + 2.0, pw - 28.0, 46.0, if en { "Back to work" } else { "A trabajar" }, "away_ok", Btn::Hot);
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------
fn ok(b: bool, yes: &str) -> String {
    if b { yes } else { "deny" }.to_string()
}

/// The smallest touch target, in panel units (about 48 dp on a phone).
pub const MIN_TOUCH: f32 = 48.0;

/// The control under a finger. One drawn smaller than a fingertip also
/// answers just outside its edge, up to `MIN_TOUCH` across, as long as that
/// spot belongs to nothing else: to no control, or only to the background
/// the small one sits on. A neighbour never loses a tap to it.
pub fn hit_index(hits: &[Hit], x: f32, y: f32) -> Option<usize> {
    let small = |b: &Hit| b.w < MIN_TOUCH || b.h < MIN_TOUCH;
    let exact = hits.iter().rposition(|b| b.has(x, y));
    if exact.is_some_and(|e| small(&hits[e])) {
        return exact;
    }
    let mut best: Option<(usize, f32)> = None;
    for (i, b) in hits.iter().enumerate().skip(exact.map_or(0, |e| e + 1)) {
        if b.w <= 0.0 || b.h <= 0.0 || !small(b) {
            continue;
        }
        let (px, py) = (((MIN_TOUCH - b.w) / 2.0).max(0.0), ((MIN_TOUCH - b.h) / 2.0).max(0.0));
        if x < b.x - px || x >= b.x + b.w + px || y < b.y - py || y >= b.y + b.h + py {
            continue;
        }
        if exact.is_some_and(|e| !hits[e].has(b.x + b.w / 2.0, b.y + b.h / 2.0)) {
            continue;
        }
        let dx = (b.x - x).max(x - (b.x + b.w)).max(0.0);
        let dy = (b.y - y).max(y - (b.y + b.h)).max(0.0);
        let d = dx * dx + dy * dy;
        // On a tie the one drawn later, on top, wins.
        if best.is_none_or(|(_, least)| d <= least) {
            best = Some((i, d));
        }
    }
    best.map(|(i, _)| i).or(exact)
}

pub fn press(g: &mut Game, x: f32, y: f32, now: i64) -> String {
    let was_catching_up = g.catchup_active();
    g.tick(now);
    let Some(hit) = hit_index(&g.hits, x, y).map(|i| g.hits[i].clone()) else { return String::new() };
    let id = hit.id.as_str();
    if was_catching_up || g.catchup_active() || id == "catchup_boost" {
        if g.catchup_active() && id == "catchup_boost" {
            g.catchup_boost();
            return "click".into();
        }
        return String::new();
    }
    match id {
        "atk:hashrate" => {
            g.attack.slider_width = None;
            ok(crate::attack::select_slider(g, f64::from((x - hit.x) / hit.w)), "click")
        }
        "offline_ticks" => {
            g.p.offline_ticks = [100, 500, 2000, 10000, 20000].into_iter().find(|n| *n > g.p.offline_ticks).unwrap_or(100);
            g.save_prefs();
            "click".into()
        }
        "ui_interval" => {
            g.p.ui_interval_ms = [16, 33, 50, 100, 250].into_iter().find(|n| *n > g.p.ui_interval_ms).unwrap_or(16);
            g.save_prefs();
            "settings".into()
        }
        "orientation" => {
            g.p.orientation = (g.p.orientation + 1) % 3;
            g.save_prefs();
            "settings".into()
        }
        "hash" => {
            let r = g.tap(x, y, now);
            if now - g.last_saved > 4000 {
                g.save(now);
            }
            r.to_string()
        }
        "era_card_ok" => {
            g.era_card_seen = true;
            g.overlay_scroll = 0.0;
            g.goal_flash = now;
            "click".into()
        }
        #[cfg(not(feature = "no_donations"))]
        "donate" => {
            g.donate_open = !DONATION_BTC.is_empty();
            if g.donate_open {
                g.overlay_scroll = 0.0;
            }
            "click".into()
        }
        #[cfg(not(feature = "no_donations"))]
        "donate:ok" => {
            g.donate_open = false;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        #[cfg(not(feature = "no_donations"))]
        "donate:copy" => format!("copy:{DONATION_BTC}"),
        #[cfg(not(feature = "no_donations"))]
        "donate:pay" => format!("url:bitcoin:{DONATION_BTC}"),
        "mature:open" => {
            g.mature_open = true;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "mature:ok" => {
            g.mature_open = false;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "halving_ok" => {
            g.halving_card = None;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "away_ok" => {
            g.away = None;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "clock:open" => {
            g.clock_open = true;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "clock:close" => {
            g.clock_open = false;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "node:later" => {
            g.node_box_hidden = true;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "notify_test" => {
            let (title, text) = (g.t("Aviso de prueba", "Test alert"), g.t("Así te avisará Spam to Sats cuando algo se pare en tu granja.", "This is how Spam to Sats will tell you when something stops at your farm."));
            format!("notify:test:{title}\n{text}")
        }
        "blk:close" => {
            g.block_info = None;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "tab:mine" => nav_to(g, Page::Mine),
        "tab:rigs" => nav_to(g, Page::Rigs),
        "tab:research" => nav_to(g, Page::Research),
        "tab:chain" => nav_to(g, Page::Chain),
        "tab:more" => nav_to(g, Page::More),
        "tab:code" => nav_to(g, Page::Code),
        "tab:achievements" => nav_to(g, Page::Achievements),
        "goals" => nav_to(g, Page::Goals),
        "achievements" => nav_to(g, Page::Achievements),
        "films" => nav_to(g, Page::Films),
        "settings" => nav_to(g, Page::Settings),
        "eralog" => {
            g.overlay_scroll = 0.0;
            nav_to(g, Page::Era)
        }
        "glossary" => nav_to(g, Page::Glossary),
        "ms:next" => {
            g.ms_phase = 1;
            g.ms_at = now;
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "ms:close" => {
            g.ms_close(now);
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "luck:close" => {
            g.luck_close(now);
            g.overlay_scroll = 0.0;
            "click".into()
        }
        "stats" => nav_to(g, Page::Stats),
        "attacklab" => nav_to(g, Page::Attack),
        "library" => nav_to(g, Page::Library),
        "quizzes" => nav_to(g, Page::Quizzes),
        "voices" => {
            // Straight to the one that has just arrived.
            g.voice_mark = if g.s.voice_new { g.s.voices.last().cloned() } else { None };
            g.voice_jump = g.voice_mark.is_some();
            nav_to(g, Page::Voices)
        }
        "pool" => {
            if !g.pools_open() {
                return nav_to(g, Page::Rigs);
            }
            let r = nav_to(g, Page::Pool);
            // The first visit starts with the film that explains it.
            if g.p.autofilm && !g.p.seen.iter().any(|s| s == "pool") { crate::cinema::open(g, "pool", now) } else { r }
        }
        "pool:solo" => {
            g.go_solo(now);
            g.save(now);
            "click".into()
        }
        "pool:join" => {
            // The pool you used last, or the newest kind that pays fees.
            let h = g.core.height();
            let i = POOLS.iter().position(|p| p.id == g.s.pool && h >= p.height).or_else(|| (0..POOLS.len()).rev().find(|&i| h >= POOLS[i].height && POOLS[i].scheme != Scheme::Pps));
            // Among the era's real pools: the one that pays the way you
            // last chose, or else the first whose model already exists.
            let roster = pool_roster(g.era().id);
            let offered = |i: usize| (1..=4usize).find(|&n| roster[n - 1].1.iter().any(|o| o.scheme == POOLS[i].scheme));
            let pick = i.and_then(|i| offered(i).map(|n| (n, i))).or_else(|| (1..=4usize).find_map(|n| roster[n - 1].1.iter().find_map(|o| POOLS.iter().position(|p| p.scheme == o.scheme && h >= p.height)).map(|i| (n, i))));
            let done = match pick {
                Some((n, i)) => g.join_offer(n, i, now),
                None => i.is_some_and(|i| g.join_pool(i, now)),
            };
            g.save(now);
            ok(done, "buy")
        }
        "fix:all" => {
            let n = g.restart_all(now);
            if n > 0 {
                g.buy_flash = now;
                g.overlay_scroll = 0.0;
                g.toast(g.t("Todo en marcha otra vez.", "Everything is running again."), now, 1);
                g.save(now);
            }
            ok(n > 0, "buy")
        }
        "fix:node" => {
            let done = g.restart_node(now);
            if done {
                g.toast(g.t("Nodo reiniciado.", "Node restarted."), now, 1);
                g.check_achievements(now);
                g.save(now);
            }
            ok(done, "buy")
        }
        "next_era" => {
            if !g.era_complete() {
                return "deny".into();
            }
            // The era closes with its own film; travelling comes after it.
            if !g.s.visiting {
                if let Some(r) = crate::cinema::open_outro(g, now) {
                    return r;
                }
            }
            let r = g.advance_era(now);
            if r.is_empty() { "buy".into() } else { r }
        }
        "tamper" => ok(g.tamper(now), "buy"),
        "lab:home" => {
            let done = g.return_home(now);
            if done {
                g.overlay_scroll = 0.0;
            }
            ok(done, "era")
        }
        "tempo:0" | "tempo:1" | "tempo:2" | "tempo:3" => ok(g.tempo_set(id.as_bytes()[6] - b'0'), "click"),
        "chain:left" => ok(g.chain_scroll(-1), "click"),
        "chain:right" => ok(g.chain_scroll(1), "click"),
        "autodump:toggle" => {
            if !g.autodump_owned() {
                return "deny".into();
            }
            g.s.autodump_off = !g.s.autodump_off;
            g.save(now);
            "click".into()
        }
        "dump" => {
            let v = g.dump();
            if v > 0 {
                g.buy_flash = now;
                g.toast(format!("+{}", fmt_btc(v, g.en())), now, 1);
            }
            ok(v > 0, "buy")
        }
        "power" => {
            let r = g.buy_power(now);
            if r {
                g.buy_flash = now;
            }
            ok(r, "buy")
        }
        "language" => {
            g.p.lang = if g.en() { "es".into() } else { "en".into() };
            g.save_prefs();
            "click".into()
        }
        "audio" => {
            g.p.muted = !g.p.muted;
            g.save_prefs();
            format!("sound:{}", if g.p.muted { 0 } else { 1 })
        }
        "voice" => toggle(g, |p| &mut p.voice),
        "motion" => toggle(g, |p| &mut p.reduced),
        "haptics" => toggle(g, |p| &mut p.haptics),
        "awake" => toggle(g, |p| &mut p.awake),
        "ambient" => toggle(g, |p| &mut p.ambient),
        "music" => toggle(g, |p| &mut p.music),
        "autofilm" => toggle(g, |p| &mut p.autofilm),
        "fullscreen" => {
            g.p.fullscreen = !g.p.fullscreen;
            g.save_prefs();
            "sound:flags".into()
        }
        "export" => {
            g.save(now);
            "export:campaign".into()
        }
        "import" => "import:save".into(),
        "reset_ask" => {
            g.reset_at = now;
            "click".into()
        }
        "reset_yes" => {
            g.new_campaign(now);
            g.p.seen.clear();
            g.save_prefs();
            g.page = Page::Mine;
            g.scroll = 0.0;
            g.overlay_scroll = 0.0;
            g.save(now);
            crate::cinema::open(g, "postage", now)
        }
        "devtap" => {
            let (n, at) = g.dev_taps;
            let n = if now - at < 1500 { n + 1 } else { 1 };
            g.dev_taps = (n, now);
            if n >= 7 {
                g.p.dev = !g.p.dev;
                g.dev_taps = (0, 0);
                g.save_prefs();
                g.toast(if g.p.dev { g.t("Modo desarrollador activado", "Developer mode on") } else { g.t("Modo desarrollador desactivado", "Developer mode off") }, now, 0);
            }
            "click".into()
        }
        "sources" => {
            // Open on the era being played.
            let era = g.s.era;
            g.src_open(era);
            nav_to(g, Page::Sources)
        }
        "exploit:up" => g.exploit_step(true).into(),
        "exploit:down" => g.exploit_step(false).into(),
        "exploit:send" => {
            let sent = g.exploit_send(now);
            if sent {
                g.overlay_scroll = 0.0;
            }
            ok(sent, "reward")
        }
        "exploit:next" => {
            // A first touch during the animation shows the end of it.
            if g.exploit.phase == 1 && now - g.exploit.at < 7600 && !g.p.reduced {
                g.exploit.at = now - 7600;
            } else {
                g.exploit.phase = 2;
                g.exploit.at = now;
                g.overlay_scroll = 0.0;
            }
            "click".into()
        }
        "exploit:done" => {
            g.exploit_finish(now);
            g.overlay_scroll = 0.0;
            "buy".into()
        }
        "staking" => nav_to(g, Page::Stake),
        "stake:10" => ok(g.stake_add(0.10, now), "buy"),
        "stake:50" => ok(g.stake_add(0.50, now), "buy"),
        "stake:unbond" => ok(g.stake_unbond(now), "click"),
        "src:prev" | "src:next" => {
            let d = if id == "src:next" { 1 } else { -1 };
            let moved = g.src_go(g.src_view as i64 + d);
            if moved {
                g.scroll = 0.0;
            }
            ok(moved, "click")
        }
        _ => {
            if let Some(r) = id.strip_prefix("research:") {
                let done = g.buy_research(r, now);
                if done {
                    g.buy_flash = now;
                }
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("hw:").and_then(|v| v.parse::<usize>().ok()) {
                let done = g.buy_hw(i, now);
                if done {
                    g.buy_flash = now;
                    g.fx.push(crate::fx::Fx::new(FxKind::Buy, now, 500).at(x, y));
                }
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("hwmax:").and_then(|v| v.parse::<usize>().ok()) {
                let n = g.buy_hw_max(i, now);
                if n > 0 {
                    g.buy_flash = now;
                    g.fx.push(crate::fx::Fx::new(FxKind::Buy, now, 500).at(x, y));
                    g.toast(format!("+{n} {}", g.t("lotes", "lots")), now, 1);
                }
                ok(n > 0, "buy")
            } else if let Some(i) = id.strip_prefix("retire:").and_then(|v| v.parse::<usize>().ok()) {
                if !g.can_retire(i) {
                    return "deny".into();
                }
                // First tap asks; the second, within a few seconds, is final.
                if g.retire_ask.is_some_and(|(k, at)| k == i && now - at < 5000) {
                    let name = HARDWARE[i].name.get(g.en());
                    g.retire_hw(i);
                    g.fx.push(crate::fx::Fx::new(FxKind::Shake, now, 350));
                    g.toast(if g.en() { format!("{name}: retired. It hurts, and it was the right call.") } else { format!("{name}: retirado. Duele, y era lo correcto.") }, now, 0);
                    g.check_achievements(now);
                    g.save(now);
                    "buy".into()
                } else {
                    g.retire_ask = Some((i, now));
                    "click".into()
                }
            } else if let Some(rest) = id.strip_prefix("pool:at:") {
                let mut it = rest.split(':').filter_map(|v| v.parse::<usize>().ok());
                let done = match (it.next(), it.next()) {
                    (Some(node), Some(i)) => g.join_offer(node, i, now),
                    _ => false,
                };
                g.save(now);
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("pool:pick:").and_then(|v| v.parse::<usize>().ok()) {
                let done = g.join_pool(i, now);
                g.save(now);
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("fix:dev:").and_then(|v| v.parse::<usize>().ok()) {
                let done = g.restart_dev(i, now);
                if done {
                    g.check_achievements(now);
                    g.save(now);
                }
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("wd:").and_then(|v| v.parse::<usize>().ok()) {
                let done = g.buy_watchdog(i, now);
                if done {
                    g.buy_flash = now;
                    g.save(now);
                }
                ok(done, "buy")
            } else if let Some(i) = id.strip_prefix("lab:go:").and_then(|v| v.parse::<usize>().ok()) {
                ok(g.visit_lab(i, false, now), "era")
            } else if let Some(i) = id.strip_prefix("lab:new:").and_then(|v| v.parse::<usize>().ok()) {
                ok(g.visit_lab(i, true, now), "era")
            } else if let Some(v) = id.strip_prefix("speed:").and_then(|v| v.parse::<u32>().ok()) {
                let owned = g.s.speeds.contains(&v);
                let done = g.buy_speed(v, now);
                if done && !owned {
                    g.buy_flash = now;
                }
                ok(done, if owned { "click" } else { "buy" })
            } else if let Some(c) = id.strip_prefix("replay:").and_then(|v| v.parse::<u8>().ok()) {
                ok(g.replay_answer(c, now), "reward")
            } else if let Some(c) = id.strip_prefix("ms:a:").and_then(|v| v.parse::<u8>().ok()) {
                let before = g.ms_phase;
                let right = g.ms_answer(c, now);
                if g.ms_phase != before {
                    g.overlay_scroll = 0.0;
                }
                ok(right, "reward")
            } else if let Some(c) = id.strip_prefix("luck:a:").and_then(|v| v.parse::<u8>().ok()) {
                let before = g.luck_phase;
                let right = g.luck_answer(c, now);
                if g.luck_phase != before {
                    g.overlay_scroll = 0.0;
                }
                ok(right, "reward")
            } else if let Some(i) = id.strip_prefix("luckview:").and_then(|v| v.parse::<usize>().ok()) {
                if i < LUCK_QUIZ.len() {
                    g.luck_review = Some(i);
                    g.luck_phase = 0;
                    g.luck_choice = None;
                    g.luck_at = now;
                    g.page = Page::Mine;
                    g.overlay_scroll = 0.0;
                }
                "click".into()
            } else if let Some(i) = id.strip_prefix("msview:").and_then(|v| v.parse::<usize>().ok()) {
                if i < MILESTONES.len() {
                    g.ms_review = Some(i);
                    g.ms_phase = 0;
                    g.ms_choice = None;
                    g.ms_at = now;
                    g.page = Page::Mine;
                    g.overlay_scroll = 0.0;
                }
                "click".into()
            } else if let Some((n, c)) = id.strip_prefix("quiz:").and_then(|v| v.split_once(':')).and_then(|(n, c)| Some((n.parse::<usize>().ok()?, c.parse::<u8>().ok()?))) {
                ok(g.answer_quiz_n(n, c, now), "reward")
            } else if let Some(r) = id.starts_with("code:").then(|| crate::ui_code::press(g, id, now)).flatten() {
                r
            } else if let Some(h) = id.strip_prefix("blk:").and_then(|v| v.parse::<u64>().ok()) {
                g.block_info = Some((false, h, now));
                g.block_viewed_at = now;
                g.overlay_scroll = 0.0;
                "click".into()
            } else if let Some(i) = id.strip_prefix("toy:").and_then(|v| v.parse::<u64>().ok()) {
                g.block_info = Some((true, i, now));
                g.block_viewed_at = now;
                g.overlay_scroll = 0.0;
                "click".into()
            } else if let Some(f) = id.strip_prefix("filmskip:") {
                // Not now: it stays in More → Cinema.
                if crate::cinema::film(f).is_some() && !g.p.seen.iter().any(|x| x == f) {
                    g.p.seen.push(f.to_string());
                    g.save_prefs();
                }
                "click".into()
            } else if let Some(f) = id.strip_prefix("film:") {
                g.overlay_scroll = 0.0;
                crate::cinema::open(g, f, now)
            } else if let Some(i) = id.strip_prefix("src:go:").and_then(|v| v.parse::<i64>().ok()) {
                let moved = g.src_go(i);
                if moved {
                    g.scroll = 0.0;
                }
                ok(moved, "click")
            } else if let Some(u) = id.strip_prefix("url:") {
                format!("url:{u}")
            } else if let Some(i) = id.strip_prefix("info:") {
                g.info_open = if g.info_open.as_deref() == Some(i) { None } else { Some(i.to_string()) };
                "click".into()
            } else if let Some(k) = id.strip_prefix("card:toggle:") {
                g.expanded_card = if g.expanded_card.as_deref() == Some(k) { None } else { Some(k.to_string()) };
                "click".into()
            } else if let Some(p) = id.strip_prefix("mempool:").and_then(|v| v.parse::<u8>().ok()) {
                let changed = g.set_mempool_policy(p);
                if changed {
                    g.save(now);
                }
                ok(changed, "click")
            } else if let Some(c) = id.strip_prefix("dev:") {
                ok(g.dev(c, now), "buy")
            } else if let Some(i) = id.strip_prefix("sats:sell:").and_then(|v| v.parse::<usize>().ok()) {
                let value = g.sell_sats(i);
                if value > 0 {
                    g.buy_flash = now;
                    g.toast(format!("+{}", fmt_btc(value, g.en())), now, 1);
                    g.save(now);
                }
                ok(value > 0, "buy")
            } else if id.starts_with("atk:") {
                crate::attack::press(g, id, now)
            } else if id.starts_with("cine:") {
                crate::cinema::press(g, id, now)
            } else {
                String::new()
            }
        }
    }
}

fn toggle(g: &mut Game, f: impl FnOnce(&mut Prefs) -> &mut bool) -> String {
    let v = f(&mut g.p);
    *v = !*v;
    g.save_prefs();
    "click".into()
}

fn nav_to(g: &mut Game, p: Page) -> String {
    g.page = p;
    g.scroll = 0.0;
    "click".into()
}

pub fn back(g: &mut Game, now: i64) -> (bool, String) {
    if g.catchup_active() {
        return (true, String::new());
    }
    if g.donate_open {
        g.donate_open = false;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.mature_open {
        g.mature_open = false;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.clock_open {
        g.clock_open = false;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.block_info.take().is_some() {
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.page == Page::Cinema {
        let r = crate::cinema::press(g, "cine:close", now);
        return (true, r);
    }
    if g.away.is_some() {
        g.away = None;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if node_box_shown(g) {
        g.node_box_hidden = true;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.away.is_none()
        && g.era_card_seen
        && g.page != Page::Cinema
        && !exploit_shown(g)
        && g.ms_current().is_none()
        && g.halving_card.is_none()
    {
        if let Some((_, rev)) = g.luck_current() {
            if rev || g.luck_phase != 0 {
                g.luck_close(now);
                g.overlay_scroll = 0.0;
                return (true, String::new());
            } else {
                return (g.page != Page::Mine, String::new());
            }
        }
    }
    if g.halving_card.is_some() && g.page == Page::Mine && g.away.is_none() && g.era_card_seen && g.ms_current().is_none() {
        g.halving_card = None;
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    if g.page == Page::Mine && g.ms_current().is_some() && g.ms_phase != 1 {
        g.ms_close(now);
        g.overlay_scroll = 0.0;
        return (true, String::new());
    }
    g.scroll = 0.0;
    match g.page {
        Page::Mine => (false, String::new()),
        Page::Pool => {
            g.page = Page::Chain;
            (true, String::new())
        }
        Page::Lesson => {
            g.page = Page::Code;
            (true, String::new())
        }
        Page::Films | Page::Settings | Page::Era | Page::Glossary | Page::Stats | Page::Attack | Page::Library | Page::Quizzes | Page::Voices | Page::Sources | Page::Stake => {
            g.page = Page::More;
            (true, String::new())
        }
        _ => {
            g.page = Page::Mine;
            (true, String::new())
        }
    }
}

/// The author's donation address: to copy, or to open in a wallet.
#[cfg(not(feature = "no_donations"))]
fn donate_card(g: &mut Game, s: &mut Scene, h: f32) {
    let en = g.en();
    let text = if en {
        "Spam to Sats is free, has no ads and its code is open. If it taught you something and you want to say thanks, this is the author's address. It changes nothing in the game."
    } else {
        "Spam to Sats es gratis, no tiene anuncios y su código es abierto. Si te ha enseñado algo y quieres dar las gracias, esta es la dirección del autor. No cambia nada en el juego."
    };
    let lines = wrap(text, 44);
    // The address in rows of 22 characters, so it can be read and checked.
    let chars: Vec<char> = DONATION_BTC.chars().collect();
    let rows: Vec<String> = chars.chunks(22).map(|c| c.iter().collect()).collect();
    // Hide a stale QR if the address is edited without regenerating its matrix.
    let show_qr = crate::donation_qr::ADDRESS == DONATION_BTC;
    let qr_size = (crate::donation_qr::SIZE + 8) as f32 * 4.0;
    let qr_space = if show_qr { qr_size + 12.0 } else { 0.0 };
    let ph = 96.0 + lines.len() as f32 * 17.0 + 22.0 + rows.len() as f32 * 20.0 + 26.0 + 3.0 * 50.0 + 10.0 + qr_space;
    let y = ((h - ph) / 2.0).floor().max(12.0);
    s.rect(0.0, 0.0, W, h, 0.0, "#EA050709");
    s.rect(18.0, y + 4.0, W - 36.0, ph, 14.0, "#03050A");
    s.rect(18.0, y, W - 36.0, ph, 14.0, "#0D1522");
    s.stroke_rect(18.5, y + 0.5, W - 37.0, ph - 1.0, 14.0, 1.5, AMBER);
    s.text(34.0, y + 28.0, 9.5, 2, AMBER, if en { "DONATIONS · BITCOIN" } else { "DONACIONES · BITCOIN" });
    s.text_w(34.0, y + 58.0, 22.0, 1, TEXT, if en { "Thank the author" } else { "Dar las gracias al autor" }, W - 68.0);
    let mut yy = y + 84.0;
    for l in &lines {
        s.text_w(34.0, yy, 12.0, 0, SOFT, l, W - 68.0);
        yy += 17.0;
    }
    yy += 8.0;
    if show_qr {
        let x = (W - qr_size) / 2.0;
        s.rect(x, yy, qr_size, qr_size, 0.0, "#FFFFFF");
        for (row, bits) in crate::donation_qr::ROWS.iter().enumerate() {
            for col in 0..crate::donation_qr::SIZE {
                if bits & (1u64 << col) != 0 {
                    s.rect(x + (col + 4) as f32 * 4.0, yy + (row + 4) as f32 * 4.0, 4.0, 4.0, 0.0, "#000000");
                }
            }
        }
        yy += qr_space;
    }
    s.rect(34.0, yy, W - 68.0, rows.len() as f32 * 20.0 + 14.0, 8.0, "#0A111C");
    s.stroke_rect(34.5, yy + 0.5, W - 69.0, rows.len() as f32 * 20.0 + 13.0, 8.0, 1.0, "#2B3B56");
    for (k, r) in rows.iter().enumerate() {
        s.text(W / 2.0, yy + 22.0 + k as f32 * 20.0, 14.0, 4, AMBER, r);
    }
    yy += rows.len() as f32 * 20.0 + 26.0;
    s.button(34.0, yy, W - 68.0, 44.0, if en { "Copy the address" } else { "Copiar la dirección" }, "donate:copy", Btn::Hot);
    s.button(34.0, yy + 50.0, W - 68.0, 44.0, if en { "Open in my wallet" } else { "Abrir en mi monedero" }, "donate:pay", Btn::Plain);
    s.button(34.0, yy + 100.0, W - 68.0, 44.0, if en { "Close" } else { "Cerrar" }, "donate:ok", Btn::Plain);
}

/// Where the rewards you cannot spend yet are, and when each can be spent.
fn mature_card(g: &mut Game, s: &mut Scene, h: f32, _now: i64) {
    let en = g.en();
    let height = g.core.height();
    let per_block = g.block_interval() / f64::from(g.speed());
    let mut rows: Vec<(u64, u64)> = g.s.immature.clone();
    rows.sort_by_key(|(at, _)| *at);
    let shown = rows.len().min(6);
    let text = if en {
        "A block's reward cannot be spent until there are 100 blocks on top of it. If the chain were reorganised and your block left out, coins already spent would vanish from every payment made with them. The rule has been in Bitcoin since its first version, and nothing gets around it: not hardware, not research, not the clock."
    } else {
        "La recompensa de un bloque no se puede gastar hasta que tiene 100 bloques encima. Si la cadena se reorganizara y tu bloque quedara fuera, unas monedas ya gastadas desaparecerían de todos los pagos hechos con ellas. La regla está en Bitcoin desde su primera versión y nada se la salta: ni el hardware, ni la investigación, ni el reloj."
    };
    let lines = wrap(text, 44);
    let ph = 150.0 + shown as f32 * 22.0 + if rows.len() > shown { 18.0 } else { 0.0 } + lines.len() as f32 * 17.0 + 78.0;
    let y = ((h - ph) / 2.0).max(40.0);
    s.rect(0.0, 0.0, W, h, 0.0, "#EA050709");
    s.rect(18.0, y + 4.0, W - 36.0, ph, 14.0, "#03050A");
    s.rect(18.0, y, W - 36.0, ph, 14.0, "#0D1522");
    s.stroke_rect(18.5, y + 0.5, W - 37.0, ph - 1.0, 14.0, 1.5, AMBER);
    s.text(34.0, y + 28.0, 9.5, 2, AMBER, &format!("{} · COINBASE_MATURITY = 100", if en { "MATURITY" } else { "MADUREZ" }));
    s.text_w(34.0, y + 58.0, 22.0, 1, TEXT, if en { "Mined, not spendable yet" } else { "Minado, aún sin poder gastar" }, W - 68.0);
    let bw = W - 68.0;
    let half = (bw - 8.0) / 2.0;
    s.lcd(34.0, y + 72.0, half, 46.0, if en { "SPENDABLE NOW" } else { "GASTABLE YA" }, &short_btc(g.s.wallet, en), GREEN);
    s.lcd(34.0 + half + 8.0, y + 72.0, half, 46.0, if en { "MATURING" } else { "MADURANDO" }, &short_btc(g.immature_total(), en), AMBER);
    let mut yy = y + 140.0;
    s.text(34.0, yy - 6.0, 8.5, 2, SOFT, if en { "REWARD" } else { "RECOMPENSA" });
    s.text(34.0 + bw, yy - 6.0, 8.5, 7, SOFT, if en { "SPENDABLE AT BLOCK · IN ABOUT" } else { "GASTABLE EN EL BLOQUE · DENTRO DE" });
    yy += 8.0;
    for (at, sat) in rows.iter().take(shown) {
        let ready = at + crate::game::COINBASE_MATURITY;
        let left = ready.saturating_sub(height);
        s.text(34.0, yy + 4.0, 11.5, 2, AMBER, &fmt_btc(*sat, en));
        s.text_w(34.0 + bw, yy + 4.0, 11.0, 7, TEXT, &format!("#{} · {}", fmt_int(ready, en), if left == 0 { (if en { "now" } else { "ya" }).to_string() } else { format!("{left} {} ≈ {}", if en { "blocks" } else { "bloques" }, fmt_duration(left as f64 * per_block, en)) }), bw - 120.0);
        s.seg_bar(34.0, yy + 9.0, bw, 3.0, 1.0 - (left as f32 / crate::game::COINBASE_MATURITY as f32).clamp(0.0, 1.0), 40, AMBER);
        yy += 22.0;
    }
    if rows.len() > shown {
        s.text(34.0, yy + 4.0, 9.5, 2, DIM, &format!("+ {} {}", rows.len() - shown, if en { "more, later" } else { "más, después" }));
        yy += 18.0;
    }
    yy += 12.0;
    for l in &lines {
        s.text_w(34.0, yy, 12.0, 0, SOFT, l, W - 68.0);
        yy += 17.0;
    }
    s.button(34.0, y + ph - 60.0, W - 68.0, 44.0, if en { "Understood" } else { "Entendido" }, "mature:ok", Btn::Plain);
}

fn halving_card(g: &mut Game, s: &mut Scene, h: f32, _now: i64) {
    let en = g.en();
    let Some((height, from, to)) = g.halving_card else { return };
    let k = height / 210_000;
    // What has been issued up to this block, and what is left of the 21 million.
    let (mut issued, mut sub) = (0u64, 5_000_000_000u64);
    for _ in 0..k {
        issued += 210_000 * sub;
        sub /= 2;
    }
    let left = 2_099_999_997_690_000u64.saturating_sub(issued);
    let text = if en {
        format!("Every 210,000 blocks the new bitcoin in each block is cut in half. Your machines do the same work as a block ago and the subsidy pays half. {} have been issued already; {} are left, spread over more than a century. What makes up for it, little by little, is the fees.", fmt_btc(issued, en), fmt_btc(left, en))
    } else {
        format!("Cada 210.000 bloques, el bitcoin nuevo de cada bloque se parte por la mitad. Tus máquinas hacen el mismo trabajo que hace un bloque y el subsidio paga la mitad. Ya se han emitido {}; quedan {}, repartidos en más de un siglo. Lo que lo compensa, poco a poco, son las comisiones.", fmt_btc(issued, en), fmt_btc(left, en))
    };
    let lines = wrap(&text, 42);
    let ph = 196.0 + lines.len() as f32 * 18.0 + 70.0;
    let y = ((h - ph) / 2.0).max(40.0);
    s.rect(0.0, 0.0, W, h, 0.0, "#EA050709");
    s.rect(18.0, y + 4.0, W - 36.0, ph, 14.0, "#03050A");
    s.rect(18.0, y, W - 36.0, ph, 14.0, "#0D1522");
    s.stroke_rect(18.5, y + 0.5, W - 37.0, ph - 1.0, 14.0, 1.5, PURPLE);
    s.text(34.0, y + 28.0, 9.5, 2, PURPLE, &format!("HALVING {} · {} #{} · {}", k, if en { "BLOCK" } else { "BLOQUE" }, fmt_int(height, en), crate::code::halving_year(k, en)));
    s.text_w(34.0, y + 60.0, 24.0, 1, TEXT, if en { "The reward is cut in half" } else { "La recompensa se parte en dos" }, W - 68.0);
    // Before and after, to scale.
    let bw = W - 68.0;
    s.text(34.0, y + 90.0, 9.0, 2, SOFT, if en { "BEFORE" } else { "ANTES" });
    s.rect(34.0, y + 96.0, bw, 16.0, 4.0, &alpha(PURPLE, 0.45));
    s.text_w(34.0 + bw - 8.0, y + 108.5, 11.0, 7, TEXT, &fmt_btc(from, en), bw - 16.0);
    s.text(34.0, y + 134.0, 9.0, 2, PURPLE, if en { "FROM NOW ON" } else { "DESDE AHORA" });
    s.rect(34.0, y + 140.0, bw, 16.0, 4.0, "#1A1630");
    s.rect(34.0, y + 140.0, bw / 2.0, 16.0, 4.0, PURPLE);
    s.text_w(34.0 + bw / 2.0 - 8.0, y + 152.5, 11.0, 7, INK, &fmt_btc(to, en), bw / 2.0 - 16.0);
    let mut yy = y + 186.0;
    for l in &lines {
        s.text_w(34.0, yy, 12.5, 0, SOFT, l, W - 68.0);
        yy += 18.0;
    }
    s.button(34.0, y + ph - 60.0, W - 68.0, 44.0, if en { "Understood" } else { "Entendido" }, "halving_ok", Btn::Plain);
}

/// A replayed chapter is finished: go back, or pick another one.
fn replay_done_card(g: &mut Game, s: &mut Scene, h: f32, _now: i64) {
    let en = g.en();
    let main = g.kind() == Kind::Main;
    let text = if main {
        g.t("Has completado otra vez este capítulo. Aquí ya no queda nada por ganar: ni logros, ni máquinas, ni mejoras. Mientras tanto tu campaña ha seguido minando.", "You have completed this chapter again. There is nothing left to earn here: no awards, no machines, no upgrades. Meanwhile your campaign has kept mining.")
    } else {
        g.t("Has completado otra vez este laboratorio. Aquí ya no queda nada por ganar: ni logros ni mejoras. Mientras tanto tu campaña ha seguido su curso.", "You have completed this lab again. There is nothing left to earn here: no awards, no upgrades. Meanwhile your campaign has carried on.")
    };
    let lines = wrap(&text, 40);
    let ph = 132.0 + lines.len() as f32 * 19.0 + 118.0;
    let y = ((h - ph) / 2.0).max(40.0);
    s.rect(0.0, 0.0, W, h, 0.0, "#EA050709");
    s.rect(18.0, y + 4.0, W - 36.0, ph, 14.0, "#03050A");
    s.rect(18.0, y, W - 36.0, ph, 14.0, "#0D1522");
    s.stroke_rect(18.5, y + 0.5, W - 37.0, ph - 1.0, 14.0, 1.5, PURPLE);
    s.dot(W / 2.0, y + 48.0, 26.0, &alpha(PURPLE, 0.16));
    s.ring(W / 2.0, y + 48.0, 26.0, 2.0, PURPLE);
    s.icon(Icon::Check, W / 2.0, y + 48.0, 22.0, PURPLE);
    s.text_w(W / 2.0, y + 104.0, 17.0, 9, TEXT, if main { if en { "CHAPTER REPLAYED" } else { "EPISODIO REJUGADO" } } else if en { "LAB REPLAYED" } else { "LABORATORIO REJUGADO" }, W - 70.0);
    let mut yy = y + 132.0;
    for l in &lines {
        s.text_w(W / 2.0, yy, 12.5, 3, SOFT, l, W - 70.0);
        yy += 19.0;
    }
    s.button(34.0, y + ph - 112.0, W - 68.0, 46.0, if en { "Back to the campaign" } else { "Volver a la campaña" }, "lab:home", Btn::Go);
    s.button(34.0, y + ph - 56.0, W - 68.0, 40.0, if en { "Play another chapter" } else { "Jugar otro capítulo" }, "eralog", Btn::Plain);
}

/// The attacker's terminal covers the Mine screen until the attack is done.
pub fn exploit_shown(g: &Game) -> bool {
    g.exploit_pending() && g.away.is_none() && g.era_card_seen && g.page == Page::Mine
}

/// Only a slider under the pointer captures movement before the scroll gesture.
pub fn begin_slide(g: &mut Game, x: f32, y: f32) -> bool {
    g.attack.slider_width = None;
    if g.catchup_active() || g.page != Page::Attack || g.attack.phase != crate::attack::Phase::Setup || g.overlay_max_scroll > 0.0 {
        return false;
    }
    let Some(hit) = g.hits.iter().rev().find(|b| b.has(x, y)).cloned() else { return false };
    if hit.id != "atk:hashrate" || hit.w <= 0.0 || !crate::attack::select_slider(g, f64::from((x - hit.x) / hit.w)) {
        return false;
    }
    g.attack.slider_width = Some(hit.w);
    true
}

/// A sideways slide: adjusts a captured slider, scrubs a film, or moves a chain.
pub fn slide(g: &mut Game, dx: f32, done: bool, now: i64) -> String {
    if g.catchup_active() || g.overlay_max_scroll > 0.0 {
        return String::new();
    }
    match g.page {
        Page::Cinema => crate::cinema::scrub(g, dx, done, now),
        Page::Mine if g.away.is_none() && g.era_card_seen => {
            // The finger was sliding the row, not asking about a block.
            if dx != 0.0 && g.block_info.is_some_and(|(_, _, at)| now - at < 700) {
                g.block_info = None;
            }
            if g.chain_slide(dx, done) || g.race_slide(dx, done) { "click".into() } else { String::new() }
        }
        Page::Sources => {
            if g.src_slide(dx, done) { "click".into() } else { String::new() }
        }
        Page::Attack => {
            crate::attack::slide(g, dx, done);
            String::new()
        }
        _ => String::new(),
    }
}
pub fn drag(g: &mut Game, dy: f32) {
    if g.catchup_active() {
        return;
    }
    if g.overlay_max_scroll > 0.0 {
        g.overlay_scroll = (g.overlay_scroll - dy).clamp(0.0, g.overlay_max_scroll);
    } else if g.page != Page::Mine && g.page != Page::Cinema {
        g.scroll = (g.scroll - dy).clamp(0.0, g.max_scroll);
    }
}
pub fn immediate(g: &Game) -> bool {
    !g.catchup_active() && g.overlay_max_scroll == 0.0 && g.halving_card.is_none() && !g.mature_open && !g.donate_open && !(g.s.visiting && g.replay_done_cached) && !exploit_shown(g) && !g.clock_open && !node_box_shown(g) && g.block_info.is_none() && g.page == Page::Mine && g.away.is_none() && g.era_card_seen && g.ms_current().is_none() && !g.fx.iter().any(|f| matches!(f.kind, FxKind::Warp { .. }))
}

/// A touched block shows its details after a moment, so that a finger that
/// was only starting to slide the row does not open them.
pub fn block_shown(g: &Game, now: i64) -> bool {
    g.page == Page::Mine && g.block_info.is_some_and(|(_, _, at)| now - at >= 160)
}

/// Who found a block that is not yours, as far as anyone can tell. A block
/// does not say who mined it: its reward simply goes to a new key. Only
/// pools make themselves known, by writing their name in the block they
/// find, and they do it because they want to. The names are the largest
/// pools of the era being played.
fn node_name(g: &mut Game, node: u8) -> String {
    let name = pool_names(g.era().id).get(node.wrapping_sub(1) as usize).copied().unwrap_or("");
    if node == 0 || name.is_empty() {
        return g.t("otro minero: el bloque no dice quién", "another miner: the block does not say who");
    }
    if g.en() { format!("{name} · it signs its blocks") } else { format!("{name} · firma sus bloques") }
}

/// Everything known about one block, on a card.
fn block_modal(g: &mut Game, s: &mut Scene, h: f32, _now: i64) {
    let en = g.en();
    let Some((toy, key, _)) = g.block_info else { return };
    let mut rows: Vec<(String, String, &str)> = Vec::new();
    let (title, status, col): (String, String, &str);
    if toy {
        let i = key as usize;
        let Some(b) = g.s.chain.get(i).cloned() else {
            g.block_info = None;
            return;
        };
        let ok = i < g.chain_valid() as usize;
        title = format!("{} #{}", if en { "BLOCK" } else { "BLOQUE" }, i + 1);
        col = if ok { GREEN } else { RED };
        status = if ok { g.t("Válido y enlazado", "Valid and linked") } else { g.t("Roto: ya no enlaza con la cadena", "Broken: it no longer links to the chain") };
        let stored = g.chain_stored_prev(i);
        let real = g.chain_prev(i);
        rows.push((g.t("Su hash", "Its hash"), b.hash.chars().take(20).collect::<String>() + "…", if ok { SOFT } else { RED }));
        rows.push((g.t("Anterior que guarda", "Previous hash it holds"), stored.clone(), if stored == real { SOFT } else { RED }));
        if stored != real {
            rows.push((g.t("Hash real del anterior", "Real hash of the one before"), real, GREEN));
        }
        rows.push(("Nonce".to_string(), fmt_int(b.nonce, en), AMBER));
        rows.push((g.t("Recompensa", "Reward"), format!("coinbase → {} · {}", if en { "you" } else { "tú" }, tx_label(&b.data)), SOFT));
        match block_payment(&b.data) {
            Some((to, amount)) if to == "you" => rows.push((g.t("Pago", "Payment"), if en { format!("you → you · {amount} BTC (reversed)") } else { format!("tú → tú · {amount} BTC (revertido)") }, RED)),
            Some((_, amount)) => rows.push((g.t("Pago", "Payment"), if en { format!("you → shop · {amount} BTC") } else { format!("tú → tienda · {amount} BTC") }, CYAN)),
            None => rows.push((g.t("Pago", "Payment"), g.t("ninguno", "none"), DIM)),
        }
        rows.push((g.t("Dificultad", "Difficulty"), g.t("hash que empiece por 00 (1 de 256)", "hash starting with 00 (1 in 256)"), SOFT));
        if b.at > 0 {
            let ago = fmt_duration((g.last_real - b.at).max(0) as f64 / 1000.0, en);
            rows.push((g.t("Minado", "Mined"), if en { format!("{ago} ago") } else { format!("hace {ago}") }, SOFT));
        }
    } else {
        let Some(b) = g.s.recent.iter().find(|r| r.height == key).copied() else {
            g.block_info = None;
            return;
        };
        let main = g.kind() == Kind::Main;
        title = format!("{} #{}", if en { "BLOCK" } else { "BLOQUE" }, fmt_int(b.height, en));
        let tip = g.core.height();
        let conf = tip.saturating_sub(b.height) + 1;
        let (st, c) = match b.who {
            1 => (g.t("Tuyo, y en la cadena", "Yours, and in the chain"), GREEN),
            5 => (g.t("Tuyo: viajando a los demás nodos", "Yours: on its way to the other nodes"), GREEN),
            6 => (g.t("Tuyo, en disputa: hay otro bloque a esta altura y decide el siguiente", "Yours, contested: another block shares this height and the next one decides"), AMBER),
            2 => (g.t("Tuyo, pero perdió la carrera: huérfano", "Yours, but it lost the race: stale"), RED),
            3 => (g.t("El bloque génesis", "The genesis block"), PURPLE),
            4 => (g.t("De tu pool", "Your pool's"), CYAN),
            _ => (g.t("De otro minero, en la cadena", "Another miner's, in the chain"), SOFT),
        };
        status = st;
        col = c;
        let by = match b.who {
            3 => "Satoshi".to_string(),
            1 | 2 | 5 if b.node == 0 => g.t("tu nodo, en solitario", "your node, solo"),
            1 | 2 | 5 | 6 => g.t("tus máquinas, publicado por tu pool", "your machines, published by your pool"),
            _ => node_name(g, b.node),
        };
        rows.push((g.t("Lo encontró", "Found by"), by, col));
        if b.who != 3 && b.at > 0.0 {
            let ago = fmt_duration((g.core.time() - b.at).max(0.0), en);
            rows.push((g.t("Encontrado", "Found"), if en { format!("{ago} ago (simulated)") } else { format!("hace {ago} (simulados)") }, SOFT));
        }
        if b.who != 3 && b.interval > 0.0 {
            rows.push((g.t("Tras el anterior", "After the one before"), fmt_duration(b.interval, en), SOFT));
        }
        if b.who != 2 {
            rows.push((g.t("Confirmaciones", "Confirmations"), if b.who == 5 || b.who == 6 { "0".to_string() } else { fmt_int(conf, en) }, if b.who == 6 { AMBER } else { SOFT }));
        }
        if main {
            let subsidy = g.core.subsidy_sat(b.height.max(1));
            rows.push((g.t("Subsidio", "Subsidy"), fmt_btc(subsidy, en), SOFT));
            if matches!(b.who, 1 | 5) && b.node == 0 {
                rows.push((g.t("Comisiones", "Fees"), fmt_btc(b.fee, en), SOFT));
                rows.push((if b.who == 5 || b.who == 6 { g.t("Cobrarás", "You will get") } else { g.t("Cobraste", "You got") }, fmt_btc(b.reward + b.fee, en), AMBER));
            } else if matches!(b.who, 1 | 4) && b.reward > 0 {
                rows.push((g.t("Tu parte", "Your part"), fmt_btc(b.reward, en), AMBER));
            } else if b.who == 2 {
                rows.push((g.t("Cobraste", "You got"), g.t("nada: no está en la cadena", "nothing: it is not in the chain"), RED));
            }
            if b.height > 0 {
                let txs = (chain_txs(b.height) - chain_txs(b.height - 1)).max(1.0);
                rows.push((g.t("Transacciones", "Transactions"), format!("≈ {} ({})", fmt_int(txs.round() as u64, en), g.t("media de la época", "average of the time")), SOFT));
            }
        }
        if let Some(m) = MILESTONES.iter().find(|m| m.height == b.height) {
            rows.push((g.t("Hito", "Milestone"), m.title.get(en).to_string(), PURPLE));
        }
    }
    s.rect(0.0, 0.0, W, h, 0.0, "#E6050709");
    s.hit_named(0.0, 0.0, W, h, "blk:close", &g.t("Cerrar", "Close"));
    let slines = wrap(&status, 40);
    let ph = 70.0 + slines.len() as f32 * 16.0 + rows.len() as f32 * 34.0 + 64.0;
    let y = ((h - ph) / 2.0).max(24.0);
    let (px, pw) = (18.0, W - 36.0);
    s.rect(px, y + 4.0, pw, ph, 14.0, "#03050A");
    s.rect(px, y, pw, ph, 14.0, "#0D1522");
    s.stroke_rect(px + 0.5, y + 0.5, pw - 1.0, ph - 1.0, 14.0, 1.5, col);
    s.text_w(px + 16.0, y + 40.0, 26.0, 10, col, &title, pw - 32.0);
    let mut yy = y + 62.0;
    for l in &slines {
        s.text(px + 16.0, yy, 12.0, 1, col, l);
        yy += 16.0;
    }
    yy += 8.0;
    for (label, value, c) in &rows {
        s.line(px + 16.0, yy - 6.0, px + pw - 16.0, yy - 6.0, 1.0, "#1D2B42");
        s.text(px + 16.0, yy + 8.0, 8.5, 2, DIM, &label.to_uppercase());
        s.text_w(px + 16.0, yy + 22.0, 12.0, 2, c, value, pw - 32.0);
        yy += 34.0;
    }
    s.button(px + 14.0, y + ph - 56.0, pw - 28.0, 42.0, if en { "Close" } else { "Cerrar" }, "blk:close", Btn::Plain);
}

/// Something is down and nothing else is asking for attention.
pub fn node_box_shown(g: &Game) -> bool {
    g.node_box() && !g.clock_open && g.page != Page::Cinema && g.away.is_none() && g.era_card_seen && g.ms_current().is_none() && g.block_info.is_none()
}

/// A box nobody can miss: something at the farm is down, and one big button
/// restarts it.
fn node_box(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let en = g.en();
    s.rect(0.0, 0.0, W, h, 0.0, "#E6050709");
    let node = g.s.node_down;
    let miners = !g.s.dev_down.is_empty();
    let blocked = g.mining_blocked() || (g.raw_rate() > 0.0 && g.my_rate() <= 0.0);
    let names = crate::ui_ops::down_names(g);
    // How much of the farm the stopped machines are.
    let lost = if g.raw_rate() > 0.0 { (1.0 - g.gear_rate() / g.installed_rate().max(1e-9)).clamp(0.0, 1.0) } else { 0.0 };
    let (title, sub) = match (node, miners) {
        (true, true) => (g.t("NODO Y MINEROS PARADOS", "NODE AND MINERS DOWN"), g.t("NO ESTÁS MINANDO", "YOU ARE NOT MINING")),
        (true, false) if blocked => (g.t("NODO CAÍDO", "NODE DOWN"), g.t("NO ESTÁS MINANDO", "YOU ARE NOT MINING")),
        (true, false) => (g.t("NODO CAÍDO", "NODE DOWN"), g.t("SIN PLANTILLAS PROPIAS", "YOUR TEMPLATES ARE OFF")),
        (false, _) if blocked => (g.t("MINEROS PARADOS", "MINERS STOPPED"), g.t("NO ESTÁS MINANDO", "YOU ARE NOT MINING")),
        (false, _) => (g.t("MINEROS PARADOS", "MINERS STOPPED"), if en { format!("YOU ARE MINING WITH {:.0}% LESS", lost * 100.0) } else { format!("MINAS CON UN {:.0} % MENOS", lost * 100.0) }),
    };
    let mut body = String::new();
    if node {
        body += &if g.mining_blocked() {
            g.t("Minas en solitario: sin nodo tus máquinas no tienen bloque sobre el que trabajar. Mientras siga caído no minas nada, y la red sigue sin ti.", "You mine solo: without a node your machines have no block to work on. While it is down you mine nothing, and the network goes on without you.")
        } else {
            g.t("Sigues cobrando del pool, pero sin tu nodo no construyes tus propias plantillas de bloque.", "The pool keeps paying you, but without your node you cannot build your own block templates.")
        };
    }
    if miners {
        if node {
            body.push(' ');
        }
        body += &if en { format!("Stopped: {names}. Those machines are on but not hashing, and every minute like this is work you do not do.") } else { format!("Parado: {names}. Esas máquinas están encendidas pero no hacen hashes, y cada minuto así es trabajo que no haces.") };
    }
    // Whatever a watchdog is already bringing back, and when.
    let back = [g.s.node_back_at].into_iter().chain(g.s.dev_back.iter().copied()).filter(|t| *t > 0).min();
    let all_watched = (!node || g.s.node_back_at > 0) && g.s.dev_back.iter().all(|t| *t > 0);
    let wait = back.map(|t| fmt_duration(g.real_seconds_until(t), en));
    let lines = wrap(&body, 40);
    let ph = 214.0 + lines.len() as f32 * 17.0 + if wait.is_some() { 22.0 } else { 0.0 } + 124.0;
    let y = ((h - ph) / 2.0).max(24.0);
    let (px, pw) = (18.0, W - 36.0);
    let blink = if g.p.reduced { 1.0 } else { 0.55 + 0.45 * ((now as f32) / 240.0).sin().abs() };
    s.rect(px, y + 5.0, pw, ph, 16.0, "#030203");
    s.rect(px, y, pw, ph, 16.0, "#1A0B10");
    s.stroke_rect(px + 1.0, y + 1.0, pw - 2.0, ph - 2.0, 16.0, 2.0, &alpha(RED, blink));
    s.dot(W / 2.0, y + 66.0, 44.0, &alpha(RED, 0.10 + 0.10 * blink));
    s.dot(W / 2.0, y + 66.0, 34.0, "#2A0E14");
    s.ring(W / 2.0, y + 66.0, 34.0, 3.0, RED);
    s.icon(if node { Icon::Net } else { Icon::Chip }, W / 2.0, y + 66.0, 30.0, RED);
    s.text_w(W / 2.0, y + 142.0, 27.0, 9, RED, &title, pw - 32.0);
    s.text_w(W / 2.0, y + 166.0, 11.0, 4, "#F0B6BE", &sub, pw - 32.0);
    let mut yy = y + 196.0;
    for l in &lines {
        s.text(W / 2.0, yy, 12.0, 3, TEXT, l);
        yy += 17.0;
    }
    if let Some(w) = &wait {
        let note = match (all_watched, en) {
            (true, true) => format!("The watchdog will bring it back in ~{w}. By hand it is now."),
            (true, false) => format!("El watchdog lo levantará en ~{w}. A mano es ya."),
            (false, true) => format!("A watchdog will bring part of it back in ~{w}. The rest waits for you."),
            (false, false) => format!("Un watchdog levantará una parte en ~{w}. El resto te espera a ti."),
        };
        s.text_w(W / 2.0, yy + 6.0, 11.0, 3, GREEN, &note, pw - 32.0);
        yy += 22.0;
    }
    yy += 10.0;
    let label = match (node, miners) {
        (true, true) => g.t("REINICIAR TODO", "RESTART EVERYTHING"),
        (true, false) => g.t("REINICIAR EL NODO", "RESTART THE NODE"),
        _ => g.t("REINICIAR LOS MINEROS", "RESTART THE MINERS"),
    };
    s.button(px + 14.0, yy, pw - 28.0, 64.0, &label, "fix:all", Btn::Go);
    s.button(px + 14.0, yy + 74.0, pw - 28.0, 36.0, if en { "Not now" } else { "Ahora no" }, "node:later", Btn::Plain);
}

/// The clock panel is open and nothing more urgent is on screen.
pub fn clock_shown(g: &Game) -> bool {
    g.clock_open && g.kind() == Kind::Main && g.page != Page::Cinema && g.away.is_none() && g.era_card_seen && g.ms_current().is_none()
}

/// Choosing and buying clock speeds, opened from the clock at the top right.
fn clock_modal(g: &mut Game, s: &mut Scene, h: f32, now: i64) {
    let en = g.en();
    s.rect(0.0, 0.0, W, h, 0.0, "#E6050709");
    s.hit_named(0.0, 0.0, W, h, "clock:close", &g.t("Cerrar", "Close"));
    let rows = SPEEDS.len().div_ceil(4) as f32;
    let ph = 54.0 + 58.0 + rows * 66.0 + 32.0 + 56.0;
    let y = 58.0;
    let (px, pw) = (6.0, W - 12.0);
    s.rect(px, y + 4.0, pw, ph, 14.0, "#03050A");
    s.rect(px, y, pw, ph, 14.0, "#0D1522");
    s.stroke_rect(px + 0.5, y + 0.5, pw - 1.0, ph - 1.0, 14.0, 1.5, GREEN);
    // A swallow-all area so that touching the panel itself does not close it.
    s.hit(px, y, pw, ph, "none");
    s.text(20.0, y + 28.0, 9.5, 2, GREEN, if en { "SIMULATION CLOCK" } else { "RELOJ DE LA SIMULACIÓN" });
    s.text_w(W - 20.0, y + 30.0, 20.0, 11, GREEN, &format!("×{}", g.speed()), 90.0);
    let yy = crate::ui_pages::clock_panel(g, s, y + 42.0, now);
    s.button(20.0, yy + 4.0, W - 40.0, 42.0, if en { "Done" } else { "Listo" }, "clock:close", Btn::Plain);
}

// ---------------------------------------------------------------------------
// Screen readers and keyboards
// ---------------------------------------------------------------------------

/// The named controls on screen, in drawing order (which is reading order):
/// the index of each one in `g.hits` and what to call it.
pub fn a11y_controls(g: &Game) -> Vec<(usize, &str)> {
    g.hits
        .iter()
        .enumerate()
        .filter_map(|(i, h)| {
            if !h.label.is_empty() {
                Some((i, h.label.as_str()))
            } else if h.id == "hash" && h.w < 380.0 {
                Some((i, "Hash"))
            } else {
                None
            }
        })
        .collect()
}

/// A point on control `i` where a tap reaches that control and not one
/// drawn over it (`press` takes the topmost); None if it is fully covered.
pub fn a11y_point(g: &Game, i: usize) -> Option<(f32, f32)> {
    let h = g.hits.get(i)?;
    [(0.5, 0.5), (0.25, 0.5), (0.75, 0.5), (0.5, 0.25), (0.5, 0.75), (0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)]
        .iter()
        .map(|(fx, fy)| (h.x + h.w * fx, h.y + h.h * fy))
        .find(|&(x, y)| hit_index(&g.hits, x, y) == Some(i))
}
