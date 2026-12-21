//! The look of the browser game, in egui: the CSS colours and sizes from
//! `src/index.tpl.html`, its fonts, and painter helpers for the gradients,
//! glows and letter-spaced capitals the HTML HUD is made of.

use eframe::egui::{
    self, epaint, pos2, text::LayoutJob, Align2, Color32, CornerRadius, FontData, FontDefinitions,
    FontFamily, FontId, Galley, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2,
};
use std::sync::Arc;

/* :root{--acc:#6fa8dc;--bg:#0b0f14;--pan:#131a22;--pan2:#1b2530;--line:#2c3a48;--tx:#dfe7ee;--dim:#8a9aaa;--gold:#ffd040} */
pub const ACC: Color32 = hex(0x6fa8dc);
pub const BG: Color32 = hex(0x0b0f14);
pub const PAN: Color32 = hex(0x131a22);
pub const PAN2: Color32 = hex(0x1b2530);
pub const LINE: Color32 = hex(0x2c3a48);
pub const TX: Color32 = hex(0xdfe7ee);
/// Secondary text. Lifted from the CSS #8a9aaa so small print keeps a
/// 7:1 contrast on the panels.
pub const DIM: Color32 = hex(0x9fafbf);
pub const GOLD: Color32 = hex(0xffd040);
pub const OK: Color32 = hex(0x4ade80);
pub const MID: Color32 = hex(0xfacc15);
pub const BAD: Color32 = hex(0xf05545);
pub const WARN_TX: Color32 = hex(0xffd9d4);

pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
/// `#rrggbbaa` as written in the CSS.
pub fn hexa(v: u32) -> Color32 {
    Color32::from_rgba_unmultiplied((v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub fn alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, ca] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (ca as f32 * a.clamp(0.0, 1.0)) as u8)
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(l(ar, br), l(ag, bg), l(ab, bb), l(aa, ba))
}
/// Hex string from the catalog (`"#6fa8dc"`).
pub fn css(s: &str) -> Color32 {
    u32::from_str_radix(s.trim_start_matches('#'), 16).map_or(ACC, hex)
}
pub fn hp_col(k: f32) -> Color32 {
    if k > 0.6 {
        OK
    } else if k > 0.3 {
        MID
    } else {
        BAD
    }
}

/// Font weights. The game always draws with its bundled Inter (and
/// JetBrains Mono for key caps), so text looks the same on every platform
/// and every Steam machine. Body text is Inter Medium: light text on dark
/// panels reads thin at Regular weight.
#[derive(Clone, Copy)]
pub enum W {
    Regular,
    Semi,
    Bold,
    Heavy,
    Black,
    Mono,
}

/// Player's text size from Options, in thousandths (1000 = standard).
static TEXT_SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1000);
pub fn set_text_scale(k: f32) {
    let k = if k.is_finite() { k.clamp(0.9, 1.4) } else { 1.0 };
    TEXT_SCALE.store((k * 1000.0).round() as u32, std::sync::atomic::Ordering::Relaxed);
}
pub fn text_scale() -> f32 {
    TEXT_SCALE.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0
}

/// Point size actually drawn for a design size. Small print is lifted
/// toward 13 px (9 px labels draw at about 10.7, 12 px body at 12.6), so
/// nothing in the game is set below a comfortable reading size; then the
/// player's Text size option scales everything.
pub fn readable(size: f32) -> f32 {
    let lifted = if size < 13.0 { size + (13.0 - size) * 0.42 } else { size };
    (lifted * text_scale() * 2.0).round() / 2.0
}

