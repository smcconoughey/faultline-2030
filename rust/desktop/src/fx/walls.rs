//! What a shot does to a building: it meets the very wall or roof in its way
//! and leaves a mark there, until that is repaired or the building is gone.
use super::{Fx, Sprite};
use crate::assets3d::Models;
use faultline_core::DamageKind;
use glam::{Mat4, Vec2, Vec3};

/// Marks at most, in all, on one building, and of those just pocks.
const MOST: usize = 240;
const EACH: usize = 16;
const POCKS: usize = 6;
/// Triangles to a box.
const RUN: usize = 48;

/// The walls and roofs of a model, as they stand.
pub struct Faces {
    tris: Vec<[Vec3; 3]>,
    /// A box round each run of them.
    boxes: Vec<[Vec3; 2]>,
    /// Spots to aim at all over the walls, and over the roofs.
    walls: Vec<Vec3>,
    roofs: Vec<Vec3>,
}

/// A mark on a building.
#[derive(Clone, Copy)]
pub struct Scar {
    id: u32,
    /// Where it is, in the building's own axes too, and how far that has sunk.
    p: Vec3,
    at: Vec3,
    sunk: f32,
    /// Out of the wall, and how the mark is turned about that.
    n: Vec3,
    turn: f32,
    size: f32,
    /// How far the wall goes on: left, right, down, up, as shares of `size`.
    room: [f32; 4],
    /// 0 pocks, 1 a hole, 2 a big one.
    what: u8,
    seed: f32,
    born: f32,
    /// Health of the building when it was made.
    hp: f32,
    /// How much of it still shows.
    left: f32,
    going: bool,
}

/// The mark's own right and up on a wall facing `n`, as `vs_fx` has them.
fn axes(n: Vec3, turn: f32) -> (Vec3, Vec3) {
    let x = if n.y.abs() > 0.7 { Vec3::Z } else { Vec3::Y }.cross(n).normalize_or(Vec3::X);
    let y = n.cross(x);
    let (s, c) = turn.sin_cos();
    (x * c + y * s, y * c - x * s)
}

impl Scar {
    /// Out of the wall it is on.
    pub fn out(&self) -> Vec3 {
        self.n
    }
}

impl Faces {
    pub fn of(m: &Models, model: usize) -> Self {
        let model = &m.list[model];
        let mut tris = Vec::new();
        // Not what turns or leaves, nor flags, nets and what is painted on.
        let loose = |n: &str| matches!(n, "turret" | "barrel" | "radar" | "ship" | "booster" | "missile" | "armL" | "armR" | "beam" | "flag" | "cargo");
        for p in model.parts.iter().filter(|p| !loose(&p.name) && !p.parent.is_some_and(|k| loose(&model.parts[k].name))) {
            for t in m.indices[p.first as usize..][..p.count as usize].chunks_exact(3) {
                let v = [0, 1, 2].map(|k| &m.vertices[(p.base + t[k] as i32) as usize]);
                if !matches!(v[0].kind[0], 1 | 2 | 23) {
                    tris.push(v.map(|v| Vec3::from(v.pos) + p.pivot));
                }
            }
        }
        let boxes = tris.chunks(RUN).map(|c| c.iter().flatten().fold([Vec3::MAX, Vec3::MIN], |b, p| [b[0].min(*p), b[1].max(*p)])).collect();
        let spots = |roof: bool| {
            let size = |t: &[Vec3; 3]| (t[1] - t[0]).cross(t[2] - t[0]);
            let of: Vec<_> = tris.iter().filter(|t| t.iter().map(|v| v.y).sum::<f32>() > 2.4 && (size(t).normalize_or_zero().y.abs() > 0.7) == roof).collect();
            let step = of.iter().map(|t| size(t).length()).sum::<f32>() / 97.0;
            let (mut out, mut due) = (Vec::new(), step * 0.5);
            for t in of {
                due -= size(t).length();
                while due < 0.0 && out.len() < 97 {
                    due += step.max(1e-3);
                    let k = out.len() as f32 * 0.618_034;
                    let (a, b) = (k.fract().sqrt(), (k * 7.3).fract());
                    out.push(t[0] * (1.0 - a) + t[1] * (a * (1.0 - b)) + t[2] * (a * b));
                }
            }
            out
        };
        let (walls, roofs) = (spots(false), spots(true));
        Self { tris, boxes, walls, roofs }
    }

