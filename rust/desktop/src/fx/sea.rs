//! Effects at sea: water thrown up, foam, fires aboard ships that sail on
//! with them, and ships going down.
use super::{flat, Burn, Cue, Fx, Kind, Sprite, Volley, Wreck, MAX_WRECKS, WIND};
use faultline_core::DamageKind;
use glam::{EulerRot, Mat4, Vec3};
use std::f32::consts::TAU;

/// The shape of a hull: half its width, its stern and bow along its length
/// (0 amidships), and how high its decks lie from one to the other.
#[derive(Clone, Copy, Default)]
pub struct Form {
    pub half: f32,
    pub stern: f32,
    pub bow: f32,
    pub deck: [f32; 10],
}

impl Form {
    /// Measured off a ship's model: what most of each tenth of her length has
    /// on top, so masts and rails don't count.
    pub fn of(models: &crate::assets3d::Models, mi: usize, scale: f32) -> Self {
        let m = &models.list[mi];
        let [half, stern, bow] = m.foot;
        let mut flats: [Vec<(f32, f32)>; 10] = Default::default();
        for p in m.parts.iter().filter(|p| p.name == "body") {
            for t in models.indices[p.first as usize..(p.first + p.count) as usize].chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(models.vertices[(i as i32 + p.base) as usize].pos) + p.pivot);
                let n = (b - a).cross(c - a) * 0.5;
                let mid = (a + b + c) / 3.0;
                if n.y > n.length() * 0.7 && mid.y > 0.05 {
                    let k = (mid.z - stern) / (bow - stern).max(0.1);
                    flats[((k * 10.0) as usize).min(9)].push((mid.y, n.y));
                }
            }
        }
        let deck = flats.map(|mut f| {
            f.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut left = f.iter().map(|t| t.1).sum::<f32>() * 0.7;
            f.iter().find(|t| {
                left -= t.1;
                left <= 0.0
            }).map_or(0.5, |t| t.0) * scale
        });
        Self { half: half * scale, stern: stern * scale, bow: bow * scale, deck }
    }
    fn deck_at(&self, z: f32) -> f32 {
        let k = (z - self.stern) / (self.bow - self.stern).max(0.1);
        self.deck[((k * 10.0) as usize).min(9)]
    }
    fn len(&self) -> f32 {
        self.bow - self.stern
    }
}

/// A fire on a deck, placed in the hull's own axes.
#[derive(Clone, Copy)]
struct Aboard {
    at: Vec3,
    r: f32,
    age: f32,
    life: f32,
    seed: f32,
}

impl Aboard {
    fn level(&self) -> f32 {
        (self.age * 1.6).clamp(0.0, 1.0) * ((self.life - self.age) / (self.life * 0.5)).clamp(0.0, 1.0)
    }
}

/// A ship as it was last drawn.
pub(super) struct Hull {
    pose: Mat4,
    way: Vec3,
    form: Form,
    seen: f32,
    /// How much of her is left, 0-1.
    hp: f32,
    /// Until the next wash up a beach.
    wash: f32,
    fires: Vec<Aboard>,
}

impl Hull {
    pub(super) fn fresh(&self, now: f32) -> bool {
        now - self.seen < 20.0
    }
}

