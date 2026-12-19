//! Settings kept between runs, edited on the Options screen (main menu, or
//! Menu > Options in a match): sound levels, interface size (text, HUD and
//! menus, for high-resolution screens), unit size on the battlefield and
//! camera scrolling. Stored next to the career file as `prefs.json`; any
//! field missing from an older file takes its default.

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// Interface zoom; 0 = automatic from the screen's resolution.
    pub ui_scale: f32,
    /// Multiplier on unit models (not buildings), 1.0 to 2.0.
    pub unit_scale: f32,
    /// Sound levels, 0..1.
    pub master: f32,
    pub effects: f32,
    pub interface: f32,
    pub music: f32,
    /// Fade the sound out while the window is in the background.
    pub mute_unfocused: bool,
    /// Camera scroll speed multiplier (arrow keys and screen edge), 0.5..2.
    pub scroll: f32,
    /// Scroll when the pointer touches the screen edge.
    pub edge_scroll: bool,
    /// Left click and hold pans the map (Shift/Ctrl + drag box-selects);
    /// off: a plain left drag box-selects, as before.
    pub left_drag_pans: bool,
    /// Graphics Low: no ambient occlusion or bloom (older or weaker GPUs).
    pub low_graphics: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        let l = crate::audio::Levels::default();
        Self {
            ui_scale: 0.0,
            unit_scale: 1.0,
            master: l.master,
            effects: l.effects,
            interface: l.interface,
            music: l.music,
            mute_unfocused: l.mute_unfocused,
            scroll: 1.0,
            edge_scroll: true,
            left_drag_pans: true,
            low_graphics: false,
        }
    }
}

impl Prefs {
    pub fn levels(&self) -> crate::audio::Levels {
        crate::audio::Levels {
            master: self.master,
            effects: self.effects,
            interface: self.interface,
            music: self.music,
            mute_unfocused: self.mute_unfocused,
        }
    }
    fn sanitize(&mut self) {
        let unit = |v: f32, d: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { d };
        let d = Self::default();
        self.unit_scale = if self.unit_scale.is_finite() {
            self.unit_scale.clamp(1.0, 2.0)
        } else {
            1.0
        };
        self.ui_scale = if self.ui_scale.is_finite() {
            self.ui_scale.clamp(0.0, 2.0)
        } else {
            0.0
        };
        self.master = unit(self.master, d.master);
        self.effects = unit(self.effects, d.effects);
        self.interface = unit(self.interface, d.interface);
        self.music = unit(self.music, d.music);
        self.scroll = if self.scroll.is_finite() {
            self.scroll.clamp(0.5, 2.0)
        } else {
            1.0
        };
    }
}

static PREFS: Mutex<Option<Prefs>> = Mutex::new(None);

fn path() -> Option<std::path::PathBuf> {
    crate::career::data_dir().map(|d| d.join("prefs.json"))
}

pub fn get() -> Prefs {
    let mut g = PREFS.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(|| {
        let mut p: Prefs = path().and_then(|p| crate::career::read_json(&p)).unwrap_or_default();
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
        if let Some(v) = std::env::var("FL_VOLUME").ok().and_then(|v| v.parse().ok()) {
            p.master = v;
        }
        p.sanitize();
        p
    })
}

pub fn set(mut p: Prefs) {
    p.sanitize();
    crate::audio::apply(p.levels());
    *PREFS.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
    if let Some(path) = path() {
        if let Ok(s) = serde_json::to_string_pretty(&p) {
            let _ = crate::career::write_atomic(&path, s.as_bytes());
        }
    }
}

/// Camera scroll speed multiplier.
pub fn scroll() -> f32 {
    get().scroll
}

pub fn edge_scroll() -> bool {
    get().edge_scroll
}

/// Left click and hold pans the map (else a plain left drag box-selects).
pub fn left_drag_pans() -> bool {
    get().left_drag_pans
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

fn heading(ui: &mut egui::Ui, t: &str) {
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(t.to_uppercase())
            .size(12.0)
            .strong()
            .color(crate::theme::ACC),
    );
    ui.add_space(2.0);
}

/// A labelled row: `label` in the left column, `add` fills the rest.
fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [130.0, 22.0],
            egui::Label::new(egui::RichText::new(label).color(crate::theme::DIM)),
        );
        add(ui);
    });
}

/// 0..1 level as a percent slider; returns true when moved.
fn level(ui: &mut egui::Ui, v: &mut f32, w: f32) -> bool {
    let mut pct = (*v * 100.0).round();
    ui.spacing_mut().slider_width = (w - 200.0).max(120.0);
    let r = ui.add(
        egui::Slider::new(&mut pct, 0.0..=100.0)
            .step_by(1.0)
            .fixed_decimals(0)
            .suffix("%"),
    );
    if r.changed() {
        *v = pct / 100.0;
    }
    r.changed()
}

