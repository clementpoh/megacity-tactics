//! A tactical battle: the map, the units, the round and the commands that change them.
//!
//! Every rule here is a prototype choice, recorded as provisional. Numbers live in
//! named constants so tuning them is a one-line change (ADR 0003 leaves them open).
//! Hits always land. The design does not yet decide hit chance, and a fixed outcome
//! keeps replays exact; that is the first thing to revisit with playtesting.

use crate::ap::Ap;
use crate::grid::{GridPos, PartKind, TileGrid};
use crate::turn::{Entry, Round, UnitId};

/// Damage per attack.
pub const ATTACK_DAMAGE: u16 = 4;
/// AP per attack.
pub const ATTACK_AP: u8 = 2;
/// AP per tile moved.
pub const MOVE_AP: u8 = 1;

/// Which force a unit belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Squad,
    Enemy,
}

/// One unit in a battle. Fields are private: position and hit points change only through
/// battle commands, so the rules (one unit per tile, no healing past the start) hold for
/// every caller (ADR 0006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    id: UnitId,
    side: Side,
    pos: GridPos,
    hp: u16,
    initiative: u8,
}

impl Unit {
    pub fn new(id: UnitId, side: Side, pos: GridPos, hp: u16, initiative: u8) -> Self {
        Self {
            id,
            side,
            pos,
            hp,
            initiative,
        }
    }

    pub fn id(&self) -> UnitId {
        self.id
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn pos(&self) -> GridPos {
        self.pos
    }

    pub fn hp(&self) -> u16 {
        self.hp
    }

    pub fn initiative(&self) -> u8 {
        self.initiative
    }
}

/// What the active unit can do. Each command is for the unit whose turn it is, except
/// `EndTurn`, which passes the turn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Move { unit: UnitId, to: GridPos },
    Attack { unit: UnitId, target: UnitId },
    Delay { unit: UnitId },
    EndTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleError {
    NotActive,
    UnknownUnit,
    NotEnoughAp,
    Occupied,
    OffMap,
    NotAdjacent,
    OutOfRange,
    FriendlyFire,
    CannotDelay,
    BattleOver,
    Blocked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    SquadWon,
    EnemyWon,
}

#[derive(Clone, Debug)]
pub struct Battle {
    units: Vec<(Unit, Ap)>,
    round: Round,
    round_number: u32,
}

impl Battle {
    /// Start a battle. Every unit gets its first turn's AP when its turn begins, not here.
    pub fn new(units: Vec<Unit>) -> Self {
        let round = Round::new(units.iter().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
        let units = units.into_iter().map(|u| (u, Ap::empty())).collect();
        let mut battle = Self {
            units,
            round,
            round_number: 1,
        };
        battle.start_turn_of_active();
        battle
    }

    pub fn active(&self) -> Option<UnitId> {
        self.round.next_actor()
    }

    pub fn round_number(&self) -> u32 {
        self.round_number
    }

    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units.iter().map(|(u, _)| u).find(|u| u.id == id)
    }

    pub fn ap(&self, id: UnitId) -> u8 {
        self.units
            .iter()
            .find(|(u, _)| u.id == id)
            .map_or(0, |(_, ap)| ap.get())
    }

    /// Every unit id in the battle, in the order they were added.
    pub fn unit_ids(&self) -> Vec<UnitId> {
        self.units.iter().map(|(u, _)| u.id).collect()
    }

    /// The units still to act this round, in order.
    pub fn queue_ids(&self) -> impl Iterator<Item = UnitId> + '_ {
        self.round.waiting()
    }

    pub fn living(&self, side: Side) -> usize {
        self.units.iter().filter(|(u, _)| u.side == side).count()
    }

    pub fn outcome(&self) -> Option<Outcome> {
        match (self.living(Side::Squad), self.living(Side::Enemy)) {
            (_, 0) => Some(Outcome::SquadWon),
            (0, _) => Some(Outcome::EnemyWon),
            _ => None,
        }
    }

    /// Whether no living unit stands on `pos`. Used to find a free cell to move into;
    /// it does not check the map (use `TileGrid::in_bounds` for that).
    pub fn grid_free(&self, pos: GridPos) -> bool {
        !self.occupied(pos)
    }

