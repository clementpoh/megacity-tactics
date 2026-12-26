//! Single-use belt items (ADR 0024): the thrown steam canister, the placed breaching
//! charge and the field stim. `gadgets.rs` holds the ones each faction sells to anybody. A charge is battle state. It goes off at the start of its placer's next turn, or
//! at the placer's old place in the order if they have left the battle.
use super::*;
use crate::grid::{BlastProfile, CHARGE_BLAST, HOME_CHARGE_BLAST, Storey};
use crate::soldiers::Down;

pub const THROW_AP: u16 = 2;
pub const THROW_RANGE: u16 = 6;
/// Steps the steam spreads from where the canister lands.
pub const CANISTER_RADIUS: u16 = 1;
pub const PLACE_AP: u16 = 1;
pub const STIM_AP: u16 = 1;
/// Hit points of an agent a field stim gets back up.
pub const STIM_HP: u16 = 4;

/// A breaching charge waiting to go off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charge {
    pub placer: UnitId,
    pub at: GridPos,
    /// The round it was placed in. It goes off in the next one.
    pub round: u32,
    /// Caisson's shaped charge, or any charge set by a Breacher: it breaks the part it is on
    /// and spares whoever is beside it.
    pub shaped: bool,
    /// Set by a gunman, so the Bureau does not pay for what it breaks (ADR 0053).
    pub theirs: bool,
    /// The Bureau's own, with a blast that is bigger and harder to control (research S5).
    pub rough: bool,
    /// Caisson's keystone charge, and the floor it drops (ADR 0057).
    pub keystone: Option<Storey>,
    initiative: u8,
    /// Civilians the placement preview listed. Empty on older charges, enemy charges and
    /// shaped charges, whose blast stays accidental (ADR 0028).
    listed: std::collections::BTreeSet<crate::civilians::CivilianId>,
}

impl Charge {
    /// What it does if nothing shapes it.
    pub fn blast(&self) -> BlastProfile {
        if self.rough {
            HOME_CHARGE_BLAST
        } else {
            CHARGE_BLAST
        }
    }

    /// Its place in the order. Sorts as `Round::new` sorts units.
    fn turn(&self) -> (std::cmp::Reverse<u8>, UnitId) {
        (std::cmp::Reverse(self.initiative), self.placer)
    }
}

impl Unit {
    /// Belt items not used yet.
    pub fn belt(&self) -> impl Iterator<Item = Belt> + '_ {
        self.belt.iter().copied().filter(|&item| item != Belt::None)
    }

    /// What is left in one slot.
    pub fn belt_slot(&self, pouch: crate::equipment::Pouch) -> Belt {
        self.belt[pouch as usize]
    }

    pub fn holds(&self, item: Belt) -> bool {
        self.belt().any(|held| held == item)
    }
}

impl Battle {
    /// Charges that have not gone off, in the order they were placed.
    pub fn charges(&self) -> &[Charge] {
        &self.charges
    }

    fn listed_for_charge(
        &self,
        grid: &TileGrid,
        at: GridPos,
        profile: BlastProfile,
    ) -> std::collections::BTreeSet<crate::civilians::CivilianId> {
        if !self.deliberate_area {
            return Default::default();
        }
        let seen = crate::fog::squad_view(grid, self);
        let mut scratch = grid.observed_terrain(seen.iter().copied());
        let damage = scratch.explode(at, profile);
        let Some(blast) = damage.blasts.first() else {
            return Default::default();
        };
        self.crowd
            .present()
            .iter()
            .filter(|c| blast.area.contains(&c.pos()) && seen.contains(&c.pos()))
            .map(|c| c.id())
            .collect()
    }

    /// Check that the active agent can use `item`, and what it leaves them.
    pub(super) fn belt_actor(
        &self,
        id: UnitId,
        item: Belt,
        cost: u16,
    ) -> Result<(&Unit, Ap), BattleError> {
        let cost = cost * UNITS_PER_AP;
        let left = if self.sapping(id) {
            self.require_active(id)?;
            self.ap_of(id).spend(cost).ok_or(BattleError::NotEnoughAp)?
        } else {
            self.terrain_actor(id, cost)?.1
        };
        let unit = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if unit.holds(item) {
            Ok((unit, left))
        } else {
            Err(BattleError::Unavailable)
        }
    }

    pub(super) fn use_up(&mut self, id: UnitId, item: Belt, left: Ap) {
        self.set_ap(id, left);
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
            && let Some(slot) = unit.belt.iter_mut().find(|held| **held == item)
        {
            *slot = Belt::None;
            // What a gunman uses up never came from the stores.
            if unit.side == Side::Squad && !item.is_spent() {
                self.note_used(item);
            }
        }
    }

