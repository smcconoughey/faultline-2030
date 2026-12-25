//! What a gun dug in on high ground can hit from where it stands: how far it
//! reaches, further where the ground falls away, and the dead ground close
//! below it. Shown for a selected one, for a site being placed and for the
//! upgrade under the pointer.
use crate::theme;
use eframe::egui::{self, Align2, Pos2, Shape, Stroke, Vec2};
use faultline_core::sim::{hillguns, UnitSpec};
use faultline_core::Game;
use glam::Vec3;

const N: usize = 96;

/// Reach and dead ground from a spot, by angle, and the most height adds.
struct Lay {
    reach: Vec<f32>,
    dead: Vec<f32>,
    base: f32,
    best: Option<usize>,
}

/// The least or most of each value and those up to `k` steps either side.
fn near(v: &[f32], k: usize, pick: fn(f32, f32) -> f32) -> Vec<f32> {
    (0..v.len()).map(|i| (0..=2 * k).map(|d| v[(i + v.len() + d - k) % v.len()]).fold(v[i], pick)).collect()
}

fn turn(i: usize) -> (f32, f32) {
    (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos()
}

fn lay(g: &Game, spec: &UnitSpec, (x, z): (f32, f32)) -> Lay {
    let height = |x: f32, z: f32| g.terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32).unwrap_or(0.0).max(0.0);
    let (h0, base) = (height(x, z), spec.range_milli as f32 / 1000.0);
    let far = |from: f32, to: f32, ok: &dyn Fn(f32, f64) -> bool, (s, c): (f32, f32)| {
        let n = ((from - to) / 0.5).ceil() as i32;
        (0..n).map(|k| from - k as f32 * 0.5).find(|r| ok(*r, h0 - height(x + c * r, z + s * r))).unwrap_or(to)
    };
    let min = spec.min_range_milli as f32 / 1000.0;
    let (top, most) = (base * hillguns::reach_mult(hillguns::TOP) as f32, hillguns::dead_ground(spec, hillguns::TOP) as f32 / 1000.0);
    let reach: Vec<f32> = (0..N).map(|i| far(top, base, &|r, dh| r <= base * hillguns::reach_mult(dh) as f32, turn(i))).collect();
    let dead: Vec<f32> = (0..N).map(|i| far(most, min, &|r, dh| r < hillguns::dead_ground(spec, dh) as f32 / 1000.0, turn(i))).collect();
    // Splinters of reach across a gully, and gaps in the dead ground, are left out.
    let reach = near(&near(&reach, 2, f32::min), 2, f32::max);
    let dead = near(&near(&dead, 1, f32::max), 1, f32::min);
    let best = (0..N).filter(|i| reach[*i] > base * 1.02).max_by(|a, b| reach[*a].total_cmp(&reach[*b]));
    Lay { reach, dead, base, best }
}

/// A stretch of ring, where any of it is on the screen. Ground right under
/// the camera can come out a million points long.
fn shown(p: &egui::Painter, a: Option<Pos2>, b: Option<Pos2>) -> Option<[Pos2; 2]> {
    let (a, b) = (a?, b?);
    let long = a.distance(b);
    (long > 0.0 && long < 3000.0 && p.clip_rect().expand(50.0).intersects(egui::Rect::from_two_pos(a, b))).then_some([a, b])
}

/// Draws both rings over the ground. `y` is the height the ground is drawn at.
pub fn draw(p: &egui::Painter, g: &Game, spec: &UnitSpec, at: (f32, f32), own: bool, project: impl Fn(Vec3) -> Option<Pos2>, y: impl Fn(f32, f32) -> f32) {
    if spec.hill_milli <= 0 {
        return;
    }
    let l = lay(g, spec, at);
    let on = |i: usize, r: f32| {
        let (s, c) = turn(i);
        let (x, z) = (at.0 + c * r, at.1 + s * r);
        project(Vec3::new(x, y(x, z) + 0.3, z))
    };
    let ring = |r: &dyn Fn(usize) -> f32| -> Vec<Option<[Pos2; 2]>> {
        let v: Vec<Option<Pos2>> = (0..N).map(|i| on(i, r(i))).collect();
        (0..N).map(|i| shown(p, v[i], v[(i + 1) % N])).collect()
    };
    let shade = Stroke::new(3.0, theme::hexa(0x00000070));
    // `on` points of line, then `off` of nothing, all the way round.
    let dashes = |v: &[Option<[Pos2; 2]>], on: f32, off: f32, strokes: &[Stroke]| {
        let mut at = 0.0;
        for [a, b] in v.iter().flatten() {
            let (long, mut k) = (a.distance(*b), -at);
            while k < long {
                let (from, to) = (k.max(0.0), (k + on).min(long));
                for s in strokes.iter().filter(|_| to > from) {
                    p.line_segment([a.lerp(*b, from / long), a.lerp(*b, to / long)], *s);
                }
                k += on + off;
            }
            at = (at + long) % (on + off);
        }
    };
    let label = |t: &str, size: f32, c: egui::Color32, at: Pos2, side: Align2| {
        theme::paint_shadowed(p, &theme::txt(t, theme::font(theme::W::Bold, size), c).spaced(0.08), at, side);
    };
    let red = theme::sig(0xff7a5c);
    // Dead ground: tinted, inside a dashed line.
    let rim = ring(&|i| l.dead[i]);
    if let Some(mid) = project(Vec3::new(at.0, y(at.0, at.1) + 0.3, at.1)) {
        let mut mesh = egui::Mesh::default();
        for [a, b] in rim.iter().flatten() {
            let n = mesh.vertices.len() as u32;
            mesh.colored_vertex(mid, theme::alpha(red, 0.05));
            mesh.colored_vertex(*a, theme::alpha(red, 0.16));
            mesh.colored_vertex(*b, theme::alpha(red, 0.16));
            mesh.add_triangle(n, n + 1, n + 2);
        }
        p.add(Shape::mesh(mesh));
    }
    dashes(&rim, 9.0, 6.0, &[shade, Stroke::new(1.6, red)]);
    if let Some(low) = rim.iter().flatten().map(|s| s[0]).max_by(|a, b| a.y.total_cmp(&b.y)) {
        label("DEAD GROUND", 9.5, red, low + Vec2::new(0.0, 5.0), Align2::CENTER_TOP);
    }
    // How far it reaches: gold where the height adds to it.
    let rim = ring(&|i| l.reach[i]);
    let plain = if own { theme::hexa(0xffffffa0) } else { theme::hexa(0xff8070a0) };
    for s in rim.iter().flatten() {
        p.line_segment(*s, shade);
    }
    let up = |i: usize| l.reach[i].max(l.reach[(i + 1) % N]) > l.base * 1.02;
    for (i, s) in rim.iter().enumerate().filter_map(|(i, s)| Some((i, (*s)?))) {
        p.line_segment(s, if up(i) { Stroke::new(2.2, theme::GOLD) } else { Stroke::new(1.4, plain) });
    }
    if let Some(i) = l.best {
        // The reach it would have on level ground, to compare.
        let mut flat = ring(&|_| l.base);
        for k in (0..N).filter(|k| !up(*k)) {
            flat[k] = None;
        }
        dashes(&flat, 5.0, 7.0, &[Stroke::new(1.2, theme::hexa(0xffffff80))]);
        if let Some([a, _]) = rim[i] {
            label(&format!("▲ +{:.0}% RANGE", (l.reach[i] / l.base - 1.0) * 100.0), 10.0, theme::GOLD, a + Vec2::new(0.0, -8.0), Align2::CENTER_BOTTOM);
        }
    }
}
