//! What sensors see, drawn quietly over the battlefield: the cone a thermal
//! sight looks down, the turning beam of a radar and the shadows it leaves
//! behind, frozen where something was at the last sweep and fading until the
//! next. The rules are in the core's `theater.rs`.
use crate::assets3d::Models;
use crate::view3d::{Draw, Inst};
use crate::world::View;
use crate::theme;
use eframe::egui;
use faultline_core::theater::{jams, radar, FADE, SWEEP};
use faultline_core::{EntityId, Game};
use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;

pub const CONES: usize = 24;
pub const BEAMS: usize = 6;

/// For the shaders: how many of each, then two rows for every cone (where,
/// reach, strength; which way) and every beam (the same with its angle).
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sensed {
    pub n: [f32; 4],
    pub cones: [[f32; 4]; CONES],
    pub ways: [[f32; 4]; CONES],
    pub beams: [[f32; 4]; BEAMS],
    pub turns: [[f32; 4]; BEAMS],
}

/// Cones ease from one look to the next: (direction, strength).
#[derive(Default)]
pub struct Sense {
    cones: HashMap<EntityId, (Vec2, f32)>,
    /// Enemies in the cones of whoever is selected, the nearest first: how far.
    pub found: Vec<(EntityId, f32)>,
    /// How long ago each of them was found, seconds.
    since: HashMap<EntityId, f32>,
    /// The one with the name tag.
    lead: Option<EntityId>,
    /// How dark or thick it is, 0 to 1.
    pub need: f32,
}

/// How much the dark and the weather take from the eyes, 0 to 1.
pub fn need(g: &Game) -> f32 {
    if !g.theater.on {
        return 0.0;
    }
    ((100 - g.theater.left(g.tick)[0]) as f32 / 38.0).clamp(0.0, 1.0)
}

impl Sense {
    pub fn frame(&mut self, m: &MatchView, views: &HashMap<EntityId, View>, dt: f32) -> Sensed {
        let g = m.g;
        self.need += (need(g) - self.need) * (dt * 2.0).min(1.0);
        let mut out = Sensed::default();
        self.found.clear();
        if !g.theater.on || m.team == u8::MAX {
            return out;
        }
        let ours = |id: &EntityId| g.entities.get(id).filter(|e| g.players[e.owner].team == m.team);
        // Whoever is selected shows his; in the dark the rest do too, fainter.
        let mut want: Vec<(EntityId, f32, f32)> = Vec::new();
        for id in g.theater.gaze.keys() {
            let Some(e) = ours(id) else { continue };
            let Some(v) = views.get(id) else { continue };
            let picked = m.sel.contains(id);
            let k = if picked { 0.55 + 0.45 * self.need } else if e.owner == m.me { 0.34 * self.need } else { 0.18 * self.need };
            let d = v.spot().distance(m.look);
            if k > 0.02 && d < m.far {
                want.push((*id, k, if picked { d * 0.2 } else { d }));
            }
        }
        want.sort_by(|a, b| a.2.total_cmp(&b.2));
        want.truncate(CONES);
        self.cones.retain(|id, _| want.iter().any(|w| w.0 == *id));
        for (i, (id, k, _)) in want.iter().enumerate() {
            let gaze = &g.theater.gaze[id];
            let to = Vec2::new(gaze.look.0 as f32, gaze.look.1 as f32).normalize_or(Vec2::Y);
            let c = self.cones.entry(*id).or_insert((to, 0.0));
            c.0 = c.0.lerp(to, (dt * 5.0).min(1.0)).normalize_or(to);
            c.1 += (k - c.1) * (dt * 4.0).min(1.0);
            let at = views[id].spot();
            out.cones[i] = [at.x, at.y, gaze.reach as f32 / 1000.0, c.1];
            out.ways[i] = [c.0.x, c.0.y, 0.0, 0.0];
            if !m.sel.contains(id) {
                continue;
            }
            // What it has found, the nearest marked on its compass.
            let look = c.0;
            let mut near = f32::MAX;
            for (_, foe) in g.theater.heat.iter().filter(|h| h.0 == m.team) {
                let Some(v) = views.get(foe).filter(|_| g.entities.get(foe).is_some_and(|e| g.sees(m.team, e))) else { continue };
                let d = v.spot() - at;
                let far = d.length();
                if far > out.cones[i][2] || d.dot(look) < 0.86 * far {
                    continue;
                }
                if far < near {
                    near = far;
                    (out.ways[i][2], out.ways[i][3]) = (d.x.atan2(-d.y), 1.0);
                }
                match self.found.iter_mut().find(|f| f.0 == *foe) {
                    Some(f) => f.1 = f.1.min(far),
                    None => self.found.push((*foe, far)),
                }
            }
        }
        self.found.sort_by(|a, b| a.1.total_cmp(&b.1));
        self.since.retain(|id, _| self.found.iter().any(|f| f.0 == *id));
        for f in &self.found {
            *self.since.entry(f.0).or_insert(0.0) += dt;
        }
        // The tag stays with its target until another is clearly nearer.
        let held = self.lead.and_then(|id| self.found.iter().position(|f| f.0 == id));
        let lead = match held {
            Some(i) if self.found[i].1 < self.found[0].1 * 1.35 + 2.0 => i,
            _ => 0,
        };
        if lead > 0 {
            let f = self.found.remove(lead);
            self.found.insert(0, f);
        }
        self.lead = self.found.first().map(|f| f.0);
        let mut b = 0;
        for id in m.sel {
            let Some(e) = ours(id).filter(|e| g.radiates(e)) else { continue };
            let (ground, air) = e.catalog_id.as_deref().map_or((0, 0), radar);
            if ground.max(air) == 0 || b == BEAMS {
                continue;
            }
            let at = Vec2::new(e.x as f32 / 1000.0, e.z as f32 / 1000.0);
            let at = views.get(id).map_or(at, |v| v.spot());
            // Each at its own moment, the way the rules sweep.
            let turn = (g.tick as f32 / SWEEP as f32 + *id as f32 * 8.0 / SWEEP as f32).fract();
            out.beams[b] = [at.x, at.y, ground.max(air) as f32 / 1000.0, 1.0];
            out.turns[b] = [turn * std::f32::consts::TAU, 0.0, 0.0, 0.0];
            b += 1;
        }
        out.n = [want.len() as f32, b as f32, self.need, 0.0];
        out
    }
}

