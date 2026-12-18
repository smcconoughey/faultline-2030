//! Art direction for every map: the time of day, light, sky, haze, colour
//! grade, drifting cloud shadows, foliage colour and ground cover that give
//! each battlefield its own mood. The biome (exported with the map) sets the
//! ground materials; a look decides how they are lit and dressed.
//!
//! Colours are sRGB hex. The sun is placed by azimuth (degrees from +x
//! toward +z; the default camera looks down -z, so 0-90 lights from the
//! right and slightly behind the viewer) and elevation above the horizon.
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Sun azimuth and elevation, degrees.
    pub sun_az: f32,
    pub sun_el: f32,
    /// Sun colour and intensity.
    pub sun: u32,
    pub sun_i: f32,
    /// Hemisphere light: sky and ground colours, intensity.
    pub hemi_sky: u32,
    pub hemi_gnd: u32,
    pub amb_i: f32,
    /// Sky colours for reflections and the horizon.
    pub env_top: u32,
    pub env_hor: u32,
    /// Distance fog colour and range (metres from the camera).
    pub fog: u32,
    pub fog_near: f32,
    pub fog_far: f32,
    /// Overall exposure (1 = as before).
    pub exposure: f32,
    /// Colour grade: tint pulled into the shadows and into the highlights,
    /// saturation and contrast multipliers.
    pub shade_tint: u32,
    pub light_tint: u32,
    pub sat: f32,
    pub contrast: f32,
    /// Cloud shadows: share of the ground under cloud (0-1), how dark the
    /// shade is (0-1) and the clouds' size in metres.
    pub clouds: f32,
    pub cloud_dark: f32,
    pub cloud_size: f32,
    /// Low-lying mist or dust: colour and strength (0 none).
    pub haze: u32,
    pub haze_k: f32,
    /// Multipliers on the six ground layers: base, alt, rock, grass, road, pad.
    pub layers: [[f32; 3]; 6],
    /// Big soft colour patches over the ground: a second tint and its strength.
    pub patch: u32,
    pub patch_k: f32,
    /// Tree foliage colours (two, mixed per tree) and grass tuft colour;
    /// white keeps the model's own colour.
    pub leaf_a: u32,
    pub leaf_b: u32,
    pub grass: u32,
    /// Ground cover density (tufts per 100 m² of open ground) and pebbles.
    pub tufts: f32,
    pub pebbles: f32,
    /// Shallow and deep water colours.
    pub shallow: u32,
    pub deep: u32,
    /// What drifts through the air, and how much of it (0-1).
    pub weather: Weather,
    pub weather_k: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weather {
    Clear,
    /// Falling snow.
    Snow,
    /// Sparkling ice crystals hanging in the cold air.
    Diamond,
    /// Grey ash and the odd ember.
    Ash,
    /// Dust blowing low over the ground.
    Dust,
    /// Falling autumn leaves.
    Leaves,
    /// Seeds and pollen glinting in the light.
    Seeds,
}

const ONE: [f32; 3] = [1.0, 1.0, 1.0];

impl Look {
    pub fn sun_dir(&self) -> Vec3 {
        let (az, el) = (self.sun_az.to_radians(), self.sun_el.to_radians());
        Vec3::new(el.cos() * az.cos(), el.sin(), el.cos() * az.sin()).normalize()
    }

