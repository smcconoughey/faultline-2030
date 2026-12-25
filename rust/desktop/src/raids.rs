//! What the commander hears of a night raid (`raid.rs` in the core).
use crate::{theme, Match, MsgKind};
use faultline_core::{GameEvent, TICKS_PER_SECOND};

/// Seconds until our own commander is free again.
pub fn captive_secs(m: &Match) -> u64 {
    m.me_player().captive_until.saturating_sub(m.game().tick).div_ceil(u64::from(TICKS_PER_SECOND))
}

pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let mine = |m: &Match, o: usize| o == m.me && !m.spectate;
    match *ev {
        GameEvent::RaidPickup { owner, at } if mine(m, owner) => {
            m.msg("The Chinook is on its way back. Get your men to the pickup point.", MsgKind::Info, None);
            m.alert_ping(at.0, at.1, theme::sig(0x66ff99));
        }
        GameEvent::RaidHolding { owner, victim, at } => {
            if mine(m, owner) {
                m.msg_every(10, "Your raiders are at the headquarters. Hold it for 8 seconds.", MsgKind::Info, "raidhold");
            } else if mine(m, victim) {
                m.msg_every(10, "Raiders at your headquarters! Drive them off within 8 seconds.", MsgKind::Warn, "raidhold");
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        GameEvent::RaidPrisoner { owner, victim, at } => {
            if mine(m, owner) {
                m.msg("Your raiders have the enemy commander. Get them on the Chinook.", MsgKind::Good, None);
            } else if mine(m, victim) {
                m.msg("Your commander was taken. Shoot down the Chinook before it leaves the map.", MsgKind::Warn, None);
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        GameEvent::RaidCaptive { owner, victim } => {
            if mine(m, owner) {
                m.msg("Prisoner out: $1,500, and that enemy has no powers for 90 seconds.", MsgKind::Good, None);
            } else if mine(m, victim) {
                m.msg("Your commander is a prisoner. You have no powers for 90 seconds.", MsgKind::Warn, None);
            }
        }
        GameEvent::RaidHome { owner, men } if mine(m, owner) => {
            m.msg(&format!("The raid is home. Soldiers brought back: {men}, each one rank up."), MsgKind::Good, None);
        }
        _ => {}
    }
}