/// A hull on its way down.
pub(super) struct Sinking {
    form: Form,
    /// Seconds until it is under, and how far it goes bow up and over on its side.
    span: f32,
    trim: f32,
    list: f32,
    way: Vec3,
    fires: Vec<Aboard>,
    foam: f32,
    /// How much oil has come up.
    oil: u8,
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Wreck {
    /// Where a foundering hull lies, without its scale.
    pub fn afloat(&self) -> Option<Mat4> {
        let s = self.sea.as_ref()?;
        let k = self.age / s.span;
        // She settles, hangs a while, then goes.
        let (trim, list) = (s.trim * ease(k * 1.05), s.list * ease(k * 1.5));
        let end = s.form.len() * 0.5 * s.trim.abs().sin() + s.form.half * s.list.abs().sin() + s.form.deck.iter().copied().fold(0.6, f32::max) * 1.3;
        let deep = 0.12 * end * ease(k * 2.0) + 0.95 * end * ((k - 0.25) / 0.75).max(0.0).powf(1.8);
        let fwd = Vec3::new(self.rot.sin(), 0.0, self.rot.cos());
        let slide = s.way * s.span * 0.3 * (1.0 - (-k * 3.0).exp()) - fwd * s.trim.signum() * s.form.len() * 0.16 * k * k;
        Some(Mat4::from_translation(self.p + slide - Vec3::Y * deep) * Mat4::from_euler(EulerRot::YXZ, self.rot, -trim, list))
    }
}

impl Fx {
    /// Foam on the water: a patch that thins out to its rim.
    pub(crate) fn foam(&mut self, p: Vec3, r0: f32, r1: f32, life: f32, a: f32) {
        self.put(Kind::Skirt, Vec3::new(p.x, self.level(p) + 0.12, p.z), Vec3::ZERO, life, r0 * 2.0, r1 * 2.0, self.spray(), a, 0.0, 0.0, -0.5);
    }

    /// A ring of foam running out from `r0` to `r1`.
    pub(super) fn ring(&mut self, p: Vec3, r0: f32, r1: f32, life: f32, a: f32) {
        self.put(Kind::Skirt, Vec3::new(p.x, self.level(p) + 0.12, p.z), Vec3::ZERO, life, r0 * 2.0, r1 * 2.0, self.spray(), a, 0.0, 0.0, -1.0);
    }

    /// Oil coming up: a dark patch that spreads and thins.
    fn slick(&mut self, p: Vec3, r0: f32, r1: f32, life: f32) {
        self.put(Kind::Skirt, Vec3::new(p.x, self.level(p) + 0.11, p.z), Vec3::ZERO, life, r0 * 2.0, r1 * 2.0, [0.055, 0.05, 0.05], 0.7, 0.0, 0.0, -0.5);
    }

    /// Water standing up out of the sea, `h` high at its highest.
    pub(crate) fn column(&mut self, p: Vec3, wide: f32, h: f32, life: f32, a: f32) {
        let lean = WIND * 0.07 + self.out() * 0.05;
        let c = super::mix([0.83, 0.88, 0.92], [0.60, 0.65, 0.70], self.night);
        self.emit(Kind::Plume, Vec3::new(p.x, self.level(p) + 0.05, p.z), Vec3::new(lean.x, h, lean.z), life, wide, wide, c, a, 0.0, 0.0);
    }

    /// A round, a bomb or a lump of wreckage going into the water: a column
    /// that falls back, a ring of foam running out and what it leaves.
    pub(crate) fn splash(&mut self, p: Vec3, size: f32) {
        let s = size.clamp(0.15, 9.0);
        let h = 3.3 * s.powf(0.8) * self.rnd(0.9, 1.15);
        let life = 0.55 + 0.56 * h.sqrt();
        self.column(p, h * 0.78, h, life, (0.55 + 0.3 * s).min(0.95));
        // It never goes up even: lower ones round it, some behind, some in front.
        let lower = if s > 2.5 { 3 } else if s > 1.0 { 2 } else { 0 };
        let turn = self.rnd(0.0, TAU);
        for k in 0..lower {
            let (z, x) = (turn + (k as f32 + self.rnd(-0.25, 0.25)) * TAU / lower as f32).sin_cos();
            let q = p + Vec3::new(x, 0.0, z) * h * self.rnd(0.14, 0.22);
            let low = h * self.rnd(0.30, 0.58);
            let l = life * self.rnd(0.7, 0.92);
            self.column(q, low * 1.05, low, l, 0.8);
        }
        if s > 1.0 {
            self.ring(p, s * 0.45, s * 1.7, 1.6 + 0.35 * s, 0.62);
        }
        self.foam(p, s * 0.4, s * 1.05, (1.2 + 0.9 * s).min(6.0), 0.55);
    }

