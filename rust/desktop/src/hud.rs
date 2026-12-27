//! In-match HUD, drawn to match `#hud` in the browser game: the top bar,
//! messages, quick-select row, the bottom command bar (minimap, selection
//! panel, 6x2 command console, power tiles) and the tooltip.

use crate::keys::{self, Action, Press};
use crate::skin::{self, Lay, Skin};
use crate::theme::{self, font, hex, hexa, txt, W};
use crate::{art::Art, cat, sites, world, Match, Mode, MsgKind, Overlay};
use eframe::egui::{self, pos2, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use faultline_core::sim::autoload;
use faultline_core::{Command, Entity, EntityId, EntityKind, GameEvent};
use std::time::Instant;

#[derive(Default)]
pub struct HudState {
    /// Asked about closing in the middle of play: staying goes back there.
    pub closing: bool,
    pub shown_cash: f32,
    pub score_shown: u32,
    /// Power tiles that just became ready (flash once).
    pub ready: Vec<(String, bool, Option<Instant>)>,
    pub last_group: Option<(usize, Instant)>,
    pub idle_i: usize,
    /// Button pressed this frame (flash), by index.
    pub flash: Option<(usize, Instant)>,
    pub sel_sig: String,
    pub sel_at: Option<Instant>,
    mini_fog: Option<(u64, egui::TextureHandle)>,
    pub score: u32,
    pub anns: Vec<(String, String, &'static str, Instant)>,
    /// The nation's opening line was announced.
    pub opening_said: bool,
    /// Where the panels were drawn: the battlefield does not react there.
    pub panels: Vec<Rect>,
    /// First click on the headquarters' Sell button.
    sell_asked: Option<(EntityId, Instant)>,
    /// What had been earned at each of the last sixty seconds of play.
    income: Vec<(u64, i64)>,
    /// The nation's console, fitted to the screen, how far its tray and card
    /// have sunk, and whether it was folded away by hand.
    pub skin: Option<std::sync::Arc<Skin>>,
    pub low: Vec2,
    pub folded: bool,
    /// Charges set and not yet gone off, yours and those on what is yours.
    pub charges: Vec<crate::ops::Charge>,
}

/// The console and where its parts stand this frame.
type Rig<'a> = Option<(&'a Skin, &'a Lay)>;

#[derive(Clone, Default)]
pub struct Tip {
    pub title: String,
    pub cls: String,
    pub desc: String,
    pub cost: Option<i32>,
    pub stats: String,
    pub req: String,
}

#[derive(Clone)]
pub enum Act {
    Cmd(Command),
    /// Train `n` (shift-click trains five).
    Train(EntityId, String),
    Mode(Mode),
    Stop,
    Haul,
    UnloadAll,
    /// Show a building's unit-upgrade page, or go back (None).
    None,
}

#[derive(Clone)]
pub struct Btn {
    pub pic: Option<String>,
    pub icon: Option<&'static str>,
    pub label: String,
    pub sub: Option<String>,
    pub cost: Option<i32>,
    /// What it takes of the map's material, and whether that much is there.
    pub ore: Option<(faultline_core::sim::Material, i32, bool)>,
    pub key: Option<String>,
    pub off: bool,
    pub on: bool,
    pub queued: u32,
    pub progress: f32,
    /// Only this general has it.
    pub own: bool,
    pub tip: Tip,
    pub act: Act,
    pub alt: Option<Act>,
}
impl Btn {
    fn pic(pic: String, label: &str, cost: i32, tip: Tip, act: Act) -> Self {
        Self {
            pic: Some(pic),
            icon: None,
            label: label.into(),
            sub: None,
            cost: Some(cost),
            ore: None,
            key: None,
            off: false,
            on: false,
            queued: 0,
            progress: 0.0,
            own: false,
            tip,
            act,
            alt: None,
        }
    }
    fn txt(icon: &'static str, label: &str, tip: Tip, act: Act) -> Self {
        Self {
            pic: None,
            icon: Some(icon),
            label: label.into(),
            sub: None,
            cost: None,
            ore: None,
            key: None,
            off: false,
            on: false,
            queued: 0,
            progress: 0.0,
            own: false,
            tip,
            act,
            alt: None,
        }
    }
}

fn repair_button(m: &Match, own: &[&Entity]) -> Btn {
    let tip = Tip {
        title: "Repair".into(),
        cls: "Then click a bridge or a building".into(),
        desc: format!(
            "Sends those who can to a damaged building or bridge. A fallen bridge costs ${} to rebuild. A right click on it does the same.",
            faultline_core::sim::bridges::REBUILD_COST
        ),
        ..Default::default()
    };
    let mut b = Btn::txt("kit", "Repair", tip, Act::Mode(Mode::Repair));
    b.on = m.mode == Some(Mode::Repair) || (m.mode.is_none() && own.iter().any(|e| matches!(e.order, faultline_core::Order::Bridge { repair: true, .. })));
    b
}

/// Recruit, Disguise, Spot and Sabotage for the units that have them.
fn covert_buttons(m: &Match, g: &faultline_core::Game, me: usize, units: &[&Entity], out: &mut Vec<Btn>) {
    use faultline_core::{covert, Command, Role};
    let fk = g.players[me].faction.key();
    let Some(n) = covert::nation(fk) else { return };
    let tick = g.tick;
    let secs_left = |at: u64| (at.saturating_sub(tick)).div_ceil(u64::from(faultline_core::TICKS_PER_SECOND));
    let agent = cat::s(n, "agent").to_owned();
    let has = |e: &&&Entity, f: fn(&str, &str) -> bool| e.catalog_id.as_deref().is_some_and(|c| f(fk, c));
    let recruiters: Vec<&&Entity> = units.iter().filter(|e| has(e, covert::recruits)).collect();
    if !recruiters.is_empty() {
        let (have, cap) = (g.agents_of(me), covert::agent_cap());
        let wait = recruiters.iter().map(|e| e.tac.covert.recruit_ready).min().unwrap_or(0);
        let role = if covert::role_of(fk) == Some(Role::Lookout) { "lookout" } else { "saboteur" };
        let mut b = Btn::txt(
            "recruit",
            "Recruit",
            Tip {
                title: "Recruit a civilian".into(),
                cls: format!("{agent} · {have} / {cap} agents{}", if wait > tick { format!(" · ready in {} s", secs_left(wait)) } else { String::new() }),
                desc: format!(
                    "Walk up to a civilian and talk them round (5 s). They become a {agent}, a {role} for your side. Asleep, an agent looks like any civilian and no sensor, radar or scout can find it; it is only exposed while it acts. {} Right-click a civilian to do the same.",
                    cat::s(n, "why")
                ),
                ..Default::default()
            },
            Act::Mode(Mode::Recruit),
        );
        b.on = m.mode == Some(Mode::Recruit) || (m.mode.is_none() && recruiters.iter().any(|e| e.tac.covert.recruit.is_some()));
        b.off = have >= cap || wait > tick;
        out.push(b);
    }
    let disguisers: Vec<EntityId> = units.iter().filter(|e| has(e, covert::disguises)).map(|e| e.id).collect();
    if !disguisers.is_empty() {
        let all_on = units.iter().filter(|e| disguisers.contains(&e.id)).all(|e| e.tac.covert.disguised);
        let mut b = Btn::txt(
            "disguise",
            if all_on { "Drop disguise" } else { "Disguise" },
            Tip {
                title: if all_on { "Drop the disguise".into() } else { "Pass as civilians".into() },
                cls: "Covert".into(),
                desc: "Civilian clothes, weapons hidden. Enemies see civilians: no sensor, radar or scout can pick them out, though an enemy soldier within 6 m sees through it. They hold fire and walk at a civilian pace; an attack order or a shot drops the disguise.".into(),
                ..Default::default()
            },
            Act::Cmd(Command::Disguise { ids: disguisers, on: !all_on }),
        );
        b.on = all_on;
        out.push(b);
    }
    let agents = |r: Role| -> Vec<&&Entity> { units.iter().filter(|e| e.tac.covert.agent == Some(r)).collect() };
    let lookouts = agents(Role::Lookout);
    if !lookouts.is_empty() {
        let ready = lookouts.iter().map(|e| e.tac.covert.ready_at).min().unwrap_or(0);
        let mut b = Btn::txt(
            "spot",
            "Spot",
            Tip {
                title: "Spot".into(),
                cls: format!("{agent}{}", if ready > tick { format!(" · ready in {} s", secs_left(ready)) } else { String::new() }),
                desc: format!(
                    "For {} s the lookout sees {} m around and reveals hidden enemies there{}. While spotting and for a few seconds after, the lookout is exposed and can be shot.",
                    cat::n(n, "spot_secs"),
                    cat::n(n, "spot_r"),
                    if n["paint"] == true { ", marking them for precision fires" } else { "" }
                ),
                ..Default::default()
            },
            Act::Cmd(Command::Spot { ids: lookouts.iter().map(|e| e.id).collect() }),
        );
        b.on = lookouts.iter().any(|e| e.tac.covert.spot_until > tick);
        b.off = ready > tick;
        out.push(b);
    }
    let saboteurs = agents(Role::Saboteur);
    if !saboteurs.is_empty() {
        let ready = saboteurs.iter().map(|e| e.tac.covert.ready_at).min().unwrap_or(0);
        let mut b = Btn::txt(
            "sabotage",
            "Sabotage",
            Tip {
                title: "Sabotage".into(),
                cls: format!("{agent}{}", if ready > tick { format!(" · ready in {} s", secs_left(ready)) } else { String::new() }),
                desc: format!(
                    "Walk up to an enemy building or vehicle, still looking like a civilian, and plant a charge ({} s). It takes {}% of the target's health and knocks it offline for {} s. Exposed while planting and for a few seconds after. Right-click an enemy to do the same.",
                    cat::n(n, "plant_secs"),
                    (cat::n(n, "charge") * 100.0).round(),
                    cat::n(n, "offline")
                ),
                ..Default::default()
            },
            Act::Mode(Mode::Sabotage),
        );
        b.on = m.mode == Some(Mode::Sabotage) || saboteurs.iter().any(|e| e.tac.covert.sabotage.is_some());
        b.off = ready > tick;
        out.push(b);
    }
}

/// The colour of your own side, as your units wear it: whatever is yours on
/// the panels. A nation has none of its own, or China reads as the red enemy.
pub fn acc(m: &Match) -> Color32 {
    if m.spectate { theme::TX } else { theme::lifted(crate::world::player_color(m, m.me)) }
}

/* ---------- events -> messages ---------- */

pub fn on_event(m: &mut Match, ev: GameEvent) {
    crate::career::observe(m, &ev);
    let me = m.me;
    let spec = m.spectate;
    let mine = |o: usize| o == me && !spec;
    match ev {
        GameEvent::Promoted { owner, vet, catalog_id, kills, .. } => {
            if mine(owner) {
                let name = catalog_id.as_deref().and_then(|c| cat::cat().unit(c)).map_or("Unit", |d| cat::s(d, "name")).to_owned();
                let rank = faultline_core::RANKS[usize::from(vet.min(3))].0;
                // The first rank shows on the unit itself.
                if vet >= 2 {
                    m.hud.anns.push((format!("{rank} {name}"), format!("Promoted after {kills} kills"), "hero", std::time::Instant::now()));
                }
                m.promos.push(vet);
            }
        }
        GameEvent::Fallen { owner, vet, name, kills, .. } => {
            if mine(owner) {
                let rank = faultline_core::RANKS[usize::from(vet.min(3))].0;
                // In place of the plain "Lost:" just put up for it.
                m.tally(true, &name, -1);
                if vet >= 3 {
                    m.hud.anns.push((format!("{rank} {name} lost"), format!("After {kills} kills"), "bad", std::time::Instant::now()));
                } else {
                    m.msg(&format!("{rank} {name} lost after {kills} kills."), MsgKind::Warn, None);
                }
            }
        }
        GameEvent::Revived { owner, .. } => {
            if mine(owner) {
                m.msg_every(30, "A medic saved a soldier.", MsgKind::Good, "rev");
            }
        }
        GameEvent::Returned { owner, id, was, unit_id, .. } => {
            if mine(owner) {
                // Back in the control groups it was in.
                for g in m.groups.iter_mut().filter(|g| g.contains(&was)) {
                    g.push(id);
                }
                let name = cat::cat().unit(&unit_id).map_or("Tank", |d| cat::s(d, "name"));
                m.msg_every(8, &format!("{name} back from the regiment."), MsgKind::Good, "regiment");
            }
        }
        GameEvent::Downed { .. } => {}
        GameEvent::Converted { agent, role, at, .. } => {
            let g = m.game();
            let owner = g.entities.get(&agent).map(|e| e.owner);
            if owner.is_some_and(mine) {
                let fk = g.players[me].faction.key();
                let name = faultline_core::covert::nation(fk).map_or("Agent", |n| cat::s(n, "agent")).to_owned();
                let job = match role {
                    faultline_core::Role::Lookout => "a lookout. Use Spot to reveal enemies around them",
                    faultline_core::Role::Saboteur => "a saboteur. Send them at an enemy building or vehicle",
                };
                m.msg(&format!("{name} recruited: a civilian now works for you as {job}."), MsgKind::Good, Some("conv"));
                m.ping(at.0, at.1, theme::hex(0xe8d27a));
            }
        }
        GameEvent::Sabotaged { by, target, at } => {
            let g = m.game();
            let attacker = g.entities.get(&by).map(|e| e.owner);
            let victim = g.entities.get(&target).map(|e| e.owner);
            let my_team = g.players.get(me).map(|p| p.team);
            if attacker.is_some_and(mine) {
                m.msg("Saboteur: the charge went off. The target is knocked offline.", MsgKind::Good, Some("sabo"));
            } else if !spec && victim.is_some_and(|v| g.players.get(v).map(|p| p.team) == my_team) {
                m.msg("Sabotage! A charge went off inside your lines. Look for the saboteur among the civilians.", MsgKind::Warn, Some("sabo"));
                m.alert_ping(at.0, at.1, theme::sig(0xff6040));
            }
        }
        GameEvent::Uplinked { owner, victim, target, at, stun, stolen, .. } => {
            let name = m.game().entities.get(&target).and_then(cat::def_of).map_or("building", |d| cat::s(d, "name")).to_owned();
            let secs = stun / faultline_core::TICKS_PER_SECOND;
            let what = match (stun > 0, stolen > 0) {
                (true, true) => format!("{name} offline for {secs} s and ${stolen} drained"),
                (false, true) => format!("${stolen} drained from the {name}"),
                _ => format!("{name} offline for {secs} s"),
            };
            if mine(owner) {
                m.msg_every(30, &format!("Your spy balloon: {what}."), MsgKind::Good, "spyb");
            } else if mine(victim) && m.msg_every(60, &format!("Enemy spy balloon overhead: {what}. Shoot it down!"), MsgKind::Warn, "spyfoe") {
                crate::audio::play(crate::audio::Sfx::Alert);
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        GameEvent::Spotting { id, .. } => {
            if m.game().entities.get(&id).is_some_and(|e| mine(e.owner)) {
                m.msg_every(60, "Your lookout reveals the enemies nearby, and can be seen while watching.", MsgKind::Info, "spot");
            }
        }
        GameEvent::Upgraded { owner, old, new, catalog_id } => {
            for s in m.sel.iter_mut().filter(|s| **s == old) {
                *s = new;
            }
            if mine(owner) {
                let name = cat::cat().building(&catalog_id).map_or("Firebase", |d| cat::s(d, "name")).to_owned();
                m.msg(&format!("Upgraded to {name}."), MsgKind::Good, None);
            }
        }
        GameEvent::CounterBattery { team, .. } => {
            if !spec && m.game().players.get(me).is_some_and(|p| p.team == team) {
                m.msg_every(60, "Radar has located enemy artillery.", MsgKind::Info, "cbr");
            }
        }
        GameEvent::PointDefense { .. } | GameEvent::Microwave { .. } => {}
        GameEvent::DarkFactory { owner, building, on } => {
            if mine(owner) {
                let name = m.game().entities.get(&building).and_then(cat::def_of).map_or("Factory", |d| cat::s(d, "name")).to_owned();
                m.msg(&format!("{name}: {}.", if on { "robots only, no workers" } else { "workers are back" }), MsgKind::Info, None);
            }
        }
        GameEvent::Sold { id, owner, credits, .. } => {
            m.sold = Some(id);
            if mine(owner) {
                m.msg(&format!("Building sold for ${credits}."), MsgKind::Info, None);
            }
        }
        GameEvent::DoctrineChosen { owner, name, .. } => {
            if mine(owner) {
                m.msg(&format!("{name} in effect."), MsgKind::Good, None);
            }
        }
        GameEvent::KitFitted { owner, kit, .. } => {
            if mine(owner) {
                let name = cat::s(&cat::cat().raw()["kits"][kit.as_str()], "name").to_owned();
                m.msg(&format!("{name} fitted."), MsgKind::Good, Some("kit"));
            }
        }
        GameEvent::MineBlast { .. } | GameEvent::Crushed { .. } | GameEvent::Cleared { .. } | GameEvent::GroundCleared { .. } => {}
        GameEvent::DugIn { owner, stage, .. } => {
            if mine(owner) && stage == 1 {
                m.msg_every(60, "Your infantry dug a trench. It gets stronger while they stay.", MsgKind::Good, "dig");
            }
        }
        GameEvent::NoBandwidth { owner } => {
            if mine(owner) {
                if m.src.game().smart(owner) {
                    m.msg_every(120, "Too many robots for your network: the cheapest only defend. Build a Data Center.", MsgKind::Warn, "nobw");
                } else {
                    let names = &m.game().force(owner)["names"];
                    let more = ["relay", "cyber", "tech"].iter().find_map(|r| names[*r].as_str()).unwrap_or("command building").to_owned();
                    m.msg(&format!("Not enough bandwidth for another robot. A {more} adds more."), MsgKind::Warn, Some("nobw"));
                }
            }
        }
        GameEvent::MissionSet { .. } => {}
        GameEvent::Withdrawing { owner, .. } => {
            if mine(owner) {
                m.msg_every(20, "Your strike group is retreating: it was losing.", MsgKind::Warn, "withdraw");
            }
        }
        // The money rises from the spot where it landed.
        GameEvent::CargoInbound { .. } | GameEvent::Departed { .. } | GameEvent::CargoDropped { .. } => {}
        GameEvent::LiftInbound { .. } | GameEvent::LiftLanded { .. } | GameEvent::LiftLost { .. } | GameEvent::LiftTurned { .. } => crate::pads::on_event(m, &ev),
        GameEvent::Raid { .. } => crate::raids::on_event(m, &ev),
        GameEvent::Strain { owner, band } => {
            if mine(owner) {
                let depot = m.game().force(owner)["names"]["depot"].as_str().unwrap_or("Logistics Hub").to_owned();
                let cost = match band {
                    1 => "It costs extra cash",
                    2 => "It costs extra cash and factories build 25% slower",
                    _ => "It costs extra cash and factories build at half speed",
                };
                m.msg_every(30, &format!("Your army is too large for its supply. {cost}. Build another {depot}."), MsgKind::Warn, &format!("strain{band}"));
            }
        }
        GameEvent::FinalOffensive { pct } => {
            let now = Instant::now();
            match pct {
                0 => m.msg("Final offensive in one minute. From then on every building takes more damage and base defenses fire more slowly, more so with each minute.", MsgKind::Warn, None),
                p if i64::from(p) == faultline_core::FINALE_START => {
                    m.hud.anns.push(("Final offensive".into(), "Buildings no longer hold as they did".into(), "multi", now));
                    m.msg(&format!("The final offensive has begun. Buildings take {pct}% more damage and base defenses fire more slowly, more so with each minute. Yours too."), MsgKind::Warn, None);
                }
                _ => m.msg(&format!("Final offensive: buildings now take {pct}% more damage."), MsgKind::Warn, None),
            }
        }
        GameEvent::StrategicPoints { team, pct } => {
            let left = m.game().points_eta(team).map_or(String::new(), |s| format!(", about {} left at this rate", theme::clock(s as f64)));
            if team == m.team() && !spec {
                m.msg(&format!("Strategic points: {pct}% of the way to victory{left}."), MsgKind::Good, None);
            } else {
                let how = if m.msg_keys.iter().any(|k| k.0 == "vp") { "" } else { " A full meter ends the match. Put troops on their sites to stop it." };
                m.msg(&format!("The enemy is at {pct}% of a strategic victory{left}.{how}"), MsgKind::Warn, Some("vp"));
            }
        }
        GameEvent::CrateDropped { x, z, .. } => {
            let first = !m.msg_keys.iter().any(|k| k.0 == "drop");
            m.msg(if first { "Supply drop on its way. The first unit to reach the crate gets what is in it." } else { "Supply drop." }, MsgKind::Info, Some("drop"));
            m.alert_ping(x, z, theme::GOLD);
        }
        GameEvent::CrateOpened { owner, kind, x, z, amount, n, .. } => {
            use faultline_core::CrateKind;
            if mine(owner) {
                let s = if n == 1 { "" } else { "s" };
                let text = match kind {
                    CrateKind::Cash => format!("Supply crate: ${amount} in cash."),
                    CrateKind::Vet => format!("Supply crate: field promotion for {n} unit{s}."),
                    CrateKind::Repair => format!("Supply crate: {n} unit{s} repaired."),
                    CrateKind::Intel => "Supply crate: enemy headquarters located.".into(),
                    CrateKind::Reinforce if n > 0 => format!("Supply crate: {n} reinforcements report in."),
                    CrateKind::Reinforce => format!("Supply crate: ${amount} in cash."),
                    CrateKind::Overdrive => format!("Supply crate: ammunition. {n} unit{s} reload faster for 45 s."),
                    k => match (k.building().and_then(|b| cat::cat().building(b)), n) {
                        (Some(d), 1) => format!("Supply crate: {} deployed. {}", cat::s(d, "name"), cat::s(d, "desc")),
                        _ => format!("Supply crate: no room to deploy, ${amount} in cash instead."),
                    },
                };
                m.msg(&text, MsgKind::Good, None);
                m.crates.push(owner);
            } else if !spec && m.game().players.get(owner).is_some_and(|p| p.team != m.team()) && m.game().sees_point(m.team(), x, z) {
                m.msg("The enemy grabbed a supply crate.", MsgKind::Warn, Some("crate"));
            }
        }
        GameEvent::EntityDestroyed { id, owner, building, catalog_id, by, .. } => {
            if let Some(st) = m.stats.get_mut(owner) {
                st.lost += 1;
            }
            if let Some((k, _)) = by {
                if let Some(st) = m.stats.get_mut(k) {
                    if building {
                        st.razed += 1;
                    } else {
                        st.kills += 1;
                    }
                }
            }
            let def = catalog_id.as_deref().and_then(|id| {
                if building {
                    cat::cat().building(id)
                } else {
                    cat::cat().unit(id)
                }
            });
            if mine(owner) {
                if let Some(d) = def {
                    let told = if building { !cat::earthwork(d) && m.sold != Some(id) } else { cat::n(d, "cost") >= 800.0 };
                    if told {
                        m.tally(true, cat::s(d, "name"), 1);
                    }
                }
            }
        }
        GameEvent::ObjectiveCaptured { id, owner } => {
            if mine(owner) {
                let site = m.src.game().objectives.get(id as usize);
                let kind = site.map_or(faultline_core::ObjectiveKind::Derrick, |o| o.kind);
                let does = site.map(sites::does_here).filter(|d| !d.is_empty()).map_or(String::new(), |d| format!(" {d}."));
                let name = sites::name(kind);
                let text = if kind.flagged() { format!("{name} captured.{does}") } else { format!("{name} at work. {} star metal a minute for your whole side.", site.map_or(0, |o| o.yields())) };
                m.msg(&text, MsgKind::Good, None);
            }
            m.captures.push(owner);
        }
        GameEvent::Airlanding { owner, at } => {
            if mine(owner) {
                m.msg("Reinforcements landing at your mountain airfield.", MsgKind::Good, None);
                m.alert_ping(at.0, at.1, theme::sig(0x66ff99));
            }
        }
        GameEvent::RolledOut { owner, unit_id, at } => {
            if mine(owner) {
                let name = cat::cat().unit(&unit_id).map_or("Tank", |d| cat::s(d, "name")).to_owned();
                m.msg(&format!("{name} rolled out of your tank works."), MsgKind::Good, None);
                m.alert_ping(at.0, at.1, theme::sig(0x66ff99));
            }
        }
        GameEvent::PowerActivated { owner, id, x, z } => {
            let p = cat::power(&id);
            let team = m.game().players.get(owner).map_or(0, |p| p.team);
            if !mine(owner) && team != m.team() && p.is_some_and(|p| p.get("dmg").is_some() || p.get("warn").is_some()) {
                let name = p.map_or("", |p| cat::s(p, "name")).to_owned();
                m.msg(&format!("Enemy {name} inbound!"), MsgKind::Warn, None);
                m.alert_ping(x, z, theme::GOLD);
            }
        }
        GameEvent::Flooding { id, owner, at } => {
            if mine(owner) {
                let name = m.game().entities.get(&id).and_then(cat::def_of).map_or("base", |d| cat::s(d, "name")).to_owned();
                if m.msg_every(20, &format!("Your {name} is flooding. It takes slow damage until the rain stops."), MsgKind::Warn, "flood") {
                    m.alert_ping(at.0, at.1, theme::GOLD);
                }
            }
        }
        GameEvent::LowPower { owner, active } => {
            if mine(owner) && active {
                m.msg_every(30, "Low power: production is slowed and defenses are offline. Build more power.", MsgKind::Warn, "lp");
            }
        }
        GameEvent::UnitProduced { owner, unit_id, .. } => {
            if mine(owner) {
                let name = cat::cat().unit(&unit_id).map_or("Unit", |d| cat::s(d, "name")).to_owned();
                m.tally(false, &name, 1);
            }
        }
        GameEvent::Exposed { owner } => {
            if mine(owner) {
                m.msg("No builder and no headquarters: the enemy can see every building you have left.", MsgKind::Warn, None);
            } else if m.game().players.get(owner).is_some_and(|p| p.team != m.team()) {
                let n = m.seats.get(owner).map_or(String::new(), |s| s.name.clone());
                m.msg(&format!("{n} can no longer rebuild. Their remaining buildings are revealed."), MsgKind::Good, None);
            }
        }
        GameEvent::Surrendered { owner } => {
            let name = m.seats.get(owner).map_or(String::new(), |s| s.name.clone());
            if mine(owner) {
                m.msg("You surrendered. Your army laid down its arms before the first shot.", MsgKind::Warn, None);
            } else {
                m.msg(&format!("{name} surrendered before the first shot."), MsgKind::Good, None);
            }
        }
        GameEvent::Defeated { owner } => {
            let name = m.seats.get(owner).map_or(String::new(), |s| s.name.clone());
            if mine(owner) {
                m.msg("Your base has been destroyed.", MsgKind::Warn, None);
                if !m.game().over && m.ended.is_none() {
                    m.ended = Some(crate::Ended { win: false, can_watch: true, at: Instant::now() });
                }
            } else {
                m.msg(&format!("{name} has been defeated."), MsgKind::Good, None);
            }
        }
        GameEvent::MatchOver { team } => {
            let win = team == Some(m.team()) || m.spectate;
            if m.game().won_on_points() && !spec {
                m.msg(
                    if win { "Strategic victory: your side held enough of the map for long enough." } else { "Strategic defeat: the enemy held more of the map for long enough to win on points." },
                    if win { MsgKind::Good } else { MsgKind::Warn },
                    None,
                );
            }
            m.ended = Some(crate::Ended { win, can_watch: false, at: Instant::now() });
        }
        GameEvent::RankUp { owner, rank } => {
            if mine(owner) {
                let slot = m.me_player().powers.get(rank as usize).map(|s| s.id.clone()).unwrap_or_default();
                let p = m.game().power_card(m.me, &slot);
                let pname = p.map_or("", |p| cat::s(p, "name")).to_owned();
                let bname = cat::role_name_for(m.game(), m.me, p.map_or("", |p| cat::s(p, "bld")));
                m.msg(&format!("Command rank {rank} reached. {pname} can be researched at the {bname}."), MsgKind::Good, None);
            }
        }
        GameEvent::Researched { owner, id, upgrade } => {
            if mine(owner) {
                if upgrade {
                    let n = cat::upgrade(&id).map_or(id.as_str(), |u| cat::s(u, "name")).to_owned();
                    m.msg(&format!("{n} fitted to your forces."), MsgKind::Good, None);
                } else {
                    let n = m.game().power_card(m.me, &id).map_or(id.as_str(), |u| cat::s(u, "name")).to_owned();
                    m.msg(&format!("{n} researched and ready."), MsgKind::Good, None);
                }
            }
        }
        GameEvent::BuildingTurned { id, from, to } => {
            let name = m
                .game()
                .entities
                .get(&id)
                .and_then(cat::def_of)
                .map_or("building", |d| cat::s(d, "name"))
                .to_owned();
            if mine(to) {
                m.msg(&format!("{name} is yours."), MsgKind::Good, None);
            } else if mine(from) {
                m.msg(&format!("Your {name} has gone over to the enemy."), MsgKind::Warn, None);
            }
        }
        GameEvent::Cash { .. } => {}
        GameEvent::Salvaged { owner, amount, .. } => {
            if mine(owner) {
                m.msg(&format!("Scrap salvaged: +${amount}."), MsgKind::Good, Some("salv"));
            }
        }
        GameEvent::SatLaunch { owner, .. } => {
            if mine(owner) {
                m.msg("Satellite launched. It passes over the enemy headquarters every minute.", MsgKind::Good, None);
            } else if !spec {
                m.msg("Enemy satellite in orbit.", MsgKind::Warn, Some("sat"));
            }
        }
        GameEvent::SatPass { owner, hqs } => {
            if mine(owner) {
                // Every minute from now on: the ping is enough after the first.
                m.msg_every(3600, "Your satellite has found the enemy headquarters: see the minimap.", MsgKind::Info, "satpass");
                for (x, z) in hqs {
                    m.alert_ping(x, z, theme::hex(0x7fd0ff));
                }
            }
        }
        GameEvent::PowerMarked { owner, power, mark } => {
            if mine(owner) {
                let n = m.game().power_card(m.me, &power).map_or(power.as_str(), |u| cat::s(u, "name")).to_owned();
                m.msg(&format!("{n} Mark {}.", if mark >= 3 { "III" } else { "II" }), MsgKind::Good, None);
            }
        }
        GameEvent::Defected { id, from, to, building, at } => {
            let what = m.src.game().entities.get(&id).and_then(|e| e.catalog_id.clone());
            let name = what
                .as_deref()
                .and_then(|c| if building { cat::cat().building(c) } else { cat::cat().unit(c) })
                .map_or(if building { "Building" } else { "Unit" }, |d| cat::s(d, "name"))
                .to_owned();
            if mine(to) {
                m.msg(&format!("{name} has come over to your side."), MsgKind::Good, Some("defect"));
                m.alert_ping(at.0, at.1, theme::hex(0x7fd0ff));
            } else if mine(from) {
                m.msg(&format!("{name} has been turned by the enemy!"), MsgKind::Warn, Some("defect"));
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        GameEvent::Boarded { id, from, to, .. } => {
            let name = m.src.game().entities.get(&id).and_then(|e| e.catalog_id.clone());
            let name = name.as_deref().and_then(|c| cat::cat().unit(c)).map_or("Ship", |d| cat::s(d, "name")).to_owned();
            if mine(to) {
                m.msg(&format!("Boarders took the {name}. She sails under your flag now."), MsgKind::Good, Some("defect"));
            } else if mine(from) {
                m.msg(&format!("Pirates boarded your {name}!"), MsgKind::Warn, Some("defect"));
            }
        }
        GameEvent::Hacking { victim, id, at, secs, .. } => {
            if mine(victim) {
                let name = m
                    .src
                    .game()
                    .entities
                    .get(&id)
                    .and_then(cat::def_of)
                    .map_or("unit", |d| cat::s(d, "name"))
                    .to_owned();
                m.msg(
                    &format!("Your {name} is being hacked! It changes sides in {secs} seconds unless you stop the specialist or sell it."),
                    MsgKind::Warn,
                    Some("hack"),
                );
                crate::audio::play(crate::audio::Sfx::Alert);
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        GameEvent::Built { owner, catalog_id, at, .. } => {
            if let Some(d) = cat::cat().building(&catalog_id) {
                let name = cat::s(d, "name").to_owned();
                if d["role"] == "super" {
                    if mine(owner) {
                        m.msg(&format!("{name} complete. It is charging."), MsgKind::Good, None);
                    } else if !spec {
                        let g = m.src.game();
                        let ally = g.players.get(owner).is_some_and(|p| p.team == m.team());
                        let who = m.seats.get(owner).map_or(String::new(), |s| s.name.clone());
                        m.msg(&format!("{who} has built a {name}!"), if ally { MsgKind::Good } else { MsgKind::Warn }, None);
                        if !ally {
                            crate::audio::play(crate::audio::Sfx::Alert);
                            m.alert_ping(at.0, at.1, theme::sig(0xff4030));
                        }
                    }
                }
                if mine(owner) && !d["sat"].is_null() {
                    m.msg(&format!("{name} complete. The rocket launches in 90 seconds."), MsgKind::Good, None);
                }
            }
        }
        GameEvent::Siphoned { owner, victim, amount } => {
            if mine(owner) {
                m.msg(&format!("Siphoned ${amount} from the enemy."), MsgKind::Good, Some("siphon"));
            } else if mine(victim) {
                m.msg(&format!("Enemy hackers drained ${amount}."), MsgKind::Warn, Some("siphon"));
            }
        }
        GameEvent::BatteryFired { site, owner, barrel, to, .. } => crate::guns::fired(m, site, owner, barrel, to),
        GameEvent::Healed { .. } | GameEvent::Suppressed { .. } => {}
        GameEvent::BridgeDown { at, .. } => {
            if m.sees_all() || m.game().sees_point(m.team(), at.0, at.1) || m.game().explored(m.team(), at.0, at.1) {
                m.msg_from(at, "A bridge is down. Builders and engineers can rebuild it. Click to go there.", MsgKind::Warn);
            }
        }
        GameEvent::BridgeRebuilt { owner, at, .. } => {
            if owner.is_some_and(mine) {
                m.msg_from(at, "Bridge rebuilt.", MsgKind::Good);
            }
        }
        GameEvent::ChargeSet { .. } | GameEvent::Exited { .. } => crate::ops::on_event(m, &ev),
        GameEvent::Entered { .. }
        | GameEvent::Fired { .. }
        | GameEvent::Intercepted { .. }
        | GameEvent::RoundDown { .. }
        | GameEvent::RoundLanded { .. }
        | GameEvent::Blast { .. }
        | GameEvent::Bombed { .. }
        | GameEvent::HiveLaunch { .. }
        | GameEvent::CivRuined { .. }
        | GameEvent::Dropping { .. }
        | GameEvent::Smoke { .. }
        | GameEvent::Spoofed { .. }
        | GameEvent::Boosted { .. } => {}
    }
}

/* ---------- drawing ---------- */

/// The map's material `def` takes, if it takes any.
fn ore_of(m: &Match, def: &serde_json::Value) -> Option<(faultline_core::sim::Material, i32, bool)> {
    let n = faultline_core::sim::materials::ore(def);
    let k = m.game().material().filter(|_| n > 0)?;
    Some((k, n, m.me_player().stock >= n))
}

pub fn price(c: i32) -> String {
    format!("${}", theme::thousands(i64::from(c)))
}

pub fn draw(ui: &mut egui::Ui, m: &mut Match, art: &mut Art) {
    let screen = ui.ctx().content_rect();
    let sz = theme::sizes(screen.width());
    let acc = acc(m);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let ctx = ui.ctx().clone();
    // Purge dead selection.
    {
        let g = m.src.game();
        m.sel.retain(|id| g.entities.get(id).is_some_and(|e| e.inside.is_none()));
    }
    let mut buttons = if m.spectate { Vec::new() } else { fill_panel(m) };
    for (i, b) in buttons.iter_mut().filter(|b| b.icon.is_none()).enumerate() {
        b.key = u8::try_from(i).ok().filter(|i| *i < 12).and_then(|i| keys::cap(Action::Cmd(i)));
    }
    keyboard(ui, m, &buttons);
    if m.overlay == Overlay::None {
        use egui::PointerButton::{Primary, Secondary};
        let clicks = ui.input(|i| i.events.iter().filter(|e| matches!(e, egui::Event::PointerButton { button: Primary | Secondary, pressed: true, .. })).count());
        (0..clicks).for_each(|_| m.acted());
    }

    let p = ui.painter().clone();
    m.hud.panels.clear();
    let skin = skin::current(&ctx, m);
    let lay = skin.as_ref().map(|s| {
        // With nothing selected the tray sinks and leaves the ground free; it
        // comes up as far as it has rows of buttons.
        let rows = places(&buttons, Some(s.cols(screen))).1.iter().map(|c| c.0 + 1).max().unwrap_or(1);
        let to = s.depth(rows, m.hud.folded || m.sel.is_empty() && buttons.is_empty());
        let left = to - m.hud.low;
        m.hud.low = if left.length() < 0.5 { to } else { m.hud.low + left * (1.0 - (-dt * 20.0).exp()) };
        s.lay(screen, m.hud.low, m.me_player().powers.len())
    });
    let rig: Rig = skin.as_deref().zip(lay.as_ref());
    let _look = Look::on(rig);
    // The player's own colour stays on the name in the top bar and on the map.
    let own = acc;
    let acc = rig.map_or(acc, |(s, _)| s.style.name);
    let mut tip = None;
    if let Some((s, l)) = rig {
        let at = ui.input(|i| i.pointer.latest_pos());
        for (i, r) in s.blocks(l, screen, at).into_iter().enumerate() {
            ui.interact(r, ui.scope_id().with(("console", i)), Sense::click_and_drag());
            m.hud.panels.push(r);
        }
        let supers: Vec<bool> = m.me_player().powers.iter().map(|x| cat::power(&x.id).is_some_and(|d| d.get("sw").is_some())).collect();
        s.console(&p, l, screen, &supers);
        let resp = ui.interact(l.fold.expand(3.0), ui.scope_id().with("fold"), Sense::click());
        s.fold_key(&p, l.fold, m.hud.folded, resp.hovered(), resp.is_pointer_button_down_on());
        if resp.hovered() {
            let title = if m.hud.folded { "Bring the console back" } else { "Fold the console away" };
            let desc = "Folded, only the map, the money and your powers stay, and every key still works. It also folds by itself while nothing is selected.";
            tip = Some((l.fold, Tip { title: title.into(), cls: keys::hint(Action::Fold), desc: desc.into(), ..Default::default() }));
        }
        if resp.clicked() {
            crate::audio::play(crate::audio::Sfx::Click);
            m.hud.folded = !m.hud.folded;
        }
    }
    let mut tip = top_bar(ui, &p, m, screen, own, dt, rig).or(tip);
    messages(ui, &p, m, screen, acc);
    briefing(&p, m, screen);
    // Each nation opens differently: the briefing card says the line, this
    // says what the first five minutes give you.
    if !m.spectate && !m.hud.opening_said && m.seconds() > 1.0 {
        m.hud.opening_said = true;
        let op = &m.game().force(m.me)["opening"];
        if op.is_object() {
            let plan = format!("Your opening: {}", cat::s(op, "plan"));
            m.msg(&plan, MsgKind::Info, Some("opening"));
        }
    }
    let mut top = 52.0;
    if let Some(mode) = &m.mode {
        let (what, how) = match mode {
            Mode::Place { def, .. } => (format!("Place {}", cat::cat().building(def).map_or("", |d| cat::s(d, "name"))), "click where it goes"),
            Mode::Power(id) => (
                m.game().power_card(m.me, id).map_or("", |d| cat::s(d, "name")).to_owned(),
                if id == "nightraid" { "click where the team lands and is picked up again" } else { "click the target" },
            ),
            Mode::Guard => ("Guard area".into(), "click where"),
            Mode::Sweep => ("Sweep for mines".into(), "click an area"),
            Mode::RopeDown => ("Rope down".into(), "click where, or press the button again for right here"),
            Mode::Edge => (cat::general(&m.me_player().general).and_then(cat::edge).map_or("", |e| e.0).to_owned(), "click an enemy"),
            Mode::Craft => ("Flares".into(), "click where they should burn"),
            Mode::Mission(doc) => (format!("{} zone", cat::s(&cat::cat().raw()["autonomousOrders"][doc.as_str()], "name")), "click where"),
            Mode::AttackMove => ("Attack move".into(), "click the destination"),
            Mode::FireAt => ("Force attack".into(), "click ground, a bridge or a building"),
            Mode::Recruit => ("Recruit".into(), "click a civilian"),
            Mode::Sabotage => ("Sabotage".into(), "click an enemy building or vehicle"),
            Mode::Clear => ("Clear ground".into(), "click trees or rock"),
            Mode::Repair => ("Repair".into(), "click a bridge or a damaged building"),
        };
        let tt = txt(&what, font(W::Bold, 14.0), theme::gold());
        let ht = txt(&format!("{how}  ·  right click or Esc cancels"), font(W::Regular, 12.5), theme::tx());
        let (s, hs) = (tt.size(&ctx), ht.size(&ctx));
        let r = Rect::from_center_size(pos2(screen.center().x, 52.0 + (s.y + 12.0) / 2.0), Vec2::new(s.x + hs.x + 42.0, s.y + 12.0));
        match rig {
            Some((s, _)) => s.frame(&p, "plate", r.expand2(Vec2::new(4.0, 5.0)), Color32::WHITE),
            None => {
                p.rect_filled(r, 5.0, hexa(0x0b1016e6));
                theme::ring(&p, r, 5.0, 1.0, theme::gold());
            }
        }
        tt.paint(&p, pos2(r.left() + 15.0, r.center().y), Align2::LEFT_CENTER);
        ht.paint(&p, pos2(r.right() - 15.0, r.center().y), Align2::RIGHT_CENTER);
        top = r.bottom() + 14.0;
    }
    let top = crate::ops::clocks(ui, &p, m, screen, top, rig.map(|r| r.0));
    announcer(&p, m, screen, top.max(84.0));
    crate::ops::draw_hint(&p, m, screen);
    crate::repairs::watch(m);
    if !m.status.is_empty() && m.src.online() {
        let tt = txt(&m.status, font(W::Regular, 13.0), theme::gold());
        let s = tt.size(&ctx);
        let r = Rect::from_center_size(pos2(screen.center().x, 60.0 + 30.0), s + Vec2::new(36.0, 16.0));
        p.rect_filled(r, 0.0, hexa(0x05080be6));
        theme::ring(&p, r, 0.0, 1.0, theme::gold());
        tt.paint(&p, r.center(), Align2::CENTER_CENTER);
    }
    if !m.spectate {
        tip = quick_row(ui, &p, m, screen, sz, rig).or(tip);
    }
    let tip = bottom_bar(ui, &p, m, art, screen, sz, acc, &buttons, rig).or(tip);
    if let Some((anchor, t)) = tip {
        tooltip(&p, &ctx, anchor, &t, screen, sz, acc, rig);
    }
}

/// The console's face and colours, for as long as it lives.
struct Look;
impl Look {
    fn on(rig: Rig) -> Self {
        theme::set_look(rig.map(|(s, _)| s.style.look));
        Self
    }
}
impl Drop for Look {
    fn drop(&mut self) {
        theme::set_look(None);
    }
}

/// One reading in the top bar.
struct Gauge {
    id: &'static str,
    /// The least of these goes first when the bar is too narrow; 9 stays.
    keep: u8,
    label: Option<theme::Txt>,
    /// How full (0 to 1), its colour, and the mark on it.
    bar: Option<(f32, Color32, f32)>,
    text: Vec<theme::Txt>,
    tip: Tip,
}
impl Gauge {
    const BAR: f32 = 84.0;
    fn width(&self, ctx: &egui::Context) -> f32 {
        self.label.as_ref().map_or(0.0, |l| l.size(ctx).x + 7.0)
            + if self.bar.is_some() { Self::BAR + 7.0 } else { 0.0 }
            + self.text.iter().map(|t| t.size(ctx).x + 7.0).sum::<f32>()
            - 7.0
    }
    fn paint(&self, p: &egui::Painter, x: f32, cy: f32) {
        let mut x = x;
        if let Some(l) = &self.label {
            x = l.paint(p, pos2(x, cy), Align2::LEFT_CENTER).right() + 7.0;
        }
        if let Some((k, c, mark)) = self.bar {
            let bar = Rect::from_min_size(pos2(x, cy - 5.0), Vec2::new(Self::BAR, 10.0));
            p.rect_filled(bar, 0.0, hex(0x05080b));
            theme::ring(p, bar, 0.0, 1.0, theme::line());
            let inner = bar.shrink(1.0);
            p.rect_filled(Rect::from_min_size(inner.min, Vec2::new(inner.width() * k.clamp(0.0, 1.0), inner.height())), 0.0, c);
            let ux = inner.left() + inner.width() * mark.clamp(0.0, 1.0);
            p.rect_filled(Rect::from_min_max(pos2(ux - 1.0, bar.top() - 3.0), pos2(ux + 1.0, bar.bottom() + 3.0)), 0.0, Color32::WHITE);
            x = bar.right() + 7.0;
        }
        for t in &self.text {
            x = t.paint(p, pos2(x, cy), Align2::LEFT_CENTER).right() + 7.0;
        }
    }
}

/// Notes what has been earned, once per second of play, for the income rate.
pub fn note_income(m: &mut Match) {
    let (sec, earned) = (m.seconds() as u64, m.stats.get(m.me).map_or(0, |s| s.earned));
    let v = &mut m.hud.income;
    if v.last().is_some_and(|l| l.0 > sec || earned < l.1) {
        v.clear();
    }
    if v.last().is_none_or(|l| l.0 != sec) {
        v.push((sec, earned));
    }
    v.retain(|x| x.0 + 60 >= sec);
}

/// Earned per minute over the last minute, once there is enough to go by.
fn income(m: &Match) -> Option<i64> {
    let (a, b) = (m.hud.income.first()?, m.hud.income.last()?);
    let secs = (b.0 - a.0) as i64;
    (secs >= 10).then(|| (b.1 - a.1) * 60 / secs)
}

fn top_bar(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, screen: Rect, acc: Color32, dt: f32, rig: Rig) -> Option<(Rect, Tip)> {
    let ctx = ui.ctx().clone();
    let r = Rect::from_min_size(screen.min, Vec2::new(screen.width(), if rig.is_some() { 26.0 } else { 38.0 }));
    if rig.is_none() {
        theme::vgrad(p, r, 0.0, &[(0.0, hexa(0x10161df4)), (0.75, hexa(0x10161dd0)), (1.0, hexa(0x10161d00))]);
    }
    let dim = theme::dim();
    let cy = r.center().y;
    // The right side first (menu, window, clock, points), so the left side
    // knows where it has to stop and can drop its least useful parts.
    let mut tip = None;
    let limit = top_bar_right(ui, p, m, r, &mut tip, rig);
    if m.spectate {
        txt("Observer", font(W::Bold, 12.0), acc).spaced(0.12).upper().paint(p, pos2(r.left() + 14.0, cy), Align2::LEFT_CENTER);
        return tip;
    }
    note_income(m);
    let pl = m.me_player().clone();
    let label = |t: &str| Some(txt(t, font(W::Semi, 11.0), dim).spaced(0.06).upper());
    let mut all: Vec<Gauge> = Vec::new();
    let gen = cat::general(&pl.general);
    let who = format!("{} · {}", gen.map_or("", |g| cat::s(g, "name")), gen.map_or("", |g| cat::s(g, "title")));
    let rank_tip = Tip {
        title: who.clone(),
        cls: format!("Command rank {}", pl.rank),
        desc: "Destroy enemy units and buildings and capture sites to gain rank. Each rank opens another of the general's powers.".into(),
        ..Default::default()
    };
    all.push(Gauge { id: "who", keep: 9, label: None, bar: None, text: vec![txt(cat::faction_name(pl.faction), font(W::Bold, 12.0), theme::tx()).spaced(0.1).upper()], tip: rank_tip.clone() });
    // The name tells what the general is good at and goes without.
    let mut gen_tip = rank_tip.clone();
    if let Some(g) = gen.filter(|_| m.game().lean(m.me)) {
        let edge = cat::edge(g).map_or(String::new(), |(n, d)| format!("{n}: {d}\n"));
        gen_tip.desc = format!("{edge}{} {} {}", cat::s(g, "desc"), cat::gap_line(g).unwrap_or_default(), gen_tip.desc);
    }
    all.push(Gauge { id: "gen", keep: 1, label: None, bar: None, text: vec![txt(&who, font(W::Semi, 10.5), acc)], tip: gen_tip });
    all.push(Gauge { id: "rank", keep: 4, label: None, bar: None, text: vec![txt(&format!("Rank {}", pl.rank), font(W::Semi, 11.0), theme::tx())], tip: rank_tip });
    // Cash, easing toward the real figure, and what comes in.
    let s = &mut m.hud.shown_cash;
    *s += (pl.credits as f32 - *s) * (dt * 10.0).min(1.0);
    if (pl.credits as f32 - *s).abs() < 1.0 {
        *s = pl.credits as f32;
    }
    let cash = txt(&format!("${}", theme::thousands(s.round() as i64)), font(W::Bold, 20.0), theme::gold());
    let mut text = vec![cash];
    if let Some(v) = income(m) {
        text.push(txt(&format!("+{}/min", theme::thousands(v)), font(W::Semi, 11.0), theme::ok()));
    }
    let upkeep = if pl.strain.band > 0 { format!(" Army upkeep takes ${} a minute of it.", theme::thousands(pl.strain.per_min)) } else { String::new() };
    all.push(Gauge {
        id: "cash",
        keep: 9,
        label: None,
        bar: None,
        text,
        tip: Tip { title: "Cash".into(), cls: "What you can spend, and earned per minute".into(), desc: format!("Supply piles, captured sites and salvage bring it in.{upkeep}"), ..Default::default() },
    });
    // Star metal or chips, on the maps that have them.
    if let Some(k) = m.game().material() {
        use faultline_core::sim::materials::{PRICE, STORE};
        let (n, c, a) = (m.game().sources(m.me), ore_color(k), m.game().material_income(m.me));
        let mut text = vec![txt(&pl.stock.to_string(), font(W::Bold, 15.0), c)];
        if n > 0 {
            text.push(txt(&format!("+{a}/min"), font(W::Semi, 11.0), theme::ok()));
        }
        let metal = k == faultline_core::sim::Material::Metal;
        let site = if metal { "mines" } else { "chip plants" };
        let how = if n > 0 { format!("Your side has {n}, they bring everyone on it {a} a minute.") } else if metal { "Build a mine beside a crash site with a dozer to get some.".into() } else { "Capture a chip plant to get some.".into() };
        // What this nation makes of it.
        let made: Vec<&str> = {
            let g = m.game();
            let of = |d: &&serde_json::Value| d["mat"] == k.key();
            let units = cat::cat().raw()["units"].as_object().into_iter().flat_map(|o| o.values()).filter(of).filter(|d| d["f"] == pl.faction.key());
            let ups = cat::cat().raw()["upgrades"][pl.faction.key()].as_array().into_iter().flatten().filter(of).filter(|u| g.upgrade_open(m.me, u));
            units.chain(ups).filter_map(|d| d["name"].as_str()).collect()
        };
        all.push(Gauge {
            id: "material",
            keep: 9,
            label: label(k.name()),
            bar: None,
            text,
            tip: Tip {
                title: k.name().into(),
                cls: format!("{} in store, {STORE} at most", pl.stock),
                desc: format!("{how} Your factory makes these of it: {}. Your headquarters and the {site} sell it for ${PRICE} each.", made.join(", ")),
                ..Default::default()
            },
        });
    }
    // Power.
    if m.src.game().force(m.me)["usesPower"].as_bool().unwrap_or(false) {
        let mx = (pl.power.max(pl.power_use).max(1) as f32) * 1.15;
        let c = if pl.low_power { theme::bad() } else { theme::ok() };
        all.push(Gauge {
            id: "power",
            keep: 9,
            label: Some(txt(if pl.low_power { "Low power" } else { "Power" }, font(W::Semi, 11.0), if pl.low_power { theme::bad() } else { dim }).spaced(0.06).upper()),
            bar: Some((pl.power as f32 / mx, c, pl.power_use as f32 / mx)),
            text: vec![txt(&format!("{} / {}", pl.power_use, pl.power), font(W::Semi, 11.0), if pl.low_power { theme::bad() } else { theme::tx() })],
            tip: Tip {
                title: "Power".into(),
                cls: format!("{} used of {} made", pl.power_use, pl.power),
                desc: "The white mark is what your buildings use. If they use more than you make, production slows and defenses stop: build another power plant.".into(),
                ..Default::default()
            },
        });
    }
    // Logistics: the army against what the supply chain carries, always on
    // screen so strain is seen coming, not discovered in the upkeep.
    let st = &pl.strain;
    if st.free > 0 {
        let c = match st.band {
            3 => theme::sig(0xf05545),
            2 => theme::sig(0xf0a040),
            1 => theme::sig(0xd8c060),
            _ if st.value * 10 >= st.free * 8 => theme::sig(0xd8c060),
            _ => theme::ok(),
        };
        let k = |v: i64| format!("{:.1}k", v as f64 / 1000.0);
        let mut text = vec![txt(&format!("{} / {}", k(st.value), k(st.free)), font(W::Semi, 11.0), if st.band > 0 { c } else { theme::tx() })];
        let slow = if st.band >= 3 { 50 } else { 25 };
        if st.band > 0 {
            text.push(txt(&format!("−${}/min", theme::thousands(st.per_min)), font(W::Bold, 11.0), c));
        }
        if st.band >= 2 {
            text.push(txt(&format!("build −{slow}%"), font(W::Bold, 11.0), c));
        }
        let depot = m.src.game().force(m.me)["names"]["depot"].as_str().unwrap_or("Logistics Hub").to_owned();
        let mut now = format!("The army is worth ${}; your supply chain carries ${} (the white mark).", theme::thousands(st.value), theme::thousands(st.free));
        if st.band > 0 {
            now += &format!(" Past it, upkeep takes ${} a minute", theme::thousands(st.per_min));
            now += &if st.band >= 2 { format!(" and factories build {slow}% slower.") } else { ".".into() };
        }
        all.push(Gauge {
            id: "supply",
            keep: 9,
            label: label("Supply"),
            // The bar spans 1.5x the free limit; the mark is the limit.
            bar: Some((st.value as f32 / (st.free as f32 * 1.5), c, 1.0 / 1.5)),
            text,
            tip: Tip {
                title: "Supply".into(),
                cls: if st.band > 0 { format!("Logistics strain {}", "I".repeat(usize::from(st.band))) } else { "No strain".into() },
                desc: format!("{now} Build {depot}s to carry more, or use the army."),
                ..Default::default()
            },
        });
    }
    // Bandwidth for autonomous units.
    let (cap, used) = m.src.game().bandwidth(m.me);
    if cap > 0 || used > 0 {
        all.push(Gauge {
            id: "bandwidth",
            keep: 6,
            label: label("Bandwidth"),
            bar: None,
            text: vec![txt(&format!("{used} / {cap}"), font(W::Semi, 11.0), if used > cap { theme::sig(0xf05545) } else { theme::tx() })],
            tip: Tip { title: "Bandwidth".into(), cls: format!("{used} used of {cap}"), desc: "Every autonomous unit takes some. Relays and command buildings add more.".into(), ..Default::default() },
        });
    }
    // The nation's opening window: the clock, its line and plan on hover.
    if let Some(left) = m.src.game().opening_left(m.me) {
        let op = &m.src.game().force(m.me)["opening"];
        let tip = Tip { title: cat::s(op, "win").into(), cls: format!("Your opening · {} left", theme::clock(left as f64)), desc: cat::s(op, "plan").into(), ..Default::default() };
        all.push(Gauge { id: "opening", keep: 5, label: label("Opening"), bar: None, text: vec![txt(&theme::clock(left as f64), font(W::Semi, 11.0), acc)], tip });
    }
    if let Some((what, bad, means)) = Some(m.src.game()).filter(|g| g.theater.on).and_then(|g| crate::sense::sky(g, m.me)) {
        let tip = Tip { title: "Hour and weather".into(), desc: means, ..Default::default() };
        all.push(Gauge { id: "sky", keep: 7, label: None, bar: None, text: vec![txt(&what, font(W::Semi, 11.0), if bad { theme::gold() } else { theme::tx() })], tip });
    }
    let sc = m.hud.score;
    if sc != m.hud.score_shown {
        let step = (((sc as f32 - m.hud.score_shown as f32) * (dt * 6.0).min(1.0)).ceil() as u32).max(1);
        m.hud.score_shown = (m.hud.score_shown + step).min(sc);
    }
    all.push(Gauge {
        id: "score",
        keep: 3,
        label: label("Score"),
        bar: None,
        text: vec![txt(&theme::thousands(m.hud.score_shown as i64), font(W::Bold, 13.0), theme::gold())],
        tip: Tip { title: "Score".into(), desc: "What you destroyed, earned and captured, added up. It does not decide the match.".into(), ..Default::default() },
    });
    if let Some((s, l)) = rig {
        instruments(ui, p, m, s, l, &mut all, &mut tip);
    }
    // Whole readings are left out, least useful first; none is ever cut.
    let gap = 20.0;
    let start = r.left() + if rig.is_some() { 20.0 } else { 14.0 };
    let room = limit - start;
    while all.iter().map(|g| g.width(&ctx) + gap).sum::<f32>() - gap > room {
        let Some(i) = (0..all.len()).filter(|i| all[*i].keep < 9).min_by_key(|i| all[*i].keep) else { break };
        all.remove(i);
    }
    let mut x = start;
    if let Some((s, _)) = rig {
        let w = all.iter().map(|g| g.width(&ctx) + gap).sum::<f32>() - gap;
        let plate = Rect::from_min_max(pos2(r.left() + 3.0, r.top() - 9.0), pos2(x + w + 16.0, r.bottom() + 4.0));
        m.hud.panels.push(plate);
        s.frame(p, "plate", plate, Color32::WHITE);
    }
    for g in &all {
        let w = g.width(&ctx);
        g.paint(p, x, cy);
        let at = Rect::from_min_max(pos2(x - 6.0, r.top()), pos2(x + w + 6.0, r.bottom() - 4.0));
        m.hud.panels.push(at);
        if ui.interact(at, ui.scope_id().with(("gauge", g.id)), Sense::click()).hovered() {
            tip = Some((at, g.tip.clone()));
        }
        x += w + gap;
    }
    tip
}

/// Power, money and supply go from the top bar to the box on the console.
fn instruments(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, s: &Skin, l: &Lay, all: &mut Vec<Gauge>, tip: &mut Option<(Rect, Tip)>) {
    let ctx = ui.ctx().clone();
    let mut take = |id: &str| all.iter().position(|g| g.id == id).map(|i| all.remove(i));
    for (g, r) in [(take("power"), l.power), (take("supply"), l.supply)] {
        let Some(g) = g else { continue };
        // Slower building takes the place of the name: the name is the lesser news.
        if let (Some(name), Some(value), Some(bar)) = (g.text.get(2).or(g.label.as_ref()), g.text.first(), g.bar) {
            s.meter(p, r, g.id, name, value, bar, g.id == "power" && m.me_player().low_power);
        }
        if ui.interact(r.expand(4.0), ui.scope_id().with(("gauge", g.id)), Sense::click()).hovered() {
            *tip = Some((r, g.tip));
        }
    }
    let Some(g) = take("cash") else { return };
    let r = l.money;
    // What comes in, and under it what the army costs to keep.
    let mut side = g.text[1..].to_vec();
    let st = &m.me_player().strain;
    if st.band > 0 {
        let c = theme::sig([0xd8c060, 0xf0a040, 0xf05545][usize::from(st.band.clamp(1, 3)) - 1]);
        side.push(txt(&format!("−${}/min", theme::thousands(st.per_min)), font(W::Semi, 9.0), c));
    }
    let sw = side.iter().map(|t| t.size(&ctx).x).fold(0.0, f32::max);
    if let Some(cash) = g.text.first() {
        let big = theme::Txt { font: font(W::Bold, r.height() * 0.8), ..cash.clone() };
        let big = theme::fit_line(big, r.width() - sw - 20.0, &ctx);
        let w = big.size(&ctx).x;
        let x = r.left() + (r.width() - w - if sw > 0.0 { sw + 9.0 } else { 0.0 }) / 2.0;
        big.paint(p, pos2(x, r.center().y), Align2::LEFT_CENTER);
        for (i, t) in side.iter().enumerate() {
            let y = if side.len() < 2 { 0.0 } else { [-0.21, 0.27][i.min(1)] };
            t.paint(p, pos2(x + w + 9.0, r.center().y + y * r.height()), Align2::LEFT_CENTER);
        }
    }
    if ui.interact(r.expand(4.0), ui.scope_id().with(("gauge", g.id)), Sense::click()).hovered() {
        *tip = Some((r, g.tip));
    }
}

/// Right end of the top bar: menu, fullscreen, clock and the strategic
/// points meter. Returns the x where the left side must stop.
/// "6 port terminals (2 each), 4 landmarks (4 each)".
fn on_map(g: &faultline_core::Game) -> String {
    let mut out: Vec<String> = sites::KINDS
        .iter()
        .filter_map(|k| {
            let n = g.objectives.iter().filter(|o| o.kind == *k).count();
            (n > 0).then(|| if n == 1 { format!("1 {} ({})", sites::name(*k).to_lowercase(), sites::points(*k)) } else { format!("{n} {} ({} each)", sites::names(*k), sites::points(*k)) })
        })
        .collect();
    // What is left of the total are strongpoints, two each.
    let forts = (g.vp.total - g.objectives.iter().map(|o| sites::points(o.kind)).sum::<i64>()) / 2;
    if forts > 0 {
        out.push(format!("{forts} strongpoint{} (2 each)", if forts == 1 { "" } else { "s" }));
    }
    out.join(", ")
}

fn top_bar_right(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, r: Rect, tip: &mut Option<(Rect, Tip)>, rig: Rig) -> f32 {
    let ctx = ui.ctx().clone();
    let cy = r.center().y;
    let mut rx = r.right() - 10.0;
    // The plate behind it all, once it is known how long it must be.
    let back = p.add(egui::Shape::Noop);
    let dim = theme::dim();
    let menu_w = theme::tb_width(&ctx, "Menu");
    let bh = if rig.is_some() { 20.0 } else { 24.0 };
    let mr = Rect::from_min_size(pos2(rx - menu_w, cy - bh / 2.0), Vec2::new(menu_w, bh));
    let menu = match rig {
        Some((s, _)) => {
            let resp = ui.interact(mr, ui.scope_id().with("menu"), Sense::click());
            s.frame(p, if resp.is_pointer_button_down_on() { "key_in" } else { "key" }, mr, Color32::WHITE);
            txt("Menu", font(W::Bold, 11.0), if resp.hovered() { theme::gold() } else { theme::tx() }).upper().paint(p, mr.center(), Align2::CENTER_CENTER);
            resp.clicked()
        }
        None => theme::tb_button(ui, mr, "Menu"),
    };
    if menu && m.ended.is_none() {
        m.overlay = Overlay::Pause;
    }
    rx = mr.left() - 6.0;
    // Full screen on and off: four corners, as on a video player.
    let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
    let fr = Rect::from_min_size(pos2(rx - 26.0, cy - bh / 2.0), Vec2::new(26.0, bh));
    let resp = ui.interact(fr, ui.scope_id().with("fullscreen"), Sense::click());
    if let Some((s, _)) = rig {
        s.frame(p, if resp.is_pointer_button_down_on() { "key_in" } else { "key" }, fr, Color32::WHITE);
    } else {
        p.rect_filled(fr, 0.0, hexa(0x1a2430d0));
        theme::ring(p, fr, 0.0, 1.0, if resp.hovered() { theme::ACC } else { theme::line() });
    }
    let ic = Rect::from_center_size(fr.center(), Vec2::new(12.0, 10.0));
    let k = if full { -3.5 } else { 3.5 };
    for (c, sx, sy) in [(ic.left_top(), 1.0, 1.0), (ic.right_top(), -1.0, 1.0), (ic.left_bottom(), 1.0, -1.0), (ic.right_bottom(), -1.0, -1.0)] {
        let c = if full { c + Vec2::new(sx * 3.5, sy * 3.0) } else { c };
        p.add(egui::Shape::line(vec![c + Vec2::new(sx * k, 0.0), c, c + Vec2::new(0.0, sy * k)], Stroke::new(1.6, theme::tx())));
    }
    if resp.hovered() {
        *tip = Some((fr, Tip { title: if full { "Back to a window" } else { "Full screen" }.into(), ..Default::default() }));
    }
    if resp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
    }
    rx = fr.left() - 16.0;
    let ck = txt(&theme::clock(m.seconds()), font(W::Regular, 14.0), if rig.is_some() { theme::tx() } else { dim }).paint(p, pos2(rx, cy), Align2::RIGHT_CENTER);
    let mut limit = ck.left() - 24.0;
    // The final offensive: how much more buildings take by now.
    let mut edge = ck.left() - 18.0;
    let extra = m.game().final_offensive();
    if extra > 0 {
        let t = txt(&format!("Damage to buildings +{extra}%"), font(W::Semi, 11.0), theme::sig(0xf0a040)).paint(p, pos2(edge, cy), Align2::RIGHT_CENTER);
        let at = Rect::from_min_max(pos2(t.left() - 4.0, r.top()), pos2(t.right() + 4.0, r.bottom() - 4.0));
        m.hud.panels.push(at);
        if ui.interact(at, ui.scope_id().with("finale"), Sense::click()).hovered() {
            *tip = Some((
                at,
                Tip {
                    title: "Final offensive".into(),
                    cls: format!("Buildings take {extra}% more damage"),
                    desc: "Late in a match every building, yours and theirs, takes more damage from the enemy and base defenses fire more slowly, more so with each minute. Finish the war before your own base gives way.".into(),
                    ..Default::default()
                },
            ));
        }
        limit = t.left() - 24.0;
        edge = t.left() - 18.0;
    }
    // Strategic points meter: our bar above, the strongest enemy's below.
    let g = m.src.game();
    if g.vp.on {
        let team = m.team();
        let foe = g.vp.score.iter().filter(|(t, _)| **t != team).map(|(_, s)| *s).max().unwrap_or(0);
        let fp = g.vp.held.iter().filter(|(t, _)| **t != team).map(|(_, s)| *s).max().unwrap_or(0);
        let mine = g.vp.score.get(&team).copied().unwrap_or(0);
        let held = g.vp.held.get(&team).copied().unwrap_or(0);
        let goal = g.vp.goal.max(1) as f32;
        let pct = |v: i64| (v as f32 / goal * 100.0).clamp(0.0, 100.0);
        let (ours, theirs) = (theme::sig(0x4ade80), theme::sig(0xf05545));
        let tt = txt(&format!("{:.0}%", pct(foe)), font(W::Semi, 11.0), theirs).paint(p, pos2(edge, cy), Align2::RIGHT_CENTER);
        let bar = Rect::from_min_size(pos2(tt.left() - 6.0 - 96.0, cy - 6.0), Vec2::new(96.0, 12.0));
        p.rect_filled(bar, 0.0, hex(0x05080b));
        theme::ring(p, bar, 0.0, 1.0, theme::line());
        p.rect_filled(Rect::from_min_size(bar.min + Vec2::new(1.0, 1.0), Vec2::new(94.0 * pct(mine) / 100.0, 5.0)), 0.0, ours);
        p.rect_filled(Rect::from_min_size(pos2(bar.left() + 1.0, bar.bottom() - 6.0), Vec2::new(94.0 * pct(foe) / 100.0, 5.0)), 0.0, theirs);
        let mt = txt(&format!("{:.0}%", pct(mine)), font(W::Semi, 11.0), ours).paint(p, pos2(bar.left() - 6.0, cy), Align2::RIGHT_CENTER);
        let lb = txt("Points", font(W::Semi, 11.0), dim).spaced(0.06).upper().paint(p, pos2(mt.left() - 7.0, cy), Align2::RIGHT_CENTER);
        let at = Rect::from_min_max(pos2(lb.left() - 4.0, r.top()), pos2(tt.right() + 4.0, r.bottom() - 4.0));
        m.hud.panels.push(at);
        if ui.interact(at, ui.scope_id().with("points"), Sense::click()).hovered() {
            *tip = Some((
                at,
                Tip {
                    title: "Strategic points".into(),
                    cls: format!("Your side holds {held}, the enemy {fp}"),
                    desc: format!("Every site held adds to the meter, green for you, red for the strongest enemy. The first to 100% wins the match. Rifle infantry captures them. Here: {}.", on_map(m.game())),
                    ..Default::default()
                },
            ));
        }
        limit = lb.left() - 24.0;
        // An enemy filling the meter wins whatever the armies look like: show the clock.
        let lead = g.vp.lead.filter(|t| *t != team);
        if let Some(s) = lead.and_then(|t| g.points_eta(t)).filter(|s| *s <= 300) {
            let warn = txt(&format!("Enemy wins on points in {}", theme::clock(s as f64)), font(W::Semi, 11.0), theme::bad());
            if lb.left() - 10.0 - warn.size(&ctx).x > r.center().x {
                let wr = warn.paint(p, pos2(lb.left() - 10.0, cy), Align2::RIGHT_CENTER);
                limit = wr.left() - 24.0;
            }
        }
    }
    if let Some((s, _)) = rig {
        let plate = Rect::from_min_max(pos2(limit + 5.0, r.top() - 9.0), pos2(r.right() - 3.0, r.bottom() + 4.0));
        m.hud.panels.push(plate);
        p.set(back, s.framed("plate", plate, Color32::WHITE));
    }
    limit
}

fn messages(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, screen: Rect, acc: Color32) {
    crate::hudshots::hold(m);
    let now = Instant::now();
    m.msgs.retain(|x| now.duration_since(x.at).as_secs_f32() < 7.0);
    let mut y = screen.top() + 46.0;
    let mut go = None;
    for (i, msg) in m.msgs.iter().enumerate() {
        let age = now.duration_since(msg.at).as_secs_f32();
        let a = if age < 5.6 { 1.0 } else { 1.0 - (age - 5.6) / 1.4 };
        let (edge, color) = match msg.kind {
            MsgKind::Info => (acc, theme::tx()),
            MsgKind::Good => (theme::ok(), theme::tx()),
            MsgKind::Warn => (theme::bad(), theme::WARN_TX),
        };
        let mark = match msg.kind {
            _ if !theme::shapes() => "",
            MsgKind::Info => "",
            MsgKind::Good => "✓  ",
            MsgKind::Warn => "!  ",
        };
        let t = txt(&format!("{mark}{}", msg.text), font(W::Regular, 13.0), theme::alpha(color, a)).width(360.0).rows(5);
        let s = t.size(p.ctx());
        let r = Rect::from_min_size(pos2(screen.left() + 14.0, y), Vec2::new(s.x + 23.0, s.y + 8.0));
        p.rect_filled(r, 0.0, theme::alpha(hexa(0x0b1016cc), a));
        p.rect_filled(Rect::from_min_size(r.min, Vec2::new(3.0, r.height())), 0.0, theme::alpha(edge, a));
        t.paint(p, pos2(r.left() + 13.0, r.top() + 4.0), Align2::LEFT_TOP);
        y = r.bottom() + 3.0;
        if let Some(at) = msg.go {
            m.hud.panels.push(r);
            let resp = ui.interact(r, ui.scope_id().with(("msg", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.hovered() {
                theme::ring(p, r, 0.0, 1.5, theme::gold());
            }
            if resp.clicked() {
                go = Some(at);
            }
        }
    }
    if let Some((x, z)) = go {
        crate::audio::play(crate::audio::Sfx::Click);
        (m.cam.x, m.cam.z) = (x as f32 / 1000.0, z as f32 / 1000.0);
    }
}

/// The opening briefing: the game's one sentence, your force, and your
/// nation's answer to it, held for the first seconds of the match.
fn briefing(p: &egui::Painter, m: &mut Match, screen: Rect) {
    const HOLD: f32 = 14.0;
    // After the sign over the base, not under it.
    if m.landed.is_some() {
        return;
    }
    let own = acc(m);
    let Some((f, start)) = &mut m.brief else { return };
    let now = Instant::now();
    let age = now.duration_since(*start.get_or_insert(now)).as_secs_f32();
    // A mission has its own briefing.
    if age > HOLD || m.ended.is_some() || m.camp.is_some() {
        m.brief = None;
        return;
    }
    let f = *f;
    let a = (age / 0.4).min(1.0).min((HOLD - age) / 1.5).clamp(0.0, 1.0);
    let w = 640.0f32.min(screen.width() - 40.0);
    let pitch = txt(cat::PITCH, font(W::Regular, 12.5), theme::alpha(theme::dim(), a)).width(w - 40.0).rows(2);
    let head = txt(cat::faction_name(f), font(W::Bold, 12.0), theme::alpha(theme::tx(), a))
        .spaced(0.12)
        .upper();
    let ans = txt(cat::answer(f), font(W::Semi, 16.0), theme::alpha(theme::tx(), a)).width(w - 40.0).rows(3);
    let (ps, hs, as_) = (pitch.size(p.ctx()), head.size(p.ctx()), ans.size(p.ctx()));
    let h = 16.0 + ps.y + 10.0 + hs.y + 6.0 + as_.y + 16.0;
    let r = Rect::from_center_size(pos2(screen.center().x, screen.top() + 150.0 + h / 2.0), Vec2::new(w, h));
    p.rect_filled(r, 0.0, theme::alpha(hexa(0x0b1016dd), a));
    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width(), 3.0)), 0.0, theme::alpha(own, a));
    let mut y = r.top() + 16.0;
    pitch.paint(p, pos2(r.left() + 20.0, y), Align2::LEFT_TOP);
    y += ps.y + 10.0;
    head.paint(p, pos2(r.left() + 20.0, y), Align2::LEFT_TOP);
    y += hs.y + 6.0;
    ans.paint(p, pos2(r.left() + 20.0, y), Align2::LEFT_TOP);
}

fn announcer(p: &egui::Painter, m: &mut Match, screen: Rect, top: f32) {
    let now = Instant::now();
    m.hud.anns.retain(|a| now.duration_since(a.3).as_secs_f32() < 3.2);
    let mut y = screen.top() + top;
    for (big, small, cls, at) in &m.hud.anns {
        let t = now.duration_since(*at).as_secs_f32() / 3.2;
        let (alpha, scale) = if t < 0.08 {
            (t / 0.08, 1.8 - (1.8 - 0.96) * t / 0.08)
        } else if t < 0.13 {
            (1.0, 0.96 + 0.04 * (t - 0.08) / 0.05)
        } else if t < 0.8 {
            (1.0, 1.0)
        } else {
            (1.0 - (t - 0.8) / 0.2, 1.0)
        };
        let (col, size) = match *cls {
            "medal" => (Color32::WHITE, 22.0),
            "con" => (hex(0x7cf0a6), 20.0),
            "bad" => (hex(0xff8a7a), 30.0),
            "hero" => (hex(0xffe27a), 24.0),
            _ => (theme::gold(), 30.0),
        };
        if matches!(*cls, "medal" | "con" | "hero" | "bad") {
            let band = Rect::from_center_size(pos2(screen.center().x, y + 24.0), Vec2::new(620.0, 58.0));
            let c = match *cls {
                "medal" => hexa(0x3a2c06d8),
                "con" => hexa(0x0b3a22d8),
                _ => hexa(0x0b1016d0),
            };
            let c = theme::alpha(c, alpha);
            theme::hgrad(p, band, &[(0.0, Color32::TRANSPARENT), (0.2, c), (0.8, c), (1.0, Color32::TRANSPARENT)]);
        }
        let bt = txt(big, font(W::Black, size * scale), theme::alpha(col, alpha)).spaced(0.16).upper();
        theme::paint_shadowed(p, &bt, pos2(screen.center().x, y + 14.0), Align2::CENTER_CENTER);
        if !small.is_empty() {
            let st = txt(small, font(W::Regular, 13.0), theme::alpha(hex(0xf3ead0), alpha)).spaced(0.08);
            theme::paint_shadowed(p, &st, pos2(screen.center().x, y + 38.0), Align2::CENTER_CENTER);
        }
        y += 62.0;
    }
}

/// Buttons that select, and the control groups, standing on the minimap.
fn quick_row(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, screen: Rect, sz: theme::Sizes, rig: Rig) -> Option<(Rect, Tip)> {
    let ctx = ui.ctx().clone();
    let acc = acc(m);
    let side = rig.map_or(sz.mini + 16.0, |(_, l)| l.keys.width());
    let h = rig.map_or(34.0, |(_, l)| l.keys.height());
    let y = rig.map_or(screen.bottom() - side - h - 5.0, |(_, l)| l.keys.top());
    let start = rig.map_or(screen.left(), |(_, l)| l.keys.left());
    let (tx, dim) = (theme::tx(), theme::dim());
    let g = m.src.game();
    let mine = |e: &&Entity| e.owner == m.me && e.kind == EntityKind::Unit && e.inside.is_none();
    let builders = g.entities.values().filter(mine).filter(|e| cat::role_of(e) == "builder" && matches!(e.order, faultline_core::Order::Idle)).count();
    let air = g.entities.values().filter(mine).filter(|e| e.spec.class == faultline_core::UnitClass::Aircraft && cat::role_of(e).is_empty() && !e.tac.lock).count();
    let items = [
        ("all", "All", Action::AllUnits, "Select everything that fights or moves", 1.0),
        ("army", "Army", Action::Army, "Select every armed unit", 1.25),
        ("air", "Air", Action::AirUnits, "Select your aircraft", 1.0),
        ("idle", "Builder", Action::IdleBuilder, "Go to the next builder with nothing to do", 1.6),
        ("hq", "HQ", Action::Hq, if g.headquarters(m.me).count() > 1 { "Go to the nearest headquarters, again for the next" } else { "Go to your headquarters" }, 1.0),
    ];
    let apart = if rig.is_some() { 1.5 } else { 4.0 };
    let small = rig.map_or(1.0, |(s, _)| (s.k / 0.9).min(1.0));
    let unit = (side - apart * 4.0) / items.iter().map(|i| i.4).sum::<f32>();
    let (mut x, mut tip, mut click) = (start, None, None);
    for (id, label, action, what, w) in items {
        let r = Rect::from_min_size(pos2(x, y), Vec2::new(unit * w, h));
        x = r.right() + apart;
        m.hud.panels.push(r);
        let resp = ui.interact(r, ui.scope_id().with(("qsel", id)), Sense::click());
        let (hov, waiting, none) = (resp.hovered(), id == "idle" && builders > 0, id == "air" && air == 0);
        let down = rig.is_some() && resp.is_pointer_button_down_on();
        if let Some((s, _)) = rig {
            s.frame(p, if down { "key_in" } else { "key" }, r, Color32::WHITE);
            if hov || waiting {
                theme::ring(p, r.shrink(1.0), 3.0, 1.0, if hov { acc } else { theme::gold() });
            }
        } else {
            p.rect_filled(r, 5.0, if hov { hexa(0x1f2c39f2) } else { hexa(0x10161dea) });
            theme::ring(p, r, 5.0, 1.0, if hov { acc } else if waiting { theme::gold() } else { theme::line() });
        }
        let r = if down { r.translate(Vec2::new(0.0, 1.0)) } else { r };
        let c = if waiting { theme::gold() } else if none { dim } else { tx };
        let name = if waiting { format!("{label} {builders}") } else { label.to_owned() };
        let key = keys::cap(action).unwrap_or_default();
        let ky = if key.is_empty() { r.center().y } else { r.top() + if rig.is_some() { h * 0.26 } else { 11.0 } };
        theme::fit_line(txt(&name, font(W::Bold, 11.0 * small), c), r.width() - 5.0, &ctx).paint(p, pos2(r.center().x, ky), Align2::CENTER_CENTER);
        // The key by name: a lone "." or "`" is hard to make out.
        let named = match key.as_str() {
            "." => "period",
            "`" => "~ `",
            k => k,
        };
        theme::fit_line(txt(named, font(if rig.is_some() { W::Semi } else { W::Mono }, 9.0 * small), dim), r.width() - 5.0, &ctx).paint(p, pos2(r.center().x, r.bottom() - if rig.is_some() { h * 0.36 } else { 9.0 }), Align2::CENTER_CENTER);
        if hov {
            let more = match id {
                "idle" if builders > 0 => format!(" {builders} waiting now."),
                "idle" => " All are busy.".into(),
                "air" if none => ". You have none.".into(),
                _ => ".".into(),
            };
            let dot = if id == "idle" { "." } else { "" };
            tip = Some((r, Tip { title: label.into(), cls: keys::hint(action), desc: format!("{what}{dot}{more}"), ..Default::default() }));
        }
        if resp.clicked() {
            click = Some(id);
        }
    }
    // Control group chips, in rows above.
    let mut clicks = Vec::new();
    let (mut x, mut y) = (screen.left() + 2.0, rig.map_or(y, |(_, l)| l.keys.top() - 11.0) - 28.0);
    for k in 1..10usize {
        let n = m.groups[k].iter().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == m.me)).count();
        if n == 0 {
            continue;
        }
        let kt = txt(&keys::cap(Action::Group(k as u8)).unwrap_or_else(|| k.to_string()), font(W::Mono, 10.0), Color32::WHITE);
        let kw = kt.size(&ctx).x.max(6.0) + 6.0;
        let nt = txt(&n.to_string(), font(W::Semi, 11.0), tx);
        let w = kw + 6.0 + nt.size(&ctx).x + 12.0;
        if x + w > screen.left() + side {
            x = screen.left() + 2.0;
            y -= 28.0;
        }
        let r = Rect::from_min_size(pos2(x, y), Vec2::new(w, 24.0));
        m.hud.panels.push(r);
        let resp = ui.interact(r, ui.scope_id().with(("grp", k)), Sense::click());
        if let Some((s, _)) = rig {
            s.frame(p, if resp.is_pointer_button_down_on() { "key_in" } else { "key" }, r, Color32::WHITE);
            if resp.hovered() {
                theme::ring(p, r.shrink(1.0), 3.0, 1.0, acc);
            }
        } else {
            p.rect_filled(r, 5.0, hexa(0x10161dea));
            theme::ring(p, r, 5.0, 1.0, if resp.hovered() { acc } else { theme::line() });
        }
        let kr = Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - 7.0), Vec2::new(kw, 14.0));
        p.rect_filled(kr, 3.0, if rig.is_some() { hex(0x141613) } else { hex(0x2a3542) });
        kt.paint(p, kr.center(), Align2::CENTER_CENTER);
        nt.paint(p, pos2(kr.right() + 5.0, r.center().y), Align2::LEFT_CENTER);
        if resp.hovered() {
            tip = Some((r, Tip { title: format!("Group {k} · {n} units"), desc: "Click to select it, double click to go there.".into(), ..Default::default() }));
        }
        if resp.double_clicked() {
            clicks.push((k, true));
        } else if resp.clicked() {
            clicks.push((k, false));
        }
        x = r.right() + 4.0;
    }
    if let Some(id) = click {
        quick(m, id);
    }
    for (k, jump) in clicks {
        recall(m, k, jump);
    }
    tip
}

pub fn quick(m: &mut Match, what: &str) {
    let g = m.src.game();
    let me = m.me;
    match what {
        "hq" => {
            // The nearest one; pressed again there, the next.
            let all: Vec<&Entity> = g.headquarters(me).collect();
            let here = all.iter().position(|e| m.sel == [e.id] && m.watching((e.x, e.z)));
            let near = || g.nearest_hq(me, (m.cam.x * 1000.0) as i32, (m.cam.z * 1000.0) as i32);
            if let Some(hq) = here.map(|i| all[(i + 1) % all.len()]).or_else(near) {
                m.cam.x = hq.x as f32 / 1000.0;
                m.cam.z = hq.z as f32 / 1000.0;
                m.sel = vec![hq.id];
            }
        }
        "idle" => {
            let l: Vec<&Entity> = g
                .entities
                .values()
                .filter(|e| e.owner == me && e.kind == EntityKind::Unit && cat::role_of(e) == "builder" && matches!(e.order, faultline_core::Order::Idle))
                .collect();
            if l.is_empty() {
                m.msg("No idle builders.", MsgKind::Info, Some("idle"));
            } else {
                m.hud.idle_i = (m.hud.idle_i + 1) % l.len();
                let e = l[m.hud.idle_i];
                m.cam.x = e.x as f32 / 1000.0;
                m.cam.z = e.z as f32 / 1000.0;
                m.sel = vec![e.id];
            }
        }
        _ => {
            let keep = |e: &Entity| {
                let d = cat::def_of(e);
                let role = d.map_or("", |d| cat::s(d, "role"));
                let auto = d.is_some_and(|d| d.get("auto").is_some());
                let armed = e.spec.damage > 0;
                let fly = e.spec.class == faultline_core::UnitClass::Aircraft;
                role.is_empty()
                    && !auto
                    && match what {
                        "army" => armed,
                        "air" => fly,
                        _ => true,
                    }
            };
            m.sel = g
                .entities
                .values()
                .filter(|e| e.owner == me && e.kind == EntityKind::Unit && e.inside.is_none() && !e.tac.lock && keep(e))
                .map(|e| e.id)
                .collect();
        }
    }
}
fn recall(m: &mut Match, k: usize, jump: bool) {
    let g = m.src.game();
    let mut l: Vec<EntityId> = m.groups[k].iter().filter(|id| g.entities.get(id).is_some_and(|e| e.owner == m.me)).copied().collect();
    // Locked units come along only in a group of their own.
    if l.iter().any(|id| !g.entities[id].tac.lock) {
        l.retain(|id| !g.entities[id].tac.lock);
    }
    if l.is_empty() {
        return;
    }
    if jump {
        let e = &g.entities[&l[0]];
        m.cam.x = e.x as f32 / 1000.0;
        m.cam.z = e.z as f32 / 1000.0;
    }
    m.sel = l;
}

fn keyboard(ui: &mut egui::Ui, m: &mut Match, buttons: &[Btn]) {
    if ui.ctx().memory(|mem| mem.focused().is_some()) || keys::capturing(ui.ctx()) {
        return;
    }
    let events = ui.input(|i| i.events.clone());
    for ev in events {
        let egui::Event::Key { key, physical_key, pressed: true, repeat: false, modifiers: mods } = ev else {
            continue;
        };
        use egui::Key as K;
        if key == K::Escape {
            if m.mode.is_some() {
                m.mode = None;
            } else if m.overlay == Overlay::Controls {
                m.overlay = Overlay::Options;
            } else if matches!(m.overlay, Overlay::Options | Overlay::Save | Overlay::Load | Overlay::Leave) {
                m.leaving = None;
                m.overlay = if m.overlay == Overlay::Leave && std::mem::take(&mut m.hud.closing) { Overlay::None } else { Overlay::Pause };
            } else if m.overlay != Overlay::None {
                m.overlay = Overlay::None;
            } else if !m.sel.is_empty() {
                m.sel.clear();
            } else if m.ended.is_none() {
                m.overlay = Overlay::Pause;
            }
            continue;
        }
        if m.overlay != Overlay::None {
            continue;
        }
        // Shift changes the character on some keys: then go by the key itself.
        let hit = keys::press(key, mods).or_else(|| physical_key.filter(|_| mods.shift).and_then(|k| keys::press(k, mods)));
        if let Some(Press::Do(a @ (Action::QuickSave | Action::QuickLoad))) = hit {
            if !m.src.online() && m.replay.is_none() {
                m.ask = Some(a);
            }
            continue;
        }
        if m.ended.as_ref().is_some_and(|e| !e.can_watch) {
            continue;
        }
        if crate::observe::key(m, key, mods) {
            continue;
        }
        // A key that stands in for a click counts as one; the camera's do not.
        use Action as A;
        if !matches!(
            hit,
            None | Some(Press::Do(
                A::PanLeft | A::PanRight | A::PanUp | A::PanDown | A::ZoomIn | A::ZoomOut | A::RotateLeft | A::RotateRight | A::CombatCam | A::LastAlert | A::Fold | A::Perf
            ))
        ) {
            m.acted();
        }
        let act = match hit {
            Some(Press::AddGroup(d)) => {
                for id in m.sel.clone() {
                    if !m.groups[d].contains(&id) {
                        m.groups[d].push(id);
                    }
                }
                m.msg(&format!("Added to group {d}."), MsgKind::Info, Some("grp"));
                continue;
            }
            Some(Press::SetGroup(d)) => {
                m.groups[d] = m.sel.clone();
                m.msg(&format!("Group {d} set."), MsgKind::Info, Some("grp"));
                continue;
            }
            Some(Press::Do(a)) => a,
            None => continue,
        };
        match act {
            Action::Group(d) => {
                let d = usize::from(d);
                let twice = m.hud.last_group.is_some_and(|(k, t)| k == d && t.elapsed().as_millis() < 350);
                recall(m, d, twice);
                m.hud.last_group = Some((d, Instant::now()));
            }
            Action::Hq => quick(m, "hq"),
            Action::LastAlert => {
                if let Some((x, z)) = m.alert_at {
                    m.cam.x = x;
                    m.cam.z = z;
                }
            }
            Action::Fold if m.hud.skin.is_some() => m.hud.folded = !m.hud.folded,
            Action::ZoomIn => m.cam.dist = (m.cam.dist * 0.87).clamp(30.0, 190.0),
            Action::ZoomOut => m.cam.dist = (m.cam.dist * 1.15).clamp(30.0, 190.0),
            Action::CombatCam => {
                // Follow the selected units' fight (or, with nothing selected
                // or spectating, the biggest fight on).
                m.world.combat = !m.world.combat;
                let key = keys::name(Action::CombatCam);
                let t = if !m.world.combat {
                    "Combat camera off.".to_owned()
                } else if m.spectate || world::own_units(m).is_empty() {
                    format!("Combat camera on: following the biggest fight. {key} or pan to stop.")
                } else {
                    format!("Combat camera on: keeping your units' fight in view. {key} or pan to stop.")
                };
                m.msg(&t, MsgKind::Info, Some("ccam"));
            }
            Action::Power(i) => {
                if let Some(s) = m.me_player().powers.get(usize::from(i)).map(|s| s.id.clone()) {
                    arm_power(m, &s);
                }
            }
            _ if m.spectate => {}
            Action::Army => quick(m, "army"),
            Action::AllUnits => quick(m, "all"),
            Action::AirUnits => quick(m, "air"),
            Action::IdleBuilder => quick(m, "idle"),
            Action::Cmd(i) => {
                if let Some(b) = buttons.iter().filter(|b| b.icon.is_none()).nth(usize::from(i)).cloned() {
                    press(m, &b, mods.shift);
                }
            }
            Action::Unload => unload(m),
            Action::AutoTroops => {
                if let Some(b) = buttons.iter().find(|b| b.icon == Some("autotroops")).cloned() {
                    crate::audio::play(crate::audio::Sfx::Click);
                    press(m, &b, false);
                }
            }
            Action::Edge | Action::Craft | Action::Lock | Action::Patrol => {
                let icon: &[&str] = match act {
                    Action::Lock => &["lock"],
                    Action::Patrol => &["patrol"],
                    Action::Craft => &["flare", "call", "quiet", "net", "power", "ambush", "blackout"],
                    _ => &["edge"],
                };
                if let Some(b) = buttons.iter().find(|b| b.icon.is_some_and(|i| icon.contains(&i))).cloned() {
                    crate::audio::play(crate::audio::Sfx::Click);
                    press(m, &b, false);
                }
            }
            Action::AttackMove | Action::ForceAttack | Action::Guard | Action::Stop => {
                let units = world::own_units(m);
                let g = m.game();
                let any = |f: &dyn Fn(&Entity) -> bool| units.iter().any(|id| g.entities.get(id).is_some_and(f));
                let armed = any(&|e| e.spec.damage > 0);
                match act {
                    Action::AttackMove if armed => m.mode = Some(Mode::AttackMove),
                    Action::ForceAttack if any(&|e| faultline_core::sim::fireat::can_fire_at(e)) => m.mode = Some(Mode::FireAt),
                    Action::Guard if armed => m.mode = Some(Mode::Guard),
                    Action::Stop if !units.is_empty() => {
                        m.submit(Command::Stop { ids: units });
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

pub fn arm_power(m: &mut Match, id: &str) {
    if m.spectate {
        return;
    }
    let g = m.src.game();
    let Some(slot) = m.me_player().powers.iter().find(|s| s.id == id).cloned() else {
        return;
    };
    if g.power_locked(m.me, &slot) {
        let t = lock_text(m, &slot);
        m.msg(&t, MsgKind::Warn, Some("pw"));
        return;
    }
    if slot.left > 0 {
        let n = g.power_card(m.me, id).map_or(id, |p| cat::s(p, "name")).to_owned();
        m.msg(&format!("{n} is not ready."), MsgKind::Warn, Some("pw"));
        return;
    }
    m.mode = Some(Mode::Power(id.to_owned()));
}

fn lock_text(m: &Match, s: &faultline_core::PowerSlot) -> String {
    let g = m.game();
    let pl = m.me_player();
    let p = cat::power(&s.id);
    let bld = p.map_or("", |p| cat::s(p, "bld"));
    let bn = cat::role_name_for(g, m.me, bld);
    if let Some(gate) = p.and_then(|p| p["gate"].as_str()) {
        let d = cat::bld_for(g, m.me, gate);
        let cost = d.map_or(0, |d| g.cost_for(m.me, d));
        let mins = (s.max as f64 / 4.0 / faultline_core::TICKS_PER_SECOND as f64 / 6.0).round() / 10.0;
        return format!("Build a {bn} (${}). It charges for {mins} minutes once built.", theme::thousands(cost as i64));
    }
    let res = p.map_or(0.0, |p| cat::n(p, "res")) as i64;
    if pl.captive_until > g.tick {
        return format!("Your commander is a prisoner. No powers for {} s.", crate::raids::captive_secs(m));
    }
    if s.tier > pl.rank {
        return format!(
            "Needs command rank {}, then research at the {bn} (${}). Earn rank by destroying enemy units and buildings and capturing sites.",
            s.tier,
            theme::thousands(res)
        );
    }
    if s.tier >= 2 && !g.has_completed_role(m.me, "tech") {
        return format!("Needs a {}.", cat::role_name_for(g, m.me, "tech"));
    }
    if let Some(b) = g.entities.values().find(|b| b.owner == m.me && b.research.as_ref().is_some_and(|r| r.id == s.id)) {
        let r = b.research.as_ref().unwrap();
        return format!(
            "Researching at the {bn}: {} s left.",
            (r.ticks_left as f64 / faultline_core::TICKS_PER_SECOND as f64).ceil()
        );
    }
    let rt = p.map_or(0.0, |p| cat::n(p, "rt"));
    format!("Research it at the {bn} for ${} ({rt} s).", theme::thousands(res))
}

fn press(m: &mut Match, b: &Btn, shift: bool) {
    if b.off {
        return;
    }
    match b.act.clone() {
        Act::Cmd(c) => {
            m.submit(c);
        }
        Act::Train(bld, unit) => {
            for _ in 0..if shift { 5 } else { 1 } {
                if !m.submit(Command::Train { building: bld, unit_id: unit.clone() }) {
                    break;
                }
            }
        }
        Act::Mode(md) => {
            m.mode = Some(md);
        }
        Act::Stop => {
            let ids = world::own_units(m);
            m.submit(Command::Stop { ids });
        }
        Act::Haul => {
            let g = m.game();
            let ids: Vec<EntityId> = world::own_units(m).into_iter().filter(|id| g.entities.get(id).is_some_and(|e| cat::role_of(e) == "hauler")).collect();
            m.submit(Command::Haul { ids, pile: None });
        }
        Act::UnloadAll => unload(m),
        Act::None => {}
    }
}

/// Everybody out of whatever is selected.
fn unload(m: &mut Match) {
    if crate::ops::can_load(m) {
        return crate::ops::load(m);
    }
    // Those with ropes fly to where they are told; asked twice, it is here and now.
    if m.mode != Some(Mode::RopeDown) && crate::ops::can_rope(m) {
        m.mode = Some(Mode::RopeDown);
        return;
    }
    m.mode = None;
    let g = m.game();
    let laden = |e: &Entity| e.owner == m.me && g.seats(e) > 0 && !g.occupants(e).is_empty();
    let carriers: Vec<EntityId> = m.sel.iter().filter(|id| g.entities.get(id).is_some_and(laden)).copied().collect();
    let mut ashore = false;
    for c in carriers {
        m.submit(Command::Unload { carrier: c, one: None });
        ashore |= m.game().entities.get(&c).is_some_and(|e| e.tac.ashore.is_some());
    }
    if ashore {
        m.msg("Nothing but water below: it flies to the nearest shore to unload.", MsgKind::Info, Some("ashore"));
    }
}

/// The next upgrade for each unit made at `b` that has one, in the building's roster order.
fn unit_upgrade_offers(m: &Match, b: &Entity, role: &str) -> Vec<Btn> {
    let g = m.game();
    let me = m.me;
    let pl = m.me_player();
    let f = pl.faction;
    let trains: Vec<&str> = g.force(me)["trains"][role]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
        .unwrap_or_default();
    let mut ups: Vec<&serde_json::Value> = cat::cat()
        .unit_upgrades(f.key())
        .iter()
        .filter(|u| cat::s(u, "bld") == role && !pl.upgrades.contains(cat::s(u, "id")) && g.upgrade_open(me, u))
        .collect();
    ups.sort_by_key(|u| {
        let unit = cat::s(u, "unit");
        (trains.iter().position(|t| *t == unit).unwrap_or(usize::MAX), unit.to_owned(), cat::n(u, "tier") as i64)
    });
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for u in ups {
        let unit = cat::s(u, "unit");
        if seen.contains(&unit) {
            continue;
        }
        seen.push(unit);
        let Some(d) = cat::cat().unit(unit) else { continue };
        let id = cat::s(u, "id").to_owned();
        let cost = cat::n(u, "cost") as i32;
        let here = b.research.as_ref().is_some_and(|r| r.id == id);
        let blocker = g.upgrade_blocker(me, u);
        let mut btn = Btn::pic(
            cat::pic_id(d),
            cat::s(u, "name"),
            cost,
            Tip {
                title: format!("{} · {}", cat::s(d, "name"), cat::s(u, "name")),
                cls: format!("Unit upgrade · ${} · {} sec", theme::thousands(cost as i64), cat::n(u, "time")),
                desc: format!("{} Applies to {} already in the field and every one built afterwards.", cat::s(u, "desc"), cat::s(d, "name")),
                cost: Some(cost),
                req: if let Some(why) = blocker.clone() {
                    why
                } else if b.research.is_some() && !here {
                    "This building is already researching something.".into()
                } else {
                    String::new()
                },
                ..Default::default()
            },
            Act::Cmd(Command::Upgrade { building: b.id, upgrade_id: id.clone() }),
        );
        btn.sub = Some(price(cost));
        btn.on = here;
        if here {
            if let Some(r) = &b.research {
                btn.progress = 1.0 - r.ticks_left as f32 / r.ticks_total.max(1) as f32;
            }
        }
        btn.off = !here && (blocker.is_some() || b.research.is_some() || g.researching(me, &id) || pl.credits < cost);
        out.push(btn);
    }
    out
}

/// A mine or chip plant of our side, clicked.
fn source_chosen(m: &Match) -> bool {
    let g = m.game();
    m.world.site.filter(|_| m.sel.is_empty() && !m.spectate).and_then(|id| g.objectives.get(id as usize)).is_some_and(|o| o.kind.material().is_some() && o.owner.is_some_and(|p| g.players[p].team == m.team()))
}

/// Star metal or chips for cash, ten or everything.
fn sales(m: &Match) -> Vec<Btn> {
    use faultline_core::sim::materials::{PRICE, STORE};
    let Some(k) = m.game().material() else { return Vec::new() };
    let have = m.me_player().stock;
    [("sell10", have.min(10)), ("sellall", have)]
        .into_iter()
        .map(|(icon, n)| {
            let title = if icon == "sell10" { format!("Sell {} {}", n.max(1), k.word()) } else { format!("Sell all {}", k.word()) };
            let mut b = Btn::txt(
                "sellmat",
                &title,
                Tip {
                    title: title.clone(),
                    cls: format!("${PRICE} each · {have} in store"),
                    desc: format!("Turns it into cash at once. Above {STORE} it is sold by itself, so nothing you dig up is lost."),
                    req: if have == 0 { format!("You have no {}.", k.word()) } else { String::new() },
                    ..Default::default()
                },
                Act::Cmd(Command::SellMaterial { n }),
            );
            b.sub = Some(format!("+{}", price(n * PRICE)));
            b.off = have == 0;
            b
        })
        .collect()
}

/// The selection's command buttons (`fillPanel` in ui.js).
fn fill_panel(m: &Match) -> Vec<Btn> {
    let g = m.game();
    let me = m.me;
    let pl = m.me_player();
    let f = pl.faction;
    let fdef = g.force(me);
    let es: Vec<&Entity> = m.sel.iter().filter_map(|id| g.entities.get(id)).collect();
    let own: Vec<&Entity> = es.iter().copied().filter(|e| e.owner == me).collect();
    let mut out = Vec::new();
    if own.is_empty() {
        if source_chosen(m) {
            out.extend(sales(m));
        }
        return out;
    }
    let one = if es.len() == 1 { Some(es[0]) } else { None };
    if let Some(b) = one.filter(|e| e.kind == EntityKind::Building) {
        let done = b.construction.is_none();
        let role = cat::role_of(b);
        if done {
            let trains: Vec<String> = fdef["trains"][role]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default();
            for id in &trains {
                let Some(d) = cat::cat().unit(id) else { continue };
                let cost = g.cost_for(me, d);
                let req = d.get("req");
                if !g.commands(me, d) {
                    continue;
                }
                let full = !g.may_field(me, d);
                let ok = !full && g.requirements_met(me, req);
                let queued = b.production.iter().filter(|q| q.unit_id == *id).count() as u32;
                let pair = g.twins(me, d);
                let progress = b
                    .production
                    .first()
                    .filter(|q| q.unit_id == *id)
                    .map_or(0.0, |q| 1.0 - q.ticks_remaining as f32 / q.ticks_total.max(1) as f32);
                let mut btn = Btn::pic(
                    cat::pic_id(d),
                    cat::s(d, "name"),
                    cost,
                    Tip {
                        title: cat::s(d, "name").into(),
                        cls: match cat::general(cat::s(d, "gen")) {
                            Some(q) => format!("{} · only under {}", cat::s(d, "cls"), cat::s(q, "name")),
                            None => cat::s(d, "cls").into(),
                        },
                        desc: if pair > 1 { format!("{pair} for this price. {}", cat::s(d, "desc")) } else { cat::s(d, "desc").into() },
                        cost: Some(cost),
                        stats: cat::stat_line(d),
                        req: if ok {
                            String::new()
                        } else if full {
                            "You may only have one".into()
                        } else {
                            cat::req_text(g, me, req.unwrap_or(&serde_json::Value::Null))
                        },
                    },
                    Act::Train(b.id, id.clone()),
                );
                btn.off = !ok;
                btn.sub = (pair > 1).then(|| pair.to_string());
                btn.queued = queued;
                btn.progress = progress;
                btn.own = d["gen"].is_string() || d["mat"].is_string();
                btn.ore = ore_of(m, d);
                if let Some((k, n, _)) = btn.ore {
                    btn.tip.cls = format!("{} · {n} {}", btn.tip.cls, k.word());
                }
                let last = b.production.iter().rposition(|q| q.unit_id == *id);
                btn.alt = last.map(|i| Act::Cmd(Command::CancelProduction { building: b.id, index: i }));
                out.push(btn);
            }
            // Research powers at this building.
            for s in &pl.powers {
                let Some(p) = g.power_card(me, &s.id) else { continue };
                if p.get("gate").is_some() || cat::s(p, "bld") != role || pl.researched_powers.get(&s.id).copied().unwrap_or(false) {
                    continue;
                }
                let res = cat::n(p, "res") as i32;
                let here = b.research.as_ref().is_some_and(|r| r.id == s.id);
                let has_tech = g.has_completed_role(me, "tech");
                let mut btn = Btn::txt(
                    "research",
                    cat::s(p, "name"),
                    Tip {
                        title: format!("Research {}", cat::s(p, "name")),
                        cls: format!("Power · ${} · {} sec", theme::thousands(res as i64), cat::n(p, "rt")),
                        desc: cat::s(p, "desc").into(),
                        req: if s.tier > pl.rank {
                            format!("Needs command rank {}", s.tier)
                        } else if s.tier >= 2 && !has_tech {
                            format!("Needs a {}", cat::role_name_for(g, me, "tech"))
                        } else if b.research.is_some() && !here {
                            "This building is already researching something.".into()
                        } else {
                            String::new()
                        },
                        ..Default::default()
                    },
                    Act::Cmd(Command::Research { building: b.id, power_id: s.id.clone() }),
                );
                btn.sub = Some(price(res));
                btn.cost = Some(res);
                btn.on = here;
                btn.off = !here && (s.tier > pl.rank || (s.tier >= 2 && !has_tech) || b.research.is_some() || g.researching(me, &s.id) || pl.credits < res);
                out.push(btn);
            }
            // Power marks: Mark II and III for researched powers made here.
            for s in &pl.powers {
                let Some(p) = g.power_card(me, &s.id) else { continue };
                let mk = s.mk.max(1);
                if !p["mark"].as_f64().is_some_and(|v| v > 0.0)
                    || cat::s(p, "bld") != role
                    || !pl.researched_powers.get(&s.id).copied().unwrap_or(false)
                    || mk >= 3
                {
                    continue;
                }
                let cost = faultline_core::MARK_COST[usize::from(mk - 1)];
                let nm = format!("{} Mark {}", cat::s(p, "name"), if mk == 1 { "II" } else { "III" });
                let early = g.tick < faultline_core::MARK_AFTER_SECS * u64::from(faultline_core::TICKS_PER_SECOND);
                let mut btn = Btn::txt(
                    "upgrade",
                    &nm,
                    Tip {
                        title: nm.clone(),
                        cls: format!("Power mark · ${}", theme::thousands(cost as i64)),
                        desc: format!(
                            "Recharges 15% faster. Jamming, blackouts and heists reach 20% wider. Each hit also takes 5% of the maximum health of base defenses and power plants{}",
                            if mk == 2 { " (10% at Mark III)." } else { "." }
                        ),
                        req: if early {
                            "Available from minute 15".into()
                        } else if pl.rank < mk {
                            format!("Needs command rank {mk}")
                        } else {
                            String::new()
                        },
                        ..Default::default()
                    },
                    Act::Cmd(Command::MarkPower { power_id: s.id.clone() }),
                );
                btn.sub = Some(price(cost));
                btn.cost = Some(cost);
                btn.off = g.mark_offer(me, &s.id).is_none() || pl.credits < cost;
                out.push(btn);
            }
            for u in cat::upgrades(f) {
                if cat::s(u, "bld") != role || pl.upgrades.contains(cat::s(u, "id")) || !g.upgrade_open(me, u) {
                    continue;
                }
                let id = cat::s(u, "id").to_owned();
                let cost = cat::n(u, "cost") as i32;
                let here = b.research.as_ref().is_some_and(|r| r.id == id);
                let blocker = g.upgrade_blocker(me, u);
                let mut btn = Btn::txt(
                    "upgrade",
                    cat::s(u, "name"),
                    Tip {
                        title: cat::s(u, "name").into(),
                        cls: format!("Faction upgrade · ${} · {} sec", theme::thousands(cost as i64), cat::n(u, "time")),
                        desc: format!("{} Applies to units already in the field and everything built afterwards.", cat::s(u, "desc")),
                        req: if let Some(why) = blocker.clone() {
                            why
                        } else if b.research.is_some() && !here {
                            "This building is already researching something.".into()
                        } else {
                            String::new()
                        },
                        ..Default::default()
                    },
                    Act::Cmd(Command::Upgrade { building: b.id, upgrade_id: id.clone() }),
                );
                btn.sub = Some(price(cost));
                btn.cost = Some(cost);
                btn.on = here;
                btn.ore = ore_of(m, u);
                if let Some((k, n, _)) = btn.ore {
                    btn.tip.cls = format!("{} · {n} {}", btn.tip.cls, k.word());
                }
                btn.off = !here && (blocker.is_some() || b.research.is_some() || g.researching(me, &id) || pl.credits < cost || btn.ore.is_some_and(|o| !o.2));
                out.push(btn);
            }
            out.extend(unit_upgrade_offers(m, b, role));
            if role == "hq" || role == "starmine" {
                out.extend(sales(m));
            }
            if role == "tech" && g.players[me].faction.has_trait("logi") {
                let pl = &g.players[me];
                let mut btn = Btn::txt(
                    "logi",
                    "Logistics AI",
                    Tip {
                        title: "Logistics AI".into(),
                        cls: if pl.logi { "Installed".into() } else { "Base upgrade · $800".into() },
                        desc: "Your supply chain carries $4,000 more army before strain sets in. Builders and haulers repair themselves.".into(),
                        ..Default::default()
                    },
                    Act::Cmd(Command::BuyLogistics),
                );
                if !pl.logi {
                    btn.sub = Some(price(800));
                    btn.cost = Some(800);
                }
                btn.on = pl.logi;
                btn.off = !pl.logi && pl.credits < 800;
                out.push(btn);
            }
            // Firebase upgrades: rebuilt in place as a C-RAM, TOW or radar firebase.
            if let Some(ups) = cat::def_of(b).and_then(|d| d["ups"].as_array()) {
                let fk = g.players[me].faction.key();
                for to in ups.iter().filter_map(|v| v.as_str()) {
                    let Some(d) = cat::cat().building(&format!("{fk}_{to}")) else { continue };
                    let cost = cat::n(d, "cost") as i32;
                    let mut btn = Btn::pic(
                        cat::pic_id(d),
                        cat::s(d, "name"),
                        cost,
                        Tip {
                            title: cat::s(d, "name").into(),
                            cls: format!("Upgrade · {}", cat::s(d, "cls")),
                            desc: cat::s(d, "desc").into(),
                            cost: Some(cost),
                            stats: cat::stat_line(d),
                            ..Default::default()
                        },
                        Act::Cmd(Command::Firebase { building: b.id, to: to.into() }),
                    );
                    btn.off = g.players[me].credits < cost;
                    if let Some(max) = d["max"].as_u64() {
                        let n = g.owned_count(me, cat::s(d, "id"));
                        btn.tip.cls += &format!(" · {n} / {max} built");
                        btn.off |= n >= max;
                    }
                    out.push(btn);
                }
            }
            let smart = g.smart(me);
            if matches!(role, "factory" | "airfield" | "barracks") && (smart || g.players[me].faction.has_trait("dark")) {
                let tech = g.can_run_dark(me);
                let name = if smart { "Lights-out" } else { "Dark Factory" };
                let mut btn = Btn::txt(
                    "auto",
                    name,
                    Tip {
                        title: name.into(),
                        cls: format!("Autonomous production · {}", if !tech { "needs a Tech Center" } else if b.dark { "on" } else { "off" }),
                        desc: if smart {
                            "This building queues its own robots while you can afford them, favours anti-air when enemy aircraft are seen and stays inside your bandwidth. What it builds joins the strike plan. It keeps a $400 float."
                        } else {
                            "This building queues its own units while you can afford them, favours anti-air when enemy aircraft are seen, and sends everything to the rally point on attack-move. It keeps a $400 float and never builds robots."
                        }
                        .into(),
                        ..Default::default()
                    },
                    Act::Cmd(Command::Dark { building: b.id }),
                );
                btn.on = b.dark;
                btn.off = !tech;
                out.push(btn);
            }
            let ch = &cat::cat().raw()["choices"][g.players[me].faction.key()];
            if ch["req"].as_str() == Some(role) {
                let pl = &g.players[me];
                let swap = ch["swap"].as_f64().unwrap_or(0.0);
                let cur = pl.choice.as_deref().or(if pl.faction.has_trait("grid") { Some("safe") } else { None });
                for o in ch["opts"].as_array().into_iter().flatten() {
                    if !g.choice_open(me, o) {
                        continue;
                    }
                    let id = cat::s(o, "id");
                    let mut btn = Btn::txt(
                        "doctrine",
                        cat::s(o, "name"),
                        Tip {
                            title: cat::s(o, "name").into(),
                            cls: format!(
                                "{}{}",
                                cat::s(ch, "title"),
                                if swap > 0.0 { format!(" · switch every {swap} sec") } else { " · permanent, pick one".into() }
                            ),
                            desc: cat::s(o, "desc").into(),
                            ..Default::default()
                        },
                        Act::Cmd(Command::Choose { id: id.into() }),
                    );
                    btn.on = cur == Some(id);
                    btn.off = pl.choice.as_deref() != Some(id) && (pl.choice_until > g.tick || (swap == 0.0 && pl.choice.is_some()));
                    out.push(btn);
                }
            }
            if g.seats(b) > 0 {
                out.push(Btn::txt(
                    "unload",
                    "Unload",
                    Tip {
                        title: "Unload".into(),
                        cls: "Garrison".into(),
                        desc: "Send the garrison out. Right-click the building with infantry selected to garrison it.".into(),
                        ..Default::default()
                    },
                    Act::Cmd(Command::Unload { carrier: b.id, one: None }),
                ));
            }
            out.extend(edge_button(m, g, me, &[b]));
            out.extend(craft_button(m, g, me, &[b]));
        }
        return out;
    }
    let builders: Vec<EntityId> = own.iter().filter(|e| cat::role_of(e) == "builder").map(|e| e.id).collect();
    if !builders.is_empty() {
        let mut roles: Vec<String> = fdef["builds"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        // No sea on this map: a naval yard could never be placed.
        if !g.has_sea() {
            roles.retain(|r| r != "navalyard");
        }
        // First when there is none, else last: the others keep their places.
        let at = if g.headquarters(me).next().is_none() { 0 } else { roles.len() };
        roles.insert(at, "hq".into());
        // Every nation's, where something fell from the sky.
        if g.material() == Some(faultline_core::sim::Material::Metal) {
            roles.push("starmine".into());
        }
        for r in &roles {
            let Some(d) = (if r == "starmine" { cat::cat().building(faultline_core::sim::materials::MINE) } else { cat::bld_for(g, me, r) }) else { continue };
            let cost = g.cost_for(me, d);
            let req = d.get("req");
            let excl = d["excl"].as_str();
            let has_excl = excl.is_some_and(|x| g.entities.values().any(|e| e.owner == me && cat::role_of(e) == x));
            let uniq = (d["uniq"].as_bool() == Some(true) || d["uniq"].as_f64().is_some_and(|n| n != 0.0)) && g.entities.values().any(|e| e.owner == me && cat::role_of(e) == r);
            let ok = g.requirements_met(me, req);
            let mut btn = Btn::pic(
                cat::pic_id(d),
                cat::s(d, "name"),
                cost,
                Tip {
                    title: cat::s(d, "name").into(),
                    cls: cat::s(d, "cls").into(),
                    desc: cat::bld_desc(g, me, d),
                    cost: Some(cost),
                    stats: cat::stat_line(d),
                    req: if !ok {
                        cat::req_text(g, me, req.unwrap_or(&serde_json::Value::Null))
                    } else if has_excl {
                        format!("Not available with a {}", cat::role_name_for(g, me, excl.unwrap_or("")))
                    } else if uniq {
                        "Only one can be built".into()
                    } else {
                        String::new()
                    },
                },
                Act::Mode(Mode::Place { def: cat::s(d, "id").into(), builders: builders.clone() }),
            );
            btn.off = !ok || has_excl || uniq;
            if let Some(max) = d["max"].as_u64() {
                let n = g.owned_count(me, cat::s(d, "id"));
                btn.tip.cls += &format!(" · {n} / {max} built");
                btn.off |= n >= max;
            }
            out.push(btn);
        }
        let mut b = Btn::txt(
            "sweep",
            "Clear ground",
            Tip {
                title: "Clear ground".into(),
                cls: "Builder".into(),
                desc: "Bulldoze an area: trees are pushed over and dragged off, trees blown down are cleared away, rock is broken up and steep banks cut into ramps, so vehicles can get through and buildings can go up there. Right-click trees or rock with builders selected to do the same.".into(),
                ..Default::default()
            },
            Act::Mode(Mode::Clear),
        );
        b.on = m.mode == Some(Mode::Clear) || (m.mode.is_none() && own.iter().any(|e| matches!(e.order, faultline_core::Order::Clear { .. })));
        out.push(b);
        out.push(repair_button(m, &own));
        return out;
    }
    let units: Vec<&Entity> = own.iter().copied().filter(|e| e.kind == EntityKind::Unit).collect();
    if units.is_empty() {
        return out;
    }
    // Autonomous units: one button per standing order.
    let mut docs: Vec<String> = Vec::new();
    for e in &units {
        for d in cat::def_of(e).map(|d| &d["auton"]).and_then(|a| a.as_array()).into_iter().flatten() {
            if let Some(d) = d.as_str() {
                if g.doc_open(me, d) && !docs.iter().any(|x| x == d) {
                    docs.push(d.into());
                }
            }
        }
    }
    for dc in docs {
        let o = &cat::cat().raw()["autonomousOrders"][dc.as_str()];
        let all = o["all"] == 1 || o["all"] == true;
        let ids: Vec<EntityId> = units.iter().filter(|e| cat::def_of(e).is_some_and(|d| d["auton"].as_array().is_some_and(|a| a.iter().any(|v| v == dc.as_str())))).map(|e| e.id).collect();
        let mut b = Btn::txt(
            "zone",
            &format!("{}{}", cat::s(o, "name"), if all { "" } else { " zone" }),
            Tip {
                title: cat::s(o, "name").into(),
                cls: "Standing order · autonomous".into(),
                desc: format!("{}{}", cat::s(o, "desc"), if all { " Right click the map to hold it to a zone instead." } else { " Click the map to set the zone. Right click moves the zone." }),
                ..Default::default()
            },
            if all { Act::Cmd(Command::Mission { ids, doc: dc.clone(), x: 0, z: 0 }) } else { Act::Mode(Mode::Mission(dc.clone())) },
        );
        b.on = m.mode == Some(Mode::Mission(dc.clone())) || (m.mode.is_none() && units.iter().any(|e| e.mission.as_ref().is_some_and(|ms| ms.doc == dc)));
        out.push(b);
    }
    let engs: Vec<EntityId> = units.iter().filter(|e| cat::def_of(e).is_some_and(|d| d["eng"] == true || d["eng"] == 1)).map(|e| e.id).collect();
    if !engs.is_empty() {
        let fk = g.players[me].faction.key();
        for r in fdef["eng"].as_array().into_iter().flatten().filter_map(|v| v.as_str()) {
            let Some(d) = cat::cat().building(&format!("{fk}_{r}")) else { continue };
            let cost = g.cost_for(me, d);
            let id = cat::s(d, "id").to_owned();
            let cnt = g.entities.values().filter(|e| e.owner == me && e.catalog_id.as_deref() == Some(id.as_str())).count();
            let max = d["max"].as_u64();
            let mut btn = Btn::pic(
                cat::pic_id(d),
                cat::s(d, "name"),
                cost,
                Tip {
                    title: cat::s(d, "name").into(),
                    cls: format!("Engineer · {}{}", cat::s(d, "cls"), max.map_or(String::new(), |mx| format!(" · {cnt} / {mx} placed"))),
                    desc: cat::s(d, "desc").into(),
                    cost: Some(cost),
                    stats: cat::stat_line(d),
                    req: String::new(),
                },
                Act::Mode(Mode::Place { def: id.clone(), builders: engs.clone() }),
            );
            btn.off = max.is_some_and(|mx| cnt as u64 >= mx);
            out.push(btn);
        }
        let mut b = Btn::txt(
            "sweep",
            "Sweep",
            Tip {
                title: "Sweep for mines".into(),
                cls: "Engineer".into(),
                desc: "Search an area: the engineers find enemy mines and roadside charges and disarm them, cut enemy wire and take apart tank traps and sandbag lines. They do not stop to fight while sweeping.".into(),
                ..Default::default()
            },
            Act::Mode(Mode::Sweep),
        );
        b.on = m.mode == Some(Mode::Sweep) || (m.mode.is_none() && units.iter().any(|e| e.sweep.is_some()));
        out.push(b);
    }
    if crate::repairs::offered(m, &units) {
        out.push(repair_button(m, &own));
    }
    covert_buttons(m, g, me, &units, &mut out);
    let armed = units.iter().any(|e| e.spec.damage > 0);
    if armed {
        let mut b = Btn::txt(
            "amove",
            "Attack move",
            Tip { title: "Attack move".into(), cls: keys::hint(Action::AttackMove), desc: "Advance to a point and engage anything on the way.".into(), ..Default::default() },
            Act::Mode(Mode::AttackMove),
        );
        b.key = keys::cap(Action::AttackMove);
        b.on = m.mode == Some(Mode::AttackMove);
        out.push(b);
        if units.iter().any(|e| faultline_core::sim::fireat::can_fire_at(e)) {
            let mut b = Btn::txt(
                "fireat",
                "Force attack",
                Tip {
                    title: "Force attack".into(),
                    cls: [keys::hint(Action::ForceAttack), "Ctrl + right click".into()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · or "),
                    desc: "Fire on a spot of ground until told otherwise: bring down a bridge, flatten an empty building, or shell a spot the enemy has to cross. Rifles hurt only people; it takes cannon, rockets or shells to drop a bridge or a building.".into(),
                    ..Default::default()
                },
                Act::Mode(Mode::FireAt),
            );
            b.key = keys::cap(Action::ForceAttack);
            b.on = m.mode == Some(Mode::FireAt) || (m.mode.is_none() && units.iter().any(|e| matches!(e.order, faultline_core::Order::FireAt { .. })));
            out.push(b);
        }
        let mut b = Btn::txt(
            "guard",
            "Guard area",
            Tip {
                title: "Guard area".into(),
                cls: keys::hint(Action::Guard),
                desc: "Hold a wide area. The group attacks anything your side can see inside the circle, chases it to the edge and returns to its posts.".into(),
                ..Default::default()
            },
            Act::Mode(Mode::Guard),
        );
        b.key = keys::cap(Action::Guard);
        b.on = m.mode == Some(Mode::Guard) || (m.mode.is_none() && units.iter().any(|e| matches!(e.order, faultline_core::Order::Guard { .. })));
        out.push(b);
    }
    let mut b = Btn::txt(
        "stop",
        "Stop",
        Tip { title: "Stop".into(), cls: keys::hint(Action::Stop), desc: "Halt and hold position. Jets return to base.".into(), ..Default::default() },
        Act::Stop,
    );
    b.key = keys::cap(Action::Stop);
    out.push(b);
    if units.iter().any(|e| e.spec.damage > 0 && cat::role_of(e).is_empty()) {
        let out_there = units.iter().filter(|e| e.tac.patrol != 0).count();
        let on = out_there * 2 > units.len();
        let mut b = Btn::txt(
            "patrol",
            "Patrol",
            Tip {
                title: if on { "End the patrol" } else { "Patrol the map" }.into(),
                cls: keys::hint(Action::Patrol),
                desc: if on {
                    "They stop where they are. Any other order ends it too.".into()
                } else {
                    "They roam the map by themselves, attack what they can beat and turn away from fights they would lose. They can only avoid what your side sees.".into()
                },
                ..Default::default()
            },
            Act::Cmd(Command::Patrol { ids: units.iter().filter(|e| !on || e.tac.patrol != 0).map(|e| e.id).collect(), on: !on }),
        );
        b.key = keys::cap(Action::Patrol);
        b.sub = (out_there > 0 && out_there < units.len()).then(|| format!("{out_there} of {}", units.len()));
        b.on = on;
        out.push(b);
    }
    let held = units.iter().filter(|e| e.tac.lock).count();
    let all = held == units.len();
    let mut b = Btn::txt(
        "lock",
        if all { "Unlock" } else { "Lock" },
        Tip {
            title: if all { "Unlock" } else { "Lock in place" }.into(),
            cls: keys::hint(Action::Lock),
            desc: if all {
                "Let them go: they join the army again when you select all.".into()
            } else {
                format!("They hold this spot and shoot at what comes into range. Selecting all{}, a box or a mixed group leaves them out. Click one to give it an order or unlock it.", keys::cap(Action::Army).map_or(String::new(), |k| format!(" ({k})")))
            },
            ..Default::default()
        },
        Act::Cmd(Command::Lock { ids: units.iter().filter(|e| e.tac.lock == all).map(|e| e.id).collect(), on: !all }),
    );
    b.key = keys::cap(Action::Lock);
    b.sub = (held > 0).then(|| if all { "Locked".into() } else { format!("{held} of {}", units.len()) });
    b.on = all;
    out.push(b);
    let kit_ok = |e: &&Entity| {
        e.kit.is_none()
            && cat::role_of(e).is_empty()
            && cat::def_of(e).is_some_and(|d| d["fly"] != true && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "veh")))
    };
    if g.players[me].faction.has_trait("kits") && units.iter().any(|e| cat::role_of(e).is_empty() && cat::def_of(e).is_some_and(|d| d["fly"] != true && d["tags"].as_array().is_some_and(|t| t.iter().any(|v| v == "veh")))) {
        let ids: Vec<EntityId> = units.iter().filter(|e| kit_ok(e)).map(|e| e.id).collect();
        for kid in ["aps", "scout", "fix"].into_iter().filter(|_| !ids.is_empty() || !g.smart(me)) {
            let kd = &cat::cat().raw()["kits"][kid];
            let cost = cat::n(kd, "cost") as i32;
            let mut btn = Btn::txt(
                "kit",
                cat::s(kd, "name"),
                Tip {
                    title: cat::s(kd, "name").into(),
                    cls: format!("Vehicle kit · ${cost} each"),
                    desc: format!("{} One kit per vehicle.", cat::s(kd, "desc")),
                    ..Default::default()
                },
                Act::Cmd(Command::Kit { ids: ids.clone(), id: kid.into() }),
            );
            btn.sub = Some(price(cost));
            btn.cost = Some(cost);
            btn.off = ids.is_empty() || g.players[me].credits < cost;
            out.push(btn);
        }
    }
    // Kits made for one unit: the Optimus loadouts.
    for (kid, kd) in cat::cat().raw()["kits"].as_object().into_iter().flatten() {
        let Some(base) = kd["for"].as_str() else { continue };
        let ids: Vec<EntityId> = units.iter().filter(|e| e.kit.is_none() && e.catalog_id.as_deref() == Some(base)).map(|e| e.id).collect();
        if ids.is_empty() {
            continue;
        }
        let cost = cat::n(kd, "cost") as i32;
        let stats = kd["to"].as_str().and_then(|to| cat::cat().unit(to)).map(cat::stat_line).unwrap_or_default();
        let mut btn = Btn::txt(
            "kit",
            cat::s(kd, "name"),
            Tip {
                title: cat::s(kd, "name").into(),
                cls: format!("Loadout · ${cost} each"),
                desc: format!("{} One kit per robot, and it stays.", cat::s(kd, "desc")),
                stats,
                ..Default::default()
            },
            Act::Cmd(Command::Kit { ids, id: kid.clone() }),
        );
        btn.sub = Some(price(cost));
        btn.cost = Some(cost);
        btn.off = g.players[me].credits < cost;
        out.push(btn);
    }
    if units.iter().any(|e| cat::role_of(e) == "hauler") {
        out.push(Btn::txt(
            "gather",
            "Gather",
            Tip { title: "Gather supplies".into(), cls: "Hauler".into(), desc: "Collect from the nearest supply pile.".into(), ..Default::default() },
            Act::Haul,
        ));
    }
    // The helicopters of a night raid follow their own plan.
    if units.iter().any(|e| g.seats(e) > 0 && !e.tac.raid) {
        let craft = units.iter().filter(|e| g.seats(e) > 0).all(|e| faultline_core::sim::naval::is_naval(e));
        let ropes = units.iter().filter(|e| g.seats(e) > 0).all(|e| cat::def_of(e).is_some_and(|d| cat::n(d, "ropes") > 0.0));
        let load = crate::ops::can_load(m);
        let word = if load { "Load men" } else if ropes { "Rope down" } else { "Unload" };
        let mut b = Btn::txt(
            "unload",
            word,
            Tip {
                title: word.into(),
                cls: [if craft { "Landing craft" } else { "Transport" }.to_owned(), keys::hint(Action::Unload)].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "),
                desc: if craft {
                    "Everyone aboard goes down the ramp onto dry ground within 16 m. Right-click the craft with ground units selected to board them from the beach; send it to a point ashore and it lands them there."
                } else if load {
                    "The nearest soldiers with nothing to do within 45 m get in, and the helicopter comes to them. To choose who goes, select them together with the helicopter first."
                } else if ropes {
                    "Click where the men go down: it flies there and ropes everyone out. Press twice to let them out right here, even in flight. Over water only SEALs jump, the rest go to the nearest shore. To load it empty, press this button or select soldiers and right-click the helicopter."
                } else {
                    "Riders hop out here. Right-click the vehicle with infantry selected to load them; they fire out while on board."
                }
                .into(),
                req: if load || units.iter().any(|e| g.seats(e) > 0 && !g.occupants(e).is_empty()) { "" } else { "Nobody aboard." }.into(),
                ..Default::default()
            },
            Act::UnloadAll,
        );
        b.key = keys::cap(Action::Unload);
        b.off = !b.tip.req.is_empty();
        b.on = m.mode == Some(Mode::RopeDown);
        out.push(b);
    }
    let autos: Vec<&&Entity> = units.iter().filter(|e| autoload::has_auto(e)).collect();
    if !autos.is_empty() {
        let on = autos.iter().all(|e| autoload::is_on(e));
        let mut b = Btn::txt(
            "autotroops",
            "Auto troops",
            Tip {
                title: "Auto troops".into(),
                cls: [if on { "On" } else { "Off" }.to_owned(), keys::hint(Action::AutoTroops)].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "),
                desc: "Picks up idle infantry nearby, sets them down to fight when it is hit, and fetches them once it is quiet.".into(),
                ..Default::default()
            },
            Act::Cmd(Command::AutoTroops { ids: autos.iter().map(|e| e.id).collect(), on: !on }),
        );
        b.key = keys::cap(Action::AutoTroops);
        b.sub = Some(if on { "On" } else { "Off" }.into());
        b.on = on;
        out.push(b);
    }
    out.extend(edge_button(m, g, me, &units));
    out.extend(craft_button(m, g, me, &units));
    out
}

/// What only this general's units can do (`sim/edges.rs`).
fn edge_button(m: &Match, g: &faultline_core::Game, me: usize, units: &[&Entity]) -> Option<Btn> {
    let ids: Vec<EntityId> = units.iter().map(|e| e.id).collect();
    let e = g.edge_button(me, &ids)?;
    let (name, desc) = cat::general(&g.players[me].general).and_then(cat::edge)?;
    let tip = Tip {
        title: name.into(),
        cls: [e.state.clone(), keys::hint(Action::Edge)].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "),
        desc: desc.into(),
        req: e.why.into(),
        ..Default::default()
    };
    let act = if e.aim { Act::Mode(Mode::Edge) } else { Act::Cmd(Command::Edge { ids: e.ids, at: None, target: None, on: !e.on }) };
    let mut b = Btn::txt("edge", name, tip, act);
    b.key = keys::cap(Action::Edge);
    b.sub = Some(e.state).filter(|s| !s.is_empty());
    b.off = !e.why.is_empty();
    b.on = e.on || m.mode == Some(Mode::Edge);
    b.own = true;
    Some(b)
}

/// What its nation makes of the night and the weather (`sim/craft.rs`).
fn craft_button(m: &Match, g: &faultline_core::Game, me: usize, units: &[&Entity]) -> Option<Btn> {
    use faultline_core::sim::craft;
    let ids: Vec<EntityId> = units.iter().map(|e| e.id).collect();
    let c = g.craft_button(me, &ids)?;
    let (name, desc) = craft::words(c.kind);
    let tip = Tip {
        title: name.into(),
        cls: [c.state.clone(), keys::hint(Action::Craft)].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "),
        desc: desc.into(),
        req: c.why.into(),
        ..Default::default()
    };
    let aim = c.kind == craft::Kind::Flare;
    let act = if aim { Act::Mode(Mode::Craft) } else { Act::Cmd(Command::Craft { ids: c.ids, at: None, on: !c.on }) };
    let mut b = Btn::txt(c.kind.key(), name, tip, act);
    b.key = keys::cap(Action::Craft);
    b.sub = Some(c.state).filter(|s| !s.is_empty());
    b.off = !c.why.is_empty();
    b.on = c.on || m.mode == Some(Mode::Craft);
    b.own = true;
    Some(b)
}

/* ---------- bottom bar ---------- */

/// One panel standing on the bottom edge: its ground, and no clicks through it.
fn panel(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, r: Rect, id: &str, acc: Color32) {
    ui.interact(r, ui.scope_id().with(id), Sense::click_and_drag());
    m.hud.panels.push(r);
    // Runs past the screen edge, so only the upper corners are round.
    let g = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() + 10.0));
    theme::shadow(p, g, 8.0, -3.0, 18.0, hexa(0x000000a0));
    theme::vgrad(p, g, 8.0, &[(0.0, hexa(0x1a2430f2)), (0.45, hexa(0x0c1118f8)), (1.0, hexa(0x080c11fa))]);
    theme::ring(p, g, 8.0, 1.0, theme::line());
    let l = Rect::from_min_size(r.min + Vec2::new(8.0, 0.0), Vec2::new(r.width() - 16.0, 2.0));
    theme::hgrad(p, l, &[(0.0, Color32::TRANSPARENT), (0.2, theme::alpha(acc, 0.8)), (0.8, theme::alpha(acc, 0.8)), (1.0, Color32::TRANSPARENT)]);
}

/// Where each button stands, as (row, column), and how many columns that
/// takes. Orders keep one place whatever is selected; what a building trains
/// has the upper row, its research and upgrades the lower one.
fn places(buttons: &[Btn], room: Option<usize>) -> (usize, Vec<(usize, usize)>) {
    let order = |b: &Btn| match b.icon? {
        "amove" => Some((0, 0)),
        "fireat" => Some((0, 1)),
        "guard" => Some((0, 2)),
        "stop" => Some((0, 3)),
        "unload" => Some((0, 4)),
        "autotroops" if !buttons.iter().any(|b| b.icon == Some("gather")) => Some((0, 5)),
        "gather" => Some((0, 5)),
        "lock" => {
            let has = |i: &str| buttons.iter().any(|b| b.icon == Some(i));
            Some(match (has("unload"), has("gather") || has("autotroops")) {
                (false, _) => (0, 4),
                (true, false) => (0, 5),
                _ => (1, 4),
            })
        }
        "patrol" => {
            let has = |i: &str| buttons.iter().any(|b| b.icon == Some(i));
            Some(match (has("unload"), has("gather") || has("autotroops")) {
                (false, false) => (0, 5),
                (true, true) => (1, 5),
                _ => (1, 4),
            })
        }
        "edge" => Some((1, 3)),
        "recruit" => Some((1, 0)),
        "spot" | "sabotage" => Some((1, 1)),
        "disguise" => Some((1, 2)),
        _ => None,
    };
    let mut out = vec![(0, 0); buttons.len()];
    let units = buttons.iter().any(|b| b.icon == Some("stop"));
    if units {
        let mut taken: Vec<(usize, usize)> = Vec::new();
        for (b, at) in buttons.iter().zip(&mut out) {
            if let Some(c) = order(b) {
                *at = c;
                taken.push(c);
            }
        }
        let rest = buttons.iter().filter(|b| order(b).is_none()).count();
        let flat = room.is_some_and(|n| 6 + rest <= n) && taken.iter().all(|c| c.0 == 0);
        // Zones and what engineers lay go along the lower row, the rest along
        // the upper; whichever runs far ahead hands over to the other.
        let long = |b: &Btn| b.pic.is_some() || b.icon == Some("zone");
        for pics in [true, false] {
            for (_, at) in buttons.iter().zip(&mut out).filter(|(b, _)| order(b).is_none() && long(b) == pics) {
                let next = |row: usize, from: usize| (row, (from..).find(|c| !taken.contains(&(row, *c))).unwrap_or(0));
                let (up, low) = (next(0, 4), next(1, 0));
                *at = if flat {
                    up
                } else if pics && low.1 <= up.1 + 4 || !pics && low.1 < up.1 {
                    low
                } else {
                    up
                };
                taken.push(*at);
            }
        }
    } else {
        // What it builds in the upper row, research and upgrades in the
        // lower. A row that runs far ahead ends in the other.
        let n = buttons.len();
        let first = buttons.iter().take_while(|b| b.pic.is_some()).count();
        if room.is_some_and(|r| n < r) {
            // One row holds them all, with a plate between the two kinds.
            let apart = usize::from(first > 0 && first < n);
            out.iter_mut().enumerate().for_each(|(i, at)| *at = (0, i + if i < first { 0 } else { apart }));
            return (n + apart, out);
        }
        let cap = n.div_ceil(2).max(if first == 0 { 6 } else { first.clamp(8, room.map_or(11, |r| r.clamp(8, 11))) });
        for (i, at) in out.iter_mut().enumerate() {
            *at = if first == 0 || i < first {
                (i / cap, i % cap)
            } else if first > cap {
                (1, i - cap)
            } else if i - first < cap {
                (1, i - first)
            } else {
                (0, i - cap)
            };
        }
    }
    (out.iter().map(|c| c.1 + 1).max().unwrap_or(0), out)
}

/// The mouse and key list, for the first minute and a half of a match.
fn hints(p: &egui::Painter, m: &Match, left: f32, right: f32, bottom: f32) {
    if m.seconds() > 90.0 {
        return;
    }
    let ctx = p.ctx().clone();
    let list: Vec<(String, &str)> = if m.spectate {
        [("Middle drag", "pan"), ("Wheel", "zoom"), ("Alt middle drag", "rotate"), ("Click", "inspect a unit")].map(|(k, t)| (k.to_owned(), t)).to_vec()
    } else {
        let mut v = [("Click", "select"), ("Drag", "box select"), ("Shift", "add"), ("Ctrl click", "all of a type"), ("Right click", "order"), ("Shift right click", "queue"), ("Right drag", "aim"), ("Middle drag", "pan")]
            .map(|(k, t)| (k.to_owned(), t))
            .to_vec();
        v.push((format!("Ctrl {}", keys::groups()), "group"));
        v.extend(keys::cap(Action::CombatCam).map(|k| (k, "combat camera")));
        v
    };
    // Rows from the bottom up, centred in the gap between the panels.
    let made: Vec<(theme::Txt, theme::Txt, f32)> = list
        .iter()
        .map(|(k, t)| {
            let (kt, tt) = (txt(k, font(W::Mono, 10.5), theme::gold()), txt(t, font(W::Semi, 11.5), theme::tx()));
            let w = kt.size(&ctx).x + 12.0 + 5.0 + tt.size(&ctx).x;
            (kt, tt, w)
        })
        .collect();
    let max = right - left - 24.0;
    let mut rows: Vec<Vec<usize>> = vec![vec![]];
    let mut w = 0.0;
    for (i, x) in made.iter().enumerate() {
        if w + x.2 > max && w > 0.0 {
            rows.push(vec![]);
            w = 0.0;
        }
        rows.last_mut().unwrap().push(i);
        w += x.2 + 14.0;
    }
    let mut y = bottom - 8.0 - rows.len() as f32 * 22.0;
    for r in rows {
        let w: f32 = r.iter().map(|i| made[*i].2 + 14.0).sum::<f32>() - 14.0;
        let mut x = (left + right - w) / 2.0;
        p.rect_filled(Rect::from_min_size(pos2(x - 8.0, y - 1.0), Vec2::new(w + 16.0, 22.0)), 4.0, hexa(0x0b1016a8));
        for i in r {
            let (kt, tt, w) = &made[i];
            let kr = Rect::from_min_size(pos2(x, y + 2.0), Vec2::new(kt.size(&ctx).x + 12.0, 16.0));
            p.rect_filled(kr, 3.0, hex(0x05080b));
            theme::ring(p, kr, 3.0, 1.0, theme::line());
            kt.paint(p, kr.center(), Align2::CENTER_CENTER);
            tt.paint(p, pos2(kr.right() + 5.0, kr.center().y), Align2::LEFT_CENTER);
            x += w + 14.0;
        }
        y += 22.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn bottom_bar(
    ui: &mut egui::Ui,
    p: &egui::Painter,
    m: &mut Match,
    art: &mut Art,
    screen: Rect,
    sz: theme::Sizes,
    acc: Color32,
    buttons: &[Btn],
    rig: Rig,
) -> Option<(Rect, Tip)> {
    let ctx = ui.ctx().clone();
    let mut tip = None;
    if let Some((s, l)) = rig {
        return tray(ui, p, m, art, sz, acc, buttons, s, l);
    }
    let top = screen.bottom() - sz.bar;
    let side = sz.mini + 16.0;
    let mini_r = Rect::from_min_max(pos2(screen.left(), screen.bottom() - side), pos2(screen.left() + side, screen.bottom()));
    panel(ui, p, m, mini_r, "mini-panel", acc);
    if let Some(t) = minimap(ui, p, m, art, mini_r.shrink(8.0), rig) {
        tip = Some(t);
    }
    let pows = m.me_player().powers.clone();
    let pcols = 2usize.max(pows.len().div_ceil(2));
    let pow_w = if pows.is_empty() || m.spectate { 0.0 } else { pcols as f32 * sz.u + (pcols - 1) as f32 * sz.gap + 16.0 };
    let pow_r = Rect::from_min_max(pos2(screen.right() - pow_w, top), screen.max);
    if pow_w > 0.0 {
        panel(ui, p, m, pow_r, "power-panel", acc);
    }
    // The selection card stands beside the minimap, only while something is
    // selected: the picture and its facts, then the buttons it has.
    let (cols, cells) = places(buttons, None);
    let left = mini_r.right() + 8.0;
    let room = pow_r.left() - 8.0 - left;
    let gaps = cols.saturating_sub(1) as f32 * sz.gap + 16.0;
    // Many buttons on a narrow screen: smaller tiles, never over the powers.
    let u = if cols == 0 { sz.u } else { sz.u.min((room - 240.0 - gaps) / cols as f32).max(38.0) };
    let cmd_w = if cols == 0 { 0.0 } else { cols as f32 * u + gaps };
    let info_w = (room - cmd_w).min(sz.info);
    let info_r = Rect::from_min_max(pos2(left, top), pos2(left + info_w, screen.bottom()));
    let cmd_r = Rect::from_min_max(pos2(info_r.right(), top), pos2(info_r.right() + cmd_w, screen.bottom()));
    if m.sel.is_empty() {
        hints(p, m, left, pow_r.left() - 8.0, screen.bottom());
        // No card here now: the battlefield takes the space.
    } else {
        panel(ui, p, m, info_r.union(cmd_r), "sel-panel", acc);
        if let Some(t) = info_panel(ui, p, m, art, info_r, sz, acc, None) {
            tip = Some(t);
        }
    }
    // Command console.
    let grid = cmd_r.shrink(8.0);
    let mut pressed = None;
    for (i, (b, (row, col))) in buttons.iter().zip(&cells).enumerate() {
        let r = Rect::from_min_size(
            pos2(grid.left() + *col as f32 * (u + sz.gap), grid.top() + *row as f32 * (sz.u + sz.gap)),
            Vec2::new(u, sz.u),
        );
        let resp = ui.interact(r, ui.scope_id().with(("cb", i)), Sense::click());
        let flash = m.hud.flash.is_some_and(|(k, t)| k == i && t.elapsed().as_millis() < 250);
        draw_button(p, &ctx, art, r, b, resp.hovered() && !b.off, flash, acc, m.me_player().credits);
        if let Some(t) = clicked(ui, m, &mut pressed, i, b, r, &resp) {
            tip = Some(t);
        }
    }
    push(m, pressed);
    // Power tiles.
    if pow_w > 0.0 {
        let grid = pow_r.shrink(8.0);
        let mut arm = None;
        for (i, s) in pows.iter().enumerate() {
            let (row, col) = (i / pcols, i % pcols);
            let r = Rect::from_min_size(
                pos2(grid.left() + col as f32 * (sz.u + sz.gap), grid.top() + row as f32 * (sz.u + sz.gap)),
                Vec2::splat(sz.u),
            );
            let resp = ui.interact(r, ui.scope_id().with(("pw", i)), Sense::click());
            let (label, st) = power_state(m, s);
            let st = st.with(&label);
            let name = m.game().power_card(m.me, &s.id).map_or(s.id.as_str(), |d| cat::s(d, "name"));
            draw_power(p, &ctx, art, r, &s.id, name, i, st.locked, st.ready, st.armed, st.fresh, st.frac, st.label, resp.hovered(), acc);
            if resp.hovered() {
                tip = Some((r, power_tip(m, i, s)));
            }
            if resp.clicked() {
                crate::audio::play(crate::audio::Sfx::Click);
                arm = Some(s.id.clone());
            }
        }
        if let Some(id) = arm {
            arm_power(m, &id);
        }
    }
    tip
}

type Pressed = Option<(usize, Btn, bool)>;

/// What the mouse does on a command button: its tooltip, and what it presses.
fn clicked(ui: &egui::Ui, m: &mut Match, pressed: &mut Pressed, i: usize, b: &Btn, r: Rect, resp: &egui::Response) -> Option<(Rect, Tip)> {
    if resp.clicked() {
        *pressed = Some((i, b.clone(), ui.input(|i| i.modifiers.shift)));
    }
    if resp.secondary_clicked() {
        if let Some(a) = &b.alt {
            let mut bb = b.clone();
            bb.act = a.clone();
            bb.off = false;
            press(m, &bb, false);
        }
    }
    if let (true, Act::Cmd(Command::Firebase { building, to })) = (resp.hovered(), &b.act) {
        m.world.eyed_up = Some((*building, format!("{}_{to}", m.me_player().faction.key())));
    }
    resp.hovered().then(|| {
        let mut t = b.tip.clone();
        if let Some(k) = &b.key {
            if !t.cls.contains("Hotkey") {
                t.cls = if t.cls.is_empty() { format!("Hotkey {k}") } else { format!("{} · Hotkey {k}", t.cls) };
            }
        }
        (r, t)
    })
}

/// For pictures: presses the first `n` things the selected building can make.
pub fn make(m: &mut Match, n: usize) {
    for b in fill_panel(m).iter().filter(|b| b.pic.is_some() && !b.off).take(n) {
        press(m, b, false);
    }
}

fn push(m: &mut Match, pressed: Pressed) {
    let Some((i, b, shift)) = pressed else { return };
    if b.off {
        crate::audio::play(crate::audio::Sfx::Deny);
    } else {
        m.hud.flash = Some((i, Instant::now()));
        crate::audio::play(crate::audio::Sfx::Click);
    }
    press(m, &b, shift);
}

/// What a power's tile says, and how it stands.
fn power_state(m: &mut Match, s: &faultline_core::PowerSlot) -> (String, skin::PowerLook<'static>) {
    let g = m.src.game();
    let locked = g.power_locked(m.me, s);
    let ready = !locked && s.left == 0;
    let research = g.entities.values().find(|b| b.owner == m.me && b.research.as_ref().is_some_and(|r| r.id == s.id)).and_then(|b| b.research.clone());
    let armed = m.mode == Some(Mode::Power(s.id.clone()));
    // Flash once when a power becomes ready.
    let st = match m.hud.ready.iter_mut().find(|x| x.0 == s.id) {
        Some(x) => x,
        None => {
            m.hud.ready.push((s.id.clone(), ready, None));
            m.hud.ready.last_mut().unwrap()
        }
    };
    if ready && !st.1 {
        st.2 = Some(Instant::now());
    }
    st.1 = ready;
    let fresh = st.2.map(|t| t.elapsed().as_secs_f32()).filter(|t| *t < 1.2);
    let has_tech = g.has_completed_role(m.me, "tech");
    let researched = m.me_player().researched_powers.get(&s.id).copied().unwrap_or(false);
    let label = if locked {
        if m.me_player().captive_until > g.tick {
            theme::clock(crate::raids::captive_secs(m) as f64)
        } else if cat::power(&s.id).is_some_and(|d| d.get("gate").is_some()) {
            "Build".to_string()
        } else if s.tier > m.me_player().rank {
            format!("Rank {}", s.tier)
        } else if s.tier >= 2 && !has_tech && researched {
            "No tech".into()
        } else if let Some(r) = &research {
            format!("{}%", ((1.0 - r.ticks_left as f32 / r.ticks_total.max(1) as f32) * 100.0) as i32)
        } else {
            "Research".into()
        }
    } else if s.left > 0 {
        theme::clock(s.seconds_left())
    } else {
        String::new()
    };
    let frac = if let Some(r) = &research {
        r.ticks_left as f32 / r.ticks_total.max(1) as f32
    } else if locked {
        1.0
    } else if s.max > 0 {
        s.left as f32 / s.max as f32
    } else {
        0.0
    };
    (label, skin::PowerLook { locked: locked && research.is_none(), ready, armed, fresh, frac: frac.clamp(0.0, 1.0), label: "" })
}

fn power_tip(m: &Match, i: usize, s: &faultline_core::PowerSlot) -> Tip {
    let pdef = m.src.game().power_card(m.me, &s.id);
    let cls = if pdef.is_some_and(|d| d.get("sw").is_some()) {
        "Superweapon"
    } else if pdef.is_some_and(|d| d.get("gate").is_some()) {
        "Subversion"
    } else if i < 3 {
        "General's power"
    } else {
        "Faction power"
    };
    let key = u8::try_from(i).ok().filter(|i| *i < 9).map_or(String::new(), |i| keys::hint(Action::Power(i)));
    let rech = (s.max as f64 / 4.0 / faultline_core::TICKS_PER_SECOND as f64).round();
    Tip {
        title: pdef.map_or(s.id.as_str(), |d| cat::s(d, "name")).into(),
        cls: if key.is_empty() { cls.into() } else { format!("{cls} · {key}") },
        desc: format!("{} Recharge time {rech} s.", pdef.map_or("", |d| cat::s(d, "desc"))),
        req: if m.src.game().power_locked(m.me, s) { lock_text(m, s) } else { String::new() },
        ..Default::default()
    }
}

/// The bottom bar as a console: the map set, the tray of commands, the card
/// of what is selected, and the powers in their rack.
#[allow(clippy::too_many_arguments)]
fn tray(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, art: &mut Art, sz: theme::Sizes, acc: Color32, buttons: &[Btn], s: &Skin, l: &Lay) -> Option<(Rect, Tip)> {
    let mut tip = minimap(ui, p, m, art, l.map, Some((s, l)));
    s.scan(p, l.map, 0.03);
    let up = !m.hud.folded;
    if l.open {
        let (cols, cells) = places(buttons, Some(l.cols));
        // More buttons than fit: narrower tiles.
        let w = if cols > l.cols { ((l.well.width() - 4.0 * s.k + l.gap) / cols as f32 - l.gap).max(38.0) } else { l.tile.x };
        s.blanks(p, l, w, &cells);
        let mut pressed = None;
        for (i, (b, (row, col))) in buttons.iter().zip(&cells).enumerate() {
            let r = s.cell(l, w, *row, *col);
            let resp = ui.interact(r, ui.scope_id().with(("cb", i)), if up { Sense::click() } else { Sense::hover() });
            let flash = m.hud.flash.is_some_and(|(k, t)| k == i && t.elapsed().as_millis() < 140);
            let down = flash || !b.off && resp.is_pointer_button_down_on();
            s.tile(p, art, r, b, resp.hovered() && !b.off, down, acc, m.me_player().credits);
            if let Some(t) = clicked(ui, m, &mut pressed, i, b, r, &resp) {
                tip = Some(t);
            }
        }
        push(m, pressed);
        if !m.sel.is_empty() {
            if let Some(t) = info_panel(ui, p, m, art, l.card, sz, acc, Some(s)) {
                tip = Some(t);
            }
        }
    }
    if m.sel.is_empty() {
        hints(p, m, l.map.right() + 40.0, l.rack.x, l.money.top() - 14.0);
    }
    let pows = m.me_player().powers.clone();
    let mut arm = None;
    for (i, slot) in pows.iter().enumerate() {
        let r = s.mount(l, i, pows.len());
        // The column at the edge of the screen takes clicks right up to it.
        let to = if r.left() < l.rack.x { r.left() + 102.0 * s.k } else { r.right() };
        let hit = Rect::from_min_max(r.min + Vec2::new(4.0, 2.0) * s.k, pos2(to, r.top() + 60.0 * s.k));
        m.hud.panels.push(hit);
        let resp = ui.interact(hit, ui.scope_id().with(("pw", i)), Sense::click());
        let (label, st) = power_state(m, slot);
        let name = m.game().power_card(m.me, &slot.id).map_or(slot.id.as_str(), |d| cat::s(d, "name"));
        s.power(p, art, r, &slot.id, name, i, &st.with(&label), resp.hovered(), resp.is_pointer_button_down_on(), acc);
        if resp.hovered() {
            tip = Some((hit, power_tip(m, i, slot)));
        }
        if resp.clicked() {
            crate::audio::play(crate::audio::Sfx::Click);
            arm = Some(slot.id.clone());
        }
    }
    if let Some(id) = arm {
        arm_power(m, &id);
    }
    tip
}

#[allow(clippy::too_many_arguments)]
/// The second price: the material's mark and how much, its right end at `at`.
pub fn ore_tag(p: &egui::Painter, at: Pos2, (k, n, enough): (faultline_core::sim::Material, i32, bool)) -> Rect {
    let col = if enough { ore_color(k) } else { theme::bad() };
    let t = txt(&n.to_string(), font(W::Bold, 10.0), col);
    let w = t.size(p.ctx()).x + 20.0;
    let r = Rect::from_min_size(pos2(at.x - w, at.y), Vec2::new(w, 15.0));
    p.rect_filled(r, 4.0, hexa(0x000000c0));
    sites::mark(p, ore_site(k), pos2(r.left() + 8.5, r.center().y), 3.6, col);
    t.paint(p, pos2(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER);
    r
}
pub fn ore_color(k: faultline_core::sim::Material) -> Color32 {
    hex(if k == faultline_core::sim::Material::Metal { 0xa9d4ff } else { 0x86e6b0 })
}
pub fn ore_site(k: faultline_core::sim::Material) -> faultline_core::ObjectiveKind {
    if k == faultline_core::sim::Material::Metal { faultline_core::ObjectiveKind::Mine } else { faultline_core::ObjectiveKind::Fab }
}

fn draw_button(p: &egui::Painter, ctx: &egui::Context, art: &mut Art, r0: Rect, b: &Btn, hov: bool, flash: bool, acc: Color32, credits: i32) {
    let r = if flash {
        Rect::from_center_size(r0.center() + Vec2::new(0.0, 1.0), r0.size() * 0.96)
    } else if hov {
        r0.translate(Vec2::new(0.0, -2.0))
    } else {
        r0
    };
    let rad = 8.0;
    let poor = b.cost.is_some_and(|c| credits < c);
    if hov {
        theme::shadow(p, r, rad, 6.0, 16.0, theme::mix(acc, Color32::BLACK, 0.65));
    } else {
        theme::shadow(p, r, rad, 3.0, 6.0, hexa(0x000000aa));
    }
    let dim = if b.off { 0.4 } else { 1.0 };
    if let Some(pic) = &b.pic {
        p.rect_filled(r, rad, hex(0x05080b));
        if let Some(tex) = art.any(ctx, pic) {
            let tint = if b.off { Color32::from_gray(60) } else { Color32::WHITE };
            theme::cover_zoom(p, r, rad, &tex, if hov { 1.08 } else { 1.0 }, tint);
        } else {
            theme::vgrad(p, r, rad, &[(0.0, hex(0x2a3440)), (1.0, hex(0x11161c))]);
        }
        // Conic sweep while training.
        if b.queued > 0 {
            pie(p, r, rad, b.progress, Color32::TRANSPARENT, hexa(0x000000a0));
        }
        // Name with a dark fade under it.
        let nt = theme::caption(&b.label, W::Semi, 10.0, if b.off { hex(0x8a96a2) } else if b.own { theme::gold() } else { hex(0xeef3f7) }, r.width() - 4.0, ctx);
        let ns = nt.size(ctx);
        let band = Rect::from_min_max(pos2(r.left(), r.bottom() - ns.y - 15.0), r.max);
        theme::vgrad(p, band, 0.0, &[(0.0, Color32::TRANSPARENT), (0.55, hexa(0x000000e6)), (1.0, hexa(0x000000e6))]);
        let clip = p.with_clip_rect(r);
        theme::paint_shadowed(&clip, &nt, pos2(r.center().x, r.bottom() - 3.0), Align2::CENTER_BOTTOM);
        if let Some(c) = b.cost {
            let ct = theme::fit_line(txt(&price(c), font(W::Bold, 10.0), if poor { theme::bad() } else { theme::gold() }), r.width() - if b.key.is_some() { 32.0 } else { 16.0 }, ctx);
            let cs = ct.size(ctx);
            let cr = Rect::from_min_size(pos2(r.right() - 3.0 - cs.x - 8.0, r.top() + 3.0), Vec2::new(cs.x + 8.0, 15.0));
            p.rect_filled(cr, 4.0, hexa(0x000000c0));
            theme::ring(p, cr, 4.0, 1.0, if poor { hexa(0xf0554560) } else { hexa(0xffd04040) });
            ct.paint(p, cr.center(), Align2::CENTER_CENTER);
            if poor && theme::shapes() {
                p.line_segment([cr.left_center(), cr.right_center()], Stroke::new(1.5, Color32::WHITE));
            }
        }
        if let Some(o) = b.ore {
            ore_tag(p, pos2(r.right() - 3.0, r.top() + 20.0), o);
        }
        // Comes in twos.
        if let (Some(n), Act::Train(..)) = (&b.sub, &b.act) {
            let nt = txt(n, font(W::Heavy, 13.0), Color32::WHITE);
            let nr = Rect::from_min_size(pos2(r.right() - 20.0, r.top() + if b.ore.is_some() { 37.0 } else { 20.0 }), Vec2::new(17.0, 17.0));
            p.rect_filled(nr, 4.0, hexa(0x000000c0));
            nt.paint(p, nr.center(), Align2::CENTER_CENTER);
        }
        if b.queued > 0 {
            let qt = txt(&format!("×{}", b.queued), font(W::Heavy, 11.0), hex(0x1a1204));
            let qs = qt.size(ctx) + Vec2::new(8.0, 1.0);
            let qr = Rect::from_min_size(r.min + Vec2::new(3.0, 19.0), qs);
            p.rect_filled(qr, 4.0, theme::gold());
            qt.paint(p, qr.center(), Align2::CENTER_CENTER);
            let pr = Rect::from_min_size(pos2(r.left(), r.bottom() - 3.0), Vec2::new(r.width() * b.progress, 3.0));
            theme::glow(p, pr, 0.0, 8.0, theme::alpha(theme::gold(), 0.6));
            p.rect_filled(pr, 0.0, theme::gold());
        }
    } else {
        let (a, bcol, c) = if b.on {
            (hex(0x5a4a1c), hex(0x2a2412), hex(0x15120a))
        } else {
            (hex(0x33465a), hex(0x1a2430), hex(0x10161d))
        };
        let top = r.center_top();
        theme::shade(p, r, rad, 10, |q| {
            let d = ((q.x - top.x) / (r.width() * 1.2)).hypot((q.y - top.y) / (r.height() * 0.9));
            let col = if d < 0.55 { theme::mix(a, bcol, d / 0.55) } else { theme::mix(bcol, c, (d - 0.55) / 0.45) };
            theme::mix(col, Color32::BLACK, 1.0 - dim)
        });
        let lt = theme::caption(&b.label, W::Bold, 9.0, if b.off { hex(0x8a96a2) } else if b.on { theme::gold() } else { hex(0xeef3f7) }, r.width() - 5.0, ctx);
        let ls = lt.size(ctx);
        let st = b.sub.as_ref().map(|s| txt(s, font(W::Bold, 9.5), if poor { theme::bad() } else { theme::gold() }));
        let ss = st.as_ref().map_or(Vec2::ZERO, |t| t.size(ctx));
        // A three-line name takes its room from the icon.
        let ic_size = sz_icon(r).min(r.height() - ls.y - ss.y - 10.0).max(12.0);
        let total = ic_size + 2.0 + ls.y + if st.is_some() { 2.0 + ss.y } else { 0.0 };
        let mut y = r.center().y - total / 2.0;
        let icol = if b.on {
            theme::gold()
        } else if hov {
            Color32::WHITE
        } else {
            acc
        };
        if let Some(tex) = b.icon.and_then(|n| art.icons.icon(ctx, n)) {
            let s = if hov { ic_size * 1.12 } else { ic_size };
            let ir = Rect::from_center_size(pos2(r.center().x, y + ic_size / 2.0), Vec2::splat(s));
            theme::glow(p, ir.shrink(s * 0.2), s * 0.3, 8.0, theme::alpha(icol, 0.35 * dim));
            let tint = theme::mix(icol, Color32::BLACK, 1.0 - dim);
            p.image(tex.id(), ir.translate(Vec2::new(0.0, 1.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), hexa(0x00000099));
            p.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
        }
        y += ic_size + 2.0;
        lt.paint(p, pos2(r.center().x, y), Align2::CENTER_TOP);
        y += ls.y + 2.0;
        if let Some(t) = st {
            t.paint(p, pos2(r.center().x, y), Align2::CENTER_TOP);
        }
        if let Some(o) = b.ore {
            ore_tag(p, pos2(r.right() - 3.0, r.top() + if b.off { 18.0 } else { 3.0 }), o);
        }
    }
    // Gloss and edges (::before).
    let gloss = Rect::from_min_max(r.min, pos2(r.right(), r.top() + r.height() * 0.5));
    theme::vgrad(p, gloss, rad, &[(0.0, hexa(0xffffff22)), (0.6, hexa(0xffffff05)), (1.0, hexa(0xffffff00))]);
    p.line_segment([r.left_top() + Vec2::new(rad, 1.0), r.right_top() + Vec2::new(-rad, 1.0)], Stroke::new(1.0, hexa(0xffffff33)));
    if b.on {
        theme::ring(p, r, rad, 1.0, theme::gold());
        theme::outline(p, r, rad, 2.0, hexa(0xffd040b0));
        theme::glow(p, r, rad, 18.0, hexa(0xffd04060));
    } else if hov {
        theme::ring(p, r, rad, 1.0, acc);
        theme::outline(p, r, rad, 2.0, theme::alpha(acc, 0.7));
    } else {
        theme::ring(p, r, rad, 1.0, hexa(0xffffff1a));
        theme::outline(p, r, rad, 1.0, Color32::BLACK);
    }
    if flash {
        theme::outline(p, r, rad, 2.0, Color32::WHITE);
    }
    if b.off {
        if let Some(lk) = art.icons.lock(ctx) {
            // On text buttons the lock sits in the corner so the name stays readable.
            let lr = if b.pic.is_some() {
                // Between the price and the name, however many lines it has.
                let nh = theme::caption(&b.label, W::Semi, 10.0, Color32::WHITE, r.width() - 4.0, ctx).size(ctx).y;
                let (a, z) = (r.top() + 18.0, r.bottom() - 3.0 - nh);
                Rect::from_center_size(pos2(r.center().x, (a + z) / 2.0), Vec2::splat((z - a - 1.0).clamp(9.0, 18.0)))
            } else {
                Rect::from_center_size(pos2(r.right() - 10.0, r.top() + 10.0), Vec2::splat(13.0))
            };
            p.image(lk.id(), lr.translate(Vec2::new(0.0, 1.0)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), hexa(0x000000cc));
            p.image(lk.id(), lr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), hex(0xd8e0e8));
        }
    }
    if let Some(k) = &b.key {
        theme::keycap(p, r.min + Vec2::new(3.0, 3.0), k);
    }
}

fn sz_icon(r: Rect) -> f32 {
    r.width() * 0.34
}

/// Conic overlay: the first `done` fraction (clockwise from the top) in
/// `a`, the rest in `b`, clipped to the rounded rect.
pub fn pie(p: &egui::Painter, r: Rect, rad: f32, done: f32, a: Color32, b: Color32) {
    let c = r.center();
    let path = theme::rrect_path(r, rad);
    // Densify the outline so colour changes land close to the right angle.
    let mut pts = Vec::new();
    for i in 0..path.len() {
        let (p0, p1) = (path[i], path[(i + 1) % path.len()]);
        let n = (((p1 - p0).length() / 3.0).ceil() as usize).max(1);
        for k in 0..n {
            pts.push(p0 + (p1 - p0) * (k as f32 / n as f32));
        }
    }
    let ang = |q: Pos2| {
        let v = q - c;
        let a = v.x.atan2(-v.y);
        if a < 0.0 {
            a + std::f32::consts::TAU
        } else {
            a
        }
    };
    let lim = done.clamp(0.0, 1.0) * std::f32::consts::TAU;
    let mut mesh = egui::Mesh::default();
    for i in 0..pts.len() {
        let (p0, p1) = (pts[i], pts[(i + 1) % pts.len()]);
        let mid = ang(p0 + (p1 - p0) * 0.5);
        let col = if mid < lim { a } else { b };
        if col.a() == 0 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(c, col);
        mesh.colored_vertex(p0, col);
        mesh.colored_vertex(p1, col);
        mesh.add_triangle(base, base + 1, base + 2);
    }
    p.add(egui::Shape::mesh(mesh));
}

#[allow(clippy::too_many_arguments)]
fn draw_power(
    p: &egui::Painter,
    ctx: &egui::Context,
    art: &mut Art,
    r0: Rect,
    id: &str,
    name: &str,
    i: usize,
    locked: bool,
    ready: bool,
    armed: bool,
    fresh: Option<f32>,
    frac: f32,
    label: &str,
    hov: bool,
    acc: Color32,
) {
    let r = if hov { r0.translate(Vec2::new(0.0, -2.0)) } else { r0 };
    let rad = 8.0;
    theme::shadow(p, r, rad, 3.0, 6.0, hexa(0x000000aa));
    if armed || ready {
        theme::glow(p, r, rad, if armed { 18.0 } else { 12.0 }, if armed { hexa(0xffd040c0) } else { hexa(0xffd04050) });
    }
    p.rect_filled(r, rad, hex(0x05080b));
    if let Some(tex) = art.any(ctx, &format!("p_{id}")) {
        let tint = if locked { Color32::from_gray(120) } else { Color32::WHITE };
        theme::cover_zoom(p, r, rad, &tex, if hov { 1.08 } else { 1.0 }, tint);
    }
    if locked {
        p.rect_filled(r, rad, hexa(0x10161d50));
    } else if !ready {
        pie(p, r, rad, frac, hexa(0x000000a8), hexa(0x00000020));
    }
    let nc = if ready && !armed { theme::gold() } else if locked { hex(0x9aa7b4) } else { Color32::WHITE };
    let nt = theme::caption(name, W::Semi, 9.5, nc, r.width() - 5.0, ctx);
    let ns = nt.size(ctx);
    let band = Rect::from_min_max(pos2(r.left(), r.bottom() - ns.y - 12.0), r.max);
    theme::vgrad(p, band, 0.0, &[(0.0, Color32::TRANSPARENT), (0.5, hexa(0x000000d8)), (1.0, hexa(0x000000e6))]);
    theme::paint_shadowed(p, &nt, pos2(r.center().x, r.bottom() - 3.0), Align2::CENTER_BOTTOM);
    if locked {
        // Beside the key: a flask when it only needs research, else what it
        // is waiting for. The picture and the name stay clear.
        let end = pos2(r.right() - 4.0, r.top() + 10.0);
        if label == "Research" {
            if let Some(tex) = art.icons.icon(ctx, "research") {
                let ir = Rect::from_center_size(end - Vec2::new(7.0, 0.0), Vec2::splat(15.0));
                p.rect_filled(ir.expand(1.5), 4.0, hexa(0x000000b0));
                p.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), hex(0xd8e0e8));
            }
        } else {
            let lt = theme::fit_line(txt(label, font(W::Bold, 8.5), hex(0xd8e0e8)), r.width() - 30.0, ctx);
            let ls = lt.size(ctx);
            p.rect_filled(Rect::from_min_max(pos2(end.x - ls.x - 3.0, end.y - 7.0), pos2(end.x + 1.0, end.y + 7.0)), 4.0, hexa(0x000000b0));
            lt.paint(p, end - Vec2::new(1.0, 0.0), Align2::RIGHT_CENTER);
        }
    } else if !label.is_empty() {
        // Clear of the key on the left.
        let (a, z) = (r.left() + 23.0, r.right() - 3.0);
        let lt = theme::fit_line(txt(label, font(W::Heavy, 15.0), Color32::WHITE), z - a, ctx);
        theme::paint_shadowed(p, &lt, pos2((a + z) / 2.0, (r.top() + band.top() + 12.0) / 2.0), Align2::CENTER_CENTER);
    }
    let gloss = Rect::from_min_max(r.min, pos2(r.right(), r.top() + r.height() * 0.5));
    theme::vgrad(p, gloss, rad, &[(0.0, hexa(0xffffff22)), (0.6, hexa(0xffffff05)), (1.0, hexa(0xffffff00))]);
    if ready {
        theme::ring(p, r, rad, 2.0, hexa(0xffd040d0));
    } else if hov {
        theme::ring(p, r, rad, 1.0, acc);
        theme::outline(p, r, rad, 2.0, theme::alpha(acc, 0.7));
    } else {
        theme::ring(p, r, rad, 1.0, hexa(0xffffff1a));
    }
    theme::outline(p, r, rad, 1.0, Color32::BLACK);
    if let Some(t) = fresh {
        let k = 1.0 - t / 1.2;
        theme::outline(p, r, rad, 2.0, theme::alpha(theme::gold(), k));
        theme::glow(p, r, rad, 26.0, theme::alpha(theme::gold(), k * 0.8));
    }
    if armed {
        // Running gold border.
        let time = ctx.input(|i| i.time) as f32;
        let a0 = (time / 1.2).fract();
        let path = theme::rrect_path(r.shrink(1.0), rad);
        let n = path.len();
        let start = (a0 * n as f32) as usize;
        let seg: Vec<Pos2> = (0..n / 3).map(|k| path[(start + k) % n]).collect();
        p.add(egui::Shape::line(seg, Stroke::new(2.0, theme::gold())));
        ctx.request_repaint();
    }
    if let Some(k) = u8::try_from(i).ok().filter(|i| *i < 9).and_then(|i| keys::cap(Action::Power(i))) {
        theme::keycap(p, r.min + Vec2::new(3.0, 3.0), &k);
    }
}

/// Your own buildings can be sold; derricks and civilian ones cannot.
fn sellable(m: &Match, o: &Entity) -> bool {
    !m.spectate && o.owner == m.me && o.kind == EntityKind::Building && cat::role_of(o) != "derrick" && cat::def_of(o).is_none_or(|d| d["civ"].is_null())
}

/// What `Game::sell` would pay for it now.
fn sell_value(o: &Entity) -> i32 {
    let cost = cat::def_of(o).and_then(|d| d["cost"].as_f64()).unwrap_or(f64::from(o.spec.cost));
    let back = (cost * 0.5 * f64::from(o.hp.max(0)) / f64::from(o.spec.hp.max(1))).round() as i32;
    back + o.production.iter().map(|p| p.cost_paid).sum::<i32>()
}

#[allow(clippy::too_many_arguments)]
fn info_panel(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, art: &mut Art, r: Rect, sz: theme::Sizes, acc: Color32, metal: Option<&Skin>) -> Option<(Rect, Tip)> {
    let ctx = ui.ctx().clone();
    let inner = if metal.is_some() { r.shrink(3.0) } else { Rect::from_min_max(r.min + Vec2::new(12.0, 8.0), r.max - Vec2::new(12.0, 8.0)) };
    let (tx, dim) = (theme::tx(), theme::dim());
    let g = m.src.game();
    let es: Vec<&Entity> = m.sel.iter().filter_map(|id| g.entities.get(id)).collect();
    let one = if es.len() == 1 { Some(es[0]) } else { None };
    // Portrait.
    let mut x = inner.left();
    // A group has no picture: its types fill the card.
    if let (true, Some(o)) = (sz.portrait, one) {
        let side = inner.height().min(inner.width() * 0.33);
        let wide = if metal.is_some() { inner.height() * 1.18 } else { side };
        let pr = Rect::from_min_size(inner.min, Vec2::new(wide, side));
        if metal.is_none() {
            theme::outline(p, pr, 8.0, 2.0, theme::line());
            theme::outline(p, pr, 8.0, 1.0, Color32::BLACK);
        }
        theme::radial(p, pr, 8.0, Vec2::new(0.5, 0.4), hex(0x1c2733), hex(0x06090d), side * 0.7);
        if let Some(d) = cat::def_of(o) {
            if let Some(tex) = art.any(&ctx, &cat::pic_id(d)) {
                theme::cover(p, if metal.is_some() { pr.shrink(3.0) } else { pr }, if metal.is_some() { 0.0 } else { 8.0 }, &tex, Color32::WHITE);
            }
            if o.owner != m.me {
                let fade = Rect::from_min_max(pos2(pr.left(), pr.top() + side * 0.6), pr.max);
                theme::vgrad(p, fade, 8.0, &[(0.0, Color32::TRANSPARENT), (1.0, hexa(0x000000cc))]);
                let name = m.seats.get(o.owner).map_or("Neutral".to_string(), |s| s.name.clone());
                let whose = theme::lifted(crate::world::player_color(m, o.owner));
                txt(&name, font(W::Semi, 10.0), whose).spaced(0.1).upper().width(side - 12.0).paint(p, pos2(pr.left() + 6.0, pr.bottom() - 4.0), Align2::LEFT_BOTTOM);
            }
        }
        if let Some(s) = metal {
            s.frame(p, "rim", pr, Color32::WHITE);
            if o.kind == EntityKind::Unit {
                s.stripes(p, pr.left_top() + Vec2::new(9.0, 9.0), o.vet.min(3));
            }
        }
        x = pr.right() + 10.0;
    }
    // Sell stands in one place for every building, away from the orders.
    let mut sell = None;
    if let Some(o) = one.filter(|o| sellable(m, o)) {
        let r = if x > inner.left() {
            let (side, foot) = (x - 10.0 - inner.left(), inner.top() + if metal.is_some() { inner.height() } else { x - 10.0 - inner.left() });
            Rect::from_min_size(pos2(inner.left(), foot - 24.0), Vec2::new(side, 24.0)).shrink2(if metal.is_some() { Vec2::new(4.0, 0.0) } else { Vec2::ZERO }).translate(Vec2::new(0.0, if metal.is_some() { -4.0 } else { 0.0 }))
        } else {
            Rect::from_min_max(inner.max - Vec2::new(120.0, 24.0), inner.max)
        };
        let back = sell_value(o);
        let hq = cat::role_of(o) == "hq" && o.construction.is_none();
        let asked = m.hud.sell_asked.is_some_and(|(id, t)| id == o.id && t.elapsed().as_secs_f32() < 4.0);
        let resp = ui.interact(r, ui.scope_id().with("sell"), Sense::click());
        let word = if o.construction.is_some() { "Cancel" } else { "Sell" };
        let label = if asked { "Click again to sell".to_owned() } else { format!("{word}  +{}", price(back)) };
        if let Some(s) = metal {
            s.frame(p, if resp.is_pointer_button_down_on() || asked { "key_in" } else { "key" }, r, if asked { hex(0xff9080) } else { Color32::WHITE });
            if asked || resp.hovered() {
                theme::ring(p, r.shrink(1.0), 3.0, 1.5, theme::bad());
            }
        } else {
            p.rect_filled(r, 5.0, if asked { hexa(0x8a2018f0) } else if resp.hovered() { hexa(0x2a3a4af4) } else { hexa(0x10161de0) });
            theme::ring(p, r, 5.0, 1.0, if asked || resp.hovered() { theme::bad() } else { theme::line() });
        }
        theme::fit_line(txt(&label, font(W::Bold, 11.0), tx), r.width() - 8.0, &ctx).paint(p, r.center(), Align2::CENTER_CENTER);
        let tip = resp.hovered().then(|| {
            (
                r,
                Tip {
                    title: if o.construction.is_some() { "Cancel construction" } else { "Sell" }.into(),
                    cls: "Structure".into(),
                    desc: format!(
                        "{} You get back {}: half its price, less for damage, and what its queue has paid.{}",
                        if o.construction.is_some() { "Tear down the unfinished building." } else { "Demolish this building." },
                        price(back),
                        if hq { " The headquarters asks for a second click." } else { "" }
                    ),
                    ..Default::default()
                },
            )
        });
        sell = Some((o.id, resp.clicked(), hq && !asked, tip));
    }
    if let Some((id, true, ask, _)) = sell {
        if ask {
            m.hud.sell_asked = Some((id, Instant::now()));
        } else {
            crate::audio::play(crate::audio::Sfx::Click);
            m.hud.sell_asked = None;
            if m.submit(Command::Sell { building: id }) {
                m.sel.clear();
            }
            return None;
        }
    }
    let g = m.src.game();
    let data = Rect::from_min_max(pos2(x, inner.top()), inner.max);
    let mut y = data.top();
    let mut tip = sell.and_then(|s| s.3);
    // Name and class. The card shows what fits of the description, the
    // pointer over it brings up the rest.
    if let Some(d) = one.and_then(cat::def_of) {
        if ui.interact(data, ui.scope_id().with("about"), Sense::hover()).hovered() {
            tip = Some((data, Tip { title: cat::s(d, "name").into(), cls: cat::s(d, "cls").into(), desc: cat::s(d, "desc").into(), ..Default::default() }));
        }
    }
    let (name, cls) = if let Some(o) = one {
        let d = cat::def_of(o);
        let name = d.map_or("Unit", |d| cat::s(d, "name")).to_owned();
        let mut cls = d.map_or("", |d| cat::s(d, "cls")).to_owned();
        if o.vet > 0 && o.kind == EntityKind::Unit {
            // The console has the health figures on this line; what the unit
            // is stands in the tooltip.
            if metal.is_some() {
                cls.clear();
            } else {
                cls += " · ";
            }
            cls += &format!("{} “{}”", faultline_core::RANKS[usize::from(o.vet.min(3))].0, crate::career::callsign(o.id));
            if o.kills > 0 {
                cls += &format!(" · {} kill{}", o.kills, if o.kills == 1 { "" } else { "s" });
            }
        }
        (name, cls)
    } else {
        let mut types: Vec<&str> = es.iter().filter_map(|e| e.catalog_id.as_deref()).collect();
        types.sort();
        types.dedup();
        (format!("{} selected", es.len()), format!("{} {}", types.len(), if types.len() == 1 { "type" } else { "types" }))
    };
    let (hp, mx) = es.iter().fold((0i64, 0i64), |(a, b), e| (a + i64::from(e.hp.max(0)), b + i64::from(e.spec.hp)));
    let k = if mx > 0 { hp as f32 / mx as f32 } else { 0.0 };
    // How full the transports among them are.
    let (used, room) = es.iter().filter(|e| e.owner == m.me && e.kind == EntityKind::Unit).map(|e| (g.seats_used(e), g.seats(e))).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let aboard = if room > 0 { format!(" · {used} / {room} aboard") } else { String::new() };
    let cls = if one.is_some() { cls } else { format!("{cls} · {:.0}% health{aboard}", k * 100.0) };
    // A group on the console has both on one line, which leaves its types more room.
    let beside = (metal.is_some() && one.is_none()).then(|| txt(&cls, font(W::Semi, 11.0), acc));
    let taken = beside.as_ref().map_or(0.0, |t| t.size(&ctx).x + 8.0);
    let nr = theme::fit_line(txt(&name, font(W::Bold, 17.0), tx).spaced(0.02), data.width() - taken, &ctx).paint(p, pos2(data.left(), y), Align2::LEFT_TOP);
    y = nr.bottom() + 1.0;
    if let Some(t) = &beside {
        t.paint(p, pos2(data.right(), nr.bottom() - 2.0), Align2::RIGHT_BOTTOM);
    }
    // On the console the figures stand beside the class, over a thin bar.
    let mut room = data.width();
    if one.is_some() && metal.is_some() {
        let ht = txt(&format!("{} / {}", theme::thousands(hp), theme::thousands(mx)), font(W::Bold, 11.0), tx);
        room -= ht.paint(p, pos2(data.right(), y), Align2::RIGHT_TOP).width() + 8.0;
    }
    if !cls.is_empty() && beside.is_none() {
        let t = theme::fit_line(txt(&cls, font(W::Semi, 11.0), acc), room, &ctx);
        y = t.paint(p, pos2(data.left(), y), Align2::LEFT_TOP).bottom() + if metal.is_some() { 2.0 } else { 4.0 };
    }
    // Health bar: figures for one, just the share for a group.
    let hh = if metal.is_some() { 8.0 } else if one.is_some() { 13.0 } else { 6.0 };
    let hr = Rect::from_min_size(pos2(data.left(), y), Vec2::new(data.width(), hh));
    if let Some(s) = metal {
        s.bar(p, hr, k, theme::hp_col(k), None);
        theme::hp_notches(p, hr);
    } else {
        p.rect_filled(hr, hh / 2.0, hex(0x04070a));
        theme::outline(p, hr, hh / 2.0, 1.0, hexa(0xffffff10));
        let fill = Rect::from_min_size(hr.min, Vec2::new(hr.width() * k, hh));
        if fill.width() > 1.0 {
            p.rect_filled(fill, hh / 2.0, theme::hp_col(k));
            theme::vgrad(p, fill, hh / 2.0, &[(0.0, hexa(0xffffff40)), (0.6, hexa(0x00000000))]);
        }
        if one.is_some() {
            theme::hp_notches(p, hr);
            let ht = txt(&format!("{} / {}", theme::thousands(hp), theme::thousands(mx)), font(W::Bold, 9.5), Color32::WHITE).spaced(0.06);
            theme::paint_shadowed(p, &ht, hr.center(), Align2::CENTER_CENTER);
        }
    }
    // High ground: a ground unit up on a hill sees further and has the edge
    // in direct-fire fights with anything below it.
    if let Some(o) = one {
        if let Some(h) = g.terrain_height_at(o.x, o.z) {
            if let Some(edge) = crate::world::high_ground(o, h, g.table_level()) {
                let t = edge.chip_text();
                let tt = theme::fit_line(txt(&t, font(W::Bold, 10.0), hex(0x1a1204)).spaced(0.08), data.width() - 16.0, &ctx);
                let sz = tt.size(&ctx);
                // Beside the health bar when it fits, else on a row of its own.
                let beside = hr.right() + 10.0 + sz.x + 16.0 < data.right();
                let at = if beside { pos2(hr.right() + 10.0, hr.center().y - (sz.y + 6.0) / 2.0) } else { pos2(data.left(), hr.bottom() + 4.0) };
                let chip = Rect::from_min_size(at, Vec2::new(sz.x + 16.0, sz.y + 6.0));
                p.rect_filled(chip, chip.height() / 2.0, theme::gold());
                tt.paint(p, chip.center(), Align2::CENTER_CENTER);
                if !beside {
                    y = chip.bottom();
                }
            }
        }
    }
    y = y.max(hr.bottom()) + 5.0;
    if let Some(o) = one {
        let d = cat::def_of(o);
        // Who is inside.
        let seats = g.seats(o);
        if seats > 0 && o.owner == m.me {
            let inside = g.occupants(o);
            let mut cx = data.left();
            let step = 50f32.min((data.width() + 4.0) / inside.len().max(1) as f32);
            if inside.is_empty() {
                txt("Empty", font(W::Regular, 11.0), dim).paint(p, pos2(cx, y), Align2::LEFT_TOP);
                y += 16.0;
            } else {
                let mut out = None;
                for uid in inside {
                    let Some(u) = g.entities.get(&uid) else { continue };
                    let cr = Rect::from_min_size(pos2(cx, y), Vec2::new(step - 4.0, 36.0));
                    let resp = ui.interact(cr, ui.scope_id().with(("ci", uid)), Sense::click());
                    let ud = cat::def_of(u);
                    p.rect_filled(cr, 5.0, hex(0x05080b));
                    if let Some(tex) = ud.and_then(|d| art.any(&ctx, &cat::pic_id(d))) {
                        theme::cover(p, cr, 5.0, &tex, Color32::WHITE);
                    }
                    let k = u.hp as f32 / u.spec.hp.max(1) as f32;
                    p.rect_filled(Rect::from_min_size(cr.min, Vec2::new(cr.width() * k, 3.0)), 0.0, theme::hp_col(k));
                    if step > 40.0 {
                        let nb = Rect::from_min_max(pos2(cr.left(), cr.bottom() - 11.0), cr.max);
                        p.rect_filled(nb, 0.0, hexa(0x000000aa));
                        let name = ud.map_or("", |d| cat::s(d, "name"));
                        // "Delta Force" is Delta, "Navy SEALs" are SEALs.
                        let mut words = name.split_whitespace();
                        let short = match (words.next(), words.next_back()) {
                            (Some(first), Some("Force" | "Team" | "Pair" | "Section" | "Patrol" | "Brigade" | "Corps" | "Assault")) => first,
                            (_, Some(last)) if name.len() > 9 => last,
                            _ => name,
                        };
                        txt(short, font(W::Regular, 8.5), theme::tx()).width(step - 6.0).paint(p, pos2(cr.left() + 3.0, cr.bottom()), Align2::LEFT_BOTTOM);
                    }
                    theme::outline(p, cr, 5.0, 2.0, if resp.hovered() { acc } else { theme::line() });
                    if resp.hovered() {
                        tip = Some((cr, Tip { title: ud.map_or("", |d| cat::s(d, "name")).into(), desc: "Click to let him out here.".into(), ..Default::default() }));
                    }
                    if resp.clicked() {
                        out = Some(uid);
                    }
                    cx += step;
                }
                if let Some(u) = out {
                    let carrier = o.id;
                    m.submit(Command::Unload { carrier, one: Some(u) });
                    return None;
                }
                y += 40.0;
            }
        }
        // Stat chips.
        let mut chips: Vec<(String, String)> = Vec::new();
        if o.owner == m.me {
            chips.extend(crate::ops::chips(g, o));
        }
        if seats > 0 && o.owner == m.me {
            chips.push(("On board".into(), format!("{} / {}", g.seats_used(o), seats)));
        }
        if let Some(d) = d {
            let w = &d["w"];
            if w.is_object() {
                let burst = w["burst"].as_f64().map_or(String::new(), |b| format!(" ×{b}"));
                if o.tac.laden {
                    chips.push(("Firing".into(), "The men aboard".into()));
                } else {
                    chips.push((cat::weapon_type(cat::s(w, "type")).into(), format!("{}{}", cat::n(w, "dmg"), burst)));
                    chips.push(("Range".into(), format!("{}", cat::n(w, "range"))));
                }
                if cat::n(w, "hill") > 0.0 {
                    chips.push(("Dead ground".into(), format!("{}", cat::n(w, "minRange"))));
                }
            }
        }
        if o.max_ammo > 0 {
            chips.push(("Missiles".into(), format!("{} / {}", o.ammo, o.max_ammo)));
        }
        if o.cargo_capacity > 0 {
            chips.push(("Cargo".into(), format!("${} / {}", o.cargo, o.cargo_capacity)));
        }
        if let (Some(r), true) = (&o.research, o.owner == m.me) {
            let n = if r.upgrade { cat::upgrade(&r.id).map_or("", |u| cat::s(u, "name")) } else { g.power_card(m.me, &r.id).map_or("", |u| cat::s(u, "name")) };
            chips.push(("Researching".into(), format!("{}% {n}", ((1.0 - r.ticks_left as f32 / r.ticks_total.max(1) as f32) * 100.0) as i32)));
        }
        if let Some(c) = &o.construction {
            chips.push(("Construction".into(), if c.rough { "Clearing ground".into() } else { format!("{}%", (c.ticks_done as f32 / c.ticks_required.max(1) as f32 * 100.0) as i32) }));
        }
        if o.burn_ticks > 0 {
            chips.push(("Burning".into(), format!("{}s", o.burn_ticks.div_ceil(faultline_core::TICKS_PER_SECOND as u32))));
        }
        if o.tac.lead_until > g.tick {
            chips.push(("Led by F-47".into(), "+25%".into()));
        }
        if o.owner == m.me && d.is_some_and(|d| cat::n(d, "guard") > 0.0) {
            chips.push(("Protection".into(), if o.aps_ready <= g.tick { "Ready".into() } else { format!("{}s", (o.aps_ready - g.tick).div_ceil(faultline_core::TICKS_PER_SECOND as u64)) }));
        }
        if o.perks.spare {
            chips.push(("Epsom Armour".into(), if o.tac.spared { "Spent, repair in full" } else { "Ready" }.into()));
        }
        if o.perks.pack {
            chips.push(("Pack".into(), if o.tac.pack > 0 { format!("+{}%", u32::from(o.tac.pack) * 8) } else { "Alone".into() }));
        }
        if o.owner == m.me && d.is_some_and(|d| cat::n(d, "leash") > 0.0) {
            chips.push(("Link".into(), if !o.stall { "Steered" } else if o.jam_until > g.tick { "Jammed" } else { "No crewed tank near" }.into()));
        }
        if o.owner == m.me && d.is_some_and(|d| cat::n(d, "ambush") > 0.0) {
            let own = g.players[o.owner].team;
            let seen = g.players.iter().any(|p| p.team != own && !g.hidden(p.team, o));
            chips.push(("Ambush".into(), if seen { "Can be seen" } else { "Unseen" }.into()));
        }
        if o.emp_ticks > 0 {
            chips.push(("Disabled".into(), format!("{}s", o.emp_ticks.div_ceil(faultline_core::TICKS_PER_SECOND as u32))));
        }
        // Where each stands, in rows as wide as the card.
        let mut set: Vec<(theme::Txt, theme::Txt, Rect)> = Vec::new();
        let mut at = Vec2::ZERO;
        for (label, val) in &chips {
            let lt = txt(label, font(W::Semi, 9.5), dim).spaced(0.06).upper();
            let vt = txt(val, font(if metal.is_some() { W::Semi } else { W::Regular }, 11.0), tx);
            let w = lt.size(&ctx).x + 5.0 + vt.size(&ctx).x + 16.0;
            if at.x + w > data.width() && at.x > 0.0 {
                at = Vec2::new(0.0, at.y + 20.0);
            }
            // On the console's low card the last row would hang off the screen.
            if metal.is_some() && !set.is_empty() && y + at.y + 17.0 > data.bottom() + 6.0 {
                break;
            }
            set.push((lt, vt, Rect::from_min_size(at.to_pos2(), Vec2::new(w, 17.0))));
            at.x += w + 4.0;
        }
        let foot = if set.is_empty() { 0.0 } else { at.y + 21.0 };
        if let Some(d) = d.filter(|_| (seats == 0 || o.owner != m.me) && (o.production.is_empty() || o.owner != m.me)) {
            let line = font(W::Regular, 12.0).size * 1.38;
            let rows = ((data.bottom() - y - foot) / line).floor().min(4.0) as usize;
            if rows > 0 {
                let dt = txt(cat::s(d, "desc"), font(W::Regular, 12.0), dim).width(data.width()).rows(rows);
                y = dt.paint(p, pos2(data.left(), y), Align2::LEFT_TOP).bottom() + 4.0;
            }
        }
        for (lt, vt, cr) in &set {
            let cr = cr.translate(Vec2::new(data.left(), y));
            if metal.is_some() {
                p.rect_filled(cr, 1.0, hex(0x0c0f0c));
                p.rect_filled(Rect::from_min_size(cr.min, Vec2::new(2.0, cr.height())), 0.0, theme::line());
            } else {
                p.rect_filled(cr, 10.0, hex(0x0d151e));
                theme::ring(p, cr, 10.0, 1.0, hex(0x223040));
            }
            let l = lt.paint(p, pos2(cr.left() + 8.0, cr.center().y), Align2::LEFT_CENTER);
            vt.paint(p, pos2(l.right() + 5.0, cr.center().y), Align2::LEFT_CENTER);
        }
        y += foot;
        // Production queue.
        if o.kind == EntityKind::Building && o.owner == m.me && !o.production.is_empty() {
            let mut qx = data.left();
            let mut cancel = None;
            for (i, it) in o.production.iter().enumerate() {
                // The one being built is larger and counts down.
                let (qw, qh) = match (i, metal.is_some()) {
                    (0, false) => (74.0, 50.0),
                    (_, false) => (50.0, 38.0),
                    (0, true) => (72.0, (data.bottom() - y).clamp(36.0, 50.0)),
                    (_, true) => (50.0, 36.0),
                };
                if qx + qw > data.right() + 2.0 {
                    let more = o.production.len() - i;
                    txt(&format!("+{more}"), font(W::Bold, 13.0), theme::tx()).paint(p, pos2(qx + 2.0, y + 19.0), Align2::LEFT_CENTER);
                    break;
                }
                let qr = Rect::from_min_size(pos2(qx, y), Vec2::new(qw, qh));
                let resp = ui.interact(qr, ui.scope_id().with(("q", i)), Sense::click());
                p.rect_filled(qr, 5.0, hex(0x05080b));
                if let Some(tex) = art.any(&ctx, &it.unit_id) {
                    theme::cover(p, qr, 5.0, &tex, Color32::WHITE);
                }
                if metal.is_none() {
                    theme::outline(p, qr, 5.0, 2.0, if resp.hovered() { acc } else if i == 0 { hex(0xa8903c) } else { theme::line() });
                    theme::outline(p, qr, 5.0, 1.0, Color32::BLACK);
                }
                if i == 0 {
                    let k = 1.0 - it.ticks_remaining as f32 / it.ticks_total.max(1) as f32;
                    let foot = Rect::from_min_max(pos2(qr.left(), qr.bottom() - 19.0), qr.max);
                    p.rect_filled(foot, 0.0, hexa(0x000000b0));
                    p.rect_filled(Rect::from_min_size(pos2(qr.left(), qr.bottom() - 3.0), Vec2::new(qw * k, 3.0)), 0.0, theme::gold());
                    let left = it.ticks_remaining.div_ceil(faultline_core::TICKS_PER_SECOND as u32);
                    txt(&theme::clock(f64::from(left)), font(W::Bold, 12.0), Color32::WHITE).paint(p, pos2(qr.center().x, qr.bottom() - 11.0), Align2::CENTER_CENTER);
                }
                if let Some(s) = metal {
                    s.frame(p, if i == 0 { "rim_on" } else { "rim" }, qr.expand(1.0), Color32::WHITE);
                }
                if resp.hovered() {
                    p.rect_filled(qr, 5.0, hexa(0x7a1a12b0));
                    txt("✕", font(W::Bold, 14.0), Color32::WHITE).paint(p, qr.center(), Align2::CENTER_CENTER);
                }
                if resp.hovered() {
                    let what = cat::cat().unit(&it.unit_id).map_or("", |d| cat::s(d, "name"));
                    tip = Some((qr, Tip { title: what.into(), desc: format!("Click to take it off the queue. You get {} back.", price(it.cost_paid)), ..Default::default() }));
                }
                if resp.clicked() {
                    cancel = Some(i);
                }
                qx += qw + 4.0;
            }
            if let Some(i) = cancel {
                let b = o.id;
                m.submit(Command::CancelProduction { building: b, index: i });
            }
        }
    } else {
        // Multi-selection: one tile per type with a health strip.
        let mut by: Vec<(String, Vec<EntityId>)> = Vec::new();
        for e in &es {
            let id = e.catalog_id.clone().unwrap_or_default();
            match by.iter_mut().find(|x| x.0 == id) {
                Some(x) => x.1.push(e.id),
                None => by.push((id, vec![e.id])),
            }
        }
        // The largest tiles that show every type.
        let (w, h) = (data.width() + 5.0, data.bottom() - y + 5.0);
        let fits = |t: &&(f32, f32)| (w / (t.0 + 5.0)).floor() * (h / (t.1 + 5.0)).floor() >= by.len() as f32;
        let (tw, th) = *[(94.0, 74.0), (94.0, 38.0), (75.0, 38.0), (60.0, 38.0), (50.0, 38.0), (44.0, 28.0), (32.0, 22.0)].iter().find(fits).unwrap_or(&(26.0, 17.0));
        let mut qx = data.left();
        let mut pick = None;
        for (id, list) in &by {
            if qx + tw > data.right() + 1.0 {
                qx = data.left();
                y += th + 5.0;
            }
            let qr = Rect::from_min_size(pos2(qx, y), Vec2::new(tw, th));
            let resp = ui.interact(qr, ui.scope_id().with(("mt", id.as_str())), Sense::click());
            p.rect_filled(qr, 5.0, hex(0x05080b));
            let d = cat::cat().unit(id).or_else(|| cat::cat().building(id));
            if let Some(tex) = d.and_then(|d| art.any(&ctx, &cat::pic_id(d))) {
                theme::cover(p, qr, 5.0, &tex, Color32::WHITE);
            }
            let (a, b) = list.iter().filter_map(|i| g.entities.get(i)).fold((0, 0), |(a, b), e| (a + e.hp.max(0), b + e.spec.hp));
            let k = a as f32 / b.max(1) as f32;
            if tw > 70.0 {
                let foot = Rect::from_min_max(pos2(qr.left(), qr.bottom() - 16.0), qr.max);
                p.rect_filled(foot, 0.0, hexa(0x000000b8));
                theme::fit_line(txt(d.map_or("", |d| cat::s(d, "name")), font(W::Semi, 9.5), theme::tx()), tw - 6.0, &ctx).paint(p, foot.center(), Align2::CENTER_CENTER);
            }
            p.rect_filled(Rect::from_min_size(qr.min, Vec2::new(tw * k, 3.0)), 0.0, theme::hp_col(k));
            let nt = txt(&list.len().to_string(), font(W::Bold, 11.0), theme::tx());
            let ns = nt.size(&ctx);
            let br = Rect::from_min_size(pos2(qr.right() - 2.0 - ns.x.max(8.0) - 8.0, qr.top() + if th < 30.0 { 0.0 } else { 5.0 }), Vec2::new(ns.x.max(8.0) + 8.0, 14.0));
            p.rect_filled(br, 7.0, hexa(0x000000cc));
            nt.paint(p, br.center(), Align2::CENTER_CENTER);
            match metal {
                Some(s) => {
                    s.frame(p, if resp.is_pointer_button_down_on() { "rim_in" } else { "rim" }, qr.expand(1.5), Color32::WHITE);
                    if resp.hovered() {
                        theme::ring(p, qr, 3.0, 1.5, acc);
                    }
                }
                None => {
                    theme::outline(p, qr, 5.0, 2.0, if resp.hovered() { acc } else { theme::line() });
                }
            }
            if resp.hovered() {
                tip = Some((
                    qr,
                    Tip { title: format!("{} × {}", d.map_or("", |d| cat::s(d, "name")), list.len()), desc: "Click to select only these.".into(), ..Default::default() },
                ));
            }
            if resp.clicked() {
                pick = Some(list.clone());
            }
            qx += tw + 5.0;
        }
        if let Some(l) = pick {
            m.sel = l;
        }
    }
    tip
}

fn minimap(ui: &mut egui::Ui, p: &egui::Painter, m: &mut Match, art: &mut Art, r: Rect, rig: Rig) -> Option<(Rect, Tip)> {
    let ctx = ui.ctx().clone();
    let side = r.width().min(r.height());
    let r = Rect::from_min_size(r.min, Vec2::splat(side));
    let round = if rig.is_some() { 2 } else { 6 };
    if rig.is_none() {
        theme::shadow(p, r, 6.0, 4.0, 12.0, hexa(0x00000088));
        theme::outline(p, r, 6.0, 2.0, theme::line());
        theme::outline(p, r, 6.0, 1.0, Color32::BLACK);
    }
    p.rect_filled(r, f32::from(round), Color32::BLACK);
    // It goes with the light of the hour; one that is drawn for the night stays.
    let by_night = cat::map(&m.map_id).is_some_and(|d| d["night"].as_bool() == Some(true));
    let hour = m.world.light.filter(|_| !by_night).map_or(Color32::WHITE, |l| crate::daylight::map_tint(&l));
    if let Some(tex) = art.mini(&ctx, &m.map_id) {
        p.add(egui::Shape::Rect(
            egui::epaint::RectShape::filled(r, egui::CornerRadius::same(round), hour)
                .with_texture(tex.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))),
        ));
    }
    let g = m.src.game();
    let half = g.half_extent_milli as f32;
    let to = |x: i32, z: i32| pos2(r.left() + (x as f32 + half) / (2.0 * half) * side, r.top() + (z as f32 + half) / (2.0 * half) * side);
    let team = m.team();
    let fog = g.fog && !m.sees_all();
    if fog {
        let ver = g.tick / 4;
        let stale = m.hud.mini_fog.as_ref().is_none_or(|(v, _)| *v != ver);
        if stale {
            let n = 96usize;
            let night = if by_night { 1.0 } else { m.world.light.map_or(0.0, |l| l.night) };
            let (known, unknown) = ((105.0 - 35.0 * night) as u8, (175.0 - 45.0 * night) as u8);
            let mut img = egui::ColorImage::filled([n, n], Color32::TRANSPARENT);
            for cz in 0..n {
                for cx in 0..n {
                    let x = (-half + (cx as f32 + 0.5) / n as f32 * 2.0 * half) as i32;
                    let z = (-half + (cz as f32 + 0.5) / n as f32 * 2.0 * half) as i32;
                    // The lie of the land stays readable, darker where nobody has been.
                    let a = if g.sees_point(team, x, z) {
                        0
                    } else if g.explored(team, x, z) {
                        known
                    } else {
                        unknown
                    };
                    img[(cx, cz)] = Color32::from_rgba_unmultiplied(0, 0, 0, a);
                }
            }
            match &mut m.hud.mini_fog {
                Some((v, t)) => {
                    t.set(img, egui::TextureOptions::LINEAR);
                    *v = ver;
                }
                None => m.hud.mini_fog = Some((ver, ctx.load_texture("minifog", img, egui::TextureOptions::LINEAR))),
            }
        }
        if let Some((_, t)) = &m.hud.mini_fog {
            p.add(egui::Shape::Rect(
                egui::epaint::RectShape::filled(r, egui::CornerRadius::same(round), Color32::WHITE)
                    .with_texture(t.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))),
            ));
        }
    }
    let k = side / (2.0 * half / 1000.0);
    // Ground that rain has closed.
    if let Some(t) = g.terrain.as_ref().filter(|t| !t.lay.cells.is_empty()) {
        let shut = faultline_core::basins::SHUT;
        for (z, row) in t.lay.cells.chunks_exact(t.n).enumerate().filter(|(_, r)| r.contains(&shut)) {
            let mut x = 0;
            for run in row.chunk_by(|a, b| (*a == shut) == (*b == shut)) {
                if run[0] == shut {
                    let at = |x: usize, z: usize| r.min + Vec2::new(x as f32, z as f32) * (side / t.n as f32);
                    p.rect_filled(Rect::from_min_max(at(x, z), at(x + run.len(), z + 1)), 0.0, hexa(0x4a86a8ff));
                }
                x += run.len();
            }
        }
    }
    for pile in &g.piles {
        if pile.amount > 0 && (!fog || g.sees_point(team, pile.x, pile.z)) {
            p.rect_filled(Rect::from_center_size(to(pile.x, pile.z), Vec2::splat(5.0)), 0.0, theme::gold());
        }
    }
    for e in g.entities.values() {
        if e.inside.is_some() {
            continue;
        }
        let visible = !fog || g.players[e.owner].team == team || if e.kind == EntityKind::Building { g.explored(team, e.x, e.z) && g.sees(team, e) } else { g.sees(team, e) };
        if !visible {
            continue;
        }
        let col = world::player_color(m, e.owner);
        let s = if e.kind == EntityKind::Building {
            (cat::def_of(e).map_or(2.0, |d| cat::n(d, "size")) as f32 * 2.0 * k).max(5.0)
        } else if e.spec.class == faultline_core::UnitClass::Infantry {
            3.0
        } else {
            4.5
        };
        let c = to(e.x, e.z);
        let plot = cat::def_of(e).map(cat::halves).filter(|(hx, hz)| e.kind == EntityKind::Building && hx != hz);
        let side = if theme::shapes() { world::side_of(m, e.owner) } else { 0 };
        if side > 0 {
            theme::paint_mark(p, side, c, (s * 0.62).max(3.2), col);
            continue;
        }
        if let Some((hx, hz)) = plot {
            // Runways lie the way they were built.
            let (sn, cs) = (world::building_yaw(e)).sin_cos();
            let quad = |grow: f32| {
                let (x, z) = (hx * k + grow, hz * k + grow);
                [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(a, b)| c + egui::vec2(a * cs + b * sn, -a * sn + b * cs)).to_vec()
            };
            p.add(egui::Shape::convex_polygon(quad(1.0), Color32::BLACK, egui::Stroke::NONE));
            p.add(egui::Shape::convex_polygon(quad(0.0), col, egui::Stroke::NONE));
            continue;
        }
        p.rect_filled(Rect::from_center_size(c, Vec2::splat(s + 2.0)), 0.0, Color32::BLACK);
        p.rect_filled(Rect::from_center_size(c, Vec2::splat(s)), 0.0, col);
    }
    // What can be captured, a mark for each kind in its holder's colour.
    let mut tip = None;
    let ptr = ui.input(|i| i.pointer.hover_pos()).filter(|q| r.contains(*q));
    let mut near = 9.0;
    for o in &g.objectives {
        let c = to(o.x, o.z);
        let size = sites::mark_size(o.kind) * (side / 196.0).sqrt() * if sites::unseen(m, o) { 0.8 } else { 1.0 };
        let (who, col) = sites::holder(m, o);
        sites::mark(p, o.kind, c, size, col);
        if let Some(d) = ptr.map(|q| q.distance(c)).filter(|d| *d < near) {
            near = d;
            let desc = match sites::does(o.kind) {
                "" => String::new(),
                d => format!("{d}."),
            };
            let desc = crate::pads::rows(m, o).pop().map_or(desc, |r| r.0 + ".");
            let stats = if o.guns.is_some() {
                p.with_clip_rect(r).circle_stroke(c, faultline_core::battery::REACH as f32 / 1000.0 * k, Stroke::new(1.0, theme::alpha(col, 0.9)));
                crate::guns::terms()
            } else {
                String::new()
            };
            tip = Some((r, Tip { title: sites::name(o.kind).into(), cls: format!("{who} · {}", sites::worth_now(m, o)), desc, stats, ..Default::default() }));
        }
    }
    let pulse = (ui.input(|i| i.time) as f32 * 1000.0 / 160.0).sin() * 1.5;
    for cr in &g.drops.crates {
        let c = to(cr.x, cr.z);
        let rr = 5.0 + pulse;
        let dia = |r: f32| vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)];
        p.add(egui::Shape::convex_polygon(dia(rr + 1.5), Color32::BLACK, Stroke::NONE));
        p.add(egui::Shape::convex_polygon(dia(rr), theme::gold(), Stroke::NONE));
    }
    for (x, z) in crate::ops::pickups(m) {
        p.circle_stroke(to(x, z), 5.5, Stroke::new(4.0, Color32::BLACK));
        p.circle_stroke(to(x, z), 5.5, Stroke::new(2.0, theme::sig(0x66ff99)));
    }
    ctx.request_repaint();
    let now = Instant::now();
    for ping in m.pings.iter().filter(|p| p.alert) {
        let t = now.duration_since(ping.at).as_secs_f32();
        let u = t.fract();
        let c = to((ping.x * 1000.0) as i32, (ping.z * 1000.0) as i32);
        p.circle_stroke(c, 6.0 + u * 26.0, Stroke::new(3.0, theme::alpha(ping.color, 1.0 - u)));
        if theme::shapes() {
            theme::paint_shadowed(p, &txt(if ping.color == theme::gold() { "+" } else { "!" }, font(W::Black, 16.0), Color32::WHITE), c, Align2::CENTER_CENTER);
        }
    }
    crate::sense::blips(g, m.team(), &p.with_clip_rect(r), to);
    crate::sense::wedges(g, g.players.get(m.me).map_or(u8::MAX, |p| p.team), &m.sel, &p.with_clip_rect(r), to);
    // View box: the four corners of the playfield.
    if let (Some(cam), Some(wr)) = (m.world.camera, m.world.rect) {
        let corners = [wr.left_top(), wr.right_top(), wr.right_bottom(), wr.left_bottom()];
        let gnd = |x: f32, z: f32| world::ground(g, x, z);
        let pts: Vec<Pos2> = corners.iter().filter_map(|c| cam.pick(*c, gnd)).map(|(x, z)| to((x * 1000.0) as i32, (z * 1000.0) as i32)).collect();
        if pts.len() == 4 {
            let clip = p.with_clip_rect(r);
            clip.add(egui::Shape::closed_line(pts, Stroke::new(2.0, Color32::WHITE)));
        }
    }
    // Clicks: left drag moves the camera, right click orders.
    let resp = ui.interact(r, ui.scope_id().with("mini"), Sense::click_and_drag());
    let at = |pos: Pos2| {
        (
            ((pos.x - r.left()) / side * 2.0 - 1.0) * half / 1000.0,
            ((pos.y - r.top()) / side * 2.0 - 1.0) * half / 1000.0,
        )
    };
    if resp.clicked() || resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            let (x, z) = at(pos);
            m.cam.x = x;
            m.cam.z = z;
        }
    }
    if resp.secondary_clicked() && !m.spectate {
        if let Some(pos) = resp.interact_pointer_pos() {
            let (x, z) = at(pos);
            let ids = world::own_units(m);
            if !ids.is_empty() {
                m.queue_next = ctx.input(|i| i.modifiers.shift);
                m.submit(Command::Move { ids, x: (x * 1000.0) as i32, z: (z * 1000.0) as i32 });
                m.queue_next = false;
                m.ping((x * 1000.0) as i32, (z * 1000.0) as i32, theme::sig(0x66ff99));
            }
        }
    }
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    tip
}

