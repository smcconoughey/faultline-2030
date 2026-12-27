//! Key bindings: every action the player can put on a key, what it is on now,
//! and the Controls page that changes it. Kept in `prefs.json` by name, so a
//! later version can add actions without upsetting saved ones.

use crate::theme::{self, font, hex, hexa, txt, W};
use eframe::egui::{self, pos2, Align2, Color32, Key, Modifiers, Rect, Sense, Stroke, Vec2};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    PanLeft,
    PanRight,
    PanUp,
    PanDown,
    ZoomIn,
    ZoomOut,
    RotateLeft,
    RotateRight,
    CombatCam,
    LastAlert,
    Hq,
    Army,
    AllUnits,
    AirUnits,
    IdleBuilder,
    AttackMove,
    ForceAttack,
    Guard,
    Stop,
    /// Fold the console's tray away, or back up.
    Fold,
    /// Let everybody out of the transports selected.
    Unload,
    /// Transports that load and set down their men by themselves, on or off.
    AutoTroops,
    /// What only this general's units can do.
    Edge,
    Craft,
    /// Hold units where they are, out of every mass selection.
    Lock,
    /// Send units to roam the map.
    Patrol,
    /// Command button, 0 to 11: two rows of six.
    Cmd(u8),
    /// Power tile, 0 to 8.
    Power(u8),
    /// Control group, 1 to 9.
    Group(u8),
    QuickSave,
    QuickLoad,
    Perf,
    /// Write to your side (Shift: to everyone) in an online match.
    Chat,
    /// Mark the place under the pointer for your side.
    PingMap,
}

/// A key with the modifiers that must be held.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Chord {
    pub key: Key,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

const fn k(key: Key) -> Option<Chord> {
    Some(Chord { key, ctrl: false, alt: false, shift: false })
}
const fn c(key: Key) -> Option<Chord> {
    Some(Chord { key, ctrl: true, alt: false, shift: false })
}

struct Def {
    act: Action,
    /// Name in `prefs.json` and in the help text.
    id: &'static str,
    label: &'static str,
    def: Option<Chord>,
}
const fn d(act: Action, id: &'static str, label: &'static str, def: Option<Chord>) -> Def {
    Def { act, id, label, def }
}

