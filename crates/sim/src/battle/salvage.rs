//! Gear on the floor (ADR 0024). Whoever dies drops what they carry. An agent can take it,
//! and at the end it comes home only if the squad holds the field or carries it out.
use super::*;
use crate::equipment::{Item, Loadout, Pouch};
use crate::soldiers::SoldierId;
use std::collections::BTreeMap;

pub const TAKE_AP: u16 = 1;

/// One item lying on a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped {
    pub at: GridPos,
    /// As the stores count it (`Item::stored`).
    pub item: Item,
    /// What a suit still stops, the shots left in a cell carbine or the
    /// treatments left in a medical pack. Zero for the rest.
    pub points: u16,
}

impl Dropped {
    /// A suit with nothing left in it can come home, but nobody puts it on.
    pub fn is_worn_out(self) -> bool {
        matches!(self.item, Item::Armour(_)) && self.points == 0
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Salvage {
    floor: Vec<Dropped>,
    /// Belt items used up. They come back free for now, so they are not losses.
    used: Vec<Belt>,
}

/// What the mission did to the Bureau's stores.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GearReport {
    pub regarded: Vec<SoldierId>,
    pub breaches: Vec<GridPos>,
    pub replacements: u32,
    pub repairs: u32,
    /// How many more or fewer of each item came back than went out.
    pub changes: BTreeMap<Item, i32>,
    /// What each surviving agent went out with and no longer had at the end.
    pub parted: Vec<(SoldierId, Item)>,
}

impl Unit {
    /// Whether it can take `item` at all.
    pub fn has_room(&self, item: Item) -> bool {
        self.loadout.is_some_and(|kit| kit.has_room(item))
    }

    /// Everything this unit would drop, with the points left on a suit. An enemy's suit
    /// with no points left is scrap.
    fn gear(&self) -> Vec<(Item, u16)> {
        let Some(kit) = self.loadout else {
            let gun = self.weapon.and_then(Item::of_weapon).map(|gun| (gun, 0));
            let suit = (self.armour > 0).then_some((Item::Armour(self.worn), self.armour));
            let belt = self.belt().map(|item| (Item::Belt(Pouch::First, item), 0));
            let hammer = Item::Secondary(crate::equipment::Secondary::Hammer);
            let tool = self.hammer.then_some((hammer, 0));
            return gun
                .into_iter()
                .chain(suit)
                .chain(belt)
                .chain(tool)
                .collect();
        };
        let carried = Loadout {
            belt: self.belt,
            ..kit
        };
        carried
            .items()
            .into_iter()
            .filter(|item| item.is_dropped())
            .map(|item| match item {
                Item::Armour(_) => (item, self.armour),
                Item::Main(_) => (item, self.charge.map_or(0, u16::from)),
                Item::Backpack(_) => (item, self.pack_uses.into()),
                _ => (item.stored(), 0),
            })
            .collect()
    }

    /// Put `item` in its slot. Returns what was there, and then whatever a heavy gun pushed off
    /// the belt.
    fn swap(&mut self, item: Item, points: u16) -> Vec<(Item, u16)> {
        let Some(kit) = self.loadout else {
            return Vec::new();
        };
        let old = match item {
            Item::Belt(pouch, _) => Item::Belt(pouch, self.belt_slot(pouch)),
            _ => kit.item(item.slot()),
        };
        let kit = kit.with(item);
        let mut pushed = None;
        let left = match item {
            Item::Main(main) => {
                let left = self.charge.map_or(0, u16::from);
                self.hold(main.weapon(), u8::try_from(points).unwrap_or(u8::MAX));
                if main.fills_belt() {
                    let kind = std::mem::take(&mut self.belt[Pouch::Second as usize]);
                    pushed = Some((Item::Belt(Pouch::Second, kind), 0));
                }
                left
            }
            Item::Secondary(_) => 0,
            Item::Armour(armour) => {
                self.heavy_armour = armour.is_heavy();
                std::mem::replace(&mut self.armour, points)
            }
            Item::Belt(pouch, kind) => {
                self.belt[pouch as usize] = kind;
                0
            }
            Item::Backpack(_) => {
                let uses = u8::try_from(points).unwrap_or(u8::MAX);
                std::mem::replace(&mut self.pack_uses, uses).into()
            }
            Item::Helmet(_) => 0,
        };
        self.loadout = Some(kit);
        std::iter::once((old, left))
            .chain(pushed)
            .filter(|(item, _)| item.is_dropped())
            .collect()
    }
}

impl Battle {
    /// The same fight with this rule on.
    pub fn with_salvage(mut self) -> Self {
        self.count_gear();
        self
    }