    /// Throw a steam canister. It lands exactly on `at`, with no roll.
    pub(super) fn throw(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let item = Belt::SteamCanister;
        let left = self.aim_throw(grid, id, item, at)?;
        self.land_throw(id, item, at, left);
        e.events.push(Event::Threw { unit: id, at });
        grid.release_steam(at, CANISTER_RADIUS);
        Ok(())
    }

    /// Check that the active agent can throw `item` onto `at`, and what it leaves them.
    pub(super) fn aim_throw(
        &self,
        grid: &TileGrid,
        id: UnitId,
        item: Belt,
        at: GridPos,
    ) -> Result<Ap, BattleError> {
        let (unit, left) = self.belt_actor(id, item, THROW_AP)?;
        let from = unit.pos;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if grid.get(at).is_none_or(|part| part.blocks()) {
            return Err(BattleError::NotTargetable);
        }
        if crate::ranged::distance(from, at) > THROW_RANGE {
            return Err(BattleError::OutOfRange);
        }
        if at != from && !unit.sees_cell(grid, at) {
            return Err(BattleError::Blocked);
        }
        Ok(left)
    }

    pub(super) fn land_throw(&mut self, id: UnitId, item: Belt, at: GridPos, left: Ap) {
        self.use_up(id, item, left);
        if let Some(from) = self.unit(id).map(Unit::pos) {
            face_target(&mut self.units, id, from, at);
        }
    }

    /// Whether an agent at `from` can fix a charge to `at`, or cut through it: an adjacent wall,
    /// door or prop, or a raised floor beside or under them.
    pub(super) fn fixes_to(
        &self,
        grid: &TileGrid,
        from: GridPos,
        at: GridPos,
    ) -> Result<(), BattleError> {
        if at != from && !in_melee_reach(grid, from, at) {
            return Err(BattleError::OutOfRange);
        }
        if !grid.breaks_through(at) && grid.get(at).is_none_or(|part| !part.blocks()) {
            return Err(BattleError::NotTargetable);
        }
        Ok(())
    }

    /// Fix a breaching, shaped or home-made charge to an adjacent wall or prop, or to a raised floor beside or
    /// under the agent.
    pub(super) fn place(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
        item: Belt,
    ) -> Result<(), BattleError> {
        let (unit, left) = self.belt_actor(id, item, PLACE_AP)?;
        let (from, initiative) = (unit.pos, unit.initiative);
        let shaped = item == Belt::ShapedCharge || unit.has_knack(Knack::Breacher);
        let rough = item == Belt::HomeCharge;
        let theirs = unit.side == Side::Enemy;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        self.fixes_to(grid, from, at)?;
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        let listed = if shaped || theirs {
            Default::default()
        } else if rough {
            self.listed_for_charge(grid, at, HOME_CHARGE_BLAST)
        } else {
            self.listed_for_charge(grid, at, CHARGE_BLAST)
        };
        self.charges.push(Charge {
            placer: id,
            at,
            round: self.round_number,
            shaped,
            theirs,
            rough,
            keystone: None,
            initiative,
            listed,
        });
        e.events.push(Event::PlacedCharge { unit: id, at });
        Ok(())
    }

