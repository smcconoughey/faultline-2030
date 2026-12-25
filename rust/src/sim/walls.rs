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
    /// water, the others all the same way.
    pub fn site_facing(&self, o: &Objective) -> u8 {
        let Some(t) = self.terrain.as_ref().filter(|_| o.kind == ObjectiveKind::Port) else { return 0 };
        (5..30)
            .flat_map(|r| [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().zip([0, 6, 12, 18]).map(move |(d, f)| (r * 2000, d, f)))
            .find(|&(r, (dx, dz), _)| t.height_at(o.x + dx * r, o.z + dz * r) < 0.0)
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

    fn maps() -> Vec<String> {
        let all = crate::data::GameCatalog::embedded().raw()["maps"].as_array().unwrap().clone();
        all.iter().map(|m| m["id"].as_str().unwrap().to_owned()).collect()
    }

    /// One site of each kind on the map.
    fn one_each(g: &Game) -> Vec<Objective> {
        let mut kinds = std::collections::BTreeSet::new();
        g.objectives.iter().filter(|o| kinds.insert(o.kind.id())).cloned().collect()
    }

    fn put(g: &mut Game, owner: usize, id: &str, x: i32, z: i32) -> EntityId {
        g.insert_entity(owner, EntityKind::Unit, x, z, UnitSpec::from_catalog(id).unwrap(), Some(id.to_owned()), None).unwrap()
    }

    /// Whoever stands in a site when it goes up walks out of it.
    #[test]
    fn nobody_stays_in_the_walls() {
        for map in ["falkenjoch", "sanfrancisco", "deathvalley"] {
            let mut g = game(map);
            g.entities.retain(|_, e| e.kind == EntityKind::Building);
            let mut from = BTreeMap::new();
            for id in ["c_ranger", "c_humvee", "c_abrams", "c_himars"] {
                for (o, i, j) in one_each(&g).iter().flat_map(|o| (-9..=9).flat_map(move |i| (-9..=9).map(move |j| (o, i, j)))) {
                    from.insert(put(&mut g, 0, id, o.x + i * 800, o.z + j * 800), (id, o.kind.id(), i * 800, j * 800));
                }
            }
            for _ in 0..60 {
                g.keep_off_buildings();
            }
            let walls = &g.terrain.as_ref().unwrap().walls;
            for (e, from) in from {
                let e = &g.entities[&e];
                let r = motion::radius(e) * 85 / 100;
                assert!(walls.iter().all(|w| !w.contains(e.x, e.z, r - 100)), "stuck on {map}: {from:?}");
            }
        }
    }

    /// A squad takes every kind of site from its yard, and tanks sent there or
    /// past it get where they are going.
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
                    println!("{what}: {far:?}");
                    assert!(far.iter().all(|d| *d < 20), "{what}: {far:?} m short");
                }
            }
        }
    }

    /// Walls cut nobody off: what hung together without them still does.
    #[test]
    fn walls_cut_nothing_off() {
        let mut faults = Vec::new();
        for map in maps() {
            let g = game(&map);
            let with = g.terrain.clone().unwrap();
            assert_eq!(with.walls.is_empty(), super::as_ever(&map) || g.objectives.is_empty(), "{map}");
            let mut without = with.clone();
            without.walls.clear();
            for foot in [false, true] {
                let need = if foot { 500 } else { 2200 };
                let grid = BuildingGrid::new(Some(&with), &g.entities);
                let bare = BuildingGrid::new(Some(&without), &g.entities);
                let n = with.n as i32;
                let open = |b: &BuildingGrid, c: i32| walkable_with_buildings(&with, b, need, c % n, c / n, foot);
                let parts = |b: &BuildingGrid| {
                    let mut part = vec![0i32; (n * n) as usize];
                    let mut sizes = vec![0usize];
                    for s in 0..n * n {
                        if part[s as usize] != 0 || !open(b, s) {
                            continue;
                        }
                        let id = sizes.len() as i32;
                        let (mut todo, mut size) = (vec![s], 0);
                        part[s as usize] = id;
                        while let Some(c) = todo.pop() {
                            size += 1;
                            for (ok, d) in [(c % n > 0, c - 1), (c % n < n - 1, c + 1), (c >= n, c - n), (c < n * (n - 1), c + n)] {
                                if ok && part[d as usize] == 0 && open(b, d) {
                                    part[d as usize] = id;
                                    todo.push(d);
                                }
                            }
                        }
                        sizes.push(size);
                    }
                    (part, sizes)
                };
                let ((new, sizes), (old, _)) = (parts(&grid), parts(&bare));
                // The biggest piece that is left of each old one.
                let mut main: BTreeMap<i32, (usize, i32)> = BTreeMap::new();
                for (a, b) in old.iter().zip(&new).filter(|(_, b)| **b != 0) {
                    let m = main.entry(*a).or_default();
                    *m = (*m).max((sizes[*b as usize], *b));
                }
                let mut lost: BTreeMap<i32, (usize, i32)> = BTreeMap::new();
                for (c, (a, b)) in old.iter().zip(&new).enumerate().filter(|(_, (_, b))| **b != 0) {
                    if main[a].1 != *b {
                        lost.entry(*b).or_insert((sizes[*b as usize], c as i32));
                    }
                }
                for (size, c) in lost.into_values() {
                    let at = with.cell_center(c % n, c / n);
                    faults.push(format!("{map}, {}: {size} cells cut off at ({}, {})", if foot { "on foot" } else { "vehicles" }, at.0 / 1000, at.1 / 1000));
                }
                if !foot {
                    for p in &g.piles {
                        let c = with.world_cell(p.x, p.z);
                        let near = |b: &BuildingGrid| (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))).filter(|q| walkable_with_buildings(&with, b, need, c.0 + q.0, c.1 + q.1, false)).count();
                        if near(&grid) < near(&bare) {
                            faults.push(format!("{map}: walls beside the supplies at ({}, {}), {} of {} cells left", p.x / 1000, p.z / 1000, near(&grid), near(&bare)));
                        }
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}