    /// Whether `command` would succeed, without applying it. For the view and the enemy
    /// AI, which need to ask before they act.
    pub fn check(&self, grid: &TileGrid, command: Command) -> Result<(), BattleError> {
        self.clone().apply(grid, command)
    }

    /// Apply a command. The map belongs to the caller (`SimState`); a battle only reads
    /// it, to check that a move stays on the map.
    pub fn apply(&mut self, grid: &TileGrid, command: Command) -> Result<(), BattleError> {
        if self.outcome().is_some() {
            return Err(BattleError::BattleOver);
        }
        match command {
            Command::Move { unit, to } => self.move_unit(grid, unit, to),
            Command::Attack { unit, target } => self.attack(unit, target),
            Command::Delay { unit } => self.delay(unit),
            Command::EndTurn => {
                self.end_turn();
                Ok(())
            }
        }
    }

    fn require_active(&self, unit: UnitId) -> Result<(), BattleError> {
        if self.active() == Some(unit) {
            Ok(())
        } else {
            Err(BattleError::NotActive)
        }
    }

    fn move_unit(&mut self, grid: &TileGrid, id: UnitId, to: GridPos) -> Result<(), BattleError> {
        self.require_active(id)?;
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        let from = self.unit(id).ok_or(BattleError::UnknownUnit)?.pos;
        if manhattan(from, to) != 1 {
            return Err(BattleError::NotAdjacent);
        }
        if self.occupied(to) {
            return Err(BattleError::Occupied);
        }
        if !walkable(grid, to) {
            return Err(BattleError::Blocked);
        }
        let ap = self
            .ap_of(id)
            .spend(MOVE_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.pos = to;
        }
        Ok(())
    }

    fn attack(&mut self, id: UnitId, target: UnitId) -> Result<(), BattleError> {
        self.require_active(id)?;
        let attacker = *self.unit(id).ok_or(BattleError::UnknownUnit)?;
        let victim = *self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if attacker.side == victim.side {
            return Err(BattleError::FriendlyFire);
        }
        if manhattan(attacker.pos, victim.pos) != 1 {
            return Err(BattleError::OutOfRange);
        }
        let ap = self
            .ap_of(id)
            .spend(ATTACK_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        let remaining = victim.hp.saturating_sub(ATTACK_DAMAGE);
        if remaining == 0 {
            self.remove(target);
        } else if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            u.hp = remaining;
        }
        Ok(())
    }

    fn delay(&mut self, id: UnitId) -> Result<(), BattleError> {
        self.round.delay(id).map_err(|_| BattleError::CannotDelay)?;
        // The next unit in the queue now has its turn, so it receives its AP.
        self.start_turn_of_active();
        Ok(())
    }

    fn end_turn(&mut self) {
        self.round.finish_turn();
        if self.round.is_over() {
            self.round_number += 1;
            self.round = Round::new(self.units.iter().map(|(u, _)| Entry {
                unit: u.id,
                initiative: u.initiative,
            }));
        }
        self.start_turn_of_active();
    }

    /// When a unit's turn begins it receives its turn's AP, carried over from before.
    fn start_turn_of_active(&mut self) {
        if let Some(id) = self.active() {
            let ap = self.ap_of(id).begin_turn();
            self.set_ap(id, ap);
        }
    }

    fn ap_of(&self, id: UnitId) -> Ap {
        self.units
            .iter()
            .find(|(u, _)| u.id == id)
            .map_or(Ap::empty(), |(_, ap)| *ap)
    }

    fn set_ap(&mut self, id: UnitId, ap: Ap) {
        if let Some((_, slot)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            *slot = ap;
        }
    }

    fn occupied(&self, pos: GridPos) -> bool {
        self.units.iter().any(|(u, _)| u.pos == pos)
    }

    fn remove(&mut self, id: UnitId) {
        self.units.retain(|(u, _)| u.id != id);
        self.round.remove(id);
    }
}

/// A unit can stand on a floor or on rubble. Walls, props and empty cells block it.
fn walkable(grid: &TileGrid, pos: GridPos) -> bool {
    matches!(
        grid.get(pos).map(|p| p.kind),
        Some(PartKind::Floor | PartKind::Rubble)
    )
}

fn manhattan(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}
