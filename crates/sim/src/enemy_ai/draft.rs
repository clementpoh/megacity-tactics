//! A turn being planned: each order is played on a private copy as it is chosen, so the next
//! one is chosen from what the last one did.
use super::*;

pub(super) struct Draft<'a> {
    pub id: UnitId,
    /// The map as the turn began.
    pub grid: &'a TileGrid,
    /// The battle and the map after the orders so far.
    pub work: Battle,
    pub board: TileGrid,
    pub orders: Vec<Command>,
    round: u32,
}

impl<'a> Draft<'a> {
    pub fn new(grid: &'a TileGrid, battle: &Battle, id: UnitId) -> Self {
        Self {
            id,
            grid,
            work: battle.clone(),
            board: grid.clone(),
            orders: Vec::new(),
            round: battle.round_number(),
        }
    }

    pub fn ap_units(&self) -> u16 {
        self.work.ap_units(self.id)
    }

    /// Whether the unit can still act: its turn has not passed and the battle is undecided.
    pub fn is_open(&self) -> bool {
        self.work.outcome().is_none() && self.work.same_turn(self.round, self.id)
    }

    /// Play one order and add it to the plan. `None` when it was refused, and so not added, or
    /// when it was the last this turn.
    pub fn take(&mut self, order: Command) -> Option<()> {
        self.work.apply(&mut self.board, order).ok()?;
        self.orders.push(order);
        self.is_open().then_some(())
    }

    pub fn take_all(&mut self, orders: Vec<Command>) -> Option<()> {
        orders.into_iter().try_for_each(|order| self.take(order))
    }

    /// Walk as far along `steps` as the rules and the AP allow.
    pub fn walk(&mut self, steps: Vec<GridPos>) -> Option<()> {
        for to in steps {
            if !can_step(self.grid, &self.work, self.id, to) {
                break;
            }
            self.take(Command::Move { unit: self.id, to })?;
        }
        Some(())
    }

    /// The whole plan, which ends the turn if the unit can still act.
    pub fn finish(mut self) -> Vec<Command> {
        if self.is_open() {
            self.take(Command::EndTurn);
        }
        self.orders
    }
}
