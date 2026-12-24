//! A match screen built as a piece of hardware. A nation that has one (so far
//! the United States) gets its console in place of the plain panels, unless
//! Options says otherwise. The metalwork is drawn by `tools/skins` at twice
//! the size of the interface and fitted once to the pixels of the screen, so
//! it stays sharp at any size; everything that changes is drawn over it.

use crate::hud::Btn;
use crate::keys::{self, Action};
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{art::Art, Match};
use eframe::egui::{self, pos2, Align2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::collections::HashMap;
use std::sync::Arc;

pub const TX: Color32 = hex(0xf1eddf);
pub const DIM: Color32 = hex(0xc0bba6);
pub const LINE: Color32 = hex(0x5e5f54);

/// Pixels per point the parts are drawn at.
const DRAWN: f32 = 2.0;

/// One nation's console: the colours of all its parts, what they cover, and
/// where each part is on the sheet.
struct Kit {
    faction: &'static str,
    rgb: &'static [u8],
    cover: &'static [u8],
    parts: &'static str,
}
static KITS: &[Kit] = &[Kit {
    faction: "coalition",
    rgb: include_bytes!("../assets/skins/us.jpg"),
    cover: include_bytes!("../assets/skins/us.a.gz"),
    parts: include_str!("../assets/skins/us.txt"),
}];

// Measures of the parts, in points at full size, as in tools/skins/us.py.
const LIP: f32 = 14.0;
const DECK: f32 = 160.0;
/// What stays in sight of the deck when it is folded away.
const RAIL: f32 = 20.0;
const MAP: Vec2 = Vec2::new(258.0, 282.0);
const CARD: Vec2 = Vec2::new(466.0, 176.0);
const POD: Vec2 = Vec2::new(640.0, 64.0);
const MOUNT: Vec2 = Vec2::new(112.0, 62.0);
const TILE: Vec2 = Vec2::new(94.0, 58.0);
const GAP: f32 = 4.0;
/// The deck is never longer than this, however wide the screen.
const LONGEST: f32 = 1340.0;
/// How far the tray and the card go down to be out of the way.
const AWAY: Vec2 = Vec2::new(DECK - RAIL, CARD.y - 6.0 - RAIL);

struct Part {
    tex: egui::TextureHandle,
    size: Vec2,
}

pub struct Skin {
    faction: &'static str,
    /// Size of the console: 1 is the size it is drawn for.
    pub k: f32,
    ppp: f32,
    parts: HashMap<&'static str, Part>,
    scan: egui::TextureHandle,
}

/// Where everything stands this frame.
pub struct Lay {
    pub map: Rect,
    pub keys: Rect,
    /// Glass of the tray and of the card.
    pub well: Rect,
    pub card: Rect,
    pub power: Rect,
    pub money: Rect,
    pub supply: Rect,
    /// The key that folds the tray away.
    pub fold: Rect,
    /// Where the first power is mounted; the others follow below it.
    pub rack: Pos2,
    pub racks: usize,
    /// Whether anything of the tray and of the card is up.
    pub open: bool,
    /// Rows of tiles in sight.
    pub rows: usize,
    /// Upper edge of the console between the map and the card.
    pub top: f32,
    deck: Pos2,
    deck_to: f32,
    card_at: Pos2,
    pod: Pos2,
    map_at: Pos2,
    pub tile: Vec2,
    pub gap: f32,
    pub cols: usize,
}

/// The console of the player's nation, fitted to this screen.
pub fn current(ctx: &egui::Context, m: &mut Match) -> Option<Arc<Skin>> {
    if m.spectate || !crate::prefs::get().console {
        return None;
    }
    let faction = m.me_player().faction.key();
    let kit = KITS.iter().find(|k| k.faction == faction)?;
    let ppp = ctx.pixels_per_point();
    let k = ((0.5 + ctx.content_rect().width() / 1920.0 * 0.45) * 20.0).round() / 20.0;
    let k = k.clamp(0.75, 1.0);
    if m.hud.skin.as_ref().is_none_or(|s| s.faction != kit.faction || s.k != k || (s.ppp - ppp).abs() > 0.001) {
        m.hud.skin = kit.fit(ctx, k, ppp).map(Arc::new);
    }
    m.hud.skin.clone()
}

impl Kit {
    fn fit(&self, ctx: &egui::Context, k: f32, ppp: f32) -> Option<Skin> {
        let sheet = image::load_from_memory_with_format(self.rgb, image::ImageFormat::Jpeg).ok()?.to_rgb8();
        let (w, h) = sheet.dimensions();
        let mut cover = Vec::with_capacity((w * h) as usize);
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(self.cover), &mut cover).ok()?;
        if cover.len() != (w * h) as usize {
            return None;
        }
        for row in cover.chunks_exact_mut(w as usize) {
            let mut v = 0u8;
            for b in row {
                v = v.wrapping_add(*b);
                *b = v;
            }
        }
        let mut parts = HashMap::new();
        for line in self.parts.lines() {
            let mut f = line.split(' ');
            let name = f.next()?;
            let n: Vec<u32> = f.filter_map(|v| v.parse().ok()).collect();
            let &[px, py, pw, ph] = &n[..] else { return None };
            let cut = image::RgbaImage::from_fn(pw, ph, |x, y| {
                let c = sheet.get_pixel(px + x, py + y);
                let a = cover[((py + y) * w + px + x) as usize];
                let m = |v: u8| (u32::from(v) * u32::from(a) / 255) as u8;
                image::Rgba([m(c[0]), m(c[1]), m(c[2]), a])
            });
            let to = |v: u32| ((v as f32 / DRAWN * k * ppp).round() as u32).max(1);
            let (nw, nh) = (to(pw), to(ph));
            let fitted = if (nw, nh) == (pw, ph) { cut } else { image::imageops::resize(&cut, nw, nh, image::imageops::FilterType::CatmullRom) };
            let img = egui::ColorImage::from_rgba_premultiplied([nw as usize, nh as usize], fitted.as_raw());
            let tex = ctx.load_texture(format!("skin:{name}"), img, egui::TextureOptions::LINEAR);
            parts.insert(name, Part { tex, size: Vec2::new(nw as f32, nh as f32) / ppp });
        }
        // One light line in three, over the displays.
        let (line, every) = ((ppp * 0.9).round().max(1.0) as usize, (ppp * 3.0).round().max(3.0) as usize);
        let mut img = egui::ColorImage::filled([1, every], Color32::TRANSPARENT);
        for y in 0..line {
            img[(0, y)] = Color32::from_rgba_unmultiplied(0xb4, 0xd2, 0xbc, 255);
        }
        let opts = egui::TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..egui::TextureOptions::NEAREST };
        let scan = ctx.load_texture("skin:scan", img, opts);
        Some(Skin { faction: self.faction, k, ppp, parts, scan })
    }
}

