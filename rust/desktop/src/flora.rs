//! What grows where. The maps say "oak" or "palm"; this picks one of the
//! species drawn for it (`src/trees.js`), in stands rather than salt and
//! pepper, and gives every tree its own leaf colour.
use crate::assets3d::World;
use crate::dressing::{hash, vnoise};
use crate::looks::{lin, Look};

/// Leaf colour the tree models are painted around: a look's leaf colours are
/// what a leaf of this colour becomes.
const LEAF: u32 = 0x74803f;

/// The species standing at a point, for a map's tree type.
pub fn species(w: &World, ty: &str, x: f32, z: f32) -> &'static str {
    let desert = w.info["biome"].as_str() == Some("desert");
    let y = w.height(x, z);
    // Neighbours tend to be of a kind.
    let k = (vnoise(x / 17.0, z / 17.0, 811) * 0.72 + hash(x, z, 812) * 0.5 - 0.11).clamp(0.0, 0.999);
    let odd = hash(x, z, 813);
    let pick = |l: &[(&'static str, f32)]| {
        let mut t = k * l.iter().map(|s| s.1).sum::<f32>();
        l.iter().find(|s| { t -= s.1; t <= 0.0 }).or(l.last()).map_or("oak", |s| s.0)
    };
    let snow = crate::view3d::snowline(w);
    let white = snow > 0.0 && y > snow - 1.0 + (vnoise(x / 9.0, z / 9.0, 814) - 0.5) * 1.6;
    match ty {
        "oak" | "birch" if white => pick(&[("snowpine2", 0.3), ("snowpine", 0.32), ("snowpine3", 0.16), ("dead", 0.12), ("dead2", 0.1)]),
        "oak" if y < 1.5 && odd < 0.6 => "willow",
        "oak" if odd < 0.05 => "poplar",
        "oak" => pick(&[("oak", 0.34), ("oak3", 0.18), ("oak2", 0.3), ("oak4", 0.18)]),
        "pine" if white => pick(&[("snowpine2", 0.33), ("snowpine", 0.42), ("snowpine3", 0.25)]),
        "birch" => pick(&[("birch", 0.74), ("oak4", 0.14), ("poplar", 0.12)]),
        "pine" => pick(&[("pine", 0.42), ("pine2", 0.33), ("pine3", 0.25)]),
        "snowpine" => pick(&[("snowpine2", 0.33), ("snowpine", 0.42), ("snowpine3", 0.25)]),
        "palm" if desert => pick(&[("date", 0.62), ("palm2", 0.38)]),
        "palm" => pick(&[("palm", 0.5), ("palm2", 0.3), ("palm3", 0.2)]),
        "jungle" if odd < 0.14 => "banana",
        "jungle" => pick(&[("jungle2", 0.36), ("jungle3", 0.34), ("jungle", 0.3)]),
        "scrub" if desert && odd < 0.12 => "acacia",
        "scrub" => pick(&[("scrub", 0.5), ("scrub2", 0.5)]),
        "dead" => pick(&[("dead", 0.6), ("dead2", 0.4)]),
        _ => "oak",
    }
}

/// The shrub drawn for a prop at a point, others as they are. Kinds keep
/// together, as they do along a hedge.
pub fn shrub(id: &str, x: f32, z: f32) -> &str {
    match id {
        "env:desert_bush" => "tree:sage",
        "env:bush" => match vnoise(x / 11.0, z / 11.0, 814) * 0.6 + hash(x, z, 815) * 0.4 {
            k if k < 0.42 => "tree:bush",
            k if k < 0.6 => "tree:bush2",
            _ => "tree:bush3",
        },
        _ => id,
    }
}

fn evergreen(sp: &str) -> bool {
    ["pine", "snowpine", "palm", "date", "scrub", "acacia", "dead"].iter().any(|p| sp.starts_with(p))
}

