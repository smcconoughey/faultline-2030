//! Embedded deterministic terrain grids generated from the original map
//! builder. Heights are IEEE-754 f32 values and blockers use the original
//! map codes: 0 clear, 1 water, 2 cliff/border, 3 forest, 4 civilian building.

mod generated {
    include!("generated_terrain.rs");
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct TerrainMap {
    pub n: usize,
    pub half_extent_milli: i32,
    heights: Vec<f32>,
    blockers: Vec<u8>,
    /// Civilian buildings, in the browser's buildMap order.
    #[serde(default)]
    pub civ: Vec<CivSite>,
}

/// A civilian building placed by the map builder (positions in milli-units,
/// rotation in milliradians).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct CivSite {
    pub kind: String,
    pub x: i32,
    pub z: i32,
    pub rot_milli: i32,
    pub w: i32,
    pub d: i32,
}

fn parse_civ(b: &[u8]) -> Option<Vec<CivSite>> {
    if b.is_empty() {
        return Some(Vec::new());
    }
    let count = u32::from_le_bytes(b.get(..4)?.try_into().ok()?) as usize;
    let mut at = 4;
    let mut out = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        let len = usize::from(*b.get(at)?);
        let kind = std::str::from_utf8(b.get(at + 1..at + 1 + len)?).ok()?.to_owned();
        at += 1 + len;
        let mut f = [0i32; 5];
        for v in &mut f {
            let x = f32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?);
            *v = (f64::from(x) * 1000.0).round() as i32;
            at += 4;
        }
        out.push(CivSite { kind, x: f[0], z: f[1], rot_milli: f[2], w: f[3], d: f[4] });
    }
    Some(out)
}

impl TerrainMap {
    pub fn embedded(map_id: &str) -> Result<Self, String> {
        let bytes =
            generated::bytes(map_id).ok_or_else(|| format!("unknown map terrain: {map_id}"))?;
        Self::from_bytes(bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 12 || &bytes[..8] != b"FLTNTRN1" {
            return Err("invalid terrain header".into());
        }
        let n = u32::from_le_bytes(bytes[8..12].try_into().expect("fixed header length")) as usize;
        if n < 8 || n > 512 {
            return Err("terrain grid size is out of range".into());
        }
        let height_count = (n + 1) * (n + 1);
        let blocker_count = n * n;
        let expected = 12 + height_count * 4 + blocker_count;
        if bytes.len() < expected {
            return Err("terrain file length does not match its grid dimensions".into());
        }
        let height_bytes = &bytes[12..12 + height_count * 4];
        let heights = height_bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().expect("four-byte chunk")))
            .collect();
        let blockers = bytes[12 + height_count * 4..expected].to_vec();
        let civ = parse_civ(&bytes[expected..]).ok_or("bad civilian building list")?;
        Ok(Self {
            n,
            half_extent_milli: n as i32 * 1000,
            heights,
            blockers,
            civ,
        })
    }

    pub fn blocker(&self, cx: usize, cz: usize) -> Option<u8> {
        if cx >= self.n || cz >= self.n {
            return None;
        }
        Some(self.blockers[cz * self.n + cx])
    }

    pub fn walkable_cell(&self, cx: i32, cz: i32, infantry: bool) -> bool {
        if cx < 0 || cz < 0 || cx >= self.n as i32 || cz >= self.n as i32 {
            return false;
        }
        let blocker = self.blockers[cz as usize * self.n + cx as usize];
        blocker == 0 || (infantry && blocker == 3)
    }

    pub fn world_cell(&self, x: i32, z: i32) -> (i32, i32) {
        let cx = (i64::from(x) + i64::from(self.half_extent_milli)).div_euclid(2000);
        let cz = (i64::from(z) + i64::from(self.half_extent_milli)).div_euclid(2000);
        (
            cx.clamp(0, self.n as i64 - 1) as i32,
            cz.clamp(0, self.n as i64 - 1) as i32,
        )
    }

    pub fn cell_center(&self, cx: i32, cz: i32) -> (i32, i32) {
        (
            (cx * 2 + 1) * 1000 - self.half_extent_milli,
            (cz * 2 + 1) * 1000 - self.half_extent_milli,
        )
    }

    /// Bilinear sample matching the source map's `getH` interpolation.
    pub fn height_at(&self, x: i32, z: i32) -> f64 {
        let half = f64::from(self.half_extent_milli);
        let n = self.n as f64;
        let fx = ((f64::from(x) + half) / 2000.0).clamp(0.0, n - 0.001);
        let fz = ((f64::from(z) + half) / 2000.0).clamp(0.0, n - 0.001);
        let ix = fx.floor() as usize;
        let iz = fz.floor() as usize;
        let u = fx - ix as f64;
        let v = fz - iz as f64;
        let stride = self.n + 1;
        let i = iz * stride + ix;
        let a = f64::from(self.heights[i]);
        let b = f64::from(self.heights[i + 1]);
        let c = f64::from(self.heights[i + stride]);
        let d = f64::from(self.heights[i + stride + 1]);
        lerp(lerp(a, b, u), lerp(c, d, u), v)
    }

    pub fn line_clear(&self, x0: i32, z0: i32, x1: i32, z1: i32, infantry: bool) -> bool {
        let dx = f64::from(x1 - x0);
        let dz = f64::from(z1 - z0);
        let length = hypot(dx, dz);
        if length < 10.0 {
            let (cx, cz) = self.world_cell(x1, z1);
            return self.walkable_cell(cx, cz, infantry);
        }
        let samples = (length / 900.0).ceil() as usize;
        let ox = -dz / length * 800.0;
        let oz = dx / length * 800.0;
        for i in 1..=samples {
            let t = i as f64 / samples as f64;
            let x = (f64::from(x0) + dx * t).round() as i32;
            let z = (f64::from(z0) + dz * t).round() as i32;
            for (px, pz) in [
                (x, z),
                (
                    (f64::from(x) + ox).round() as i32,
                    (f64::from(z) + oz).round() as i32,
                ),
                (
                    (f64::from(x) - ox).round() as i32,
                    (f64::from(z) - oz).round() as i32,
                ),
            ] {
                let (cx, cz) = self.world_cell(px, pz);
                if !self.walkable_cell(cx, cz, infantry) {
                    return false;
                }
            }
        }
        true
    }

    pub fn nearest_walkable(
        &self,
        cx: i32,
        cz: i32,
        infantry: bool,
        max_radius: i32,
    ) -> Option<(i32, i32)> {
        if self.walkable_cell(cx, cz, infantry) {
            return Some((cx, cz));
        }
        for radius in 1..=max_radius {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dz.abs()) != radius {
                        continue;
                    }
                    let x = cx + dx;
                    let z = cz + dz;
                    if self.walkable_cell(x, z, infantry) {
                        return Some((x, z));
                    }
                }
            }
        }
        None
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn hypot(x: f64, z: f64) -> f64 {
    let x = x.abs();
    let z = z.abs();
    let m = x.max(z);
    if m == 0.0 {
        return 0.0;
    }
    let a = x / m;
    let b = z / m;
    (a * a + b * b).sqrt() * m
}
