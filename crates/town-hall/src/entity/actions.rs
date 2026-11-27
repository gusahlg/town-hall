//! actions.rs describes the different actions that an entity can take and what happens when those
//! actions are taken. 

use crate::Economy;

use super::EntityId;

/// The Action enum is what the entity's decisions gets decoded into and then acted upon
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Action {
    DoContractedWork { deal: DealId },
    AcceptDeal { deal: DealId },
    DeclineDeal { deal: DealId },
    // Proposing changes to an existing deal.
    NegotiateDeal { deal: DealId, modified_version: Deal },

    BuyGood { },
    Give { amount: u64, target: EntityId },

    // used as a fallback and might be the best option in the rare case that no other action would
    // do any good at all.
    DoNothing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deal {
    state: DealState,
    // The number of ticks going forward that the deal applies.
    duration: u32,
    // Determines how often the work has to be done, if nominator is 1 and denominator 7 that would
    // mean at least once per week. Notice that 1/7 and 2/14 is not the same in this case. The
    // latter would mean that the work has to be done at leasy twice over two weeks the distrubution
    // is more free.
    work_interval_nominator: u32,
    work_interval_denominator: u32,
    // Determiens how many action_points are needed to accomplish the task.
    work_intensity: u8,
    // I am thinking the BreakCondition could simply be some code that runs and checks if a
    // condition is true or false each tick. Making BreakCondition be a 
    break_condition: BreakCondition,
    // Bans the person accepting the deal from doing any action specified in the list
    action_banlist: Vec<u8>,
    owner: EntityId,
}
impl Deal {
    pub fn is_broken(&mut self, context: &BreakConditionContext) -> bool {
        (self.break_condition)(context)
    }
    pub fn new(duration: u32, 
        work_interval_nominator: u32, work_interval_denominator: u32, 
        work_intensity: u8, 
        break_condition: BreakCondition, 
        action_banlist: Vec<u8>, 
        owner: EntityId,
        ) -> Self {
        Self {
            state: DealState::Pending,
            duration,
            work_interval_nominator, work_interval_denominator,
            work_intensity,
            break_condition,
            action_banlist,
            owner,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DealId(pub usize);
pub type BreakCondition = Box<dyn Fn(&BreakConditionContext) -> bool>;

/// The information any break condition might use, more information might be added in later as break
/// conditions become more elaborate
pub struct BreakConditionContext<'a> {
    proposer: EntityId,
    proposee: EntityId,
    economy: &'a Economy,
    elapsed_ticks: u64,
}

// Pending deals are merely proposals and do not apply yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DealState {
    Pending,
    Active,
}