use Action as A;
const N: usize = 61;
/// Every action, in the order the Controls page lists them.
#[rustfmt::skip]
static DEFS: [Def; N] = [
    d(A::PanLeft, "pan_left", "Scroll left", k(Key::ArrowLeft)),
    d(A::PanRight, "pan_right", "Scroll right", k(Key::ArrowRight)),
    d(A::PanUp, "pan_up", "Scroll up", k(Key::ArrowUp)),
    d(A::PanDown, "pan_down", "Scroll down", k(Key::ArrowDown)),
    d(A::ZoomIn, "zoom_in", "Zoom in", k(Key::Equals)),
    d(A::ZoomOut, "zoom_out", "Zoom out", k(Key::Minus)),
    d(A::RotateLeft, "rotate_left", "Rotate left", k(Key::OpenBracket)),
    d(A::RotateRight, "rotate_right", "Rotate right", k(Key::CloseBracket)),
    d(A::CombatCam, "combat_camera", "Combat camera", k(Key::L)),
    d(A::LastAlert, "last_alert", "Jump to the last alert", k(Key::Space)),
    d(A::Hq, "headquarters", "Jump to headquarters", k(Key::H)),
    d(A::Army, "army", "Whole army", c(Key::A)),
    d(A::AllUnits, "all_units", "Every unit", k(Key::Backtick)),
    d(A::AirUnits, "air_units", "All aircraft", None),
    d(A::IdleBuilder, "idle_builder", "Next idle builder", k(Key::Period)),
    d(A::AttackMove, "attack_move", "Attack move", k(Key::A)),
    d(A::ForceAttack, "force_attack", "Force attack", k(Key::F)),
    d(A::Guard, "guard", "Guard area", k(Key::G)),
    d(A::Stop, "stop", "Stop", k(Key::S)),
    d(A::Cmd(0), "button_1", "Top row, button 1", k(Key::Q)),
    d(A::Cmd(1), "button_2", "Top row, button 2", k(Key::W)),
    d(A::Cmd(2), "button_3", "Top row, button 3", k(Key::E)),
    d(A::Cmd(3), "button_4", "Top row, button 4", k(Key::R)),
    d(A::Cmd(4), "button_5", "Top row, button 5", k(Key::T)),
    d(A::Cmd(5), "button_6", "Top row, button 6", k(Key::Y)),
    d(A::Cmd(6), "button_7", "Bottom row, button 1", k(Key::Z)),
    d(A::Cmd(7), "button_8", "Bottom row, button 2", k(Key::X)),
    d(A::Cmd(8), "button_9", "Bottom row, button 3", k(Key::C)),
    d(A::Cmd(9), "button_10", "Bottom row, button 4", k(Key::V)),
    d(A::Cmd(10), "button_11", "Bottom row, button 5", k(Key::B)),
    d(A::Cmd(11), "button_12", "Bottom row, button 6", k(Key::N)),
    d(A::Power(0), "power_1", "Power 1", k(Key::F1)),
    d(A::Power(1), "power_2", "Power 2", k(Key::F2)),
    d(A::Power(2), "power_3", "Power 3", k(Key::F3)),
    d(A::Power(3), "power_4", "Power 4", k(Key::F4)),
    d(A::Power(4), "power_5", "Power 5", k(Key::F5)),
    d(A::Power(5), "power_6", "Power 6", k(Key::F6)),
    d(A::Power(6), "power_7", "Power 7", k(Key::F7)),
    d(A::Power(7), "power_8", "Power 8", k(Key::F8)),
    d(A::Power(8), "power_9", "Power 9", k(Key::F9)),
    d(A::Group(1), "group_1", "Group 1", k(Key::Num1)),
    d(A::Group(2), "group_2", "Group 2", k(Key::Num2)),
    d(A::Group(3), "group_3", "Group 3", k(Key::Num3)),
    d(A::Group(4), "group_4", "Group 4", k(Key::Num4)),
    d(A::Group(5), "group_5", "Group 5", k(Key::Num5)),
    d(A::Group(6), "group_6", "Group 6", k(Key::Num6)),
    d(A::Group(7), "group_7", "Group 7", k(Key::Num7)),
    d(A::Group(8), "group_8", "Group 8", k(Key::Num8)),
    d(A::Group(9), "group_9", "Group 9", k(Key::Num9)),
    d(A::QuickSave, "quick_save", "Quick save", c(Key::S)),
    d(A::QuickLoad, "quick_load", "Quick load", c(Key::L)),
    d(A::Perf, "show_performance", "Show frame rate", k(Key::F10)),
    // Last, so that a key someone had put on another action stays with it.
    d(A::Fold, "fold_console", "Fold the console away", k(Key::K)),
    d(A::Unload, "unload", "Unload or rope down", k(Key::U)),
    d(A::AutoTroops, "auto_troops", "Auto troops on or off", k(Key::I)),
    d(A::Edge, "signature", "Your general's own ability", k(Key::J)),
    d(A::Lock, "lock", "Lock units in place", k(Key::D)),
    d(A::Patrol, "patrol", "Patrol the map", k(Key::P)),
    d(A::Craft, "night_order", "Your nation's own order for night and weather", k(Key::O)),
    d(A::Chat, "chat", "Chat", k(Key::Enter)),
    d(A::PingMap, "ping_map", "Ping the map for allies", k(Key::M)),
];

/// Sections of the Controls page: title and how many of `DEFS` each takes.
const SECTIONS: [(&str, usize); 8] = [
    ("Camera", 11),
    ("Selection", 4),
    ("Orders", 4),
    ("Command buttons", 12),
    ("Powers", 9),
    ("Control groups", 9),
    ("Game", 10),
    ("Multiplayer", 2),
];

/// What each action is on, in the order of `DEFS`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Keys([Option<Chord>; N]);

impl Default for Keys {
    fn default() -> Self {
        Self(std::array::from_fn(|i| DEFS[i].def))
    }
}

/// `+` and `=` share a key; so do the shifted twins of a few others.
fn plain(key: Key) -> Key {
    match key {
        Key::Plus => Key::Equals,
        Key::Colon => Key::Semicolon,
        Key::Pipe => Key::Backslash,
        Key::Questionmark => Key::Slash,
        Key::OpenCurlyBracket => Key::OpenBracket,
        Key::CloseCurlyBracket => Key::CloseBracket,
        k => k,
    }
}

