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
/// A side's colour as text: the dark ones lifted until they read on a panel.
pub fn lifted(c: Color32) -> Color32 {
    let l = (0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b())) / 255.0;
    mix(c, Color32::WHITE, ((0.56 - l) / (1.0 - l)).max(0.0))
}
pub fn hp_col(k: f32) -> Color32 {
    if k > 0.6 {
        ok()
    } else if k > 0.3 {
        mid()
    } else {
        bad()
    }
}

/* ---------- color vision ---------- */

pub const VISIONS: [&str; 4] = ["Standard", "Deuteranopia (red-green)", "Protanopia (red-green)", "Tritanopia (blue-yellow)"];

/// Player colors for each preset after the first, in the order the catalog's
/// are used. Picked by search for the widest gaps under simulation of that
/// kind of color blindness (Machado 2009, full severity; CIEDE2000): the
/// nearest two of the first eight are 17 or more apart, of all twelve 14 or
/// more. The catalog's own come within 1.3, 3.3 and 6.5.
#[rustfmt::skip]
const PALETTES: [[(&str, u32); 12]; 3] = [
    [("Blue", 0x2f7de1), ("Yellow", 0xecec14), ("Crimson", 0xc81438), ("Cyan", 0x14ecec), ("Sage", 0x5ca480), ("Cobalt", 0x1414ec),
     ("Magenta", 0xec14a4), ("Forest", 0x145c38), ("Lilac", 0xc880ec), ("Plum", 0x803880), ("Mint", 0xc8ecc8), ("Orange", 0xec8038)],
    [("Blue", 0x2f7de1), ("Yellow", 0xecec14), ("Brown", 0x803814), ("Cyan", 0x38ecec), ("Peach", 0xeca480), ("Olive", 0x5c8014),
     ("Crimson", 0xec145c), ("Indigo", 0x5c38a4), ("Mint", 0xc8ecc8), ("Teal", 0x14a4a4), ("Pine", 0x14805c), ("Pink", 0xeca4ec)],
    [("Blue", 0x2f7de1), ("Red", 0xec1414), ("Cream", 0xd4eca4), ("Olive", 0x5c5c14), ("Magenta", 0xec38ec), ("Indigo", 0x5c14c8),
     ("Gold", 0xecc814), ("Green", 0x5cec38), ("Lilac", 0xc8a4ec), ("Moss", 0x80a45c), ("Bronze", 0xa48014), ("Plum", 0x80385c)],
];

static VISION: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static SHAPES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_vision(v: u8, shapes: bool) {
    VISION.store(v, std::sync::atomic::Ordering::Relaxed);
    SHAPES.store(shapes, std::sync::atomic::Ordering::Relaxed);
}
fn vision() -> usize {
    usize::from(VISION.load(std::sync::atomic::Ordering::Relaxed))
}
/// Whether shapes should say what colors say.
pub fn shapes() -> bool {
    SHAPES.load(std::sync::atomic::Ordering::Relaxed)
}
/// The preset's player colors, or none for the catalog's own.
pub fn palette() -> Option<&'static [(&'static str, u32); 12]> {
    vision().checked_sub(1).and_then(|v| PALETTES.get(v))
}
/// A color that carries meaning (good, warning, hostile, allied), as the
/// color vision preset shows it.
pub fn sig(v: u32) -> Color32 {
    let k = match v {
        0x4ade80 | 0x66ff99 | 0x3dff7a | 0x7dffa8 => 0,
        0xfacc15 | 0xff9944 | 0xd8c060 | 0xf0a040 => 1,
        0xf05545 | 0xff5544 | 0xff3b2f | 0xff5a40 | 0xff6a50 | 0xff4030 | 0xff6040 | 0xff5540 => 2,
        0x4db8ff => 3,
        _ => return hex(v),
    };
    match vision() {
        1 | 2 => hex([0x4da6ff, 0xffe04a, 0xe8590c, 0xffffff][k]),
        3 => hex([0x2fd9b0, 0xffe04a, 0xff4d5e, 0xffffff][k]),
        _ => LOOK.get().and_then(|l| [l.good, l.warn, l.bad].get(k).copied()).unwrap_or(hex(v)),
    }
}
pub fn ok() -> Color32 {
    sig(0x4ade80)
}
pub fn mid() -> Color32 {
    sig(0xfacc15)
}
pub fn bad() -> Color32 {
    sig(0xf05545)
}
pub fn alarm() -> Color32 {
    sig(0xff4030)
}

