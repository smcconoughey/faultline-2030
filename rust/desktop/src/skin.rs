//! A match screen built as a piece of hardware. A nation that has one gets its
//! console in place of the plain panels, unless Options says otherwise. The
//! metalwork is drawn by `tools/skins` at twice the size of the interface and
//! fitted once to the pixels of the screen, so it stays sharp at any size;
//! everything that changes is drawn over it.

use crate::hud::Btn;
use crate::keys::{self, Action};
use crate::theme::{self, font, hex, hexa, txt, Txt, W};
use crate::{art::Art, Match};
use eframe::egui::{self, pos2, Align2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

/// Pixels per point the parts are drawn at.
const DRAWN: f32 = 2.0;

/// One nation's console: the colours of all its parts, what they cover, where
/// each part is on the sheet, and what it measures otherwise than the first.
#[derive(Clone)]
pub struct Kit {
    name: &'static str,
    rgb: Cow<'static, [u8]>,
    cover: Cow<'static, [u8]>,
    parts: Cow<'static, str>,
    style: Cow<'static, str>,
}
mod kits {
    use super::{Cow, Kit};
    include!(concat!(env!("OUT_DIR"), "/kits.rs"));
}
/// The console of each faction, by the name of its files.
const NATIONS: [(&str, &str); 6] = [("coalition", "us"), ("uk", "uk"), ("meridian", "china"), ("russia", "russia"), ("korea", "korea"), ("ashfall", "ashfall")];

impl Kit {
    fn named(name: &'static str) -> Option<Cow<'static, Kit>> {
        // For the painters: the files of a folder, without a new build.
        if let Some(dir) = std::env::var_os("FL_SKINS") {
            let dir = std::path::Path::new(&dir).join(name);
            let raw = |ext: &str| std::fs::read(dir.join(format!("{name}.{ext}"))).ok();
            let text = |ext: &str| String::from_utf8(raw(ext)?).ok();
            if let (Some(rgb), Some(cover), Some(parts)) = (raw("jpg"), raw("a.gz"), text("txt")) {
                return Some(Cow::Owned(Kit { name, rgb: rgb.into(), cover: cover.into(), parts: parts.into(), style: text("style").unwrap_or_default().into() }));
            }
        }
        kits::KITS.iter().find(|k| k.name == name).map(Cow::Borrowed)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Meter {
    Lamps,
    Needle,
    Bulbs,
    Strip,
}

/// What a nation may have in its own way: sizes of the parts, where their
/// displays are (left, top, right, bottom), and colours. `tools/skins/kit.py`
/// has the same table and writes down what differs.
pub struct Style {
    map: Vec2,
    map_glass: [f32; 4],
    map_keys: [f32; 4],
    card: Vec2,
    card_glass: [f32; 4],
    /// Room over the deck for what stands on its edge.
    lip: f32,
    /// The tray: in from the left, down from the deck's top, in from the right, its foot.
    well: [f32; 4],
    pod: Vec2,
    pod_sink: f32,
    pod_at: f32,
    pod_power: [f32; 4],
    pod_money: [f32; 4],
    pod_supply: [f32; 4],
    meter: Meter,
    scan: bool,
    pub look: theme::Look,
    pub name: Color32,
    /// The dark behind text.
    pub glass: Color32,
}

impl Style {
    fn read(text: &str) -> Self {
        let mut s = Self {
            map: Vec2::new(258.0, 282.0),
            map_glass: [17.0, 60.0, 229.0, 272.0],
            map_keys: [8.0, 16.0, 219.0, 44.0],
            card: Vec2::new(466.0, 176.0),
            card_glass: [35.0, 34.0, 450.0, 165.0],
            lip: 14.0,
            well: [19.0, 25.0, 19.0, 152.0],
            pod: Vec2::new(640.0, 64.0),
            pod_sink: 23.0,
            pod_at: 0.5,
            pod_power: [31.0, 22.0, 192.0, 48.0],
            pod_money: [220.0, 18.5, 420.0, 48.5],
            pod_supply: [448.0, 22.0, 609.0, 48.0],
            meter: Meter::Lamps,
            scan: true,
            look: theme::Look {
                tx: hex(0xf1eddf),
                dim: hex(0xc0bba6),
                line: hex(0x5e5f54),
                gold: hex(0xffcd48),
                good: hex(0x60de80),
                warn: hex(0xe6be54),
                bad: hex(0xf05a48),
            },
            name: hex(0x7eb2f0),
            glass: hex(0x0b0f0c),
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once(' ') else { continue };
            let n: Vec<f32> = value.split(' ').filter_map(|v| v.parse().ok()).collect();
            let one = |to: &mut f32| *to = n.first().copied().unwrap_or(*to);
            let two = |to: &mut Vec2| *to = if let &[x, y] = &n[..] { Vec2::new(x, y) } else { *to };
            let four = |to: &mut [f32; 4]| *to = n[..].try_into().unwrap_or(*to);
            let colour = |to: &mut Color32| *to = u32::from_str_radix(value.trim(), 16).map_or(*to, hex);
            match key {
                "map_size" => two(&mut s.map),
                "map_glass" => four(&mut s.map_glass),
                "map_keys" => four(&mut s.map_keys),
                "card_size" => two(&mut s.card),
                "card_glass" => four(&mut s.card_glass),
                "lip" => one(&mut s.lip),
                "well" => four(&mut s.well),
                "pod_size" => two(&mut s.pod),
                "pod_sink" => one(&mut s.pod_sink),
                "pod_at" => one(&mut s.pod_at),
                "pod_power" => four(&mut s.pod_power),
                "pod_money" => four(&mut s.pod_money),
                "pod_supply" => four(&mut s.pod_supply),
                "meter" => {
                    s.meter = match value.trim() {
                        "needle" => Meter::Needle,
                        "bulbs" => Meter::Bulbs,
                        "strip" => Meter::Strip,
                        _ => Meter::Lamps,
                    }
                }
                "scan" => s.scan = value.trim() != "0",
                "text" => colour(&mut s.look.tx),
                "dim" => colour(&mut s.look.dim),
                "line" => colour(&mut s.look.line),
                "gold" => colour(&mut s.look.gold),
                "good" => colour(&mut s.look.good),
                "warn" => colour(&mut s.look.warn),
                "bad" => colour(&mut s.look.bad),
                "name" => colour(&mut s.name),
                "glass" => colour(&mut s.glass),
                _ => {}
            }
        }
        s
    }
}

// Measures that are the same everywhere, in points at full size.
const DECK: f32 = 160.0;
/// What stays in sight of the deck when it is folded away.
const RAIL: f32 = 20.0;
const MOUNT: Vec2 = Vec2::new(112.0, 62.0);
const TILE: Vec2 = Vec2::new(94.0, 58.0);
const GAP: f32 = 4.0;
/// The deck is never longer than this, however wide the screen.
const LONGEST: f32 = 1340.0;

struct Part {
    tex: egui::TextureHandle,
    size: Vec2,
}

pub struct Skin {
    kit: &'static str,
    pub style: Style,
    /// Size of the console: 1 is the size it is drawn for.
    pub k: f32,
    ppp: f32,
    parts: HashMap<String, Part>,
    outlines: HashMap<String, Outline>,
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
    /// What joins the map to the deck: a cable or a brace, which stays put.
    lead: Pos2,
    /// Where the powers end and the bare rail goes on.
    foot: f32,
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
    let kit = NATIONS.iter().find(|n| n.0 == faction)?.1;
    let ppp = ctx.pixels_per_point();
    let k = ((0.5 + ctx.content_rect().width() / 1920.0 * 0.45) * 20.0).round() / 20.0;
    let k = k.clamp(0.75, 1.0);
    if m.hud.skin.as_ref().is_none_or(|s| s.kit != kit || s.k != k || (s.ppp - ppp).abs() > 0.001) {
        m.hud.skin = Kit::named(kit).and_then(|f| f.fit(ctx, k, ppp)).map(Arc::new);
    }
    m.hud.skin.clone()
}

/// How far a shadow reaches past its part, in points.
const SHADE: f32 = 20.0;

/// The outline of a part at a quarter of the size it is drawn.
struct Outline {
    /// What it covers, 0 to 255, in rows of `wide`.
    cover: Vec<f32>,
    wide: usize,
    /// The same blurred, and what that measures in points at full size.
    shadow: egui::TextureHandle,
    size: Vec2,
}

impl Outline {
    const LESS: usize = 4;
    const PAD: usize = (SHADE * DRAWN) as usize / Self::LESS;

    fn new(ctx: &egui::Context, name: &str, cut: &image::RgbaImage) -> Self {
        let (w, h) = (cut.width() as usize / Self::LESS + 2 * Self::PAD, cut.height() as usize / Self::LESS + 2 * Self::PAD);
        let mut cover = vec![0f32; w * h];
        for (x, y, c) in cut.enumerate_pixels() {
            let (x, y) = (x as usize / Self::LESS + Self::PAD, y as usize / Self::LESS + Self::PAD);
            if x < w && y < h {
                cover[y * w + x] += f32::from(c[3]) / (Self::LESS * Self::LESS) as f32;
            }
        }
        let blur = |a: &[f32], step: usize, len: usize| -> Vec<f32> {
            let at = |i: usize| i / step % len;
            (0..a.len()).map(|i| (0..5).filter_map(|d| (at(i) + d).checked_sub(2).filter(|k| *k < len).map(|k| a[i + k * step - at(i) * step])).sum::<f32>() / 5.0).collect()
        };
        let soft = (0..3).fold(cover.clone(), |a, _| blur(&blur(&a, 1, w), w, h));
        let px = soft.iter().map(|v| Color32::from_white_alpha(v.min(255.0) as u8)).collect();
        let shadow = ctx.load_texture(format!("skin:{name}:shadow"), egui::ColorImage::new([w, h], px), egui::TextureOptions::LINEAR);
        Self { cover, wide: w, shadow, size: Vec2::new(w as f32, h as f32) * Self::LESS as f32 / DRAWN }
    }

    /// Whether there is anything at `d` points from its upper corner.
    fn at(&self, d: Vec2) -> bool {
        let to = |v: f32| (v * DRAWN / Self::LESS as f32).max(0.0) as usize + Self::PAD;
        self.cover.get(to(d.y) * self.wide + to(d.x)).is_some_and(|a| *a > 100.0)
    }
}

impl Kit {
    fn fit(&self, ctx: &egui::Context, k: f32, ppp: f32) -> Option<Skin> {
        let sheet = image::load_from_memory_with_format(&self.rgb, image::ImageFormat::Jpeg).ok()?.to_rgb8();
        let (w, h) = sheet.dimensions();
        let mut cover = Vec::with_capacity((w * h) as usize);
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(&self.cover[..]), &mut cover).ok()?;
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
        let (mut parts, mut outlines) = (HashMap::new(), HashMap::new());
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
            if !name.starts_with("mount") {
                outlines.insert(name.to_owned(), Outline::new(ctx, name, &cut));
            }
            let to = |v: u32| ((v as f32 / DRAWN * k * ppp).round() as u32).max(1);
            let (nw, nh) = (to(pw), to(ph));
            let fitted = if (nw, nh) == (pw, ph) { cut } else { image::imageops::resize(&cut, nw, nh, image::imageops::FilterType::CatmullRom) };
            let img = egui::ColorImage::from_rgba_premultiplied([nw as usize, nh as usize], fitted.as_raw());
            let tex = ctx.load_texture(format!("skin:{name}"), img, egui::TextureOptions::LINEAR);
            parts.insert(name.to_owned(), Part { tex, size: Vec2::new(nw as f32, nh as f32) / ppp });
        }
        // One light line in three, over the displays.
        let (line, every) = ((ppp * 0.9).round().max(1.0) as usize, (ppp * 3.0).round().max(3.0) as usize);
        let mut img = egui::ColorImage::filled([1, every], Color32::TRANSPARENT);
        for y in 0..line {
            img[(0, y)] = Color32::from_rgba_unmultiplied(0xb4, 0xd2, 0xbc, 255);
        }
        let opts = egui::TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..egui::TextureOptions::NEAREST };
        let scan = ctx.load_texture("skin:scan", img, opts);
        Some(Skin { kit: self.name, style: Style::read(&self.style), k, ppp, parts, outlines, scan })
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
        let x = screen.left() + s(self.style.map.x - 8.0);
        (x, (screen.right() - self.parts["card"].size.x + s(18.0)).min(x + s(LONGEST)))
    }
    /// Tiles of full size side by side.
    pub fn cols(&self, screen: Rect) -> usize {
        let (a, b) = self.deck(screen);
        ((((b - a) / self.k - self.style.well[0] - self.style.well[2] - 4.0 + GAP) / (TILE.x + GAP)).floor() as usize).max(1)
    }
    /// How much of the bare rim under the buttons hangs below the screen.
    fn sunk(&self) -> f32 {
        DECK - self.style.well[1] - 3.0 - 2.0 * TILE.y - GAP - 6.0
    }
    /// How far down the tray and the card should stand for `rows` of buttons.
    pub fn depth(&self, rows: usize, away: bool) -> Vec2 {
        if away {
            Vec2::new(DECK - RAIL, self.style.card.y - 6.0 - RAIL)
        } else {
            Vec2::new(self.sunk() + if rows < 2 { TILE.y + GAP } else { 0.0 }, self.sunk())
        }
    }

    /// `low`: how far the tray and the card are sunk, as `depth` has it.
    pub fn lay(&self, screen: Rect, low: Vec2, powers: usize) -> Lay {
        let (k, st) = (self.k, &self.style);
        let s = |v: f32| self.snap(v * k);
        let map_at = pos2(screen.left(), self.snap(screen.bottom()) - self.parts["map"].size.y);
        let on = |o: Pos2, [x0, y0, x1, y1]: [f32; 4]| Rect::from_min_max(o + Vec2::new(s(x0), s(y0)), o + Vec2::new(s(x1), s(y1)));
        let (deck_x, deck_to) = self.deck(screen);
        let top = self.snap(screen.bottom() - s(DECK) + low.x * k);
        let deck = pos2(deck_x, top - s(st.lip));
        let card_at = pos2(self.snap(deck_to - s(18.0)), self.snap(screen.bottom() - s(st.card.y) + low.y * k));
        // In the middle of the screen or where the nation has it, but clear of the fold key.
        let at = if st.pod_at == 0.5 { screen.center().x } else { deck_x + (deck_to - deck_x) * st.pod_at };
        let mid = at.min(deck_to - s(st.pod.x / 2.0 + 100.0)).max(deck.x + s(st.pod.x / 2.0 + 8.0));
        let pod = self.snap2(pos2(mid - s(st.pod.x / 2.0), top + s(st.pod_sink) - s(st.pod.y)));
        let well = Rect::from_min_max(pos2(deck.x + s(st.well[0]), top + s(st.well[1])), pos2(deck_to - s(st.well[2]), top + s(st.well[3])));
        let tile = Vec2::new(s(TILE.x), s(TILE.y));
        let gap = s(GAP);
        // One column of powers, two where it would reach too far up.
        let foot = screen.bottom() - s(st.card.y - 8.0 - self.sunk());
        let rows = (((foot - screen.top() - 60.0) / s(MOUNT.y)).floor() as usize).max(1);
        let racks = powers.div_ceil(rows).max(1);
        let rack = pos2(self.snap(screen.right()) - self.parts["mount"].size.x, foot - powers.div_ceil(racks) as f32 * s(MOUNT.y));
        Lay {
            // The map is square, whatever its frame.
            map: {
                let r = on(map_at, st.map_glass);
                Rect::from_center_size(r.center(), Vec2::splat(r.width().min(r.height())))
            },
            keys: on(map_at, st.map_keys),
            well,
            card: on(card_at, st.card_glass),
            power: on(pod, st.pod_power),
            money: on(pod, st.pod_money),
            supply: on(pod, st.pod_supply),
            fold: Rect::from_min_size(pos2(deck_to - s(176.0 - 82.0), top + s(2.4)), Vec2::new(s(36.0), s(13.2))),
            rack,
            racks,
            open: low.x < DECK - RAIL - 1.0,
            rows: if low.x > TILE.y { 1 } else { 2 },
            top,
            deck,
            deck_to,
            card_at,
            pod,
            map_at,
            lead: pos2(map_at.x + s(st.map.x - 6.0), screen.bottom() - s(DECK + 68.0)),
            foot,
            tile,
            gap,
            cols: self.cols(screen),
        }
    }

    /// Every piece of metal but the powers' own, from the back to the front:
    /// its name, its place and how much of its width shows.
    fn pieces(&self, l: &Lay, screen: Rect) -> Vec<(&'static str, Pos2, f32)> {
        let size = |name: &str| self.parts[name].size;
        let mut out = vec![("lead", l.lead, f32::INFINITY)];
        // The deck: its two ends, and between them as many lengths as it takes.
        out.push(("deck_l", l.deck, f32::INFINITY));
        let (mut x, end) = (l.deck.x + size("deck_l").x, l.deck_to - size("deck_r").x);
        while x < end - 0.01 {
            out.push(("deck", pos2(x, l.deck.y), end - x));
            x += size("deck").x;
        }
        out.push(("deck_r", pos2(end, l.deck.y), f32::INFINITY));
        // The rail the powers hang on runs down behind the card.
        let powers = l.rack.y < l.foot;
        let mut y = l.foot;
        while powers && y < screen.bottom() {
            out.push(("rail", pos2(l.rack.x, y), f32::INFINITY));
            y += size("rail").y;
        }
        out.push(("pod", l.pod, f32::INFINITY));
        out.push(("card", l.card_at, f32::INFINITY));
        let end = l.card_at.x + size("card").x;
        if end < screen.right() - 1.0 {
            out.push(("end", pos2(end, l.card_at.y), f32::INFINITY));
        }
        out.push(("map", l.map_at, f32::INFINITY));
        if powers {
            out.push(("rack", pos2(l.rack.x, l.rack.y - size("rack").y), f32::INFINITY));
        }
        out
    }

    /// What of the screen the console takes. Where the `pointer` is, a piece
    /// counts only if there is metal, so clicks beside it reach the battle.
    pub fn blocks(&self, l: &Lay, screen: Rect, pointer: Option<Pos2>) -> Vec<Rect> {
        let mut out = vec![Rect::from_min_max(pos2(l.deck.x, l.top), pos2(l.deck_to, screen.bottom()))];
        for (name, at, w) in self.pieces(l, screen) {
            let size = self.parts[name].size;
            let r = Rect::from_min_size(at, Vec2::new(size.x.min(w), size.y)).intersect(screen);
            let inside = pointer.filter(|p| r.contains(*p));
            if inside.map_or(matches!(name, "map" | "card" | "pod"), |p| self.outlines[name].at((p - at) / self.k)) {
                out.push(r);
            }
        }
        out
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
        if !self.style.scan {
            return;
        }
        let mut m = Mesh::with_texture(self.scan.id());
        let n = r.height() * self.ppp / self.scan.resolution()[1] as f32;
        Self::quad(&mut m, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, n)), theme::alpha(Color32::WHITE, a));
        p.add(Shape::mesh(m));
    }

    /// The metal: everything the readings and buttons stand on.
    pub fn console(&self, p: &Painter, l: &Lay, screen: Rect, supers: &[bool]) {
        let k = self.k;
        let deck = Rect::from_min_max(pos2(l.deck.x, l.top), pos2(l.deck_to, screen.bottom()));
        theme::shadow(p, deck, 0.0, -2.0, 16.0, hexa(0x000000a0));
        for (name, at) in [("lead", l.lead), ("map", l.map_at), ("card", l.card_at), ("pod", l.pod)] {
            let o = &self.outlines[name];
            let mut m = Mesh::with_texture(o.shadow.id());
            let r = Rect::from_min_size(at - Vec2::new(SHADE, SHADE + 2.0) * k, o.size * k);
            Self::quad(&mut m, r, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), hexa(0x000000a8));
            p.add(Shape::mesh(m));
        }
        for (name, at, w) in self.pieces(l, screen) {
            self.cut(p, name, at, w);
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

    /// A reading in its display: its name, its figures, and how full it is
    /// with a mark, as this nation shows such things. `low`: it is below the
    /// mark and must not be.
    #[allow(clippy::too_many_arguments)]
    pub fn meter(&self, p: &Painter, r: Rect, id: &'static str, name: &Txt, value: &Txt, (f, c, mark): (f32, Color32, f32), low: bool) {
        let ctx = p.ctx();
        // A little too low already looks it.
        let f = if low { mark * (f / mark.max(0.01)).powi(3) } else { f };
        let wash = theme::alpha(theme::bad(), 0.2);
        let f = ctx.animate_value_with_time(egui::Id::new(("meter", id)), f.clamp(0.0, 1.0), 0.3);
        if self.style.meter != Meter::Needle || r.height() < 28.0 * self.k {
            if low {
                p.rect_filled(r, 1.0, wash);
            }
            let mid = r.top() + r.height() * 0.27;
            let w = value.paint(p, pos2(r.right() - 1.0, mid), Align2::RIGHT_CENTER).left() - r.left();
            theme::fit_line(name.clone(), w - 6.0, ctx).paint(p, pos2(r.left() + 1.0, mid), Align2::LEFT_CENTER);
            let foot = Rect::from_min_max(pos2(r.left() + 1.0, r.top() + r.height() * 0.6), pos2(r.right() - 1.0, r.bottom() - 2.0));
            self.bar(p, foot, f, c, Some(mark));
            return;
        }
        // Half a dial, with the figures beside it.
        let len = (r.height() - 6.0 * self.k).min(r.width() * 0.3);
        let hub = pos2(r.left() + len + 2.0 * self.k, r.bottom() - 4.0 * self.k);
        let at = |f: f32, d: f32| hub + Vec2::angled(std::f32::consts::PI * (1.0 + f.clamp(0.0, 1.0))) * len * d;
        let x = hub.x + len + 11.0 * self.k;
        if low {
            p.add(Shape::convex_polygon((0..=24).map(|i| at(i as f32 / 24.0, 1.08)).collect(), wash, Stroke::NONE));
            p.rect_filled(Rect::from_min_max(pos2(x - 5.0 * self.k, r.top()), r.max), 1.0, wash);
        }
        for i in 0..=10 {
            let f = i as f32 / 10.0;
            p.line_segment([at(f, 1.0), at(f, if i % 5 == 0 { 0.76 } else { 0.86 })], Stroke::new(1.3, theme::dim()));
        }
        // What it must not pass, or fall below.
        p.line_segment([at(mark, 1.06), at(mark, 0.66)], Stroke::new(3.6, Color32::BLACK));
        p.line_segment([at(mark, 1.04), at(mark, 0.68)], Stroke::new(2.0, Color32::WHITE));
        p.line_segment([hub + Vec2::new(0.0, 1.0), at(f, 0.94) + Vec2::new(0.0, 1.0)], Stroke::new(3.4, hexa(0x000000a0)));
        p.line_segment([hub, at(f, 0.94)], Stroke::new(2.2, c));
        p.circle_filled(hub, 3.4, Color32::BLACK);
        p.circle_filled(hub, 2.4, theme::tx());
        let w = r.right() - x - self.k;
        theme::fit_line(name.clone(), w, ctx).paint(p, pos2(x, r.top() + r.height() * 0.28), Align2::LEFT_CENTER);
        theme::fit_line(value.clone(), w, ctx).paint(p, pos2(x, r.top() + r.height() * 0.72), Align2::LEFT_CENTER);
    }

    /// A bar in this nation's way, `f` of it lit, with a mark.
    pub fn bar(&self, p: &Painter, r: Rect, f: f32, c: Color32, mark: Option<f32>) {
        let off = theme::mix(c, hex(0x0a0d0b), 0.82);
        let f = f.clamp(0.0, 1.0);
        match self.style.meter {
            Meter::Lamps | Meter::Bulbs => {
                let round = self.style.meter == Meter::Bulbs;
                let step = if round { r.height() + 2.0 } else { self.snap(5.0 * self.k.max(0.9)).max(3.0) };
                let n = (r.width() / step).floor().max(1.0) as usize;
                let step = r.width() / n as f32;
                let lit = (f * n as f32).round() as usize;
                let lit = if f > 0.0 { lit.max(1) } else { 0 };
                for i in 0..n {
                    let (c, x) = (if i < lit { c } else { off }, r.left() + i as f32 * step);
                    if round {
                        let (at, d) = (pos2(x + step / 2.0, r.center().y), r.height() / 2.0);
                        p.circle_filled(at, d, c);
                        if i < lit {
                            p.circle_filled(at - Vec2::splat(d * 0.28), d * 0.36, hexa(0xffffffb0));
                        }
                    } else {
                        let cell = Rect::from_min_max(pos2(self.snap(x), r.top()), pos2(self.snap(x + step - 1.0), r.bottom()));
                        p.rect_filled(cell, 0.0, c);
                    }
                }
            }
            _ => {
                p.rect_filled(r, 0.0, off);
                let lit = Rect::from_min_size(r.min, Vec2::new(r.width() * f, r.height()));
                p.rect_filled(lit, 0.0, c);
                p.rect_filled(Rect::from_min_size(r.min, Vec2::new(lit.width(), r.height() * 0.35)), 0.0, hexa(0xffffff38));
            }
        }
        if let Some(k) = mark {
            let x = r.left() + r.width() * k.clamp(0.0, 1.0);
            // Not above the bar, where the figures are.
            p.rect_filled(Rect::from_min_max(pos2(x - 1.5, r.top()), pos2(x + 1.5, r.bottom() + 2.5)), 0.0, Color32::BLACK);
            p.rect_filled(Rect::from_min_max(pos2(x - 0.75, r.top()), pos2(x + 0.75, r.bottom() + 2.0)), 0.0, Color32::WHITE);
        }
    }

    /// A small dark plate with text on it, from its upper corner `at`: `right`
    /// when that is the right one.
    fn tag(&self, p: &Painter, at: Pos2, right: bool, t: &Txt) -> Rect {
        let sz = t.size(p.ctx());
        let size = Vec2::new((sz.x + 7.0).max(sz.y - 1.0), sz.y - 0.5);
        let r = if right { Rect::from_min_size(pos2(at.x - size.x, at.y), size) } else { Rect::from_min_size(at, size) };
        p.rect_filled(r, 2.0, theme::alpha(self.style.glass, 0.93));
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
        let two = one.font.size < font(W::Semi, 10.0).size * 0.76 && text.contains(' ');
        let t = if two { theme::caption(text, W::Semi, 9.0 * (self.k / 0.9).min(1.0), c, w, ctx) } else { one };
        let h = t.size(ctx).y - if two { 1.5 } else { 0.0 };
        let top = (inner.bottom() - h - 1.0).max(inner.top());
        p.rect_filled(Rect::from_min_max(pos2(inner.left(), top), inner.max), 0.0, theme::alpha(self.style.glass, 0.89));
        p.rect_filled(Rect::from_min_max(pos2(inner.left(), top - 1.0), pos2(inner.right(), top)), 0.0, hexa(0x00000070));
        t.paint(p, pos2(inner.center().x, top + h / 2.0 + if two { -1.0 } else { 0.5 }), Align2::CENTER_CENTER);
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
        let gold = if poor { theme::bad() } else { theme::gold() };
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
            let c = if b.off { theme::mix(theme::dim(), Color32::BLACK, 0.12) } else if b.own { theme::gold() } else { theme::tx() };
            let top = self.name(p, inner, &b.label, c);
            let mut under = inner.right_top() + sunk;
            if let Some(t) = price {
                let r = self.tag(p, under, true, &theme::fit_line(t, inner.width() * 0.6, &ctx));
                strike(r);
                under.y = r.bottom() + 1.0;
            }
            if let Some(o) = b.ore {
                under.y = crate::hud::ore_tag(p, under, o).bottom() + 1.0;
            }
            // How many come for that price.
            if let (Some(n), crate::hud::Act::Train(..)) = (&b.sub, &b.act) {
                self.tag(p, under, true, &txt(n, font(W::Heavy, 13.0), Color32::WHITE));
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
                p.rect_filled(qr, 2.0, theme::gold());
                qt.paint(p, qr.center(), Align2::CENTER_CENTER);
                p.rect_filled(Rect::from_min_size(pos2(inner.left(), inner.bottom() - 2.5), Vec2::new(inner.width() * b.progress, 2.5)), 0.0, theme::gold());
            }
            self.frame(p, if down { "rim_in" } else if b.on { "rim_on" } else { "rim" }, r, if b.off { Color32::from_gray(150) } else { Color32::WHITE });
        } else {
            // A lit button stays down.
            let low = down || b.on;
            self.frame(p, if low { "btn_in" } else { "btn" }, r, if b.off { Color32::from_gray(135) } else { Color32::WHITE });
            let inner = r.shrink(4.0 * k).translate(if low { Vec2::new(0.0, 1.0) } else { Vec2::ZERO });
            let c = if b.off { theme::mix(theme::dim(), Color32::BLACK, 0.12) } else if b.on { theme::gold() } else { theme::tx() };
            let one = theme::fit_line(txt(&b.label, font(W::Semi, 10.0), c), inner.width() - 4.0, &ctx);
            let two = one.font.size < font(W::Semi, 10.0).size * 0.84 && b.label.contains(' ');
            let t = if two { theme::caption(&b.label, W::Semi, 9.0, c, inner.width() - 4.0, &ctx) } else { one };
            let th = t.size(&ctx).y - if two { 3.0 } else { 0.0 };
            t.paint(p, pos2(inner.center().x, inner.bottom() - th / 2.0 - 1.0), Align2::CENTER_CENTER);
            let room = Rect::from_min_max(inner.min, pos2(inner.right(), inner.bottom() - th - 1.0));
            if b.sub.is_some() {
                // What is bought sits in a pressed seat, as the photographs do.
                let seat = room.shrink2(Vec2::new(1.0, 0.5));
                p.rect_filled(seat, 3.0, hexa(0x00000046));
                p.rect_filled(Rect::from_min_size(seat.min + Vec2::new(2.0, 0.0), Vec2::new(seat.width() - 4.0, 1.5)), 0.0, hexa(0x00000058));
                p.rect_filled(Rect::from_min_size(seat.left_bottom() + Vec2::new(2.0, -1.0), Vec2::new(seat.width() - 4.0, 1.0)), 0.0, hexa(0xffffff20));
            }
            if let Some(tex) = b.icon.and_then(|n| art.icons.icon(&ctx, n)) {
                let s = room.height().min(30.0 * k) * if hov { 1.1 } else { 1.0 };
                let x = if b.sub.is_some() { room.center().x - s * 0.55 } else { room.center().x };
                let ir = Rect::from_center_size(pos2(x, room.center().y + 1.0), Vec2::splat(s));
                let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                let ic = if b.off { hex(0x8b8a7c) } else if b.on { theme::gold() } else if hov { Color32::WHITE } else { acc };
                p.image(tex.id(), ir.translate(Vec2::new(0.0, 1.2)), uv, hexa(0x000000c0));
                p.image(tex.id(), ir, uv, ic);
            }
            if let Some(s) = &b.sub {
                let r = self.tag(p, pos2(inner.right(), inner.top()), true, &theme::fit_line(txt(s, font(W::Bold, 10.0), gold), inner.width() * 0.55, &ctx));
                strike(r);
                if let Some(o) = b.ore {
                    crate::hud::ore_tag(p, pos2(inner.right(), r.bottom() + 1.0), o);
                }
            }
            if let Some(key) = &b.key {
                self.tag(p, inner.left_top(), false, &txt(key, font(W::Mono, 9.5), Color32::WHITE));
            }
            if b.off {
                self.lock(p, art, pos2(inner.left() + 7.0, inner.top() + 8.0), 12.0);
            }
            if b.on {
                // Its lamp, clear of the tag.
                let c = pos2(inner.right() - 5.0, if b.sub.is_some() { room.bottom() - 5.0 } else { inner.top() + 5.0 });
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
            crate::hud::pie(&clip, r, 0.0, st.frac, hexa(0x00000052), Color32::TRANSPARENT);
        }
        let c = if st.ready && !st.armed { theme::gold() } else if st.locked { theme::dim() } else { theme::tx() };
        let top = self.name(p, r, name, c);
        if let Some(key) = u8::try_from(i).ok().filter(|i| *i < 9).and_then(|i| keys::cap(Action::Power(i))) {
            self.tag(p, r.left_top() + sunk, false, &txt(&key, font(W::Mono, 9.0), Color32::WHITE));
        }
        if st.locked {
            self.tag(p, r.right_top() + sunk, true, &theme::fit_line(txt(st.label, font(W::Semi, 9.5), theme::dim()), r.width() * 0.62, &ctx));
        } else if !st.label.is_empty() {
            // Under a name of two lines there is less room for the clock.
            let size = ((top - r.top()) * 0.8).clamp(9.0, 16.0);
            let t = theme::fit_line(txt(st.label, font(W::Heavy, size), Color32::WHITE), r.width() * 0.6, &ctx);
            let (at, sz) = (pos2(r.right() - 4.0, (r.top() + top) / 2.0), t.size(&ctx));
            let back = Rect::from_min_max(pos2(at.x - sz.x - 4.0, at.y - sz.y * 0.42), pos2(r.right(), at.y + sz.y * 0.42));
            p.rect_filled(back.intersect(r), 2.0, theme::alpha(self.style.glass, 0.7));
            theme::paint_shadowed(p, &t, at, Align2::RIGHT_CENTER);
        }
        // The shade of the frame on the picture.
        p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 2.0)), 0.0, hexa(0x00000070));
        if st.armed || st.ready {
            theme::outline(p, r, 1.0, 2.0 * k, if st.armed { Color32::WHITE } else { theme::gold() });
        } else if hov {
            theme::outline(p, r, 1.0, 1.5, acc);
        }
        if let Some(t) = st.fresh {
            let a = 1.0 - t / 1.2;
            theme::outline(p, r, 2.0, 3.0, theme::alpha(theme::gold(), a));
            theme::glow(p, r, 2.0, 22.0, theme::alpha(theme::gold(), a * 0.8));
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
            p.add(Shape::line(seg, Stroke::new(3.0, theme::gold())));
            ctx.request_repaint();
        }
    }

    /// The key that folds the tray: an arrow the way it will go.
    pub fn fold_key(&self, p: &Painter, r: Rect, away: bool, hov: bool, down: bool) {
        self.frame(p, if down { "key_in" } else { "key" }, r, Color32::WHITE);
        let (c, w, h) = (r.center() + Vec2::new(0.0, if down { 1.0 } else { 0.0 }), 5.0 * self.k, 2.6 * self.k * if away { -1.0 } else { 1.0 });
        let pts = vec![c + Vec2::new(-w, -h), c + Vec2::new(0.0, h), c + Vec2::new(w, -h)];
        p.add(Shape::line(pts, Stroke::new(2.0, if hov { theme::gold() } else { theme::tx() })));
    }

    /// One to three stripes for what a unit has lived through.
    pub fn stripes(&self, p: &Painter, at: Pos2, n: u8) {
        let k = self.k;
        for i in 0..n {
            let y = at.y + f32::from(i) * 6.0 * k;
            let v = |o: f32| vec![pos2(at.x, y + 5.0 * k + o), pos2(at.x + 8.0 * k, y + o), pos2(at.x + 16.0 * k, y + 5.0 * k + o)];
            p.add(Shape::line(v(0.0), Stroke::new(5.0 * k, hexa(0x000000d0))));
            p.add(Shape::line(v(0.0), Stroke::new(3.0 * k, theme::gold())));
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
