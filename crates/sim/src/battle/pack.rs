//! Backpacks (ADR 0024). A field medical pack heals someone beside its wearer a few times a
//! mission. A jammer works by itself: no press camera near it films anything.
use super::*;
use crate::equipment::Backpack;

pub const HEAL_AP: u16 = 2;
/// Hit points one treatment gives back, never past what the patient started with.
pub const HEAL_HP: u16 = 4;
/// How far a jammer reaches on its own level, in tiles.
pub const JAM_RADIUS: u16 = 4;

/// Whether a camera at `at` is too close to one of `jammers` to film.
pub(crate) fn is_jammed(jammers: &[GridPos], at: GridPos) -> bool {
    jammers
        .iter()
        .any(|j| j.z == at.z && crate::ranged::distance(*j, at) <= JAM_RADIUS)
}

impl Unit {
    pub fn backpack(&self) -> Backpack {
        self.loadout.map_or(Backpack::None, |kit| kit.backpack)
    }

    /// Treatments left in a field medical pack.
    pub fn pack_uses(&self) -> u8 {
        self.pack_uses
    }

    pub fn full_hp(&self) -> u16 {
        self.full_hp
    }
}

impl Battle {
    /// Where each working jammer is. One on a downed agent is off.
    pub fn jammers(&self) -> Vec<GridPos> {
        self.units()
            .filter(|u| u.side == Side::Squad && u.down.is_none())
            .filter(|u| u.backpack() == Backpack::Jammer)
            .map(|u| u.pos)
            .collect()
    }

    /// Whether a press camera at `at` films nothing.
    pub fn camera_jammed(&self, at: GridPos) -> bool {
        is_jammed(&self.jammers(), at)
    }

    /// Check that the active agent has a treatment left for someone at `at`, and what giving
    /// it leaves them.
    fn medic(
        &self,
        grid: &TileGrid,
        id: UnitId,
        at: GridPos,
    ) -> Result<(GridPos, Ap), BattleError> {
        let (from, left) = self.terrain_actor(id, HEAL_AP * UNITS_PER_AP)?;
        let unit = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if unit.backpack() != Backpack::MedicalPack || unit.pack_uses == 0 {
            return Err(BattleError::Unavailable);
        }
        if !in_melee_reach(grid, from, at) {
            return Err(BattleError::NotAdjacent);
        }
        Ok((from, left))
    }

