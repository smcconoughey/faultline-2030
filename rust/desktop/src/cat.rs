//! Catalog lookups the HUD needs: names, descriptions, costs and pictures,
//! read from the same `catalog.json` the simulation uses.

use eframe::egui::Color32;
use faultline_core::{Entity, EntityKind, Faction, Game, GameCatalog};
use serde_json::Value;

/// The machines only general `id` commands, best known first. One with a force
/// of his own shows the four he fields most.
pub fn only(id: &str) -> Vec<&'static Value> {
    let listed: Vec<_> = general(id).into_iter().flat_map(|g| g["only"].as_array()).flatten().filter_map(|v| cat().unit(v.as_str()?)).collect();
    if !listed.is_empty() {
        return listed;
    }
    let mut own: Vec<(f64, &Value)> = cat().raw()["forces"][id]["armyW"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(u, w)| Some((w.as_f64()?, cat().unit(u)?)))
        .filter(|(_, u)| s(u, "gen") == id && u["w"].is_object())
        .collect();
    own.sort_by(|a, b| b.0.total_cmp(&a.0));
    own.truncate(4);
    own.into_iter().map(|o| o.1).collect()
}

/// What only general `g` can do: its name and what it does.
pub fn edge(g: &Value) -> Option<(&str, &str)> {
    let e = &g["edge"];
    Some((s(e, "name"), s(e, "desc"))).filter(|(n, _)| !n.is_empty())
}

/// What a building does for `me`, his general's own use of it first.
pub fn bld_desc(g: &Game, me: usize, d: &Value) -> String {
    let x = g.players.get(me).and_then(|p| cat().general(&p.general)).map_or(&Value::Null, |q| &q["exports"]);
    let says = if x["from"].is_string() && x["from"] == d["role"] { s(x, "says") } else { "" };
    format!("{says} {}", s(d, "desc")).trim().to_owned()
}

/// What general `g` goes without, in one line.
pub fn gap_line(g: &Value) -> Option<String> {
    Some(s(g, "lacks")).filter(|l| !l.is_empty()).map(|l| format!("Goes without {l}."))
}

pub fn cat() -> &'static GameCatalog {
    GameCatalog::embedded()
}
pub fn faction(f: Faction) -> &'static Value {
    cat().faction(f.key()).expect("faction in catalog")
}
pub fn faction_name(f: Faction) -> &'static str {
    faction(f)["name"].as_str().unwrap_or("")
}
/// What a faction calls a building role ("Motor Pool" for factory).
pub fn role_name(f: Faction, role: &str) -> String {
    faction(f)["names"][role].as_str().unwrap_or(role).to_owned()
}
/// The same under a general who brings their own roster and names.
pub fn role_name_for(game: &Game, owner: usize, role: &str) -> String {
    match game.force(owner)["names"][role].as_str() {
        Some(n) => n.to_owned(),
        None => role_name(game.players[owner].faction, role),
    }
}
/// A faction's entry as `general` plays it.
pub fn force_of(f: Faction, general: Option<&str>) -> &'static Value {
    cat().force(f.key(), general.unwrap_or("")).unwrap_or_else(|| faction(f))
}
pub fn general(id: &str) -> Option<&'static Value> {
    cat().general(id)
}
pub fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
/// Sandbags, wire, mines and tank traps: laid by the dozen, no news to anyone.
pub fn earthwork(d: &Value) -> bool {
    !d["field"].is_null() || !d["mine"].is_null() || d["role"] == "traps"
}
/// A building there to defend.
pub fn guard(d: &Value) -> bool {
    let role = s(d, "role");
    d["w"].is_object() || matches!(role, "bunker" | "tower" | "pillbox") || role.starts_with("fb_")
}
/// Half-width and half-depth of a building on the ground.
pub fn halves(d: &Value) -> (f32, f32) {
    let w = n(d, "size") as f32;
    (w, d["deep"].as_f64().map_or(w, |v| v as f32))
}

