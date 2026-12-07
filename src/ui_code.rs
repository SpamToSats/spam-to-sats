//! Screens of the encyclopedia. It has two halves: "Concepts" (an idea,
//! its code, a bench to try it and questions) and "Source code" (real
//! excerpts of Bitcoin, era by era, read closely).

use crate::code::{self, Lab, Lesson, LESSONS};
use crate::code_src::SOURCES;
use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::HEADER_H;

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn unlocked(g: &Game, i: usize) -> bool {
    era_index(LESSONS[i].era).is_some_and(|e| e <= g.campaign_era())
}
/// Questions of entry `i` answered right.
pub fn answered(g: &Game, i: usize) -> usize {
    (0..LESSONS[i].qs.len()).filter(|n| g.s.code_done.iter().any(|k| *k == format!("{}#{n}", LESSONS[i].id))).count()
}
/// Entries with every question answered right.
pub fn completed(g: &Game) -> usize {
    (0..LESSONS.len()).filter(|&i| answered(g, i) == LESSONS[i].qs.len()).count()
}

/// The current era has entries the player has not been shown yet.
pub fn fresh(g: &Game) -> bool {
    let era = g.campaign_era();
    let id = ERAS[era].id;
    LESSONS.iter().any(|l| l.era == id) && !g.p.seen.iter().any(|k| *k == format!("code:{id}"))
}

fn entry_card(g: &Game, s: &mut Scene, y: f32, i: usize, hot: bool) -> f32 {
    let en = g.en();
    let l = &LESSONS[i];
    let got = answered(g, i);
    let all = got == l.qs.len();
    let col = if all { GREEN } else if hot { AMBER } else { CYAN };
    s.card(X, y, WW, 62.0, col);
    s.rect(X + 14.0, y + 13.0, 36.0, 36.0, 8.0, if hot && !all { "#2A1E08" } else { "#0C2030" });
    s.text(X + 32.0, y + 37.0, 15.0, 4, col, if all { "✓" } else { "</>" });
    s.text_w(X + 60.0, y + 26.0, 13.5, 1, TEXT, l.title.get(en), WW - 74.0);
    let sub = format!("{} · {got}/{} {}", if l.lab == Lab::None { if en { "code" } else { "código" } } else if en { "code + bench" } else { "código + banco de pruebas" }, l.qs.len(), if en { "questions" } else { "preguntas" });
    s.text_w(X + 60.0, y + 44.0, 10.0, 0, SOFT, &sub, WW - 74.0);
    s.hit_named(X, y, WW, 62.0, &format!("code:open:{i}"), l.title.get(en));
    y + 68.0
}

fn era_head(s: &mut Scene, y: f32, ei: usize, en: bool, col: &str, tag: &str) -> f32 {
    s.rect(X + 2.0, y + 6.0, 3.0, 10.0, 1.0, col);
    s.text_w(X + 11.0, y + 15.0, 9.5, 2, col, &format!("{tag}ERA {:02} · {} · {}", ei + 1, ERAS[ei].year, ERAS[ei].title.get(en).to_uppercase()), WW - 14.0);
    y + 26.0
}