impl Chord {
    fn store(self) -> String {
        let mut s = String::new();
        for (on, t) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Shift+")] {
            if on {
                s += t;
            }
        }
        s + self.key.name()
    }
    fn read(s: &str) -> Option<Self> {
        let mut out = Self { key: Key::A, ctrl: false, alt: false, shift: false };
        let mut rest = s;
        loop {
            if let Some(r) = rest.strip_prefix("Ctrl+") {
                out.ctrl = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("Alt+") {
                out.alt = true;
                rest = r;
            } else if let Some(r) = rest.strip_prefix("Shift+") {
                out.shift = true;
                rest = r;
            } else {
                break;
            }
        }
        out.key = Key::from_name(rest)?;
        Some(out)
    }
    /// As shown on key caps: "Ctrl A", "F1", "[".
    pub fn text(self) -> String {
        let mut s = String::new();
        for (on, t) in [(self.ctrl, "Ctrl "), (self.alt, "Alt "), (self.shift, "Shift ")] {
            if on {
                s += t;
            }
        }
        s + match self.key {
            Key::ArrowLeft => "Left",
            Key::ArrowRight => "Right",
            Key::ArrowUp => "Up",
            Key::ArrowDown => "Down",
            Key::Equals => "+",
            Key::Minus => "-",
            Key::Backtick => "`",
            Key::Quote => "'",
            Key::PageUp => "PgUp",
            Key::PageDown => "PgDn",
            k => k.symbol_or_name(),
        }
    }
    fn pressed(self, key: Key, m: Modifiers) -> bool {
        plain(key) == self.key && (m.ctrl || m.command) == self.ctrl && m.alt == self.alt && (!self.shift || m.shift)
    }
}

impl serde::Serialize for Keys {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Only what was changed, so that new defaults reach everyone else.
        let changed: BTreeMap<&str, String> = DEFS.iter().zip(&self.0).filter(|(d, c)| d.def != **c).map(|(d, c)| (d.id, c.map_or(String::new(), Chord::store))).collect();
        changed.serialize(s)
    }
}
impl<'de> serde::Deserialize<'de> for Keys {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        let mut out = Self::default();
        for (i, def) in DEFS.iter().enumerate() {
            match v[def.id].as_str() {
                Some("") => out.0[i] = None,
                Some(s) => out.0[i] = Chord::read(s).or(def.def),
                None => {}
            }
        }
        Ok(out)
    }
}

fn index(a: Action) -> usize {
    DEFS.iter().position(|d| d.act == a).unwrap_or(0)
}

impl Keys {
    fn get(&self, a: Action) -> Option<Chord> {
        self.0[index(a)]
    }
    /// The action on this key press. Shift only counts when some action asks
    /// for it: elsewhere it means "queue" or "five at once".
    fn find(&self, key: Key, m: Modifiers) -> Option<Action> {
        let hit = |shifted: bool| (0..N).find(|&i| self.0[i].is_some_and(|c| c.shift == shifted && c.pressed(key, m)));
        hit(true).or_else(|| hit(false)).map(|i| DEFS[i].act)
    }
    /// Who else answers to `c`, were action `i` put on it.
    fn clash(&self, i: usize, c: Chord) -> Option<usize> {
        // Group keys also take Ctrl (set) and Shift (add).
        let spread = |i: usize, c: Chord| {
            let g = matches!(DEFS[i].act, A::Group(_));
            let mut v = vec![c];
            if g {
                v.push(Chord { ctrl: true, ..c });
                v.push(Chord { shift: true, ..c });
            }
            v
        };
        let mine = spread(i, c);
        (0..N).find(|&j| j != i && self.0[j].is_some_and(|o| spread(j, o).iter().any(|x| mine.contains(x))))
    }
}

/// What a key press in a match means.
pub enum Press {
    Do(Action),
    SetGroup(usize),
    AddGroup(usize),
}

pub fn press(key: Key, m: Modifiers) -> Option<Press> {
    let keys = crate::prefs::get().keys;
    if let Some(a) = keys.find(key, m) {
        return Some(match a {
            A::Group(n) if m.shift => Press::AddGroup(usize::from(n)),
            a => Press::Do(a),
        });
    }
    if m.ctrl || m.command {
        let bare = Modifiers { ctrl: false, command: false, mac_cmd: false, ..m };
        if let Some(A::Group(n)) = keys.find(key, bare) {
            return Some(Press::SetGroup(usize::from(n)));
        }
    }
    None
}