    /// High explosive at the surface: a flash swallowed by the water it throws up.
    pub(crate) fn sea_burst(&mut self, p: Vec3, s: f32, metal: usize) {
        let p = Vec3::new(p.x, self.level(p) + 0.1, p.z);
        self.singe(p, s * 0.6);
        self.star(p + Vec3::Y * s * 0.3, s * 1.9, 0.1, [1.0, 0.82, 0.52]);
        self.ground_glow(p, s * 1.6, 0.9);
        self.emit(Kind::Blast, p, Vec3::ZERO, 0.42 + s * 0.05, s * 1.6, s * 1.8, [1.02, 0.0, 0.0], 1.0, 0.0, 0.0);
        self.splash(p, s * 1.15);
        // The charge's own smoke, thin in all that spray.
        let v = Vec3::Y * self.rnd(1.8, 2.8) + self.out() * 0.6;
        self.put(Kind::Smoke, p + Vec3::Y * s * 0.5, v, 1.8 + s * 0.15, s * 0.8, s * 1.8, [0.42, 0.41, 0.40], 0.4, -0.2, 0.8, 0.5);
        self.shower(p + Vec3::Y * 0.4, Vec3::Y, s * 1.5, 11.0 + s, 1.0);
        if metal > 0 {
            self.chunks(p + Vec3::Y * 0.6, metal as f32 * 2.0, 10.0, 0.7, 0.24, [0.16, 0.15, 0.145], 0.9);
        }
    }

    /// Whether `p` is open water, with nothing over it.
    pub(crate) fn at_sea(&self, p: Vec3) -> bool {
        self.world.as_ref().is_some_and(|w| { let l = w.level(p.x, p.z); p.y < l + 0.5 && w.height(p.x, p.z) <= l }) && !self.iced()
    }

    /// A ship where it is drawn this frame. Its fires go with it, and their
    /// smoke is left behind down the wind.
    pub fn ship(&mut self, id: u32, pose: Mat4, hp: f32, dt: f32, form: impl FnOnce() -> Form) {
        let time = self.time;
        let mut h = self.hulls.remove(&id).unwrap_or_else(|| Hull { pose, way: Vec3::ZERO, form: form(), seen: time, hp, wash: 0.0, fires: Vec::new() });
        let gone = pose.w_axis.truncate() - h.pose.w_axis.truncate();
        let v = Vec3::new(gone.x, 0.0, gone.z) / dt.max(1e-3);
        h.way = if v.length() < 14.0 { h.way.lerp(v, (dt * 4.0).min(1.0)) } else { Vec3::ZERO };
        (h.pose, h.seen, h.hp) = (pose, time, hp);
        for f in &mut h.fires {
            f.age += dt;
            self.deck_fire(&h.pose, h.way, f, 1.0, dt);
        }
        h.fires.retain(|f| f.age < f.life);
        self.hulls.insert(id, h);
    }

    /// One fire aboard, this frame; `k` how much of it is left above water.
    fn deck_fire(&mut self, pose: &Mat4, way: Vec3, f: &Aboard, k: f32, dt: f32) {
        let p = pose.transform_point3(f.at);
        let k = f.level() * k;
        if k < 0.03 {
            return;
        }
        for i in 0..2 {
            let o = Vec3::new(0.5 - i as f32, 0.0, 0.3 * i as f32) * f.r * 0.7;
            let q = self.flame(p + o, f.r * (2.7 - 0.7 * i as f32) * (0.55 + 0.45 * k), k, (f.seed + 0.41 * i as f32).fract());
            self.now.push(q);
        }
        // Smoke stands over it, lies over in the wind of her own speed, and trails.
        let lean = ((WIND - way) * 0.3).clamp_length_max(1.0);
        let h = (2.5 + f.r * 3.2) * (1.0 - (-f.age * 0.6).exp());
        let (w, a) = (f.r * 1.4 + h * 0.3, 0.9 * k.min(0.8));
        let c = [0.23, 0.22, 0.21].map(|c: f32| c * a);
        self.now.push(Sprite { pos: [p.x, p.y + f.r * 0.2, p.z, w], col: [c[0], c[1], c[2], a], axis: [lean.x, h, lean.z, 16.0], side: [0.0, (self.time * 0.2 + f.seed * 5.0).fract(), 0.0, f.seed] });
        if self.rnd(0.0, 1.0) < dt * 2.6 * k {
            let q = p + (Vec3::Y + lean) * h * 0.55;
            let l = self.rnd(2.2, 3.2);
            self.put(Kind::Smoke, q, Vec3::Y * 0.9 + WIND * 0.6, l, w * 0.7, w * 1.7, [0.25, 0.24, 0.23], 0.42, 0.15, 0.6, 0.0);
        }
    }