pub fn index(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let now_era = g.campaign_era();
    // Seeing the index is what clears the "new entries" mark of this era.
    if fresh(g) {
        g.p.seen.push(format!("code:{}", ERAS[now_era].id));
        g.save_prefs();
    }
    let y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, if en { "ENCYCLOPEDIA · OPTIONAL" } else { "ENCICLOPEDIA · OPCIONAL" });
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, if g.code_tab == 1 { if en { "Source code" } else { "Código fuente" } } else if en { "Concepts" } else { "Conceptos" }, WW - 4.0);
    let mut y = y + 62.0;
    // The two halves.
    let tw = (WW - 8.0) / 2.0;
    for (k, label) in [if en { "Concepts" } else { "Conceptos" }, if en { "Source code" } else { "Código fuente" }].iter().enumerate() {
        let on = g.code_tab as usize == k;
        let bx = X + k as f32 * (tw + 8.0);
        s.rect(bx, y, tw, 36.0, 9.0, if on { "#14213A" } else { BG2 });
        s.stroke_rect(bx + 0.5, y + 0.5, tw - 1.0, 35.0, 9.0, if on { 1.6 } else { 1.0 }, if on { AMBER } else { "#1A2434" });
        s.text_w(bx + tw / 2.0, y + 23.0, 12.5, 3, if on { TEXT } else { SOFT }, label, tw - 16.0);
        s.hit_named(bx, y, tw, 36.0, &format!("code:tab:{k}"), label);
    }
    y += 46.0;
    if g.code_tab == 1 {
        return source_index(g, s, y);
    }
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 9, SOFT, if en {
        "An encyclopedia that grows with history. Each era opens what was known then, with the code of the time: Satoshi's own for 2009, today's where it still rules. Read it, try it with real numbers, answer. None of it is needed to go on, and the farm keeps mining meanwhile."
    } else {
        "Una enciclopedia que crece con la historia. Cada era abre lo que entonces se sabía, con el código de la época: el del propio Satoshi para 2009, el de hoy donde sigue mandando. Léelo, pruébalo con números reales, responde. Nada de esto hace falta para avanzar, y la granja sigue minando mientras tanto."
    }) + 4.0;
    let done = completed(g);
    let open = (0..LESSONS.len()).filter(|&i| unlocked(g, i)).count();
    s.rect(X, y, WW, 52.0, 8.0, "#0C131F");
    s.text(X + 12.0, y + 20.0, 9.5, 2, DIM, if en { "ENTRIES COMPLETED" } else { "ENTRADAS COMPLETADAS" });
    s.text(X + WW - 12.0, y + 21.0, 13.0, 7, GREEN, &format!("{done} / {}", LESSONS.len()));
    s.text(X + 12.0, y + 40.0, 9.5, 2, DIM, if en { "OPEN IN YOUR ERA" } else { "ABIERTAS EN TU ERA" });
    s.text(X + WW - 12.0, y + 41.0, 13.0, 7, CYAN, &format!("{open} / {}", LESSONS.len()));
    y += 60.0;
    let of_era = |ei: usize| (0..LESSONS.len()).filter(move |&i| era_index(LESSONS[i].era) == Some(ei));
    // What this era has just opened comes first.
    if of_era(now_era).next().is_some() {
        y = era_head(s, y, now_era, en, AMBER, if en { "NEW · " } else { "NUEVO · " });
        for i in of_era(now_era) {
            y = entry_card(g, s, y, i, true);
        }
    }
    // Then everything already open, in the order history wrote it.
    for ei in 0..now_era {
        if of_era(ei).next().is_none() {
            continue;
        }
        y = era_head(s, y, ei, en, GREEN, "");
        for i in of_era(ei) {
            y = entry_card(g, s, y, i, false);
        }
    }
    // And what is still to come: one line per era.
    let mut first = true;
    for ei in now_era + 1..ERAS.len() {
        let n = of_era(ei).count();
        if n == 0 {
            continue;
        }
        if first {
            first = false;
            s.rect(X + 2.0, y + 6.0, 3.0, 10.0, 1.0, DIM);
            s.text_w(X + 11.0, y + 15.0, 9.5, 2, DIM, if en { "STILL TO COME · OPENS AS YOU REACH EACH ERA" } else { "POR LLEGAR · SE ABRE AL ALCANZAR CADA ERA" }, WW - 14.0);
            y += 26.0;
        }
        s.rect(X, y, WW, 34.0, 8.0, "#0A0F18");
        s.icon(Icon::Lock, X + 18.0, y + 16.0, 11.0, DIM);
        s.text_w(X + 34.0, y + 21.0, 10.5, 0, SOFT, &format!("{} · {}", ERAS[ei].year, ERAS[ei].title.get(en)), WW - 130.0);
        s.text(X + WW - 12.0, y + 21.0, 9.5, 7, DIM, &if en { format!("{n} {}", if n == 1 { "entry" } else { "entries" }) } else { format!("{n} {}", if n == 1 { "entrada" } else { "entradas" }) });
        y += 38.0;
    }
    y + 10.0
}

/// The entry on screen: from one half or the other.
fn current(g: &Game) -> (usize, &'static Lesson) {
    if g.lesson_src {
        let i = g.lesson.min(SOURCES.len() - 1);
        (i, &SOURCES[i])
    } else {
        let i = g.lesson.min(LESSONS.len() - 1);
        (i, &LESSONS[i])
    }
}

