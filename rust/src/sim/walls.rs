//! What stands on the sites of a map (tanks, halls, turrets) is as solid as
//! any building: paths lead round it and nobody drives through. The yard
//! round it stays open, so a squad takes the site from there.

use super::footprint::Footprint;
use super::{Game, Objective, ObjectiveKind};

/// The solid parts of a site: middle (x, z), half-width and half-depth, in
/// thousandths, as the model stands. Measured from the models between knee
/// height and the roof of a tank.
pub(crate) fn solids(kind: ObjectiveKind) -> &'static [[i32; 4]] {
    match kind {
        ObjectiveKind::Derrick => &[[0, 0, 2500, 2700]],
        ObjectiveKind::Refinery => &[[100, -300, 5850, 5700]],
        // Containers, the legs of the crane, a lorry. Under the crane is a lane.
        ObjectiveKind::Port => &[[0, -3750, 6000, 2250], [-2400, 1700, 900, 3450], [2500, 1700, 900, 3450], [4900, 2200, 1200, 1400]],
        ObjectiveKind::Landmark => &[[0, -150, 3500, 3350]],
        ObjectiveKind::Depot => &[[0, 0, 3500, 3500]],
        ObjectiveKind::HeavyGun => &[[-200, -250, 6000, 3000], [-200, -250, 4900, 4900], [-200, -400, 3000, 5700], [-400, 5200, 5000, 900]],
        // Tents and crates in the corners; the mat and the ways off it are free.
        ObjectiveKind::Pad => &[[-7000, -6700, 2000, 2300], [6900, -7100, 2100, 1900], [-6100, 6200, 1900, 1600], [6500, 6100, 2200, 2200]],
        // Hangar, tower and radar van beside the strip.
        ObjectiveKind::Airhead => &[[2000, -5000, 5000, 2500], [-5400, -4600, 1700, 1600], [-5700, 1100, 1700, 1700]],
        ObjectiveKind::Battery => &[[0, -300, 4000, 3200], [0, -500, 2300, 4000]],
        ObjectiveKind::Radar => &[[-1250, -2000, 2750, 2050], [2400, 1500, 2600, 2600], [-3500, 3200, 1000, 700]],
        ObjectiveKind::Hospital => &[[0, -1800, 4500, 2700], [-1500, 2400, 2500, 1500]],
        ObjectiveKind::Armsworks => &[[0, -2100, 5500, 3900], [500, 3000, 4400, 1300]],
        ObjectiveKind::Bunker => &[[0, -700, 4500, 3000], [0, -200, 3000, 4900]],
        ObjectiveKind::Lockhouse => &[[0, 0, 3600, 5200]],
        ObjectiveKind::Fab => &[[0, 0, 5400, 4600]],
        // A mine is a building.
        ObjectiveKind::Mine => &[],
        ObjectiveKind::Bank => &[[0, -1300, 4400, 3600], [-2200, 4000, 1800, 1000], [3300, 3700, 1200, 800]],
    }
}

/// The missions play on these alone, with fights right on top of a derrick:
/// they stay as they were written.
fn as_ever(map: &str) -> bool {
    crate::data::GameCatalog::embedded().map(map).is_some_and(|m| m["old"] == true)
}

impl Game {
    /// Which way a site looks, a footprint's `facing`: a port to the nearest
    /// water (cornerwise too on a map laid out along a canal), the others all
    /// the same way.
    pub fn site_facing(&self, o: &Objective) -> u8 {
        // A lock house looks over the locks beside it.
        if o.kind == ObjectiveKind::Lockhouse {
            return if o.x > o.z { 21 } else { 9 };
        }
        let Some(t) = self.terrain.as_ref().filter(|_| o.kind == ObjectiveKind::Port) else { return o.facing };
        let slant = !t.pools.is_empty();
        let dirs = if slant { [(707, 707, 3), (707, -707, 9), (-707, -707, 15), (-707, 707, 21)] } else { [(0, 1000, 0), (1000, 0, 6), (0, -1000, 12), (-1000, 0, 18)] };
        (5..30)
            .flat_map(|r| dirs.map(|(dx, dz, f)| (r * 2 * dx, r * 2 * dz, f)))
            .find(|&(dx, dz, _)| t.height_at(o.x + dx, o.z + dz) < 0.0)
            .map_or(0, |f| f.2)
    }

