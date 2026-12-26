//! The factions' gear that an agent has to use (ADR 0058): what is thrown, the loudhailer,
//! the spare cell, the tonic and the gag order. The guns, hammer, coat and riot shield work
//! through `gear.rs` and `ranged.rs`. `drone.rs`, `chalk.rs` and `capture.rs` hold the drone,
//! the warding chalk and the sedative dart.
use super::*;
use crate::equipment::{Helmet, Secondary};
use crate::ranged::CELL_SHOTS;

/// Steps that foam spreads from where its canister lands.
pub const FOAM_CANISTER_RADIUS: u16 = 1;
/// The same for gas and water.
pub const GAS_CANISTER_RADIUS: u16 = 1;
pub const WATER_CANISTER_RADIUS: u16 = 1;
pub const GAG_AP: u16 = 1;
/// AP that a flash takes from the next turn of whoever sees it.
pub const FLASH_AP: u16 = 2;
/// How far a flash canister and a loudhailer are heard. It is `Noise::Crash`.
const LOUD: Noise = Noise::Crash;
/// A decoy speaker plays gunfire.
const DECOY: Noise = Noise::Gunfire;
pub const DECOY_RADIUS: u16 = crate::civilians::GUNFIRE_RADIUS;
pub const HAIL_AP: u16 = 2;
/// How far a loudhailer carries on its own level, in steps.
pub const HAIL_RADIUS: u16 = crate::civilians::ADDRESS_RADIUS;
pub const RELOAD_AP: u16 = 1;
/// AP that a tonic gives.
pub const DOSE_AP: u16 = 2;
/// Hit points that it takes when the turn ends. Armour does not help.
pub const DOSE_HP: u16 = 2;

impl Battle {
    /// Throw one of the canisters or the speaker. It lands exactly on `at`, with no roll.
    pub(super) fn toss(
        &mut self,
        grid: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
        item: Belt,
    ) -> Result<(), BattleError> {
        if !matches!(
            item,
            Belt::FoamCanister
                | Belt::FlashCanister
                | Belt::DecoySpeaker
                | Belt::GasCanister
                | Belt::WaterCanister
                | Belt::DaylightLamp
        ) {
            return Err(BattleError::Unavailable);
        }
        let left = self.aim_throw(grid, id, item, at)?;
        self.land_throw(id, item, at, left);
        e.events.push(Event::Tossed { unit: id, at, item });
        match item {
            Belt::FoamCanister => {
                let area = grid.release_foam(at, FOAM_CANISTER_RADIUS);
                self.douse(&area);
            }
            Belt::GasCanister => grid.release_gas(at, GAS_CANISTER_RADIUS),
            Belt::WaterCanister => {
                grid.flood(at, WATER_CANISTER_RADIUS);
                self.douse(&grid.foam_reach(at, WATER_CANISTER_RADIUS));
            }
            Belt::DaylightLamp => self.light_lamp(at),
            Belt::FlashCanister => {
                for seen in self.flashed(grid, id, at) {
                    self.set_watch(seen, 0);
                    self.add_condition(seen, Status::Dazzled, 1)?;
                    e.events.push(Event::Dazzled { unit: seen });
                }
                self.ring_ears(e, at);
                e.acts.push(Act {
                    at,
                    noise: LOUD,
                    seen: Vec::new(),
                });
            }
            // It fools whoever is hunting the squad. The crowd is left alone.
            _ => {
                self.drown(at);
                self.hear(&[Act {
                    at,
                    noise: DECOY,
                    seen: Vec::new(),
                }]);
            }
        }
        Ok(())
    }

    /// Put out everyone on these cells, on any side.
    pub(super) fn douse(&mut self, area: &[GridPos]) {
        self.crowd.douse(area);
        for (unit, _) in &mut self.units {
            if unit.cells().any(|p| area.contains(&p)) {
                unit.conditions.retain(|c| c.status != Status::Burning);
            }
        }
    }

    /// Serve a gag order on a witness beside the agent. They saw what they saw, and it never
    /// reaches the debrief. The order is spent for good (`Belt::is_spent`).
    pub(super) fn gag(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        let (unit, left) = self.belt_actor(id, Belt::GagOrder, GAG_AP)?;
        let from = unit.pos;
        let person = self.civilian_in_reach(grid, from, civilian)?;
        if !person.can_be_gagged() {
            return Err(BattleError::Unavailable);
        }
        let at = person.pos();
        self.use_up(id, Belt::GagOrder, left);
        face_target(&mut self.units, id, from, at);
        self.crowd.gag(civilian);
        e.events.push(Event::Gagged { unit: id, at });
        Ok(())
    }

