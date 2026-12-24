use std::collections::HashMap;

use ab_glyph::{point, Font, FontRef, GlyphId, PxScale, ScaleFont};
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint,
    PathBuilder, Pixmap, PixmapPaint, Point, Rect, SpreadMode, Stroke, Transform,
};

#[derive(Clone, Copy, PartialEq)]
struct ClipBox {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl ClipBox {
    fn intersect(self, other: ClipBox) -> ClipBox {
        ClipBox {
            x0: self.x0.max(other.x0),
            y0: self.y0.max(other.y0),
            x1: self.x1.min(other.x1).max(self.x0.max(other.x0)),
            y1: self.y1.min(other.y1).max(self.y0.max(other.y0)),
        }
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct GlyphKey {
    font_idx: u8,
    size_q4: u16,
    glyph_id: u16,
    sub_x: u8,
}

struct CachedGlyph {
    left: i32,
    top: i32,
    w: u32,
    h: u32,
    alpha: Vec<u8>,
}

pub struct DisplayPainter {
    fonts: [FontRef<'static>; 5],
    em_ratio: [f32; 5],
    pixmap: Pixmap,
    mask: Option<Mask>,
    mask_clip: Option<ClipBox>,
    glyph_cache: HashMap<GlyphKey, CachedGlyph>,
}

impl DisplayPainter {
    pub fn new(
        body: &'static [u8],
        head: &'static [u8],
        mono: &'static [u8],
        monobold: &'static [u8],
        display: &'static [u8],
    ) -> Self {
        let fonts = [
            FontRef::try_from_slice(body).expect("body.ttf"),
            FontRef::try_from_slice(head).expect("head.ttf"),
            FontRef::try_from_slice(mono).expect("mono.ttf"),
            FontRef::try_from_slice(monobold).expect("monobold.ttf"),
            FontRef::try_from_slice(display).expect("display.ttf"),
        ];
        let mut em_ratio = [1.0f32; 5];
        for (i, f) in fonts.iter().enumerate() {
            let upem = f.units_per_em().unwrap_or(1000.0).max(1.0);
            em_ratio[i] = f.height_unscaled() / upem;
        }
        Self {
            fonts,
            em_ratio,
            pixmap: Pixmap::new(64, 64).unwrap(),
            mask: None,
            mask_clip: None,
            glyph_cache: HashMap::with_capacity(1024),
        }
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn render_frame(
        &mut self,
        phys_w: u32,
        phys_h: u32,
        logical_w: f32,
        logical_h: f32,
        scale: f32,
        off_x: f32,
        off_y: f32,
        display_list: &[u8],
        focus_rect: Option<(f32, f32, f32, f32)>,
    ) -> Result<(), String> {
        let pw = phys_w.max(1);
        let ph = phys_h.max(1);
        if self.pixmap.width() != pw || self.pixmap.height() != ph {
            self.pixmap = Pixmap::new(pw, ph).ok_or("pixmap alloc failed")?;
            self.mask = None;
            self.mask_clip = None;
        }
        if self.glyph_cache.len() > 4096 {
            self.glyph_cache.clear();
        }

        // Background #05070B
        self.pixmap.fill(Color::from_rgba8(5, 7, 11, 255));

        let base_ts = Transform::from_row(scale, 0.0, 0.0, scale, off_x, off_y);
        let viewport_clip = Self::transform_clip(&base_ts, 0.0, 0.0, logical_w, logical_h, pw as i32, ph as i32);

        let mut ts = base_ts;
        let mut clip = viewport_clip;
        let mut stack: Vec<(Transform, ClipBox)> = Vec::with_capacity(16);

        let mut o = 0usize;
        let len = display_list.len();

        while o < len {
            let op = display_list[o];
            o += 1;
            match op {
                1 => {
                    let (x, y, w, h, r) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let col = ru32(display_list, &mut o)?;
                    if let Some(path) = rrect_path(x, y, w, h, r) {
                        self.fill_path(&path, col, ts, clip);
                    }
                }
                2 => {
                    let (x, y, w, h, r, sw) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let col = ru32(display_list, &mut o)?;
                    if let Some(path) = rrect_path(x, y, w, h, r) {
                        self.stroke_path(&path, sw, col, ts, clip);
                    }
                }
                3 => {
                    let (x1, y1, x2, y2, sw) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let col = ru32(display_list, &mut o)?;
                    let mut pb = PathBuilder::new();
                    pb.move_to(x1, y1);
                    pb.line_to(x2, y2);
                    if let Some(path) = pb.finish() {
                        self.stroke_path(&path, sw, col, ts, clip);
                    }
                }
                4 => {
                    let (x, y, r, sw) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let col = ru32(display_list, &mut o)?;
                    if r > 0.0 {
                        if let Some(path) = PathBuilder::from_circle(x, y, r) {
                            self.stroke_path(&path, sw, col, ts, clip);
                        }
                    }
                }
                5 => {
                    let (x, y, r) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let col = ru32(display_list, &mut o)?;
                    if r > 0.0 {
                        if let Some(path) = PathBuilder::from_circle(x, y, r) {
                            self.fill_path(&path, col, ts, clip);
                        }
                    }
                }
                6 => {
                    let (x, y, r, start_deg, sweep_deg, sw) = (
                        rf(display_list, &mut o)?,
                        rf(display_list, &mut o)?,
                        rf(display_list, &mut o)?,
                        rf(display_list, &mut o)?,
                        rf(display_list, &mut o)?,
                        rf(display_list, &mut o)?,
                    );
                    let col = ru32(display_list, &mut o)?;
                    if r > 0.0 && sweep_deg.abs() > 0.05 {
                        if let Some(path) = arc_path(x, y, r, start_deg, sweep_deg) {
                            self.stroke_path(&path, sw, col, ts, clip);
                        }
                    }
                }
                7 => {
                    let (x, y, w, h) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    let top = ru32(display_list, &mut o)?;
                    let bot = ru32(display_list, &mut o)?;
                    if w > 0.0 && h > 0.0 {
                        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
                            let path = PathBuilder::from_rect(rect);
                            let mut paint = Paint::default();
                            paint.anti_alias = false;
                            if let Some(shader) = LinearGradient::new(
                                Point::from_xy(x, y),
                                Point::from_xy(x, y + h),
                                vec![
                                    GradientStop::new(0.0, skia_color(top)),
                                    GradientStop::new(1.0, skia_color(bot)),
                                ],
                                SpreadMode::Pad,
                                Transform::identity(),
                            ) {
                                paint.shader = shader;
                                let mask = ensure_mask(&mut self.mask, &mut self.mask_clip, self.pixmap.width(), self.pixmap.height(), clip);
                                self.pixmap.fill_path(&path, &paint, FillRule::Winding, ts, mask);
                            }
                        }
                    }
                }
                8 => {
                    let (x, y, size, max_w) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    if o + 7 > len {
                        return Err("truncated text op".into());
                    }
                    let style = display_list[o];
                    o += 1;
                    let col = ru32(display_list, &mut o)?;
                    let slen = u16::from_le_bytes([display_list[o], display_list[o + 1]]) as usize;
                    o += 2;
                    if o + slen > len {
                        return Err("truncated text utf8".into());
                    }
                    let text = std::str::from_utf8(&display_list[o..o + slen]).unwrap_or("");
                    o += slen;
                    if !text.is_empty() && size > 0.5 && (col >> 24) > 0 {
                        self.draw_text(x, y, size, max_w, style, col, text, ts, clip);
                    }
                }
                9 => {
                    let (tx, ty, rot_deg, sc) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    stack.push((ts, clip));
                    ts = ts.pre_translate(tx, ty);
                    if rot_deg.abs() > 1e-5 {
                        ts = ts.pre_rotate(rot_deg);
                    }
                    if (sc - 1.0).abs() > 1e-5 {
                        ts = ts.pre_scale(sc, sc);
                    }
                }
                10 => {
                    if let Some((prev_ts, prev_clip)) = stack.pop() {
                        ts = prev_ts;
                        clip = prev_clip;
                    }
                }
                11 => {
                    if o >= len {
                        return Err("truncated polygon".into());
                    }
                    let pts = display_list[o] as usize;
                    o += 1;
                    let mut pb = PathBuilder::new();
                    for k in 0..pts {
                        let px = rf(display_list, &mut o)?;
                        let py = rf(display_list, &mut o)?;
                        if k == 0 {
                            pb.move_to(px, py);
                        } else {
                            pb.line_to(px, py);
                        }
                    }
                    let col = ru32(display_list, &mut o)?;
                    if pts >= 3 {
                        pb.close();
                        if let Some(path) = pb.finish() {
                            self.fill_path(&path, col, ts, clip);
                        }
                    }
                }
                12 => {
                    let (x, y, w, h) = (rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?, rf(display_list, &mut o)?);
                    stack.push((ts, clip));
                    let next = Self::transform_clip(&ts, x, y, w, h, pw as i32, ph as i32);
                    clip = clip.intersect(next);
                }
                other => return Err(format!("unknown display-list op {other} at byte {o}")),
            }
        }

        // Optional keyboard-navigation focus ring (matching web/atlas.js #FFB547 outline).
        if let Some((fx, fy, fw, fh)) = focus_rect {
            if let Some(path) = rrect_path(fx - 2.0, fy - 2.0, fw + 4.0, fh + 4.0, 8.0) {
                self.stroke_path(&path, 2.5, 0xFFFF_B547, base_ts, viewport_clip);
            }
        }

        Ok(())
    }

    /// Copy rendered frame into `softbuffer`'s `0x00RRGGBB` buffer.
    pub fn copy_to_argb_u32(&self, dst: &mut [u32]) {
        let src = self.pixmap.data();
        let count = dst.len().min(src.len() / 4);
        for i in 0..count {
            let p = i * 4;
            dst[i] = ((src[p] as u32) << 16) | ((src[p + 1] as u32) << 8) | (src[p + 2] as u32);
        }
    }

    fn transform_clip(ts: &Transform, x: f32, y: f32, w: f32, h: f32, max_w: i32, max_h: i32) -> ClipBox {
        let corners = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)];
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for (cx, cy) in corners {
            let mut pt = Point::from_xy(cx, cy);
            ts.map_point(&mut pt);
            min_x = min_x.min(pt.x);
            min_y = min_y.min(pt.y);
            max_x = max_x.max(pt.x);
            max_y = max_y.max(pt.y);
        }
        ClipBox {
            x0: (min_x.floor() as i32).clamp(0, max_w),
            y0: (min_y.floor() as i32).clamp(0, max_h),
            x1: (max_x.ceil() as i32).clamp(0, max_w),
            y1: (max_y.ceil() as i32).clamp(0, max_h),
        }
    }

    fn fill_path(&mut self, path: &tiny_skia::Path, argb: u32, ts: Transform, clip: ClipBox) {
        if (argb >> 24) == 0 || clip.x0 >= clip.x1 || clip.y0 >= clip.y1 {
            return;
        }
        let mut paint = Paint::default();
        paint.set_color(skia_color(argb));
        paint.anti_alias = true;
        let mask = ensure_mask(&mut self.mask, &mut self.mask_clip, self.pixmap.width(), self.pixmap.height(), clip);
        self.pixmap.fill_path(path, &paint, FillRule::Winding, ts, mask);
    }

    fn stroke_path(&mut self, path: &tiny_skia::Path, width: f32, argb: u32, ts: Transform, clip: ClipBox) {
        if width <= 0.0 || (argb >> 24) == 0 || clip.x0 >= clip.x1 || clip.y0 >= clip.y1 {
            return;
        }
        let mut paint = Paint::default();
        paint.set_color(skia_color(argb));
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        let mask = ensure_mask(&mut self.mask, &mut self.mask_clip, self.pixmap.width(), self.pixmap.height(), clip);
        self.pixmap.stroke_path(path, &paint, &stroke, ts, mask);
    }

    fn pick_font_for_char(&self, primary: usize, ch: char) -> Option<(usize, GlyphId)> {
        let gid = self.fonts[primary].glyph_id(ch);
        if gid.0 != 0 {
            return Some((primary, gid));
        }
        for alt in [2usize, 0, 3, 1, 4] {
            if alt != primary {
                let g = self.fonts[alt].glyph_id(ch);
                if g.0 != 0 {
                    return Some((alt, g));
                }
            }
        }
        None
    }

    fn measure_logical_width(&self, primary: usize, em_size: f32, text: &str) -> f32 {
        let mut total = 0.0f32;
        let mut prev: Option<(usize, GlyphId)> = None;
        for ch in text.chars() {
            if let Some((fidx, gid)) = self.pick_font_for_char(primary, ch) {
                let sf = self.fonts[fidx].as_scaled(PxScale::from(em_size * self.em_ratio[fidx]));
                if let Some((pf, pg)) = prev {
                    if pf == fidx {
                        total += sf.kern(pg, gid);
                    }
                }
                total += sf.h_advance(gid);
                prev = Some((fidx, gid));
            } else {
                total += em_size * 0.65;
                prev = None;
            }
        }
        total
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &mut self,
        x: f32,
        y: f32,
        mut em_size: f32,
        max_w: f32,
        style: u8,
        argb: u32,
        text: &str,
        ts: Transform,
        clip: ClipBox,
    ) {
        if clip.x0 >= clip.x1 || clip.y0 >= clip.y1 {
            return;
        }
        let primary = font_slot(style);
        let mut tw = self.measure_logical_width(primary, em_size, text);
        if max_w > 4.0 && tw > max_w {
            em_size *= max_w / tw;
            tw = max_w;
        }
        let al = text_align(style);
        let start_x = if al == 0 {
            x - tw * 0.5
        } else if al > 0 {
            x - tw
        } else {
            x
        };

        let rotated = ts.kx.abs() > 1e-4 || ts.ky.abs() > 1e-4;
        if !rotated {
            let sx_scale = ts.sx.abs().max(0.01);
            let px_em = em_size * sx_scale;
            let mut pen_x = ts.sx * start_x + ts.tx;
            let base_y = ts.sy * y + ts.ty;

            let a_col = ((argb >> 24) & 0xff) as u32;
            let r_col = ((argb >> 16) & 0xff) as u32;
            let g_col = ((argb >> 8) & 0xff) as u32;
            let b_col = (argb & 0xff) as u32;

            let mut prev: Option<(usize, GlyphId)> = None;
            for ch in text.chars() {
                if let Some((fidx, gid)) = self.pick_font_for_char(primary, ch) {
                    let scale = PxScale::from(px_em * self.em_ratio[fidx]);
                    let sf = self.fonts[fidx].as_scaled(scale);
                    if let Some((pf, pg)) = prev {
                        if pf == fidx {
                            pen_x += sf.kern(pg, gid);
                        }
                    }
                    let adv = sf.h_advance(gid);
                    self.blit_cached_glyph(fidx, px_em, gid, pen_x, base_y, a_col, r_col, g_col, b_col, clip);
                    pen_x += adv;
                    prev = Some((fidx, gid));
                } else {
                    let adv_logical = em_size * 0.65;
                    let lx = (pen_x - ts.tx) / ts.sx;
                    self.draw_fallback_symbol(ch, lx, y, em_size, adv_logical, argb, ts, clip);
                    pen_x += adv_logical * sx_scale;
                    prev = None;
                }
            }
        } else {
            // Rotated text (e.g. tilted badge): rasterize horizontally into a small temporary pixmap and draw rotated.
            let mag = (ts.sx * ts.sx + ts.ky * ts.ky).sqrt().max(0.1);
            let pad = (em_size * 0.6).ceil() as i32 + 4;
            let w_px = ((tw * mag).ceil() as i32 + pad * 2).clamp(4, 2048) as u32;
            let h_px = ((em_size * 1.6 * mag).ceil() as i32 + pad * 2).clamp(4, 512) as u32;
            let Some(mut tmp) = Pixmap::new(w_px, h_px) else { return };
            let origin_x = pad as f32;
            let origin_y = pad as f32 + em_size * mag;
            let px_em = em_size * mag;

            let a_col = ((argb >> 24) & 0xff) as u32;
            let r_col = ((argb >> 16) & 0xff) as u32;
            let g_col = ((argb >> 8) & 0xff) as u32;
            let b_col = (argb & 0xff) as u32;

            let mut pen_x = origin_x;
            let mut prev: Option<(usize, GlyphId)> = None;
            for ch in text.chars() {
                if let Some((fidx, gid)) = self.pick_font_for_char(primary, ch) {
                    let scale = PxScale::from(px_em * self.em_ratio[fidx]);
                    let sf = self.fonts[fidx].as_scaled(scale);
                    if let Some((pf, pg)) = prev {
                        if pf == fidx {
                            pen_x += sf.kern(pg, gid);
                        }
                    }
                    let glyph = gid.with_scale_and_position(scale, point(pen_x, origin_y));
                    if let Some(outlined) = self.fonts[fidx].outline_glyph(glyph) {
                        let bb = outlined.px_bounds();
                        let gx0 = bb.min.x.floor() as i32;
                        let gy0 = bb.min.y.floor() as i32;
                        let tw_u = tmp.width() as i32;
                        let th_u = tmp.height() as i32;
                        let data = tmp.data_mut();
                        outlined.draw(|gx, gy, cov| {
                            let px = gx0 + gx as i32;
                            let py = gy0 + gy as i32;
                            if px >= 0 && px < tw_u && py >= 0 && py < th_u {
                                let alpha = ((cov * 255.0).round() as u32 * a_col) / 255;
                                if alpha > 0 {
                                    blend_pixel(data, (py * tw_u + px) as usize * 4, r_col, g_col, b_col, alpha);
                                }
                            }
                        });
                    }
                    pen_x += sf.h_advance(gid);
                    prev = Some((fidx, gid));
                } else {
                    pen_x += px_em * 0.65;
                    prev = None;
                }
            }

            let inv = 1.0 / mag;
            let draw_ts = ts
                .pre_translate(start_x - origin_x * inv, y - origin_y * inv)
                .pre_scale(inv, inv);
            let paint = PixmapPaint {
                opacity: 1.0,
                blend_mode: tiny_skia::BlendMode::SourceOver,
                quality: FilterQuality::Bilinear,
            };
            let mask = ensure_mask(&mut self.mask, &mut self.mask_clip, self.pixmap.width(), self.pixmap.height(), clip);
            self.pixmap.draw_pixmap(0, 0, tmp.as_ref(), &paint, draw_ts, mask);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn blit_cached_glyph(
        &mut self,
        font_idx: usize,
        px_em: f32,
        gid: GlyphId,
        pen_x: f32,
        base_y: f32,
        a_col: u32,
        r_col: u32,
        g_col: u32,
        b_col: u32,
        clip: ClipBox,
    ) {
        let size_q4 = (px_em * 4.0).round().clamp(2.0, 60000.0) as u16;
        let ix = pen_x.floor() as i32;
        let iy = base_y.round() as i32;
        let frac_x = pen_x - ix as f32;
        let sub_x = ((frac_x * 4.0).floor() as i32).clamp(0, 3) as u8;

        let key = GlyphKey {
            font_idx: font_idx as u8,
            size_q4,
            glyph_id: gid.0,
            sub_x,
        };

        if !self.glyph_cache.contains_key(&key) {
            let em = size_q4 as f32 * 0.25;
            let scale = PxScale::from(em * self.em_ratio[font_idx]);
            let glyph = gid.with_scale_and_position(scale, point(sub_x as f32 * 0.25, 0.0));
            let entry = if let Some(outlined) = self.fonts[font_idx].outline_glyph(glyph) {
                let bb = outlined.px_bounds();
                let w = (bb.width().ceil() as u32).max(1);
                let h = (bb.height().ceil() as u32).max(1);
                let mut alpha = vec![0u8; (w * h) as usize];
                outlined.draw(|gx, gy, cov| {
                    if gx < w && gy < h {
                        alpha[(gy * w + gx) as usize] = (cov * 255.0).round() as u8;
                    }
                });
                CachedGlyph {
                    left: bb.min.x.floor() as i32,
                    top: bb.min.y.floor() as i32,
                    w,
                    h,
                    alpha,
                }
            } else {
                CachedGlyph {
                    left: 0,
                    top: 0,
                    w: 0,
                    h: 0,
                    alpha: Vec::new(),
                }
            };
            self.glyph_cache.insert(key, entry);
        }

        let cg = &self.glyph_cache[&key];
        if cg.w == 0 || cg.h == 0 {
            return;
        }

        let dst_x0 = ix + cg.left;
        let dst_y0 = iy + cg.top;
        let dst_x1 = dst_x0 + cg.w as i32;
        let dst_y1 = dst_y0 + cg.h as i32;

        let x_start = dst_x0.max(clip.x0);
        let y_start = dst_y0.max(clip.y0);
        let x_end = dst_x1.min(clip.x1);
        let y_end = dst_y1.min(clip.y1);
        if x_start >= x_end || y_start >= y_end {
            return;
        }

        let stride = self.pixmap.width() as i32;
        let data = self.pixmap.data_mut();
        let gw = cg.w as i32;

        for py in y_start..y_end {
            let gy = py - dst_y0;
            let g_row = (gy * gw) as usize;
            let d_row = (py * stride) as usize;
            for px in x_start..x_end {
                let cov = cg.alpha[g_row + (px - dst_x0) as usize] as u32;
                if cov > 0 {
                    let alpha = (cov * a_col + 127) / 255;
                    if alpha > 0 {
                        blend_pixel(data, (d_row + px as usize) * 4, r_col, g_col, b_col, alpha);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_fallback_symbol(
        &mut self,
        ch: char,
        x: f32,
        baseline_y: f32,
        em: f32,
        adv: f32,
        argb: u32,
        ts: Transform,
        clip: ClipBox,
    ) {
        let cx = x + adv * 0.5;
        let cy = baseline_y - em * 0.34;
        let r = em * 0.28;
        let sw = (em * 0.11).max(1.0);
        match ch {
            '‖' => {
                let dx = r * 0.42;
                let mut pb = PathBuilder::new();
                pb.move_to(cx - dx, cy - r);
                pb.line_to(cx - dx, cy + r);
                pb.move_to(cx + dx, cy - r);
                pb.line_to(cx + dx, cy + r);
                if let Some(p) = pb.finish() {
                    self.stroke_path(&p, sw, argb, ts, clip);
                }
            }
            '▴' => {
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy - r * 0.85);
                pb.line_to(cx + r * 0.9, cy + r * 0.75);
                pb.line_to(cx - r * 0.9, cy + r * 0.75);
                pb.close();
                if let Some(p) = pb.finish() {
                    self.fill_path(&p, argb, ts, clip);
                }
            }
            '▾' => {
                let mut pb = PathBuilder::new();
                pb.move_to(cx - r * 0.9, cy - r * 0.75);
                pb.line_to(cx + r * 0.9, cy - r * 0.75);
                pb.line_to(cx, cy + r * 0.85);
                pb.close();
                if let Some(p) = pb.finish() {
                    self.fill_path(&p, argb, ts, clip);
                }
            }
            '▸' => {
                let mut pb = PathBuilder::new();
                pb.move_to(cx - r * 0.7, cy - r * 0.9);
                pb.line_to(cx + r * 0.85, cy);
                pb.line_to(cx - r * 0.7, cy + r * 0.9);
                pb.close();
                if let Some(p) = pb.finish() {
                    self.fill_path(&p, argb, ts, clip);
                }
            }
            '★' => {
                let mut pb = PathBuilder::new();
                let outer = r * 1.15;
                let inner = outer * 0.42;
                for i in 0..10 {
                    let ang = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let rad = if i % 2 == 0 { outer } else { inner };
                    let px = cx + rad * ang.cos();
                    let py = cy + rad * ang.sin();
                    if i == 0 {
                        pb.move_to(px, py);
                    } else {
                        pb.line_to(px, py);
                    }
                }
                pb.close();
                if let Some(p) = pb.finish() {
                    self.fill_path(&p, argb, ts, clip);
                }
            }
            '✕' | '✗' => {
                let d = r * 0.85;
                let mut pb = PathBuilder::new();
                pb.move_to(cx - d, cy - d);
                pb.line_to(cx + d, cy + d);
                pb.move_to(cx + d, cy - d);
                pb.line_to(cx - d, cy + d);
                if let Some(p) = pb.finish() {
                    self.stroke_path(&p, sw, argb, ts, clip);
                }
            }
            _ => {}
        }
    }
}

fn ensure_mask<'a>(
    mask_slot: &'a mut Option<Mask>,
    mask_clip: &mut Option<ClipBox>,
    pw_u: u32,
    ph_u: u32,
    clip: ClipBox,
) -> Option<&'a Mask> {
    let pw = pw_u as i32;
    let ph = ph_u as i32;
    if clip.x0 <= 0 && clip.y0 <= 0 && clip.x1 >= pw && clip.y1 >= ph {
        return None;
    }
    if *mask_clip != Some(clip) {
        let mut m = match mask_slot.take() {
            Some(existing) if existing.width() == pw_u && existing.height() == ph_u => existing,
            _ => Mask::new(pw_u, ph_u)?,
        };
        m.clear();
        let w = (clip.x1 - clip.x0) as f32;
        let h = (clip.y1 - clip.y0) as f32;
        if w > 0.0 && h > 0.0 {
            if let Some(rect) = Rect::from_xywh(clip.x0 as f32, clip.y0 as f32, w, h) {
                let path = PathBuilder::from_rect(rect);
                m.fill_path(&path, FillRule::Winding, false, Transform::identity());
            }
        }
        *mask_slot = Some(m);
        *mask_clip = Some(clip);
    }
    mask_slot.as_ref()
}

#[inline]
fn blend_pixel(data: &mut [u8], idx: usize, r: u32, g: u32, b: u32, alpha: u32) {
    if alpha >= 255 {
        data[idx] = r as u8;
        data[idx + 1] = g as u8;
        data[idx + 2] = b as u8;
        data[idx + 3] = 255;
    } else {
        let inv = 255 - alpha;
        let sr = (r * alpha + 127) / 255;
        let sg = (g * alpha + 127) / 255;
        let sb = (b * alpha + 127) / 255;
        data[idx] = (sr + (data[idx] as u32 * inv + 127) / 255).min(255) as u8;
        data[idx + 1] = (sg + (data[idx + 1] as u32 * inv + 127) / 255).min(255) as u8;
        data[idx + 2] = (sb + (data[idx + 2] as u32 * inv + 127) / 255).min(255) as u8;
        data[idx + 3] = 255;
    }
}

#[inline]
fn rf(data: &[u8], o: &mut usize) -> Result<f32, String> {
    if *o + 4 > data.len() {
        return Err("truncated f32".into());
    }
    let v = f32::from_le_bytes([data[*o], data[*o + 1], data[*o + 2], data[*o + 3]]);
    *o += 4;
    Ok(v)
}

#[inline]
fn ru32(data: &[u8], o: &mut usize) -> Result<u32, String> {
    if *o + 4 > data.len() {
        return Err("truncated u32".into());
    }
    let v = u32::from_le_bytes([data[*o], data[*o + 1], data[*o + 2], data[*o + 3]]);
    *o += 4;
    Ok(v)
}

#[inline]
fn skia_color(argb: u32) -> Color {
    Color::from_rgba8(
        ((argb >> 16) & 0xff) as u8,
        ((argb >> 8) & 0xff) as u8,
        (argb & 0xff) as u8,
        ((argb >> 24) & 0xff) as u8,
    )
}

#[inline]
fn font_slot(style: u8) -> usize {
    match style {
        0 | 6 => 0,
        1 | 3 | 5 => 1,
        2 | 4 | 7 => 2,
        8 => 3,
        _ => 4,
    }
}

#[inline]
fn text_align(style: u8) -> i32 {
    match style {
        3 | 4 | 6 | 8 | 9 => 0,
        5 | 7 | 11 => 1,
        _ => -1,
    }
}

fn rrect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<tiny_skia::Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    if r <= 0.05 {
        return Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

fn arc_path(cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> Option<tiny_skia::Path> {
    let sweep = sweep_deg.clamp(-360.0, 360.0);
    let steps = ((sweep.abs() / 4.0).ceil() as usize).clamp(4, 96);
    let a0 = start_deg.to_radians();
    let da = sweep.to_radians() / steps as f32;
    let mut pb = PathBuilder::new();
    for i in 0..=steps {
        let a = a0 + da * i as f32;
        let px = cx + r * a.cos();
        let py = cy + r * a.sin();
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.finish()
}
