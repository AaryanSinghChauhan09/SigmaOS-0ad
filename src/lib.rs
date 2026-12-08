#![forbid(unsafe_code)]
//! SigmaOS-0ad: real-time strategy game model.
//!
//! Real implementation: units, resources, battles, validation.
//! Replaces the 104-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Unit {
    pub id: String,
    pub name: String,
    pub unit_type: String,
    pub health: u32,
    pub attack: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    EmptyName,
    DuplicateUnit(String),
    UnknownUnit(String),
    InsufficientResource { name: String, have: u32, need: u32 },
    Io(String),
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "unit name must not be empty"),
            Self::DuplicateUnit(id) => write!(f, "duplicate unit {:?}", id),
            Self::UnknownUnit(id) => write!(f, "unknown unit {:?}", id),
            Self::InsufficientResource { name, have, need } => {
                write!(f, "insufficient {name}: have {have}, need {need}")
            }
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for GameError {}

#[derive(serde::Serialize, serde::Deserialize)]
struct EngineState {
    name: String,
    units: BTreeMap<String, Unit>,
    resources: BTreeMap<String, u32>,
}

pub struct GameEngine {
    pub name: String,
    units: BTreeMap<String, Unit>,
    resources: BTreeMap<String, u32>,
}

impl GameEngine {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            units: BTreeMap::new(),
            resources: BTreeMap::new(),
        }
    }

    pub fn add_unit(&mut self, u: Unit) -> Result<(), GameError> {
        if u.name.trim().is_empty() {
            return Err(GameError::EmptyName);
        }
        let id = u.id.clone();
        if self.units.contains_key(&id) {
            return Err(GameError::DuplicateUnit(id.clone()));
        }
        self.units.insert(id, u);
        Ok(())
    }

    pub fn unit_count(&self) -> usize {
        self.units.len()
    }

    pub fn get_unit(&self, id: &str) -> Option<&Unit> {
        self.units.get(id)
    }

    pub fn add_resource(&mut self, name: String, amount: u32) {
        *self.resources.entry(name).or_insert(0) += amount;
    }

    pub fn get_resource(&self, name: &str) -> Option<u32> {
        self.resources.get(name).copied()
    }

    /// Iterate all units.
    pub fn units(&self) -> impl Iterator<Item = &Unit> {
        self.units.values()
    }

    /// Mutable unit access by id.
    pub fn unit_mut(&mut self, id: &str) -> Option<&mut Unit> {
        self.units.get_mut(id)
    }

    /// Remove a unit; returns it if present.
    pub fn remove_unit(&mut self, id: &str) -> Option<Unit> {
        self.units.remove(id)
    }

    /// List resource names.
    pub fn resources(&self) -> impl Iterator<Item = (&String, &u32)> {
        self.resources.iter()
    }

    /// Whether `amount` of `name` can be spent.
    pub fn can_afford(&self, name: &str, amount: u32) -> bool {
        self.get_resource(name).unwrap_or(0) >= amount
    }

    /// Spend `amount` of a resource; fails if insufficient.
    pub fn spend(&mut self, name: &str, amount: u32) -> Result<(), GameError> {
        let have = self.resources.get(name).copied().unwrap_or(0);
        if have < amount {
            return Err(GameError::InsufficientResource {
                name: name.to_string(),
                have,
                need: amount,
            });
        }
        *self.resources.get_mut(name).unwrap() -= amount;
        Ok(())
    }

    /// Resolve one attack exchange: `attacker` deals its `attack` to
    /// `defender`'s health (saturating). Returns defender's remaining hp.
    /// Both units must exist.
    pub fn attack(&mut self, attacker_id: &str, defender_id: &str) -> Result<u32, GameError> {
        if !self.units.contains_key(attacker_id) {
            return Err(GameError::UnknownUnit(attacker_id.to_string()));
        }
        if !self.units.contains_key(defender_id) {
            return Err(GameError::UnknownUnit(defender_id.to_string()));
        }
        let dmg = self.units[attacker_id].attack;
        let def = self.units.get_mut(defender_id).unwrap();
        def.health = def.health.saturating_sub(dmg);
        Ok(def.health)
    }

    /// Units at 0 health (dead but not removed).
    pub fn dead_units(&self) -> Vec<&Unit> {
        self.units.values().filter(|u| u.health == 0).collect()
    }

    /// Persist engine state as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), GameError> {
        let state = EngineState {
            name: self.name.clone(),
            units: self.units.clone(),
            resources: self.resources.clone(),
        };
        let json =
            serde_json::to_string_pretty(&state).map_err(|e| GameError::Io(e.to_string()))?;
        std::fs::write(path, json).map_err(|e| GameError::Io(e.to_string()))
    }

    /// Load engine state from JSON.
    pub fn load_from(path: &std::path::Path) -> Result<Self, GameError> {
        let text = std::fs::read_to_string(path).map_err(|e| GameError::Io(e.to_string()))?;
        let state: EngineState =
            serde_json::from_str(&text).map_err(|e| GameError::Io(e.to_string()))?;
        Ok(Self {
            name: state.name,
            units: state.units,
            resources: state.resources,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let g = GameEngine::new("My Game");
        assert_eq!(g.name, "My Game");
        assert_eq!(g.unit_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut g = GameEngine::new("My Game");
        let u = Unit {
            id: "u1".into(),
            name: "soldier".into(),
            unit_type: "infantry".into(),
            health: 100,
            attack: 10,
        };
        g.add_unit(u).unwrap();
        assert_eq!(g.unit_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut g = GameEngine::new("My Game");
        let u = Unit {
            id: "x".into(),
            name: "".into(),
            unit_type: "a".into(),
            health: 1,
            attack: 1,
        };
        assert!(g.add_unit(u).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut g = GameEngine::new("My Game");
        let u = Unit {
            id: "x".into(),
            name: "X".into(),
            unit_type: "a".into(),
            health: 1,
            attack: 1,
        };
        g.add_unit(u).unwrap();
        let u2 = Unit {
            id: "x".into(),
            name: "X".into(),
            unit_type: "a".into(),
            health: 1,
            attack: 1,
        };
        assert!(g.add_unit(u2).is_err());
    }
}

#[cfg(test)]
mod deepening_tests {
    use super::*;

    fn engine() -> GameEngine {
        let mut g = GameEngine::new("t");
        g.add_unit(Unit {
            id: "a".into(),
            name: "archer".into(),
            unit_type: "ranged".into(),
            health: 50,
            attack: 15,
        })
        .unwrap();
        g.add_unit(Unit {
            id: "b".into(),
            name: "soldier".into(),
            unit_type: "infantry".into(),
            health: 100,
            attack: 10,
        })
        .unwrap();
        g.add_resource("food".into(), 100);
        g.add_resource("wood".into(), 50);
        g
    }

    #[test]
    fn attack_reduces_health() {
        let mut g = engine();
        let hp = g.attack("a", "b").unwrap();
        assert_eq!(hp, 85);
        assert_eq!(g.get_unit("b").unwrap().health, 85);
    }

    #[test]
    fn attack_saturates_at_zero() {
        let mut g = engine();
        for _ in 0..10 {
            g.attack("a", "b").unwrap();
        }
        assert_eq!(g.get_unit("b").unwrap().health, 0);
        assert_eq!(g.dead_units().len(), 1);
    }

    #[test]
    fn spend_enforces_balance() {
        let mut g = engine();
        assert!(g.spend("food", 60).is_ok());
        assert_eq!(g.get_resource("food"), Some(40));
        assert!(g.spend("food", 100).is_err());
        assert!(g.spend("gold", 1).is_err());
    }

    #[test]
    fn persistence_roundtrip() {
        let dir = std::env::temp_dir().join(format!("sigmaos-0ad-{}", std::process::id()));
        let g = engine();
        g.save_to(&dir).unwrap();
        let g2 = GameEngine::load_from(&dir).unwrap();
        assert_eq!(g2.name, "t");
        assert_eq!(g2.unit_count(), 2);
        assert_eq!(g2.get_resource("wood"), Some(50));
        std::fs::remove_file(&dir).ok();
    }
}