pub fn n(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or(0.0)
}
/// The six that fight: the faction lists, random picks and AI seats.
pub const PLAYABLE: [Faction; 6] = Faction::PLAYABLE;

/// The one sentence the game is built around. It opens the title screen,
/// the README, the store copy and every match briefing.
pub const PITCH: &str = "Faultline 2030 is the RTS where you win by seeing first, striking at range, and holding the ground.";

/// A nation's answer to `PITCH` ("See first. ... You win by marking.").
pub fn answer(f: Faction) -> &'static str {
    s(faction(f), "answer")
}

static FRANCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// France is a hidden joke, not an army: it stays off the faction lists
/// until someone types its name on a menu screen (`menu::secret_typing`).
pub fn france_found() -> bool {
    FRANCE.load(std::sync::atomic::Ordering::Relaxed)
}
pub fn find_france() {
    FRANCE.store(true, std::sync::atomic::Ordering::Relaxed);
}
/// The factions a picker lists: the six nations, then France once found
/// (or when `current` already is France, so a guest's pick still shows).
pub fn pickable(current: Option<Faction>) -> Vec<Faction> {
    let mut v = PLAYABLE.to_vec();
    if france_found() || current == Some(Faction::France) {
        v.push(Faction::France);
    }
    v
}

/// Player colours (`COLORS` in data.js).
pub fn colors() -> Vec<(String, Color32)> {
    if let Some(p) = crate::theme::palette() {
        return p.iter().map(|(n, c)| ((*n).to_owned(), crate::theme::hex(*c))).collect();
    }
    cat().raw()["constants"]["COLORS"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|c| {
                    (
                        s(c, "name").to_owned(),
                        crate::theme::hex(c["hex"].as_u64().unwrap_or(0x888888) as u32),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Unit or building definition of an entity.
pub fn def_of(e: &Entity) -> Option<&'static Value> {
    let id = e.catalog_id.as_deref()?;
    match e.kind {
        EntityKind::Building => cat().building(id),
        _ => cat().unit(id),
    }
}
pub fn role_of(e: &Entity) -> &'static str {
    def_of(e).map_or("", |d| s(d, "role"))
}
/// Building definition for a role, taking a researched power-plant upgrade
/// into account (`bldFor` in data.js).
pub fn bld_for(game: &Game, owner: usize, role: &str) -> Option<&'static Value> {
    let f = game.players.get(owner)?.faction;
    let force = game.force(owner);
    let base = cat().force_building(force, role);
    if role == "power" && force["bld"]["power"].is_null() {
        if let Some(up) = cat().building(&format!("{}_power2", f.key())) {
            if game.players[owner].upgrades.contains(s(up, "needUp")) {
                return Some(up);
            }
        }
    }
    base
}
/// Picture id: units by id, buildings `b_<role>`, powers `p_<id>`.
pub fn pic_id(def: &Value) -> String {
    match s(def, "kind") {
        "bld" => {
            // Each faction's port has its own photo.
            let own = format!("b_{}_{}", s(def, "role"), s(def, "f"));
            let has = |id: &str| crate::art::embedded::ART.iter().any(|(n, _)| *n == id);
            if has(s(def, "id")) {
                s(def, "id").to_owned()
            } else if has(&own) {
                own
            } else {
                format!("b_{}", s(def, "role"))
            }
        }
        "unit" => {
            // The same machine in several armies has one picture.
            let has = |id: &str| crate::art::embedded::ART.iter().any(|(n, _)| *n == id);
            let (id, model) = (s(def, "id"), s(&def["mo"], "type"));
            if has(id) || !has(model) { id.to_owned() } else { model.to_owned() }
        }
        _ => format!("p_{}", s(def, "id")),
    }
}
pub fn power(id: &str) -> Option<&'static Value> {
    cat().power(id)
}
/// The same as `general` has it (`calls` in the catalog).
pub fn power_of(general: &str, id: &str) -> Option<&'static Value> {
    Some(&cat().raw()["calls"][general][id]).filter(|p| p.is_object()).or_else(|| power(id))
}
pub fn upgrade(id: &str) -> Option<&'static Value> {
    cat().upgrade(id)
}
/// The upgrades a faction can buy.
pub fn upgrades(f: Faction) -> Vec<&'static Value> {
    cat().raw()["upgrades"][f.key()]
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}
pub fn difficulty_names() -> [(&'static str, &'static str); 4] {
    [("easy", "Easy"), ("medium", "Medium"), ("hard", "Hard"), ("brutal", "Brutal")]
}
pub fn maps() -> Vec<&'static Value> {
    cat().raw()["maps"].as_array().map(|a| a.iter().collect()).unwrap_or_default()
}
/// The maps a picker offers: first versions that only the campaign still
/// plays on are left out.
pub fn open_maps() -> Vec<&'static Value> {
    maps().into_iter().filter(|m| m["old"] != true).collect()
}
pub fn map(id: &str) -> Option<&'static Value> {
    cat().map(id)
}
pub fn biome(id: &str) -> Option<&'static Value> {
    cat().biome(id)
}
/// Weapon type names (`WT` in ui.js).
pub fn weapon_type(t: &str) -> &'static str {
    match t {
        "laser" => "Laser",
        "thermo" => "Thermobaric",
        "emp" => "EMP",
        "charge" => "Demolition",
        "bullet" => "Small arms",
        "autocannon" => "Autocannon",
        "cannon" => "Tank gun",
        "missile" => "Guided missile",
        "sam" => "Anti-air missile",
        "arty" => "Artillery",
        "rocket" => "Rockets",
        "bomb" => "Bombs",
        "kamikaze" => "Warhead",
        "microwave" => "Microwave",
        _ => "Weapon",
    }
}
/// `statLine` in ui.js: HP, weapon, range, speed, cargo, power.
pub fn stat_line(d: &Value) -> String {
    let mut p = vec![format!("HP {}", n(d, "hp"))];
    let w = &d["w"];
    if w.is_object() {
        let burst = w["burst"].as_f64().map_or(String::new(), |b| format!("×{b}"));
        p.push(format!("{} {}{}", weapon_type(s(w, "type")), n(w, "dmg"), burst));
        p.push(format!("Range {}", n(w, "range")));
        if n(w, "hill") > 0.0 {
            p.push(format!("Dead ground {}", n(w, "minRange")));
        }
    }
    if n(&d["w2"], "hard") > 0.0 {
        p.push(format!("{} {}", if s(&d["w2"], "type") == "rocket" { "Rockets" } else { "Heavy missile" }, n(&d["w2"], "dmg")));
    }
    if n(d, "speed") > 0.0 {
        p.push(format!("Speed {}", n(d, "speed")));
    }
    if n(d, "cap") > 0.0 {
        p.push(format!("Carries ${}", n(d, "cap")));
    }
    // Transports, rider vehicles, garrisons and tunnels.
    if let Some(seats) = ["carry", "ride", "gar", "net"].iter().map(|k| n(d, k)).find(|v| *v > 0.0) {
        let doors = n(d, "doors");
        p.push(if doors > 0.0 { format!("Seats {seats}, {doors} shoot in flight") } else { format!("Seats {seats}") });
    }
    let pw = n(d, "power");
    if pw > 0.0 {
        p.push(format!("Power +{pw}"));
    } else if pw < 0.0 {
        p.push(format!("Power {pw}"));
    }
    p.extend(crate::sense::says(s(d, "f"), s(d, "id")));
    p.join(" · ")
}
/// "Requires Barracks or Motor Pool"
pub fn req_text(g: &Game, owner: usize, req: &Value) -> String {
    let roles: Vec<String> = match req {
        Value::String(r) => vec![role_name_for(g, owner, r)],
        Value::Array(a) => a.iter().filter_map(Value::as_str).map(|r| role_name_for(g, owner, r)).collect(),
        _ => vec![],
    };
    format!("Requires {}", roles.join(" or "))
}
