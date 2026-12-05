//! Sources: the documents behind every era, one page per era. Sliding
//! sideways turns the page; the rail at the top shows where you are.

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::HEADER_H;

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

/// What kind of document a link is, told from its address: a short tag
/// and the colour it is drawn in.
pub fn doc_kind(url: &str, en: bool) -> (&'static str, &'static str) {
    let u = url.to_ascii_lowercase();
    if u.contains("/bips/") {
        ("BIP", PURPLE)
    } else if u.contains("nvd.nist.gov") {
        ("CVE", RED)
    } else if u.ends_with(".pdf") {
        ("PDF", AMBER)
    } else if u.contains("github.com") {
        (if en { "CODE" } else { "CÓDIGO" }, GREEN)
    } else if u.contains("/wiki/") {
        ("WIKI", CYAN)
    } else if u.contains("bitcointalk.org") {
        (if en { "FORUM" } else { "FORO" }, AMBER)
    } else if u.contains("pipermail") {
        (if en { "EMAIL" } else { "CORREO" }, GREEN)
    } else {
        (if en { "GUIDE" } else { "GUÍA" }, CYAN)
    }
}

/// The site a link points to, without scheme, "www." or path.
pub fn host(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let h = rest.split('/').next().unwrap_or(rest);
    h.strip_prefix("www.").unwrap_or(h)
}

fn era_colour(k: Kind) -> &'static str {
    match k {
        Kind::Mail => CYAN,
        Kind::Chain | Kind::Rush | Kind::Tempo => PURPLE,
        Kind::Lab => GREEN,
        Kind::Main => AMBER,
    }
}

fn era_place(k: Kind, en: bool) -> &'static str {
    match k {
        Kind::Mail => "HASHCASH",
        Kind::Chain | Kind::Rush | Kind::Tempo => if en { "WORKSHOP" } else { "TALLER" },
        Kind::Lab => if en { "LAB" } else { "LABORATORIO" },
        Kind::Main => "MAINNET",
    }
}

/// A little sheet of paper with a folded corner.
fn sheet(s: &mut Scene, x: f32, y: f32, c: &str) {
    let (w, h, f) = (34.0, 44.0, 10.0);
    let paper = mix(c, "#0B1019", 0.82);
    s.poly(&[(x, y), (x + w - f, y), (x + w, y + f), (x + w, y + h), (x, y + h)], &paper);
    s.poly(&[(x + w - f, y), (x + w, y + f), (x + w - f, y + f)], &alpha(c, 0.75));
    s.line(x, y, x + w - f, y, 1.2, c);
    s.line(x, y, x, y + h, 1.2, c);
    s.line(x, y + h, x + w, y + h, 1.2, c);
    s.line(x + w, y + f, x + w, y + h, 1.2, c);
    for (i, lw) in [20.0, 24.0, 16.0, 22.0].iter().enumerate() {
        s.rect(x + 5.0, y + 15.0 + i as f32 * 6.5, *lw, 2.0, 1.0, &alpha(c, 0.45));
    }
}

/// One era's page, drawn `ox` pixels to the side. Returns where it ends.
fn era_page(g: &Game, s: &mut Scene, i: usize, ox: f32, top: f32) -> f32 {
    let en = g.en();
    let e = &ERAS[i];
    let c = era_colour(e.kind);
    let x = X + ox;
    let mut y = top;
    // Era plate: a big ghost number behind the name of the era.
    let title = wrap(e.title.get(en), 24);
    let ph = 58.0 + title.len() as f32 * 24.0;
    s.rect(x, y, WW, ph, 10.0, PANEL);
    s.grad(x + 1.0, y + 1.0, WW - 2.0, ph * 0.6, &alpha(c, 0.16), &alpha(c, 0.0));
    s.stroke_rect(x + 0.5, y + 0.5, WW - 1.0, ph - 1.0, 10.0, 1.0, &alpha(c, 0.55));
    s.text_w(x + WW - 14.0, y + ph - 14.0, 64.0, 7, &alpha(c, 0.13), &format!("{:02}", i + 1), 120.0);
    s.rect(x + 14.0, y + 14.0, 3.0, 11.0, 1.0, c);
    s.text_w(x + 23.0, y + 24.0, 9.5, 2, c, &format!("{} {:02} · {} · {}", if en { "ERA" } else { "ÉPOCA" }, i + 1, e.year, era_place(e.kind, en)), WW - 40.0);
    let mut ty = y + 52.0;
    for l in &title {
        s.text_w(x + 14.0, ty, 20.0, 1, TEXT, l, WW - 28.0);
        ty += 24.0;
    }
    let n = e.sources.len();
    let count = if en {
        format!("{n} {}", if n == 1 { "DOCUMENT" } else { "DOCUMENTS" })
    } else {
        format!("{n} {}", if n == 1 { "DOCUMENTO" } else { "DOCUMENTOS" })
    };
    s.text_w(x + 14.0, y + ph - 12.0, 9.0, 2, SOFT, &count, WW - 140.0);
    y += ph + 10.0;
    for (label, url) in e.sources.iter() {
        let (tag, dc) = doc_kind(url, en);
        // "Author · Title": the author goes above, small.
        let (who, what) = match label.split_once(" · ") {
            Some((a, b)) => (a, b),
            None => ("", *label),
        };
        let lines = wrap(what, 30);
        let text_h = if who.is_empty() { 0.0 } else { 16.0 } + lines.len() as f32 * 19.0 + 18.0;
        let ch = text_h.max(48.0) + 26.0 + 44.0;
        s.card(x, y, WW, ch, dc);
        sheet(s, x + 16.0, y + 15.0, dc);
        let pw = tag.chars().count() as f32 * 6.2 + 14.0;
        s.rect(x + WW - 12.0 - pw, y + 12.0, pw, 16.0, 8.0, &alpha(dc, 0.14));
        s.text_w(x + WW - 12.0 - pw / 2.0, y + 23.5, 8.5, 4, dc, tag, pw);
        let tx = x + 62.0;
        let mut yy = y + 24.0;
        if !who.is_empty() {
            s.text_w(tx, yy, 9.5, 2, SOFT, &who.to_uppercase(), WW - 76.0 - pw - 8.0);
            yy += 18.0;
        } else {
            yy += 2.0;
        }
        for l in &lines {
            s.text_w(tx, yy + 2.0, 15.0, 1, TEXT, l, WW - 76.0);
            yy += 19.0;
        }
        s.icon(Icon::Link, tx + 5.0, yy + 1.0, 10.0, DIM);
        s.text_w(tx + 16.0, yy + 5.0, 9.5, 2, DIM, host(url), WW - 92.0);
        s.button(x + 14.0, y + ch - 44.0, WW - 28.0, 32.0, if en { "Open the original ↗" } else { "Abrir el original ↗" }, &format!("url:{url}"), Btn::Plain);
        y += ch + 8.0;
    }
    y
}