impl Skin {
    fn snap(&self, v: f32) -> f32 {
        (v * self.ppp).round() / self.ppp
    }
    fn snap2(&self, p: Pos2) -> Pos2 {
        pos2(self.snap(p.x), self.snap(p.y))
    }

    /// The deck from left to right.
    fn deck(&self, screen: Rect) -> (f32, f32) {
        let s = |v: f32| self.snap(v * self.k);
        let x = screen.left() + s(MAP.x - 8.0);
        (x, (screen.right() - self.parts["card"].size.x + s(18.0)).min(x + s(LONGEST)))
    }
    /// Tiles of full size side by side.
    pub fn cols(&self, screen: Rect) -> usize {
        let (a, b) = self.deck(screen);
        ((((b - a) / self.k - 42.0 + GAP) / (TILE.x + GAP)).floor() as usize).max(1)
    }
    /// How far down the tray and the card should stand for `rows` of buttons.
    pub fn depth(rows: usize, away: bool) -> Vec2 {
        if away {
            AWAY
        } else {
            Vec2::new(if rows < 2 { TILE.y + GAP + 4.0 } else { 0.0 }, 0.0)
        }
    }

    /// `low`: how far the tray and the card are sunk, as `depth` has it.
    pub fn lay(&self, screen: Rect, low: Vec2, powers: usize) -> Lay {
        let k = self.k;
        let s = |v: f32| self.snap(v * k);
        let map_at = pos2(screen.left(), self.snap(screen.bottom()) - self.parts["map"].size.y);
        let on = |o: Pos2, x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(o + Vec2::new(s(x0), s(y0)), o + Vec2::new(s(x1), s(y1)));
        let (deck_x, deck_to) = self.deck(screen);
        let top = self.snap(screen.bottom() - s(DECK) + low.x * k);
        let deck = pos2(deck_x, top - s(LIP));
        let card_at = pos2(self.snap(deck_to - s(18.0)), self.snap(screen.bottom() - s(CARD.y) + low.y * k));
        // In the middle of the screen, but clear of the fold key.
        let mid = screen.center().x.min(deck_to - s(POD.x / 2.0 + 100.0)).max(deck.x + s(POD.x / 2.0 + 8.0));
        let pod = self.snap2(pos2(mid - s(POD.x / 2.0), top + s(18.0) - s(POD.y)));
        let well = Rect::from_min_max(pos2(deck.x + s(19.0), top + s(25.0)), pos2(deck_to - s(19.0), top + s(DECK - 8.0)));
        let tile = Vec2::new(s(TILE.x), s(TILE.y));
        let gap = s(GAP);
        // One column of powers, two where it would reach too far up.
        let foot = screen.bottom() - s(CARD.y - 8.0);
        let rows = (((foot - screen.top() - 60.0) / s(MOUNT.y)).floor() as usize).max(1);
        let racks = powers.div_ceil(rows).max(1);
        let rack = pos2(self.snap(screen.right()) - self.parts["mount"].size.x, foot - powers.div_ceil(racks) as f32 * s(MOUNT.y));
        Lay {
            map: on(map_at, 17.0, 60.0, 229.0, 272.0),
            keys: on(map_at, 8.0, 16.0, 219.0, 44.0),
            well,
            card: on(card_at, 35.0, 34.0, CARD.x - 16.0, CARD.y - 11.0),
            power: on(pod, 31.0, 22.0, 192.0, 48.0),
            money: on(pod, 220.0, 18.5, 420.0, 48.5),
            supply: on(pod, 448.0, 22.0, 609.0, 48.0),
            fold: Rect::from_min_size(pos2(deck_to - s(176.0 - 82.0), top + s(2.4)), Vec2::new(s(36.0), s(13.2))),
            rack,
            racks,
            open: low.x < AWAY.x - 1.0,
            rows: if low.x > TILE.y { 1 } else { 2 },
            top,
            deck,
            deck_to,
            card_at,
            pod,
            map_at,
            tile,
            gap,
            cols: self.cols(screen),
        }
    }

