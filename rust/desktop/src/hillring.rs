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
    reach: Vec<(f32, bool)>,
    dead: Vec<f32>,
    best: Option<(usize, f32)>,
}

fn turn(i: usize) -> (f32, f32) {
    (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos()
}

fn lay(g: &Game, spec: &UnitSpec, (x, z): (f32, f32)) -> Lay {
    let height = |x: f32, z: f32| g.terrain_height_at((x * 1000.0) as i32, (z * 1000.0) as i32).unwrap_or(0.0).max(0.0);
    let (h0, base) = (height(x, z), spec.range_milli as f32 / 1000.0);
    let mut out = Lay { reach: Vec::with_capacity(N), dead: Vec::with_capacity(N), best: None };
    let far = |from: f32, to: f32, ok: &dyn Fn(f32, f64) -> bool, (s, c): (f32, f32)| {
        let n = ((from - to) / 0.5).ceil() as i32;
        (0..n).map(|k| from - k as f32 * 0.5).find(|r| ok(*r, h0 - height(x + c * r, z + s * r))).unwrap_or(to)
    };
    let min = spec.min_range_milli as f32 / 1000.0;
    for i in 0..N {
        let r = far(base * hillguns::reach_mult(hillguns::TOP) as f32, base, &|r, dh| r <= base * hillguns::reach_mult(dh) as f32, turn(i));
        out.reach.push((r, r > base * 1.02));
        if r > out.best.map_or(base * 1.02, |b| b.1) {
            out.best = Some((i, r));
        }
        let most = hillguns::dead_ground(spec, hillguns::TOP) as f32 / 1000.0;
        out.dead.push(far(most, min, &|r, dh| r < hillguns::dead_ground(spec, dh) as f32 / 1000.0, turn(i)));
    }
    out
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
        for i in (0..N).step_by(2) {
            p.line_segment([rim[i], rim[i + 1]], Stroke::new(3.0, theme::hexa(0x00000070)));
            p.line_segment([rim[i], rim[i + 1]], Stroke::new(1.6, red));
        }
        let low = rim.iter().copied().fold(rim[0], |a, q| if q.y > a.y { q } else { a });
        theme::paint_shadowed(p, &theme::txt("DEAD GROUND", theme::font(theme::W::Bold, 9.5), red).spaced(0.08), low + Vec2::new(0.0, 5.0), Align2::CENTER_TOP);
    }
    let Some(rim) = (0..N).map(|i| on(i, l.reach[i].0)).collect::<Option<Vec<Pos2>>>() else { return };
    let plain = if own { theme::hexa(0xffffffa0) } else { theme::hexa(0xff8070a0) };
    let seg = |i: usize| ([rim[i], rim[(i + 1) % N]], l.reach[i].1 || l.reach[(i + 1) % N].1);
    for i in 0..N {
        p.line_segment(seg(i).0, Stroke::new(3.0, theme::hexa(0x00000070)));
    }
    for i in 0..N {
        let (s, up) = seg(i);
        p.line_segment(s, if up { Stroke::new(2.2, theme::GOLD) } else { Stroke::new(1.4, plain) });
    }
    if let Some((i, r)) = l.best {
        // The reach it would have on level ground, to compare.
        let base = spec.range_milli as f32 / 1000.0;
        if let Some(flat) = (0..N).map(|i| on(i, base)).collect::<Option<Vec<Pos2>>>() {
            for i in (0..N).step_by(2).filter(|i| l.reach[*i].1) {
                p.line_segment([flat[i], flat[i + 1]], Stroke::new(1.2, theme::hexa(0xffffff70)));
            }
        }
        let t = format!("▲ +{:.0}% RANGE", (r / base - 1.0) * 100.0);
        theme::paint_shadowed(p, &theme::txt(&t, theme::font(theme::W::Bold, 10.0), theme::GOLD).spaced(0.08), rim[i] + Vec2::new(0.0, -8.0), Align2::CENTER_BOTTOM);
    }
}

