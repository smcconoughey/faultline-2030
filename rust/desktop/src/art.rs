//! Portrait photos (`art/*.jpg`), decoded on first use and kept as egui
//! textures. Ids follow `picId` in `src/ui.js`: units by catalog id,
//! buildings as `b_<role>`, powers as `p_<id>`.

use eframe::egui;
use std::collections::HashMap;

pub mod embedded {
    include!(concat!(env!("OUT_DIR"), "/art.rs"));
}

#[derive(Default)]
pub struct Art {
    loaded: HashMap<String, Option<egui::TextureHandle>>,
    greys: HashMap<String, Option<egui::TextureHandle>>,
    pub icons: crate::icons::Icons,
    /// Minimap base pictures by map id.
    minis: HashMap<String, Option<egui::TextureHandle>>,
}

impl Art {
    pub fn get(&mut self, ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.loaded.get(id) {
            return t.clone();
        }
        let tex = embedded::ART
            .iter()
            .find(|(n, _)| *n == id)
            .and_then(|(_, bytes)| image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok())
            .map(|img| {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                ctx.load_texture(format!("art:{id}"), image, egui::TextureOptions::LINEAR)
            });
        self.loaded.insert(id.to_owned(), tex.clone());
        tex
    }
    /// The photo without its colours, for what cannot be had yet.
    pub fn grey(&mut self, ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.greys.get(id) {
            return t.clone();
        }
        let tex = embedded::ART.iter().find(|(n, _)| *n == id).and_then(|(_, b)| image::load_from_memory_with_format(b, image::ImageFormat::Jpeg).ok()).map(|img| {
            let g = img.to_luma8();
            // Lifted a little: grey, not black.
            let px: Vec<u8> = g.as_raw().iter().map(|v| 48 + (u16::from(*v) * 4 / 5) as u8).collect();
            let image = egui::ColorImage::from_gray([g.width() as usize, g.height() as usize], &px);
            ctx.load_texture(format!("grey:{id}"), image, egui::TextureOptions::LINEAR)
        });
        self.greys.insert(id.to_owned(), tex.clone());
        tex
    }
    /// The map's minimap colours as a texture.
    pub fn mini(&mut self, ctx: &egui::Context, map_id: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.minis.get(map_id) {
            return t.clone();
        }
        let night = crate::cat::map(map_id).is_some_and(|d| d["night"].as_bool() == Some(true));
        let t = crate::world::mini_colors(map_id).map(|rgb| {
            let n = ((rgb.len() / 3) as f64).sqrt() as usize;
            let img = if night { egui::ColorImage::from_rgb([n, n], &by_night(rgb)) } else { egui::ColorImage::from_rgb([n, n], rgb) };
            ctx.load_texture(format!("mini:{map_id}"), img, egui::TextureOptions::LINEAR)
        });
        self.minis.insert(map_id.to_owned(), t.clone());
        t
    }
    pub fn unit(&mut self, ctx: &egui::Context, unit_id: &str) -> Option<egui::TextureHandle> {
        self.get(ctx, unit_id)
    }
    pub fn building(&mut self, ctx: &egui::Context, role: &str) -> Option<egui::TextureHandle> {
        self.get(ctx, &format!("b_{role}"))
    }
    pub fn power(&mut self, ctx: &egui::Context, power_id: &str) -> Option<egui::TextureHandle> {
        self.get(ctx, &format!("p_{power_id}"))
    }
    /// Photo or rendered portrait, else a generated emblem, so every
    /// picture button has art.
    pub fn any(&mut self, ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
        self.get(ctx, id).or_else(|| self.icons.emblem(ctx, id))
    }
}

/// (title, page, licence, credit) per photo, for the credits screen.
pub fn credits() -> Vec<[String; 4]> {
    serde_json::from_str::<Vec<Vec<String>>>(embedded::CREDITS)
        .unwrap_or_default()
        .into_iter()
        .filter(|r| r.len() >= 4)
        .map(|r| [r[0].clone(), r[1].clone(), r[2].clone(), r[3].clone()])
        .collect()
}

/// The day colours of a small map as they look at night: the land dark, the
/// water darker, the streets lit.
fn by_night(rgb: &[u8]) -> Vec<u8> {
    let dim = |c: &[u8]| {
        let [r, g, b] = [c[0], c[1], c[2]].map(f32::from);
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        if hi - lo < 10.0 && hi < 90.0 {
            [128.0, 101.0, 62.0]
        } else if b > r * 1.25 && b > g {
            [r * 0.35 + 6.0, g * 0.38 + 8.0, b * 0.45 + 14.0]
        } else {
            // Pale sand would glare; it only has to draw the shore.
            let k = if hi > 170.0 { 0.44 } else { 0.57 };
            let grey = (r + g + b) / 3.0;
            [(r + grey) * 0.5 * k, (g + grey) * 0.5 * k * 1.03, (b + grey) * 0.5 * k * 1.22]
        }
    };
    rgb.chunks_exact(3).flat_map(|c| dim(c).map(|v| v as u8)).collect()
}
