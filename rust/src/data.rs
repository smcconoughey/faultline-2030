//! Data-driven access to the original game's complete authored catalog.
//!
//! `catalog.json` is generated from `src/data.js` and `src/maps.js` by
//! `tools/export-rust-catalog.mjs`. Keeping definitions in generated data
//! avoids maintaining divergent handwritten copies while the simulation is
//! being ported.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::OnceLock;

const EMBEDDED_CATALOG: &str = include_str!("../data/catalog.json");
/// Rust-only naval warfare: yards, ships and naval upgrades (see [`merge_naval`]).
const EMBEDDED_NAVAL: &str = include_str!("../data/naval.json");
/// Rust-only logistics additions (see [`merge_logistics`]).
const EMBEDDED_LOGISTICS: &str = include_str!("../data/logistics.json");
/// Per-unit upgrades, extra faction upgrades and tech-tree patches that the
/// Rust game adds on top of the generated catalog (see [`merge_tech`]).
const EMBEDDED_BONUS: &str = include_str!("../data/bonus.json");
/// Rust-only airships: Russian bombardment blimp, Chinese spy balloon (see [`merge_airships`]).
const EMBEDDED_AIRSHIPS: &str = include_str!("../data/airships.json");
const EMBEDDED_TECH: &str = include_str!("../data/unit_upgrades.json");
/// Civilians and covert assets (see [`merge_covert`]).
const EMBEDDED_COVERT: &str = include_str!("../data/covert.json");
/// Gen. Hegseth's robots, buildings and roster (see [`merge_autonomous`]).
const EMBEDDED_AUTONOMOUS: &str = include_str!("../data/autonomous.json");

#[derive(Clone, Debug)]
pub struct GameCatalog {
    raw: Value,
}

/// Nothing may depend on the order such a map runs in.
pub(crate) type Quick<K, V> = HashMap<K, V, BuildHasherDefault<Fnv>>;
type ById = Quick<&'static str, &'static Value>;

struct Index {
    /// Units, then buildings, and from where on it is buildings.
    all: Vec<(&'static str, &'static Value)>,
    built: usize,
    units: Quick<&'static str, usize>,
    buildings: Quick<&'static str, usize>,
    /// The other tables things are looked up in all the time, by name.
    tables: [ById; 5],
}

const TABLES: [&str; 5] = ["factions", "rosters", "forces", "generals", "upgradesById"];

impl Index {
    /// The definitions of the embedded catalog by id. A step of the
    /// simulation looks up thousands of them.
    fn get() -> &'static Self {
        static INDEX: OnceLock<Index> = OnceLock::new();
        INDEX.get_or_init(|| {
            let of = |kind: &str| GameCatalog::embedded().raw[kind].as_object().into_iter().flatten().map(|(id, d)| (id.as_str(), d));
            let mut all: Vec<_> = of("units").collect();
            let built = all.len();
            all.extend(of("buildings"));
            let places = |from: usize, to: usize| all[from..to].iter().enumerate().map(|(i, d)| (d.0, from + i)).collect();
            Self { units: places(0, built), buildings: places(built, all.len()), tables: TABLES.map(|t| of(t).collect()), built, all }
        })
    }
}

/// The place of an entity's definition in the catalog, once it was looked up.
#[derive(Debug, Default)]
pub struct Place(std::sync::atomic::AtomicU32);

impl Clone for Place {
    fn clone(&self) -> Self {
        Self(self.0.load(std::sync::atomic::Ordering::Relaxed).into())
    }
}

/// The definition of a unit or building, for one asked about over and over.
pub(crate) fn definition(id: &str, building: bool, place: &Place) -> Option<&'static Value> {
    numbered(id, building, place).map(|n| Index::get().all[n].1)
}

/// `a == b` for short ids, without a call.
#[inline]
fn alike(a: &str, b: &str) -> bool {
    let (a, b, n) = (a.as_bytes(), b.as_bytes(), a.len());
    if n != b.len() || n < 8 {
        return a == b;
    }
    let word = |of: &[u8]| of.try_into().map_or(0, u64::from_ne_bytes);
    // The last eight may overlap the ones before.
    word(&a[n - 8..]) == word(&b[n - 8..]) && a.chunks_exact(8).zip(b.chunks_exact(8)).all(|(a, b)| word(a) == word(b))
}

