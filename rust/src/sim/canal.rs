//! A canal between two seas (the Panama map): its water stands above the sea
//! in steps, and ships climb and sink through sets of locks.
//!
//! Every set has a lock house on each bank, captured like any site. A side
//! that holds both houses of a set shuts it to its enemies: their ships wait
//! at the gates. One already inside may finish its passage.

use super::*;
use crate::terrain::{Flight, TerrainMap};

impl TerrainMap {
    /// The set of locks a point lies in, one that is shut to `player`.
    fn shut_flight(&self, x: i32, z: i32, player: usize) -> Option<usize> {
        self.flights.iter().position(|f| f.shut >> player & 1 == 1 && f.holds(x, z))
    }

    /// Whether a ship of `player` going from `a` to `b` would enter locks
    /// that are shut to it.
    pub(super) fn gate_shut(&self, player: usize, a: (i32, i32), b: (i32, i32)) -> bool {
        self.shut_flight(b.0, b.1, player).is_some_and(|i| self.shut_flight(a.0, a.1, player) != Some(i))
    }
}

impl Game {
    /// Who may pass which locks, from who holds the lock houses.
    pub(super) fn update_canal(&mut self) {
        let Some(t) = self.terrain.as_ref().filter(|t| !t.flights.is_empty()) else { return };
        let shut: Vec<u32> = t
            .flights
            .iter()
            .map(|f| {
                let mut teams = self.objectives.iter().filter(|o| o.kind == ObjectiveKind::Lockhouse && f.beside(o.x, o.z)).map(|o| o.owner.map(|p| self.players[p].team));
                let Some(Some(team)) = teams.next() else { return 0 };
                if teams.any(|t| t != Some(team)) {
                    return 0;
                }
                self.players.iter().enumerate().filter(|(_, p)| p.team != team).fold(0, |m, (i, _)| m | 1 << i)
            })
            .collect();
        if t.flights.iter().map(|f| f.shut).ne(shut.iter().copied()) {
            let flights = &mut self.terrain.as_mut().expect("seen above").flights;
            flights.iter_mut().zip(shut).for_each(|(f, s)| f.shut = s);
        }
    }

    /// The side that keeps a set of locks shut, by lock house `i`.
    pub fn locks_shut_by(&self, i: usize) -> Option<u8> {
        let o = self.objectives.get(i).filter(|o| o.kind == ObjectiveKind::Lockhouse)?;
        let f = self.terrain.as_ref()?.flights.iter().find(|f| f.beside(o.x, o.z))?;
        (f.shut != 0).then(|| o.owner.map(|p| self.players[p].team))?
    }
}

impl Flight {
    /// In the locks themselves.
    fn holds(&self, x: i32, z: i32) -> bool {
        let (a, c) = crate::terrain::along(x, z);
        a > self.from && a < self.to && c.abs() < 70.0
    }
    fn beside(&self, x: i32, z: i32) -> bool {
        let (a, _) = crate::terrain::along(x, z);
        a > self.from - 30.0 && a < self.to + 30.0
    }
}