    /// Everyone a flash at `at` would dazzle, on either side. Whoever throws it knows to
    /// look away, and a flash visor stops it.
    pub fn flashed(&self, grid: &TileGrid, thrower: UnitId, at: GridPos) -> Vec<UnitId> {
        self.units()
            .filter(|u| u.id != thrower && u.down.is_none())
            .filter(|u| u.helmet() != Helmet::FlashVisor)
            .filter(|u| u.cells().any(|p| p == at || u.sees_cell_from(grid, p, at)))
            .map(Unit::id)
            .collect()
    }

    /// What a unit has left of `ap` as its turn starts. A flash wears off once it has cost it.
    pub(super) fn dazzled(&mut self, id: UnitId, ap: Ap) -> Ap {
        if self.clear_status(id, Status::Dazzled) {
            ap.lose(FLASH_AP * UNITS_PER_AP)
        } else {
            ap
        }
    }

    /// Send everyone in earshot to an exit. Enemies hear it as well.
    pub(super) fn hail(&mut self, e: &mut ActionEffects, id: UnitId) -> Result<(), BattleError> {
        let (at, left) = self.terrain_actor(id, HAIL_AP * UNITS_PER_AP)?;
        let held = self.unit(id).and_then(Unit::loadout);
        if held.is_none_or(|l| l.secondary != Secondary::Loudhailer)
            || !self
                .crowd
                .present()
                .iter()
                .any(|c| self.crowd.would_heed(c.id(), at, HAIL_RADIUS))
        {
            return Err(BattleError::Unavailable);
        }
        self.set_ap(id, left);
        let heard = self.crowd.hail(at, HAIL_RADIUS);
        e.events.push(Event::Hailed {
            unit: id,
            people: heard.len(),
        });
        self.hear(&[Act {
            at,
            noise: LOUD,
            seen: Vec::new(),
        }]);
        self.orders_given(&heard, e);
        Ok(())
    }