/// Whether the key for `a` is held down (camera keys).
pub fn held(i: &egui::InputState, keys: &Keys, a: Action) -> bool {
    keys.get(a).is_some_and(|c| {
        let down = i.key_down(c.key) || (c.key == Key::Equals && i.key_down(Key::Plus));
        // Ctrl + the key may be somebody else's (Ctrl A with A to scroll).
        let m = i.modifiers;
        down && (m.ctrl || m.command) == c.ctrl || down && !c.ctrl && keys.find(c.key, m).is_none()
    })
}

/// Pressed this frame, outside the match's own key handling.
pub fn hit(ctx: &egui::Context, a: Action) -> bool {
    let Some(c) = crate::prefs::get().keys.get(a) else { return false };
    ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } if c.pressed(*key, *modifiers))))
}

/// The key for `a` as text, or nothing when it has none.
pub fn cap(a: Action) -> Option<String> {
    crate::prefs::get().keys.get(a).map(Chord::text)
}
/// The key for `a`, for a sentence.
pub fn name(a: Action) -> String {
    cap(a).unwrap_or_else(|| "no key".into())
}
/// "Hotkey A", or nothing when the action has no key.
pub fn hint(a: Action) -> String {
    cap(a).map_or(String::new(), |k| format!("Hotkey {k}"))
}

/// "1-9" while the keys run in order, else each of them.
fn span(acts: &[Action], join: &str) -> Vec<String> {
    let caps: Vec<String> = acts.iter().filter_map(|a| cap(*a)).collect();
    let run = |pre: &str| caps.len() > 2 && caps.iter().enumerate().all(|(i, c)| c.strip_prefix(pre).and_then(|n| n.parse::<usize>().ok()) == Some(i + 1));
    if caps.len() == acts.len() && (run("") || run("F")) {
        vec![format!("{}{join}{}", caps[0], caps[caps.len() - 1])]
    } else {
        caps
    }
}
const GROUPS: [Action; 9] = [A::Group(1), A::Group(2), A::Group(3), A::Group(4), A::Group(5), A::Group(6), A::Group(7), A::Group(8), A::Group(9)];
const POWERS: [Action; 9] = [A::Power(0), A::Power(1), A::Power(2), A::Power(3), A::Power(4), A::Power(5), A::Power(6), A::Power(7), A::Power(8)];
pub fn groups() -> String {
    span(&GROUPS, "-").join(" ")
}

/// Fill in the keys in help text: `{stop}` becomes its key cap, `{groups}`
/// and `{powers}` every key of that set, `{scroll}` the four scroll keys.
pub fn fill(text: &str) -> String {
    if !text.contains('{') {
        return text.to_owned();
    }
    let caps = |v: Vec<String>| {
        if v.is_empty() {
            return "(no key)".to_owned();
        }
        v.iter().map(|c| format!("⟦{c}⟧")).collect::<Vec<_>>().join(" ").replace('\u{1}', "⟧ to ⟦")
    };
    let mut out = String::new();
    let mut rest = text;
    while let Some((a, b)) = rest.split_once('{') {
        out += a;
        let (id, after) = b.split_once('}').unwrap_or((b, ""));
        out += &match id {
            "groups" => caps(span(&GROUPS, "\u{1}")),
            "powers" => caps(span(&POWERS, "\u{1}")),
            "scroll" => {
                let v: Vec<String> = [A::PanUp, A::PanDown, A::PanLeft, A::PanRight].iter().filter_map(|a| cap(*a)).collect();
                if v == ["Up", "Down", "Left", "Right"] { "⟦Arrow keys⟧".into() } else { caps(v) }
            }
            _ => caps(DEFS.iter().find(|d| d.id == id).and_then(|d| cap(d.act)).into_iter().collect()),
        };
        rest = after;
    }
    out + rest
}

/* ---------- the Controls page ---------- */

#[derive(Clone, Copy)]
struct Clash {
    act: usize,
    to: Chord,
    with: usize,
}
#[derive(Clone, Default)]
struct Page {
    /// The action waiting for its new key.
    wait: Option<usize>,
    clash: Option<Clash>,
    note: String,
    sure: bool,
}
fn page_id() -> egui::Id {
    egui::Id::unique("fl-controls")
}

static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Options asks for the Controls page; whoever shows Options opens it.
pub fn ask() {
    ASKED.store(true, std::sync::atomic::Ordering::Relaxed);
}
pub fn asked() -> bool {
    ASKED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// True while the Controls page wants the next key for itself.
pub fn capturing(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Page>(page_id())).is_some_and(|p| p.wait.is_some() || p.clash.is_some())
}

