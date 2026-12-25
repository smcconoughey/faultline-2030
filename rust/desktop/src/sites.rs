//! The sites infantry can capture: what each is worth, and the mark it has on
//! the small maps.
use crate::theme::{self, hexa};
use crate::{cat, Match};
use eframe::egui::{self, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use faultline_core::{Objective, ObjectiveKind};
use std::f32::consts::{PI, TAU};

/// Best paid first.
pub const KINDS: [ObjectiveKind; 7] = [
    ObjectiveKind::Refinery,
    ObjectiveKind::Port,
    ObjectiveKind::Derrick,
    ObjectiveKind::Depot,
    ObjectiveKind::Landmark,
    ObjectiveKind::HeavyGun,
    ObjectiveKind::Pad,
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
        ObjectiveKind::Derrick | ObjectiveKind::Depot => 1,
        ObjectiveKind::Port | ObjectiveKind::HeavyGun | ObjectiveKind::Pad => 2,
        ObjectiveKind::Refinery => 3,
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
    terms(o.kind, if up { pay(o.kind) * 7 / 5 } else { pay(o.kind) })
}
fn terms(k: ObjectiveKind, pay: i64) -> String {
    let pts = points(k);
    let pts = format!("{pts} point{}", if pts == 1 { "" } else { "s" });
    match pay {
        0 => format!("No money · {pts}"),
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
        ObjectiveKind::Refinery => 6.5,
        ObjectiveKind::Port | ObjectiveKind::Landmark | ObjectiveKind::HeavyGun | ObjectiveKind::Pad => 6.0,
        ObjectiveKind::Derrick => 4.6,
        ObjectiveKind::Depot => 4.0,
    }
}

/// Drop for oil, anchor for a port, star for a landmark, chip for a campus.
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
        ObjectiveKind::Depot => {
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
    }
}