    /// Dispatches from before this rule leave nothing on the floor and lose nothing.
    pub(crate) fn count_gear(&mut self) {
        self.salvage = Some(Salvage::default());
    }

    /// Whether the dead leave their gear in this fight.
    pub fn leaves_gear(&self) -> bool {
        self.salvage.is_some()
    }

    /// Everyone who died, where they fell.
    pub fn fallen(&self) -> &[Unit] {
        &self.fallen
    }

    /// The body of a unit that is no longer alive.
    pub fn body(&self, id: UnitId) -> Option<&Unit> {
        let mut bodies = self.fallen.iter().rev();
        bodies.find(|u| u.id == id && self.unit(id).is_none())
    }

    /// Everything on the floor, oldest first.
    pub fn dropped(&self) -> &[Dropped] {
        self.salvage.as_ref().map_or(&[], |s| &s.floor)
    }

    pub(super) fn gear_on_floor(&mut self) -> impl Iterator<Item = &mut Dropped> {
        self.salvage.iter_mut().flat_map(|s| &mut s.floor)
    }

    /// The orders that take each thing on `at`: one for each item, or one for each belt slot
    /// if both are full. Reach and AP are not checked.
    pub fn takings(&self, unit: UnitId, at: GridPos) -> Vec<Command> {
        let Some(actor) = self.unit(unit).filter(|u| u.loadout.is_some()) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for lying in self.dropped().iter().filter(|d| d.at == at) {
            if !lying.is_worn_out() && !found.contains(&lying.item) {
                found.push(lying.item);
            }
        }
        found
            .into_iter()
            .flat_map(|item| match item {
                Item::Belt(_, kind) => {
                    let free = |&p: &Pouch| actor.belt_slot(p) == Belt::None;
                    let fits = |&p: &Pouch| actor.has_room(Item::Belt(p, kind));
                    let pouches: Vec<_> = Pouch::ALL.into_iter().filter(fits).collect();
                    let slots = match pouches.iter().copied().find(free) {
                        Some(pouch) => vec![pouch],
                        None => pouches,
                    };
                    slots.into_iter().map(|p| Item::Belt(p, kind)).collect()
                }
                _ => vec![item],
            })
            .map(|item| Command::Take { unit, at, item })
            .collect()
    }

