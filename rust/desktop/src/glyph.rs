//! Class badges: from high up a tank, a rocket truck and a medic are a few
//! pixels each, so units wear a small sign in their side's colour. The
//! badge's shape tells the domain (round for infantry, square for vehicles,
//! a wedge for aircraft, a hull for ships), the pictogram the job.
use eframe::egui::{epaint::PathShape, pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Domain {
    Foot,
    Land,
    Air,
    Sea,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    Rifle,
    AntiTank,
    Sniper,
    Medic,
    Engineer,
    Special,
    Mortar,
    Tank,
    HeavyTank,
    Fighting,
    Carrier,
    Scout,
    Gun,
    Rockets,
    Missile,
    AirDefense,
    Jammer,
    Builder,
    Hauler,
    Command,
    Robot,
    Bomb,
    Heli,
    Lift,
    Jet,
    Heavy,
    Drone,
    Loiter,
    Sub,
}

pub type Sign = (Domain, Job);

pub fn of(def: &Value) -> Sign {
    let cls = crate::cat::s(def, "cls").to_lowercase();
    let tag = |t: &str| def["tags"].as_array().is_some_and(|a| a.iter().any(|v| v == t));
    let has = |w: &[&str]| w.iter().any(|w| cls.contains(w));
    let domain = if tag("naval") {
        Domain::Sea
    } else if tag("inf") {
        Domain::Foot
    } else if tag("air") {
        Domain::Air
    } else {
        Domain::Land
    };
    let job = match domain {
        Domain::Foot => {
            if has(&["anti-tank"]) {
                Job::AntiTank
            } else if has(&["marksman"]) {
                Job::Sniper
            } else if has(&["artillery"]) {
                Job::Mortar
            } else if has(&["builder"]) {
                Job::Builder
            } else if has(&["support"]) {
                if crate::cat::s(def, "id").contains("medic") { Job::Medic } else { Job::Engineer }
            } else if has(&["special", "infiltrator", "assault", "raid"]) {
                Job::Special
            } else if has(&["charge"]) {
                Job::Bomb
            } else {
                Job::Rifle
            }
        }
        Domain::Air => {
            if has(&["loitering", "kamikaze", "swarm", "long-range strike drone"]) {
                Job::Loiter
            } else if has(&["drone", "autonomous", "wingman"]) && !has(&["fighter"]) {
                Job::Drone
            } else if has(&["supply", "transport"]) {
                Job::Lift
            } else if has(&["helicopter"]) {
                Job::Heli
            } else if has(&["gunship"]) {
                Job::Heavy
            } else {
                Job::Jet
            }
        }
        Domain::Sea => {
            if has(&["submarine"]) {
                Job::Sub
            } else if has(&["air defense"]) {
                Job::AirDefense
            } else if has(&["landing", "transport", "supply", "cargo"]) {
                Job::Hauler
            } else if has(&["carrier", "assault ship"]) {
                Job::Jet
            } else if has(&["land-attack", "missile", "cruise"]) {
                Job::Missile
            } else if has(&["drone", "bomb", "suicide"]) {
                Job::Bomb
            } else {
                Job::Gun
            }
        }
        Domain::Land => {
            if has(&["builder"]) {
                Job::Builder
            } else if has(&["supply"]) {
                Job::Hauler
            } else if has(&["heavy tank"]) {
                Job::HeavyTank
            } else if has(&["tank"]) {
                Job::Tank
            } else if has(&["fighting"]) {
                Job::Fighting
            } else if has(&["personnel"]) {
                Job::Carrier
            } else if has(&["air defense", "counter-drone"]) {
                Job::AirDefense
            } else if has(&["howitzer", "self-propelled gun"]) {
                Job::Gun
            } else if has(&["ballistic", "missile", "super-large"]) {
                Job::Missile
            } else if has(&["rocket", "thermobaric"]) {
                Job::Rockets
            } else if has(&["electronic", "concealment"]) {
                Job::Jammer
            } else if has(&["command"]) {
                Job::Command
            } else if has(&["recovery"]) {
                Job::Engineer
            } else if has(&["robot", "drone"]) {
                Job::Robot
            } else if has(&["bomb"]) {
                Job::Bomb
            } else {
                Job::Scout
            }
        }
    };
    (domain, job)
}

fn backing(domain: Domain, c: Pos2, r: f32) -> Vec<Pos2> {
    let at = |x: f32, y: f32| c + vec2(x * r, y * r);
    match domain {
        Domain::Foot => (0..20)
            .map(|k| {
                let a = k as f32 / 20.0 * std::f32::consts::TAU;
                at(a.cos() * 0.98, a.sin() * 0.98)
            })
            .collect(),
        Domain::Land => [(-1.0, -0.72), (-0.8, -0.92), (0.8, -0.92), (1.0, -0.72), (1.0, 0.72), (0.8, 0.92), (-0.8, 0.92), (-1.0, 0.72)].map(|(x, y)| at(x, y)).to_vec(),
        Domain::Air => [(0.0, -1.22), (1.14, 0.62), (0.86, 0.94), (-0.86, 0.94), (-1.14, 0.62)].map(|(x, y)| at(x, y)).to_vec(),
        Domain::Sea => [(-1.24, -0.72), (1.24, -0.72), (0.84, 0.74), (0.5, 0.95), (-0.5, 0.95), (-0.84, 0.74)].map(|(x, y)| at(x, y)).to_vec(),
    }
}

/// Draw `sign` centred on `c`, `r` pixels to its edge; `n` units behind it.
pub fn badge(p: &Painter, c: Pos2, r: f32, sign: Sign, side: Color32, n: usize, k: f32) {
    let fade = |c: Color32| c.gamma_multiply(k);
    let edge = backing(sign.0, c, r);
    let base = Color32::from_rgb((side.r() as f32 * 0.78) as u8, (side.g() as f32 * 0.78) as u8, (side.b() as f32 * 0.78) as u8);
    p.add(PathShape::closed_line(edge.clone(), Stroke::new(r * 0.42, fade(Color32::from_black_alpha(190)))));
    p.add(Shape::convex_polygon(edge.clone(), fade(base), Stroke::new(r * 0.13, fade(Color32::from_white_alpha(225)))));
    // Dark signs on pale colours, white on the rest.
    let light = 0.3 * side.r() as f32 + 0.59 * side.g() as f32 + 0.11 * side.b() as f32;
    let ink = fade(if light > 168.0 { Color32::from_rgb(12, 14, 18) } else { Color32::WHITE });
    let c = c + vec2(0.0, if sign.0 == Domain::Air { r * 0.16 } else { 0.0 });
    let s = r * if sign.0 == Domain::Air { 0.74 } else { 0.86 };
    pictogram(p, c, s, sign.1, ink);
    if n > 1 {
        let t = crate::theme::txt(&format!("{n}"), crate::theme::font(crate::theme::W::Bold, (r * 0.95).max(9.0)), fade(Color32::WHITE));
        let at = c + vec2(r * 1.2, r * 0.75);
        p.circle_filled(at, r * 0.62, fade(Color32::from_black_alpha(215)));
        t.paint(p, at, eframe::egui::Align2::CENTER_CENTER);
    }
}

fn pictogram(p: &Painter, c: Pos2, s: f32, job: Job, ink: Color32) {
    let at = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let line = |pts: &[(f32, f32)], w: f32| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), Stroke::new((w * s).max(1.0), ink)));
    };
    let fill = |pts: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(pts.iter().map(|&(x, y)| at(x, y)).collect(), ink, Stroke::NONE));
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(Rect::from_two_pos(at(x0, y0), at(x1, y1)), s * 0.08, ink);
    };
    let dot = |x: f32, y: f32, r: f32| {
        p.circle_filled(at(x, y), r * s, ink);
    };
    let ring = |x: f32, y: f32, r: f32, w: f32| {
        p.circle_stroke(at(x, y), r * s, Stroke::new((w * s).max(1.0), ink));
    };
    match job {
        Job::Rifle => {
            dot(0.0, -0.42, 0.2);
            fill(&[(-0.34, 0.6), (-0.26, -0.1), (0.26, -0.1), (0.34, 0.6)]);
        }
        Job::AntiTank => {
            line(&[(-0.5, 0.5), (0.3, -0.3)], 0.26);
            fill(&[(0.62, -0.62), (0.5, 0.0), (0.0, -0.5)]);
        }
        Job::Sniper => {
            ring(0.0, 0.0, 0.38, 0.12);
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                line(&[(x * 0.2, y * 0.2), (x * 0.68, y * 0.68)], 0.12);
            }
        }
        Job::Medic => {
            rect(-0.17, -0.58, 0.17, 0.58);
            rect(-0.58, -0.17, 0.58, 0.17);
        }
        Job::Engineer => {
            ring(0.0, 0.0, 0.3, 0.2);
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::FRAC_PI_3;
                line(&[(a.cos() * 0.36, a.sin() * 0.36), (a.cos() * 0.64, a.sin() * 0.64)], 0.2);
            }
        }
        Job::Special => {
            for (a, b) in [(0, 2), (2, 4), (4, 1), (1, 3), (3, 0)] {
                let q = |k: i32| {
                    let t = k as f32 / 5.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                    (t.cos() * 0.66, t.sin() * 0.66 + 0.04)
                };
                fill(&[q(a), q(b), (0.0, 0.04)]);
            }
        }
        Job::Mortar => {
            line(&[(-0.3, 0.45), (0.3, -0.5)], 0.24);
            line(&[(0.05, 0.0), (0.42, 0.5)], 0.13);
            line(&[(-0.6, 0.52), (0.6, 0.52)], 0.13);
        }
        Job::Tank | Job::HeavyTank => {
            let low = if job == Job::HeavyTank { 0.62 } else { 0.5 };
            rect(-0.7, 0.08, 0.7, low);
            rect(-0.34, -0.3, 0.3, 0.12);
            line(&[(0.2, -0.14), (0.86, -0.14)], 0.14);
            if job == Job::HeavyTank {
                rect(-0.2, -0.56, 0.12, -0.24);
            }
        }
        Job::Fighting => {
            fill(&[(-0.7, 0.42), (-0.7, -0.05), (0.4, -0.05), (0.74, 0.2), (0.74, 0.42)]);
            rect(-0.36, -0.34, 0.1, 0.0);
            line(&[(0.0, -0.22), (0.6, -0.4)], 0.1);
        }
        Job::Carrier => {
            fill(&[(-0.74, 0.18), (-0.6, -0.36), (0.42, -0.36), (0.76, 0.0), (0.76, 0.18)]);
            for x in [-0.5, 0.0, 0.5] {
                dot(x, 0.38, 0.17);
            }
        }
        Job::Scout => {
            fill(&[(-0.68, 0.16), (-0.68, -0.1), (-0.2, -0.14), (0.02, -0.46), (0.36, -0.46), (0.44, -0.1), (0.7, 0.0), (0.7, 0.16)]);
            dot(-0.38, 0.3, 0.2);
            dot(0.4, 0.3, 0.2);
        }
        Job::Gun => {
            line(&[(-0.2, 0.1), (0.68, -0.6)], 0.2);
            rect(-0.68, 0.06, 0.32, 0.46);
        }
        Job::Rockets => {
            for x in [-0.42, 0.0, 0.42] {
                line(&[(x - 0.2, 0.5), (x + 0.1, -0.2)], 0.2);
                fill(&[(x + 0.24, -0.58), (x + 0.22, -0.16), (x - 0.04, -0.26)]);
            }
        }
        Job::Missile => {
            rect(-0.15, -0.36, 0.15, 0.46);
            fill(&[(0.0, -0.8), (0.17, -0.32), (-0.17, -0.32)]);
            fill(&[(-0.12, 0.2), (-0.12, 0.62), (-0.44, 0.62)]);
            fill(&[(0.12, 0.2), (0.44, 0.62), (0.12, 0.62)]);
        }
        Job::AirDefense => {
            line(&[(-0.6, 0.02), (0.0, -0.58), (0.6, 0.02)], 0.2);
            line(&[(-0.6, 0.5), (0.0, -0.1), (0.6, 0.5)], 0.2);
        }
        Job::Jammer => {
            dot(0.0, 0.38, 0.17);
            for r in [0.42, 0.78] {
                let pts: Vec<(f32, f32)> = (0..9)
                    .map(|k| {
                        let a = -2.36 + k as f32 / 8.0 * 1.58;
                        (a.cos() * r, a.sin() * r + 0.38)
                    })
                    .collect();
                line(&pts, 0.15);
            }
        }
        Job::Builder => {
            line(&[(-0.42, 0.56), (0.18, -0.12)], 0.2);
            line(&[(-0.24, -0.38), (0.5, 0.3)], 0.32);
        }
        Job::Hauler => {
            p.rect_stroke(Rect::from_two_pos(at(-0.5, -0.46), at(0.5, 0.5)), s * 0.05, Stroke::new((s * 0.15).max(1.0), ink), eframe::egui::StrokeKind::Middle);
            line(&[(-0.5, -0.08), (0.5, -0.08)], 0.12);
            line(&[(0.0, -0.46), (0.0, -0.08)], 0.16);
        }
        Job::Command => {
            line(&[(-0.4, 0.62), (-0.4, -0.6)], 0.14);
            fill(&[(-0.4, -0.62), (0.56, -0.34), (-0.4, 0.0)]);
        }
        Job::Robot => {
            rect(-0.48, -0.24, 0.48, 0.42);
            line(&[(0.0, -0.24), (0.0, -0.6)], 0.12);
            dot(0.0, -0.6, 0.13);
        }
        Job::Bomb => {
            dot(-0.06, 0.16, 0.44);
            line(&[(0.18, -0.2), (0.36, -0.5), (0.6, -0.54)], 0.14);
        }
        Job::Heli => {
            line(&[(-0.72, -0.42), (0.6, -0.42)], 0.13);
            line(&[(-0.06, -0.42), (-0.06, -0.1)], 0.12);
            fill(&[(-0.5, 0.06), (-0.26, -0.18), (0.12, -0.18), (0.26, 0.1), (0.0, 0.38), (-0.36, 0.38)]);
            line(&[(0.1, 0.0), (0.78, -0.08)], 0.14);
        }
        Job::Lift => {
            line(&[(0.0, -0.7), (0.0, 0.62)], 0.24);
            line(&[(-0.78, -0.12), (0.78, -0.12)], 0.22);
            line(&[(-0.34, 0.52), (0.34, 0.52)], 0.16);
        }
        Job::Jet => {
            fill(&[(0.0, -0.8), (0.17, 0.5), (-0.17, 0.5)]);
            fill(&[(0.0, -0.22), (0.72, 0.4), (0.0, 0.28)]);
            fill(&[(0.0, -0.22), (0.0, 0.28), (-0.72, 0.4)]);
            fill(&[(0.0, 0.3), (0.34, 0.66), (-0.34, 0.66)]);
        }
        Job::Heavy => {
            line(&[(0.0, -0.66), (0.0, 0.6)], 0.24);
            line(&[(-0.8, -0.1), (0.8, -0.1)], 0.2);
            for x in [-0.56, -0.28, 0.28, 0.56] {
                dot(x, -0.24, 0.1);
            }
        }
        Job::Drone => {
            line(&[(-0.82, -0.06), (0.0, -0.14), (0.82, -0.06)], 0.13);
            line(&[(0.0, -0.56), (0.0, 0.42)], 0.16);
            line(&[(-0.28, 0.6), (0.0, 0.36), (0.28, 0.6)], 0.12);
        }
        Job::Loiter => fill(&[(0.0, -0.74), (0.6, 0.44), (0.0, 0.2), (-0.6, 0.44)]),
        Job::Sub => {
            p.add(Shape::ellipse_filled(at(0.0, 0.18), Vec2::new(0.84, 0.26) * s, ink));
            rect(-0.18, -0.32, 0.16, 0.12);
        }
    }
}