    fn treated(&mut self, id: UnitId, from: GridPos, at: GridPos, left: Ap) {
        self.set_ap(id, left);
        if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.pack_uses = unit.pack_uses.saturating_sub(1);
        }
        face_target(&mut self.units, id, from, at);
    }

    /// Treat a hurt agent who is still standing. First aid and stims are for the rest.
    pub(super) fn heal(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
    ) -> Result<(), BattleError> {
        let patient = self.unit(target).ok_or(BattleError::UnknownUnit)?;
        if patient.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let hp = patient.full_hp.saturating_sub(patient.hp).min(HEAL_HP);
        let (at, well) = (patient.pos, patient.down.is_some() || hp == 0);
        if well {
            return Err(BattleError::Unavailable);
        }
        let (from, left) = self.medic(grid, id, at)?;
        self.treated(id, from, at, left);
        if let Some((patient, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            patient.hp += hp;
            // Treated in time.
            patient.last_stand = None;
        }
        e.events.push(Event::Healed {
            unit: id,
            target,
            hp,
        });
        Ok(())
    }

    /// Treat a hurt civilian who is still standing. The injury still counts at the debrief.
    pub(super) fn heal_civilian(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        let patient = self.crowd.get(civilian);
        let at = patient.ok_or(BattleError::UnknownCivilian)?.pos();
        let (from, left) = self.medic(grid, id, at)?;
        let hp = self.crowd.heal(civilian, HEAL_HP);
        let hp = hp.ok_or(BattleError::Unavailable)?;
        self.treated(id, from, at, left);
        e.events.push(Event::HealedCivilian { unit: id, at, hp });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civilians::{Affiliation, CIVILIAN_HP};
    use crate::equipment::{Item, Loadout, PACK_USES};
    use crate::grid::{Material, TileGridBuilder};
    use crate::prototype_map::part;
    use crate::replay::{SimState, state_hash};
    use crate::soldiers::{Lineup, Soldier};

    const A: UnitId = UnitId(1);
    const B: UnitId = UnitId(2);
    const C: CivilianId = CivilianId(1);
    const PACK: Item = Item::Backpack(Backpack::MedicalPack);
    const TREAT: Command = Command::HealCivilian {
        unit: A,
        civilian: C,
    };

    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }

    /// A corridor: a civilian, the medic, a second agent and an enemy at the far end.
    fn scene() -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(8, 1, 1);
        for x in 0..8 {
            map.place(at(x), part(PartKind::Floor, Material::Wood, None, 0));
        }
        let mut b = Battle::with_civilians(
            vec![
                Unit::new(A, Side::Squad, at(1), 10, 10),
                Unit::new(B, Side::Squad, at(2), 10, 9),
                Unit::new(UnitId(10), Side::Enemy, at(7), 8, 1),
            ],
            vec![Civilian::new(C, at(0), Affiliation::Public)],
        );
        let mut squad = [1, 2].map(|id| Some(Soldier::green(id)));
        if let Some(b) = &mut squad[1] {
            b.toughness = 2;
        }
        let mut kits = [Loadout::default(); crate::soldiers::FIELD_SIZE];
        kits[0] = Loadout::default().with(PACK);
        b.deploy(Lineup::checked(squad).unwrap().with_loadouts(kits));
        b.count_gear();
        (b, map.build())
    }

    #[test]
    fn a_treated_civilian_is_well_but_the_injury_still_counts() {
        let (mut b, mut g) = scene();
        assert_eq!(b.check(&g, TREAT), Err(BattleError::Unavailable), "unhurt");
        b.crowd.injure(&[at(0)], at(1), CIVILIAN_HP - 1);
        let hurt = (b.crowd.harm_cost(), b.crowd.harm_scrutiny());
        assert!(hurt.0 > 0 && hurt.1 > 0);
        let hash =
            |b: &Battle, g: &TileGrid| state_hash(&SimState::mission(g.clone(), 0, b.clone(), 0));
        let before = hash(&b, &g);
        b.apply(&mut g, TREAT).unwrap();
        let patient = *b.crowd.get(C).unwrap();
        assert_eq!(patient.hp(), CIVILIAN_HP);
        assert!(patient.is_hurt());
        assert_eq!((b.crowd.harm_cost(), b.crowd.harm_scrutiny()), hurt);
        assert_ne!(hash(&b, &g), before);
        assert_eq!(b.unit(A).unwrap().pack_uses(), PACK_USES - 1);

        // First aid is for anyone who is down.
        b.crowd.injure(&[at(0)], at(1), CIVILIAN_HP);
        assert!(b.crowd.get(C).unwrap().down().is_some());
        assert_eq!(b.check(&g, TREAT), Err(BattleError::Unavailable));
    }

    #[test]
    fn a_tough_agent_heals_past_ten_and_a_downed_one_needs_first_aid() {
        let (mut b, mut g) = scene();
        let order = Command::Heal { unit: A, target: B };
        assert_eq!(b.unit(B).unwrap().full_hp(), 12);
        b.units[1].0.hp = 9;
        b.apply(&mut g, order).unwrap();
        assert_eq!(b.unit(B).unwrap().hp(), 12);
        b.lethal(B, &mut ActionEffects::default());
        assert_eq!(b.check(&g, order), Err(BattleError::Unavailable));
    }

    #[test]
    fn a_dropped_pack_keeps_the_treatments_it_had() {
        let (mut b, mut g) = scene();
        b.crowd.injure(&[at(0)], at(1), 1);
        b.apply(&mut g, TREAT).unwrap();
        b.apply(&mut g, Command::EndTurn).unwrap();
        b.remove(A, &mut ActionEffects::default());
        let left = |b: &Battle| {
            let packs = b.dropped().iter().filter(|d| d.item == PACK);
            packs.map(|d| (d.at, d.points)).collect::<Vec<_>>()
        };
        assert_eq!(left(&b), [(at(1), u16::from(PACK_USES) - 1)]);
        let take = Command::Take {
            unit: B,
            at: at(1),
            item: PACK,
        };
        assert!(b.takings(B, at(1)).contains(&take));
        b.apply(&mut g, take).unwrap();
        let taker = b.unit(B).unwrap();
        assert_eq!(taker.backpack(), Backpack::MedicalPack);
        assert_eq!(taker.pack_uses(), PACK_USES - 1);
        assert!(left(&b).is_empty());
    }

    #[test]
    fn a_jammer_goes_quiet_when_its_wearer_goes_down() {
        let (mut b, _) = scene();
        b.units[1]
            .0
            .equip(Loadout::default().with(Item::Backpack(Backpack::Jammer)));
        assert_eq!(b.jammers(), [at(2)]);
        assert!(b.camera_jammed(at(2 + JAM_RADIUS)) && !b.camera_jammed(at(3 + JAM_RADIUS)));
        assert!(!b.camera_jammed(GridPos { z: 1, ..at(2) }), "another floor");
        b.lethal(B, &mut ActionEffects::default());
        assert!(b.jammers().is_empty());
    }
}
