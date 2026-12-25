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

fn closed(v: &[Pos2]) -> Vec<Pos2> {
    v.iter().chain(v.first()).copied().collect()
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
    let red = theme::sig(0xff7a5c);
    // Dead ground: tinted, inside a dashed line.
    if let (Some(mid), Some(rim)) = (project(Vec3::new(at.0, y(at.0, at.1) + 0.3, at.1)), (0..N).map(|i| on(i, l.dead[i])).collect::<Option<Vec<Pos2>>>()) {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(mid, theme::alpha(red, 0.05));
        for q in &rim {
            mesh.colored_vertex(*q, theme::alpha(red, 0.16));
        }
        for i in 0..N as u32 {
            mesh.add_triangle(0, 1 + i, 1 + (i + 1) % N as u32);
        }
        p.add(Shape::mesh(mesh));
        p.extend(Shape::dashed_line(&closed(&rim), Stroke::new(3.0, theme::hexa(0x00000070)), 9.0, 6.0));
        p.extend(Shape::dashed_line(&closed(&rim), Stroke::new(1.6, red), 9.0, 6.0));
        let low = rim.iter().copied().fold(rim[0], |a, q| if q.y > a.y { q } else { a });
        theme::paint_shadowed(p, &theme::txt("DEAD GROUND", theme::font(theme::W::Bold, 9.5), red).spaced(0.08), low + Vec2::new(0.0, 5.0), Align2::CENTER_TOP);
    }
    let Some(rim) = (0..N).map(|i| on(i, l.reach[i])).collect::<Option<Vec<Pos2>>>() else { return };
    let plain = if own { theme::hexa(0xffffffa0) } else { theme::hexa(0xff8070a0) };
    let seg = |i: usize| ([rim[i], rim[(i + 1) % N]], l.reach[i].max(l.reach[(i + 1) % N]) > l.base * 1.02);
    for i in 0..N {
        p.line_segment(seg(i).0, Stroke::new(3.0, theme::hexa(0x00000070)));
    }
    for i in 0..N {
        let (s, up) = seg(i);
        p.line_segment(s, if up { Stroke::new(2.2, theme::GOLD) } else { Stroke::new(1.4, plain) });
    }
    if let Some(i) = l.best {
        // The reach it would have on level ground, to compare.
        for k in (0..N).filter(|k| l.reach[*k] > l.base * 1.02) {
            if let (Some(a), Some(b)) = (on(k, l.base), on((k + 1) % N, l.base)) {
                p.extend(Shape::dashed_line(&[a, b], Stroke::new(1.2, theme::hexa(0xffffff80)), 5.0, 7.0));
            }
        }
        let t = format!("▲ +{:.0}% RANGE", (l.reach[i] / l.base - 1.0) * 100.0);
        theme::paint_shadowed(p, &theme::txt(&t, theme::font(theme::W::Bold, 10.0), theme::GOLD).spaced(0.08), rim[i] + Vec2::new(0.0, -8.0), Align2::CENTER_BOTTOM);
    }
}