/// Which one of [`defined`] that is.
pub(crate) fn numbered(id: &str, building: bool, place: &Place) -> Option<usize> {
    use std::sync::atomic::Ordering::Relaxed;
    let index = Index::get();
    let n = place.0.load(Relaxed) as usize;
    if index.all.get(n).is_some_and(|k| alike(k.0, id)) && building == (n >= index.built) {
        return Some(n);
    }
    let n = *if building { &index.buildings } else { &index.units }.get(id)?;
    place.0.store(n as u32, Relaxed);
    Some(n)
}

/// Every unit and building there is, for tables of what follows from them.
pub(crate) fn defined() -> impl Iterator<Item = &'static Value> {
    Index::get().all.iter().map(|d| d.1)
}

/// Quick for short ids: eight letters at a time.
pub(crate) struct Fnv(u64);

impl Fnv {
    #[inline]
    fn mix(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(23) ^ n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv {
    #[inline]
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        if let Some(last) = bytes.last_chunk::<8>() {
            for b in bytes.chunks_exact(8) {
                self.mix(u64::from_le_bytes(b.try_into().expect("eight")));
            }
            self.mix(u64::from_le_bytes(*last));
        } else if let (Some(a), Some(b)) = (bytes.first_chunk::<4>(), bytes.last_chunk::<4>()) {
            self.mix(u64::from(u32::from_le_bytes(*a)) << 32 | u64::from(u32::from_le_bytes(*b)));
        } else {
            for b in bytes {
                self.mix(u64::from(*b));
            }
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.0 = self.0.wrapping_add(u64::from(n));
    }

    #[inline]
    fn write_i64(&mut self, n: i64) {
        self.mix(n as u64);
    }
}

/// `d[key]` of a catalog entry, looked for only once. Entries and the names
/// in the code live for ever, so their addresses do for finding it again.
pub(crate) trait Look {
    fn look(self, key: &'static str) -> &'static Value;
}

struct Found {
    at: (usize, usize, usize),
    value: &'static Value,
    next: OnceLock<Box<Found>>,
}

static FOUND: [OnceLock<Box<Found>>; 8192] = [const { OnceLock::new() }; 8192];

impl Look for &'static Value {
    #[inline]
    fn look(self, key: &'static str) -> &'static Value {
        let at = (std::ptr::from_ref(self) as usize, key.as_ptr() as usize, key.len());
        let h = (at.0 as u64 >> 4).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (at.1 as u64).wrapping_mul(0xd6e8_feb8_6659_fd93);
        let mut slot = &FOUND[(h >> 51) as usize];
        loop {
            let f = slot.get_or_init(|| Box::new(Found { at, value: &self[key], next: OnceLock::new() }));
            if f.at == at {
                return f.value;
            }
            slot = &f.next;
        }
    }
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

/// Where a meteorite came down: the crater, the way it came, the plot for a
/// mine beside it, and how many times as much as the others it yields.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Crash {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub heading: f64,
    pub plot: MapPoint,
    pub rich: i32,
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
    pub ports: Vec<MapPoint>,
    pub landmarks: Vec<MapPoint>,
    pub depots: Vec<MapPoint>,
    pub heavyguns: Vec<MapPoint>,
    pub pads: Vec<MapPoint>,
    #[serde(default)]
    pub airheads: Vec<MapPoint>,
    #[serde(default)]
    pub batteries: Vec<MapPoint>,
    #[serde(default)]
    pub radars: Vec<MapPoint>,
    #[serde(default)]
    pub hospitals: Vec<MapPoint>,
    #[serde(default)]
    pub armsworks: Vec<MapPoint>,
    #[serde(default)]
    pub bunkers: Vec<MapPoint>,
    #[serde(default)]
    pub banks: Vec<MapPoint>,
    #[serde(default)]
    pub lockhouses: Vec<MapPoint>,
    #[serde(default)]
    pub crashes: Vec<Crash>,
    /// The plots beside them.
    #[serde(default)]
    pub mines: Vec<MapPoint>,
    #[serde(default)]
    pub fabs: Vec<MapPoint>,
    /// How many times as much as the others each of `fabs` makes.
    #[serde(default)]
    pub fab_rich: Vec<i32>,
    /// Credits every two seconds from a kind of site, where this map pays
    /// something else than the others.
    #[serde(default)]
    pub pays: std::collections::BTreeMap<String, i32>,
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
            ports: Vec::new(),
            landmarks: Vec::new(),
            depots: Vec::new(),
            heavyguns: Vec::new(),
            pads: Vec::new(),
            airheads: Vec::new(),
            batteries: Vec::new(),
            radars: Vec::new(),
            hospitals: Vec::new(),
            armsworks: Vec::new(),
            bunkers: Vec::new(),
            banks: Vec::new(),
            lockhouses: Vec::new(),
            crashes: Vec::new(),
            mines: Vec::new(),
            fabs: Vec::new(),
            fab_rich: Vec::new(),
            pays: value["pays"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_i64()? as i32))).collect(),
        };
        layout.starts = expand_points(sector, center, "starts", symmetry, false);
        layout.supply_piles = expand_points(sector, center, "piles", symmetry, true);
        layout.derricks = expand_points(sector, center, "derricks", symmetry, true);
        layout.refineries = expand_points(sector, center, "refineries", symmetry, true);
        layout.strongpoints = expand_points(sector, center, "forts", symmetry, true);
        layout.ports = expand_points(sector, center, "ports", symmetry, true);
        layout.landmarks = expand_points(sector, center, "landmarks", symmetry, true);
        layout.depots = expand_points(sector, center, "depots", symmetry, true);
        layout.heavyguns = expand_points(sector, center, "heavyguns", symmetry, true);
        layout.pads = expand_points(sector, center, "pads", symmetry, true);
        layout.airheads = expand_points(sector, center, "airheads", symmetry, true);
        layout.batteries = expand_points(sector, center, "batteries", symmetry, true);
        layout.radars = expand_points(sector, center, "radars", symmetry, true);
        layout.hospitals = expand_points(sector, center, "hospitals", symmetry, true);
        layout.armsworks = expand_points(sector, center, "armsworks", symmetry, true);
        layout.bunkers = expand_points(sector, center, "bunkers", symmetry, true);
        layout.banks = expand_points(sector, center, "banks", symmetry, true);
        layout.lockhouses = expand_points(sector, center, "lockhouses", symmetry, true);
        // These stand where they are, not once for each player.
        let own = |key: &str| center.and_then(|c| c[key].as_array()).into_iter().flatten().filter_map(Value::as_array);
        layout.crashes = own("crashes")
            .filter_map(|c| {
                let n = |i: usize| c.get(i).and_then(Value::as_f64);
                Some(Crash { x: n(0)?, z: n(1)?, radius: n(2)?, heading: n(3)?, plot: MapPoint { x: n(4)?, z: n(5)? }, rich: n(6).unwrap_or(1.0) as i32 })
            })
            .collect();
        layout.mines = layout.crashes.iter().map(|c| c.plot).collect();
        layout.fabs = own("fabs").filter_map(|f| Some(MapPoint { x: f.first()?.as_f64()?, z: f.get(1)?.as_f64()? })).collect();
        layout.fab_rich = own("fabs").map(|f| f.get(2).and_then(Value::as_i64).unwrap_or(1) as i32).collect();
        (layout.starts.len() == layout.players).then_some(layout)
    }
}

