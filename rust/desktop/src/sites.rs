//! The sites infantry can capture: what each is worth, and the mark it has on
//! the small maps.
use crate::theme::{self, hexa};
use crate::{cat, Match};
use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use faultline_core::{Objective, ObjectiveKind};
use std::f32::consts::{PI, TAU};

/// Best paid first.
pub const KINDS: [ObjectiveKind; 17] = [
    ObjectiveKind::Bank,
    ObjectiveKind::Lockhouse,
    ObjectiveKind::Refinery,
    ObjectiveKind::Port,
    ObjectiveKind::Mine,
    ObjectiveKind::Fab,
    ObjectiveKind::Derrick,
    ObjectiveKind::Depot,
    ObjectiveKind::Landmark,
    ObjectiveKind::HeavyGun,
    ObjectiveKind::Pad,
    ObjectiveKind::Airhead,
    ObjectiveKind::Armsworks,
    ObjectiveKind::Battery,
    ObjectiveKind::Radar,
    ObjectiveKind::Hospital,
    ObjectiveKind::Bunker,
];

pub fn name(k: ObjectiveKind) -> &'static str {
    cat::cat().building(k.id()).map_or("Site", |d| cat::s(d, "name"))
}
pub fn names(k: ObjectiveKind) -> &'static str {
    match k {
        ObjectiveKind::Derrick => "oil derricks",
        ObjectiveKind::Refinery => "oil refineries",
        ObjectiveKind::Port => "port terminals",
        ObjectiveKind::Landmark => "landmarks",
        ObjectiveKind::Depot => "tech campuses",
        ObjectiveKind::HeavyGun => "heavy batteries",
        ObjectiveKind::Pad => "reinforcement pads",
        ObjectiveKind::Airhead => "mountain airfields",
        ObjectiveKind::Battery => "fortress guns",
        ObjectiveKind::Radar => "summit radars",
        ObjectiveKind::Hospital => "alpine hospitals",
        ObjectiveKind::Armsworks => "tank works",
        ObjectiveKind::Bunker => "command bunkers",
        ObjectiveKind::Bank => "gold reserves",
        ObjectiveKind::Lockhouse => "lock houses",
        ObjectiveKind::Mine => "crash sites",
        ObjectiveKind::Fab => "chip plants",
    }
}
/// What it does besides paying, in a few words; empty for the plain ones.
pub fn does(k: ObjectiveKind) -> &'static str {
    match k {
        ObjectiveKind::Port => "Repairs its holder's ships close by",
        ObjectiveKind::HeavyGun => "Shells its holder's enemies inside the ring",
        ObjectiveKind::Pad => "Flies in a vehicle you cannot build every 90 seconds",
        ObjectiveKind::Airhead => "Flies in a free squad every 90 seconds",
        ObjectiveKind::Battery => "Shells everything hostile within 70",
        ObjectiveKind::Radar => "Long sight, and spots hidden units",
        ObjectiveKind::Hospital => "Heals its holder's troops around it",
        ObjectiveKind::Armsworks => "A free battle tank every 2:30",
        ObjectiveKind::Bunker => "General's powers recharge faster",
        ObjectiveKind::Mine => "Your dozer builds a mine here: 10 star metal a minute, 20 at the great crash",
        ObjectiveKind::Fab => "10 chips a minute for your whole side, 20 from the great plant",
        ObjectiveKind::Lockhouse => "Both of a pair shut the locks to enemy ships",
        _ => "",
    }
}
/// The same for one site.
pub fn does_here(o: &Objective) -> String {
    match (o.kind, o.kind.material()) {
        (ObjectiveKind::Mine, Some(m)) => format!("A mine here digs {} {} a minute for your whole side", o.yields(), m.word()),
        (_, Some(m)) => format!("{} {} a minute for your whole side", o.yields(), m.word()),
        _ => does(o.kind).into(),
    }
}
/// Dollars a minute; a site pays every two seconds.
pub fn pay(k: ObjectiveKind) -> i64 {
    let d = cat::cat().building(k.id());
    d.map_or(0, |d| d["pay"].as_i64().unwrap_or(25)) * 30
}
/// Strategic points while held, as `update_vp` counts them.
pub fn points(k: ObjectiveKind) -> i64 {
    match k {
        ObjectiveKind::Derrick | ObjectiveKind::Depot | ObjectiveKind::Battery => 1,
        ObjectiveKind::Port | ObjectiveKind::Lockhouse | ObjectiveKind::HeavyGun | ObjectiveKind::Pad | ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker | ObjectiveKind::Mine | ObjectiveKind::Fab => 2,
        ObjectiveKind::Refinery | ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Bank => 3,
        ObjectiveKind::Landmark => 4,
    }
}
/// "$1,800 a minute · 2 points".
pub fn worth(k: ObjectiveKind) -> String {
    terms(k, pay(k))
}
/// The same for one site, with the extraction upgrade on your own.
pub fn worth_now(m: &Match, o: &Objective) -> String {
    let p = o.owner.filter(|p| *p == m.me).map(|p| &m.game().players[p]);
    let up = p.is_some_and(|p| p.upgrades.contains(&format!("u_{}_extract", &p.faction.key()[..1])));
    let pay = i64::from(o.income) * 30;
    terms(o.kind, if up { pay * 7 / 5 } else { pay })
}
pub fn terms(k: ObjectiveKind, pay: i64) -> String {
    let pts = points(k);
    let pts = format!("{pts} point{}", if pts == 1 { "" } else { "s" });
    match pay {
        0 => match k.material() {
            Some(m) => format!("{} · {pts}", m.name()),
            None => format!("No money · {pts}"),
        },
        v => format!("${} a minute · {pts}", theme::thousands(v)),
    }
}
/// On the map from the start, but none of yours has been there.
pub fn unseen(m: &Match, o: &Objective) -> bool {
    let g = m.game();
    g.fog && !m.sees_all() && !g.explored(m.team(), o.x, o.z)
}
/// Who has it, and in what colour.
pub fn holder(m: &Match, o: &Objective) -> (String, Color32) {
    if unseen(m, o) {
        return ("Not scouted".into(), theme::hex(0x76828e));
    }
    match o.owner {
        None => ("Free".into(), theme::hex(0xd8e0e8)),
        Some(p) if p == m.me && !m.spectate => ("Yours".into(), crate::world::player_color(m, p)),
        Some(p) => (m.seats.get(p).map_or("Held".into(), |s| s.name.clone()), crate::world::player_color(m, p)),
    }
}