fn save(keys: Keys) {
    let mut p = crate::prefs::get();
    p.keys = keys;
    crate::prefs::set(p);
}

/// A small button; `strong` for the one to press.
fn small(ui: &mut egui::Ui, r: Rect, label: &str, strong: bool, id: impl std::hash::Hash + std::fmt::Debug) -> bool {
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click());
    let p = ui.painter();
    p.rect_filled(r, 0.0, if resp.hovered() { hex(0x2a3b4c) } else if strong { hex(0x1e2c3a) } else { theme::PAN });
    theme::ring(p, r, 0.0, 1.0, if resp.hovered() || strong { theme::ACC } else { theme::LINE });
    txt(label, font(W::Bold, 12.0), theme::TX).paint(p, r.center(), Align2::CENTER_CENTER);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// The Controls page. True when Back is pressed.
pub fn screen(ui: &mut egui::Ui, screen: Rect) -> bool {
    let ctx = ui.ctx().clone();
    let p = ui.painter().clone();
    let mut keys = crate::prefs::get().keys;
    let mut st: Page = ctx.data(|d| d.get_temp(page_id())).unwrap_or_default();
    // FL_CONTROLS=wait|clash shows those states (screenshots).
    if let (Ok(v), true) = (std::env::var("FL_CONTROLS"), st.note.is_empty() && st.wait.is_none() && st.clash.is_none()) {
        match v.as_str() {
            "wait" => st.wait = Some(17),
            "clash" => st.clash = Some(Clash { act: 17, to: Chord { key: Key::E, ctrl: false, alt: false, shift: false }, with: 21 }),
            _ => {}
        }
    }
    p.rect_filled(screen, 0.0, hexa(0x05080bd9));
    let r = Rect::from_center_size(screen.center(), Vec2::new(1180.0f32.min(screen.width() - 40.0), 800.0f32.min(screen.height() - 20.0)));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::ACC);
    txt("Controls", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(&p, r.min + Vec2::new(30.0, 24.0), Align2::LEFT_TOP);

    // The key being pressed for the waiting action.
    if let Some(i) = st.wait {
        let ev = ctx.input_mut(|inp| {
            let found = inp.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } => Some(Ok((*key, *modifiers))),
                egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => Some(Err(())),
                _ => None,
            });
            inp.events.retain(|e| !matches!(e, egui::Event::Key { .. }));
            found
        });
        match ev {
            Some(Err(())) => st.note = "Ctrl X, Ctrl C and Ctrl V are kept for the clipboard. Try another key.".into(),
            Some(Ok((Key::Escape, _))) => {
                st.wait = None;
                st.note.clear();
            }
            Some(Ok((Key::Backspace | Key::Delete, _))) => {
                keys.0[i] = None;
                save(keys);
                st.wait = None;
                st.note = format!("{} has no key now.", DEFS[i].label);
            }
            Some(Ok((key, m))) => {
                // Held keys and groups are used with modifiers of their own.
                let bare = matches!(DEFS[i].act, A::Group(_) | A::PanLeft | A::PanRight | A::PanUp | A::PanDown | A::RotateLeft | A::RotateRight);
                let to = Chord { key: plain(key), ctrl: (m.ctrl || m.command) && !bare, alt: m.alt && !bare, shift: m.shift && !bare };
                st.wait = None;
                put(&mut st, &mut keys, i, to);
            }
            None => {}
        }
    } else if st.clash.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        st.clash = None;
    }

    // One line of instructions, or what just happened.
    let (line, col) = if let Some(i) = st.wait {
        let extra = if st.note.is_empty() { String::new() } else { format!("  {}", st.note) };
        (format!("Press a key for \"{}\". Esc cancels, Backspace leaves it without a key.{extra}", DEFS[i].label), theme::GOLD)
    } else if !st.note.is_empty() {
        (st.note.clone(), theme::GOLD)
    } else {
        ("Click a key to change it. Ctrl and a group's key sets the group, Shift adds to it. Esc always cancels or opens the menu.".to_owned(), theme::DIM)
    };
    txt(&line, font(W::Regular, 12.5), col).width(r.width() - 60.0).rows(2).paint(&p, pos2(r.left() + 30.0, r.top() + 60.0), Align2::LEFT_TOP);

    let body = Rect::from_min_max(pos2(r.left() + 30.0, r.top() + 92.0), pos2(r.right() - 20.0, r.bottom() - 24.0 - 48.0 - 14.0));
    let live = st.clash.is_none();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    egui::ScrollArea::vertical().id_salt("controls").auto_shrink([false, false]).show(&mut child, |ui| {
        let gap = 26.0;
        let cols = if body.width() > 900.0 { 3 } else { 2 };
        let cw = (body.width() - 14.0 - gap * (cols as f32 - 1.0)) / cols as f32;
        const ROW: f32 = 27.0;
        const HEAD: f32 = 30.0;
        let tall = |n: usize| HEAD + n as f32 * ROW + 10.0;
        // Whole sections go down one column, then the next.
        let total: f32 = SECTIONS.iter().map(|s| tall(s.1)).sum();
        let origin = ui.cursor().min;
        let mut hs = vec![0.0f32; cols];
        let mut col = 0;
        let mut first = 0;
        let fill_to = total / cols as f32;
        for (title, n) in SECTIONS {
            if hs[col] > 0.0 && hs[col] + tall(n) * 0.6 > fill_to && col + 1 < cols {
                col += 1;
            }
            // The short last section goes wherever there is most room.
            if first + n == N {
                col = (0..cols).min_by(|a, b| hs[*a].total_cmp(&hs[*b])).unwrap_or(col);
            }
            let x = origin.x + col as f32 * (cw + gap);
            let y = origin.y + hs[col];
            let p = ui.painter().clone();
            txt(title, font(W::Bold, 12.0), theme::ACC).spaced(0.12).upper().paint(&p, pos2(x, y + 8.0), Align2::LEFT_TOP);
            for (row, i) in (first..first + n).enumerate() {
                let rr = Rect::from_min_size(pos2(x, y + HEAD + row as f32 * ROW), Vec2::new(cw, ROW - 3.0));
                one(ui, &p, rr, i, &mut keys, &mut st, live);
            }
            first += n;
            hs[col] += tall(n);
        }
        let h = hs.iter().copied().fold(0.0, f32::max);
        ui.allocate_space(Vec2::new(body.width() - 14.0, h));
    });

    let by = r.bottom() - 24.0 - 48.0;
    let back = theme::big_button(ui, Rect::from_min_size(pos2(r.center().x - 150.0, by), Vec2::new(300.0, 48.0)), "Back", true);
    let all = Rect::from_min_size(pos2(r.right() - 30.0 - 190.0, by + 8.0), Vec2::new(190.0, 32.0));
    if live && small(ui, all, if st.sure { "Click again to reset" } else { "Reset every key" }, st.sure, "keys-reset-all") {
        if st.sure {
            keys = Keys::default();
            save(keys);
            st.note = "Every key is back to its default.".into();
        }
        st.sure = !st.sure;
        st.wait = None;
    }

    if let Some(cl) = st.clash {
        // Only the question takes clicks until it is answered.
        ui.interact(screen, ui.scope_id().with("keys-block"), Sense::click_and_drag());
        p.rect_filled(screen, 0.0, hexa(0x00000099));
        let b = Rect::from_center_size(screen.center(), Vec2::new(520.0, 190.0));
        p.rect_filled(b, 0.0, theme::PAN);
        theme::ring(&p, b, 0.0, 1.0, theme::GOLD);
        let held = DEFS[cl.with].label;
        txt(&format!("{} is taken", cl.to.text()), font(W::Bold, 18.0), theme::TX).paint(&p, b.min + Vec2::new(24.0, 22.0), Align2::LEFT_TOP);
        let gets = keys.0[cl.act].map_or_else(|| "left without a key".to_owned(), |c| format!("given {}", c.text()));
        txt(&format!("It is the key for \"{held}\". Swap, and \"{}\" gets it while \"{held}\" is {gets}.", DEFS[cl.act].label), font(W::Regular, 13.0), theme::DIM)
            .width(b.width() - 48.0)
            .rows(3)
            .paint(&p, b.min + Vec2::new(24.0, 54.0), Align2::LEFT_TOP);
        let bw = Vec2::new(150.0, 36.0);
        if small(ui, Rect::from_min_size(pos2(b.right() - 24.0 - bw.x, b.bottom() - 22.0 - bw.y), bw), "Swap", true, "keys-swap") {
            keys.0[cl.with] = keys.0[cl.act];
            keys.0[cl.act] = Some(cl.to);
            // The old key can upset a third action (a group's Ctrl, say).
            if let Some(c) = keys.0[cl.with].filter(|c| keys.clash(cl.with, *c).is_some()) {
                keys.0[cl.with] = None;
                st.note = format!("\"{held}\" has no key now: {} is in use.", c.text());
            } else {
                st.note = format!("\"{}\" is now {}.", DEFS[cl.act].label, cl.to.text());
            }
            save(keys);
            st.clash = None;
        }
        if small(ui, Rect::from_min_size(pos2(b.right() - 24.0 - bw.x * 2.0 - 12.0, b.bottom() - 22.0 - bw.y), bw), "Cancel", false, "keys-cancel") {
            st.clash = None;
        }
    }
    let esc = live && ctx.input(|i| i.key_pressed(Key::Escape));
    let leave = (back && live) || esc;
    ctx.data_mut(|d| {
        if leave {
            d.remove::<Page>(page_id());
        } else {
            d.insert_temp(page_id(), st);
        }
    });
    leave
}