    /// Where a shot from `from` meets ship `id`: somewhere along the near side
    /// of her, in her own axes.
    pub fn strike(&self, id: u32, from: Vec3) -> Option<(Vec3, Vec3)> {
        let h = self.hulls.get(&id).filter(|h| self.time - h.seen < 0.5)?;
        let f = &h.form;
        let mid = (f.stern + f.bow) * 0.5;
        let z = mid + self.rnd(-0.32, 0.32) * f.len();
        let d = h.pose.inverse().transform_point3(from) - Vec3::new(0.0, 0.0, z);
        let d = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::X);
        let out = (f.half * 0.8 / d.x.abs().max(1e-3)).min(f.len() * 0.16 / d.z.abs().max(1e-3));
        let mut q = d * out + Vec3::new(0.0, 0.0, z);
        q.y = f.deck_at(q.z) * self.rnd(0.55, 1.05);
        Some((q, h.pose.transform_point3(q)))
    }

    /// Where a spot on ship `id` is now.
    pub(super) fn spot(&self, id: u32, q: Vec3) -> Option<Vec3> {
        self.hulls.get(&id).map(|h| h.pose.transform_point3(q))
    }

    /// The ship lying under `p`, if there is one.
    pub(super) fn ship_under(&self, p: Vec3) -> Option<u32> {
        self.hulls
            .iter()
            .filter(|(_, h)| self.time - h.seen < 0.5 && (h.pose.w_axis.truncate() - p).length_squared() < 200.0)
            .find(|(_, h)| {
                let q = h.pose.inverse().transform_point3(p);
                q.x.abs() < h.form.half + 0.3 && q.z > h.form.stern - 0.3 && q.z < h.form.bow + 0.3 && q.y < 6.0
            })
            .map(|(&id, _)| id)
    }

    /// Ship `id` catches fire at `p`, or a fire there is fed.
    fn kindle(&mut self, id: u32, p: Vec3, r: f32, life: f32) {
        let seed = self.rnd(0.0, 0.99);
        let Some(h) = self.hulls.get_mut(&id) else { return };
        let mut q = h.pose.inverse().transform_point3(p);
        // In from the rail, on the deck.
        q.x *= 0.45;
        q.y = h.form.deck_at(q.z) * 0.9;
        // One small fire on a sound ship, three on one about to go.
        let most = 1 + usize::from(h.hp < 0.7) + usize::from(h.hp < 0.35);
        let r = r * (1.15 - 0.45 * h.hp);
        if let Some(f) = h.fires.iter_mut().find(|f| (f.at - q).length() < 1.6) {
            (f.r, f.life) = (f.r.max(r), f.life.max(f.age + life));
            f.age = f.age.max(0.4).min(f.life * 0.5);
        } else if h.fires.len() < most {
            h.fires.push(Aboard { at: q, r, age: 0.0, life, seed });
        } else if let Some(f) = h.fires.iter_mut().min_by(|a, b| (a.life - a.age).total_cmp(&(b.life - b.age))) {
            f.life = f.life.max(f.age + life);
        }
    }

    /// Whatever floats within `r` of a blast catches fire.
    pub(crate) fn singe(&mut self, p: Vec3, r: f32) {
        let near: Vec<(u32, Vec3)> = self
            .hulls
            .iter()
            .filter(|(_, h)| self.time - h.seen < 0.5)
            .filter_map(|(&id, h)| {
                let q = h.pose.inverse().transform_point3(p);
                let on = Vec3::new(q.x.clamp(-h.form.half, h.form.half), 0.0, q.z.clamp(h.form.stern * 0.85, h.form.bow * 0.75));
                ((on - q).length() < r + 0.3).then(|| (id, h.pose.transform_point3(on)))
            })
            .collect();
        for (id, q) in near {
            self.kindle(id, q, 0.8, 9.0);
        }
    }