pub fn page(g: &mut Game, s: &mut Scene, now: i64) -> f32 {
    let en = g.en();
    let reach = g.src_reach();
    let pos = g.src_glide(now);
    let view = g.src_view.min(reach);
    let mut y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, if en { "THE ORIGINAL DOCUMENTS" } else { "LOS DOCUMENTOS ORIGINALES" });
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, if en { "Sources" } else { "Fuentes" }, WW - 120.0);
    // Page counter and arrows, for those who would rather not slide.
    s.button(X + WW - 104.0, y + 26.0, 32.0, 30.0, "◀", "src:prev", if view > 0 { Btn::Plain } else { Btn::Off });
    s.text(X + WW - 52.0, y + 46.0, 11.0, 4, SOFT, &format!("{}/{}", view + 1, reach + 1));
    s.button(X + WW - 32.0, y + 26.0, 32.0, 30.0, "▶", "src:next", if view < reach { Btn::Plain } else { Btn::Off });
    y += 66.0;
    // Rail: one mark per era; the lit ring glides with the pages.
    let n = ERAS.len();
    let sp = WW / n as f32;
    let at = |i: f32| X + (i + 0.5) * sp;
    let ry = y + 12.0;
    s.line(at(0.0), ry, at((n - 1) as f32), ry, 2.0, "#1A2840");
    s.line(at(0.0), ry, at(reach as f32), ry, 2.0, &alpha(AMBER, 0.45));
    for (i, e) in ERAS.iter().enumerate() {
        if i > reach {
            s.dot(at(i as f32), ry, 2.0, "#2A3954");
            continue;
        }
        s.dot(at(i as f32), ry, 3.5, era_colour(e.kind));
        s.hit_named(at(i as f32) - sp / 2.0, ry - 16.0, sp, 34.0, &format!("src:go:{i}"), &format!("{} {}", if en { "Era" } else { "Época" }, i + 1));
    }
    let vc = era_colour(ERAS[view].kind);
    let cx = at(pos.clamp(0.0, reach as f32));
    s.dot(cx, ry, 9.0, &alpha(vc, 0.18));
    s.ring(cx, ry, 9.0, 1.6, vc);
    s.dot(cx, ry, 4.0, vc);
    let lx = cx.clamp(X + 18.0, X + WW - 18.0);
    s.text(lx, ry + 26.0, 10.0, 4, vc, ERAS[view].year);
    y += 44.0;
    // The pages themselves: the one in view and whatever shows beside it.
    let mut end = y;
    for i in 0..=reach {
        let ox = (i as f32 - pos) * W;
        if ox.abs() >= W {
            continue;
        }
        let e = era_page(g, s, i, ox, y);
        if i == view {
            end = e;
        }
    }
    y = end + 6.0;
    let hint = if reach == 0 {
        if en { "More eras will appear here as you reach them." } else { "Aquí irán apareciendo más épocas según llegues a ellas." }
    } else if en {
        "◀  slide sideways to change era  ▶"
    } else {
        "◀  desliza a los lados para cambiar de época  ▶"
    };
    s.text(W / 2.0, y + 14.0, 10.0, 4, SOFT, hint);
    y += 26.0;
    s.para(X + 2.0, y + 10.0, 10.5, 15.0, 58, 4, DIM, if en {
        "These are the papers, emails and code the game is built on. The links open in your browser; the game itself never connects."
    } else {
        "Estos son los papeles, correos y código sobre los que está hecho el juego. Los enlaces se abren en tu navegador; el juego no se conecta a nada."
    }) + 8.0
}
