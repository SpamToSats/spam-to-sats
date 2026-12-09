use hash_atlas::{cinema, draw::{self, Scene}, game::Game};

const T: i64 = 1_800_000_000_000;
const WASM: &[u8] = include_bytes!("../android/assets/core.wasm");

// Read the subtitle panel and its text from the frame sent to both hosts.
fn check_subtitles(data: &[u8], expected: &str) {
    draw::inspect(data).unwrap();
    let f = |i| f32::from_le_bytes(data[i..i + 4].try_into().unwrap());
    let mut i = 0;
    let mut panel = None;
    let mut words = Vec::new();
    while i < data.len() {
        let op = data[i];
        i += 1;
        let len = match op {
            1 => {
                let color = u32::from_le_bytes(data[i + 20..i + 24].try_into().unwrap());
                if color == 0xff0c1320 {
                    panel = Some((f(i + 4), f(i + 4) + f(i + 12)));
                } else if let Some((_, bottom)) = panel {
                    assert!(f(i + 4) >= bottom + 10.0, "progress bar overlaps subtitles");
                    break;
                }
                24
            }
            2 => 28,
            3 => 24,
            4 => 20,
            5 => 16,
            6 => 28,
            7 => 24,
            8 => {
                let n = u16::from_le_bytes(data[i + 21..i + 23].try_into().unwrap()) as usize;
                if let Some((top, bottom)) = panel {
                    let (y, size) = (f(i + 4), f(i + 8));
                    assert!(y - size >= top + 5.0 && y + size * 0.3 <= bottom - 5.0,
                        "subtitle baseline {y}, size {size}, outside panel {top}..{bottom}");
                    assert!(size >= 12.5, "do not shrink subtitles to hide overflow");
                    words.push(std::str::from_utf8(&data[i + 23..i + 23 + n]).unwrap());
                }
                23 + n
            }
            9 | 12 => 16,
            10 => 0,
            11 => 1 + data[i] as usize * 8 + 4,
            _ => unreachable!(),
        };
        i += len;
    }
    assert!(panel.is_some());
    assert_eq!(words.join(" "), expected.split_whitespace().collect::<Vec<_>>().join(" "));
}

#[test]
fn every_film_keeps_subtitles_and_controls_inside_the_viewport() {
    for lang in ["es", "en"] {
        let dir = std::env::temp_dir().join(format!("atlas-cinema-layout-{}-{lang}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut g = Game::open(dir.to_str().unwrap(), lang, WASM, T).unwrap();
        for film in cinema::all_films() {
            cinema::open(&mut g, film.id, T);
            g.cinema.audio = false;
            let en = lang != "es";
            for (line, (start, _)) in film.lines.iter().zip(cinema::timings_for(film, en)) {
                g.cinema.scrub = Some(start);
                for (w, h) in [(390.0, 680.0), (390.0, 844.0), (390.0, 980.0), (800.0, 430.0), (800.0, 680.0)] {
                    let mut s = Scene::new();
                    cinema::render_viewport(&mut g, &mut s, w, h, T, -1);
                    check_subtitles(&s.out, if lang == "es" { line.es } else { line.en });
                    assert!(s.hits.iter().all(|hit| hit.y >= 0.0 && hit.y + hit.h <= h && hit.x >= 0.0 && hit.x + hit.w <= w), "{} controls at {h}", film.id);
                }
            }
            // The finished state adds a second row of controls.
            g.cinema.scrub = None;
            for (w, h) in [(390.0, 680.0), (390.0, 844.0), (390.0, 980.0), (800.0, 430.0), (800.0, 680.0)] {
                let mut s = Scene::new();
                cinema::render_viewport(&mut g, &mut s, w, h, T + cinema::total_ms_for(film, en) + 1, -1);
                assert!(s.hits.iter().any(|hit| hit.id == "cine:replay"));
                assert!(s.hits.iter().all(|hit| hit.y >= 0.0 && hit.y + hit.h <= h && hit.x >= 0.0 && hit.x + hit.w <= w), "{} finished controls at {h}", film.id);
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
