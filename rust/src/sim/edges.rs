//! What a general can do that nobody else in the game can: `GENERALS.<g>.edge`
//! in data.js, one per general. The ones on the power bar are powers like any
//! other (`edge.power`); the rest live in the files below.
//!
//! Only skirmish armies have it (`Game::lean`), not the campaign's.

use super::*;

pub mod air;
pub mod armor;
pub mod eyes;
pub mod fires;
pub mod irregular;

/// What a unit's share in its general's ability is up to. Every ability reads
/// the fields its own way; most units never have one.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Edge {
    /// Switched on (dug in, on call).
    #[serde(default)]
    pub on: bool,
    /// On a Thunder Run (`armor.rs`), over at `until`.
    #[serde(default)]
    pub rush: bool,
    /// Busy with it until this tick.
    #[serde(default)]
    pub until: u64,
    /// Ready again, or next due, at this tick.
    #[serde(default)]
    pub ready: u64,
    /// How often it has done it.
    #[serde(default)]
    pub n: u32,
    #[serde(default)]
    pub target: Option<EntityId>,
    #[serde(default)]
    pub at: Option<(i32, i32)>,
    /// A gun digging in.
    #[serde(default)]
    pub pit: fires::Pit,
    /// Only looks like a launcher.
    #[serde(default)]
    pub dummy: bool,
}

/// The same for the whole match.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Edges {
    #[serde(default)]
    pub air: air::State,
    #[serde(default)]
    pub armor: armor::State,
    #[serde(default)]
    pub fires: fires::State,
    #[serde(default)]
    pub irregular: irregular::State,
}

/// The button of an ability that is ordered unit by unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// Who would do it.
    pub ids: Vec<EntityId>,
    /// "On", "Off", "12 s", how many are ready.
    pub state: String,
    pub on: bool,
    /// Why not now; empty if it can be pressed.
    pub why: &'static str,
    /// It wants a click on the map or on an enemy.
    pub aim: bool,
}

impl Game {
    /// The ability of `owner`'s general.
    pub fn edge(&self, owner: usize) -> Option<&'static serde_json::Value> {
        let p = self.players.get(owner)?;
        let g = crate::data::GameCatalog::embedded().general(&p.general)?;
        Some(g.look("edge")).filter(|e| e.is_object() && self.lean(owner))
    }

    /// The same, if it is the one called `id`.
    pub fn edge_is(&self, owner: usize, id: &str) -> Option<&'static serde_json::Value> {
        self.edge(owner).filter(|e| e.look("id") == id)
    }

    /// Before anybody moves or fires.
    pub(super) fn update_edges(&mut self) {
        self.edges_armor();
        self.edges_air();
        self.edges_fires();
        self.edges_irregular();
        self.edges_eyes();
    }

    /// `Command::Edge`: the units' own ability, at a place, against a target, or switched on and off.
    pub(super) fn order_edge(
        &mut self,
        owner: usize,
        ids: &[EntityId],
        at: Option<(i32, i32)>,
        target: Option<EntityId>,
        on: bool,
    ) -> Result<(), GameError> {
        let id = self.edge(owner).and_then(|e| e["id"].as_str()).ok_or(GameError::InvalidCommand)?;
        let mut ids: Vec<EntityId> =
            ids.iter().copied().filter(|i| self.entities.get(i).is_some_and(|e| e.owner == owner && e.hp > 0)).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() || at.is_some_and(|(x, z)| !self.in_bounds(x, z)) {
            return Err(GameError::InvalidCommand);
        }
        match id {
            "bomb" => self.blow_up(owner, &ids),
            "eyes" => self.eyes_on(owner, &ids, target),
            "dig" => self.dig_out(owner, &ids),
            "dugin" => self.burrow(owner, &ids, on),
            "cabrank" => self.cab_rank(owner, &ids, on),
            _ => Err(GameError::InvalidCommand),
        }
    }

    /// The button for a selection, if any of it has an ability to order.
    pub fn edge_button(&self, owner: usize, ids: &[EntityId]) -> Option<Button> {
        match self.edge(owner)?["id"].as_str()? {
            "bomb" => self.bomb_button(owner, ids),
            "eyes" => self.eyes_button(owner, ids),
            "dig" => self.dig_button(owner, ids),
            "dugin" => self.dugin_button(owner, ids),
            "cabrank" => self.cab_button(owner, ids),
            _ => None,
        }
    }
}

/// The unit's share in the ability, made on first use.
pub(super) fn share(e: &mut Entity) -> &mut Edge {
    e.tac.edge.get_or_insert_default()
}
