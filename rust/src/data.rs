//! Data-driven access to the original game's complete authored catalog.
//!
//! `catalog.json` is generated from `src/data.js` and `src/maps.js` by
//! `tools/export-rust-catalog.mjs`. Keeping definitions in generated data
//! avoids maintaining divergent handwritten copies while the simulation is
//! being ported.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

const EMBEDDED_CATALOG: &str = include_str!("../data/catalog.json");
/// Rust-only naval warfare: yards, ships and naval upgrades (see [`merge_naval`]).
const EMBEDDED_NAVAL: &str = include_str!("../data/naval.json");

#[derive(Clone, Debug)]
pub struct GameCatalog {
    raw: Value,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CatalogCounts {
    pub factions: usize,
    pub generals: usize,
    pub units: usize,
    pub buildings: usize,
    pub upgrades: usize,
    pub maps: usize,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct MapPoint {
    pub x: f64,
    pub z: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MapLayout {
    pub id: String,
    pub name: String,
    pub biome: String,
    pub players: usize,
    pub grid_size: usize,
    pub symmetry: usize,
    pub seed: u32,
    pub starts: Vec<MapPoint>,
    pub supply_piles: Vec<MapPoint>,
    pub derricks: Vec<MapPoint>,
    pub refineries: Vec<MapPoint>,
    pub strongpoints: Vec<MapPoint>,
}

impl MapLayout {
    fn from_value(value: &Value) -> Option<Self> {
        let sector = value.get("sector")?;
        let center = value.get("center");
        let symmetry = value.get("sym")?.as_u64()? as usize;
        if symmetry == 0 {
            return None;
        }
        let mut layout = Self {
            id: value.get("id")?.as_str()?.to_owned(),
            name: value.get("name")?.as_str()?.to_owned(),
            biome: value.get("biome")?.as_str()?.to_owned(),
            players: value.get("players")?.as_u64()? as usize,
            grid_size: value.get("N")?.as_u64()? as usize,
            symmetry,
            seed: value.get("seed")?.as_u64()? as u32,
            starts: Vec::new(),
            supply_piles: Vec::new(),
            derricks: Vec::new(),
            refineries: Vec::new(),
            strongpoints: Vec::new(),
        };
        layout.starts = expand_points(sector, center, "starts", symmetry, false);
        layout.supply_piles = expand_points(sector, center, "piles", symmetry, true);
        layout.derricks = expand_points(sector, center, "derricks", symmetry, true);
        layout.refineries = expand_points(sector, center, "refineries", symmetry, true);
        layout.strongpoints = expand_points(sector, center, "forts", symmetry, true);
        (layout.starts.len() == layout.players).then_some(layout)
    }
}

fn expand_points(
    sector: &Value,
    center: Option<&Value>,
    key: &str,
    symmetry: usize,
    include_center: bool,
) -> Vec<MapPoint> {
    let mut points = Vec::new();
    if let Some(features) = sector.get(key).and_then(Value::as_array) {
        for k in 0..symmetry {
            let angle = std::f64::consts::TAU * k as f64 / symmetry as f64;
            let (sin, cos) = angle.sin_cos();
            for feature in features {
                let Some(pair) = feature.as_array() else {
                    continue;
                };
                let (Some(x), Some(z)) = (
                    pair.first().and_then(Value::as_f64),
                    pair.get(1).and_then(Value::as_f64),
                ) else {
                    continue;
                };
                points.push(MapPoint {
                    x: x * cos - z * sin,
                    z: x * sin + z * cos,
                });
            }
        }
    }
    if include_center {
        if let Some(features) = center.and_then(|c| c.get(key)).and_then(Value::as_array) {
            for feature in features {
                let Some(pair) = feature.as_array() else {
                    continue;
                };
                let (Some(x), Some(z)) = (
                    pair.first().and_then(Value::as_f64),
                    pair.get(1).and_then(Value::as_f64),
                ) else {
                    continue;
                };
                points.push(MapPoint { x, z });
            }
        }
    }
    points
}

impl GameCatalog {
    /// Parse a catalog JSON document and reject unknown or incomplete schemas.
    pub fn from_json(source: &str) -> Result<Self, String> {
        let raw: Value = serde_json::from_str(source).map_err(|e| e.to_string())?;
        if raw.get("schema").and_then(Value::as_u64) != Some(1) {
            return Err("unsupported catalog schema".into());
        }
        for key in [
            "factions",
            "generals",
            "units",
            "buildings",
            "upgrades",
            "maps",
        ] {
            if raw.get(key).is_none() {
                return Err(format!("catalog is missing {key}"));
            }
        }
        if !raw["maps"].is_array() {
            return Err("catalog maps must be an array".into());
        }
        Ok(Self { raw })
    }

    /// The validated, generated game data embedded in the Rust library.
    pub fn embedded() -> &'static Self {
        static CATALOG: OnceLock<GameCatalog> = OnceLock::new();
        CATALOG.get_or_init(|| {
            let mut c = Self::from_json(EMBEDDED_CATALOG)
                .expect("generated game catalog must be valid JSON with a supported schema");
            let naval: Value =
                serde_json::from_str(EMBEDDED_NAVAL).expect("naval.json must be valid JSON");
            merge_naval(&mut c.raw, &naval);
            c
        })
    }

    pub fn counts(&self) -> CatalogCounts {
        CatalogCounts {
            factions: self.object("factions").count(),
            generals: self.object("generals").count(),
            units: self.object("units").count(),
            buildings: self.object("buildings").count(),
            upgrades: self.object("upgradesById").count(),
            maps: self.raw["maps"].as_array().map_or(0, Vec::len),
        }
    }

    pub fn faction(&self, id: &str) -> Option<&Value> {
        self.raw["factions"].get(id)
    }

    pub fn general(&self, id: &str) -> Option<&Value> {
        self.raw["generals"].get(id)
    }

    pub fn unit(&self, id: &str) -> Option<&Value> {
        self.raw["units"].get(id)
    }

    pub fn building(&self, id: &str) -> Option<&Value> {
        self.raw["buildings"].get(id)
    }

    pub fn upgrade(&self, id: &str) -> Option<&Value> {
        self.raw["upgradesById"].get(id)
    }

    pub fn power(&self, id: &str) -> Option<&Value> {
        self.raw["powers"].get(id)
    }

    pub fn map(&self, id: &str) -> Option<&Value> {
        self.raw["maps"].as_array()?.iter().find(|m| m["id"] == id)
    }

    /// Expand the authored symmetric layout into world-space player starts and
    /// capturable/resource objective locations.
    pub fn map_layout(&self, id: &str) -> Option<MapLayout> {
        MapLayout::from_value(self.map(id)?)
    }

    pub fn biome(&self, id: &str) -> Option<&Value> {
        self.raw["biomes"].get(id)
    }

    pub fn raw(&self) -> &Value {
        &self.raw
    }

    fn object(&self, key: &str) -> Box<dyn Iterator<Item = (&str, &Value)> + '_> {
        match self.raw[key].as_object() {
            Some(value) => Box::new(value.iter().map(|(k, v)| (k.as_str(), v))),
            None => Box::new(std::iter::empty()),
        }
    }
}

/// Merge the Rust-side naval file into a parsed catalog: each faction gets a
/// naval yard (role `navalyard`) on its build list that trains the
/// faction's ships, the ships themselves, the naval upgrades researched at
/// the yard, and the `navyW` weights its bot uses.
pub fn merge_naval(raw: &mut Value, naval: &Value) {
    let factions: Vec<String> = raw["factions"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    for f in &factions {
        let ashfall = f == "ashfall";
        let mut b = naval["building"].as_object().cloned().unwrap_or_default();
        let id = format!("{f}_navalyard");
        let size = b.get("size").and_then(Value::as_f64).unwrap_or(5.0);
        let scale = |b: &mut serde_json::Map<String, Value>, k: &str| {
            if let Some(v) = b.get(k).and_then(Value::as_f64) {
                // Ashfall builds are a fifth cheaper and weaker, and need no power.
                let v = if k == "cost" { (v * 0.8 / 50.0).round() * 50.0 } else { (v * 0.8).round() };
                b.insert(k.into(), v.into());
            }
        };
        if ashfall {
            scale(&mut b, "cost");
            scale(&mut b, "hp");
            b.insert("power".into(), 0.into());
        }
        b.insert("id".into(), id.clone().into());
        b.insert("role".into(), "navalyard".into());
        b.insert("f".into(), f.clone().into());
        b.insert("name".into(), naval["names"][f].clone());
        b.insert("kind".into(), "bld".into());
        b.insert("armor".into(), "bld".into());
        b.insert("tags".into(), serde_json::json!(["bld"]));
        // r = size * CS / 2 with CS = 2, as data.js lays out buildings.
        b.insert("r".into(), size.into());
        if let Some(o) = raw["buildings"].as_object_mut() {
            o.insert(id, Value::Object(b));
        }
        let fd = &mut raw["factions"][f.as_str()];
        if let Some(names) = fd["names"].as_object_mut() {
            names.insert("navalyard".into(), naval["names"][f].clone());
        }
        if let Some(builds) = fd["builds"].as_array_mut() {
            if !builds.iter().any(|v| v == "navalyard") {
                builds.push("navalyard".into());
            }
        }
        if let Some(trains) = fd["trains"].as_object_mut() {
            trains.insert("navalyard".into(), naval["trains"][f].clone());
        }
        fd["navyW"] = naval["navyW"][f].clone();
    }
    if let Some(units) = naval["units"].as_object() {
        for (id, u) in units {
            let mut u = u.as_object().cloned().unwrap_or_default();
            u.insert("id".into(), id.clone().into());
            u.insert("kind".into(), "unit".into());
            u.insert("naval".into(), true.into());
            u.insert("mk".into(), "ship".into());
            u.entry("turn").or_insert(2.into());
            if let Some(o) = raw["units"].as_object_mut() {
                o.insert(id.clone(), Value::Object(u));
            }
        }
    }
    for u in naval["upgrades"].as_array().into_iter().flatten() {
        let (Some(id), Some(f)) = (u["id"].as_str(), u["f"].as_str()) else {
            continue;
        };
        if raw["upgradesById"].get(id).is_some() {
            continue;
        }
        if let Some(by_id) = raw["upgradesById"].as_object_mut() {
            by_id.insert(id.to_owned(), u.clone());
        }
        if let Some(list) = raw["upgrades"][f].as_array_mut() {
            list.push(u.clone());
        }
    }
}