    /// What of the screen the console takes.
    pub fn blocks(&self, l: &Lay, screen: Rect) -> Vec<Rect> {
        let to = |r: Rect| Rect::from_min_max(r.min, pos2(r.right(), screen.bottom()));
        let map = Rect::from_min_size(l.map_at + Vec2::new(0.0, 5.0 * self.k), self.parts["map"].size);
        let card = Rect::from_min_max(l.card_at + Vec2::new(14.0, 6.0) * self.k, pos2(l.card_at.x + self.parts["card"].size.x, screen.bottom()));
        let deck = Rect::from_min_max(pos2(l.deck.x, l.top), pos2(l.deck_to, screen.bottom()));
        let pod = Rect::from_min_size(l.pod + Vec2::new(4.0, 4.0) * self.k, self.parts["pod"].size - Vec2::splat(8.0) * self.k);
        vec![to(map), card, deck, pod]
    }

    fn quad(m: &mut Mesh, to: Rect, uv: Rect, tint: Color32) {
        if to.width() > 0.01 && to.height() > 0.01 {
            m.add_rect_with_uv(to, uv, tint);
        }
    }
    fn part(&self, p: &Painter, name: &str, at: Pos2) {
        self.cut(p, name, at, f32::INFINITY);
    }
    /// The first `w` points of a part.
    fn cut(&self, p: &Painter, name: &str, at: Pos2, w: f32) {
        let t = &self.parts[name];
        let w = w.min(t.size.x);
        let mut m = Mesh::with_texture(t.tex.id());
        Self::quad(&mut m, Rect::from_min_size(at, Vec2::new(w, t.size.y)), Rect::from_min_max(Pos2::ZERO, pos2(w / t.size.x, 1.0)), Color32::WHITE);
        p.add(Shape::mesh(m));
    }
    /// A part cut to `r` from its four corners inward, so nothing on it is
    /// stretched; only past its own size does its middle give.
    pub fn frame(&self, p: &Painter, name: &str, r: Rect, tint: Color32) {
        p.add(self.framed(name, r, tint));
    }
    pub fn framed(&self, name: &str, r: Rect, tint: Color32) -> Shape {
        let t = &self.parts[name];
        let r = Rect::from_min_max(self.snap2(r.min), self.snap2(r.max));
        let spans = |want: f32, have: f32| {
            if want <= have {
                let a = self.snap(want / 2.0);
                [(0.0, a, 0.0, a), (a, want, have - want + a, have), (0.0, 0.0, 0.0, 0.0)]
            } else {
                let a = self.snap(have * 0.45);
                [(0.0, a, 0.0, a), (a, want - a, a, have - a), (want - a, want, have - a, have)]
            }
        };
        let (xs, ys) = (spans(r.width(), t.size.x), spans(r.height(), t.size.y));
        let mut m = Mesh::with_texture(t.tex.id());
        for (y0, y1, v0, v1) in ys {
            for (x0, x1, u0, u1) in xs {
                let uv = Rect::from_min_max(pos2(u0 / t.size.x, v0 / t.size.y), pos2(u1 / t.size.x, v1 / t.size.y));
                Self::quad(&mut m, Rect::from_min_max(r.min + Vec2::new(x0, y0), r.min + Vec2::new(x1, y1)), uv, tint);
            }
        }
        Shape::mesh(m)
    }
    pub fn scan(&self, p: &Painter, r: Rect, a: f32) {
        let mut m = Mesh::with_texture(self.scan.id());
        let n = r.height() * self.ppp / self.scan.resolution()[1] as f32;
        Self::quad(&mut m, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, n)), theme::alpha(Color32::WHITE, a));
        p.add(Shape::mesh(m));
    }

    /// The metal: everything the readings and buttons stand on.
    pub fn console(&self, p: &Painter, l: &Lay, screen: Rect, supers: &[bool]) {
        let k = self.k;
        let s = |v: f32| self.snap(v * k);
        for b in self.blocks(l, screen) {
            theme::shadow(p, b, 0.0, -2.0, 16.0, hexa(0x000000a0));
        }
        self.part(p, "lead", pos2(l.map_at.x + s(MAP.x - 6.0), l.map_at.y + s(MAP.y - DECK - 68.0)));
        // The deck: its two ends, and between them as many lengths as it takes.
        let (a, b) = (self.parts["deck_l"].size.x, self.parts["deck_r"].size.x);
        self.part(p, "deck_l", l.deck);
        let (mut x, end) = (l.deck.x + a, l.deck_to - b);
        while x < end - 0.01 {
            self.cut(p, "deck", pos2(x, l.deck.y), end - x);
            x += self.parts["deck"].size.x;
        }
        self.part(p, "deck_r", pos2(l.deck_to - b, l.deck.y));
        // The rail the powers hang on runs down behind the card.
        let step = s(MOUNT.y);
        if !supers.is_empty() {
            let mut y = l.rack.y + supers.len().div_ceil(l.racks) as f32 * step;
            while y < screen.bottom() {
                self.part(p, "rail", pos2(l.rack.x, y));
                y += self.parts["rail"].size.y;
            }
        }
        self.part(p, "pod", l.pod);
        self.part(p, "card", l.card_at);
        let end = l.card_at.x + self.parts["card"].size.x;
        if end < screen.right() - 1.0 {
            self.part(p, "end", pos2(end, l.card_at.y));
        }
        self.part(p, "map", l.map_at);
        if !supers.is_empty() {
            self.part(p, "rack", pos2(l.rack.x, l.rack.y - self.parts["rack"].size.y));
        }
        for (i, sw) in supers.iter().enumerate() {
            let r = self.mount(l, i, supers.len());
            theme::shadow(p, Rect::from_min_size(r.min + Vec2::splat(4.0 * k), Vec2::new(100.0, 54.0) * k), 5.0, 2.0, 10.0, hexa(0x00000080));
            self.part(p, if *sw { "mount_sw" } else { "mount" }, r.min);
        }
        self.scan(p, l.power, 0.045);
        self.scan(p, l.money, 0.045);
        self.scan(p, l.supply, 0.045);
        if l.open {
            self.scan(p, l.card, 0.035);
        }
    }

    /// Where power `i` of `n` is mounted.
    pub fn mount(&self, l: &Lay, i: usize, n: usize) -> Rect {
        let rows = n.div_ceil(l.racks).max(1);
        let (col, row) = (i / rows, i % rows);
        let size = self.parts["mount"].size;
        Rect::from_min_size(pos2(l.rack.x - col as f32 * self.snap(100.0 * self.k), l.rack.y + row as f32 * self.snap(MOUNT.y * self.k)), size)
    }

    /// Place `(row, col)` in the tray, for tiles `w` wide.
    pub fn cell(&self, l: &Lay, w: f32, row: usize, col: usize) -> Rect {
        let o = l.well.min + Vec2::splat(self.snap(3.0 * self.k));
        Rect::from_min_size(o + Vec2::new(col as f32 * (w + l.gap), row as f32 * (l.tile.y + l.gap)), Vec2::new(w, l.tile.y))
    }

    /// Blank plates where there is no button.
    pub fn blanks(&self, p: &Painter, l: &Lay, w: f32, taken: &[(usize, usize)]) {
        let cols = ((l.well.width() - 4.0 * self.k + l.gap) / (w + l.gap)).floor() as usize;
        for row in 0..l.rows {
            for col in (0..cols).filter(|c| !taken.contains(&(row, *c))) {
                self.frame(p, if (row * 3 + col * 5) % 7 < 3 { "blank" } else { "blank_b" }, self.cell(l, w, row, col), Color32::WHITE);
            }
        }
    }

    /// A lamp bar: `f` of it lit, with a mark.
    pub fn lamps(&self, p: &Painter, r: Rect, f: f32, c: Color32, mark: Option<f32>) {
        let step = self.snap(5.0 * self.k.max(0.9)).max(3.0);
        let n = (r.width() / step).floor().max(1.0) as usize;
        let step = r.width() / n as f32;
        let off = theme::mix(c, hex(0x0a0d0b), 0.82);
        let lit = (f.clamp(0.0, 1.0) * n as f32).round() as usize;
        let lit = if f > 0.0 { lit.max(1) } else { 0 };
        for i in 0..n {
            let x = self.snap(r.left() + i as f32 * step);
            let cell = Rect::from_min_max(pos2(x, r.top()), pos2(self.snap(r.left() + (i + 1) as f32 * step - 1.0), r.bottom()));
            p.rect_filled(cell, 0.0, if i < lit { c } else { off });
        }
        if let Some(k) = mark {
            let x = r.left() + r.width() * k.clamp(0.0, 1.0);
            p.rect_filled(Rect::from_min_max(pos2(x - 1.5, r.top() - 2.5), pos2(x + 1.5, r.bottom() + 2.5)), 0.0, Color32::BLACK);
            p.rect_filled(Rect::from_min_max(pos2(x - 0.75, r.top() - 2.0), pos2(x + 0.75, r.bottom() + 2.0)), 0.0, Color32::WHITE);
        }
    }

    /// A small dark plate with text on it, from its upper corner `at`: `right`
    /// when that is the right one.
    fn tag(&self, p: &Painter, at: Pos2, right: bool, t: &theme::Txt) -> Rect {
        let sz = t.size(p.ctx());
        let size = Vec2::new((sz.x + 7.0).max(sz.y - 1.0), sz.y - 0.5);
        let r = if right { Rect::from_min_size(pos2(at.x - size.x, at.y), size) } else { Rect::from_min_size(at, size) };
        p.rect_filled(r, 2.0, hexa(0x0b0d0bee));
        theme::ring(p, r, 2.0, 1.0, hexa(0xffffff24));
        t.paint(p, r.center(), Align2::CENTER_CENTER);
        r
    }

    /// The name on a dark strip along the foot of a picture. Returns its top.
    fn name(&self, p: &Painter, inner: Rect, text: &str, c: Color32) -> f32 {
        let ctx = p.ctx();
        let w = inner.width() - 5.0;
        // One line if it can be had by setting it a little smaller, else two.
        let one = theme::fit_line(txt(text, font(W::Semi, 10.0), c), w, ctx);
        let two = one.font.size < font(W::Semi, 10.0).size * 0.84 && text.contains(' ');
        let t = if two { theme::caption(text, W::Semi, 9.0, c, w, ctx) } else { one };
        let h = t.size(ctx).y - if two { 3.0 } else { 0.0 };
        let top = (inner.bottom() - h - 1.0).max(inner.top());
        p.rect_filled(Rect::from_min_max(pos2(inner.left(), top), inner.max), 0.0, hexa(0x0b0d0be2));
        p.rect_filled(Rect::from_min_max(pos2(inner.left(), top - 1.0), pos2(inner.right(), top)), 0.0, hexa(0x00000070));
        t.paint(p, pos2(inner.center().x, top + h / 2.0 + 0.5), Align2::CENTER_CENTER);
        top
    }

    fn lock(&self, p: &Painter, art: &mut Art, c: Pos2, s: f32) {
        if let Some(tex) = art.icons.lock(p.ctx()) {
            let r = Rect::from_center_size(c, Vec2::splat(s));
            let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
            p.image(tex.id(), r.translate(Vec2::new(0.0, 1.0)), uv, hexa(0x000000dd));
            p.image(tex.id(), r, uv, hex(0xe6e2d2));
        }
    }

    /// One command: a photograph in a rim, or a push button.
    #[allow(clippy::too_many_arguments)]
    pub fn tile(&self, p: &Painter, art: &mut Art, r: Rect, b: &Btn, hov: bool, down: bool, acc: Color32, credits: i32) {
        let ctx = p.ctx().clone();
        let k = self.k;
        let poor = b.cost.is_some_and(|c| credits < c);
        let gold = if poor { theme::bad() } else { theme::GOLD };
        let price = b.cost.map(|c| txt(&crate::hud::price(c), font(W::Bold, 10.0), gold));
        let strike = |r: Rect| {
            if poor && theme::shapes() {
                p.line_segment([r.left_center(), r.right_center()], Stroke::new(1.5, Color32::WHITE));
            }
        };
        let sunk = if down { Vec2::new(0.0, 1.5 * k) } else { Vec2::ZERO };
        if let Some(pic) = &b.pic {
            let inner = r.shrink(3.6 * k);
            p.rect_filled(r.shrink(1.5), 3.0, hex(0x05080b));
            let tex = if b.off { art.grey(&ctx, pic) } else { None }.or_else(|| art.any(&ctx, pic));
            if let Some(tex) = tex {
                let tint = Color32::from_gray(if b.off { 150 } else if down { 185 } else { 255 });
                theme::cover_zoom(&p.with_clip_rect(inner), inner.translate(sunk), 0.0, &tex, if hov { 1.07 } else { 1.0 }, tint);
            }
            if b.queued > 0 {
                crate::hud::pie(p, inner, 0.0, b.progress, Color32::TRANSPARENT, hexa(0x00000070));
            }
            let c = if b.off { hex(0xa9a797) } else if b.own { theme::GOLD } else { TX };
            let top = self.name(p, inner, &b.label, c);
            if let Some(t) = price {
                strike(self.tag(p, inner.right_top() + sunk, true, &theme::fit_line(t, inner.width() * 0.6, &ctx)));
            }
            let mut y = inner.top();
            if let Some(key) = &b.key {
                y = self.tag(p, inner.left_top() + sunk, false, &txt(key, font(W::Mono, 9.5), Color32::WHITE)).bottom();
            }
            if b.off {
                self.lock(p, art, pos2(inner.center().x, (y + top) / 2.0), (top - y).clamp(9.0, 15.0));
            }
            if b.queued > 0 {
                let qt = txt(&format!("×{}", b.queued), font(W::Heavy, 11.0), hex(0x1a1204));
                let qr = Rect::from_min_size(pos2(inner.left(), y + 1.0), qt.size(&ctx) + Vec2::new(7.0, -1.0));
                p.rect_filled(qr, 2.0, theme::GOLD);
                qt.paint(p, qr.center(), Align2::CENTER_CENTER);
                p.rect_filled(Rect::from_min_size(pos2(inner.left(), inner.bottom() - 2.5), Vec2::new(inner.width() * b.progress, 2.5)), 0.0, theme::GOLD);
            }
            self.frame(p, if down { "rim_in" } else if b.on { "rim_on" } else { "rim" }, r, if b.off { Color32::from_gray(150) } else { Color32::WHITE });
        } else {
            // A lit button stays down.
            let low = down || b.on;
            self.frame(p, if low { "btn_in" } else { "btn" }, r, if b.off { Color32::from_gray(135) } else { Color32::WHITE });
            let inner = r.shrink(4.0 * k).translate(if low { Vec2::new(0.0, 1.0) } else { Vec2::ZERO });
            let c = if b.off { hex(0xa9a797) } else if b.on { theme::GOLD } else { TX };
            let one = theme::fit_line(txt(&b.label, font(W::Semi, 10.0), c), inner.width() - 4.0, &ctx);
            let two = one.font.size < font(W::Semi, 10.0).size * 0.84 && b.label.contains(' ');
            let t = if two { theme::caption(&b.label, W::Semi, 9.0, c, inner.width() - 4.0, &ctx) } else { one };
            let th = t.size(&ctx).y - if two { 3.0 } else { 0.0 };
            t.paint(p, pos2(inner.center().x, inner.bottom() - th / 2.0 - 1.0), Align2::CENTER_CENTER);
            let room = Rect::from_min_max(inner.min, pos2(inner.right(), inner.bottom() - th - 1.0));
            if let Some(tex) = b.icon.and_then(|n| art.icons.icon(&ctx, n)) {
                let s = room.height().min(30.0 * k) * if hov { 1.1 } else { 1.0 };
                let x = if b.sub.is_some() { room.center().x - s * 0.55 } else { room.center().x };
                let ir = Rect::from_center_size(pos2(x, room.center().y + 1.0), Vec2::splat(s));
                let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                let ic = if b.off { hex(0x8b8a7c) } else if b.on { theme::GOLD } else if hov { Color32::WHITE } else { acc };
                p.image(tex.id(), ir.translate(Vec2::new(0.0, 1.2)), uv, hexa(0x000000c0));
                p.image(tex.id(), ir, uv, ic);
            }
            if let Some(s) = &b.sub {
                strike(self.tag(p, pos2(inner.right(), inner.top()), true, &theme::fit_line(txt(s, font(W::Bold, 10.0), gold), inner.width() * 0.55, &ctx)));
            }
            if let Some(key) = &b.key {
                self.tag(p, inner.left_top(), false, &txt(key, font(W::Mono, 9.5), Color32::WHITE));
            }
            if b.off {
                self.lock(p, art, pos2(inner.left() + 7.0, inner.top() + 8.0), 12.0);
            }
            if b.on {
                // Its lamp.
                let c = pos2(inner.right() - 5.0, inner.top() + 5.0);
                p.circle_filled(c, 6.0, hexa(0xffd04048));
                p.circle_filled(c, 3.0, hex(0xffe08a));
            }
        }
        if hov && !down {
            theme::ring(p, r.shrink(1.0), 4.0, 1.5, theme::alpha(acc, 0.95));
        }
    }

    /// One power in the rack.
    #[allow(clippy::too_many_arguments)]
    pub fn power(&self, p: &Painter, art: &mut Art, at: Rect, id: &str, name: &str, i: usize, st: &PowerLook, hov: bool, down: bool, acc: Color32) {
        let ctx = p.ctx().clone();
        let k = self.k;
        let r = Rect::from_min_max(at.min + Vec2::new(10.0, 8.0) * k, at.min + Vec2::new(96.0, 54.0) * k);
        let sunk = if down { Vec2::new(0.0, 1.5 * k) } else { Vec2::ZERO };
        let pic = format!("p_{id}");
        let clip = p.with_clip_rect(r);
        let tex = if st.locked { art.grey(&ctx, &pic) } else { None }.or_else(|| art.any(&ctx, &pic));
        if let Some(tex) = tex {
            theme::cover_zoom(&clip, r.translate(sunk), 0.0, &tex, if hov { 1.07 } else { 1.0 }, Color32::from_gray(if st.locked { 140 } else if down { 185 } else { 255 }));
        }
        if !st.locked && !st.ready {
            crate::hud::pie(&clip, r, 0.0, st.frac, hexa(0x0000008c), Color32::TRANSPARENT);
        }
        let c = if st.ready && !st.armed { theme::GOLD } else if st.locked { hex(0xb4b1a0) } else { TX };
        let top = self.name(p, r, name, c);
        if let Some(key) = u8::try_from(i).ok().filter(|i| *i < 9).and_then(|i| keys::cap(Action::Power(i))) {
            self.tag(p, r.left_top() + sunk, false, &txt(&key, font(W::Mono, 9.0), Color32::WHITE));
        }
        if st.locked {
            self.tag(p, r.right_top() + sunk, true, &theme::fit_line(txt(st.label, font(W::Semi, 9.5), DIM), r.width() * 0.62, &ctx));
        } else if !st.label.is_empty() {
            let t = theme::fit_line(txt(st.label, font(W::Heavy, 16.0), Color32::WHITE), r.width() * 0.6, &ctx);
            theme::paint_shadowed(p, &t, pos2(r.right() - 4.0, (r.top() + top) / 2.0), Align2::RIGHT_CENTER);
        }
        // The shade of the frame on the picture.
        p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)), 0.0, hexa(0x00000070));
        if st.armed || st.ready {
            theme::outline(p, r, 1.0, 2.0 * k, if st.armed { Color32::WHITE } else { theme::GOLD });
        } else if hov {
            theme::outline(p, r, 1.0, 1.5, acc);
        }
        if let Some(t) = st.fresh {
            let a = 1.0 - t / 1.2;
            theme::outline(p, r, 2.0, 3.0, theme::alpha(theme::GOLD, a));
            theme::glow(p, r, 2.0, 22.0, theme::alpha(theme::GOLD, a * 0.8));
        }
        if st.armed {
            let turn = (ctx.input(|i| i.time) as f32 / 1.2).fract();
            let path = theme::rrect_path(r.expand(1.0), 1.0);
            let mut pts = Vec::new();
            for i in 0..path.len() {
                let (a, b) = (path[i], path[(i + 1) % path.len()]);
                let n = ((b - a).length() / 5.0).ceil().max(1.0) as usize;
                pts.extend((0..n).map(|j| a + (b - a) * (j as f32 / n as f32)));
            }
            let n = pts.len();
            let seg: Vec<Pos2> = (0..n / 3).map(|j| pts[((turn * n as f32) as usize + j) % n]).collect();
            p.add(Shape::line(seg, Stroke::new(3.0, theme::GOLD)));
            ctx.request_repaint();
        }
    }

    /// The key that folds the tray: an arrow the way it will go.
    pub fn fold_key(&self, p: &Painter, r: Rect, away: bool, hov: bool, down: bool) {
        self.frame(p, if down { "key_in" } else { "key" }, r, Color32::WHITE);
        let (c, w, h) = (r.center() + Vec2::new(0.0, if down { 1.0 } else { 0.0 }), 5.0 * self.k, 2.6 * self.k * if away { -1.0 } else { 1.0 });
        let pts = vec![c + Vec2::new(-w, -h), c + Vec2::new(0.0, h), c + Vec2::new(w, -h)];
        p.add(Shape::line(pts, Stroke::new(2.0, if hov { theme::GOLD } else { TX })));
    }

    /// One to three stripes for what a unit has lived through.
    pub fn stripes(&self, p: &Painter, at: Pos2, n: u8) {
        let k = self.k;
        for i in 0..n {
            let y = at.y + f32::from(i) * 6.0 * k;
            let v = |o: f32| vec![pos2(at.x, y + 5.0 * k + o), pos2(at.x + 8.0 * k, y + o), pos2(at.x + 16.0 * k, y + 5.0 * k + o)];
            p.add(Shape::line(v(0.0), Stroke::new(5.0 * k, hexa(0x000000d0))));
            p.add(Shape::line(v(0.0), Stroke::new(3.0 * k, theme::GOLD)));
        }
    }
}

/// How a power stands.
pub struct PowerLook<'a> {
    pub locked: bool,
    pub ready: bool,
    pub armed: bool,
    pub fresh: Option<f32>,
    pub frac: f32,
    pub label: &'a str,
}
impl<'a> PowerLook<'a> {
    pub fn with<'b>(self, label: &'b str) -> PowerLook<'b> {
        PowerLook { label, locked: self.locked, ready: self.ready, armed: self.armed, fresh: self.fresh, frac: self.frac }
    }
}