    /// A shell, missile or bomb striking ship `id` at `p`, having come along `d`.
    pub(super) fn holed(&mut self, id: u32, v: &Volley, p: Vec3, d: Vec3) {
        use DamageKind as D;
        let back = -d;
        let up = (back * 0.5 + Vec3::Y).normalize();
        // The water beside her on the side it came from.
        let sea = Vec3::new(p.x, self.level(p) + 0.05, p.z) + flat(back) * 1.4;
        if v.kind == D::Cannon && v.splash <= 1.8 {
            self.star(p, 4.0, 0.08, [1.0, 0.9, 0.7]);
            self.fire(p + back * 0.3, back * 1.6 + Vec3::Y, 0.45, 1.4, 3.2, 1.25, 0.5, 1.0);
            self.shower(p, (back + Vec3::Y * 0.7).normalize(), 14.0, 18.0, 0.8);
            self.chunks(p, 3.0, 8.0, 0.4, 0.16, [0.2, 0.19, 0.18], 0.7);
            self.later.push((0.14, Cue::Soot(p + Vec3::Y * 0.4, 1.2)));
            self.ground_glow(sea, 3.0, 0.2);
            return self.kindle(id, p, 0.5, 5.0);
        }
        let s = match v.kind {
            D::Missile | D::Charge if v.splash <= 1.8 => 1.0,
            D::Bomb | D::Thermo => (v.splash / 3.0).clamp(1.2, 1.9),
            _ => (v.splash / 4.0).clamp(0.9, 1.7),
        };
        self.star(p + Vec3::Y * 0.3, 5.2 * s, 0.1, [1.0, 0.8, 0.5]);
        self.emit(Kind::Blast, Vec3::new(p.x, p.y - 0.4, p.z), Vec3::Y * 0.6, 0.85 + 0.15 * s, 4.9 * s, 5.4 * s, [1.08, 0.0, 0.0], 1.0, 0.0, 0.0);
        self.shower(p, up, 11.0 * s, 17.0, 0.95);
        self.chunks(p, 5.0 * s, 9.0, 0.5, 0.2, [0.17, 0.16, 0.155], 0.8);
        self.later.push((0.34, Cue::Soot(p + Vec3::Y * 0.8, 1.7 * s)));
        self.ground_glow(sea, 4.0 * s, 0.4);
        // The blast beats the water flat beside her.
        self.ring(sea, 1.0 * s, 3.6 * s, 1.6, 0.6);
        self.kindle(id, p, 0.65 + 0.3 * s, 7.0 + 4.0 * s);
    }

    /// Light from the fires aboard ships and foundering hulls.
    pub(super) fn deck_lights(&self) -> Vec<(Vec3, f32)> {
        let mut out = Vec::new();
        for h in self.hulls.values().filter(|h| self.time - h.seen < 0.2) {
            out.extend(h.fires.iter().map(|f| (h.pose.transform_point3(f.at), f.level() * f.r)));
        }
        for w in &self.wrecks {
            if let (Some(s), Some(m)) = (&w.sea, w.afloat()) {
                out.extend(s.fires.iter().map(|f| (m.transform_point3(f.at), f)).map(|(p, f)| (p, f.level() * f.r * ((p.y - self.level(p)) * 1.4 + 0.3).clamp(0.0, 1.0))));
            }
        }
        out.retain(|l| l.1 > 0.05);
        out
    }

