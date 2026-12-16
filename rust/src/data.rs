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
/// Rust-only logistics additions (see [`merge_logistics`]).
const EMBEDDED_LOGISTICS: &str = include_str!("../data/logistics.json");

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

/// Merge the Rust-side logistics file into a parsed catalog: every
/// faction's hauler gets the `hauler` tag and is also trained at the depot
/// (Logistics Hub), and the file's hauler upgrades are added to the
/// faction's upgrade list, researched at the depot.
pub fn merge_logistics(raw: &mut Value, extra: &Value) {
    let factions: Vec<(String, String)> = raw["factions"]
        .as_object()
        .map(|o| {
            o.iter()
                .filter_map(|(f, d)| Some((f.clone(), d["hauler"].as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default();
    for (f, hauler) in &factions {
        if let Some(tags) = raw["units"][hauler.as_str()]["tags"].as_array_mut() {
            if !tags.iter().any(|t| t == "hauler") {
                tags.push("hauler".into());
            }
        }
        if let Some(trains) = raw["factions"][f.as_str()]["trains"].as_object_mut() {
            let depot = trains
                .entry("depot")
                .or_insert_with(|| Value::Array(Vec::new()));
            if let Some(list) = depot.as_array_mut() {
                if !list.iter().any(|v| v == hauler.as_str()) {
                    list.push(hauler.as_str().into());
                }
            }
        }
    }
    for u in extra["upgrades"].as_array().into_iter().flatten() {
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
            let extra: Value =
                serde_json::from_str(EMBEDDED_LOGISTICS).expect("logistics.json is valid JSON");
            merge_logistics(&mut c.raw, &extra);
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