    /// Fix a keystone charge to an adjacent wall. It drops one floor and does nothing else.
    pub(super) fn place_keystone(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
        storey: Storey,
    ) -> Result<(), BattleError> {
        let item = Belt::KeystoneCharge;
        let (unit, left) = self.belt_actor(id, item, PLACE_AP)?;
        let (from, initiative) = (unit.pos, unit.initiative);
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        if !in_melee_reach(grid, from, at) {
            return Err(BattleError::OutOfRange);
        }
        if grid.get(at).is_none_or(|part| part.kind != PartKind::Wall) {
            return Err(BattleError::NotTargetable);
        }
        if grid.keystone_drop(at, storey).is_empty() {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        self.charges.push(Charge {
            placer: id,
            at,
            round: self.round_number,
            shaped: true,
            theirs: false,
            rough: false,
            keystone: Some(storey),
            initiative,
            listed: Default::default(),
        });
        e.events.push(Event::PlacedCharge { unit: id, at });
        Ok(())
    }

    /// Get an adjacent downed agent up at once, bleeding or unconscious. They still need to
    /// recover afterwards, and a medic's stim counts as a save like any first aid.
    pub(super) fn stim(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        let item = Belt::FieldStim;
        let (unit, left) = self.belt_actor(id, item, STIM_AP)?;
        let from = unit.pos;
        let patient = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        let (at, down) = (patient.pos, patient.down);
        if patient.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        if !matches!(down, Some(Down::Bleeding(_) | Down::Unconscious(_))) {
            return Err(BattleError::Unavailable);
        }
        if !in_melee_reach(grid, from, at) {
            return Err(BattleError::NotAdjacent);
        }
        // Two people cannot stand on one cell.
        if self.units().any(|u| u.id != target && u.occupies(at)) {
            return Err(BattleError::Occupied);
        }
        self.use_up(id, item, left);
        face_target(&mut self.units, id, from, at);
        if matches!(down, Some(Down::Bleeding(_))) {
            self.credit_guardian(grid, id, target);
            self.assisted_recovery(
                grid,
                id,
                at,
                self.care_deadline(grid, target) == Some(Down::Bleeding(1)),
            );
            self.credit_save(id, target);
        }
        if let Some((p, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            p.down = None;
            p.hp = STIM_HP;
        }
        e.events.push(Event::Revived { unit: id, target });
        Ok(())
    }

    /// Set off every charge due before `next` starts its turn, or before the round ends if
    /// nobody is left to act.
    pub(super) fn set_off_charges(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        next: Option<UnitId>,
    ) {
        let place = next
            .and_then(|id| self.unit(id))
            .map(|u| (std::cmp::Reverse(u.initiative), u.id));
        let due = |battle: &Self, charge: &Charge| {
            charge.round < battle.round_number
                && match place {
                    None => true,
                    Some(place) => {
                        charge.placer == place.1
                            || (battle.unit(charge.placer).is_none() && charge.turn() < place)
                    }
                }
        };
        while let Some(i) = self.charges.iter().position(|c| due(self, c)) {
            let charge = self.charges.remove(i);
            let billed = e.damage.len();
            e.events.push(Event::ChargeWentOff { at: charge.at });
            // Nobody is seen doing it, so the blast is heard but makes no witnesses.
            if charge.shaped {
                let damage = match charge.keystone {
                    Some(storey) => grid.drop_keystone(charge.at, storey, CHARGE_BLAST),
                    None => grid.breach(charge.at, CHARGE_BLAST),
                };
                e.record(self.round_number, None, damage);
                // It has no blast to report, but it is as loud and as newsworthy.
                if e.explosion_rounds.last() != Some(&self.round_number) {
                    e.explosion_rounds.push(self.round_number);
                }
                e.acts.push(Act {
                    at: charge.at,
                    noise: Noise::Explosion,
                    seen: Vec::new(),
                });
            } else {
                let damage = grid.explode(charge.at, charge.blast());
                e.record(self.round_number, None, damage);
            }
            if !charge.theirs {
                self.practise(charge.placer, Knack::Breacher);
            }
            self.area_intent = if self.deliberate_area && !charge.listed.is_empty() {
                Some(AreaIntent::Listed(charge.listed.clone()))
            } else {
                None
            };
            self.resolve_hazards(grid, e);
            self.area_intent = None;
            if charge.theirs {
                e.sabotage.extend(e.damage.drain(billed..));
            }
        }
    }

    pub(super) fn encode_charges(&self, h: &mut crate::replay::Fnv1a) {
        if self.charges.is_empty() {
            return;
        }
        h.write_u64(0x4348_4152_4745);
        h.write_u64(self.charges.len() as u64);
        for c in &self.charges {
            h.write_u64(c.placer.0.into());
            for v in [c.at.x, c.at.y, c.at.z.into()] {
                h.write_u64(v.into());
            }
            h.write_u64(c.round.into());
            h.write_u64(c.initiative.into());
            // Only a Breacher's charge writes it, so older charges hash as before.
            if c.shaped {
                h.write_u64(0x5348_4150);
            }
            // The same for one a gunman set.
            if c.theirs {
                h.write_u64(0x5448_4549);
            }
            if c.rough {
                h.write_u64(0x524F_5547);
            }
            if let Some(storey) = c.keystone {
                h.write_u64(0x4B45_5953);
                h.write_u64(match storey {
                    Storey::Above => 1,
                    Storey::Below => 2,
                });
            }
            if !c.listed.is_empty() {
                h.write_u64(0x4C49_5354);
                h.write_u64(c.listed.len() as u64);
                for id in &c.listed {
                    h.write_u64(u64::from(id.0));
                }
            }
        }
    }
}
