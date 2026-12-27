//! What each general's bot spends its army money on (Hard and Brutal), so an
//! air general flies and a gunner shells: a share for every class of unit, in
//! the first minutes and after them. Gen. Hegseth has no row, his robots buy
//! as they always have.

use crate::data::Look;
use super::ai::{tagged, truthy, BotMemory, Seen};
use super::Game;
use serde_json::Value;

pub(super) const CLASSES: usize = 9;
const PLANE: usize = 0;
const HELI: usize = 1;
const DRONE: usize = 2;
const TANK: usize = 3;
const IFV: usize = 4;
const ARTY: usize = 5;
const AA: usize = 6;
const INF: usize = 7;
const LIGHT: usize = 8;

pub(super) struct Playbook {
    general: &'static str,
    /// Percent of the army's money by class: up to minute four, and from
    /// minute six on.
    open: [u8; CLASSES],
    later: [u8; CLASSES],
    /// What he is known for, besides the units nobody else has. Everything
    /// else stays under a quarter of the army.
    sig: &'static [&'static str],
}

const fn row(general: &'static str, open: [u8; CLASSES], later: [u8; CLASSES], sig: &'static [&'static str]) -> Playbook {
    Playbook { general, open, later, sig }
}

// Planes, helicopters, drones, tanks, IFVs, artillery, air defence, infantry, other vehicles.
const BOOKS: [Playbook; 18] = [
    row("c_air", [0, 20, 0, 0, 30, 0, 5, 33, 12], [44, 16, 0, 0, 11, 8, 6, 12, 3], &["c_apache"]),
    row("c_armor", [0, 0, 0, 38, 27, 0, 5, 30, 0], [0, 6, 0, 48, 20, 8, 6, 12, 0], &["c_abrams"]),
    row("c_ops", [0, 4, 0, 0, 0, 0, 2, 68, 26], [2, 14, 0, 0, 10, 18, 4, 45, 7], &["c_javelin"]),
    row("m_tank", [0, 0, 0, 45, 20, 0, 5, 30, 0], [0, 12, 0, 46, 14, 8, 8, 12, 0], &["m_t90"]),
    row("m_arty", [0, 0, 10, 20, 20, 15, 5, 30, 0], [0, 0, 8, 10, 10, 48, 6, 18, 0], &["m_msta"]),
    row("m_air", [0, 35, 0, 0, 20, 0, 5, 35, 5], [8, 46, 0, 0, 10, 10, 6, 16, 4], &["m_hind"]),
    row("a_swarm", [0, 0, 30, 10, 0, 5, 5, 45, 5], [0, 0, 50, 10, 0, 4, 6, 26, 4], &["a_fpv"]),
    row("a_demo", [0, 0, 0, 20, 0, 15, 5, 38, 22], [0, 0, 8, 8, 0, 42, 6, 16, 20], &["a_scud", "a_grad"]),
    row("a_ghost", [0, 0, 0, 0, 0, 0, 5, 45, 50], [0, 0, 0, 0, 0, 14, 6, 30, 50], &["a_saboteur", "a_technical"]),
    row("b_armour", [0, 0, 0, 30, 35, 0, 5, 30, 0], [0, 6, 0, 36, 24, 14, 6, 14, 0], &["b_challenger"]),
    row("b_air", [0, 20, 0, 0, 30, 0, 5, 45, 0], [36, 16, 8, 0, 12, 8, 6, 14, 0], &["b_typhoon", "b_wildcat"]),
    row("b_sf", [0, 0, 0, 0, 0, 0, 5, 50, 45], [0, 26, 0, 0, 0, 22, 4, 22, 26], &["b_wildcat", "b_archer", "b_apache"]),
    row("r_tank", [0, 0, 0, 45, 20, 0, 5, 30, 0], [0, 6, 6, 50, 12, 6, 6, 14, 0], &["r_t90m"]),
    row("r_arty", [0, 0, 0, 18, 36, 15, 5, 26, 0], [0, 0, 2, 6, 24, 44, 6, 18, 0], &["r_msta", "r_kornet"]),
    row("r_vdv", [0, 5, 10, 0, 25, 0, 5, 45, 10], [4, 16, 8, 8, 30, 0, 6, 24, 4], &["r_bmd4", "r_ka52"]),
    row("k_arty", [0, 0, 5, 15, 20, 20, 5, 35, 0], [10, 0, 8, 8, 8, 42, 6, 18, 0], &["k_koksan"]),
    row("k_storm", [0, 10, 15, 10, 10, 0, 5, 50, 0], [6, 20, 10, 10, 6, 2, 6, 40, 0], &[]),
    row("k_missile", [0, 0, 5, 30, 20, 0, 5, 30, 10], [6, 0, 8, 14, 8, 42, 6, 10, 6], &["k_chonma"]),
];

pub(super) fn of(general: &str) -> Option<&'static Playbook> {
    BOOKS.iter().find(|b| b.general == general)
}

