//! The public 1v1 map pool: the maps ranked play and tournaments use, each
//! with the two starts a 1v1 takes. Quick battle plays on it, and the
//! `poolcheck` example runs the bot balance lab over it.

/// A pool map and the starts (0-based, as in the map's layout) the two
/// players take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolMap {
    pub id: &'static str,
    pub starts: [usize; 2],
    /// Why it is in the pool, shown in the setup screen.
    pub note: &'static str,
}

pub const MAP_POOL_1V1: &[PoolMap] = &[
    PoolMap { id: "frostline", starts: [0, 1], note: "Winter front line: one long ridge, short rush distance." },
    PoolMap { id: "serpent", starts: [0, 1], note: "Desert pass: a winding road and a hill that watches it." },
    PoolMap { id: "tidewater", starts: [0, 1], note: "A strait between the bases: the fleet decides the middle." },
    PoolMap { id: "slagworks", starts: [0, 2], note: "Four-player map played across the steel town in its pit: whoever holds the rim looks down on the refineries." },
];

/// The pool entry for a map, if it is in the pool.
pub fn pool_map(id: &str) -> Option<&'static PoolMap> {
    MAP_POOL_1V1.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_maps_exist_and_their_starts_are_far_apart() {
        for m in MAP_POOL_1V1 {
            let layout = crate::data::GameCatalog::embedded().map_layout(m.id).unwrap_or_else(|| panic!("{} missing", m.id));
            let a = &layout.starts[m.starts[0]];
            let b = &layout.starts[m.starts[1]];
            let d = ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt();
            assert!(d > layout.grid_size as f64, "{}: starts only {d:.0} m apart", m.id);
        }
    }
}