/// sin and cos of `k / n` of a full turn, from square roots and products
/// only. `f64::sin_cos` comes from the platform's C library and may round
/// differently on Windows, macOS and Linux, which would put map features a
/// hair apart and desync mixed LAN games.
pub(crate) fn turn(k: usize, n: usize) -> (f64, f64) {
    let base = match n {
        0 | 1 => return (0.0, 1.0),
        2 => (0.0, -1.0),
        3 => (3f64.sqrt() / 2.0, -0.5),
        4 => (1.0, 0.0),
        5 => ((10.0 + 2.0 * 5f64.sqrt()).sqrt() / 4.0, (5f64.sqrt() - 1.0) / 4.0),
        6 => (3f64.sqrt() / 2.0, 0.5),
        8 => (0.5f64.sqrt(), 0.5f64.sqrt()),
        _ => return (std::f64::consts::TAU * k as f64 / n as f64).sin_cos(),
    };
    let (mut sin, mut cos) = (0.0f64, 1.0f64);
    for _ in 0..k % n {
        (sin, cos) = (sin * base.1 + cos * base.0, cos * base.1 - sin * base.0);
    }
    (sin, cos)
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
            let (sin, cos) = turn(k, symmetry);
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

/// Ground a map levels or paves, which drains: round places [x, z, radius] and
/// roads [x, z, x, z, half width], metres.
pub(crate) fn drained(map_id: &str) -> (Vec<[f64; 3]>, Vec<[f64; 5]>) {
    const PADS: [(&str, f64); 19] = [
        ("piles", 9.0), ("derricks", 8.0), ("refineries", 14.0), ("yards", 12.0), ("forts", 6.0), ("ports", 15.0), ("landmarks", 12.0),
        ("depots", 12.0), ("heavyguns", 14.0), ("pads", 15.0), ("airheads", 19.0), ("armsworks", 15.0), ("lockhouses", 9.0), ("fabs", 14.0),
        ("batteries", 13.0), ("radars", 13.0), ("hospitals", 13.0), ("bunkers", 13.0), ("banks", 13.0),
    ];
    let Some(m) = GameCatalog::embedded().map(map_id) else { return Default::default() };
    let symmetry = m["sym"].as_u64().unwrap_or(1).max(1) as usize;
    let pads = PADS.iter().flat_map(|&(key, r)| expand_points(&m["sector"], m.get("center"), key, symmetry, true).into_iter().map(move |p| [p.x, p.z, r])).collect();
    let mut roads = Vec::new();
    let mut lay = |from: &Value, (sin, cos): (f64, f64)| {
        for r in from["roads"].as_array().into_iter().flatten() {
            let pts: Vec<(f64, f64)> = r["pts"].as_array().into_iter().flatten().filter_map(|p| Some((p[0].as_f64()?, p[1].as_f64()?))).map(|(x, z)| (x * cos - z * sin, x * sin + z * cos)).collect();
            let half = r["w"].as_f64().unwrap_or(0.0) / 2.0;
            roads.extend(pts.windows(2).map(|p| [p[0].0, p[0].1, p[1].0, p[1].1, half]));
        }
    };
    for k in 0..symmetry {
        lay(&m["sector"], turn(k, symmetry));
    }
    lay(&m["center"], (0.0, 1.0));
    (pads, roads)
}

/// Low ground a map means to flood: `hollows`, [x, z, radius, metres dug].
pub(crate) fn hollows(map_id: &str) -> Vec<crate::basins::Hollow> {
    let Some(m) = GameCatalog::embedded().map(map_id) else { return Vec::new() };
    let symmetry = m["sym"].as_u64().unwrap_or(1).max(1) as usize;
    let reach = |from: &Value| from["hollows"].as_array().into_iter().flatten().map(|h| h[2].as_f64().unwrap_or(0.0)).collect::<Vec<_>>();
    let (mine, middle) = (reach(&m["sector"]), reach(&m["center"]));
    let radii = std::iter::repeat_n(&mine, symmetry).flatten().chain(&middle);
    expand_points(&m["sector"], m.get("center"), "hollows", symmetry, true)
        .into_iter()
        .zip(radii)
        .map(|(p, &r)| crate::basins::Hollow { x: p.x, z: p.z, r, ford: false })
        .collect()
}

/// Round to the nearest 50.
fn round50(v: f64) -> f64 {
    (v / 50.0).round() * 50.0
}

/// Merge the Rust-side tech file into a parsed catalog:
///
/// - `units`: upgrades for single units, `uu_<unit>_<tier>`, listed under
///   `unitUpgrades[faction]` and in `upgradesById`. Each applies only to that
///   unit (`unit` field) and is bought where the unit is built. Tier II also
///   needs the faction's advanced building (`req`: `advanced[faction]`), and
///   tier I when the unit has one (`needs`). Cost and time scale with the
///   unit's cost unless the entry gives them.
/// - `faction`: extra faction-wide upgrades, appended to `upgrades[faction]`.
/// - `patch`: fields merged into existing upgrades (prerequisite chains).
pub fn merge_tech(raw: &mut Value, tech: &Value) {
    let mut by_id = raw["upgradesById"].as_object().cloned().unwrap_or_default();
    let mut unit_ups = serde_json::Map::new();
    if let Some(units) = tech["units"].as_object() {
        for (unit, tiers) in units {
            let Some(def) = raw["units"].get(unit) else { continue };
            let f = def["f"].as_str().unwrap_or("").to_owned();
            let trained_at = |side: &Value| {
                side["trains"].as_object().and_then(|t| {
                    t.iter()
                        .find(|(_, ids)| ids.as_array().is_some_and(|a| a.iter().any(|v| v == unit)))
                        .map(|(role, _)| role.clone())
                })
            };
            let bld = tech["bld"][unit]
                .as_str()
                .map(str::to_owned)
                .or_else(|| trained_at(&raw["factions"][&f]))
                .or_else(|| raw["forces"].as_object()?.values().filter(|s| s["key"] == f.as_str()).find_map(trained_at));
            let Some(bld) = bld else { continue };
            let unit_cost = def["cost"].as_f64().unwrap_or(500.0);
            let mut last = None;
            for (i, t) in tiers.as_array().into_iter().flatten().enumerate() {
                let Some(mut u) = t.as_object().cloned() else { continue };
                let tier = u.get("tier").and_then(Value::as_u64).unwrap_or(i as u64 + 1);
                let id = format!("uu_{unit}_{tier}");
                let (k, lo, hi, t0) = if tier == 1 { (0.8, 300.0, 1400.0, 20.0) } else { (1.25, 500.0, 2200.0, 30.0) };
                let cost = u.get("cost").and_then(Value::as_f64).unwrap_or_else(|| round50((unit_cost * k).clamp(lo, hi)));
                let time = u.get("time").and_then(Value::as_f64).unwrap_or_else(|| (t0 + cost / 100.0).round().min(60.0));
                u.insert("id".into(), id.clone().into());
                u.insert("f".into(), f.clone().into());
                u.insert("unit".into(), unit.clone().into());
                u.insert("tier".into(), tier.into());
                u.insert("bld".into(), bld.clone().into());
                u.insert("cost".into(), cost.into());
                u.insert("time".into(), time.into());
                u.entry("tags").or_insert_with(|| Value::Array(Vec::new()));
                if let Some(needs) = last.replace(id.clone()) {
                    u.insert("needs".into(), Value::String(needs));
                }
                if tier > 1 {
                    if let Some(adv) = tech["advanced"][&f].as_str() {
                        u.insert("req".into(), adv.into());
                    }
                }
                let u = Value::Object(u);
                by_id.insert(id, u.clone());
                if let Value::Array(list) = unit_ups.entry(f.clone()).or_insert_with(|| Value::Array(Vec::new())) {
                    list.push(u);
                }
            }
        }
    }
    for u in tech["faction"].as_array().into_iter().flatten() {
        let (Some(id), Some(f)) = (u["id"].as_str(), u["f"].as_str()) else { continue };
        by_id.insert(id.to_owned(), u.clone());
        if let Some(list) = raw["upgrades"][f].as_array_mut() {
            list.push(u.clone());
        }
    }
    if let Some(patch) = tech["patch"].as_object() {
        for (id, fields) in patch {
            let Some(fields) = fields.as_object() else { continue };
            if let Some(Value::Object(u)) = by_id.get_mut(id) {
                for (k, v) in fields {
                    u.insert(k.clone(), v.clone());
                }
            }
            if let Some(f) = by_id.get(id).and_then(|u| u["f"].as_str()).map(str::to_owned) {
                for u in raw["upgrades"][&f].as_array_mut().into_iter().flatten() {
                    if u["id"] == id.as_str() {
                        if let Some(u) = u.as_object_mut() {
                            for (k, v) in fields {
                                u.insert(k.clone(), v.clone());
                            }
                        }
                    }
                }
            }
        }
    }
    raw["upgradesById"] = Value::Object(by_id);
    raw["unitUpgrades"] = Value::Object(unit_ups);
}

/// Copy every field of `from` into the object `into`.
fn lay_over(into: &mut Value, from: &Value) {
    if let (Some(into), Some(from)) = (into.as_object_mut(), from.as_object()) {
        for (k, v) in from {
            into.insert(k.clone(), v.clone());
        }
    }
}

/// Merge a general with their own roster (`autonomous.json`).
fn merge_autonomous(raw: &mut Value, auto: &Value) {
    // Everything here belongs to this general alone.
    let gen = auto["general"].as_object().and_then(|g| g.keys().next()).cloned().unwrap_or_default();
    for (id, u) in auto["units"].as_object().into_iter().flatten() {
        let mut def = u["base"].as_str().map_or_else(|| serde_json::json!({}), |b| raw["units"][b].clone());
        lay_over(&mut def, u);
        def["id"] = id.clone().into();
        def["gen"] = gen.clone().into();
        raw["units"][id] = def;
    }
    for (id, b) in auto["buildings"].as_object().into_iter().flatten() {
        let mut def = serde_json::json!({ "f": "coalition", "kind": "bld", "armor": "bld", "tags": ["bld"], "sight": 26 });
        lay_over(&mut def, b);
        def["id"] = id.clone().into();
        def["r"] = def["size"].clone();
        def["gen"] = gen.clone().into();
        raw["buildings"][id] = def;
    }
    for (id, p) in auto["powers"].as_object().into_iter().flatten() {
        let mut def = p.clone();
        def["id"] = id.clone().into();
        raw["powers"][id] = def;
    }
    let (kits, docs) = (auto["kits"].clone(), auto["docs"].clone());
    lay_over(&mut raw["kits"], &kits);
    lay_over(&mut raw["autonomousOrders"], &docs);
    for (id, more) in auto["addDocs"].as_object().into_iter().flatten() {
        if let (Some(list), Some(more)) = (raw["units"][id]["auton"].as_array_mut(), more.as_array()) {
            list.extend(more.iter().cloned());
        }
    }
    for (id, g) in auto["general"].as_object().into_iter().flatten() {
        let f = g["f"].as_str().unwrap_or("coalition").to_owned();
        if let Some(opts) = raw["choices"][&f]["opts"].as_array_mut() {
            opts.push(auto["doctrine"].clone());
        }
        let mut force = raw["factions"][&f].clone();
        for (k, v) in auto["force"].as_object().into_iter().flatten() {
            match k.as_str() {
                "names" => lay_over(&mut force["names"], v),
                _ => force[k.as_str()] = v.clone(),
            }
        }
        // What star metal and chips buy is open to every general of the nation.
        let found: Vec<Value> = raw["factions"][&f]["trains"]["factory"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|u| raw["units"][u.as_str().unwrap_or("")]["mat"].is_string())
            .cloned()
            .collect();
        if let Some(list) = force["trains"]["factory"].as_array_mut() {
            list.extend(found);
        }
        raw["generals"][id] = g.clone();
        if !raw["forces"].is_object() {
            raw["forces"] = serde_json::json!({});
        }
        raw["forces"][id] = force;
    }
}

/// The roster of every general who goes `without` some of the nation's units
/// (data.js): the nation's own entry minus those, kept as `rosters[general]`.
/// `without` also takes building roles that would have nothing to do. Runs
/// last, once every other file has added its units.
fn add_rosters(raw: &mut Value) {
    let mut rosters = serde_json::Map::new();
    for (id, g) in raw["generals"].as_object().into_iter().flatten() {
        let Some(gone) = g["without"].as_array().filter(|w| !w.is_empty()) else { continue };
        let Some(mut force) = g["f"].as_str().and_then(|f| raw["factions"].get(f)).cloned() else { continue };
        // What no other general of the nation goes without comes first, behind the
        // line infantry, so a unit keeps its key from one general to the next.
        let rare: Vec<&Value> = raw["generals"]
            .as_object()
            .into_iter()
            .flat_map(|all| all.values())
            .filter(|o| o["f"] == g["f"])
            .flat_map(|o| o["without"].as_array().into_iter().flatten())
            .collect();
        for list in force["trains"].as_object_mut().into_iter().flat_map(|t| t.values_mut()).filter_map(Value::as_array_mut) {
            list.retain(|u| !gone.contains(u) && raw["units"][u.as_str().unwrap_or("")]["gen"].as_str().is_none_or(|o| o == id));
            if let Some((_, rest)) = list.split_first_mut() {
                rest.sort_by_key(|u| rare.contains(&&*u) || raw["units"][u.as_str().unwrap_or("")]["gen"].is_string());
            }
        }
        if let Some(b) = force["builds"].as_array_mut() {
            b.retain(|r| !gone.contains(r));
        }
        for b in force["bos"].as_array_mut().into_iter().flatten().filter_map(Value::as_array_mut) {
            b.retain(|r| !gone.contains(r));
        }
        if let Some(p) = force["powers"].as_array_mut() {
            p.retain(|p| !gone.contains(&raw["powers"][p.as_str().unwrap_or("")]["bld"]));
        }
        lay_over(&mut force["opening"], &g["opening"]);
        rosters.insert(id.clone(), force);
    }
    raw["rosters"] = Value::Object(rosters);
    // The general's own cards of powers, laid over the shared ones.
    let mut calls = serde_json::Map::new();
    for (id, g) in raw["generals"].as_object().into_iter().flatten() {
        for (p, own) in g["calls"].as_object().into_iter().flatten() {
            let mut card = raw["powers"][p.as_str()].clone();
            lay_over(&mut card, own);
            calls.entry(id.clone()).or_insert_with(|| serde_json::json!({}))[p.as_str()] = card;
        }
    }
    raw["calls"] = Value::Object(calls);
}

impl GameCatalog {
    /// Upgrades a faction can buy for single unit types, tier I then II per
    /// unit, in roster order of the merged tech file.
    pub fn unit_upgrades(&self, faction: &str) -> &[Value] {
        self.raw["unitUpgrades"][faction].as_array().map_or(&[], Vec::as_slice)
    }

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
            let extra: Value =
                serde_json::from_str(EMBEDDED_LOGISTICS).expect("logistics.json is valid JSON");
            merge_logistics(&mut c.raw, &extra);
            let air: Value =
                serde_json::from_str(EMBEDDED_AIRSHIPS).expect("airships.json must be valid JSON");
            merge_airships(&mut c.raw, &air);
            let auto: Value =
                serde_json::from_str(EMBEDDED_AUTONOMOUS).expect("autonomous.json must be valid JSON");
            merge_autonomous(&mut c.raw, &auto);
            let tech: Value =
                serde_json::from_str(EMBEDDED_TECH).expect("unit_upgrades.json must be valid JSON");
            merge_tech(&mut c.raw, &tech);
            let bonus: Value =
                serde_json::from_str(EMBEDDED_BONUS).expect("bonus.json must be valid JSON");
            merge_bonus(&mut c.raw, &bonus);
            let covert: Value =
                serde_json::from_str(EMBEDDED_COVERT).expect("covert.json must be valid JSON");
            merge_covert(&mut c.raw, &covert);
            add_rosters(&mut c.raw);
            add_france(&mut c.raw);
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
        self.entry(0, id)
    }

    /// What a side actually fields: its general's own roster if they have
    /// one (`forces`), what they keep of the faction's (`rosters`), otherwise
    /// the faction's entry.
    pub fn force(&self, faction: &str, general: &str) -> Option<&Value> {
        self.entry(1, general).or_else(|| self.whole_force(faction, general))
    }

    /// The same with nothing held back: scripted missions.
    pub fn whole_force(&self, faction: &str, general: &str) -> Option<&Value> {
        self.entry(2, general).or_else(|| self.faction(faction))
    }

    /// The building a force (from [`Self::force`]) puts up for `role`.
    pub fn force_building(&self, force: &Value, role: &str) -> Option<&Value> {
        match force["bld"][role].as_str() {
            Some(id) => self.building(id),
            None => self.building(&format!("{}_{role}", force["key"].as_str()?)),
        }
    }

    pub fn general(&self, id: &str) -> Option<&Value> {
        self.entry(3, id)
    }

    pub fn unit(&self, id: &str) -> Option<&Value> {
        match self.index() {
            Some(i) => i.units.get(id).map(|n| i.all[*n].1),
            None => self.raw["units"].get(id),
        }
    }

    pub fn building(&self, id: &str) -> Option<&Value> {
        match self.index() {
            Some(i) => i.buildings.get(id).map(|n| i.all[*n].1),
            None => self.raw["buildings"].get(id),
        }
    }

    /// The index, for the embedded catalog.
    fn index(&self) -> Option<&'static Index> {
        std::ptr::eq(self, Self::embedded()).then(Index::get)
    }

    /// An entry of one of [`TABLES`].
    fn entry(&self, table: usize, id: &str) -> Option<&Value> {
        match self.index() {
            Some(i) => i.tables[table].get(id).copied(),
            None => self.raw[TABLES[table]].get(id),
        }
    }

    pub fn upgrade(&self, id: &str) -> Option<&Value> {
        self.entry(4, id)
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

/// France, the hidden joke: not on the faction lists (the desktop shows it
/// once someone types its name on a menu screen), and it brings no base, no
/// army and no powers. A France player surrenders at once.
fn add_france(raw: &mut Value) {
    raw["factions"]["france"] = serde_json::json!({
        "key": "france", "name": "France", "short": "France", "ui": "#5b7fd6",
        "usesPower": true, "surrender": true,
        "paint": [0x6a7050, 0x4a5038, 0x30342a], "dark": 0x2a2e26, "accent": 0x2f5fd0,
        "blurb": "Liberté, égalité, capitulation. You found it; now see what it does.",
        "names": {}, "trains": {}, "builds": [], "powers": [], "armyW": {}, "traits": []
    });
}

/// Merge the airships file: its units join the catalog, the trains lists
/// it names and the faction's bot `armyW`. Runs before `merge_tech`, so
/// per-unit upgrades in unit_upgrades.json find the training building.
pub fn merge_airships(raw: &mut Value, air: &Value) {
    for (id, u) in air["units"].as_object().into_iter().flatten() {
        let mut u = u.clone();
        u["id"] = id.clone().into();
        if let Some(o) = raw["units"].as_object_mut() {
            o.insert(id.clone(), u);
        }
    }
    for (f, roles) in air["trains"].as_object().into_iter().flatten() {
        for (role, ids) in roles.as_object().into_iter().flatten() {
            if let Some(trains) = raw["factions"][f.as_str()]["trains"].as_object_mut() {
                let list = trains.entry(role.clone()).or_insert_with(|| Value::Array(Vec::new()));
                if let Some(list) = list.as_array_mut() {
                    for id in ids.as_array().into_iter().flatten() {
                        if !list.contains(id) {
                            list.push(id.clone());
                        }
                    }
                }
            }
        }
    }
    for (f, w) in air["armyW"].as_object().into_iter().flatten() {
        if let Some(army) = raw["factions"][f.as_str()]["armyW"].as_object_mut() {
            for (id, v) in w.as_object().into_iter().flatten() {
                army.insert(id.clone(), v.clone());
            }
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
        // Factions without a power grid build a fifth cheaper and weaker.
        let ashfall = raw["factions"][f.as_str()]["usesPower"] == false;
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

/// Merge the civilians and covert assets file: its `units` join the unit
/// list (no faction, role `agent`); the rest is kept as `covert`.
pub fn merge_covert(raw: &mut Value, covert: &Value) {
    for (id, u) in covert["units"].as_object().into_iter().flatten() {
        let mut u = u.clone();
        u["id"] = id.clone().into();
        u["f"] = Value::Null;
        if let Some(o) = raw["units"].as_object_mut() {
            o.insert(id.clone(), u);
        }
    }
    let mut rest = covert.clone();
    if let Some(o) = rest.as_object_mut() {
        o.remove("units");
        o.remove("about");
    }
    raw["covert"] = rest;
}

/// Bonus buildings (rust/data/bonus.json): nobody's to build, deployed by
/// Outpost supply crates.
pub fn merge_bonus(raw: &mut Value, bonus: &Value) {
    let Some(list) = bonus["buildings"].as_object() else {
        return;
    };
    for (id, b) in list {
        let mut b = b.as_object().cloned().unwrap_or_default();
        let size = b.get("size").and_then(Value::as_f64).unwrap_or(3.0);
        b.insert("id".into(), id.clone().into());
        b.insert("role".into(), id.clone().into());
        b.insert("f".into(), Value::Null);
        b.insert("kind".into(), "bld".into());
        b.insert("armor".into(), "bld".into());
        b.insert("tags".into(), serde_json::json!(["bld", "bonus"]));
        b.insert("r".into(), size.into());
        b.entry("cost").or_insert(0.into());
        b.entry("time").or_insert(0.into());
        b.entry("power").or_insert(0.into());
        if let Some(o) = raw["buildings"].as_object_mut() {
            o.insert(id.clone(), Value::Object(b));
        }
    }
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