/// Put action `i` on `to`, or ask first when something else has it.
fn put(st: &mut Page, keys: &mut Keys, i: usize, to: Chord) {
    st.note.clear();
    if let Some(with) = keys.clash(i, to) {
        st.clash = Some(Clash { act: i, to, with });
    } else {
        keys.0[i] = Some(to);
        save(*keys);
        st.note = format!("\"{}\" is now {}.", DEFS[i].label, to.text());
    }
}

fn one(ui: &mut egui::Ui, p: &egui::Painter, r: Rect, i: usize, keys: &mut Keys, st: &mut Page, live: bool) {
    let def = &DEFS[i];
    let changed = keys.0[i] != def.def;
    let bad = keys.0[i].is_some_and(|c| keys.clash(i, c).is_some());
    let waiting = st.wait == Some(i);
    let cap = Rect::from_min_max(pos2(r.right() - 26.0 - 96.0, r.top()), pos2(r.right() - 26.0, r.bottom()));
    let resp = ui.interact(cap, ui.scope_id().with(("bind", i)), if live { Sense::click() } else { Sense::hover() });
    p.line_segment([r.left_bottom() + Vec2::new(0.0, 1.5), pos2(cap.left() - 8.0, r.bottom() + 1.5)], Stroke::new(1.0, theme::alpha(theme::LINE, 0.5)));
    txt(def.label, font(W::Regular, 13.0), theme::TX).paint(p, pos2(r.left(), r.center().y), Align2::LEFT_CENTER);
    p.rect_filled(cap, 3.0, if waiting { hex(0x4a3c14) } else if resp.hovered() { hex(0x22303d) } else { hex(0x05080b) });
    let edge = if waiting { theme::GOLD } else if bad { theme::bad() } else if resp.hovered() { theme::ACC } else { theme::LINE };
    theme::ring(p, cap, 3.0, 1.0, edge);
    let (t, c) = match keys.0[i] {
        _ if waiting => ("Press a key".to_owned(), theme::GOLD),
        Some(c) if bad => (format!("! {}", c.text()), theme::bad()),
        Some(c) => (c.text(), if changed { theme::GOLD } else { Color32::WHITE }),
        None => ("None".to_owned(), theme::DIM),
    };
    txt(&t, font(W::Mono, 11.5), c).paint(p, cap.center(), Align2::CENTER_CENTER);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        st.note.clear();
        st.sure = false;
        st.wait = if waiting { None } else { Some(i) };
    }
    if changed {
        let rr = Rect::from_min_size(pos2(r.right() - 22.0, r.top()), Vec2::splat(r.height()));
        let resp = ui.interact(rr, ui.scope_id().with(("bind-reset", i)), if live { Sense::click() } else { Sense::hover() });
        txt("↺", font(W::Bold, 15.0), if resp.hovered() { theme::TX } else { theme::DIM }).paint(p, rr.center(), Align2::CENTER_CENTER);
        let resp = resp.on_hover_text(format!("Back to {}", def.def.map_or("no key".into(), Chord::text)));
        if resp.clicked() {
            st.wait = None;
            match def.def {
                Some(c) => put(st, keys, i, c),
                None => {
                    keys.0[i] = None;
                    save(*keys);
                }
            }
        }
    }
}