/// The whole Options panel, `w` points wide: Sound, Display and Camera.
pub fn options(ui: &mut egui::Ui, w: f32) {
    let mut p = get();
    ui.spacing_mut().item_spacing.y = 6.0;
    heading(ui, "Sound");
    if !crate::audio::available() {
        ui.label(
            egui::RichText::new("No sound device found; the game is running silent.")
                .size(12.0)
                .color(crate::theme::MID),
        );
    }
    row(ui, "Master volume", |ui| {
        level(ui, &mut p.master, w);
    });
    row(ui, "Battle effects", |ui| {
        if level(ui, &mut p.effects, w) {
            preview(crate::audio::Sfx::Cannon);
        }
    });
    row(ui, "Interface", |ui| {
        if level(ui, &mut p.interface, w) {
            preview(crate::audio::Sfx::Ready);
        }
    });
    row(ui, "Music", |ui| {
        level(ui, &mut p.music, w);
    });
    row(ui, "", |ui| {
        ui.checkbox(
            &mut p.mute_unfocused,
            "Mute when the game is in the background",
        );
    });

    heading(ui, "Display");
    let dim = crate::theme::DIM;
    row(ui, "Interface size", |ui| {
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
            .width((w - 200.0).max(140.0))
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
    row(ui, "Unit size", |ui| {
        let mut v = (p.unit_scale * 100.0).round();
        ui.spacing_mut().slider_width = (w - 200.0).max(120.0);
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
    row(ui, "Window", |ui| {
        let ctx = ui.ctx().clone();
        let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        if ui.selectable_label(!full, "Windowed").clicked() && full {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        if ui.selectable_label(full, "Fullscreen").clicked() && !full {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
    });

    row(ui, "Graphics", |ui| {
        if ui.selectable_label(!p.low_graphics, "High").clicked() {
            p.low_graphics = false;
        }
        if ui.selectable_label(p.low_graphics, "Low").clicked() {
            p.low_graphics = true;
        }
    });

    heading(ui, "Camera");
    row(ui, "Scroll speed", |ui| {
        let mut v = (p.scroll * 100.0).round();
        ui.spacing_mut().slider_width = (w - 200.0).max(120.0);
        if ui
            .add(
                egui::Slider::new(&mut v, 50.0..=200.0)
                    .step_by(10.0)
                    .fixed_decimals(0)
                    .suffix("%"),
            )
            .changed()
        {
            p.scroll = v / 100.0;
        }
    });
    row(ui, "", |ui| {
        ui.checkbox(
            &mut p.edge_scroll,
            "Scroll when the pointer reaches the screen edge",
        );
    });
    row(ui, "Left drag", |ui| {
        if ui.selectable_label(p.left_drag_pans, "Pan the map").clicked() {
            p.left_drag_pans = true;
        }
        if ui.selectable_label(!p.left_drag_pans, "Box select").clicked() {
            p.left_drag_pans = false;
        }
    });
    row(ui, "", |ui| {
        ui.label(
            egui::RichText::new(if p.left_drag_pans {
                "Ctrl + drag draws a selection box, Shift + drag adds to the selection. Hold right on an order and drag with left to carry it across the map."
            } else {
                "Right drag pans. Hold right on an order and drag with left to carry it across the map."
            })
            .size(11.0)
            .color(dim),
        );
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Restore defaults").clicked() {
            p = Prefs::default();
        }
        ui.label(
            egui::RichText::new("Saved automatically.")
                .size(11.0)
                .color(dim),
        );
    });
    if p != get() {
        set(p);
    }
}

/// A sample of the bus being adjusted, at most a few times a second.
fn preview(s: crate::audio::Sfx) {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if l.is_none_or(|t| t.elapsed().as_secs_f32() > 0.35) {
        *l = Some(std::time::Instant::now());
        crate::audio::play(s);
    }
}

/// Crash guard (the browser game's `fl_gfx` fallback): a marker file exists
/// while the game runs and is removed on a clean exit. If it is still there
/// at start, the last session ended unexpectedly (often the graphics driver),
/// so graphics drop to Low and the player is told. Returns the note to show.
pub fn crash_guard() -> Option<String> {
    let marker = crate::career::data_dir()?.join("running.flag");
    let crashed = marker.exists();
    let _ = std::fs::create_dir_all(marker.parent()?);
    let _ = std::fs::write(&marker, b"running");
    if crashed {
        let mut p = get();
        if !p.low_graphics {
            p.low_graphics = true;
            set(p);
            return Some("The last session ended unexpectedly, so graphics are now on Low. You can change this in Options.".into());
        }
    }
    None
}

/// A clean exit: forget the crash marker.
pub fn clean_exit() {
    if let Some(dir) = crate::career::data_dir() {
        let _ = std::fs::remove_file(dir.join("running.flag"));
    }
}