/// The index of the source-code half: every excerpt the campaign has
/// reached, in the order history wrote them, and what is still to come.
fn source_index(g: &mut Game, s: &mut Scene, y0: f32) -> f32 {
    let en = g.en();
    let now_era = g.campaign_era();
    let mut y = s.para(X + 2.0, y0 + 4.0, 11.5, 16.0, 54, 9, SOFT, if en {
        "Bitcoin's own code, from Satoshi's first release to today's, a piece per era. Real excerpts, read line by line. No bench and no questions: this half is for reading slowly."
    } else {
        "El código del propio Bitcoin, de la primera versión de Satoshi a la de hoy, un trozo por época. Fragmentos reales, leídos línea a línea. Sin banco de pruebas ni preguntas: esta mitad es para leer despacio."
    }) + 6.0;
    let mut last_era = usize::MAX;
    let mut locked = 0;
    for (i, l) in SOURCES.iter().enumerate() {
        let ei = era_index(l.era).unwrap_or(0);
        if ei > now_era {
            locked += 1;
            continue;
        }
        if ei != last_era {
            last_era = ei;
            y = era_head(s, y, ei, en, if ei == now_era { AMBER } else { GREEN }, "");
        }
        s.card(X, y, WW, 62.0, CYAN);
        s.rect(X + 14.0, y + 13.0, 36.0, 36.0, 8.0, "#0C2030");
        s.text(X + 32.0, y + 37.0, 13.0, 4, CYAN, "{ }");
        s.text_w(X + 60.0, y + 26.0, 13.5, 1, TEXT, l.title.get(en), WW - 74.0);
        // Where the excerpt comes from, without the small print.
        let from = l.source.get(en).split(" · ").take(2).collect::<Vec<_>>().join(" · ");
        s.text_w(X + 60.0, y + 44.0, 10.0, 0, SOFT, &from, WW - 74.0);
        s.hit_named(X, y, WW, 62.0, &format!("code:src:{i}"), l.title.get(en));
        y += 68.0;
    }
    if locked > 0 {
        s.rect(X, y, WW, 34.0, 8.0, "#0A0F18");
        s.icon(Icon::Lock, X + 18.0, y + 16.0, 11.0, DIM);
        s.text_w(X + 34.0, y + 21.0, 10.5, 0, SOFT, &if en { format!("{locked} more, as you reach their eras") } else { format!("{locked} más, según llegues a sus épocas") }, WW - 48.0);
        y += 38.0;
    }
    y + 10.0
}