/// What the overlay needs of a match.
pub struct MatchView<'a> {
    pub g: &'a Game,
    pub team: u8,
    pub me: usize,
    pub sel: &'a [EntityId],
    pub look: Vec2,
    pub far: f32,
}

/// The shadows our radars left: each the shape of what was there, where it was.
pub fn echoes(g: &Game, team: u8, models: &Models, y: impl Fn(f32, f32) -> f32, out: &mut Vec<Draw>, push: impl Fn(&mut Vec<Draw>, &crate::assets3d::Model, Mat4, Inst)) {
    for c in g.theater.echoes.iter().filter(|c| c.team == team) {
        let Some(mi) = models.get(&format!("u:{}", c.what)) else { continue };
        let (x, z) = (c.x as f32 / 1000.0, c.z as f32 / 1000.0);
        // Seen with our own eyes meanwhile.
        if g.entities.get(&c.who).is_some_and(|e| g.sees(team, e)) {
            continue;
        }
        let left = 1.0 - g.tick.saturating_sub(c.tick) as f32 / FADE as f32;
        let up = faultline_core::data::GameCatalog::embedded().unit(&c.what).filter(|d| d["fly"].as_bool() == Some(true)).map_or(0.0, |d| crate::cat::n(d, "alt") as f32 * 0.8);
        let base = Mat4::from_translation(Vec3::new(x, y(x, z) + up + 0.05, z)) * Mat4::from_rotation_y((c.dir.0 as f32).atan2(c.dir.1 as f32));
        let mut inst = Inst::new(Mat4::IDENTITY);
        inst.dust[3] = 2.0 + left.clamp(0.0, 1.0).powf(0.7);
        push(out, &models.list[mi], base, inst);
    }
}

/// A body in a thermal sight glows a little: `parts` again, in heat.
pub fn heat(parts: &[Draw], k: f32, out: &mut Vec<Draw>) {
    out.extend(parts.iter().map(|d| {
        let mut inst = d.inst;
        (inst.tint, inst.dust[3]) = ([1.0; 4], k.clamp(0.01, 1.0));
        inst.tint[3] = 0.0;
        Draw { part: d.part, inst }
    }));
}

impl Sense {
    /// A frame closes on what was just found, then leaves it to its outline:
    /// (size, strength).
    pub fn lock(&self, id: EntityId) -> (f32, f32) {
        let t = self.since.get(&id).copied().unwrap_or(0.0);
        let shut = 1.0 - (t / 0.3).min(1.0);
        let stays = if self.lead == Some(id) { 0.8 } else { 0.0 };
        (1.0 + 0.7 * shut * shut, (1.0 - ((t - 1.8) / 0.7).clamp(0.0, 1.0)).max(stays) * (t / 0.12).min(1.0))
    }
}