    /// The default look for a biome: what the map gets before its own touches.
    fn biome(b: &str) -> Look {
        let base = Look {
            sun_az: 37.0,
            sun_el: 51.0,
            sun: 0xfff2dc,
            sun_i: 2.9,
            hemi_sky: 0xd4e6ff,
            hemi_gnd: 0x51452f,
            amb_i: 1.0,
            env_top: 0x9fc0e0,
            env_hor: 0xd8e4ea,
            fog: 0xc4d3da,
            fog_near: 160.0,
            fog_far: 620.0,
            exposure: 1.02,
            shade_tint: 0x404a5a,
            light_tint: 0xfff4e0,
            sat: 1.0,
            contrast: 1.0,
            clouds: 0.0,
            cloud_dark: 0.0,
            cloud_size: 110.0,
            haze: 0xd0d8dc,
            haze_k: 0.0,
            layers: [ONE; 6],
            patch: 0x808080,
            patch_k: 0.0,
            leaf_a: 0xffffff,
            leaf_b: 0xffffff,
            grass: 0xffffff,
            tufts: 0.0,
            pebbles: 0.0,
            shallow: 0x3a7880,
            deep: 0x143c54,
            weather: Weather::Clear,
            weather_k: 0.0,
        };
        match b {
            "desert" => Look {
                sun: 0xfff0d0,
                sun_i: 3.1,
                hemi_sky: 0xd9e6ff,
                hemi_gnd: 0x8a6a45,
                amb_i: 0.95,
                env_top: 0xbfd3e0,
                env_hor: 0xe8d6b0,
                fog: 0xdccdb0,
                tufts: 1.6,
                pebbles: 0.9,
                grass: 0xc8b070,
                shallow: 0x469696,
                deep: 0x164e64,
                ..base
            },
            "winter" => Look {
                sun: 0xfff4ea,
                sun_i: 2.6,
                hemi_sky: 0xe4f0ff,
                hemi_gnd: 0x6a7280,
                amb_i: 1.15,
                env_top: 0xb8c8d8,
                env_hor: 0xe6edf2,
                fog: 0xd6e0e8,
                tufts: 0.5,
                pebbles: 0.5,
                grass: 0xb0a888,
                shallow: 0x96becc,
                deep: 0x3c6882,
                ..base
            },
            "tropical" => Look {
                sun: 0xfff6dc,
                sun_i: 3.2,
                hemi_sky: 0xd0ecff,
                hemi_gnd: 0x5a6a3a,
                env_top: 0x86c2ee,
                env_hor: 0xdcefe8,
                fog: 0xbfe0e6,
                tufts: 6.0,
                pebbles: 0.3,
                shallow: 0x40c4be,
                deep: 0x0e5c8c,
                ..base
            },
            "steppe" => Look {
                sun: 0xffe8c4,
                sun_i: 3.0,
                hemi_sky: 0xdce8ff,
                hemi_gnd: 0x6b5a34,
                amb_i: 0.95,
                env_top: 0xa8c4de,
                env_hor: 0xf0dcb8,
                fog: 0xdcd2b4,
                tufts: 6.5,
                pebbles: 0.5,
                shallow: 0x487e8a,
                deep: 0x1a425c,
                ..base
            },
            // temperate
            _ => Look {
                tufts: 6.0,
                pebbles: 0.4,
                grass: 0x6a9a3a,
                ..base
            },
        }
    }
}