    /// Take `item` from `at` into its slot, and leave there what the slot held.
    pub(super) fn take(
        &mut self,
        grid: &TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
        item: Item,
    ) -> Result<(), BattleError> {
        let (from, left) = self.terrain_actor(id, TAKE_AP * UNITS_PER_AP)?;
        let reach = from == at
            || (from.z == at.z
                && in_melee_reach(grid, from, at)
                && grid.rail_to(from, at).is_none());
        if !reach {
            return Err(BattleError::NotAdjacent);
        }
        let floor = self.salvage.as_mut().map(|s| &mut s.floor);
        let floor = floor.ok_or(BattleError::Unavailable)?;
        // The best of several suits.
        let (i, lying) = floor
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, d)| d.at == at && d.item == item.stored() && !d.is_worn_out())
            .max_by_key(|&(i, d)| (d.points, std::cmp::Reverse(i)))
            .ok_or(BattleError::Unavailable)?;
        let (unit, _) = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id && u.has_room(item))
            .ok_or(BattleError::Unavailable)?;
        let old = unit.swap(item, lying.points);
        floor.remove(i);
        floor.extend(old.iter().map(|&(item, points)| Dropped {
            at,
            item: item.stored(),
            points,
        }));
        self.set_ap(id, left);
        self.face(id, from, at);
        e.events.push(Event::Took {
            unit: id,
            item,
            left: old.first().map(|&(item, _)| item),
        });
        Ok(())
    }

    /// The gear of a unit that is about to leave the map dead.
    pub(super) fn drop_gear(&mut self, id: UnitId, e: &mut ActionEffects) {
        // A visiting crew takes care of its own.
        let ours = |u: &&Unit| matches!(u.side, Side::Squad | Side::Enemy);
        let Some(unit) = self.unit(id).filter(ours) else {
            return;
        };
        let (at, gear) = (unit.pos, unit.gear());
        let Some(salvage) = self.salvage.as_mut().filter(|_| !gear.is_empty()) else {
            return;
        };
        salvage.floor.extend(
            gear.into_iter()
                .map(|(item, points)| Dropped { at, item, points }),
        );
        e.events.push(Event::DroppedGear { unit: id, at });
    }

    pub(super) fn note_used(&mut self, item: Belt) {
        if let Some(s) = &mut self.salvage {
            s.used.push(item);
        }
    }

    /// What came home against what went out, once the mission is over. `None` for a mission
    /// from before this rule.
    pub fn gear_report(&self) -> Option<GearReport> {
        let salvage = self.salvage.as_ref()?;
        let lineup = self.lineup?;
        let safe = &self.withdrawal.as_ref()?.safe;
        self.outcome()?;
        let held = self.holds_field();
        // Holding the field brings in the floor, the wounded and the captives.
        let present = self.units().filter(|u| {
            held && (u.side == Side::Squad || (u.side == Side::Enemy && u.down.is_some()))
        });
        let carried = safe.values().chain(present).flat_map(Unit::gear);
        let floor = salvage.floor.iter().filter(|_| held).map(|d| d.item);
        let used = salvage
            .used
            .iter()
            .map(|&kind| Item::Belt(Pouch::First, kind));
        let home = carried.map(|(item, _)| item).chain(floor).chain(used);

        let mut report = GearReport::default();
        if self.charter != 0 {
            report.replacements = salvage
                .used
                .iter()
                .filter(|&&kind| !Item::Belt(Pouch::First, kind).is_secret())
                .count() as u32;
            for (id, _) in lineup.seats() {
                if let Some(u) = safe.get(&id).or_else(|| self.unit(id).filter(|_| held))
                    && let Some(kit) = u.loadout()
                {
                    if u.regarded
                        && let Some(person) = lineup.at(id)
                    {
                        report.regarded.push(person.id);
                    }
                    report.repairs += u32::from(kit.armour.points().saturating_sub(u.armour()));
                }
            }
        }
        for item in home {
            *report.changes.entry(item).or_default() += 1;
        }
        for (seat, soldier) in lineup.seats() {
            let Some(issued) = lineup.loadout(seat) else {
                continue;
            };
            let back = safe
                .get(&seat)
                .or_else(|| self.unit(seat).filter(|_| held))
                .and_then(Unit::loadout);
            for item in issued.items().into_iter().filter(|item| item.is_dropped()) {
                *report.changes.entry(item.stored()).or_default() -= 1;
                if back.is_some_and(|kit| !kit.carries(item)) {
                    report.parted.push((soldier.id, item));
                }
            }
        }
        report.changes.retain(|_, change| *change != 0);
        Some(report)
    }

    pub(super) fn encode_salvage(&self, h: &mut crate::replay::Fnv1a) {
        let Some(s) = &self.salvage else { return };
        if s.floor.is_empty() && s.used.is_empty() {
            return;
        }
        h.write_u64(0x5341_4C56);
        h.write_u64(s.floor.len() as u64);
        for d in &s.floor {
            for v in [d.at.x, d.at.y, d.at.z.into(), d.points] {
                h.write_u64(v.into());
            }
            h.write_u64(d.item.code());
        }
        h.write_u64(s.used.len() as u64);
        for item in &s.used {
            h.write_u64(*item as u64);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equipment::{Armour, MainWeapon, Secondary};
    use crate::grid::{Material, TileGridBuilder};
    use crate::issue::{Grade, Kit, Signature};
    use crate::prototype_map::part;
    use crate::replay::{self, SimState, state_hash};
    use crate::soldiers::{Lineup, Soldier};

    const A: UnitId = UnitId(1);
    const B: UnitId = UnitId(2);
    const E: UnitId = UnitId(10);
    const RIFLE: Item = Item::Main(MainWeapon::MarksmanRifle);
    const CARBINE: Item = Item::Main(MainWeapon::Carbine);
    const PLATE: Item = Item::Armour(Armour::Plate);
    const CHARGE: Item = Item::Belt(Pouch::First, Belt::BreachingCharge);
    const CANISTER: Item = Item::Belt(Pouch::First, Belt::SteamCanister);

    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }

    /// A corridor with an exit at the west end. A carries the ordinary issue, B a rifle,
    /// plate and a charge. The enemy at the far end has a rifle and plate.
    fn scene() -> (Battle, TileGrid) {
        let mut map = TileGridBuilder::new(8, 1, 1);
        for x in 0..8 {
            map.place(at(x), part(PartKind::Floor, Material::Wood, None, 0));
        }
        map.exit(at(0));
        let grid = map.build();
        let enemy = Unit::new(E, Side::Enemy, at(7), 8, 1);
        let mut b = Battle::new(vec![
            Unit::new(A, Side::Squad, at(1), 10, 10),
            Unit::new(B, Side::Squad, at(2), 10, 9),
            enemy.with_kit(Kit::Plated, Grade::House),
        ]);
        b.units[2].0.weapon = Some(crate::ranged::MARKSMAN_RIFLE);
        let mut kits = [Loadout::default(); crate::soldiers::FIELD_SIZE];
        kits[1] = Loadout {
            main: MainWeapon::MarksmanRifle,
            armour: Armour::Plate,
            belt: [Belt::BreachingCharge, Belt::None],
            ..Loadout::default()
        };
        let squad = [1, 2].map(|id| Some(Soldier::green(id)));
        b.deploy(Lineup::checked(squad).unwrap().with_loadouts(kits));
        b.enable_extraction(&grid, None);
        b.count_gear();
        (b, grid)
    }

    fn kill(b: &mut Battle, id: UnitId) -> Vec<Event> {
        let mut e = ActionEffects::default();
        b.remove(id, &mut e);
        e.events
    }

    fn floor(b: &Battle) -> Vec<Item> {
        b.dropped().iter().map(|d| d.item).collect()
    }

    fn take(item: Item) -> Command {
        Command::Take {
            unit: A,
            at: at(2),
            item,
        }
    }

    fn changes(b: &Battle) -> Vec<(Item, i32)> {
        b.gear_report().unwrap().changes.into_iter().collect()
    }

    #[test]
    fn the_dead_drop_what_they_still_carry_and_the_wounded_keep_theirs() {
        let (mut b, _) = scene();
        b.units[1].0.belt[0] = Belt::None;
        b.units[1].0.armour = 1;
        b.lethal(B, &mut ActionEffects::default());
        assert!(b.unit(B).unwrap().down().is_some());
        assert!(b.dropped().is_empty());
        let events = kill(&mut b, B);
        assert!(events.contains(&Event::DroppedGear { unit: B, at: at(2) }));
        // The body stays where it fell and takes no part.
        assert_eq!(b.body(B).map(Unit::pos), Some(at(2)));
        assert!(b.unit(B).is_none() && b.occupant(at(2)).is_none());
        let knife = Item::Secondary(Secondary::Knife);
        assert_eq!(floor(&b), [RIFLE, knife, PLATE]);
        assert_eq!(b.dropped()[2].points, 1);
        assert!(b.dropped().iter().all(|d| d.at == at(2)));
    }

    #[test]
    fn an_enemy_drops_its_gun_and_its_suit_unless_the_suit_is_shot_through() {
        for (points, expected) in [(2, vec![RIFLE, PLATE]), (0, vec![RIFLE])] {
            let (mut b, _) = scene();
            b.units[2].0.armour = points;
            kill(&mut b, E);
            assert_eq!(floor(&b), expected);
        }
        let (mut b, _) = scene();
        b.units[2].0 = Unit::new(E, Side::Enemy, at(7), 8, 1).with_kind(UnitKind::Silt);
        assert_eq!(kill(&mut b, E), [Event::Killed { unit: E }]);
        assert!(b.dropped().is_empty());
    }

    /// A patrol's own item (ADR 0022) is loot if nobody used it.
    #[test]
    fn a_signature_item_drops_unless_it_was_used() {
        let tonic = Item::Belt(Pouch::First, Belt::Tonic);
        for (item, loot) in [
            (Signature::Hammer, Item::Secondary(Secondary::Hammer)),
            (Signature::Tonic, tonic),
        ] {
            let (mut b, _) = scene();
            let me = Unit::new(E, Side::Enemy, at(7), 8, 1);
            b.units[2].0 = me.with_signature(item);
            kill(&mut b, E);
            assert_eq!(floor(&b), [loot]);
        }
    }

    #[test]
    fn taking_gear_costs_one_ap_and_leaves_the_old_item_on_the_same_tile() {
        let (mut b, mut g) = scene();
        kill(&mut b, B);
        let ap = b.ap(A);
        b.apply(&mut g, take(RIFLE)).unwrap();
        assert_eq!(u16::from(ap - b.ap(A)), TAKE_AP);
        let agent = b.unit(A).unwrap();
        assert_eq!(agent.weapon(), Some(crate::ranged::MARKSMAN_RIFLE));
        assert_eq!(agent.loadout().unwrap().main, MainWeapon::MarksmanRifle);
        assert_eq!(b.dropped().last().unwrap().item, CARBINE);
        assert_eq!(b.dropped().last().unwrap().at, at(2));
        // A suit keeps the points it has left, and so does the one taken off.
        b.units[0].0.armour = 1;
        let plate = b.dropped().iter().position(|d| d.item == PLATE).unwrap();
        b.salvage.as_mut().unwrap().floor[plate].points = 4;
        b.apply(&mut g, take(PLATE)).unwrap();
        let agent = b.unit(A).unwrap();
        assert_eq!((agent.suit(), agent.armour()), (Armour::Plate, 4));
        assert!(agent.heavy_armour);
        let vest = b.dropped().last().unwrap();
        assert_eq!((vest.item, vest.points), (Item::Armour(Armour::Vest), 1));
        assert_eq!(b.check(&g, take(RIFLE)), Err(BattleError::Unavailable));
    }

    #[test]
    fn a_belt_item_fills_a_free_slot_or_swaps_with_either() {
        let (mut b, mut g) = scene();
        kill(&mut b, B);
        let second = Item::Belt(Pouch::Second, Belt::BreachingCharge);
        let charges = |b: &Battle| {
            let belt = |c: &Command| {
                matches!(
                    c,
                    Command::Take {
                        item: Item::Belt(..),
                        ..
                    }
                )
            };
            let all = b.takings(A, at(2)).into_iter().filter(belt);
            all.collect::<Vec<_>>()
        };
        assert_eq!(charges(&b), [take(second)]);
        b.units[0].0.belt[1] = Belt::SteamCanister;
        assert_eq!(charges(&b), [take(CHARGE), take(second)]);
        b.units[0].0.belt[1] = Belt::None;
        b.apply(&mut g, take(second)).unwrap();
        let agent = b.unit(A).unwrap();
        assert!(agent.holds(Belt::BreachingCharge) && agent.holds(Belt::SteamCanister));
        assert!(!floor(&b).contains(&CHARGE) && !floor(&b).contains(&CANISTER));
    }

    #[test]
    fn taking_gear_needs_reach_free_hands_and_a_suit_worth_wearing() {
        let (mut b, mut g) = scene();
        kill(&mut b, E);
        let far = Command::Take {
            unit: A,
            at: at(7),
            item: RIFLE,
        };
        assert_eq!(b.check(&g, far), Err(BattleError::NotAdjacent));
        b.units[1].0.armour = 0;
        kill(&mut b, B);
        assert_eq!(b.check(&g, take(PLATE)), Err(BattleError::Unavailable));
        assert!(!b.takings(A, at(2)).contains(&take(PLATE)));
        b.set_ap(A, Ap::empty());
        assert_eq!(b.check(&g, take(RIFLE)), Err(BattleError::NotEnoughAp));

        let (mut b, _) = scene();
        kill(&mut b, E);
        b.lethal(B, &mut ActionEffects::default());
        let carry = Command::CarryAgent { unit: A, target: B };
        b.apply(&mut g, carry).unwrap();
        b.salvage.as_mut().unwrap().floor[0].at = at(1);
        let here = Command::Take {
            unit: A,
            at: at(1),
            item: RIFLE,
        };
        assert_eq!(b.check(&g, here), Err(BattleError::HandsFull));
    }

    #[test]
    fn holding_the_field_brings_everything_home() {
        let (mut b, mut g) = scene();
        kill(&mut b, B);
        kill(&mut b, E);
        b.apply(&mut g, Command::Secure { unit: A }).unwrap();
        // B's gear came back, so only the enemy's is new.
        assert_eq!(changes(&b), [(RIFLE, 1), (PLATE, 1)]);
        assert_eq!(b.gear_report().unwrap().parted, []);
    }

    #[test]
    fn a_captives_gear_comes_in_with_them() {
        let (mut b, mut g) = scene();
        b.knock_out(E, &mut ActionEffects::default());
        b.apply(&mut g, Command::Secure { unit: A }).unwrap();
        assert_eq!(changes(&b), [(RIFLE, 1), (PLATE, 1)]);
    }

    #[test]
    fn leaving_the_field_loses_what_nobody_carries_out() {
        let leave = |b: &mut Battle, g: &mut TileGrid| {
            b.apply(g, Command::Move { unit: A, to: at(0) }).unwrap();
            b.apply(g, Command::Extract { unit: A }).unwrap();
            assert_eq!(b.outcome(), Some(Outcome::EnemyWon));
        };
        let knife = Item::Secondary(Secondary::Knife);
        // A dead agent and a missing one cost the same.
        for dead in [true, false] {
            let (mut b, mut g) = scene();
            if dead {
                kill(&mut b, B);
            } else {
                b.lethal(B, &mut ActionEffects::default());
            }
            leave(&mut b, &mut g);
            let all = [(RIFLE, -1), (knife, -1), (PLATE, -1), (CHARGE, -1)];
            assert_eq!(changes(&b), all);
        }
        // Take the rifle, and the carbine stays behind instead.
        let (mut b, mut g) = scene();
        kill(&mut b, B);
        b.apply(&mut g, take(RIFLE)).unwrap();
        leave(&mut b, &mut g);
        let rest = [(CARBINE, -1), (knife, -1), (PLATE, -1), (CHARGE, -1)];
        assert_eq!(changes(&b), rest);
        let report = b.gear_report().unwrap();
        assert_eq!(report.parted, [(SoldierId(1), CARBINE)]);
    }

    #[test]
    fn a_used_belt_item_is_not_a_loss() {
        let (mut b, mut g) = scene();
        let throw = Command::Throw { unit: A, at: at(4) };
        b.apply(&mut g, throw).unwrap();
        kill(&mut b, A);
        kill(&mut b, E);
        b.salvage.as_mut().unwrap().floor.clear();
        b.apply(&mut g, Command::Abandon { unit: B }).unwrap_err();
        b.apply(&mut g, Command::Secure { unit: B }).unwrap();
        assert!(!changes(&b).iter().any(|&(item, _)| item == CANISTER));
    }

    #[test]
    fn gear_on_the_floor_is_state_and_an_older_dispatch_has_none() {
        let (b, g) = scene();
        let start = SimState::mission(g.clone(), 1, b.clone(), 0);
        let mut old = b.clone();
        old.salvage = None;
        let hash = |b: &Battle| state_hash(&SimState::mission(g.clone(), 1, b.clone(), 0));
        assert_eq!(hash(&b), hash(&old));
        kill(&mut old, B);
        assert!(old.dropped().is_empty());
        assert!(old.gear_report().is_none());
        let mut dead = b.clone();
        kill(&mut dead, B);
        assert_ne!(hash(&dead), hash(&old));
        // Each taking replays to the same state.
        let begin = SimState::mission(g.clone(), 1, dead, 0);
        let log = [replay::Command::Battle(take(RIFLE))];
        let end = replay::replay(begin.clone(), &log);
        assert_eq!(
            state_hash(&end),
            state_hash(&replay::replay(begin.clone(), &log))
        );
        assert_ne!(state_hash(&end), state_hash(&begin));
        assert_ne!(state_hash(&start), state_hash(&begin));
    }
}