pub fn font(w: W, size: f32) -> FontId {
    let size = readable(size);
    let name = match w {
        W::Regular => return FontId::proportional(size),
        W::Mono => "mono",
        W::Semi => "w600",
        W::Bold => "w700",
        W::Heavy => "w800",
        W::Black => "w900",
    };
    FontId::new(size, FontFamily::Name(name.into()))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        defs.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    };
    add("w500", include_bytes!("../assets/fonts/Inter-Medium.otf"));
    add("w600", include_bytes!("../assets/fonts/Inter-SemiBold.otf"));
    add("w700", include_bytes!("../assets/fonts/Inter-Bold.otf"));
    add("w800", include_bytes!("../assets/fonts/Inter-ExtraBold.otf"));
    add("w900", include_bytes!("../assets/fonts/Inter-Black.otf"));
    add("mono", include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"));
    let fallback: Vec<String> = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let fam = |first: &str| {
        let mut v = vec![first.to_string()];
        v.extend(fallback.iter().cloned());
        v
    };
    defs.families.insert(FontFamily::Proportional, fam("w500"));
    defs.families.insert(FontFamily::Monospace, fam("mono"));
    for n in ["w600", "w700", "w800", "w900", "mono"] {
        defs.families.insert(FontFamily::Name(n.into()), fam(n));
    }
    ctx.set_fonts(defs);
}

/// Sizes for egui's own widgets (sliders, combo boxes, text fields and
/// dialogs), matched to the hand-drawn screens and the Text size option.
pub fn install_text_styles(style: &mut egui::Style) {
    use egui::TextStyle as T;
    style.text_styles = [
        (T::Small, FontId::proportional(readable(12.0))),
        (T::Body, FontId::proportional(readable(14.5))),
        (T::Button, FontId::proportional(readable(14.5))),
        (T::Heading, FontId::new(readable(20.0), FontFamily::Name("w800".into()))),
        (T::Monospace, FontId::monospace(readable(13.0))),
    ]
    .into();
}

/// `--u`, `--gap` and `--bar` from the media queries.
#[derive(Clone, Copy)]
pub struct Sizes {
    pub u: f32,
    pub gap: f32,
    pub bar: f32,
    pub portrait: bool,
}
pub fn sizes(width: f32) -> Sizes {
    let (u, gap) = if width >= 1900.0 {
        (76.0, 5.0)
    } else if width <= 1240.0 {
        (52.0, 4.0)
    } else if width <= 1500.0 {
        (60.0, 5.0)
    } else {
        (66.0, 5.0)
    };
    Sizes {
        u,
        gap,
        bar: 2.0 * u + gap + 16.0,
        portrait: width > 1240.0,
    }
}

/* ---------- text ---------- */

pub struct Txt {
    pub text: String,
    pub font: FontId,
    pub color: Color32,
    /// CSS letter-spacing in em.
    pub spacing: f32,
    pub upper: bool,
    pub max_width: f32,
    pub rows: usize,
}
pub fn txt(text: &str, font: FontId, color: Color32) -> Txt {
    Txt {
        text: text.to_owned(),
        font,
        color,
        spacing: 0.0,
        upper: false,
        max_width: f32::INFINITY,
        rows: 1,
    }
}
impl Txt {
    /// Letter spacing in em. Wide tracking makes small capitals hard to
    /// read, so it is capped by size: 0.06 em under 13 px, 0.1 em under 22.
    pub fn spaced(mut self, em: f32) -> Self {
        let cap = if self.font.size < 13.0 {
            0.06
        } else if self.font.size < 22.0 {
            0.1
        } else {
            em
        };
        self.spacing = em.min(cap);
        self
    }
    pub fn upper(mut self) -> Self {
        self.upper = true;
        self
    }
    pub fn width(mut self, w: f32) -> Self {
        self.max_width = w;
        self
    }
    pub fn rows(mut self, n: usize) -> Self {
        self.rows = n;
        self
    }
    pub fn galley(&self, ctx: &egui::Context) -> Arc<Galley> {
        let s = if self.upper {
            self.text.to_uppercase()
        } else {
            self.text.clone()
        };
        let mut job = LayoutJob::single_section(
            s,
            egui::TextFormat {
                font_id: self.font.clone(),
                extra_letter_spacing: self.spacing * self.font.size,
                color: self.color,
                // Wrapped paragraphs get open leading; single lines and
                // two-line captions in buttons and tiles keep a tight box.
                line_height: (self.rows > 1 && self.max_width >= 160.0).then_some(self.font.size * 1.38),
                ..Default::default()
            },
        );
        job.wrap = egui::text::TextWrapping {
            max_width: self.max_width,
            max_rows: self.rows,
            break_anywhere: false,
            overflow_character: Some('…'),
        };
        ctx.fonts_mut(|f| f.layout_job(job))
    }
    /// Paint at `pos` aligned by `align`; returns the rect it covers.
    pub fn paint(&self, p: &Painter, pos: Pos2, align: Align2) -> Rect {
        let g = self.galley(p.ctx());
        let mut size = g.size();
        // Letter spacing also trails the last glyph; CSS does too, but centred
        // capitals look better without it.
        if self.spacing > 0.0 {
            size.x -= self.spacing * self.font.size;
        }
        let r = align.anchor_size(pos, size);
        p.galley(r.min, g, self.color);
        r
    }
    pub fn size(&self, ctx: &egui::Context) -> Vec2 {
        let mut s = self.galley(ctx).size();
        if self.spacing > 0.0 {
            s.x -= self.spacing * self.font.size;
        }
        s
    }
}
/// A caption for a button or tile `w` wide, wrapped to two lines: the
/// size steps down (to 80% at most) until its longest word fits, so a name
/// like "Switchblade 600" is never split inside a word.
pub fn caption(text: &str, weight: W, size: f32, color: Color32, w: f32, ctx: &egui::Context) -> Txt {
    let mut s = size;
    loop {
        let widest = text
            .split_whitespace()
            .map(|word| txt(word, font(weight, s), color).size(ctx).x)
            .fold(0.0, f32::max);
        // With a larger Text size the tiles stay the same size, so the
        // caption may give back what the option added.
        if widest <= w || s <= size * 0.8 / text_scale() {
            return txt(text, font(weight, s), color).width(w).rows(2);
        }
        s -= 0.5;
    }
}

