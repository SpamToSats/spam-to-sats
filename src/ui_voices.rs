//! Voices from history: forum posts, emails and tweets redrawn as cards.

use crate::data::*;
use crate::draw::*;
use crate::game::*;
use crate::ui::HEADER_H;

const X: f32 = 12.0;
const WW: f32 = W - 24.0;

fn initials(who: &str) -> String {
    who.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect::<String>().to_uppercase()
}

pub fn page(g: &mut Game, s: &mut Scene, _now: i64) -> f32 {
    let en = g.en();
    g.s.voice_new = false;
    let mut y = HEADER_H + 6.0;
    s.text(X + 2.0, y + 20.0, 9.5, 2, AMBER, if en { "IN THEIR OWN WORDS" } else { "CON SUS PROPIAS PALABRAS" });
    s.text_w(X + 2.0, y + 50.0, 26.0, 1, TEXT, if en { "Voices" } else { "Voces" }, WW - 4.0);
    y += 62.0;
    let have = VOICES.iter().filter(|v| g.s.voices.iter().any(|x| x == v.id)).count();
    y = s.para(X + 2.0, y + 4.0, 11.5, 16.0, 54, 3, SOFT, &if en {
        format!("Real posts, emails and tweets, redrawn. Each one appears when your chain reaches the day it was written. {have}/{} collected.", VOICES.len())
    } else {
        format!("Mensajes, correos y tuits reales, redibujados y traducidos. Cada uno aparece cuando tu cadena llega al día en que se escribió. {have}/{} reunidos.", VOICES.len())
    }) + 6.0;
    for v in VOICES.iter() {
        let got = g.s.voices.iter().any(|x| x == v.id);
        if !got {
            s.rect(X, y, WW, 38.0, 8.0, BG2);
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, 37.0, 8.0, 1.0, "#1A2434");
            s.icon(Icon::Lock, X + 20.0, y + 19.0, 11.0, DIM);
            s.text_w(X + 38.0, y + 23.0, 10.0, 2, DIM, &format!("{} · {} #{}", v.date.get(en).to_uppercase(), if en { "BLOCK" } else { "BLOQUE" }, fmt_int(v.height, en)), WW - 52.0);
            y += 44.0;
            continue;
        }
        let (accent, tag) = match v.kind {
            VoiceKind::Forum => (AMBER, if en { "FORUM" } else { "FORO" }),
            VoiceKind::Tweet => (CYAN, if en { "TWEET" } else { "TUIT" }),
            VoiceKind::Mail => (GREEN, if en { "EMAIL" } else { "CORREO" }),
        };
        let mono = v.kind == VoiceKind::Mail;
        let lines = wrap(v.text.get(en), if mono { 46 } else { 44 });
        let ctx = wrap(v.context.get(en), 56);
        let step = 18.0;
        let body_h = lines.len() as f32 * step;
        // Where it was written can be long (a forum thread's title): it
        // wraps instead of running off the card.
        let place = wrap(v.place, 40);
        let extra = (place.len() as f32 - 1.0).max(0.0) * 12.0;
        let ch = 62.0 + extra + body_h + 38.0 + ctx.len() as f32 * 14.0 + 42.0 + if v.url.is_empty() { 0.0 } else { 6.0 };
        s.card(X, y, WW, ch, accent);
        let fresh = g.voice_mark.as_deref() == Some(v.id);
        if fresh {
            // The newest one: the page opens on it.
            if g.voice_jump {
                g.voice_jump = false;
                g.scroll = (y - HEADER_H - 10.0).max(0.0);
            }
            s.stroke_rect(X + 0.5, y + 0.5, WW - 1.0, ch - 1.0, 8.0, 2.0, GREEN);
        }
        // Header: avatar, author, where and when.
        if v.kind == VoiceKind::Tweet {
            s.dot(X + 32.0, y + 30.0, 17.0, &mix(accent, "#0B1019", 0.75));
            s.ring(X + 32.0, y + 30.0, 17.0, 1.5, accent);
        } else {
            s.rect(X + 15.0, y + 13.0, 34.0, 34.0, 5.0, &mix(accent, "#0B1019", 0.8));
            s.stroke_rect(X + 15.5, y + 13.5, 33.0, 33.0, 5.0, 1.2, accent);
        }
        s.text_w(X + 32.0, y + 36.0, 15.0, 9, accent, &initials(v.who), 30.0);
        s.text_w(X + 58.0, y + 27.0, 14.0, 1, TEXT, v.who, WW - 130.0);
        for (k, l) in place.iter().enumerate() {
            s.text_w(X + 58.0, y + 43.0 + k as f32 * 12.0, 9.0, 2, SOFT, l, WW - 72.0);
        }
        let pw = tag.chars().count() as f32 * 6.2 + 14.0;
        s.rect(X + WW - 12.0 - pw, y + 13.0, pw, 16.0, 8.0, &alpha(accent, 0.14));
        s.text(X + WW - 12.0 - pw / 2.0, y + 24.5, 8.5, 4, accent, tag);
        if fresh {
            let nw = 46.0;
            s.rect(X + WW - 18.0 - pw - nw, y + 13.0, nw, 16.0, 8.0, GREEN);
            s.text(X + WW - 18.0 - pw - nw / 2.0, y + 24.5, 8.5, 4, INK, if en { "NEW" } else { "NUEVA" });
        }
        // Body, quoted.
        let by = y + 62.0 + extra;
        s.rect(X + 14.0, by - 4.0, 3.0, body_h + 2.0, 1.5, &alpha(accent, 0.7));
        let mut yy = by + 11.0;
        for l in &lines {
            s.text(X + 26.0, yy, if mono { 11.5 } else { 13.0 }, if mono { 2 } else { 0 }, TEXT, l);
            yy += step;
        }
        yy += 4.0;
        s.text(X + 26.0, yy + 4.0, 9.0, 2, accent, &format!("{}{}", v.date.get(en).to_uppercase(), if en { "" } else { " · TRADUCIDO" }));
        yy += 20.0;
        for l in &ctx {
            s.text(X + 14.0, yy, 10.5, 0, SOFT, l);
            yy += 14.0;
        }
        if !v.url.is_empty() {
            s.button(X + 14.0, y + ch - 40.0, WW - 28.0, 30.0, if en { "Read the original ↗" } else { "Leer el original ↗" }, &format!("url:{}", v.url), Btn::Plain);
        }
        y += ch + 8.0;
    }
    s.para(X + 2.0, y + 10.0, 10.5, 15.0, 58, 4, DIM, if en {
        "The words are theirs; the drawing is ours. Spanish texts are translations. The links open in your browser; the game itself never connects."
    } else {
        "Las palabras son suyas; el dibujo, nuestro. Los textos en español son traducciones. Los enlaces se abren en tu navegador; el juego no se conecta a nada."
    }) + 8.0
}