pub fn lesson(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    let (i, l) = current(g);
    let y = HEADER_H + 6.0;
    let ei = era_index(l.era).unwrap_or(0);
    s.text_w(X + 2.0, y + 20.0, 9.5, 2, AMBER, &format!("{} · ERA {:02} · {}", if g.lesson_src { if en { "SOURCE CODE" } else { "CÓDIGO FUENTE" } } else if en { "CONCEPTS · OPTIONAL" } else { "CONCEPTOS · OPCIONAL" }, ei + 1, ERAS[ei].year), WW - 4.0);
    let tl = wrap(l.title.get(en), 26);
    let mut y = y + 46.0;
    for line in &tl {
        s.text_w(X + 2.0, y, 21.0, 1, TEXT, line, WW - 4.0);
        y += 25.0;
    }
    y = s.para(X + 2.0, y - 2.0, 11.5, 16.0, 54, 99, SOFT, l.intro.get(en)) + 6.0;

    // --- The code -----------------------------------------------------------
    let lines: Vec<&str> = l.code.lines().collect();
    let ch = 30.0 + lines.len() as f32 * 12.5 + 8.0;
    s.rect(X, y, WW, ch, 8.0, "#060A11");
    s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, ch - 1.0, 8.0, 1.0, "#1D2B42");
    s.rect(X, y, WW, 22.0, 8.0, "#0C131F");
    s.text_w(X + 10.0, y + 15.0, 8.0, 2, CYAN, l.source.get(en), WW - 20.0);
    let mut cy = y + 36.0;
    for line in &lines {
        let trimmed = line.trim_start();
        // A light touch of colour: comments, then strings, then the rest.
        let col = if trimmed.starts_with("//") || trimmed.starts_with('#') && !["#include", "#if", "#else", "#endif", "#define"].iter().any(|d| trimmed.starts_with(d)) || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            "#5E8F6E"
        } else if trimmed.starts_with("return") || trimmed.starts_with("if ") || trimmed.starts_with("for ") || trimmed.starts_with("while ") || trimmed.starts_with("def ") || trimmed.starts_with("import ") {
            AMBER
        } else {
            TEXT
        };
        s.text(X + 10.0, cy, 8.4, 2, col, line);
        cy += 12.5;
    }
    y += ch + 10.0;

    // --- What to notice -------------------------------------------------------
    for n in l.notes {
        s.dot(X + 8.0, y + 6.0, 2.5, CYAN);
        y = s.para(X + 18.0, y + 10.0, 11.0, 15.0, 52, 99, TEXT, n.get(en)) + 2.0;
    }
    if let Some((label, url)) = l.link {
        s.button(X, y + 4.0, WW, 34.0, &format!("{} ↗  {label}", if en { "Source:" } else { "Fuente:" }), &format!("url:{url}"), Btn::Plain);
        y += 46.0;
    }

    // --- The bench --------------------------------------------------------------
    if l.lab != Lab::None {
        let v = code::view(l.lab, &g.lab, en);
        // The line that sums it up is shown whole, on as many lines as it takes.
        let verdict_lines = v.verdict.as_ref().map(|(text, _)| wrap(text, 56)).unwrap_or_default();
        let vh = if verdict_lines.is_empty() { 0.0 } else { 10.0 + verdict_lines.len() as f32 * 14.0 };
        let bh = 34.0 + v.rows.len() as f32 * 19.0 + vh + v.buttons.len().div_ceil(2) as f32 * 40.0 + 10.0;
        s.rect(X, y, WW, bh, 10.0, "#15110A");
        s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, bh - 1.0, 10.0, 1.2, "#5A4420");
        s.text(X + 12.0, y + 19.0, 8.5, 2, AMBER, if en { "TEST BENCH" } else { "BANCO DE PRUEBAS" });
        s.text_w(X + WW - 12.0, y + 19.0, 9.5, 7, SOFT, &v.title, WW - 130.0);
        let mut ry = y + 40.0;
        for r in &v.rows {
            let col = match r.tone {
                1 => GREEN,
                2 => RED,
                3 => AMBER,
                _ => TEXT,
            };
            s.text_w(X + 12.0, ry, 9.0, 2, DIM, &r.label, 150.0);
            s.text_w(X + WW - 12.0, ry, 10.0, 7, col, &r.value, WW - if r.label.is_empty() { 24.0 } else { 170.0 });
            ry += 19.0;
        }
        if let Some((_, good)) = &v.verdict {
            for (k, line) in verdict_lines.iter().enumerate() {
                s.text_w(X + 12.0, ry + 6.0 + k as f32 * 14.0, 10.5, 0, if *good { GREEN } else { "#E0A070" }, line, WW - 24.0);
            }
            ry += vh;
        }
        let bw = (WW - 24.0 - 8.0) / 2.0;
        for (k, label) in v.buttons.iter().enumerate() {
            // A lone last button takes the whole row.
            let alone = k == v.buttons.len() - 1 && k % 2 == 0;
            let bx = X + 12.0 + (k % 2) as f32 * (bw + 8.0);
            s.button(bx, ry + 4.0 + (k / 2) as f32 * 40.0, if alone { WW - 24.0 } else { bw }, 34.0, label, &format!("code:lab:{k}"), Btn::Hot);
        }
        y += bh + 10.0;
    }

    // --- Questions -----------------------------------------------------------------
    for (n, q) in l.qs.iter().enumerate() {
        let done = g.s.code_done.iter().any(|k| *k == format!("{}#{n}", l.id));
        let ql = wrap(q.q.get(en), 46);
        let el = wrap(q.explain.get(en), 54);
        let ch = 22.0 + ql.len() as f32 * 18.0 + if done { 30.0 + el.len() as f32 * 15.0 } else { 3.0 * 44.0 + 26.0 };
        s.card(X, y, WW, ch, if done { GREEN } else { PURPLE });
        let mut yy = y + 26.0;
        for line in &ql {
            s.text(X + 14.0, yy, 13.0, 1, TEXT, line);
            yy += 18.0;
        }
        if done {
            s.icon(Icon::Check, X + 22.0, yy + 6.0, 12.0, GREEN);
            s.text_w(X + 34.0, yy + 10.0, 12.0, 1, GREEN, q.options[q.answer as usize].get(en), WW - 48.0);
            yy += 30.0;
            for line in &el {
                s.text(X + 14.0, yy, 11.0, 0, SOFT, line);
                yy += 15.0;
            }
        } else {
            let wrong = g.code_note.filter(|(k, _)| *k == n).map(|(_, c)| c);
            for (c, o) in q.options.iter().enumerate() {
                s.button(X + 14.0, yy, WW - 28.0, 38.0, o.get(en), &format!("code:q:{n}:{c}"), if wrong == Some(c as u8) { Btn::Danger } else { Btn::Plain });
                yy += 44.0;
            }
            s.text_w(X + 14.0, yy + 8.0, 10.0, 0, if wrong.is_some() { RED } else { DIM }, if wrong.is_some() { if en { "Not quite. Look at the code again and try another." } else { "No exactamente. Mira otra vez el código y prueba otra." } } else if en { "Optional. Wrong answers cost nothing." } else { "Opcional. Fallar no cuesta nada." }, WW - 28.0);
        }
        y += ch + 8.0;
    }
    if g.lesson_src {
        // Source code: on to the next excerpt the campaign has reached.
        let reach = g.campaign_era();
        if let Some(next) = (i + 1..SOURCES.len()).find(|&k| era_index(SOURCES[k].era).is_some_and(|e| e <= reach)) {
            s.button(X, y + 2.0, WW, 40.0, &format!("{} ›  {}", if en { "Next:" } else { "Siguiente:" }, SOURCES[next].title.get(en)), &format!("code:src:{next}"), Btn::Plain);
            y += 50.0;
        }
    } else {
        if answered(g, i) == l.qs.len() {
            s.text_w(W / 2.0, y + 14.0, 11.0, 3, GREEN, if en { "Entry completed" } else { "Entrada completada" }, WW);
            y += 26.0;
        }
        // On to the next one that is open.
        if let Some(next) = (i + 1..LESSONS.len()).find(|&k| unlocked(g, k)) {
            s.button(X, y + 2.0, WW, 40.0, &format!("{} ›  {}", if en { "Next:" } else { "Siguiente:" }, LESSONS[next].title.get(en)), &format!("code:open:{next}"), Btn::Plain);
            y += 50.0;
        }
    }
    s.button(X, y + 2.0, WW, 38.0, if en { "‹ All entries" } else { "‹ Todas las entradas" }, "tab:code", Btn::Plain);
    y + 54.0
}

