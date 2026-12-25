//! What the commander hears of a night raid (`raid.rs` in the core).
use crate::{theme, Match, MsgKind};
use faultline_core::sim::raid::Beat;
use faultline_core::{GameEvent, TICKS_PER_SECOND};

/// Seconds until our own commander is free again.
pub fn captive_secs(m: &Match) -> u64 {
    m.me_player().captive_until.saturating_sub(m.game().tick).div_ceil(u64::from(TICKS_PER_SECOND))
}

pub fn on_event(m: &mut Match, ev: &GameEvent) {
    let GameEvent::Raid { owner, at, beat } = ev else { return };
    let ours = |m: &Match, o: usize| o == m.me && !m.spectate;
    let mine = ours(m, *owner);
    match *beat {
        Beat::Return { .. } if mine => {
            m.msg("The Chinook is on its way back. Get your men to the pickup point.", MsgKind::Info, None);
            m.alert_ping(at.0, at.1, theme::sig(0x66ff99));
        }
        Beat::Lost { .. } if mine => m.msg("The Chinook was shot down. Nobody is coming for the men on the ground.", MsgKind::Warn, None),
        Beat::Holding { victim, .. } => {
            if mine {
                m.msg_every(10, "Your raiders are at the headquarters. Hold it for 8 seconds.", MsgKind::Info, "raidhold");
            } else if ours(m, victim) {
                m.msg_every(10, "Raiders at your headquarters! Drive them off within 8 seconds.", MsgKind::Warn, "raidhold");
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        Beat::Prisoner { victim } => {
            if mine {
                m.msg("Your raiders have the enemy commander. Get them on the Chinook.", MsgKind::Good, None);
            } else if ours(m, victim) {
                m.msg("Your commander was taken. Shoot down the Chinook before it leaves the map.", MsgKind::Warn, None);
                m.alert_ping(at.0, at.1, theme::sig(0xff4030));
            }
        }
        Beat::Captive { victim, .. } => {
            if mine {
                m.msg("Prisoner out: $1,500, and that enemy has no powers for 90 seconds.", MsgKind::Good, None);
            } else if ours(m, victim) {
                m.msg("Your commander is a prisoner. You have no powers for 90 seconds.", MsgKind::Warn, None);
            }
        }
        Beat::Home { men } if mine => m.msg(&format!("The raid is home. Soldiers brought back: {men}, each one rank up."), MsgKind::Good, None),
        _ => {}
    }
}
