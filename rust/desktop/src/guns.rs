//! What a player sees and does with a heavy battery: its reach on the
//! ground, what the crew is up to, the warning when an enemy's opens up on
//! you, and picking its target.
use crate::theme::{self, hexa};
use crate::{audio, Match, MsgKind};
use eframe::egui::{Color32, Painter, Pos2, Stroke};
use faultline_core::battery::{BARRELS, DEAD, GAP, REACH, RELOAD, SPLASH};
use faultline_core::{airborne, BatteryState, Command, EntityId, Objective, TICKS_PER_SECOND};

/// Rings are drawn this finely.
const N: usize = 96;

/// "Reach 30 to 100 m · 3 shells every 24 s".
pub fn terms() -> String {
    let cycle = (u32::from(RELOAD) + u32::from(GAP) * u32::from(BARRELS - 1)) / TICKS_PER_SECOND;
    format!("Reach {} to {} m · {BARRELS} shells every {cycle} s", DEAD / 1000, REACH / 1000)
}

/// Its reach and the dead ground close in, while someone looks at it or it
/// is being taken. `at` turns ground (x, z) into a screen point.
pub fn rings(m: &Match, p: &Painter, shown: Option<u32>, at: impl Fn(f32, f32) -> Option<Pos2>) {
    let g = m.game();
    for o in g.objectives.iter().filter(|o| o.guns.is_some()) {
        let taking = o.capture_ticks > 0 && o.capture_ticks < o.capture_ticks_required && (m.sees_all() || g.sees_point(m.team(), o.x, o.z));
        if shown != Some(o.id) && !taking {
            continue;
        }
        let col = match o.owner.filter(|_| !crate::sites::unseen(m, o)) {
            Some(q) if !m.spectate && g.players[q].team != m.team() => hexa(0xff8070b0),
            Some(_) => hexa(0xffffffb0),
            None => hexa(0xd8e0e890),
        };
        let ring = |r: &dyn Fn(i32, i32) -> f32| -> Vec<Option<Pos2>> {
            (0..N)
                .map(|i| {
                    let (s, c) = (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
                    let far = |k: f32| (o.x + (c * k * 1000.0) as i32, o.z + (s * k * 1000.0) as i32);
                    let (x, z) = far(REACH as f32 / 1000.0);
                    let (x, z) = far(r(x, z));
                    at(x as f32 / 1000.0, z as f32 / 1000.0)
                })
                .collect()
        };
        let outer = ring(&|x, z| g.battery_reach(o.x, o.z, x, z) as f32 / 1000.0);
        let inner = ring(&|_, _| DEAD as f32 / 1000.0);
        let line = |v: &[Option<Pos2>], i: usize, s: Stroke| {
            if let (Some(a), Some(b)) = (v[i], v[(i + 1) % N]) {
                p.line_segment([a, b], s);
            }
        };
        (0..N).for_each(|i| line(&outer, i, Stroke::new(3.2, hexa(0x00000070))));
        (0..N).for_each(|i| line(&outer, i, Stroke::new(1.6, col)));
        (0..N).step_by(2).for_each(|i| line(&inner, i, Stroke::new(1.2, theme::alpha(col, 0.55))));
    }
}

/// The lines under its name: what it does, and what it is doing.
pub fn rows(m: &Match, o: &Objective) -> Vec<(String, Color32)> {
    let g = m.game();
    let Some(gun) = o.guns.as_ref() else { return Vec::new() };
    let mut out = vec![(terms(), theme::hex(0xd8e0e8))];
    if crate::sites::unseen(m, o) {
        return out;
    }
    let ours = m.spectate || o.owner.is_some_and(|p| g.players[p].team == m.team());
    let left = |ticks: u64| ticks.div_ceil(u64::from(TICKS_PER_SECOND));
    let (warn, calm) = (theme::hex(0xffb0a0), theme::hex(0xa8c4a8));
    match g.battery_state(o.id) {
        Some(BatteryState::Hushed) => out.push((format!("Shut down for {} s", left(gun.hush_until.saturating_sub(g.tick))), warn)),
        Some(BatteryState::Contested) => out.push((if ours { "Silent: enemy infantry are storming it" } else { "Silent while it is being stormed" }.into(), warn)),
        Some(BatteryState::Firing) if ours => out.push(("Firing".into(), theme::GOLD)),
        Some(BatteryState::Laying) if ours => out.push((if gun.ready > 0 { format!("Loading, {} s", left(u64::from(gun.ready))) } else { "Turning to its target".into() }, theme::GOLD)),
        Some(BatteryState::Quiet) if ours => out.push(("No target in sight".into(), calm)),
        _ => {}
    }
    if o.owner == Some(m.me) && !m.spectate && m.world.site == Some(o.id) && m.sel.is_empty() {
        out.push((if gun.order.is_some() { "Your target. Right click the battery to let the crew choose" } else { "Right click a target inside the ring" }.into(), theme::DIM));
    }
    out
}

/// The battery whose target the player picks now: his own, clicked, with
/// nothing else selected.
pub fn chosen(m: &Match) -> Option<&Objective> {
    let o = m.world.site.and_then(|id| m.game().objectives.get(id as usize))?;
    (o.guns.is_some() && o.owner == Some(m.me) && !m.spectate && m.sel.is_empty()).then_some(o)
}

/// A right click with a battery chosen. False if none is.
pub fn order(m: &mut Match, x: f32, z: f32, target: Option<EntityId>) -> bool {
    let g = m.game();
    let Some(o) = chosen(m) else { return false };
    let (site, ox, oz) = (o.id, o.x, o.z);
    let (px, pz) = ((x * 1000.0) as i32, (z * 1000.0) as i32);
    if f64::from(ox - px).hypot(f64::from(oz - pz)) < f64::from(o.radius) {
        m.submit(Command::Shell { site, target: None, at: None });
        m.ping(ox, oz, Color32::WHITE);
        return true;
    }
    let foe = target.and_then(|id| g.entities.get(&id)).filter(|t| g.players[t.owner].team != m.team() && !airborne(t));
    let (tx, tz) = foe.map_or((px, pz), |t| (t.x, t.z));
    let foe = foe.map(|t| t.id);
    if !g.battery_covers(site, tx, tz) {
        let near = f64::from(ox - tx).hypot(f64::from(oz - tz)) < f64::from(DEAD);
        m.msg(if near { "Too close for the heavy battery." } else { "Out of the heavy battery's reach." }, MsgKind::Info, Some("battery-reach"));
        audio::play(audio::Sfx::Deny);
        return true;
    }
    let cmd = Command::Shell { site, target: foe, at: foe.is_none().then_some((tx, tz)) };
    if m.submit(cmd) {
        m.ping(tx, tz, theme::sig(0xff5544));
    }
    true
}

/// An enemy battery opens up on something of ours: said once, and again
/// only after a long while.
pub fn fired(m: &mut Match, site: u32, owner: usize, barrel: u8, to: (i32, i32)) {
    let g = m.game();
    if m.spectate || barrel != 0 || g.players.get(owner).is_none_or(|p| p.team == m.team()) {
        return;
    }
    let reach = i64::from(SPLASH + 6000).pow(2);
    let ours = g.entities.values().any(|e| e.owner == m.me && e.inside.is_none() && !airborne(e) && i64::from(e.x - to.0).pow(2) + i64::from(e.z - to.1).pow(2) < reach);
    let Some((x, z)) = g.objectives.get(site as usize).filter(|_| ours).map(|o| (o.x, o.z)) else { return };
    if m.msg_every(180, "An enemy heavy battery is firing at you.", MsgKind::Warn, &format!("battery{site}")) {
        m.alert_ping(x, z, theme::hex(0xff4030));
        audio::play(audio::Sfx::Alert);
    }
}