    /// Fill a cell carbine that has fired.
    pub(super) fn reload(&mut self, e: &mut ActionEffects, id: UnitId) -> Result<(), BattleError> {
        let (unit, left) = self.belt_actor(id, Belt::SpareCell, RELOAD_AP)?;
        let runs_on_cells = unit.weapon.is_some_and(|w| w.electric);
        if !runs_on_cells || unit.charge.is_none_or(|shots| shots >= CELL_SHOTS) {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, Belt::SpareCell, left);
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.charge = Some(CELL_SHOTS);
        }
        e.events.push(Event::Reloaded { unit: id });
        Ok(())
    }

    /// Drink a tonic. It is refused if the agent has no room for all of its AP, or has one
    /// at work already.
    pub(super) fn dose(&mut self, e: &mut ActionEffects, id: UnitId) -> Result<(), BattleError> {
        let (_, ap) = self.belt_actor(id, Belt::Tonic, 0)?;
        let more = ap.gain_for(DOSE_AP * UNITS_PER_AP, self.endurance(id));
        if self.has_status(id, Status::Tonic) || more.units() - ap.units() < DOSE_AP * UNITS_PER_AP
        {
            return Err(BattleError::Unavailable);
        }
        self.use_up(id, Belt::Tonic, more);
        self.add_condition(id, Status::Tonic, 1)?;
        e.events.push(Event::Dosed { unit: id });
        Ok(())
    }

    /// The price of a tonic, as the turn that it bought ends. It can put the agent down.
    pub(super) fn wear_off(&mut self, id: UnitId, e: &mut ActionEffects) {
        if !self.clear_status(id, Status::Tonic) {
            return;
        }
        let Some((unit, _)) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id && u.down.is_none())
        else {
            return;
        };
        let lost = unit.hp.min(DOSE_HP);
        unit.hp -= lost;
        let dropped = unit.hp == 0;
        e.events.push(Event::WoreOff { unit: id, hp: lost });
        if dropped {
            self.lethal(id, e);
        }
    }

    fn clear_status(&mut self, id: UnitId, status: Status) -> bool {
        let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) else {
            return false;
        };
        let before = unit.conditions.len();
        unit.conditions.retain(|c| c.status != status);
        unit.conditions.len() < before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civilians::{Affiliation, Movement};
    use crate::equipment::{Item, Loadout, Pouch};
    use crate::fog::Facing;
    use crate::grid::{Material, TileGridBuilder};
    use crate::pressure::Conditions;
    use crate::prototype_map::part;

    const AGENT: UnitId = UnitId(1);
    const ENEMY: UnitId = UnitId(2);

    fn at(x: u16, y: u16) -> GridPos {
        GridPos { x, y, z: 0 }
    }

    /// An agent with `item`, somebody at (8, 3), and an enemy at (`x`, 0) who looks away.
    fn scene(item: Item, x: u16) -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(20, 5, 1);
        for x in 0..20 {
            for y in 0..5 {
                map.place(at(x, y), part(PartKind::Floor, Material::Wood, None, 0));
            }
        }
        map.exit(at(19, 4));
        let mut grid = map.build();
        let me = Unit::with_facing(AGENT, Side::Squad, at(2, 2), 10, 9, Facing::East)
            .with_loadout(Loadout::default().with(item));
        let foe = Unit::with_facing(ENEMY, Side::Enemy, at(x, 0), 30, 5, Facing::East);
        let person = Civilian::new(CivilianId(1), at(8, 3), Affiliation::Public);
        let mut b = Battle::with_civilians(vec![me, foe], vec![person]);
        b.prepare(&mut grid, Conditions::default());
        (b, grid)
    }

    #[test]
    fn a_decoy_draws_whoever_hears_it_and_leaves_the_crowd_alone() {
        let speaker = Item::Belt(Pouch::First, Belt::DecoySpeaker);
        let spot = at(8, 2);
        // Two rows away, so two of the steps are across.
        let last = 8 + DECOY_RADIUS - 2;
        for (x, lead) in [(last, Some(spot)), (last + 1, None)] {
            let (mut b, mut g) = scene(speaker, x);
            let toss = Command::Toss {
                unit: AGENT,
                at: spot,
                item: Belt::DecoySpeaker,
            };
            b.apply(&mut g, toss).unwrap();
            assert_eq!(b.lead(ENEMY), lead, "{x}");
            assert_eq!(b.crowd.present()[0].movement(), Movement::Staying);
            b.apply(&mut g, Command::EndTurn).unwrap();
            let plan = crate::enemy_ai::plan_turn(&g, &b);
            let walks = plan.iter().any(|c| matches!(c, Command::Move { .. }));
            assert_eq!(walks, lead.is_some(), "{x}: {plan:?}");
        }
    }

    #[test]
    fn a_guard_looks_towards_a_decoy_and_stays_at_its_post() {
        let (mut b, mut g) = scene(Item::Belt(Pouch::First, Belt::DecoySpeaker), 12);
        b.posts.insert(ENEMY, at(12, 0));
        b.crew = Some(crate::crews::Crew::QuietHours);
        let toss = Command::Toss {
            unit: AGENT,
            at: at(8, 2),
            item: Belt::DecoySpeaker,
        };
        assert_eq!(b.guard_post(ENEMY), Some(at(12, 0)));
        b.apply(&mut g, toss).unwrap();
        b.apply(&mut g, Command::EndTurn).unwrap();
        assert_eq!(b.facing(ENEMY), Facing::SouthWest);
        let plan = crate::enemy_ai::plan_turn(&g, &b);
        assert!(!plan.iter().any(|c| matches!(c, Command::Move { .. })));
    }

    #[test]
    fn a_loudhailer_and_a_flash_are_heard_by_enemies() {
        let hail = Command::Hail { unit: AGENT };
        let flash = Command::Toss {
            unit: AGENT,
            at: at(6, 2),
            item: Belt::FlashCanister,
        };
        let person_at = |b: &Battle| b.crowd.present()[0].movement();
        for (item, command, x, from, moves) in [
            (
                Item::Secondary(Secondary::Loudhailer),
                hail,
                6,
                at(2, 2),
                Movement::Evacuating,
            ),
            (
                Item::Belt(Pouch::First, Belt::FlashCanister),
                flash,
                10,
                at(6, 2),
                Movement::Fleeing,
            ),
        ] {
            let (mut b, mut g) = scene(item, x);
            if command == hail {
                b.crowd.displace(at(8, 3), at(7, 3));
            }
            b.apply(&mut g, command).unwrap();
            assert_eq!(b.lead(ENEMY), Some(from), "{item:?}");
            assert_eq!(person_at(&b), moves, "{item:?}");
        }
    }

    #[test]
    fn a_gas_canister_goes_off_at_once_if_its_cloud_reaches_fire() {
        for burning in [false, true] {
            let (mut b, mut g) = scene(Item::Belt(Pouch::First, Belt::GasCanister), 7);
            if burning {
                g.hit(at(6, 1), crate::grid::Element::Fire);
            }
            let toss = Command::Toss {
                unit: AGENT,
                at: at(7, 1),
                item: Belt::GasCanister,
            };
            b.apply(&mut g, toss).unwrap();
            let hp = b.unit(ENEMY).unwrap().hp();
            assert_eq!(hp < 30, burning);
            assert_eq!(g.cloud(at(7, 1)).is_some(), !burning);
        }
    }
}