/// The look of a map.
pub fn of(map: &str, biome: &str) -> Look {
    let b = Look::biome(biome);
    match map {
        // Late afternoon in the canyon: low gold sun, long shadows, warm dust.
        "dustdevil" => Look {
            sun_az: 20.0,
            sun_el: 34.0,
            sun: 0xffd8a0,
            sun_i: 3.3,
            hemi_sky: 0xb8cdf0,
            hemi_gnd: 0x8a5a38,
            amb_i: 0.85,
            env_top: 0x8fb4dc,
            env_hor: 0xf0c890,
            fog: 0xe6c49a,
            shade_tint: 0x3a4a6a,
            light_tint: 0xffe2b8,
            sat: 1.06,
            contrast: 1.06,
            clouds: 0.18,
            cloud_dark: 0.35,
            haze: 0xe8c08a,
            haze_k: 0.25,
            layers: [
                [1.02, 0.96, 0.9],
                [1.04, 0.94, 0.86],
                [1.1, 0.86, 0.74],
                ONE,
                ONE,
                ONE,
            ],
            patch: 0xc8905a,
            patch_k: 0.3,
            leaf_a: 0xffffff,
            leaf_b: 0x9aa050,
            weather: Weather::Dust,
            weather_k: 0.5,
            ..b
        },
        // Clear, bitter morning: pink-gold sun low over the snow, blue shadows.
        "frostline" => Look {
            sun_az: 28.0,
            sun_el: 24.0,
            sun: 0xffd2b0,
            sun_i: 3.0,
            hemi_sky: 0xa8c4f0,
            hemi_gnd: 0x5a6070,
            amb_i: 1.0,
            env_top: 0x7ea6dc,
            env_hor: 0xf4d8c8,
            fog: 0xd8dcec,
            exposure: 1.02,
            shade_tint: 0x3a5480,
            light_tint: 0xffe6d4,
            sat: 1.07,
            contrast: 1.08,
            clouds: 0.12,
            cloud_dark: 0.3,
            haze: 0xdce4f4,
            haze_k: 0.35,
            layers: [[0.98, 0.99, 1.02], ONE, [0.9, 0.92, 1.0], ONE, ONE, ONE],
            patch: 0xa8bcd8,
            patch_k: 0.18,
            leaf_a: 0xffffff,
            leaf_b: 0x4a7a6a,
            weather: Weather::Snow,
            weather_k: 0.25,
            ..b
        },
        // Bright Caribbean noon over the container port, cumulus drifting.
        "breakwater" => Look {
            sun_az: 48.0,
            sun_el: 58.0,
            sun_i: 3.3,
            env_top: 0x62aef0,
            sat: 1.11,
            contrast: 1.05,
            clouds: 0.34,
            cloud_dark: 0.42,
            cloud_size: 90.0,
            patch: 0x6a9840,
            patch_k: 0.25,
            leaf_a: 0xffffff,
            leaf_b: 0x58a030,
            shallow: 0x30d0c4,
            deep: 0x0a4e88,
            ..b
        },
        // Red-rock canyon: hard, warm light and rust-coloured stone.
        "serpent" => Look {
            sun_az: 52.0,
            sun_el: 42.0,
            sun: 0xffe8c8,
            sun_i: 3.4,
            hemi_sky: 0xb4ccf0,
            hemi_gnd: 0x9a5434,
            amb_i: 0.85,
            env_top: 0x78aee8,
            env_hor: 0xf0c8a0,
            fog: 0xe0b894,
            shade_tint: 0x3a3a68,
            light_tint: 0xffe4c4,
            sat: 1.04,
            contrast: 1.08,
            clouds: 0.1,
            cloud_dark: 0.3,
            haze: 0xe0a880,
            haze_k: 0.15,
            layers: [
                [1.02, 0.95, 0.88],
                [1.04, 0.93, 0.84],
                [1.16, 0.84, 0.68],
                [1.0, 0.94, 0.8],
                ONE,
                [1.02, 0.97, 0.94],
            ],
            patch: 0xb06040,
            patch_k: 0.2,
            leaf_a: 0xffffff,
            leaf_b: 0x9a9a50,
            weather: Weather::Dust,
            weather_k: 0.35,
            ..b
        },
        // Red Sea strait: dazzling turquoise over white sand, mid afternoon.
        "tidewater" => Look {
            sun_az: 30.0,
            sun_el: 44.0,
            sun: 0xfff0d4,
            sun_i: 3.3,
            env_top: 0x6eb0e8,
            env_hor: 0xe4e8e0,
            fog: 0xd4dcd8,
            sat: 1.07,
            contrast: 1.05,
            clouds: 0.16,
            cloud_dark: 0.35,
            layers: [
                [1.06, 1.02, 0.96],
                [1.04, 1.0, 0.94],
                [1.08, 0.94, 0.86],
                ONE,
                ONE,
                ONE,
            ],
            patch: 0xd8b880,
            patch_k: 0.15,
            shallow: 0x34d0c0,
            deep: 0x0a5a8a,
            ..b
        },
        // Autumn in the hills: amber light, rust and gold woods.
        "tripoint" => Look {
            sun_az: 24.0,
            sun_el: 36.0,
            sun: 0xffdcb0,
            sun_i: 3.2,
            hemi_sky: 0xc4d4f0,
            hemi_gnd: 0x5a4628,
            amb_i: 0.9,
            env_top: 0x88aedc,
            env_hor: 0xf0d8b4,
            fog: 0xdcd0bc,
            shade_tint: 0x384868,
            light_tint: 0xffe4c0,
            sat: 1.06,
            contrast: 1.06,
            clouds: 0.3,
            cloud_dark: 0.4,
            haze: 0xe0d4bc,
            haze_k: 0.2,
            layers: [
                [1.18, 1.02, 0.66],
                [1.08, 0.96, 0.8],
                ONE,
                [1.26, 1.0, 0.56],
                ONE,
                ONE,
            ],
            patch: 0xa07028,
            patch_k: 0.4,
            leaf_a: 0xe07020,
            leaf_b: 0xd8a020,
            grass: 0xc09a40,
            tufts: 6.0,
            exposure: 1.06,
            weather: Weather::Leaves,
            weather_k: 0.5,
            ..b
        },
        // High summer: lush greens, soft morning light, big cloud shadows.
        "crossroads" => Look {
            sun_az: 34.0,
            sun_el: 42.0,
            sun: 0xffeccc,
            sun_i: 3.2,
            env_top: 0x7cb0e8,
            sat: 1.06,
            contrast: 1.06,
            clouds: 0.36,
            cloud_dark: 0.42,
            haze: 0xc8dce4,
            haze_k: 0.18,
            layers: [
                [0.92, 1.06, 0.84],
                [1.06, 1.0, 0.92],
                ONE,
                [0.9, 1.08, 0.82],
                ONE,
                ONE,
            ],
            patch: 0x5a8a30,
            patch_k: 0.35,
            leaf_a: 0x3c8a28,
            leaf_b: 0x6a9a30,
            grass: 0x5a9a34,
            tufts: 8.0,
            ..b
        },
        // Lagoon at noon: white sand, glassy turquoise, deep green jungle.
        "atoll" => Look {
            sun_az: 40.0,
            sun_el: 60.0,
            sun_i: 3.3,
            env_top: 0x58a8f0,
            env_hor: 0xd8f0f0,
            sat: 1.13,
            contrast: 1.04,
            clouds: 0.28,
            cloud_dark: 0.4,
            cloud_size: 80.0,
            layers: [
                [0.9, 1.06, 0.86],
                [1.08, 1.06, 1.0],
                ONE,
                [0.88, 1.06, 0.84],
                ONE,
                ONE,
            ],
            patch: 0x3a7a30,
            patch_k: 0.3,
            leaf_a: 0x2a8a3a,
            leaf_b: 0x58a838,
            shallow: 0x2ee0cc,
            deep: 0x0a5aa0,
            ..b
        },
        // Overcast mountain pass: flat cold light, drifting snow haze.
        "whiteout" => Look {
            sun_az: 60.0,
            sun_el: 32.0,
            sun: 0xfff0e0,
            sun_i: 2.7,
            hemi_sky: 0xdce6f4,
            hemi_gnd: 0x707888,
            amb_i: 1.15,
            env_top: 0xb4c4d8,
            env_hor: 0xdce4ec,
            fog: 0xd4dce6,
            fog_near: 130.0,
            fog_far: 480.0,
            exposure: 1.0,
            shade_tint: 0x384c70,
            light_tint: 0xf0f4ff,
            sat: 1.0,
            contrast: 1.1,
            clouds: 0.5,
            cloud_dark: 0.55,
            cloud_size: 140.0,
            haze: 0xe4eaf2,
            haze_k: 0.35,
            layers: [[0.97, 0.99, 1.03], ONE, [0.86, 0.9, 0.98], ONE, ONE, ONE],
            patch: 0x9aa8c0,
            patch_k: 0.2,
            leaf_a: 0xffffff,
            leaf_b: 0x5a7a74,
            weather: Weather::Snow,
            weather_k: 1.0,
            ..b
        },
        // Steel town at dusk: smoky orange sky, soot and slag.
        "slagworks" => Look {
            sun_az: 14.0,
            sun_el: 26.0,
            sun: 0xffc898,
            sun_i: 3.2,
            hemi_sky: 0xa8b4d0,
            hemi_gnd: 0x5a4030,
            amb_i: 0.85,
            env_top: 0x8c98b8,
            env_hor: 0xe8b890,
            fog: 0xc0a898,
            fog_near: 140.0,
            fog_far: 520.0,
            exposure: 1.05,
            shade_tint: 0x3a3a5a,
            light_tint: 0xffd0a0,
            sat: 1.04,
            contrast: 1.1,
            clouds: 0.3,
            cloud_dark: 0.4,
            haze: 0xb09888,
            haze_k: 0.35,
            layers: [
                [0.86, 0.82, 0.7],
                [0.8, 0.74, 0.66],
                [0.78, 0.74, 0.72],
                [0.9, 0.86, 0.66],
                ONE,
                [0.86, 0.84, 0.82],
            ],
            patch: 0x3a3028,
            patch_k: 0.4,
            leaf_a: 0x8a8a40,
            leaf_b: 0x9a7a3a,
            grass: 0x9a8a50,
            weather: Weather::Ash,
            weather_k: 0.6,
            ..b
        },
        // Sunset over the ruined oil city: crimson-gold light, violet shade.
        "starfall" => Look {
            sun_az: 6.0,
            sun_el: 22.0,
            sun: 0xffd0a0,
            sun_i: 3.3,
            hemi_sky: 0x9cacdc,
            hemi_gnd: 0x7a5040,
            amb_i: 0.85,
            env_top: 0x6a7cc0,
            env_hor: 0xf0c0a0,
            fog: 0xd8b8a0,
            fog_near: 150.0,
            fog_far: 600.0,
            exposure: 0.98,
            shade_tint: 0x48506a,
            light_tint: 0xffe0c0,
            sat: 1.02,
            contrast: 1.1,
            clouds: 0.12,
            cloud_dark: 0.3,
            haze: 0xe0b8a0,
            haze_k: 0.3,
            layers: [
                [1.0, 0.95, 0.9],
                [1.0, 0.94, 0.88],
                [1.06, 0.9, 0.8],
                ONE,
                ONE,
                ONE,
            ],
            patch: 0xa86048,
            patch_k: 0.15,
            leaf_a: 0xffffff,
            leaf_b: 0xa09050,
            weather: Weather::Dust,
            weather_k: 0.45,
            ..b
        },
        // Polar day: the sun barely clears the horizon, gold on blue ice.
        "manifold" => Look {
            sun_az: 12.0,
            sun_el: 18.0,
            sun: 0xffd8b0,
            sun_i: 3.2,
            hemi_sky: 0xb4c6e6,
            hemi_gnd: 0x505a70,
            amb_i: 1.1,
            env_top: 0x6890d0,
            env_hor: 0xf0d8c0,
            fog: 0xc8d0e8,
            exposure: 1.0,
            shade_tint: 0x3a4c78,
            light_tint: 0xffe8d0,
            sat: 1.03,
            contrast: 1.1,
            clouds: 0.1,
            cloud_dark: 0.3,
            haze: 0xc8d4f0,
            haze_k: 0.4,
            layers: [[0.96, 0.98, 1.04], ONE, [0.84, 0.88, 1.0], ONE, ONE, ONE],
            patch: 0x90a8d8,
            patch_k: 0.22,
            leaf_a: 0xffffff,
            leaf_b: 0x5a7a7a,
            shallow: 0x88c8dc,
            deep: 0x285878,
            weather: Weather::Diamond,
            weather_k: 0.7,
            ..b
        },
        // Golden late-summer steppe under a huge sky.
        "sixwinds" => Look {
            sun_az: 30.0,
            sun_el: 38.0,
            sun: 0xffeacc,
            sun_i: 3.3,
            env_top: 0x78a8e0,
            env_hor: 0xf4e0bc,
            sat: 1.04,
            contrast: 1.06,
            clouds: 0.42,
            cloud_dark: 0.42,
            cloud_size: 150.0,
            haze: 0xe8dcbc,
            haze_k: 0.15,
            layers: [
                [1.02, 1.0, 0.82],
                [1.02, 0.97, 0.86],
                ONE,
                [1.04, 1.02, 0.8],
                ONE,
                ONE,
            ],
            patch: 0x8a7a30,
            patch_k: 0.22,
            leaf_a: 0x8aa040,
            leaf_b: 0xc0a040,
            grass: 0xd0b860,
            tufts: 8.0,
            light_tint: 0xfff4e0,
            weather: Weather::Seeds,
            weather_k: 0.6,
            ..b
        },
        // Industrial heartland: cool grey-green, broken overcast.
        "circuit" => Look {
            sun_az: 44.0,
            sun_el: 46.0,
            sun: 0xfff0e0,
            sun_i: 2.6,
            hemi_sky: 0xd0dcf0,
            hemi_gnd: 0x4a4838,
            amb_i: 1.15,
            env_top: 0x98b0cc,
            env_hor: 0xd4dce0,
            fog: 0xbcc8cc,
            fog_near: 140.0,
            fog_far: 560.0,
            shade_tint: 0x384858,
            light_tint: 0xfff4e8,
            sat: 1.02,
            contrast: 1.08,
            clouds: 0.5,
            cloud_dark: 0.38,
            cloud_size: 120.0,
            haze: 0xc0ccd0,
            haze_k: 0.25,
            layers: [
                [0.86, 0.98, 0.84],
                [0.96, 0.94, 0.9],
                ONE,
                [0.84, 1.0, 0.8],
                ONE,
                ONE,
            ],
            patch: 0x4a6038,
            patch_k: 0.35,
            leaf_a: 0x3a7a3a,
            leaf_b: 0x5a8a40,
            ..b
        },
        // River front at dawn: low warm sun and mist in the bottoms.
        "twinfronts" => Look {
            sun_az: 22.0,
            sun_el: 28.0,
            sun: 0xffd8b0,
            sun_i: 3.1,
            hemi_sky: 0xb8cce8,
            hemi_gnd: 0x5a5034,
            amb_i: 0.95,
            env_top: 0x88a8d8,
            env_hor: 0xf4d4bc,
            fog: 0xd8d4c8,
            shade_tint: 0x384a6c,
            light_tint: 0xffe4c8,
            sat: 1.04,
            contrast: 1.06,
            clouds: 0.22,
            cloud_dark: 0.35,
            haze: 0xe0dcd4,
            haze_k: 0.45,
            layers: [
                [0.98, 1.0, 0.84],
                [1.0, 0.96, 0.86],
                ONE,
                [0.94, 1.0, 0.8],
                ONE,
                ONE,
            ],
            patch: 0x6a7030,
            patch_k: 0.3,
            leaf_a: 0x6a9a38,
            leaf_b: 0x9a9a40,
            grass: 0xb0a050,
            weather: Weather::Seeds,
            weather_k: 0.3,
            ..b
        },
        // Mid-Pacific: deep ocean blue, coral shallows, trade-wind cumulus.
        "wake" => Look {
            sun_az: 36.0,
            sun_el: 56.0,
            sun_i: 3.3,
            env_top: 0x4ea0f0,
            env_hor: 0xd4ecf4,
            sat: 1.11,
            contrast: 1.04,
            clouds: 0.3,
            cloud_dark: 0.4,
            cloud_size: 100.0,
            patch: 0x5a7a34,
            patch_k: 0.25,
            leaf_a: 0xffffff,
            leaf_b: 0x5aa838,
            shallow: 0x28dcd0,
            deep: 0x063c88,
            ..b
        },
        _ => b,
    }
}

