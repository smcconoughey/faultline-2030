//! Repairs by mouse: which of the selected can do them, what lies under the
//! pointer, and what the button and the pointer say.
use crate::world::own_units;
use crate::{cat, theme, view3d, Match, MsgKind};
use eframe::egui::{Pos2, Rect, Vec2};
use faultline_core::sim::bridges::{bridge_work, INSTALMENT};
use faultline_core::{Command, Entity, EntityId, EntityKind, Game, Order};

/// Repairs are its trade: builders, engineers and recovery vehicles. Line
/// infantry only lends a hand at bridges.
fn trade(e: &Entity) -> bool {
    cat::role_of(e) == "builder" || mends(e) || cat::def_of(e).is_some_and(|d| d["eng"] == 1 || d["eng"] == true)
}

/// Mends buildings and vehicles by standing next to them.
fn mends(e: &Entity) -> bool {
    cat::def_of(e).is_some_and(|d| d["heal"]["tag"] == "veh")
}

/// Whether the player knows how this bridge is doing.
fn known(m: &Match, i: usize) -> bool {
    let g = m.game();
    let at = g.bridges[i].at;
    !g.fog || m.sees_all() || g.explored(m.team(), at.0, at.1)
}

/// The bridge under the pointer: its deck, standing or not, or the bar and
/// name over it. `ground` is what the pointer is on otherwise, for a fallen
/// one the water a long way behind.
pub fn under(m: &Match, camera: &view3d::Camera, p: Pos2, ground: Option<(f32, f32)>) -> Option<usize> {
    let g = m.game();
    let at = |(x, z): (f32, f32)| g.bridge_at(milli(x), milli(z));
    m.world
        .bridge_tags
        .iter()
        .find(|(_, r)| r.contains(p))
        .map(|(i, _)| *i)
        .or_else(|| {
            let (_, w) = m.world.map3d.as_ref()?;
            let mut tops: Vec<f32> = w.decks.iter().map(|d| d.top).collect();
            tops.sort_unstable_by(|a, b| b.total_cmp(a));
            tops.dedup();
            tops.into_iter().find_map(|top| camera.pick(p, |_, _| top).filter(|&(x, z)| w.deck_top(x, z) == top).and_then(at))
        })
        .or_else(|| ground.and_then(at))
}

fn milli(v: f32) -> i32 {
    (v * 1000.0).round() as i32
}

fn chosen(m: &Match) -> Vec<&Entity> {
    own_units(m).iter().filter_map(|id| m.game().entities.get(id)).collect()
}

fn ids<'a>(units: impl Iterator<Item = &'a &'a Entity>) -> Vec<EntityId> {
    units.map(|e| e.id).collect()
}

/// Whether a right click with these selected means work on the bridge. One
/// that still stands is mostly crossed, so only those whose trade it is and
/// nobody else.
fn meant(g: &Game, i: usize, units: &[&Entity]) -> bool {
    let b = &g.bridges[i];
    if b.down {
        units.iter().any(|e| bridge_work(e).is_some())
    } else {
        b.needs_work() && !units.is_empty() && units.iter().all(|e| trade(e) && bridge_work(e).is_some())
    }
}

/// Whether a right click here, with `target` under the pointer, is for the bridge.
pub fn wanted(m: &Match, i: usize, target: Option<EntityId>) -> bool {
    let g = m.game();
    let units = chosen(m);
    let other = target.is_some_and(|id| {
        g.entities.get(&id).is_none_or(|t| g.players[t.owner].team != m.team() || units.iter().any(|u| g.can_enter(u, t)))
    });
    !other && meant(g, i, &units)
}

/// Right click on a bridge, `x`, `z` in milli-units: those who can go and
/// work on it, the rest go along.
pub fn right_click(m: &mut Match, i: usize, x: i32, z: i32) {
    let units = chosen(m);
    let crew = ids(units.iter().filter(|e| bridge_work(e).is_some()));
    let rest = ids(units.iter().filter(|e| bridge_work(e).is_none()));
    send(m, i, crew);
    if !rest.is_empty() {
        m.submit(Command::Move { ids: rest, x, z });
    }
}

/// Whether a right click on this building sends builders to work on it.
pub fn mendable(m: &Match, t: &Entity) -> bool {
    t.owner == m.me
        && t.kind == EntityKind::Building
        && (t.construction.is_some() || t.hp < t.spec.hp)
        && chosen(m).iter().any(|e| cat::role_of(e) == "builder")
}

/// Builders to a building of ours; soldiers among them get in if they fit.
pub fn mend(m: &mut Match, building: EntityId) {
    let g = m.game();
    let Some(t) = g.entities.get(&building) else { return };
    let (x, z) = (t.x, t.z);
    let (builders, others): (Vec<&Entity>, Vec<&Entity>) = chosen(m).into_iter().partition(|e| cat::role_of(e) == "builder");
    let (builders, fits) = (ids(builders.iter()), ids(others.iter().filter(|e| g.can_enter(e, t))));
    m.submit(Command::Work { builders, building });
    if !fits.is_empty() {
        m.submit(Command::Enter { ids: fits, target: building });
    }
    m.ping(x, z, theme::hex(0x6fc3ff));
}