impl Playbook {
    /// Fights from the air first of all.
    pub(super) fn flies(&self) -> bool {
        self.wings() >= 35
    }
    /// Percent of his money in planes and helicopters.
    pub(super) fn wings(&self) -> u8 {
        self.later[PLANE] + self.later[HELI]
    }
    /// No tanks and mostly men: they do on foot what others do with vehicles.
    pub(super) fn on_foot(&self) -> bool {
        self.later[TANK] == 0 && self.later[INF] >= 35
    }
    /// Guns and rockets first of all.
    pub(super) fn shells(&self) -> bool {
        self.later[ARTY] >= 40
    }
    /// Few guns or dear ones, and little to put in front of them: when enemies
    /// come near home these fire from well behind the others.
    pub(super) fn guns_back(&self) -> bool {
        matches!(self.general, "r_arty" | "b_sf" | "c_ops")
    }
    /// Too weak to fight for the supplies in the middle: goes on to those on
    /// the own side when the first run out.
    pub(super) fn moves_on(&self) -> bool {
        matches!(self.general, "r_arty" | "b_sf" | "c_ops")
    }
    /// Has the upper hand early or never: when well ahead, goes with all there
    /// is and does not wait for the end of the match.
    pub(super) fn presses(&self) -> bool {
        self.general == "b_sf"
    }
    pub(super) fn signature(&self, def: &Value) -> bool {
        def["gen"] == self.general || def["id"].as_str().is_some_and(|id| self.sig.contains(&id))
    }
}

/// A unit every general of the nation has.
fn common(def: &Value) -> bool {
    let id = &def["id"];
    def["gen"].is_null()
        && crate::data::GameCatalog::embedded().raw()["generals"].as_object().into_iter().flat_map(|g| g.values()).filter(|g| g["f"] == def["f"]).all(|g| !g["without"].as_array().is_some_and(|w| w.contains(id)))
}

pub(super) fn class_of(def: &'static Value) -> usize {
    if truthy(def.look("fly")) {
        return if truthy(def.look("jet")) {
            PLANE
        } else if tagged(def, "heli") {
            HELI
        } else if tagged(def, "drone") {
            DRONE
        } else {
            PLANE
        };
    }
    if def.look("hive").is_object() {
        return DRONE;
    }
    [("arty", ARTY), ("tank", TANK), ("ifv", IFV), ("aa", AA), ("inf", INF), ("drone", DRONE)]
        .into_iter()
        .find(|(tag, _)| tagged(def, tag))
        .map_or(LIGHT, |(_, class)| class)
}

/// A unit one of the bot's works could train now.
pub(super) struct Offer {
    pub def: &'static Value,
    /// Its place in the general's liking, less for each one there is.
    pub liking: f64,
    pub cost: i32,
    /// The works has room in its queue.
    pub free: bool,
}

/// Bought whatever is being saved for, so that nobody stands without an army:
/// so many of each class.
const FLOOR: [usize; CLASSES] = [0, 0, 0, 2, 2, 0, 2, 6, 2];

/// How the army's money is spread, how it should be, and what is saved for.
pub(super) struct Plan {
    have: [f64; CLASSES],
    want: [f64; CLASSES],
    /// How many of each class there are.
    count: [usize; CLASSES],
    /// The class furthest under its share, and what to keep for it.
    wish: Option<(usize, i32)>,
    /// What the army and the queues are worth.
    pub worth: f64,
    /// More money than it can spend, and nearly all the army it may have: then
    /// only the mix counts.
    flush: bool,
    full: bool,
    /// In the opening everybody may lean on the nation's basics.
    early: bool,
}