    /// The first face on the way from `o` along `d`: how far, and out of it.
    fn meet(&self, o: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
        let (mut best, mut out) = (f32::MAX, None);
        let inv = d.map(|v| 1.0 / if v.abs() < 1e-6 { 1e-6 } else { v });
        for (b, run) in self.boxes.iter().zip(self.tris.chunks(RUN)) {
            let (p, q) = ((b[0] - o) * inv, (b[1] - o) * inv);
            let (near, far) = (p.min(q).max_element().max(0.0), p.max(q).min_element());
            if near > far || near > best {
                continue;
            }
            for [a, b, c] in run {
                let (u, v) = (*b - *a, *c - *a);
                let h = d.cross(v);
                let det = u.dot(h);
                if det.abs() < 1e-7 {
                    continue;
                }
                let s = o - *a;
                let q = s.cross(u);
                let (x, y, t) = (s.dot(h) / det, d.dot(q) / det, v.dot(q) / det);
                if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && t > 0.05 && t < best {
                    let n = u.cross(v).normalize_or(-d);
                    (best, out) = (t, Some(if n.dot(d) > 0.0 { -n } else { n }));
                }
            }
        }
        out.map(|n| (best, n))
    }

    /// How far the wall round `p` runs on each way, up to `size`. None on a
    /// rail, a mast or anything else too narrow to hold a mark.
    fn room(&self, p: Vec3, n: Vec3, turn: f32, size: f32) -> Option<[f32; 4]> {
        let (x, y) = axes(n, turn);
        let mut flat: Vec<[Vec2; 3]> = Vec::new();
        let reach = Vec3::splat(size * 1.5);
        for (b, run) in self.boxes.iter().zip(self.tris.chunks(RUN)) {
            if (b[0] - p).max(p - b[1]).cmpgt(reach).any() {
                continue;
            }
            // Panels, frames and shutters a hand deep count as wall.
            flat.extend(run.iter().filter(|t| t.iter().all(|v| (*v - p).dot(n).abs() < 0.3) && (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero().dot(n).abs() > 0.8).map(|t| t.map(|v| Vec2::new((v - p).dot(x), (v - p).dot(y)) / size)));
        }
        let on = |q: Vec2| {
            flat.iter().any(|[a, b, c]| {
                let k = [(*b - *a).perp_dot(q - *a), (*c - *b).perp_dot(q - *b), (*a - *c).perp_dot(q - *c)];
                k.iter().all(|v| *v >= -1e-4) || k.iter().all(|v| *v <= 1e-4)
            })
        };
        let mut room = [-Vec2::X, Vec2::X, -Vec2::Y, Vec2::Y].map(|w| (1..=8).map(|k| k as f32 / 8.0).take_while(|k| on(w * *k)).last().unwrap_or(0.0));
        for _ in 0..3 {
            for (i, j) in [(0, 2), (1, 2), (0, 3), (1, 3)] {
                let q = Vec2::new(if i == 0 { -room[0] } else { room[1] }, if j == 2 { -room[2] } else { room[3] });
                if !on(q * 0.85) {
                    room[j] *= 0.75;
                }
            }
        }
        (room[0] + room[1] > 0.55 && room[2] + room[3] > 0.55).then_some(room)
    }
}

/// How big a mark a weapon leaves, and which.
fn mark(kind: DamageKind, splash: f32) -> Option<(f32, u8)> {
    use DamageKind as D;
    Some(match kind {
        D::Bullet | D::None => (0.75, 0),
        D::Autocannon => (0.95, 0),
        D::Cannon if splash <= 1.8 => (1.45, 1),
        D::Missile | D::Charge if splash <= 1.8 => (1.9, 1),
        D::Cannon | D::Missile | D::Rocket | D::Charge | D::Arty | D::Kamikaze => (1.4 + splash.clamp(1.5, 4.0) * 0.4, 2),
        D::Bomb | D::Thermo => (3.2, 2),
        _ => return None,
    })
}

impl Fx {
    /// Where a shot from `from` meets building `id`, standing under `base`,
    /// and the mark it will leave there.
    pub fn meets(&self, id: u32, faces: &Faces, base: &Mat4, from: Vec3, kind: DamageKind, splash: f32) -> Option<(Vec3, Option<Scar>)> {
        use DamageKind as D;
        let back = base.inverse();
        let o = back.transform_point3(from);
        let high = matches!(kind, D::Arty | D::Bomb | D::Rocket | D::Thermo | D::Kamikaze);
        // Bullets leave theirs now and then.
        let made = mark(kind, splash).filter(|m| m.1 > 0 || self.rnd(0.0, 1.0) < 0.3);
        let mut first = None;
        for _ in 0..3 {
            let of = if high && !faces.roofs.is_empty() { &faces.roofs } else { &faces.walls };
            let aim = *of.get((self.rnd(0.0, 1.0) * of.len() as f32) as usize)?;
            let o = if high { aim - (aim - o).with_y(0.0).clamp_length_max(8.0) + Vec3::Y * 24.0 } else { o };
            let d = (aim - o).normalize_or(-Vec3::Y);
            let Some((t, n)) = faces.meet(o, d).filter(|h| h.0 > 0.5) else { continue };
            let p = o + d * t;
            let world = base.transform_point3(p + n * 0.05);
            first.get_or_insert((world, None));
            let Some((size, what)) = made else { break };
            if n.dot(d) > -0.12 {
                continue;
            }
            let size = size * self.rnd(0.88, 1.12);
            // Turned with the building on a roof; on a wall up is up.
            if let Some(room) = faces.room(p, n, 0.0, size) {
                let out = base.transform_vector3(n);
                let turn = if out.y.abs() > 0.7 {
                    let (x, _) = axes(n, 0.0);
                    let (u, v) = axes(out, 0.0);
                    let x = base.transform_vector3(x);
                    x.dot(v).atan2(x.dot(u))
                } else {
                    0.0
                };
                return Some((world, Some(Scar { id, p: world, at: p, sunk: 0.0, n: out, turn, size, room, what, seed: self.rnd(0.0, 0.99), born: 0.0, hp: -1.0, left: 1.0, going: false })));
            }
        }
        first
    }

