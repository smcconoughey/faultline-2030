//! The final offensive: late in a match buildings take more and more damage
//! from the enemy and base defenses fire more slowly, so whoever wins a battle can end the war with it. A base
//! that held for twenty minutes does not hold for forty.

use super::*;

const MINUTE: u64 = 60 * TICKS_PER_SECOND as u64;
/// When it begins with two players, and how much later with each one more.
const START: u64 = 16 * MINUTE;
const LATER: u64 = 4 * MINUTE;
/// Added to what buildings take at the start and with every minute after it,
/// thousandths; four times as much a minute once it has gone on for `HARDER`
/// minutes, for sides too worn down to break a base; and the most it comes to.
const STEP: i64 = 250;
/// The first step in percent.
pub const FINALE_START: i64 = STEP / 10;
const HARDER: i64 = 3;
const MOST: i64 = 9_000;
/// Percentages that are announced once it has begun.
const MARKS: [i64; 3] = [100, 400, MOST / 10];

impl Game {
    /// Turn the final offensive on or off (it is off by default).
    pub fn set_final_offensive(&mut self, on: bool) {
        self.finale = on;
    }

    /// The tick it begins, if this match has one.
    pub fn final_offensive_at(&self) -> Option<u64> {
        self.finale.then(|| START + LATER * (self.players.len() as u64).saturating_sub(2))
    }

    /// Extra damage buildings take from the enemy right now, percent.
    pub fn final_offensive(&self) -> i64 {
        self.finale_extra(self.tick) / 10
    }

    fn finale_extra(&self, tick: u64) -> i64 {
        match self.final_offensive_at() {
            Some(from) if tick >= from => {
                let minutes = ((tick - from) / MINUTE) as i64;
                (STEP * (1 + minutes + 3 * (minutes - HARDER).max(0))).min(MOST)
            }
            _ => 0,
        }
    }

    /// What `amount` of enemy damage comes to on `e`.
    pub(super) fn finale_damage(&self, e: &Entity, amount: i32) -> i32 {
        if e.kind != EntityKind::Building || civ::is_civ(e) {
            return amount;
        }
        (i64::from(amount) * (1_000 + self.finale_extra(self.tick)) / 1_000).min(i64::from(i32::MAX)) as i32
    }

    /// Whether base defenses do not reload this tick: with twice the damage
    /// taken they fire half as often, with five times a fifth.
    pub(super) fn finale_rests(&self) -> bool {
        let whole = 1_000 + self.finale_extra(self.tick) as u64;
        self.tick * 1_000 / whole == (self.tick + 1) * 1_000 / whole
    }

    /// Say when it is a minute off, when it begins and when it has grown.
    pub(super) fn update_finale(&mut self) {
        let Some(from) = self.final_offensive_at().filter(|_| self.tick % MINUTE == 0 && !self.over) else {
            return;
        };
        let pct = self.final_offensive();
        let before = self.finale_extra(self.tick.saturating_sub(1)) / 10;
        // A minute ahead, as it begins, and now and then as it grows.
        if self.tick + MINUTE == from || pct > 0 && before == 0 || MARKS.iter().any(|m| (before + 1..=pct).contains(m)) {
            self.events.push(GameEvent::FinalOffensive { pct: pct as u16 });
        }
    }
}
