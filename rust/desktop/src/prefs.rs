//! Display preferences kept between runs: interface size (text, HUD and
//! menus, for high-resolution screens) and unit size on the battlefield.
//! Stored next to the career file as `prefs.json`.

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    /// Interface zoom; 0 = automatic from the screen's resolution.
    #[serde(default)]
    pub ui_scale: f32,
    /// Multiplier on unit models (not buildings), 1.0 to 2.0.
    #[serde(default = "one")]
    pub unit_scale: f32,
}

fn one() -> f32 {
    1.0
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            ui_scale: 0.0,
            unit_scale: 1.0,
        }
    }
}

static PREFS: Mutex<Option<Prefs>> = Mutex::new(None);

fn path() -> Option<std::path::PathBuf> {
    crate::career::data_dir().map(|d| d.join("prefs.json"))
}

pub fn get() -> Prefs {
    let mut g = PREFS.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(|| {
        let mut p: Prefs = path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // FL_UI_SCALE / FL_UNIT_SCALE override for testing.
        if let Some(v) = std::env::var("FL_UI_SCALE")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            p.ui_scale = v;
        }
        if let Some(v) = std::env::var("FL_UNIT_SCALE")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            p.unit_scale = v;
        }
        p.unit_scale = p.unit_scale.clamp(1.0, 2.0);
        p
    })
}

pub fn set(p: Prefs) {
    *PREFS.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
    if let Some(path) = path() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        if let Ok(s) = serde_json::to_string_pretty(&p) {
            std::fs::write(path, s).ok();
        }
    }
}

/// Unit model scale for the battlefield.
pub fn unit_scale() -> f32 {
    get().unit_scale
}

/// The window in the operating system's points (before our zoom).
fn native_size(ctx: &egui::Context) -> egui::Vec2 {
    let r = ctx.content_rect();
    r.size() * ctx.zoom_factor()
}

/// The interface zoom "Auto" picks: 1.0 up to about 1600 points wide,
/// growing in quarter steps on bigger screens (1.5 at 2560, 2.0 at 3840).
fn auto_zoom(ctx: &egui::Context) -> f32 {
    let s = native_size(ctx);
    let k = (s.x / 1700.0).min(s.y / 960.0);
    ((k * 4.0).floor() / 4.0).clamp(1.0, 2.0)
}

/// Largest zoom that still leaves a 1280 x 720 point layout.
fn max_zoom(ctx: &egui::Context) -> f32 {
    let s = native_size(ctx);
    (s.x / 1280.0).min(s.y / 720.0).max(0.8)
}

/// Apply the interface zoom; call once a frame before drawing.
pub fn apply(ctx: &egui::Context) {
    let p = get();
    let want = if p.ui_scale <= 0.0 {
        auto_zoom(ctx)
    } else {
        p.ui_scale
    };
    let z = want.clamp(0.8, max_zoom(ctx).max(0.8));
    if (ctx.zoom_factor() - z).abs() > 0.01 {
        ctx.set_zoom_factor(z);
    }
}

const UI_STEPS: [(f32, &str); 8] = [
    (0.0, "Auto"),
    (0.9, "90%"),
    (1.0, "100%"),
    (1.15, "115%"),
    (1.25, "125%"),
    (1.5, "150%"),
    (1.75, "175%"),
    (2.0, "200%"),
];

/// "Interface" and "Unit size" rows for an options panel, `w` points wide.
pub fn controls(ui: &mut egui::Ui, w: f32) {
    let mut p = get();
    let dim = crate::theme::DIM;
    ui.horizontal(|ui| {
        ui.add_sized(
            [96.0, 20.0],
            egui::Label::new(egui::RichText::new("Interface").color(dim)),
        );
        let current = UI_STEPS
            .iter()
            .find(|(v, _)| (v - p.ui_scale).abs() < 0.01)
            .map_or_else(
                || format!("{:.0}%", p.ui_scale * 100.0),
                |(_, l)| (*l).to_owned(),
            );
        let shown = if p.ui_scale <= 0.0 {
            format!("Auto ({:.0}%)", ui.ctx().zoom_factor() * 100.0)
        } else {
            current
        };
        egui::ComboBox::from_id_salt("prefs_ui_scale")
            .width((w - 110.0).max(120.0))
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (v, l) in UI_STEPS {
                    if ui
                        .selectable_label((v - p.ui_scale).abs() < 0.01, l)
                        .clicked()
                    {
                        p.ui_scale = v;
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.add_sized(
            [96.0, 20.0],
            egui::Label::new(egui::RichText::new("Unit size").color(dim)),
        );
        let mut v = (p.unit_scale * 100.0).round();
        if ui
            .add(
                egui::Slider::new(&mut v, 100.0..=200.0)
                    .step_by(10.0)
                    .fixed_decimals(0)
                    .suffix("%"),
            )
            .changed()
        {
            p.unit_scale = v / 100.0;
        }
    });
    if p != get() {
        set(p);
    }
}
