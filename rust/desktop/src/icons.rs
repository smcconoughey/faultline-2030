//! The browser HUD's SVG line icons (`ICON` in ui.js), the padlock and the
//! career insignia, rasterised once with resvg and drawn tinted.

use eframe::egui;
use std::collections::HashMap;

pub const ICON: &[(&str, &str)] = &[
    ("amove", r##"<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="1.5" fill="currentColor"/><path d="M12 2v5M12 17v5M2 12h5M17 12h5"/>"##),
    ("guard", r##"<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>"##),
    ("stop", r##"<rect x="6" y="6" width="12" height="12" rx="2"/>"##),
    ("lock", r##"<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7.5a4 4 0 0 1 8 0V11M12 15v2.5"/>"##),
    ("patrol", r##"<circle cx="5" cy="18" r="2.2"/><circle cx="19" cy="6" r="2.2"/><path d="M7.2 18H16a3 3 0 0 0 0-6H8a3 3 0 0 1 0-6h8.8"/>"##),
    ("fireat", r##"<path d="M4 20l7-7M9 20l-1-3-3-1M13 3l1.2 4.3L18 5l-1.6 4.1L21 10.5l-4.4 1.3L18.5 16l-4-2.2L13 18l-.9-4.6"/><path d="M12 11L8 7"/>"##),
    ("unload", r##"<path d="M4 14v6h16v-6M12 3v12M7 10l5 5 5-5"/>"##),
    ("autotroops", r##"<path d="M4 14v6h16v-6M8 3v10M4.8 9.8L8 13l3.2-3.2M16 13V3M12.8 6.2L16 3l3.2 3.2"/>"##),
    ("edge", r##"<path d="M13 2L5 13.5h6L10 22l9-12.5h-6.5z"/>"##),
    ("gather", r##"<path d="M3 8l9-5 9 5v8l-9 5-9-5zM3 8l9 5 9-5M12 13v8"/>"##),
    ("sell", r##"<circle cx="12" cy="12" r="9"/><path d="M15 9.5c-.4-1.4-1.6-2.3-3-2.3-1.7 0-3 1-3 2.4s1.3 2.1 3 2.4 3 1 3 2.4-1.3 2.4-3 2.4c-1.4 0-2.6-.9-3-2.3M12 5.5v1.7M12 16.8v1.7"/>"##),
    ("research", r##"<path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3M7.5 15h9"/>"##),
    ("upgrade", r##"<path d="M6 12l6-6 6 6M6 19l6-6 6 6"/>"##),
    ("back", r##"<path d="M15 5l-7 7 7 7"/>"##),
    ("rtb", r##"<path d="M3 11l9-7 9 7M5 10v10h14V10M10 20v-5h4v5"/>"##),
    ("kit", r##"<rect x="3" y="8" width="18" height="12" rx="1.5"/><path d="M9 8V5h6v3M3 13h18M11 13v2h2v-2"/>"##),
    ("zone", r##"<circle cx="12" cy="12" r="8.5" stroke-dasharray="3.2 2.6"/><circle cx="12" cy="12" r="2.5"/>"##),
    ("auto", r##"<circle cx="12" cy="12" r="3.2"/><path d="M12 2v3.5M12 18.5V22M2 12h3.5M18.5 12H22M4.9 4.9l2.5 2.5M16.6 16.6l2.5 2.5M4.9 19.1l2.5-2.5M16.6 7.4l2.5-2.5"/>"##),
    ("sellmat", r##"<path d="M3 9l3-5h5l3 5-5.500 7zM3 9h11M15 14v8M18 15.500c-1-1-5-1-5 1s5 1 5 3-4 2-5 1"/>"##),
    ("logi", r##"<circle cx="6" cy="6" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="12" cy="18" r="2.5"/><path d="M7.2 8.2l3.6 7.6M16.8 8.2l-3.6 7.6M8.5 6h7"/>"##),
    ("doctrine", r##"<path d="M5 21V4M5 4h12l-2.5 4.5L17 13H5"/>"##),
    ("sweep", r##"<circle cx="10" cy="10" r="6"/><path d="M14.5 14.5L21 21M7.5 10h5M10 7.5v5"/>"##),
    ("recruit", r##"<circle cx="9" cy="7" r="3"/><path d="M3 20c0-4 2.7-6.5 6-6.5s6 2.5 6 6.5M17 8v6M14 11h6"/>"##),
    ("disguise", r##"<path d="M3 10c2-1 4-1.5 9-1.5S19 9 21 10l-1.5 4.5c-1 2-3 2.5-4.5 1L12 14l-3 1.5c-1.5 1.5-3.5 1-4.5-1z"/><path d="M9 4.5h6l1 4H8z"/>"##),
    ("flare", r##"<path d="M5 8a7 5 0 0 1 14 0zM5 8l7 6 7-6M12 8v6"/><circle cx="12" cy="16.5" r="1.6" fill="currentColor"/><path d="M12 20.5v1.5M7.5 19l-1.2 1.2M16.5 19l1.2 1.2"/>"##),
    ("call", r##"<path d="M4 20L15 9"/><path d="M2.5 17.5l4 4"/><circle cx="17" cy="7" r="4.5"/><path d="M17 .8v3M17 10.2v3M10.8 7h3M20.2 7h3"/>"##),
    ("quiet", r##"<path d="M20 14.5A8.5 8.5 0 1 1 9.5 4a7 7 0 0 0 10.5 10.5z"/><path d="M14.5 6.5h7M18.5 3.5l3 3-3 3"/>"##),
    ("net", r##"<circle cx="12" cy="12" r="2.2"/><circle cx="4.5" cy="5" r="1.8"/><circle cx="19.5" cy="5" r="1.8"/><circle cx="4.5" cy="19" r="1.8"/><circle cx="19.5" cy="19" r="1.8"/><path d="M6 6.3l4.3 4M18 6.3l-4.3 4M6 17.7l4.3-4M18 17.7l-4.3-4"/>"##),
    ("power", r##"<path d="M12 21V11"/><circle cx="12" cy="9" r="1.8" fill="currentColor"/><path d="M8.2 12.8a5.4 5.4 0 0 1 0-7.6M15.8 5.2a5.4 5.4 0 0 1 0 7.6M5 16a9.9 9.9 0 0 1 0-14M19 2a9.9 9.9 0 0 1 0 14M8.5 21h7"/>"##),
    ("ambush", r##"<path d="M2 17c2-6 5-9 10-9s8 3 10 9z"/><path d="M7.5 14.5h3.5M13 14.5h3.5"/><path d="M6 8.5L5 5.5M12 7.5V4M18 8.5l1-3"/>"##),
    ("blackout", r##"<path d="M8.5 15.5a6 6 0 1 1 7 0V18h-7zM10 21.5h4"/><path d="M3 3l18 18"/>"##),
    ("spot", r##"<path d="M2 12s3.5-6 10-6 10 6 10 6-3.5 6-10 6S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>"##),
    ("sabotage", r##"<circle cx="10" cy="14" r="6.5"/><path d="M14.5 9.5L17 7M17 7l1.5-1.5M19.5 3.5l.8.8M21 6.5h1.2M17.5 2v1.2"/>"##),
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

/// Glyphs for the support-power cards that have no photo, on a 24-unit
/// grid: (id, accent colour, line art).
const EMBLEM: &[(&str, &str, &str)] = &[
    ("firmware", "#59e0c8", r##"<rect x="7" y="7" width="10" height="10" rx="1.4"/><path d="M9.5 7V3.5M14.5 7V3.5M9.5 20.5V17M14.5 20.5V17M7 9.5H3.5M7 14.5H3.5M20.5 9.5H17M20.5 14.5H17"/><path d="M12 14.6V9.8M10.2 11.4L12 9.6l1.8 1.8"/>"##),
    ("tomahawk", "#ff9a3c", r##"<path d="M3 16l12-6.5 4.5-1.2-1.3 4.4L6 19z"/><path d="M8.5 13.5L6.8 9.6h2.6l2.4 2.6M10.8 16.6l1 3.2h2.2l-.4-4.4"/><path d="M1.2 18.6l2-1.1M1.6 21l2.2-1.2" stroke-dasharray="1.2 1.4"/>"##),
    ("airlift", "#ffd040", r##"<path d="M12 2.5v13M3.5 10.5L12 7.5l8.5 3M8.5 15.5l3.5-1.6 3.5 1.6"/><rect x="9" y="17.5" width="6" height="4.5" rx=".6"/><path d="M9 19.7h6M12 17.5v4.5"/>"##),
    ("levy", "#ff5a4a", r##"<circle cx="6.5" cy="8.5" r="2"/><circle cx="12" cy="6" r="2.3"/><circle cx="17.5" cy="8.5" r="2"/><path d="M2.5 19.5c0-3.4 1.8-5.6 4-5.6 1.2 0 2.2.6 2.9 1.6M21.5 19.5c0-3.4-1.8-5.6-4-5.6-1.2 0-2.2.6-2.9 1.6M7.5 20c0-4.3 2-7.4 4.5-7.4s4.5 3.1 4.5 7.4"/>"##),
    ("heist", "#3fd8ff", r##"<circle cx="12" cy="12" r="7.5"/><path d="M14.6 9.6c-.4-1.2-1.4-1.9-2.6-1.9-1.5 0-2.6.8-2.6 2s1.1 1.8 2.6 2 2.6.9 2.6 2.1-1.1 2-2.6 2c-1.2 0-2.2-.7-2.6-1.9M12 6.2v1.5M12 16.3v1.5"/><path d="M4.5 12H1.5M22.5 12h-3M12 1.5v3M12 22.5v-3"/><circle cx="1.5" cy="12" r=".9" fill="#fff"/><circle cx="22.5" cy="12" r=".9" fill="#fff"/>"##),
    ("mortars", "#ff8a3c", r##"<path d="M2.5 21.5l4.5-4.5M5 21.5h-3"/><path d="M6 16C8 8 13 5.5 17 13" stroke-dasharray="1.6 1.6"/><path d="M8 16.5C10 11 14 9.5 20.5 17" stroke-dasharray="1.6 1.6"/><path d="M17 13.6l1.2 2.4 2.6-.6-1.4 2.2 2 1.6-2.6.2.2 2.6-2-1.7-1.8 1.9.1-2.6"/>"##),
    ("decoys", "#8fe07a", r##"<path d="M2.5 16h19l-2.2 4.2H4.7z" stroke-dasharray="2 1.4"/><path d="M7 16v-3.4h8.6V16M15.6 13.8h6" stroke-dasharray="2 1.4"/><path d="M12 3v5M9.5 5.5L12 8l2.5-2.5"/>"##),
    ("mop", "#ff9a3c", r##"<path d="M12 4.5l10 7.5-3.2 1.2-6.8-3.8-6.8 3.8L2 12z"/><path d="M8 15.5v4M12 16.5v4M16 15.5v4"/><path d="M6.5 21.5h11"/>"##),
    ("hgv", "#ff6a3a", r##"<path d="M5 17.5l13.5-9.2 2.6 1.6L9 19.4z"/><path d="M1.5 10.5h6M1 13.8h4.5M3 7.2h6.5"/><path d="M9 19.4l-3.5 2.6"/>"##),
    ("shahedwave", "#ffb43a", r##"<path d="M3 4.5l6 2.5-6 2.5 1.4-2.5zM9.5 12l6 2.5-6 2.5 1.4-2.5zM15 3.5l6 2.5-6 2.5 1.4-2.5zM3 15.5l5 2-5 2 1.2-2z"/>"##),
    ("harm", "#c08cff", r##"<path d="M4.5 21.5a8 8 0 0 1 8-8"/><path d="M4.5 13.5v8h8"/><path d="M14 4.5a6 6 0 0 1 5.5 5.5M14 1.5a9 9 0 0 1 8.5 8.5"/><path d="M8.5 17.5l9-9M14.5 8.5h3v3"/>"##),
    ("decoysalvo", "#9fb8d8", r##"<path d="M5 2.5l2 6.5M11.5 1.5l1.8 7M18 2.5l2 6.5" stroke-dasharray="1.6 1.4"/><path d="M7 9l-1 2.4 2.6-.6zM13.3 8.5l-1 2.4 2.6-.6zM20 9l-1 2.4 2.6-.6z"/><path d="M3 20.5h18M6 20.5l1.5-3h9l1.5 3"/>"##),
    ("terror", "#ff4fb0", r##"<path d="M3 9.5v5h4l7.5 4.5v-14L7 9.5z"/><path d="M17.5 9a4.2 4.2 0 0 1 0 6M20 6.2a8 8 0 0 1 0 11.6"/><path d="M7 14.5l1.5 6h2.5l-1-5"/>"##),
];

/// A 400x300 card picture for a slot with no photo: a dark gradient with a
/// glowing line glyph in its accent colour.
fn emblem_svg(id: &str) -> String {
    let key = id.strip_prefix("p_").unwrap_or(id);
    // The national strike and reinforcement powers share the older glyphs.
    let key = match key {
        "stormshadow" | "stormsalvo" | "kalibr" | "barracuda" => "tomahawk",
        "iskander" | "oreshnik" | "hwasong" | "hwasongsalvo" | "kn25salvo" | "rodong" => "hgv",
        "shturmwave" | "masslevy" | "ukcolumn" | "rucolumn" | "tunnelraid" => "levy",
        "lancets" | "kamikazes" | "brimstone" => "shahedwave",
        "paradrop" | "vdvdrop" | "an2drop" | "chinook" | "arsenal" => "airlift",
        "ukjam" => "ewjam",
        k => k,
    };
    let (acc, art) = EMBLEM
        .iter()
        .find(|(n, _, _)| *n == key)
        .map_or(("#8fb4d8", r##"<circle cx="12" cy="12" r="7"/><circle cx="12" cy="12" r="1.5" fill="#fff"/><path d="M12 2v5M12 17v5M2 12h5M17 12h5"/>"##), |(_, c, a)| (*c, *a));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 300" width="400" height="300">
<defs>
<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#26313d"/><stop offset="1" stop-color="#0a0e13"/></linearGradient>
<radialGradient id="glow" cx=".5" cy=".46" r=".55"><stop offset="0" stop-color="{acc}" stop-opacity=".55"/><stop offset=".55" stop-color="{acc}" stop-opacity=".12"/><stop offset="1" stop-color="{acc}" stop-opacity="0"/></radialGradient>
<pattern id="grid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M20 0H0V20" fill="none" stroke="#ffffff" stroke-opacity=".05" stroke-width="1"/></pattern>
</defs>
<rect width="400" height="300" fill="url(#bg)"/><rect width="400" height="300" fill="url(#grid)"/><rect width="400" height="300" fill="url(#glow)"/>
<g transform="translate(92 38) scale(9.2)" fill="none" stroke-linecap="round" stroke-linejoin="round">
<g stroke="{acc}" stroke-width="3.6" stroke-opacity=".35">{art}</g>
<g stroke="#ffffff" stroke-width="1.5">{art}</g>
</g>
</svg>"##
    )
}

impl Icons {
    /// Card art for a portrait slot that has no photo.
    pub fn emblem(&mut self, ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
        self.get(ctx, &format!("e:{id}"), || Some(emblem_svg(id)), 300)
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