impl Plan {
    /// Bought more eagerly the further a class is under its share.
    pub(super) fn pull(&self, class: usize) -> f64 {
        ((self.want[class] + 0.01) / (self.have[class] + 0.01)).clamp(0.2, 4.0)
    }
    fn gap(&self, class: usize) -> f64 {
        self.want[class] - self.have[class]
    }
    pub(super) fn wished(&self, class: usize) -> bool {
        self.wish.is_some_and(|w| w.0 == class)
    }
    /// Whether there is enough of one kind, by what lives and by what was
    /// bought lately: a quarter of the army, or 8% for what every general of
    /// the nation has. What he is known for has no limit.
    pub(super) fn crowded(&self, a: &BotMemory, book: &Playbook, def: &'static Value, n: usize) -> bool {
        let class = class_of(def);
        if book.signature(def) || def["mat"].is_string() {
            return false;
        }
        let cost = def["cost"].as_f64().unwrap_or(0.0);
        // Everybody he has shoots at aircraft anyway: one or two launchers, and
        // more only for what is really up there.
        if class == AA && book.on_foot() {
            let enough = 1.5 + a.seen_army[3] / 1_500.0;
            let lately = def["id"].as_str().and_then(|id| a.bought.get(id)).copied().unwrap_or(0.0);
            return n as f64 >= enough || lately > enough * cost * 0.6;
        }
        let basic = common(def) || class == INF && cost < 250.0;
        let most = if self.early || class == AA || !basic { 0.25 } else if a.men_short && class == INF { 0.12 } else { 0.08 };
        // With money to burn and few to command, more of anything will do.
        let most = if self.flush && !self.full { most * 2.5 } else { most };
        let bought = def["id"].as_str().and_then(|id| a.bought.get(id)).copied().unwrap_or(0.0);
        n >= 2 && (n + 1) as f64 * cost > self.worth.max(6_000.0) * most || bought + cost > a.bought.values().sum::<f64>().max(6_000.0) * most
    }
    pub(super) fn few_men(&self) -> bool {
        self.count[INF] < 10
    }
    /// What has to stay in the bank after buying one of this class. While what
    /// he fights with is well short of its share, the rest stops at a floor,
    /// a lower one once there is some sort of army.
    pub(super) fn leave(&self, class: usize, hot: bool) -> i32 {
        let floor = FLOOR[class] / if self.worth < if hot { 6_000.0 } else { 3_500.0 } { 1 } else { 2 };
        let few = self.count[class] < floor;
        let saved = match self.wish {
            Some((c, cost)) if c != class && self.gap(class) < self.gap(c) * 0.6 && !few => cost,
            _ => 0,
        };
        let (have, want) = (self.have[class], self.want[class]);
        let over = if few {
            0
        } else if have > want * 1.3 + 0.03 && self.full {
            i32::MAX / 4
        } else if have > want * 1.7 + 0.06 {
            6_000
        } else if have > want * 1.3 + 0.03 {
            1_500
        } else {
            0
        };
        saved.max(over)
    }
}

fn share(v: f64, all: f64) -> f64 {
    if all > 0.0 {
        v / all
    } else {
        0.0
    }
}