/// Half the size of the mark on the match's minimap, for a 196 point map.
pub fn mark_size(k: ObjectiveKind) -> f32 {
    match k {
        ObjectiveKind::Refinery | ObjectiveKind::Mine | ObjectiveKind::Fab => 6.5,
        ObjectiveKind::Port | ObjectiveKind::Landmark | ObjectiveKind::HeavyGun | ObjectiveKind::Pad | ObjectiveKind::Airhead | ObjectiveKind::Armsworks | ObjectiveKind::Bank | ObjectiveKind::Lockhouse => 6.0,
        ObjectiveKind::Battery | ObjectiveKind::Radar | ObjectiveKind::Hospital | ObjectiveKind::Bunker => 5.4,
        ObjectiveKind::Derrick => 4.6,
        ObjectiveKind::Depot => 4.0,
    }
}

/// Drop for oil, anchor for a port, star for a landmark, chip for a campus,
/// canopy for an airfield, cross for a hospital and so on.
pub fn mark(p: &Painter, k: ObjectiveKind, c: Pos2, r: f32, col: Color32) {
    let dark = hexa(0x05080bf0);
    match k {
        ObjectiveKind::Derrick | ObjectiveKind::Refinery => {
            let drop = |r: f32| {
                let mid = c + Vec2::new(0.0, r * 0.28);
                let mut v = vec![c - Vec2::new(0.0, r)];
                v.extend((0..=12).map(|i| {
                    let a = -PI * 0.14 + PI * 1.28 * i as f32 / 12.0;
                    mid + Vec2::new(a.cos(), a.sin()) * r * 0.72
                }));
                v
            };
            p.add(Shape::convex_polygon(drop(r + 1.6), dark, Stroke::NONE));
            p.add(Shape::convex_polygon(drop(r), col, Stroke::NONE));
        }
        ObjectiveKind::Landmark => {
            for (r, col) in [(r + 2.0, dark), (r, col)] {
                let mut m = egui::Mesh::default();
                m.colored_vertex(c, col);
                for i in 0..10u32 {
                    let a = TAU * i as f32 / 10.0 - PI / 2.0;
                    let q = if i % 2 == 0 { r } else { r * 0.48 };
                    m.colored_vertex(c + Vec2::new(a.cos(), a.sin()) * q, col);
                    m.add_triangle(0, i + 1, (i + 1) % 10 + 1);
                }
                p.add(m);
            }
        }
        ObjectiveKind::Port => {
            let arc: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = PI * (0.06 + 0.88 * i as f32 / 10.0);
                    c + Vec2::new(a.cos() * r * 0.86, r * 0.02 + a.sin() * r * 0.86)
                })
                .collect();
            let w = (r * 0.27).max(1.4);
            for (w, col) in [(w + 2.8, dark), (w, col)] {
                let s = Stroke::new(w, col);
                p.circle_stroke(c - Vec2::new(0.0, r * 0.72), r * 0.24, s);
                p.line_segment([c - Vec2::new(0.0, r * 0.48), c + Vec2::new(0.0, r * 0.86)], s);
                p.line_segment([c + Vec2::new(-r * 0.46, -r * 0.2), c + Vec2::new(r * 0.46, -r * 0.2)], s);
                p.add(Shape::line(arc.clone(), s));
            }
        }
        // A cut stone.
        ObjectiveKind::Mine => {
            let gem = |g: f32| [(-0.55, -0.85), (0.55, -0.85), (1.0, -0.2), (0.0, 1.0), (-1.0, -0.2)].map(|(x, y): (f32, f32)| c + Vec2::new(x * (r + g), y * (r + g))).to_vec();
            p.add(Shape::convex_polygon(gem(1.9), dark, Stroke::NONE));
            p.add(Shape::convex_polygon(gem(0.0), col, Stroke::NONE));
            let s = Stroke::new((r * 0.16).max(1.0), dark);
            p.line_segment([c + Vec2::new(-r, -r * 0.2), c + Vec2::new(r, -r * 0.2)], s);
            for x in [-0.36, 0.36] {
                p.line_segment([c + Vec2::new(x * r, -r * 0.2), c + Vec2::new(0.0, r * 0.9)], s);
            }
        }
        ObjectiveKind::Depot | ObjectiveKind::Fab => {
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 2.0 + 2.0)), 1.0, dark);
            for i in [-1.0, 1.0] {
                let o = i * r * 0.36;
                let s = Stroke::new((r * 0.26).max(1.0), col);
                p.line_segment([pos2(c.x + o, c.y - r), pos2(c.x + o, c.y + r)], s);
                p.line_segment([pos2(c.x - r, c.y + o), pos2(c.x + r, c.y + o)], s);
            }
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 1.36)), 0.0, col);
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(r * 0.5)), 0.0, dark);
        }
        // A round turret with two barrels.
        ObjectiveKind::HeavyGun => {
            for (w, col) in [(2.8, dark), (0.0, col)] {
                p.circle_filled(c + Vec2::new(0.0, r * 0.3), r * 0.62 + w * 0.5, col);
                for x in [-0.28, 0.28] {
                    let x = c.x + x * r;
                    p.line_segment([pos2(x, c.y - r), pos2(x, c.y + r * 0.3)], Stroke::new((r * 0.24).max(1.2) + w, col));
                }
            }
        }
        // A ring with an arrow coming down into it.
        ObjectiveKind::Pad => {
            let w = (r * 0.24).max(1.2);
            for (w, col) in [(w + 2.8, dark), (w, col)] {
                let s = Stroke::new(w, col);
                p.circle_stroke(c, r * 0.9, s);
                p.line_segment([c - Vec2::new(0.0, r * 0.5), c + Vec2::new(0.0, r * 0.42)], s);
                p.line_segment([c + Vec2::new(-r * 0.36, r * 0.06), c + Vec2::new(0.0, r * 0.42)], s);
                p.line_segment([c + Vec2::new(r * 0.36, r * 0.06), c + Vec2::new(0.0, r * 0.42)], s);
            }
        }
        ObjectiveKind::Hospital => {
            for (g, col) in [(1.6, dark), (0.0, col)] {
                for s in [Vec2::new(2.0, 0.72), Vec2::new(0.72, 2.0)] {
                    p.rect_filled(Rect::from_center_size(c, s * r + Vec2::splat(g * 2.0)), 0.0, col);
                }
            }
        }
        // A canopy and its load.
        ObjectiveKind::Airhead => {
            let dome = |r: f32, dy: f32| -> Vec<Pos2> { (0..=12).map(|i| PI + PI * i as f32 / 12.0).map(|a| c + Vec2::new(a.cos() * r, a.sin() * r + dy)).collect() };
            for (w, g, col) in [((r * 0.2).max(1.0) + 2.6, 1.6, dark), ((r * 0.2).max(1.0), 0.0, col)] {
                for x in [-0.85, 0.0, 0.85] {
                    p.line_segment([c + Vec2::new(x * r, 0.0), c + Vec2::new(0.0, r * 0.8)], Stroke::new(w, col));
                }
                p.add(Shape::convex_polygon(dome(r + g, g), col, Stroke::NONE));
                p.rect_filled(Rect::from_center_size(c + Vec2::new(0.0, r * 0.82), Vec2::splat(r * 0.5 + g * 2.0)), 0.0, col);
            }
        }
        // A gun on its ring.
        ObjectiveKind::Battery => {
            for (g, col) in [(1.6, dark), (0.0, col)] {
                p.circle_filled(c + Vec2::new(-r * 0.25, r * 0.25), r * 0.62 + g, col);
                p.line_segment([c, c + Vec2::new(r * 0.95, -r * 0.95)], Stroke::new(r * 0.42 + g * 2.0, col));
            }
            p.circle_filled(c + Vec2::new(-r * 0.25, r * 0.25), r * 0.24, dark);
        }
        // Waves from a mast.
        ObjectiveKind::Radar => {
            let foot = c + Vec2::new(0.0, r * 0.85);
            let w = (r * 0.26).max(1.2);
            for (w, col) in [(w + 2.8, dark), (w, col)] {
                for k in [0.85, 1.6] {
                    let arc = (0..=8).map(|i| -PI * 0.5 + PI * 0.27 * (i as f32 / 4.0 - 1.0)).map(|a| foot + Vec2::new(a.cos(), a.sin()) * r * k).collect();
                    p.add(Shape::line(arc, Stroke::new(w, col)));
                }
                p.circle_filled(foot, w * 0.95, col);
            }
        }
        // A tank from the side.
        ObjectiveKind::Armsworks => {
            for (g, col) in [(1.6, dark), (0.0, col)] {
                let bar = |x0: f32, y0: f32, x1: f32, y1: f32| {
                    p.rect_filled(Rect::from_min_max(c + Vec2::new(x0, y0) * r, c + Vec2::new(x1, y1) * r).expand(g), 1.0, col);
                };
                bar(-1.0, 0.0, 1.0, 0.7);
                bar(-0.55, -0.6, 0.35, 0.05);
                bar(0.3, -0.45, 1.15, -0.2);
            }
        }
        ObjectiveKind::Bunker => {
            let shield = |r: f32| [(-0.85, -0.9), (0.85, -0.9), (0.85, 0.15), (0.0, 1.0), (-0.85, 0.15)].map(|(x, y)| c + Vec2::new(x, y) * r).to_vec();
            p.add(Shape::convex_polygon(shield(r + 1.9), dark, Stroke::NONE));
            p.add(Shape::convex_polygon(shield(r), col, Stroke::NONE));
            p.rect_filled(Rect::from_center_size(c - Vec2::new(0.0, r * 0.25), Vec2::new(r * 1.1, r * 0.3)), 0.0, dark);
        }
        // The two leaves of a lock gate, their point upstream, between the walls.
        ObjectiveKind::Lockhouse => {
            for (g, col) in [(1.6, dark), (0.0, col)] {
                for s in [-1.0f32, 1.0] {
                    p.rect_filled(Rect::from_center_size(c + Vec2::new(s * r * 0.84, 0.0), Vec2::new(r * 0.36, r * 1.9)).expand(g), 1.0, col);
                    p.line_segment([c + Vec2::new(s * r * 0.7, r * 0.45), c + Vec2::new(0.0, -r * 0.35)], Stroke::new(r * 0.36 + g * 2.0, col));
                }
            }
        }
        // Stacked bars.
        ObjectiveKind::Bank => {
            for (g, col) in [(1.6, dark), (0.0, col)] {
                for (x, y) in [(-0.52, 0.42), (0.52, 0.42), (0.0, -0.42)] {
                    let q = [(-0.32, -0.32), (0.32, -0.32), (0.47, 0.32), (-0.47, 0.32)].map(|(a, b): (f32, f32)| c + Vec2::new((x + a) * r + g * a.signum(), (y + b) * r + g * b.signum()));
                    p.add(Shape::convex_polygon(q.to_vec(), col, Stroke::NONE));
                }
            }
        }
    }
}