/// The frame round what a sight has found, one corner cut, and for the nearest
/// what it is and how far.
pub fn frame(p: &egui::Painter, mid: egui::Pos2, half: egui::Vec2, tag: Option<&str>, k: f32) {
    let (l, r, t, b) = (mid.x - half.x, mid.x + half.x, mid.y - half.y, mid.y + half.y);
    let cut = (half.x.min(half.y) * 0.45).clamp(3.0, 9.0);
    let red = theme::alpha(egui::Color32::from_rgb(255, 82, 62), 0.85 * k);
    let at = [(l + cut, t), (r, t), (r, b), (l, b), (l, t + cut)].map(|(x, y)| egui::pos2(x, y)).to_vec();
    p.add(egui::Shape::closed_line(at.clone(), egui::Stroke::new(2.6, theme::alpha(egui::Color32::BLACK, 0.35 * k))));
    p.add(egui::Shape::closed_line(at, egui::Stroke::new(1.2, red)));
    if let Some(tag) = tag {
        theme::paint_shadowed(p, &theme::txt(tag, theme::font(theme::W::Semi, 10.0), theme::alpha(egui::Color32::from_rgb(255, 214, 204), k)), egui::pos2(r + 5.0, t - 1.0), egui::Align2::LEFT_TOP);
    }
}

/// The cones of the selected on the minimap: `to` puts a place on it.
pub fn wedges(g: &Game, team: u8, sel: &[EntityId], p: &egui::Painter, to: impl Fn(i32, i32) -> egui::Pos2) {
    for id in sel.iter().take(CONES) {
        let Some(gaze) = g.theater.gaze.get(id) else { continue };
        let Some(e) = g.entities.get(id).filter(|e| g.players[e.owner].team == team) else { continue };
        let turn = (gaze.look.0 as f32).atan2(gaze.look.1 as f32);
        let edge = (-3..=3).map(|k| {
            let a = turn + k as f32 * 0.476 / 3.0;
            to(e.x + (a.sin() * gaze.reach as f32) as i32, e.z + (a.cos() * gaze.reach as f32) as i32)
        });
        let pts: Vec<egui::Pos2> = std::iter::once(to(e.x, e.z)).chain(edge).collect();
        p.add(egui::Shape::convex_polygon(pts, egui::Color32::from_rgba_unmultiplied(150, 236, 244, 52), egui::Stroke::new(0.8, egui::Color32::from_rgba_unmultiplied(190, 246, 250, 120))));
    }
}

/// What a unit or building card says about its sensors.
pub fn says(id: &str) -> Vec<String> {
    use faultline_core::theater::{sneaks, thermal};
    let m = |v: i64| v / 1000;
    let mut out = Vec::new();
    if thermal(id) > 0 {
        out.push(format!("Thermal {}", m(thermal(id))));
    }
    match radar(id) {
        (0, 0) => {}
        (g, 0) => out.push(format!("Ground radar {}", m(g))),
        (0, a) => out.push(format!("Air radar {}", m(a))),
        (g, a) => out.push(format!("Radar {}, air {}", m(g), m(a))),
    }
    if jams(id) > 0 {
        out.push(format!("Jams radar {}", m(jams(id))));
    }
    if sneaks(id) > 0 {
        out.push("Unseen in the dark".into());
    }
    out
}

/// The hour and the weather for the top bar: what it is, how long, what it means.
pub fn sky(g: &Game) -> Option<(String, bool, String)> {
    let t = &g.theater;
    let at = |ticks: u64| theme::clock(ticks as f64 / f64::from(faultline_core::TICKS_PER_SECOND));
    let left = t.left(g.tick);
    let sees = format!("Sight now: eyes {} %, drones {} %, thermal {} %, radar {} %.", left[0], left[1], left[2], left[3]);
    if let Some(f) = t.fronts.iter().find(|f| f.from <= g.tick && g.tick < f.until) {
        return Some((format!("{} {}", f.sky.name(), at(f.until - g.tick)), true, format!("{} {sees}", crate::storms::means(f.sky))));
    }
    if let Some(f) = t.fronts.iter().find(|f| f.from > g.tick && f.from - g.tick <= faultline_core::theater::NOTICE) {
        return Some((format!("{} in {}", f.sky.name(), at(f.from - g.tick)), true, format!("{} {sees}", crate::storms::means(f.sky))));
    }
    let h = t.hour(g.tick)?;
    let name = match (t.dark(g.tick), h < 12_000) {
        (0, _) => "Day",
        (100, _) => "Night",
        (_, true) => "Dawn",
        _ => "Dusk",
    };
    let rule = "In the dark eyes lose reach; thermal sights and radar don't. Attacks far from any guard or sensor raise the alarm later.";
    Some((format!("{name} {:02}:{:02}", h / 1000, h % 1000 * 60 / 1000), t.dark(g.tick) >= 50, format!("{rule} {sees}")))
}