    /// Set up the walls of every site, once the map and its sites are there.
    pub(super) fn raise_walls(&mut self, map: &str) {
        if as_ever(map) {
            return;
        }
        let mut walls = Vec::new();
        for o in &self.objectives {
            let site = Footprint::new(o.x, o.z, 0, self.site_facing(o));
            for &[x, z, half, deep] in solids(o.kind) {
                let (x, z) = site.world(i64::from(x), i64::from(z));
                walls.push(Footprint { x, z, half, deep, facing: site.facing });
            }
        }
        if let Some(t) = self.terrain.as_mut() {
            t.walls = walls;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;

    fn game(map: &str) -> Game {
        let n = crate::data::GameCatalog::embedded().map_layout(map).unwrap().players;
        let players = (0..n).map(|i| PlayerConfig { faction: Faction::Coalition, team: i as u8, starting_credits: 5000 }).collect();
        Game::new_on_map(Config { seed: 1, half_extent_milli: 1, players }, map).unwrap()
    }

    /// One site of each kind on the map.
    fn one_each(g: &Game) -> Vec<Objective> {
        let mut kinds = std::collections::BTreeSet::new();
        g.objectives.iter().filter(|o| kinds.insert(o.kind.id())).cloned().collect()
    }

    fn put(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
        g.insert_entity(owner, EntityKind::Unit, x, z, UnitSpec::from_catalog(id).unwrap(), Some(id.to_owned()), None).unwrap()
    }

    /// Nobody gets stuck round a site: a squad takes it from its yard, and
    /// tanks sent there or past it get where they are going.
    #[test]
    fn sites_are_taken_and_passed() {
        for map in ["falkenjoch", "sanfrancisco", "deathvalley", "crossroads2"] {
            let mut g = game(map);
            g.entities.retain(|_, e| e.kind == EntityKind::Building);
            g.drops.on = false;
            for o in one_each(&g) {
                for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    let mut g = g.clone();
                    let t = g.terrain.clone().unwrap();
                    let at = |k: i32, side: i32| (o.x + dx * k + dz * side, o.z + dz * k + dx * side);
                    let free = |p: (i32, i32)| {
                        let c = t.world_cell(p.0, p.1);
                        t.walkable_cell(c.0, c.1, false)
                    };
                    let level = |k: i32| (t.height_at(at(k, 0).0, at(k, 0).1) - t.height_at(o.x, o.z)).abs() < 3.0;
                    if !(-24..=25).filter(|k: &i32| k.abs() > 16).all(|k| (-4..=4).all(|s| free(at(k * 1000, s * 2000))) && level(k * 1000)) {
                        continue;
                    }
                    let men: Vec<EntityId> = (0..3).map(|i| put(&mut g, 0, "c_ranger", at(24_000, i * 2000).0, at(24_000, i * 2000).1)).collect();
                    let tanks: Vec<EntityId> = (0..8).map(|i| put(&mut g, 0, "c_abrams", at(-18_000 - i / 4 * 5000, i % 4 * 4500 - 6750).0, at(-18_000 - i / 4 * 5000, i % 4 * 4500 - 6750).1)).collect();
                    g.command(0, Command::Capture { ids: men, objective: o.id }).unwrap();
                    let (there, here): (Vec<_>, Vec<_>) = tanks.iter().copied().partition(|id| id % 2 == 0);
                    let goal = at(24_000, 0);
                    g.command(0, Command::Move { ids: there.clone(), x: goal.0, z: goal.1 }).unwrap();
                    g.command(0, Command::AttackMove { ids: here.clone(), x: o.x, z: o.z }).unwrap();
                    for _ in 0..30 * 26 {
                        g.step();
                    }
                    let what = format!("{} on {map} from {dx},{dz}", o.kind.id());
                    assert_eq!(g.objectives[o.id as usize].owner, Some(0), "not taken: {what}");
                    let gap = |id: &EntityId, p: (i32, i32)| g.entities.get(id).map_or(0, |e| isqrt(distance_sq(e.x, e.z, p.0, p.1) as u64) / 1000);
                    let far: Vec<u64> = there.iter().map(|id| gap(id, goal)).chain(here.iter().map(|id| gap(id, (o.x, o.z)))).collect();
                    assert!(far.iter().all(|d| *d < 20), "{what}: {far:?} m short");
                }
            }
        }
    }
}
