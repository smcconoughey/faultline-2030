//! The battle effects' moving pictures: smoke, fire and thrown earth, baked
//! from small simulations (tools/fxbooks.c, packed by tools/fxpack.py), and
//! the little bind group that draws them.
use eframe::egui_wgpu::wgpu;
use wgpu::TextureViewDimension::{D2, D2Array};

/// Light and heat, then opacity.
static SHEETS: [(&[u8], &[u8]); 4] = [
    (include_bytes!("../assets/fx/a.jpg"), include_bytes!("../assets/fx/aa.jpg")),
    (include_bytes!("../assets/fx/b.jpg"), include_bytes!("../assets/fx/ba.jpg")),
    (include_bytes!("../assets/fx/c.jpg"), include_bytes!("../assets/fx/ca.jpg")),
    (include_bytes!("../assets/fx/d.jpg"), include_bytes!("../assets/fx/da.jpg")),
];

/// Side of a sheet and all of them, RGBA; half size for low graphics.
pub fn sheets(low: bool) -> (u32, Vec<u8>) {
    let one = |(rgb, a): (&[u8], &[u8])| {
        let n = SHEETS.iter().position(|s| s.0 == rgb).unwrap_or(0); // DEVLINE
        let file = |end: &str, b: &[u8]| std::env::var("FL_BOOKS").ok().and_then(|d| std::fs::read(format!("{d}/{}{end}.jpg", ["a", "b", "c", "d"][n])).ok()).unwrap_or_else(|| b.to_vec()); // DEVLINE
        let (rgb, a) = (&file("", rgb)[..], &file("a", a)[..]); // DEVLINE
        let open = |b| image::load_from_memory_with_format(b, image::ImageFormat::Jpeg).expect("embedded picture");
        let (rgb, a) = (open(rgb).to_rgb8(), open(a).to_luma8());
        let mut out = Vec::with_capacity(a.len() * 4);
        for (c, a) in rgb.pixels().zip(a.pixels()) {
            // Faint speckle round the edges of a cell is only compression.
            let a = a.0[0].saturating_sub(3);
            out.extend_from_slice(&[c.0[0], c.0[1], c.0[2], a]);
        }
        if low { halve(&out) } else { out }
    };
    let all: Vec<Vec<u8>> = std::thread::scope(|s| SHEETS.map(|p| s.spawn(move || one(p))).map(|t| t.join().expect("decoding")).into());
    (if low { 1024 } else { 2048 }, all.concat())
}

fn halve(px: &[u8]) -> Vec<u8> {
    let n = 2048;
    let mut out = Vec::with_capacity(px.len() / 4);
    for y in (0..n).step_by(2) {
        for x in (0..n).step_by(2) {
            for c in 0..4 {
                let at = |x: usize, y: usize| px[(y * n + x) * 4 + c] as u32;
                out.push(((at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1)) / 4) as u8);
            }
        }
    }
    out
}

/// What `vs_fx` and `fs_fx` read. The main layout is at the limit of 16
/// textures, so the effects have one of their own.
pub fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding: u32, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None };
    let tex = |view_dimension| wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension, multisampled: false };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("effects"),
        entries: &[
            entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }),
            entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            entry(3, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison)),
            entry(4, tex(D2)),
            entry(5, tex(D2)),
            entry(6, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: D2, multisampled: false }),
            entry(10, tex(D2)),
            entry(20, tex(D2Array)),
        ],
    })
}

/// Uniforms, the three samplers, then noise, fog of war, sun shadow, terrain
/// height and the sheets.
pub fn group(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, uni: &wgpu::Buffer, samp: [&wgpu::Sampler; 3], tex: [&wgpu::TextureView; 5]) -> wgpu::BindGroup {
    let mut entries = vec![wgpu::BindGroupEntry { binding: 0, resource: uni.as_entire_binding() }];
    entries.extend([1, 2, 3].into_iter().zip(samp).map(|(binding, s)| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::Sampler(s) }));
    entries.extend([4, 5, 6, 10, 20].into_iter().zip(tex).map(|(binding, v)| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) }));
    device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("effects"), layout, entries: &entries })
}
