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
    /// Text size on top of the interface size: 1.0 standard, up to 1.3.
    pub text_scale: f32,
    /// Multiplier on unit models (not buildings), 1.0 to 2.0.
    pub unit_scale: f32,
    /// Settings file revision, for one-off migrations of old defaults
    /// (0 = a file written before revisions existed).
    #[serde(default)]
    pub rev: u8,
    /// Sound levels, 0..1.
    pub master: f32,
    pub effects: f32,
    pub interface: f32,
    pub music: f32,
    /// The commander and the units.
    pub voice: f32,
    /// Units speak.
    pub replies: bool,
    /// The announcer says 0 everything, 1 only warnings, 2 nothing.
    pub announcer: u8,
    /// The flight over a map before a match; 2 is off.
    pub intros: u8,
    /// Fade the sound out while the window is in the background.
    pub mute_unfocused: bool,
    /// Camera scroll speed multiplier (arrow keys and screen edge), 0.5..2.
    pub scroll: f32,
    /// Scroll when the pointer touches the screen edge.
    pub edge_scroll: bool,
    /// Graphics: 0 Low, 1 Medium, 2 High, 3 Ultra (see `post::Quality`).
    pub graphics: u8,
    /// The player chose that; else gauge.rs did, for the card with this mark.
    pub own_graphics: bool,
    pub card: u32,
    /// The old two-way setting, still read from older files.
    #[serde(skip_serializing)]
    low_graphics: bool,
    /// Class badges over units at the top of the zoom.
    pub badges: bool,
    /// Shake the camera when something big goes off near it.
    pub shake: bool,
    /// Brighten the picture for a moment on the biggest hits.
    pub flashes: bool,
    /// The match screen as your nation's console, where it has one.
    pub console: bool,
    /// Your player colour (index into the palette): the setup screen and
    /// multiplayer lobbies give it to your seat when it is free.
    pub color: u8,
    /// Color vision preset (index into `theme::VISIONS`; 0 = standard), and
    /// whether shapes back up what colors say.
    pub vision: u8,
    pub shapes: bool,
    /// Key bindings that differ from the defaults.
    pub keys: crate::keys::Keys,
}

impl Default for Prefs {
    fn default() -> Self {
        let l = crate::audio::Levels::default();
        Self {
            ui_scale: 0.0,
            text_scale: 1.0,
            unit_scale: UNIT_SCALE,
            rev: REV,
            master: l.master,
            effects: l.effects,
            interface: l.interface,
            music: l.music,
            voice: l.voice,
            replies: true,
            announcer: 0,
            intros: 1,
            mute_unfocused: l.mute_unfocused,
            scroll: 1.0,
            edge_scroll: true,
            graphics: 2,
            own_graphics: false,
            card: 0,
            low_graphics: false,
            badges: true,
            shake: true,
            flashes: true,
            console: true,
            color: 0,
            vision: 0,
            shapes: false,
            keys: crate::keys::Keys::default(),
        }
    }
}

impl Prefs {
    /// Graphics on Low: fewer props and particles, plainer ground.
    pub fn low(&self) -> bool {
        self.graphics == 0
    }
    pub fn levels(&self) -> crate::audio::Levels {
        crate::audio::Levels {
            master: self.master,
            effects: self.effects,
            interface: self.interface,
            music: self.music,
            voice: self.voice,
            mute_unfocused: self.mute_unfocused,
        }
    }
    fn sanitize(&mut self) {
        self.graphics = self.graphics.min(3);
        self.announcer = self.announcer.min(2);
        self.intros = self.intros.min(2);
        if self.color >= faultline_core::MAX_COLORS {
            self.color = 0;
        }
        if usize::from(self.vision) >= crate::theme::VISIONS.len() {
            self.vision = 0;
        }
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
        self.text_scale = if self.text_scale.is_finite() && self.text_scale > 0.0 {
            self.text_scale.clamp(1.0, 1.3)
        } else {
            1.0
        };
        self.master = unit(self.master, d.master);
        self.effects = unit(self.effects, d.effects);
        self.interface = unit(self.interface, d.interface);
        self.music = unit(self.music, d.music);
        self.voice = unit(self.voice, d.voice);
        self.scroll = if self.scroll.is_finite() {
            self.scroll.clamp(0.5, 2.0)
        } else {
            1.0
        };
    }
}

static PREFS: Mutex<Option<Prefs>> = Mutex::new(None);

/// Default unit size: units read larger than true scale so a soldier, a
/// tank and a truck are told apart at a glance from battle height.
pub const UNIT_SCALE: f32 = 1.25;
/// Current settings revision. 1: unit size default raised from 100% to
/// [`UNIT_SCALE`] (a file still at the old default gets the new one). 2: graphics
/// have four levels, not two. 3: a new player's level is found out by itself.
const REV: u8 = 3;