/// Leaf tint of the plant at a point, for `Inst::dust`: multiplies the
/// model's own leaf colours (w = 2 says so to the shader).
pub fn leaf(look: &Look, sp: &str, x: f32, z: f32) -> [f32; 4] {
    let own = lin(LEAF);
    let to = |h: u32| if h == 0xffffff { [1.0; 3] } else { std::array::from_fn(|i| lin(h)[i] / own[i]) };
    let (a, b): ([f32; 3], [f32; 3]) = (to(look.leaf_a), to(look.leaf_b));
    let t = (vnoise(x / 23.0, z / 23.0, 821) * 0.6 + hash(x, z, 822) * 0.7 - 0.15).clamp(0.0, 1.0);
    let v = 0.84 + hash(x, z, 823) * 0.32;
    let warm = (hash(x, z, 824) - 0.5) * 0.24;
    // Willows stay green until the frost.
    let turned = if evergreen(sp) { 0.35 } else if sp == "willow" { 0.4 } else { 1.0 };
    let c: [f32; 3] = std::array::from_fn(|i| {
        let m = (a[i] + (b[i] - a[i]) * t).clamp(0.3, 3.4);
        (1.0 + (m - 1.0) * turned) * v * [1.0 + warm, 1.0, 1.0 - warm][i]
    });
    [c[0], c[1], c[2], 2.0]
}

/// Tint that sinks a tuft into the ground it stands on (its colour from
/// `Land::ground`), with a little of the map's own grass colour.
pub fn tuft(look: &Look, ground: [f32; 3], x: f32, z: f32) -> [f32; 4] {
    // The leaf sheet's mean colour as the shader brings it in.
    const SHEET: [f32; 3] = [0.72, 0.77, 0.56];
    let (own, own_grass) = (lin(LEAF), grass(look, x, z));
    // Blades shade each other: on pale sand a tuft is the darker thing, in
    // pale grass it is only more grass.
    let sand = ((ground[0] - ground[1]) / ground[0].max(0.01) * 8.0).clamp(0.0, 1.0);
    let pale = ((ground[1] - 0.16) / 0.2).clamp(0.0, 1.0) * sand;
    let v = (1.02 + hash(x, z, 833) * 0.2) * (1.0 - 0.48 * pale);
    // On bare earth it is straw, never the red of the soil.
    let straw = (ground[0] * 0.86 - ground[1]).max(0.0) / ground[0].max(0.01);
    let g = ground[1].max(ground[0] * 0.86);
    let v = v * (1.0 - straw * 0.9);
    // White sand would bleach it to paper: there it is dry straw.
    let ground = [ground[0], g, ground[2].min(g * 0.62)];
    let blade = lin(0x9a8e5c);
    let k = 0.75 + hash(x, z, 834) * 0.5;
    let c: [f32; 3] = std::array::from_fn(|i| {
        let sunk = ground[i] / (own[i] * SHEET[i]) * v * 0.8 + own_grass[i] * 0.2;
        sunk + (blade[i] / own[i] * k - sunk) * pale * 0.8
    });
    [c[0], c[1], c[2], 2.0]
}

/// Tint of the grass and ferns at a point, as `leaf`.
pub fn grass(look: &Look, x: f32, z: f32) -> [f32; 4] {
    let own = lin(LEAF);
    let to = lin(if look.grass == 0xffffff { LEAF } else { look.grass });
    let v = 0.86 + vnoise(x / 13.0, z / 13.0, 831) * 0.3;
    let warm = (vnoise(x / 19.0, z / 19.0, 832) - 0.5) * 0.3;
    let c: [f32; 3] = std::array::from_fn(|i| to[i] / own[i] * v * [1.0 + warm, 1.0, 1.0 - warm][i]);
    [c[0], c[1], c[2], 2.0]
}

/// Flowers for a spot of open meadow, if any: thin drifts of one colour.
pub fn bloom(biome: &str, x: f32, z: f32) -> Option<&'static str> {
    let drift = vnoise(x / 9.0, z / 9.0, 841) * 0.7 + vnoise(x / 3.5, z / 3.5, 842) * 0.3;
    let few = match biome {
        "temperate" => 0.66,
        "steppe" => 0.7,
        _ => 0.86,
    };
    if drift > few && hash(x, z, 843) < 0.75 {
        let k = vnoise(x / 47.0, z / 47.0, 844);
        return Some(match biome {
            "steppe" if k < 0.4 => "env:flowers_red",
            "tropical" if k < 0.5 => "env:flowers_red",
            _ if k < 0.42 => "env:flowers_white",
            _ if k < 0.62 => "env:flowers_gold",
            _ => "env:flowers_violet",
        });
    }
    None
}

/// Tall or short grass, in patches.
pub fn meadow(bare: bool, x: f32, z: f32) -> &'static str {
    let tall = vnoise(x / 15.0, z / 15.0, 845) + if bare { -0.15 } else { 0.0 };
    if tall > 0.56 { "env:grass_tall" } else { "env:grass_patch" }
}