/// One line of text no wider than `w`: steps the size down (as far as
/// 60%) until it fits.
pub fn fit_line(t: Txt, w: f32, ctx: &egui::Context) -> Txt {
    let design = t.font.size;
    let mut t = t;
    while t.size(ctx).x > w && t.font.size > design * 0.6 {
        t.font.size -= 0.5;
    }
    t
}

/// Text with a soft dark outline (`text-shadow: 0 1px 3px #000`).
pub fn paint_shadowed(p: &Painter, t: &Txt, pos: Pos2, align: Align2) -> Rect {
    let s = Txt {
        text: t.text.clone(),
        font: t.font.clone(),
        color: hexa(0x000000b0),
        ..*t
    };
    for o in [Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, -1.0)] {
        s.paint(p, pos + o, align);
    }
    t.paint(p, pos, align)
}

/* ---------- shapes ---------- */

pub fn rrect_path(rect: Rect, r: f32) -> Vec<Pos2> {
    let mut path = Vec::new();
    epaint::tessellator::path::rounded_rectangle(
        &mut path,
        epaint::RoundedRect::new(rect, CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)),
    );
    path
}
/// A rounded rect filled by `f(point)`: linear or radial gradients. The
/// shape is cut into rings from the centre so radial fills look smooth.
pub fn shade(p: &Painter, rect: Rect, r: f32, rings: usize, f: impl Fn(Pos2) -> Color32) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let path = rrect_path(rect, r);
    let c = rect.center();
    let n = path.len() as u32;
    let mut m = Mesh::default();
    m.colored_vertex(c, f(c));
    let rings = rings.max(1);
    for k in 1..=rings {
        let t = k as f32 / rings as f32;
        for q in &path {
            let v = c + (*q - c) * t;
            m.colored_vertex(v, f(v));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(0, 1 + i, 1 + j);
    }
    for k in 1..rings as u32 {
        let a = 1 + (k - 1) * n;
        let b = 1 + k * n;
        for i in 0..n {
            let j = (i + 1) % n;
            m.add_triangle(a + i, b + i, b + j);
            m.add_triangle(a + i, b + j, a + j);
        }
    }
    p.add(Shape::mesh(m));
}
/// `linear-gradient(180deg, stops...)` over a rounded rect.
pub fn vgrad(p: &Painter, rect: Rect, r: f32, stops: &[(f32, Color32)]) {
    let stops = stops.to_vec();
    let h = rect.height().max(1.0);
    // Enough rings that each stop boundary gets a vertex row nearby.
    let top = rect.top();
    vgrad_rows(p, rect, r, &stops, |y| (y - top) / h);
}
fn vgrad_rows(p: &Painter, rect: Rect, r: f32, stops: &[(f32, Color32)], t: impl Fn(f32) -> f32) {
    if r <= 0.5 {
        // Plain rect: one strip per stop.
        let mut m = Mesh::default();
        let mut ys: Vec<f32> = stops.iter().map(|s| s.0).collect();
        ys.insert(0, 0.0);
        ys.push(1.0);
        ys.dedup();
        let mut idx = 0;
        for y in ys {
            let yy = rect.top() + rect.height() * y.clamp(0.0, 1.0);
            let c = stop_at(stops, y);
            m.colored_vertex(pos2(rect.left(), yy), c);
            m.colored_vertex(pos2(rect.right(), yy), c);
            if idx > 0 {
                let b = idx * 2;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b + 1, b);
            }
            idx += 1;
        }
        p.add(Shape::mesh(m));
        return;
    }
    shade(p, rect, r, 8, |q| stop_at(stops, t(q.y)));
}
pub fn stop_at(stops: &[(f32, Color32)], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for w in stops.windows(2) {
        if t <= w[1].0 {
            let k = (t - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
            return mix(w[0].1, w[1].1, k);
        }
    }
    stops[stops.len() - 1].1
}
/// `linear-gradient(90deg, ...)`: left to right over a plain rect.
pub fn hgrad(p: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    let mut m = Mesh::default();
    for (i, (t, c)) in stops.iter().enumerate() {
        let x = rect.left() + rect.width() * t;
        m.colored_vertex(pos2(x, rect.top()), *c);
        m.colored_vertex(pos2(x, rect.bottom()), *c);
        if i > 0 {
            let b = i as u32 * 2;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b + 1, b);
        }
    }
    p.add(Shape::mesh(m));
}
/// `radial-gradient(circle at cx cy, inner, outer)` over a rounded rect.
pub fn radial(p: &Painter, rect: Rect, r: f32, at: Vec2, inner: Color32, outer: Color32, reach: f32) {
    let c = rect.min + rect.size() * at;
    let reach = reach.max(1.0);
    shade(p, rect, r, 10, |q| mix(inner, outer, (q - c).length() / reach));
}
/// `box-shadow: 0 y blur color`.
pub fn shadow(p: &Painter, rect: Rect, r: f32, y: f32, blur: f32, color: Color32) {
    let s = epaint::Shadow {
        offset: [0, y as i8],
        blur: blur.clamp(0.0, 255.0) as u8,
        spread: 0,
        color,
    };
    p.add(s.as_shape(rect, CornerRadius::same(r as u8)));
}
/// Inner rim (`inset 0 0 0 1px color`).
pub fn ring(p: &Painter, rect: Rect, r: f32, w: f32, color: Color32) {
    p.rect_stroke(rect, r, Stroke::new(w, color), egui::StrokeKind::Inside);
}
pub fn outline(p: &Painter, rect: Rect, r: f32, w: f32, color: Color32) {
    p.rect_stroke(rect, r, Stroke::new(w, color), egui::StrokeKind::Outside);
}
/// Glow around a shape (`0 0 Npx color`).
pub fn glow(p: &Painter, rect: Rect, r: f32, blur: f32, color: Color32) {
    shadow(p, rect, r, 0.0, blur, color);
}
/// Picture filling `rect` like `background-size: cover`.
pub fn cover(p: &Painter, rect: Rect, r: f32, tex: &egui::TextureHandle, tint: Color32) {
    let [w, h] = tex.resolution();
    let (iw, ih) = (w as f32, h as f32);
    let k = (rect.width() / iw).max(rect.height() / ih);
    let (sw, sh) = (rect.width() / k / iw, rect.height() / k / ih);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), Vec2::new(sw, sh));
    p.add(Shape::Rect(
        epaint::RectShape::filled(rect, CornerRadius::same(r as u8), tint).with_texture(tex.id(), uv),
    ));
}
/// Fills `rect` with a picture zoomed by `zoom` around its centre.
pub fn cover_zoom(p: &Painter, rect: Rect, r: f32, tex: &egui::TextureHandle, zoom: f32, tint: Color32) {
    let [w, h] = tex.resolution();
    let (iw, ih) = (w as f32, h as f32);
    let k = (rect.width() / iw).max(rect.height() / ih) * zoom;
    let (sw, sh) = (rect.width() / k / iw, rect.height() / k / ih);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), Vec2::new(sw, sh));
    p.add(Shape::Rect(
        epaint::RectShape::filled(rect, CornerRadius::same(r as u8), tint).with_texture(tex.id(), uv),
    ));
}