#[allow(clippy::too_many_arguments)]
fn tooltip(p: &egui::Painter, ctx: &egui::Context, anchor: Rect, t: &Tip, screen: Rect, sz: theme::Sizes, acc: Color32, rig: Rig) {
    let w = 320.0;
    let inner = w - 26.0;
    let (tx, dim) = (theme::tx(), theme::dim());
    let title = txt(&t.title, font(W::Bold, 15.0), tx).width(inner - 60.0);
    let cls = txt(&t.cls, font(W::Regular, 10.5), acc).spaced(0.1).upper().width(inner).rows(2);
    let desc = txt(&t.desc, font(W::Regular, 13.0), dim).width(inner).rows(12);
    let stats = txt(&t.stats, font(W::Regular, 12.0), tx).width(inner).rows(4);
    let req = txt(&t.req, font(W::Regular, 13.0), hex(0xf08070)).width(inner).rows(6);
    let mut h = 10.0 + title.size(ctx).y + 2.0;
    if !t.cls.is_empty() {
        h += cls.size(ctx).y;
    }
    if !t.desc.is_empty() {
        h += 6.0 + desc.size(ctx).y;
    }
    if !t.stats.is_empty() {
        h += 6.0 + stats.size(ctx).y;
    }
    if !t.req.is_empty() {
        h += 12.0 + req.size(ctx).y;
    }
    h += 10.0;
    let left = (anchor.center().x - w / 2.0).clamp(8.0, screen.right() - w - 8.0);
    // Under a reading of the top bar, else above the panel it belongs to.
    let rack = rig.filter(|(s, l)| anchor.left() > l.rack.x - 120.0 * s.k && anchor.bottom() < l.top);
    let r = if rack.is_some() {
        // Beside the powers, so the others stay in sight.
        let top = anchor.top().min(screen.bottom() - h - 8.0);
        Rect::from_min_size(pos2(anchor.left() - w - 10.0, top), Vec2::new(w, h))
    } else if anchor.top() < 60.0 {
        Rect::from_min_size(pos2(left, anchor.bottom() + 6.0), Vec2::new(w, h))
    } else {
        let bar = rig.map_or(screen.bottom() - sz.bar, |(_, l)| if anchor.left() > l.map.right() { l.money.top() - 10.0 } else { l.map.top() });
        let bottom = (bar - 10.0).min(anchor.top() - 8.0);
        Rect::from_min_max(pos2(left, bottom - h), pos2(left + w, bottom))
    };
    theme::shadow(p, r, if rig.is_some() { 3.0 } else { 8.0 }, 12.0, 32.0, hexa(0x000000cc));
    if let Some((s, _)) = rig {
        p.rect_filled(r, 3.0, theme::alpha(theme::mix(s.style.glass, Color32::WHITE, 0.035), 0.97));
        theme::ring(p, r, 3.0, 1.5, theme::mix(theme::line(), theme::dim(), 0.45));
        theme::outline(p, r, 3.0, 1.0, Color32::BLACK);
        p.rect_filled(Rect::from_min_size(r.min + Vec2::splat(1.5), Vec2::new(r.width() - 3.0, 2.5)), 0.0, acc);
    } else {
        theme::vgrad(p, r, 8.0, &[(0.0, hexa(0x141e28f7)), (1.0, hexa(0x0a0f15f7))]);
        theme::ring(p, r, 8.0, 1.0, theme::line());
        p.rect_filled(Rect::from_min_max(r.min + Vec2::new(4.0, 0.0), pos2(r.right() - 4.0, r.top() + 2.0)), 0.0, acc);
    }
    let mut y = r.top() + 10.0;
    let tr = title.paint(p, pos2(r.left() + 13.0, y), Align2::LEFT_TOP);
    if let Some(c) = t.cost {
        txt(&format!("${}", theme::thousands(c as i64)), font(W::Bold, 13.0), theme::gold()).paint(p, pos2(r.right() - 13.0, y + 2.0), Align2::RIGHT_TOP);
    }
    y = tr.bottom() + 2.0;
    if !t.cls.is_empty() {
        y = cls.paint(p, pos2(r.left() + 13.0, y), Align2::LEFT_TOP).bottom();
    }
    if !t.desc.is_empty() {
        y = desc.paint(p, pos2(r.left() + 13.0, y + 6.0), Align2::LEFT_TOP).bottom();
    }
    if !t.stats.is_empty() {
        y = stats.paint(p, pos2(r.left() + 13.0, y + 6.0), Align2::LEFT_TOP).bottom();
    }
    if !t.req.is_empty() {
        p.line_segment([pos2(r.left() + 13.0, y + 6.0), pos2(r.right() - 13.0, y + 6.0)], Stroke::new(1.0, hexa(0xf0807033)));
        req.paint(p, pos2(r.left() + 13.0, y + 12.0), Align2::LEFT_TOP);
    }
}
