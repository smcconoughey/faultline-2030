//! Reinforcement pads on screen: the clock beside each one, what the tooltip
//! says about the next landing, and the news. The rules are in the
//! simulation's `landpad.rs`.
use crate::theme::{self, hex, hexa};
use crate::{cat, Match, MsgKind};
use eframe::egui::{Align2, Color32, Painter, Pos2, Shape, Stroke, Vec2};
use faultline_core::landpad::{PadStatus, EVERY};
use faultline_core::{Command, GameEvent, Objective, ObjectiveKind, SQUAD, TICKS_PER_SECOND};
use std::f32::consts::{PI, TAU};

const INBOUND: Color32 = hex(0x7fe0a0);
const PAUSED: Color32 = hex(0xff9a7a);

fn unit(id: &str) -> &'static str {
    cat::cat().unit(id).map_or("vehicle", |d| cat::s(d, "name"))
}
fn secs(ticks: u32) -> u32 {
    ticks.div_ceil(TICKS_PER_SECOND)
}

/// The clock of a pad held by our side; observers see them all.
fn status(m: &Match, o: &Objective) -> Option<PadStatus> {
    let g = m.game();
    g.pad_status(o.id).filter(|s| o.owner == Some(s.owner) && (m.spectate || g.players[s.owner].team == m.team()))
}

/// Tooltip lines: what lands here, and when.
pub fn rows(m: &Match, o: &Objective) -> Vec<(String, Color32)> {
    let g = m.game();
    if o.kind != ObjectiveKind::Pad || crate::sites::unseen(m, o) {
        return Vec::new();
    }
    if let Some(s) = status(m, o) {
        let t = secs(s.left);
        let name = unit(s.load);
        return vec![if s.paused {
            (format!("{name} on hold: enemies at the pad"), PAUSED)
        } else if s.inbound {
            (format!("{name} lands in {t} s, helicopter on its way"), INBOUND)
        } else {
            (format!("{name} lands in {t} s"), Color32::WHITE)
        }];
    }
    let (who, whom) = match o.owner {
        Some(p) => (p, "its holder"),
        None => (m.me, "you"),
    };
    let Some((_, load)) = g.pad_goods(who) else { return Vec::new() };
    vec![(format!("Flies in a {} for {whom} every {} s, free", unit(load), secs(EVERY)), Color32::WHITE)]
}

/// Too few of ours at a site that takes a squad: how many it wants.
fn too_few(m: &Match, p: &Painter, o: &Objective, at: Pos2) {
    let g = m.game();
    if m.spectate || !o.held_by_squad() || o.owner.is_some_and(|q| g.players[q].team == m.team()) {
        return;
    }
    let n = g.squad_at(o, m.team());
    if (1..SQUAD).contains(&n) {
        let t = theme::txt(&format!("{n} of {SQUAD} infantry needed to capture"), theme::font(theme::W::Bold, 12.0), PAUSED);
        theme::paint_shadowed(p, &t, at + Vec2::new(0.0, 6.0), Align2::CENTER_TOP);
    }
}

/// A small clock: the ring runs full as the landing comes closer.
pub fn clock(m: &Match, p: &Painter, o: &Objective, at: Pos2) {
    let Some(s) = status(m, o) else { return too_few(m, p, o, at) };
    let r = 13.0;
    let c = at + Vec2::new(0.0, r + 6.0);
    let col = if s.paused { PAUSED } else if s.inbound { INBOUND } else { Color32::WHITE };
    p.circle_filled(c, r + 3.0, hexa(0x080c11d8));
    p.circle_stroke(c, r, Stroke::new(3.0, hexa(0xffffff26)));
    let k = 1.0 - s.left as f32 / s.span.max(1) as f32;
    let n = (k * 40.0).ceil() as usize;
    if n > 0 {
        let arc = (0..=n).map(|i| {
            let a = (i as f32 / 40.0).min(k) * TAU - PI / 2.0;
            c + Vec2::new(a.cos(), a.sin()) * r
        });
        p.add(Shape::line(arc.collect(), Stroke::new(3.0, col)));
    }
    if s.paused {
        for x in [-2.6, 2.6] {
            p.line_segment([c + Vec2::new(x, -4.0), c + Vec2::new(x, 4.0)], Stroke::new(2.6, col));
        }
    } else {
        theme::txt(&secs(s.left).to_string(), theme::font(theme::W::Bold, 11.0), col).paint(p, c, Align2::CENTER_CENTER);
    }
}

/// The pad of ours that was clicked, for its rally flag and orders.
pub fn chosen(m: &Match) -> Option<u32> {
    let id = m.world.site.filter(|_| m.sel.is_empty() && !m.spectate)?;
    m.game().objectives.get(id as usize).filter(|o| o.kind == ObjectiveKind::Pad && o.owner == Some(m.me)).map(|o| o.id)
}

/// Right click with a pad chosen: its vehicles drive there from now on.
pub fn send_to(m: &mut Match, x: i32, z: i32) {
    if let Some(pad) = chosen(m) {
        m.submit(Command::RallyPad { pad, x, z });
        m.ping(x, z, theme::sig(0x66ff99));
    }
}

pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let mine = |m: &Match, o: usize| o == m.me && !m.spectate;
    match ev {
        GameEvent::LiftLanded { owner, unit_id, at, .. } if mine(m, *owner) => {
            m.msg(&format!("{} landed at your reinforcement pad.", unit(unit_id)), MsgKind::Good, None);
            m.alert_ping(at.0, at.1, hex(0x7fe0a0));
        }
        GameEvent::LiftLost { owner, unit_id, at, .. } if mine(m, *owner) => {
            m.msg(&format!("Transport shot down. The {} it carried is lost.", unit(unit_id)), MsgKind::Warn, None);
            m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            crate::audio::play(crate::audio::Sfx::Alert);
        }
        GameEvent::LiftTurned { owner, .. } if mine(m, *owner) => {
            m.msg("Pad lost. The transport on its way turned back.", MsgKind::Info, None);
        }
        _ => {}
    }
}