/// The keycap in the corner of command and power buttons (`.key`).
pub fn keycap(p: &Painter, at: Pos2, key: &str) {
    let t = txt(key, font(W::Mono, 9.0), Color32::WHITE);
    let w = t.size(p.ctx()).x.max(10.0) + 4.0;
    let r = Rect::from_min_size(at, Vec2::new(w.max(14.0), 14.0));
    shadow(p, r, 4.0, 1.0, 2.0, hexa(0x000000aa));
    vgrad(p, r, 4.0, &[(0.0, hex(0x3a4756)), (1.0, hex(0x1b232d))]);
    p.line_segment(
        [r.left_top() + Vec2::new(3.0, 1.0), r.right_top() + Vec2::new(-3.0, 1.0)],
        Stroke::new(1.0, hexa(0xffffff30)),
    );
    outline(p, r, 4.0, 1.0, hexa(0x00000099));
    t.paint(p, r.center() + Vec2::new(0.0, 0.5), Align2::CENTER_CENTER);
}
/// The padlock drawn on locked buttons.
pub fn lock(p: &Painter, c: Pos2, s: f32, color: Color32) {
    let k = s / 16.0;
    let body = Rect::from_min_max(c + Vec2::new(-5.0, -1.0) * k, c + Vec2::new(5.0, 7.0) * k);
    p.rect_filled(body.translate(Vec2::new(0.0, 1.0)), 1.0, hexa(0x00000099));
    p.rect_filled(body, 1.0, color);
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = std::f32::consts::PI * (i as f32 / 12.0);
            c + Vec2::new(-a.cos() * 3.0, -1.0 - a.sin() * 4.5) * k
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(2.0 * k, color)));
}
/// `.big` menu button: returns true when clicked.
pub fn big_button(ui: &mut egui::Ui, rect: Rect, label: &str, go: bool) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(("big", label)), egui::Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    let (bg, edge) = match (go, hov) {
        (true, false) => (hex(0x1f4a2c), hex(0x3f8f55)),
        (true, true) => (hex(0x27603a), hex(0x3f8f55)),
        (false, false) => (PAN2, LINE),
        (false, true) => (hex(0x22303d), ACC),
    };
    p.rect_filled(rect, 0.0, bg);
    ring(p, rect, 0.0, 1.0, edge);
    txt(label, font(W::Regular, 15.0), if hov { Color32::WHITE } else { TX })
        .spaced(0.2)
        .upper()
        .paint(p, rect.center(), Align2::CENTER_CENTER);
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        crate::audio::play(crate::audio::Sfx::Click);
    }
    resp.clicked()
}
/// `.tb` top-bar button.
pub fn tb_button(ui: &mut egui::Ui, rect: Rect, label: &str) -> bool {
    let resp = ui.interact(rect, ui.scope_id().with(("tb", label)), egui::Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    p.rect_filled(rect, 0.0, PAN2);
    ring(p, rect, 0.0, 1.0, if hov { ACC } else { LINE });
    txt(label, font(W::Regular, 11.0), if hov { Color32::WHITE } else { TX })
        .spaced(0.08)
        .upper()
        .paint(p, rect.center(), Align2::CENTER_CENTER);
    resp.clicked()
}
pub fn tb_width(ctx: &egui::Context, label: &str) -> f32 {
    txt(label, font(W::Regular, 11.0), TX).spaced(0.08).upper().size(ctx).x + 26.0
}
/// Money as the buttons show it: $950, $1.2k, $12.5k.
pub fn money(c: i32) -> String {
    if c < 1000 {
        format!("${c}")
    } else {
        let k = (c as f64 / 1000.0 * 100.0).round() / 100.0;
        let s = format!("{k}");
        format!("${s}k")
    }
}
/// 12,345
pub fn thousands(v: i64) -> String {
    let neg = v < 0;
    let s = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}