    /// A ship is lost: something aboard goes up, she lists or settles by one
    /// end, and the sea closes over her within seconds.
    pub fn founder(&mut self, id: u32, p: Vec3, rot: f32, model: Option<String>) {
        let (form, way, mut fires) = match self.hulls.remove(&id) {
            Some(h) => (h.form, h.way, h.fires),
            None => (Form { half: 0.9, stern: -3.5, bow: 3.5, deck: [0.9; 10] }, Vec3::ZERO, Vec::new()),
        };
        let len = form.len();
        let pose = Mat4::from_translation(p) * Mat4::from_rotation_y(rot);
        let on = |k: f32| {
            let z = form.stern + len * k;
            Vec3::new(0.0, form.deck_at(z) * 0.9, z)
        };
        let aft = self.rnd(0.0, 1.0) < 0.62;
        let seat = on(if aft { self.rnd(0.18, 0.34) } else { self.rnd(0.35, 0.65) });
        let at = pose.transform_point3(seat);
        let s = (len * 0.3).clamp(1.1, 3.2);
        self.star(at + Vec3::Y * 0.4, s * 2.3, 0.12, [1.0, 0.82, 0.52]);
        self.emit(Kind::Blast, Vec3::new(at.x, at.y - 0.4, at.z), Vec3::Y * 0.5, 0.9 + s * 0.1, s * 2.3, s * 2.6, [1.08, 0.0, 0.0], 1.0, 0.0, 0.0);
        self.later.push((0.42, Cue::Soot(at + Vec3::Y * s * 0.4, s)));
        self.shower(at, Vec3::Y, s * 3.0, 13.0, 1.1);
        self.chunks(at, 3.0 + s * 1.6, 10.0, 0.7, 0.24, [0.16, 0.15, 0.145], 0.9);
        let foot = Vec3::new(at.x, self.level(at) + 0.05, at.z);
        self.ground_glow(foot, s * 1.9, 0.45);
        self.ring(foot, len * 0.2, len * 0.6, 2.4, 0.7);
        for k in 0..self.often(len * 0.17) {
            let q = pose.transform_point3(on(self.rnd(0.2, 0.8)));
            let (wait, big) = (0.5 + k as f32 * 0.7 + self.rnd(0.0, 0.5), self.rnd(0.6, 0.9) * s / 3.2);
            self.later.push((wait, Cue::Cook(q, big)));
        }
        let span = 3.6 + len * 0.42;
        for f in &mut fires {
            f.life = f.life.max(f.age + span * 1.6);
        }
        for q in [seat, on(self.rnd(0.45, 0.7))] {
            if fires.len() < 3 {
                fires.push(Aboard { at: q, r: s * 0.3 + 0.25, age: 0.0, life: span * 2.0, seed: self.rnd(0.0, 0.99) });
            }
        }
        let side = if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
        let (trim, list) = if aft { (self.rnd(0.3, 0.5), self.rnd(0.12, 0.35) * side) } else { (self.rnd(-0.14, 0.12), self.rnd(0.7, 1.05) * side) };
        if self.wrecks.len() >= MAX_WRECKS {
            self.wrecks.remove(0);
        }
        let sea = Some(Sinking { form, span, trim, list, way, fires, foam: 0.0, oil: 0 });
        self.wrecks.push(Wreck { r: s, p, rot, age: 0.0, model, skew: 0.0, sea, scrap: false, fall: 0.0, vy: 0.0, way: Vec3::ZERO, spin: 0.0, toss: None, seed: self.rnd(0.0, 0.99), spent: false, sunk: 0.0 });
    }

    /// What fell out of the sky into the water floats for a moment, then goes.
    pub(super) fn ditch(&mut self, w: &mut Wreck) {
        self.sea_burst(w.p, 2.6, 2);
        let form = Form { half: 1.0, stern: -1.6, bow: 1.6, deck: [0.9; 10] };
        let (trim, list) = (-self.rnd(0.3, 0.6), self.rnd(-0.5, 0.5));
        let fire = Aboard { at: Vec3::Y * 0.7, r: 0.7, age: 0.0, life: 12.0, seed: w.seed };
        w.sea = Some(Sinking { form, span: 4.5, trim, list, way: Vec3::ZERO, fires: vec![fire], foam: 0.0, oil: 0 });
        w.age = 0.0;
    }