    /// The mark of a shot that has landed.
    pub(super) fn scar(&mut self, s: Scar) {
        // Where several land on one spot one hole will do.
        if let Some(o) = self.scars.iter_mut().find(|o| o.id == s.id && !o.going && o.what >= s.what && o.n.dot(s.n) > 0.9 && (o.p - s.p).length() < o.size * 0.45) {
            if s.what > 0 {
                (o.born, o.hp) = (self.time, -1.0);
            }
            return;
        }
        let mine = |o: &Scar, pocks: bool| o.id == s.id && !o.going && (!pocks || o.what == 0);
        let full = |of: &[Scar], pocks: bool, n: usize| of.iter().filter(|o| mine(o, pocks)).count() >= n;
        let old = if s.what == 0 && full(&self.scars, true, POCKS) || full(&self.scars, false, EACH) {
            // Pocks make way first.
            self.scars.iter().position(|o| mine(o, true)).or_else(|| self.scars.iter().position(|o| mine(o, false)))
        } else if self.scars.len() >= MOST {
            Some(0)
        } else {
            None
        };
        if let Some(o) = old.and_then(|k| self.scars.get_mut(k)) {
            o.going = true;
        }
        if self.scars.len() >= MOST + 20 {
            self.scars.remove(0);
        }
        self.scars.push(Scar { born: self.time, ..s });
    }

    /// Building `id` stands this frame, with a share `hp` of its health and
    /// what is at some spot of it `sunk` so far.
    pub fn stands(&mut self, id: u32, hp: f32, sunk: impl Fn(Vec3) -> f32) {
        let mut marked = false;
        for s in self.scars.iter_mut().filter(|s| s.id == id) {
            (s.sunk, marked) = (sunk(s.at), true);
        }
        if marked {
            self.standing.push((id, hp));
        }
    }

    /// The first two holes in building `id` that lie well apart.
    pub(super) fn holes(&self, id: u32) -> [Option<Vec3>; 2] {
        let mut all = self.scars.iter().filter(|s| s.id == id && s.what > 0 && !s.going).map(|s| s.p + s.n * 0.3 - Vec3::Y * s.sunk);
        let one = all.next();
        [one, one.and_then(|p| all.find(|q| (*q - p).length() > 3.0))]
    }

    pub(super) fn weather_scars(&mut self, dt: f32) {
        let (time, standing) = (self.time, std::mem::take(&mut self.standing));
        self.scars.retain_mut(|s| {
            let Some(&(_, hp)) = standing.iter().find(|b| b.0 == s.id) else { return s.born == time };
            if s.hp < 0.0 {
                s.hp = hp;
            }
            // The last damage done is the first made good.
            s.going |= hp > s.hp + 0.02 || hp >= 1.0 && time - s.born > 20.0;
            if s.going {
                s.left -= dt / 1.5;
            }
            s.left > 0.0
        });
    }

    pub(super) fn draw_scars(&self, out: &mut Vec<Sprite>) {
        for s in self.scars.iter().filter(|s| s.n.dot(self.eye - s.p) > 0.0 && self.shown(s.p, s.size)) {
            let hot = if s.what == 0 { 0.0 } else { (1.0 - (self.time - s.born) / 5.0).clamp(0.0, 0.98) };
            out.push(Sprite { pos: [s.p.x, s.p.y - s.sunk, s.p.z, s.size], col: [s.room[0], s.room[1], s.room[2], s.left], axis: [s.n.x, s.n.y, s.n.z, 24.0], side: [s.turn, s.room[3], s.what as f32 + hot, s.seed] });
        }
    }
}
