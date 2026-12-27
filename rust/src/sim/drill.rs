//! Fire control for Hard and Brutal computers: what a good player does with
//! the units already in a fight. Units in reach of the same enemies finish one
//! after the other instead of scratching them all, and no more of them shoot
//! at one than it takes. It only picks among targets a unit can hit from where
//! it stands and its side can see, no faster than a person could click.
use super::ai::Seen;
use super::*;

/// Seconds of fire counted against a target before the next unit takes
/// another one.
const VOLLEY: f64 = 2.5;

impl Game {
    /// Pick targets for the units of `army` that are shooting already.
    pub(super) fn bot_drill(&mut self, owner: usize, army: &[&Seen]) {
        let team = self.players[owner].team;
        let terrain = self.terrain.as_ref();
        let fires = |e: &Entity| e.resume.is_some() && matches!(e.order, Order::Attack { .. }) && e.inside.is_none() && e.emp_ticks == 0 && !e.tac.on_move && e.spec.min_range_milli == 0 && !aircraft::is_fixed_wing(e) && !e.mission.is_some();
        let guns: Vec<&Entity> = army.iter().filter_map(|s| self.entities.get(&s.id)).filter(|e| fires(e)).collect();
        if guns.len() < 2 {
            return;
        }
        let spared = self.last_builders();
        let foes: Vec<&Entity> = self
            .entities
            .values()
            .filter(|t| t.hp > 0 && t.spec.damage > 0 && self.players[t.owner].team != team && t.inside.is_none() && !civ::is_civ(t))
            .filter(|t| guns.iter().any(|e| distance_sq(e.x, e.z, t.x, t.z) < 60_000_i64.pow(2)))
            .filter(|t| self.sees(team, t) && !self.climbing(team, t.id) && !edges::fires::is_dummy(t) && !spared.contains(&t.id))
            .collect();
        // Who can hit what from where it stands, and how hard.
        let mut shots: Vec<Vec<(usize, f64)>> = vec![Vec::new(); guns.len()];
        let mut on = vec![0.0; foes.len()];
        for (i, e) in guns.iter().enumerate() {
            for (k, t) in foes.iter().enumerate() {
                let d = distance_sq(e.x, e.z, t.x, t.z);
                let arm = e.spec.armed_for(t, d);
                if !e.spec.can_hit(t) || !naval::may_hit(e, t) || self.disguised(team, e.x, e.z, t) {
                    continue;
                }
                let reach = elevation::range_vs(terrain, e, t, f64::from(arm.range_milli));
                if d as f64 <= reach * reach && elevation::clear_shot(terrain, e, t) {
                    let v = fleet::dps(e, t);
                    if v > 0.0 {
                        shots[i].push((k, v));
                        on[k] += v;
                    }
                }
            }
        }
        // First whoever is dangerous for how little it takes to be rid of him.
        let mut order: Vec<(f64, usize)> = (0..foes.len())
            .filter(|&k| on[k] > 0.0)
            .map(|k| {
                let t = foes[k];
                let secs = (f64::from(t.hp) / on[k]).max(1.0);
                (f64::from(t.spec.cost.max(50)) / (secs + 1.0), k)
            })
            .collect();
        order.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
        let mut picks: Vec<Option<usize>> = vec![None; guns.len()];
        for (_, k) in order {
            let mut left = f64::from(foes[k].hp);
            // Those who do it best first.
            let mut who: Vec<(f64, usize)> = (0..guns.len())
                .filter(|&i| picks[i].is_none())
                .filter_map(|i| {
                    let v = shots[i].iter().find(|s| s.0 == k)?.1;
                    let best = shots[i].iter().map(|s| s.1).fold(0.0, f64::max);
                    (v >= best * 0.5).then_some((v / best, i))
                })
                .collect();
            who.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)));
            for (_, i) in who {
                if left <= 0.0 {
                    break;
                }
                let v = shots[i].iter().find(|s| s.0 == k).map_or(0.0, |s| s.1);
                left -= v * VOLLEY;
                picks[i] = Some(k);
            }
        }
        let turns: Vec<(EntityId, EntityId)> = guns
            .iter()
            .zip(&picks)
            .filter_map(|(e, p)| p.map(|k| (e.id, foes[k].id)))
            .filter(|(id, target)| !matches!(self.entities[id].order, Order::Attack { target: now } if now == *target))
            .collect();
        for (id, target) in turns {
            if let Some(e) = self.entities.get_mut(&id) {
                e.order = Order::Attack { target };
            }
        }
    }
}