/// Handle a touch on these screens.
pub fn press(g: &mut Game, id: &str, now: i64) -> Option<String> {
    if let Some(i) = id.strip_prefix("code:open:").and_then(|v| v.parse::<usize>().ok()) {
        if i >= LESSONS.len() || !unlocked(g, i) {
            return Some("deny".into());
        }
        g.lesson = i;
        g.lesson_src = false;
        g.lab = code::initial(LESSONS[i].lab);
        g.code_note = None;
        g.page = Page::Lesson;
        g.scroll = 0.0;
        return Some("click".into());
    }
    if let Some(k) = id.strip_prefix("code:tab:").and_then(|v| v.parse::<u8>().ok()) {
        g.code_tab = k.min(1);
        g.scroll = 0.0;
        return Some("click".into());
    }
    if let Some(i) = id.strip_prefix("code:src:").and_then(|v| v.parse::<usize>().ok()) {
        if i >= SOURCES.len() || era_index(SOURCES[i].era).is_none_or(|e| e > g.campaign_era()) {
            return Some("deny".into());
        }
        g.lesson = i;
        g.lesson_src = true;
        g.lab = code::initial(Lab::None);
        g.code_note = None;
        g.page = Page::Lesson;
        g.scroll = 0.0;
        return Some("click".into());
    }
    let (_, l) = current(g);
    if let Some(k) = id.strip_prefix("code:lab:").and_then(|v| v.parse::<usize>().ok()) {
        code::act(l.lab, &mut g.lab, k);
        return Some("tap".into());
    }
    if let Some((n, c)) = id.strip_prefix("code:q:").and_then(|v| v.split_once(':')).and_then(|(n, c)| Some((n.parse::<usize>().ok()?, c.parse::<u8>().ok()?))) {
        let Some(q) = l.qs.get(n) else { return Some("deny".into()) };
        let key = format!("{}#{n}", l.id);
        if g.s.code_done.contains(&key) {
            return Some("deny".into());
        }
        if c == q.answer {
            g.s.code_done.push(key);
            g.code_note = None;
            g.check_achievements(now);
            g.save(now);
            return Some("reward".into());
        }
        g.code_note = Some((n, c));
        return Some("deny".into());
    }
    None
}
