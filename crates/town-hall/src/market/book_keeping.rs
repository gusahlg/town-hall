use crate::entity::{BreakCondition, DealId};
use crate::{Position, EntityId, entity::Deal, entity::Money};

use super::{Good, GoodAmount};

/// Holder of all the currently buyable goods all over the map, every single transactions goes
/// through the StockBook.
pub(crate) struct StockBook {
    stocks: Arena<Stock>,
}
impl StockBook {
    pub fn new(stocks: Arena<Stock>) -> Self {
        Self {
            stocks,
        }
    }
    pub fn add_stock(&mut self, good_amount: GoodAmount, location: Position, owner: EntityId, price: Money) -> StockId {
        StockId (self.stocks.add_item(Stock{
            goods: good_amount,
            location,
            owner,
            price,
        }))
    }
    // Transfers the stock back to the owner.
    pub fn withdraw_stock(&mut self, stock_id: StockId) {

    }
    // Removes the stock and all that it contains.
    pub fn remove_stock(&mut self, stock_id: StockId) {
        self.stocks.remove_item(stock_id.0);
    }
}
// By default there are no deals available at the start.
impl Default for StockBook {
    fn default() -> Self {
        Self::new(Arena::new())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StockId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stock {
    pub location: Position,
    pub owner: EntityId,
    pub price: Money,
    pub goods: GoodAmount,
}

/// Holder of all deals, both the proposed (and hence currently inactive) deals as well as the
/// active ones.
pub(crate) struct DealBook {
    deals: Arena<Deal>
}
impl DealBook {
    pub fn add_deal(&mut self, duration: u32, 
        work_interval_nominator: u32, work_interval_denominator: u32, 
        work_intensity: u8, 
        break_condition: BreakCondition, 
        action_banlist: Vec<u8>, 
        owner: EntityId) -> DealId {
        DealId(self.deals.add_item(Deal::new(duration, work_interval_nominator, work_interval_denominator, work_intensity, break_condition, action_banlist, owner)))
    }
}


pub struct Arena<T> {
    slots: Vec<Option<T>>,
    free_indices: Vec<usize>,
}
impl<T> Arena<T> {
    pub fn add_item(&mut self, t: T) -> usize {
        if self.free_indices.is_empty() {
            self.slots.push(Some(t));
            return self.slots.len() - 1;
        }

        let available_index = self.free_indices.pop().unwrap();
        self.slots[available_index] = Some(t);
        return available_index;
    }
    pub fn remove_item(&mut self, index: usize) {
        assert!(self.slots[index].is_none(), "removing an item twice is not allowed");
        self.free_indices.push(index);
        self.slots[index].take();
    }
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_indices: Vec::new(),
        }
    }
}
