//! The browser HUD's SVG line icons (`ICON` in ui.js), the padlock and the
//! career insignia, rasterised once with resvg and drawn tinted.

use eframe::egui;
use std::collections::HashMap;

pub const ICON: &[(&str, &str)] = &[
    ("amove", r##"<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="1.5" fill="currentColor"/><path d="M12 2v5M12 17v5M2 12h5M17 12h5"/>"##),
    ("guard", r##"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>"##),
    ("stop", r##"<rect x="6" y="6" width="12" height="12" rx="2"/>"##),
    ("unload", r##"<path d="M4 14v6h16v-6M12 3v12M7 10l5 5 5-5"/>"##),
    ("gather", r##"<path d="M3 8l9-5 9 5v8l-9 5-9-5zM3 8l9 5 9-5M12 13v8"/>"##),
    ("sell", r##"<circle cx="12" cy="12" r="9"/><path d="M15 9.5c-.4-1.4-1.6-2.3-3-2.3-1.7 0-3 1-3 2.4s1.3 2.1 3 2.4 3 1 3 2.4-1.3 2.4-3 2.4c-1.4 0-2.6-.9-3-2.3M12 5.5v1.7M12 16.8v1.7"/>"##),
    ("research", r##"<path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3M7.5 15h9"/>"##),
    ("upgrade", r##"<path d="M6 12l6-6 6 6M6 19l6-6 6 6"/>"##),
    ("back", r##"<path d="M15 5l-7 7 7 7"/>"##),
    ("rtb", r##"<path d="M3 11l9-7 9 7M5 10v10h14V10M10 20v-5h4v5"/>"##),
    ("kit", r##"<rect x="3" y="8" width="18" height="12" rx="1.5"/><path d="M9 8V5h6v3M3 13h18M11 13v2h2v-2"/>"##),
    ("zone", r##"<circle cx="12" cy="12" r="8.5" stroke-dasharray="3.2 2.6"/><circle cx="12" cy="12" r="2.5"/>"##),
    ("auto", r##"<circle cx="12" cy="12" r="3.2"/><path d="M12 2v3.5M12 18.5V22M2 12h3.5M18.5 12H22M4.9 4.9l2.5 2.5M16.6 16.6l2.5 2.5M4.9 19.1l2.5-2.5M16.6 7.4l2.5-2.5"/>"##),
    ("logi", r##"<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="12" cy="18" r="2.5"/><path d="M7.2 8.2l3.6 7.6M16.8 8.2l-3.6 7.6M8.5 6h7"/>"##),
    ("doctrine", r##"<path d="M5 21V4M5 4h12l-2.5 4.5L17 13H5"/>"##),
    ("sweep", r##"<circle cx="10" cy="10" r="6"/><path d="M14.5 14.5L21 21M7.5 10h5M10 7.5v5"/>"##),
];

#[derive(Default)]
pub struct Icons {
    tex: HashMap<String, Option<egui::TextureHandle>>,
}

fn raster(ctx: &egui::Context, name: &str, svg: &str, px: u32) -> Option<egui::TextureHandle> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg, &opt).ok()?;
    let size = tree.size();
    let (w, h) = (
        (px as f32 * size.width() / size.height()).round().max(1.0) as u32,
        px,
    );
    let mut pm = resvg::tiny_skia::Pixmap::new(w, h)?;
    let k = h as f32 / size.height();
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
    // tiny-skia stores premultiplied RGBA.
    let img = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pm.data());
    Some(ctx.load_texture(format!("icon:{name}"), img, egui::TextureOptions::LINEAR))
}

impl Icons {
    fn get(&mut self, ctx: &egui::Context, key: &str, make: impl FnOnce() -> Option<String>, px: u32) -> Option<egui::TextureHandle> {
        if let Some(t) = self.tex.get(key) {
            return t.clone();
        }
        let t = make().and_then(|svg| raster(ctx, key, &svg, px));
        self.tex.insert(key.to_owned(), t.clone());
        t
    }
    /// A command icon, white on transparent; draw it tinted.
    pub fn icon(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        let body = ICON.iter().find(|(n, _)| *n == name).map(|(_, b)| *b).unwrap_or(ICON[2].1);
        self.get(
            ctx,
            &format!("i:{name}"),
            || {
                Some(format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" color="#fff">{}</svg>"##,
                    body.replace("currentColor", "#fff")
                ))
            },
            72,
        )
    }
    pub fn lock(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.get(
            ctx,
            "lock",
            || Some(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16"><path fill="#fff" d="M4 7V5a4 4 0 0 1 8 0v2h1v8H3V7zm2 0h4V5a2 2 0 0 0-4 0z"/></svg>"##.into()),
            48,
        )
    }
    /// Career insignia (`insignia()` in career.js), in the accent colour.
    pub fn insignia(&mut self, ctx: &egui::Context, lv: u32, acc: egui::Color32) -> Option<egui::TextureHandle> {
        let hex = format!("#{:02x}{:02x}{:02x}", acc.r(), acc.g(), acc.b());
        self.get(ctx, &format!("ins:{lv}:{hex}"), || Some(insignia_svg(lv, &hex)), 96)
    }
}

fn insignia_svg(lv: u32, cur: &str) -> String {
    let g = |d: String, w: u32| {
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} 24" width="{w}" height="24">{d}</svg>"##)
    };
    let ch = |y: f32| format!(r##"<path d="M3 {}l9-6 9 6v3l-9-6-9 6z" fill="{cur}"/>"##, y + 6.0);
    let star = |x: f32, y: f32, r: f32| {
        let mut d = String::new();
        for i in 0..10 {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 1 { r * 0.42 } else { r };
            d += &format!("{}{:.2} {:.2}", if i == 0 { "M" } else { "L" }, x + a.cos() * rr, y + a.sin() * rr);
        }
        format!(r##"<path d="{d}z" fill="#ffd040"/>"##)
    };
    if lv < 2 {
        return g(format!(r##"<circle cx="12" cy="12" r="3.5" fill="none" stroke="{cur}" stroke-width="2"/>"##), 24);
    }
    if lv < 8 {
        let n = if lv < 3 { 1 } else if lv < 4 { 2 } else { 3 };
        let mut d = String::new();
        for i in 0..n {
            d += &ch(3.0 + i as f32 * 6.0);
        }
        if lv >= 6 {
            d += &format!(r##"<path d="M5 20q7 3 14 0" stroke="{cur}" stroke-width="2.4" fill="none"/>"##);
        }
        return g(d, 24);
    }
    if lv < 13 {
        return g(
            if lv < 10 {
                r##"<rect x="9" y="3" width="6" height="18" rx="1" fill="#ffd040"/>"##.into()
            } else {
                r##"<rect x="4" y="3" width="6" height="18" rx="1" fill="#ffd040"/><rect x="14" y="3" width="6" height="18" rx="1" fill="#ffd040"/>"##.into()
            },
            24,
        );
    }
    if lv < 23 {
        let c = if lv < 19 { "#d8dee6" } else { "#ffd040" };
        return g(
            format!(r##"<path d="M12 2c4 4 8 5 8 10s-4 9-8 10c-4-1-8-5-8-10s4-6 8-10z" fill="{c}"/><path d="M12 6v14" stroke="#000" stroke-opacity=".4" stroke-width="1.2"/>"##),
            24,
        );
    }
    let n = if lv < 27 { 1 } else if lv < 32 { 2 } else if lv < 40 { 3 } else { 4 };
    let mut d = String::new();
    for i in 0..n {
        d += &star(6.0 + i as f32 * 12.0, 12.0, 5.2);
    }
    g(d, 12 * n)
}