impl Game {
    /// `flush`: more money than it can spend. `full`: and nearly all the army
    /// it may have.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn bot_plan(&self, owner: usize, a: &mut BotMemory, book: &Playbook, units: &[&Seen], buildings: &[&Seen], offers: &[Offer], enemy_air: bool, flush: bool, full: bool, t: f64) -> Plan {
        let catalog = crate::data::GameCatalog::embedded();
        let f = self.force(owner);
        let fights = |d: &Value| d["role"].is_null() && !truthy(&d["naval"]) && !truthy(&d["auto"]);
        let (mut live, mut count) = ([0.0; CLASSES], [0; CLASSES]);
        let queued = buildings.iter().flat_map(|b| b.queue.iter()).filter_map(|id| catalog.unit(id));
        for d in units.iter().map(|u| u.def).chain(queued).filter(|d| fights(d)) {
            live[class_of(d)] += d["cost"].as_f64().unwrap_or(0.0);
            count[class_of(d)] += 1;
        }
        // What lives and what was bought in the last minutes count alike: a
        // class that dies as fast as it is trained must not swallow everything.
        a.bought.values_mut().for_each(|b| *b *= 0.997);
        a.bought.retain(|_, b| *b > 20.0);
        let mut spent = [0.0; CLASSES];
        for (id, b) in &a.bought {
            spent[catalog.unit(id).map_or(LIGHT, class_of)] += b;
        }
        let (worth, bought): (f64, f64) = (live.iter().sum(), spent.iter().sum());
        let have: [f64; CLASSES] = std::array::from_fn(|c| {
            let now = share(live[c], worth);
            if bought > 1_000.0 { (now + share(spent[c], bought)) / 2.0 } else { now }
        });
        let late = ((t - 240.0) / 120.0).clamp(0.0, 1.0);
        let mut ideal: [f64; CLASSES] = std::array::from_fn(|c| (f64::from(book.open[c]) * (1.0 - late) + f64::from(book.later[c]) * late) / 100.0);
        // Air defence for as much as the enemy flies, a fifth at most.
        let seen: f64 = a.seen_army.iter().sum();
        ideal[AA] = if enemy_air { (ideal[AA] + share(a.seen_army[3], seen) * 0.25).min(0.2) } else { ideal[AA] * 0.4 };
        // Riflemen and jeeps are no way to spend a fortune.
        if flush {
            ideal[INF] *= 0.5;
            ideal[LIGHT] *= 0.5;
        }
        // Shares of what can be trained right now.
        let mut want = ideal;
        for (c, w) in want.iter_mut().enumerate() {
            if !offers.iter().any(|o| class_of(o.def) == c) {
                *w = 0.0;
            }
        }
        let all: f64 = want.iter().sum();
        want.iter_mut().for_each(|w| *w = share(*w, all));

        // The works to build next: for the class furthest under its share,
        // if nothing that trains it has room, and the base has some for it.
        let mut order: Vec<usize> = (0..CLASSES).filter(|&c| c != AA && ideal[c] >= 0.12 && ideal[c] - have[c] > 0.05).collect();
        order.sort_by(|&p, &q| (ideal[q] - have[q]).total_cmp(&(ideal[p] - have[p])).then(p.cmp(&q)));
        let lack = order.into_iter().filter(|&c| !offers.iter().any(|o| o.free && class_of(o.def) == c)).find_map(|c| {
            let (role, def) = f["trains"].as_object()?.iter().filter(|(role, _)| !matches!(role.as_str(), "hq" | "navalyard") && !a.no_room.contains_key(*role)).find_map(|(role, ids)| {
                let armed = |d: &&'static Value| class_of(d) == c && (d["w"].is_object() || d["hive"].is_object()) && self.commands(owner, d);
                Some((role, ids.as_array()?.iter().filter_map(|id| catalog.unit(id.as_str()?)).find(armed)?))
            })?;
            let up = buildings.iter().any(|b| b.done && b.role == role);
            Some(match def["req"].as_str() {
                Some(req) if up && !self.requirements_met(owner, def.get("req")) => req,
                _ => role.as_str(),
            })
        });
        match lack {
            Some(role) if a.lack.as_ref().is_some_and(|l| l.0 == role) => {}
            _ => a.lack = lack.map(|role| (role.to_owned(), t)),
        }

        let mut plan = Plan { have, want, count, wish: None, worth, flush, full, early: t < 300.0 };
        if !flush && t > a.save_since && worth > 1_500.0 {
            plan.wish = offers
                .iter()
                .map(|o| (class_of(o.def), o))
                .filter(|(c, _)| plan.gap(*c) > 0.05)
                .max_by(|(c, o), (k, p)| plan.gap(*c).total_cmp(&plan.gap(*k)).then(o.free.cmp(&p.free)).then(o.liking.total_cmp(&p.liking)))
                // Half of it while the works is still busy with the last one.
                .map(|(c, o)| (c, if o.free { o.cost } else { o.cost / 2 }));
        }
        // A minute and a half without one, and the rest gets its turn.
        if plan.wish.is_none() {
            a.save_since = a.save_since.max(t);
        } else if t - a.save_since > 90.0 {
            a.save_since = t + 20.0;
        }
        a.saving = plan.wish.map_or(0, |w| w.1);
        plan
    }
}
