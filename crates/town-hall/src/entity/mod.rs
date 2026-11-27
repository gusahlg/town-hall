//! This file describes what en entity should be as in what values it holds and what happens when
//! its state gets updated. The module called actions.rs decsribes more specifically what different
//! actions an entity can take at each step in the simulation.

use crate::{Inventory, Need, Position};

mod actions;
pub(crate) use actions::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u128);

impl EntityId {
    pub(crate) const VACANT: Self = Self(u128::MAX);
}

/// A person is simply a single individual whilst a collection is a group of people that more or
/// less act together like an entity. The group dynamics of a collection is a thing that I might go
/// into more later and its for now quite simplistic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Person,
    Collection,
}

pub type Money = u64;

#[derive(Debug, Clone)]
pub struct Entity {
    kind: EntityKind,
    inventory: Inventory,
    money: Money,
    location: Position,
    id: EntityId,
    last_action: Action,
    // The number of actions they can take each tick
    action_points: u8,
    needs: Vec<Need>,
}

impl Entity {
    pub(crate) fn new(
        kind: EntityKind,
        inventory: Inventory,
        money: Money,
        location: Position,
        needs: Vec<Need>,
        action_points: u8,
        id: EntityId,
    ) -> Self {
        Self {
            kind,
            inventory,
            money,
            location,
            id,
            last_action: Action::DoNothing,
            action_points,
            needs,
        }
    }

    pub(crate) fn update_state(&mut self) {
        for need in self.needs.iter_mut() {
            need.intensity += need.recovery_rate;
        }
    }
    pub(crate) fn alive(&self) -> bool {
        for need in &self.needs {
            if need.intensity >= 1.0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn id(&self) -> EntityId {
        self.id
    }

    #[inline]
    pub fn kind(&self) -> EntityKind {
        self.kind
    }

    #[inline]
    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    #[inline]
    pub fn money(&self) -> Money {
        self.money
    }

    #[inline]
    pub fn location(&self) -> Position {
        self.location
    }

    #[inline]
    pub fn needs(&self) -> &[Need] {
        &self.needs
    }

    #[inline]
    pub fn last_action(&self) -> Action {
        self.last_action
    }

    pub(crate) fn set_money(&mut self, money: Money) {
        self.money = money;
    }

    pub(crate) fn set_last_action(&mut self, action: Action) {
        self.last_action = action;
    }
}
