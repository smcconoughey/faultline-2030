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
    /// The map's minimap colours as a texture.
    pub fn mini(&mut self, ctx: &egui::Context, map_id: &str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.minis.get(map_id) {
            return t.clone();
        }
        let t = crate::world::mini_colors(map_id).map(|rgb| {
            let n = ((rgb.len() / 3) as f64).sqrt() as usize;
            let img = egui::ColorImage::from_rgb([n, n], rgb);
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