fn send(m: &mut Match, i: usize, crew: Vec<EntityId>) {
    let (x, z) = m.game().bridges[i].at;
    m.submit(Command::Bridge { ids: crew, bridge: i as u32, repair: true });
    m.ping(x, z, theme::hex(0x6fc3ff));
}

/// The Repair button, then a click: on a bridge, a damaged building, or a
/// vehicle for those who mend them. True once somebody is on the way.
pub fn click(m: &mut Match, target: Option<EntityId>) -> bool {
    let g = m.game();
    let units = chosen(m);
    let deny = |m: &mut Match, why: &str| {
        m.msg(why, MsgKind::Warn, Some("repair"));
        crate::audio::play(crate::audio::Sfx::Deny);
        false
    };
    let hurt = target.and_then(|id| g.entities.get(&id)).filter(|t| g.players[t.owner].team == m.team() && (t.hp < t.spec.hp || t.construction.is_some()));
    if let Some(t) = hurt {
        let (id, x, z) = (t.id, t.x, t.z);
        let building = t.kind == EntityKind::Building;
        let hands = building && t.owner == m.me;
        let builders = ids(units.iter().filter(|e| hands && cat::role_of(e) == "builder"));
        let by = ids(units.iter().filter(|e| e.id != id && mends(e) && t.construction.is_none() && !builders.contains(&e.id)));
        if builders.is_empty() && by.is_empty() {
            return deny(m, if building { "Only builders, engineers and recovery vehicles repair buildings." } else { "Only engineers and recovery vehicles repair vehicles." });
        }
        if !builders.is_empty() {
            m.submit(Command::Work { builders, building: id });
        }
        if !by.is_empty() {
            m.submit(Command::Move { ids: by, x, z });
        }
        m.ping(x, z, theme::hex(0x6fc3ff));
        return true;
    }
    match m.world.bridge {
        Some(i) if g.bridges[i].needs_work() => {
            let crew = ids(units.iter().filter(|e| bridge_work(e).is_some()));
            if crew.is_empty() {
                return deny(m, "Nobody selected can repair a bridge.");
            }
            send(m, i, crew);
            true
        }
        Some(_) => deny(m, "That bridge is in one piece."),
        None => deny(m, "Nothing to repair there: choose a damaged building or bridge."),
    }
}

/// Whether the panel of these units has the button: always for those whose
/// trade it is, for the others while a bridge is down.
pub fn offered(m: &Match, units: &[&Entity]) -> bool {
    let down = || m.game().bridges.iter().enumerate().any(|(i, b)| b.down && known(m, i));
    units.iter().any(|e| e.kind == EntityKind::Unit && trade(e)) || units.iter().any(|e| bridge_work(e).is_some()) && down()
}

/// What the pointer says over a damaged building of ours, or a bridge that
/// somebody selected could work on.
pub fn hint(m: &Match) -> Option<String> {
    let g = m.game();
    if let Some(t) = m.world.hover.and_then(|id| g.entities.get(&id)) {
        return (mendable(m, t) && t.construction.is_none()).then(|| "Right click: repair".into());
    }
    let i = m.world.bridge.filter(|&i| known(m, i))?;
    let b = &g.bridges[i];
    let units = chosen(m);
    let armed = m.mode == Some(crate::Mode::Repair);
    if !b.needs_work() || !(armed || meant(g, i, &units)) || !units.iter().any(|e| bridge_work(e).is_some()) {
        return None;
    }
    let what = if b.down { "Rebuild bridge" } else { "Repair bridge" };
    Some(match b.bill() {
        0 => what.to_owned(),
        n => format!("{what} · ${n}"),
    })
}

/// Say so when a bridge crew stands idle for want of money, once per job.
pub fn watch(m: &mut Match) {
    let g = m.src.game();
    m.world.unpaid.retain(|&b| g.bridges.get(b as usize).is_some_and(|b| b.needs_work()));
    if m.spectate || g.players[m.me].credits >= INSTALMENT {
        return;
    }
    let waits = |e: &Entity| match e.order {
        Order::Bridge { bridge, repair: true } if e.owner == m.me && e.tac.clear_at.is_some() && e.tac.clear_go.is_none() => Some(bridge),
        _ => None,
    };
    if let Some(b) = g.entities.values().filter_map(waits).find(|b| !m.world.unpaid.contains(b)) {
        let at = g.bridges[b as usize].at;
        m.world.unpaid.push(b);
        m.msg_from(at, "Bridge repair waits for money.", MsgKind::Warn);
    }
}

/// Where a bridge's bar and name are on the screen, a little larger so they
/// are easy to hit.
pub fn tag(bar: Rect) -> Rect {
    Rect::from_min_max(bar.min - Vec2::new(4.0, 18.0), bar.max + Vec2::splat(4.0))
}