/// sRGB hex to linear floats.
pub fn lin(h: u32) -> [f32; 3] {
    crate::assets3d::hex_linear(h)
}

/// A foliage recolour for `Inst::dust` (colour, amount): white keeps the
/// model's own colour.
pub fn hue(h: u32) -> [f32; 4] {
    let c = lin(h);
    [c[0], c[1], c[2], if h == 0xffffff { 0.0 } else { 0.85 }]
}

fn h(i: u32, k: u32) -> f32 {
    crate::dressing::hash(i as f32, k as f32, 91)
}

/// Wrap `v` into [-b, b).
fn wrap(v: f32, b: f32) -> f32 {
    (v + b).rem_euclid(2.0 * b) - b
}

/// Weather sprites around the camera's ground point `at`, `dist` metres
/// from the eye, at `time` seconds. `ground` gives the terrain height.
pub fn weather(
    look: &Look,
    at: Vec3,
    dist: f32,
    time: f32,
    ground: impl Fn(f32, f32) -> f32,
    low: bool,
) -> Vec<crate::fx::Sprite> {
    use crate::fx::Sprite;
    let k = look.weather_k * if low { 0.4 } else { 1.0 };
    if look.weather == Weather::Clear || k <= 0.0 {
        return Vec::new();
    }
    // The box the camera sees, and particles big enough to read at this zoom.
    let b = dist * 0.85 + 18.0;
    let zoom = (dist / 70.0).clamp(0.6, 2.6);
    // Particles per square metre of ground, and how high they hang.
    let (dens, top) = match look.weather {
        Weather::Snow => (0.26, dist * 0.5 + 20.0),
        Weather::Diamond => (0.07, 12.0),
        Weather::Ash => (0.07, dist * 0.4 + 18.0),
        Weather::Dust => (0.0035, 6.0),
        Weather::Leaves => (0.07, 14.0),
        Weather::Seeds => (0.05, 8.0),
        Weather::Clear => (0.0, 1.0),
    };
    let n = (dens * k * 4.0 * b * b).min(9000.0) as u32;
    let mut out = Vec::with_capacity(n as usize);
    let wind = Vec3::new(1.6, 0.0, 0.7);
    for i in 0..n {
        let (r1, r2, r3, r4) = (h(i, 1), h(i, 2), h(i, 3), h(i, 4));
        let (fall, drift, size, col, kind) = match look.weather {
            Weather::Snow => (
                1.1 + r4 * 0.9,
                0.7,
                (0.3 + r3 * 0.22) * zoom,
                [0.95, 0.97, 1.0, 0.85],
                1.0,
            ),
            Weather::Diamond => (
                0.15,
                0.3,
                (0.22 + r3 * 0.2) * zoom,
                [1.0, 0.95, 0.85, 0.0],
                1.0,
            ),
            Weather::Ash => (
                0.5 + r4 * 0.4,
                1.0,
                (0.22 + r3 * 0.18) * zoom,
                if i % 9 == 0 {
                    [1.0, 0.5, 0.15, 0.0]
                } else {
                    [0.32, 0.3, 0.3, 0.7]
                },
                1.0,
            ),
            Weather::Dust => (0.0, 2.6, 7.0 + r3 * 9.0, [0.86, 0.72, 0.52, 0.1], 0.0),
            Weather::Leaves => (
                0.9 + r4 * 0.5,
                1.4,
                (0.5 + r3 * 0.3) * zoom,
                if i % 3 == 0 {
                    [0.85, 0.32, 0.08, 0.95]
                } else {
                    [0.9, 0.62, 0.12, 0.95]
                },
                1.0,
            ),
            Weather::Seeds => (
                0.08,
                1.2,
                (0.18 + r3 * 0.14) * zoom,
                [1.0, 0.95, 0.8, 0.0],
                1.0,
            ),
            Weather::Clear => unreachable!(),
        };
        let mut x = at.x + wrap(r1 * 2.0 * b - b + wind.x * drift * time, b);
        let mut z = at.z + wrap(r2 * 2.0 * b - b + wind.z * drift * time, b);
        let span = if fall > 0.0 { top } else { 1.0 };
        let mut y = top - (r4 * span + time * fall).rem_euclid(span);
        // Flutter.
        let ph = r3 * 40.0 + time * (0.6 + r1);
        x += ph.sin() * 0.5;
        z += (ph * 1.3).cos() * 0.4;
        let gy = ground(x, z);
        if look.weather == Weather::Dust
            || look.weather == Weather::Diamond
            || look.weather == Weather::Seeds
            || look.weather == Weather::Leaves
        {
            y = gy + 0.6 + y;
        } else {
            y += gy;
        }
        if y < gy {
            continue;
        }
        // Twinkle for glints; fade near the top of the box.
        let mut a = 1.0f32;
        if col[3] == 0.0 {
            a = (0.5 + 0.5 * (time * (3.0 + r2 * 5.0) + r1 * 30.0).sin()).powi(3);
        }
        if look.weather == Weather::Dust {
            a = (time * 0.15 + r1 * 6.283).sin().max(0.0);
        }
        let al = col[3] * a;
        let c = if col[3] == 0.0 {
            [col[0] * a * 0.8, col[1] * a * 0.8, col[2] * a * 0.8, 0.0]
        } else {
            [col[0] * al, col[1] * al, col[2] * al, al]
        };
        out.push(Sprite {
            pos: [x, y, z, size],
            col: c,
            axis: [0.0, 0.0, 0.0, kind],
        });
    }
    out
}