impl Prefs {
    fn migrate(mut self) -> Self {
        if self.rev < 1 && (self.unit_scale - 1.0).abs() < 0.001 {
            self.unit_scale = UNIT_SCALE;
        }
        if self.rev < 2 && self.low_graphics {
            self.graphics = 0;
        }
        if self.rev < 3 {
            self.own_graphics = true;
        }
        self.low_graphics = false;
        self.rev = REV;
        self
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::career::data_dir().map(|d| d.join("prefs.json"))
}

pub fn get() -> Prefs {
    let mut g = PREFS.lock().unwrap_or_else(|e| e.into_inner());
    *g.get_or_insert_with(|| {
        let mut p: Prefs = path().and_then(|p| crate::career::read_json::<Prefs>(&p)).map(Prefs::migrate).unwrap_or_default();
        // FL_UI_SCALE, FL_UNIT_SCALE and the like override for testing.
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
        if let Some(v) = std::env::var("FL_TEXT_SCALE").ok().and_then(|v| v.parse().ok()) {
            p.text_scale = v;
        }
        if let Ok(v) = std::env::var("FL_CONSOLE") {
            p.console = v != "0";
        }
        if let Some(v) = std::env::var("FL_VOLUME").ok().and_then(|v| v.parse().ok()) {
            p.master = v;
        }
        if let Some(v) = std::env::var("FL_GRAPHICS").ok().and_then(|v| v.parse().ok()) {
            p.graphics = v;
            p.own_graphics = true;
        }
        if let Some(v) = std::env::var("FL_VISION").ok().and_then(|v| v.parse().ok()) {
            p.vision = v;
            p.shapes = v > 0;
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

/// Your favourite player colour.
pub fn color() -> usize {
    usize::from(get().color)
}
/// Remember `c` as your colour for the next games.
pub fn set_color(c: usize) {
    let mut p = get();
    if let Ok(c) = u8::try_from(c) {
        if p.color != c {
            p.color = c;
            set(p);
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
    crate::theme::set_vision(p.vision, p.shapes);
    let want = if p.ui_scale <= 0.0 {
        auto_zoom(ctx)
    } else {
        p.ui_scale
    };
    let z = want.clamp(0.8, max_zoom(ctx).max(0.8));
    if (ctx.zoom_factor() - z).abs() > 0.01 {
        ctx.set_zoom_factor(z);
    }
    if (crate::theme::text_scale() - p.text_scale).abs() > 0.001 {
        crate::theme::set_text_scale(p.text_scale);
        ctx.style_mut_of(egui::Theme::Dark, crate::theme::install_text_styles);
    }
}

const TEXT_STEPS: [(f32, &str); 3] = [(1.0, "Standard"), (1.15, "Large"), (1.3, "Largest")];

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
            .size(crate::theme::readable(12.0))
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
            egui::RichText::new("No sound device found, so the game is silent.")
                .size(crate::theme::readable(12.0))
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
            preview(crate::audio::Sfx::Click);
        }
    });
    row(ui, "Music", |ui| {
        level(ui, &mut p.music, w);
    });
    row(ui, "Voices", |ui| {
        if level(ui, &mut p.voice, w) {
            crate::voice::preview();
        }
    });
    row(ui, "Announcer", |ui| {
        for (k, name) in ["Everything", "Warnings only", "Off"].into_iter().enumerate() {
            if ui.selectable_label(usize::from(p.announcer) == k, name).clicked() {
                p.announcer = k as u8;
            }
        }
    });
    row(ui, "", |ui| {
        ui.checkbox(&mut p.replies, "Units speak: answers and news from the field");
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
    row(ui, "Text size", |ui| {
        let shown = TEXT_STEPS
            .iter()
            .find(|(v, _)| (v - p.text_scale).abs() < 0.01)
            .map_or_else(|| format!("{:.0}%", p.text_scale * 100.0), |(_, l)| (*l).to_owned());
        egui::ComboBox::from_id_salt("prefs_text_scale")
            .width((w - 200.0).max(140.0))
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (v, l) in TEXT_STEPS {
                    if ui.selectable_label((v - p.text_scale).abs() < 0.01, l).clicked() {
                        p.text_scale = v;
                    }
                }
            });
    });
    row(ui, "Match screen", |ui| {
        for (on, name) in [(true, "Your nation's console"), (false, "Plain")] {
            if ui.selectable_label(p.console == on, name).clicked() {
                p.console = on;
            }
        }
    });
    row(ui, "Map intros", |ui| {
        for (k, name) in [(1, "On"), (2, "Off")] {
            if ui.selectable_label((p.intros == 2) == (k == 2), name).on_hover_text("Ten seconds over the map before a match. In a game you host, it goes for everybody, and any key of yours skips it for everybody.").clicked() {
                p.intros = k;
            }
        }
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
        for (k, name) in ["Low", "Medium", "High", "Ultra"].into_iter().enumerate() {
            if ui.selectable_label(usize::from(p.graphics) == k, name).clicked() {
                (p.graphics, p.own_graphics) = (k as u8, true);
            }
        }
        if ui.selectable_label(!p.own_graphics, "Auto").on_hover_text("Finds the level that suits this machine").clicked() {
            (p.own_graphics, p.card) = (false, 0);
        }
    });

    heading(ui, "Accessibility");
    row(ui, "Color vision", |ui| {
        egui::ComboBox::from_id_salt("prefs_vision")
            .width((w - 200.0).max(140.0))
            .selected_text(crate::theme::VISIONS[usize::from(p.vision)])
            .show_ui(ui, |ui| {
                for (i, l) in crate::theme::VISIONS.iter().enumerate() {
                    if ui.selectable_label(usize::from(p.vision) == i, *l).clicked() {
                        p.vision = i as u8;
                        p.shapes = i > 0;
                    }
                }
            });
    });
    row(ui, "", |ui| {
        let cs = crate::cat::colors();
        let (r, _) = ui.allocate_exact_size(egui::vec2((w - 160.0).max(200.0), 20.0), egui::Sense::hover());
        let status = [crate::theme::ok(), crate::theme::mid(), crate::theme::bad()];
        for (i, c) in cs.iter().map(|c| c.1).chain(status).enumerate() {
            // Player colors, a gap, then health from good to bad.
            let x = r.left() + i as f32 * 22.0 + if i >= cs.len() { 14.0 } else { 0.0 };
            let s = egui::Rect::from_min_size(egui::pos2(x, r.top() + 1.0), egui::vec2(18.0, 18.0));
            ui.painter().rect_filled(s, 2.0, c);
        }
    });
    row(ui, "", |ui| {
        ui.checkbox(&mut p.shapes, "Shapes as well as colors: friend and foe, alerts, health");
    });

    heading(ui, "Controls");
    row(ui, "Keyboard", |ui| {
        if ui.button("Change keys").clicked() {
            crate::keys::ask();
        }
    });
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
    row(ui, "", |ui| {
        ui.checkbox(&mut p.badges, "Small unit-type icons at the farthest zoom");
        ui.checkbox(&mut p.shake, "Shake the camera on big explosions");
    });
    row(ui, "", |ui| {
        ui.checkbox(&mut p.flashes, "Brief flash of light on the biggest explosions");
    });
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        if ui.button("Restore defaults").clicked() {
            p = Prefs { keys: p.keys, ..Prefs::default() };
        }
        ui.label(
            egui::RichText::new("Saved automatically.")
                .size(crate::theme::readable(11.0))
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

/// The last error that brought the game down, kept beside the settings.
pub const REPORT: &str = "crash.txt";

/// Started from the Dock or the desktop there is no console: write what went
/// wrong, and where, to a file before the game goes down.
pub fn report_crashes() {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        report("error", &format!("{info}\n\n{}", std::backtrace::Backtrace::force_capture()));
        old(info);
    }));
}

/// Add an entry to the crash report. The first of a run starts the file anew,
/// and after a few there is nothing more to learn.
pub fn report(what: &str, text: &str) {
    use std::io::Write;
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let Some(dir) = crate::career::data_dir().filter(|_| n < 8) else { return };
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let thread = std::thread::current();
    let text = format!(
        "{what}\nbuild {}\n{} {}\nunix time {when}\nthread {}\n\n{text}\n\n",
        crate::update::BUILD,
        std::env::consts::OS,
        std::env::consts::ARCH,
        thread.name().unwrap_or("?"),
    );
    let _ = std::fs::create_dir_all(&dir);
    let mut how = std::fs::OpenOptions::new();
    how.create(true).write(true).append(n > 0).truncate(n == 0);
    if let Ok(mut f) = how.open(dir.join(REPORT)) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Run something that must not take the game down with it: None if it failed
/// (the report is written by then).
pub fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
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
        if p.graphics > 0 {
            (p.graphics, p.own_graphics) = (0, true);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_files_get_the_new_unit_size_once() {
        // Written before revisions, at the old 100% default: moves up.
        let old: Prefs = serde_json::from_str(r#"{"unit_scale":1.0,"master":0.5}"#).unwrap();
        assert_eq!(old.rev, 0);
        let p = old.migrate();
        assert_eq!(p.unit_scale, UNIT_SCALE);
        assert_eq!(p.master, 0.5);
        // A size the player chose stays.
        let chose: Prefs = serde_json::from_str(r#"{"unit_scale":1.6}"#).unwrap();
        assert_eq!(chose.migrate().unit_scale, 1.6);
        // Already migrated, then set back to 100% on purpose: stays at 100%.
        let back: Prefs = serde_json::from_str(r#"{"unit_scale":1.0,"rev":1}"#).unwrap();
        assert_eq!(back.migrate().unit_scale, 1.0);
        assert_eq!(Prefs::default().unit_scale, UNIT_SCALE);
    }
}