/// The outline of side `k`'s mark, `r` in size: 0 is your own.
pub fn side_mark(k: usize, c: Pos2, r: f32) -> Vec<Pos2> {
    let at = |pts: &[(f32, f32)]| pts.iter().map(|(x, y)| c + Vec2::new(x * r, y * r)).collect();
    let round = |n: usize| (0..n).map(|i| c + Vec2::angled(i as f32 / n as f32 * std::f32::consts::TAU) * r).collect();
    match k {
        0 => at(&[(-0.85, -0.85), (0.85, -0.85), (0.85, 0.85), (-0.85, 0.85)]),
        1 => round(12),
        2 => at(&[(-1.15, -0.9), (1.15, -0.9), (0.0, 1.15)]),
        3 => at(&[(0.0, -1.25), (1.25, 0.0), (0.0, 1.25), (-1.25, 0.0)]),
        4 => at(&[(0.0, -1.15), (1.15, 0.9), (-1.15, 0.9)]),
        5 => round(6),
        6 => at(&[(-1.3, -0.5), (1.3, -0.5), (1.3, 0.5), (-1.3, 0.5)]),
        _ => at(&[(-0.5, -1.3), (0.5, -1.3), (0.5, 1.3), (-0.5, 1.3)]),
    }
}
/// A side mark, filled, with a dark edge.
pub fn paint_mark(p: &Painter, k: usize, c: Pos2, r: f32, col: Color32) {
    p.add(Shape::convex_polygon(side_mark(k, c, r + 1.4), Color32::BLACK, Stroke::NONE));
    p.add(Shape::convex_polygon(side_mark(k, c, r), col, Stroke::NONE));
}
/// Notches where a health bar changes color.
pub fn hp_notches(p: &Painter, bar: Rect) {
    if shapes() {
        for k in [0.3, 0.6] {
            let x = bar.left() + bar.width() * k;
            p.line_segment([Pos2::new(x, bar.top()), Pos2::new(x, bar.bottom())], Stroke::new(1.0, Color32::WHITE));
        }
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

/// What a nation's console (`crate::skin`) puts in place of the colours above
/// while its screen is drawn. Its text is set in the narrow face of data plates.
#[derive(Clone, Copy)]
pub struct Look {
    pub tx: Color32,
    pub dim: Color32,
    pub line: Color32,
    pub gold: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
}
thread_local! {
    static LOOK: std::cell::Cell<Option<Look>> = const { std::cell::Cell::new(None) };
}
pub fn set_look(l: Option<Look>) {
    LOOK.set(l);
}
pub fn tx() -> Color32 {
    LOOK.get().map_or(TX, |l| l.tx)
}
pub fn dim() -> Color32 {
    LOOK.get().map_or(DIM, |l| l.dim)
}
pub fn line() -> Color32 {
    LOOK.get().map_or(LINE, |l| l.line)
}
pub fn gold() -> Color32 {
    LOOK.get().map_or(GOLD, |l| l.gold)
}

pub fn font(w: W, size: f32) -> FontId {
    let size = readable(size);
    if LOOK.get().is_some() {
        let name = match w {
            W::Regular => "p500",
            W::Semi => "p600",
            _ => "p700",
        };
        // It is drawn smaller than Inter.
        return FontId::new((size * 2.2).round() / 2.0, FontFamily::Name(name.into()));
    }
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
    add("p500", include_bytes!("../assets/fonts/BarlowSemiCondensed-500.ttf"));
    add("p600", include_bytes!("../assets/fonts/BarlowSemiCondensed-600.ttf"));
    add("p700", include_bytes!("../assets/fonts/BarlowSemiCondensed-700.ttf"));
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
    for (n, spare) in [("p500", "w500"), ("p600", "w600"), ("p700", "w700")] {
        let mut v = fam(n);
        v.insert(1, spare.into());
        defs.families.insert(FontFamily::Name(n.into()), v);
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
    /// Side of the minimap, and width of the selection card.
    pub mini: f32,
    pub info: f32,
    pub portrait: bool,
}
pub fn sizes(width: f32) -> Sizes {
    let (u, gap, mini, info) = if width >= 1900.0 {
        (76.0, 5.0, 220.0, 470.0)
    } else if width <= 1240.0 {
        (52.0, 4.0, 150.0, 290.0)
    } else if width <= 1500.0 {
        (60.0, 5.0, 178.0, 370.0)
    } else {
        (66.0, 5.0, 196.0, 420.0)
    };
    Sizes {
        u,
        gap,
        bar: 2.0 * u + gap + 16.0,
        mini,
        info,
        portrait: width > 1240.0,
    }
}

/* ---------- text ---------- */

#[derive(Clone)]
pub struct Txt {
    pub text: String,
    pub font: FontId,
    pub color: Color32,
    /// CSS letter-spacing in em.
    pub spacing: f32,
    pub upper: bool,
    pub max_width: f32,
    pub rows: usize,
    /// Rows centred under each other.
    pub centred: bool,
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
        centred: false,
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
        if self.centred {
            job.halign = egui::Align::Center;
        }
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
        // A centred galley is laid out around its own zero.
        p.galley(r.min - g.rect.min.to_vec2(), g, self.color);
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
/// A caption for a button or tile `w` wide: two lines, broken only at
/// spaces. The type steps down a little so its longest word fits and nothing
/// is cut; a name still too long for two lines gets a third.
pub fn caption(text: &str, weight: W, size: f32, color: Color32, w: f32, ctx: &egui::Context) -> Txt {
    let mut f = font(weight, size);
    loop {
        let widest = text.split_whitespace().map(|word| txt(word, f.clone(), color).size(ctx).x).fold(0.0, f32::max);
        let rows = txt(text, f.clone(), color).width(w).rows(9).galley(ctx).rows.len();
        if (widest <= w && (rows <= 2 || (rows == 3 && f.size <= 10.0))) || f.size <= 6.5 {
            let mut t = txt(text, f, color).width(w).rows(rows.clamp(1, 3));
            t.centred = true;
            return t;
        }
        f.size -= 0.5;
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