    /// The sea round a hull going down. False once it is under.
    pub(super) fn drown(&mut self, w: &mut Wreck, dt: f32) -> bool {
        let Some(pose) = w.afloat() else { return true };
        let Some(mut s) = w.sea.take() else { return true };
        let (k, len) = (w.age / s.span, s.form.len());
        let mid = pose.w_axis.truncate();
        let sea = self.level(mid);
        for f in &mut s.fires {
            f.age += dt;
            let y = pose.transform_point3(f.at).y - sea;
            self.deck_fire(&pose, s.way * (1.0 - k).max(0.0), f, (y * 1.4 + 0.3).clamp(0.0, 1.0), dt);
            if y < 0.0 && f.life > f.age + 0.1 {
                // The water gets to it: steam.
                f.life = f.age;
                let q = pose.transform_point3(f.at);
                for _ in 0..2 {
                    let v = Vec3::Y * self.rnd(1.6, 2.8) + self.out() * 0.7;
                    let l = self.rnd(1.6, 2.6);
                    self.smoke(Vec3::new(q.x, sea + 0.3, q.z), v, l, 0.9 * f.r, 3.4 * f.r, self.spray(), 0.4, 0.4, 0.8);
                }
            }
        }
        s.foam -= dt;
        if s.foam <= 0.0 && k > 0.06 {
            // It boils where the hull goes in.
            s.foam = 0.24;
            let z = s.form.stern + len * self.rnd(0.0, 1.0);
            let side = if self.rnd(0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            let q = pose.transform_point3(Vec3::new(side * s.form.half * 1.05, 0.0, z));
            let r = 0.35 + len * 0.05;
            let (life, a) = (self.rnd(2.4, 3.6), 0.35 + 0.3 * k);
            self.foam(q, r, r * 2.6, life, a + 0.15);
            if self.rnd(0.0, 1.0) < 0.35 + 0.3 * k {
                let v = Vec3::Y * self.rnd(1.0, 2.2) + self.out() * 0.5;
                self.smoke(Vec3::new(q.x, sea + 0.2, q.z), v, 1.7, r * 0.9, r * 3.0, self.spray(), 0.32, 0.0, 1.2);
            }
        }
        if s.oil == 0 && k > 0.25 || s.oil == 1 && k > 0.7 {
            s.oil += 1;
            let o = WIND * len * 0.1 * f32::from(s.oil) + self.out() * len * 0.08;
            self.slick(mid + o, len * 0.2, len * self.rnd(0.5, 0.65), 26.0);
        }
        if s.oil == 2 && k > 0.85 {
            // Some of it is alight, for a while.
            s.oil += 1;
            let (r, life) = (0.4 + len * 0.045, self.rnd(8.0, 12.0));
            let p = Vec3::new(mid.x, sea + 0.1, mid.z) + WIND * len * 0.12 + self.out() * len * 0.1;
            self.burns.push(Burn { p, r, age: 0.0, life, fire: 0.5, smoke: 0.55, seed: w.seed, kept: None });
        }
        if k < 1.0 {
            w.sea = Some(s);
            return true;
        }
        // Under: the last air comes up.
        let q = Vec3::new(mid.x, sea, mid.z);
        self.splash(q, 0.9 + len * 0.09);
        self.foam(q, len * 0.22, len * 0.5, 7.0, 0.7);
        false
    }

    /// Landing craft `id` with its bow on the beach: the wash it pushes ahead
    /// runs up the sand and leaves it dark.
    pub fn beach(&mut self, id: u32, bow: Vec3, fwd: Vec3, half: f32, dt: f32) {
        let Some(h) = self.hulls.get_mut(&id) else { return };
        h.wash -= dt;
        if h.wash > 0.0 {
            return;
        }
        h.wash = 1.1;
        let across = Vec3::new(fwd.z, 0.0, -fwd.x);
        let wet = super::mul(self.soil.unwrap_or([0.55, 0.47, 0.36]), 0.55);
        let q = bow + fwd * half * 0.5 + across * self.rnd(-0.4, 0.4) * half;
        self.put(Kind::Skirt, q + Vec3::Y * 0.1, Vec3::ZERO, 9.0, half * 2.6, half * 5.0, wet, 0.42, 0.0, 0.0, -0.5);
        for k in [-0.8, 0.7] {
            let q = bow + across * (k + self.rnd(-0.3, 0.3)) * half - fwd * self.rnd(0.0, 0.6) * half;
            let l = self.rnd(2.0, 2.8);
            self.foam(q, half * 0.6, half * 1.7, l, 0.6);
        }
    }

    /// Someone wading in from the water's edge.
    pub fn wade(&mut self, p: Vec3, dt: f32) {
        if self.rnd(0.0, 1.0) < dt * 3.0 {
            self.foam(p, 0.15, 0.5, 0.9, 0.5);
        }
    }
}
