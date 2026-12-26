//! One displacement and landing rule for all terrain commands (ADR 0036).
use super::*;
use crate::grid::{Device, Fixture};
use crate::path::is_standable;

pub const SHOVE_AP: u16 = 2;
pub const STAND_AP: u16 = 1;
pub const PUNCH_TILES: u16 = 1;
pub const HAYMAKER_TILES: u16 = 2;
/// How hard an ordinary shove pushes, and one from an agent with muscle grafts (H6).
/// Weight takes one tile off either.
pub const SHOVE_TILES: u16 = 1;
pub const GRAFTED_SHOVE_TILES: u16 = 2;

/// Each recorded attempt keeps the rules it started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpactRules {
    Original,
    TwoTileFling,
    Current,
}

impl Unit {
    /// Equipment hook. Other bulky gear does not grant stability.
    pub fn with_heavy_armour(mut self) -> Self {
        self.heavy_armour = true;
        self
    }

    /// Whether anything can shove this unit or knock it off its feet.
    fn can_be_thrown(&self) -> bool {
        self.footprint == Footprint::Single && self.kind != UnitKind::Silt && !self.flies()
    }

    /// Natural weight and armour grant the same single level of resistance.
    pub fn knockback_distance(&self, force: u16) -> u16 {
        if !self.can_be_thrown() {
            return 0;
        }
        force.saturating_sub(u16::from(
            self.heavy_armour || matches!(self.kind, UnitKind::Vatborn | UnitKind::Borer),
        ))
    }
}

enum Step {
    Clear,
    Stop,
    Barrier,
    Collision(Option<UnitId>),
}
pub const SLAM_DAMAGE: u16 = 2;
pub const KNOCKBACK_MIN_RADIUS: u16 = 2;
pub const FALL_DAMAGE: [u16; 4] = [0, 2, 6, 12];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Landing {
    pub impact: GridPos,
    pub at: GridPos,
    pub levels: u8,
    pub effective_levels: u8,
    pub damage: u16,
}
pub fn fall_damage(levels: u8, deliberate: bool, pool: bool) -> u16 {
    FALL_DAMAGE[usize::from(effective_levels(levels, deliberate, pool))]
}
fn effective_levels(levels: u8, deliberate: bool, pool: bool) -> u8 {
    levels
        .saturating_sub(u8::from(deliberate) + u8::from(pool))
        .min(3)
}
pub fn beyond(from: GridPos, at: GridPos) -> Option<GridPos> {
    let away = |a: u16, b: u16| {
        b.checked_add_signed(match b.cmp(&a) {
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
        })
    };
    Some(GridPos {
        x: away(from.x, at.x)?,
        y: away(from.y, at.y)?,
        ..at
    })
}

impl Landing {
    fn strike(self, grid: &mut TileGrid) -> Damage {
        if self.damage > 0 && grid.get(self.impact).is_some_and(|p| p.blocks()) {
            grid.damage_chain(self.impact, self.damage)
        } else {
            Damage::default()
        }
    }
}

impl Battle {
    /// Where whoever goes over `hole` comes down, and how hard. A Breakfall agent lands as if
    /// from one storey fewer; `faller` is `None` for props and civilians.
    pub(super) fn landing(
        &self,
        g: &TileGrid,
        faller: Option<UnitId>,
        hole: GridPos,
        deliberate: bool,
        fits: impl Fn(GridPos) -> bool,
    ) -> Option<Landing> {
        if !g.in_bounds(hole) || g.get(hole).is_some() {
            return None;
        }
        let impact = (0..hole.z)
            .rev()
            .map(|z| GridPos { z, ..hole })
            .find(|p| g.get(*p).is_some())?;
        let levels = hole.z - impact.z;
        let rolls = faller.is_some_and(|id| self.trained(id, Knack::Breakfall));
        let effective_levels = effective_levels(levels, deliberate, g.permanent_pool(impact))
            .saturating_sub(u8::from(rolls));
        let damage = FALL_DAMAGE[usize::from(effective_levels)];
        let part = g.get(impact)?;
        let at = if self.occupied(impact) || part.blocks() && part.hp > damage {
            g.iter()
                .filter_map(|(q, _)| (q.z == impact.z && fits(q) && !self.occupied(q)).then_some(q))
                .min_by_key(|q| (q.x.abs_diff(impact.x) + q.y.abs_diff(impact.y), *q))?
        } else {
            impact
        };
        Some(Landing {
            impact,
            at,
            damage,
            levels,
            effective_levels,
        })
    }
    pub(super) fn hurt_at(&mut self, e: &mut ActionEffects, at: GridPos, damage: u16) {
        if damage == 0 {
            return;
        }
        if let Some(id) = self.occupant(at).map(Unit::id) {
            self.hurt_unit(e, id, damage);
        } else {
            self.crowd.impact(at, at, e.shoved, damage);
        }
    }
    pub(super) fn hurt_unit(&mut self, e: &mut ActionEffects, id: UnitId, damage: u16) {
        if damage > 0
            && let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
        {
            u.hp = u.hp.saturating_sub(u.through_hide(damage));
            if u.hp == 0 {
                self.lethal(id, e);
            }
        }
    }
    fn landing_effects(&mut self, e: &mut ActionEffects, land: Landing, impact: Damage) {
        e.record(self.round_number, None, impact);
        if land.levels >= 2 {
            e.acts.push(Act {
                at: land.impact,
                noise: Noise::Crash,
                seen: Vec::new(),
            });
        }
        self.hurt_at(e, land.impact, land.damage);
    }
    pub(super) fn relocate(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        from: GridPos,
        land: Landing,
    ) {
        let to = land.at;
        let id = self
            .units
            .iter()
            .find(|(u, _)| u.pos == from && u.down.is_none())
            .map(|(u, _)| u.id);
        if land.levels > 0 {
            self.landing_effects(e, land, land.strike(g));
        }
        e.events.push(Event::Displaced {
            from,
            to,
            damage: land.damage,
        });
        if let Some(id) = id {
            if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                u.pos = to;
                u.haymaker = None;
            }
            self.follow_passengers(id, to);
            e.events.push(Event::Moved { unit: id, to });
            self.hurt_at(e, to, land.damage);
            if self.unit(id).is_some_and(|u| u.down.is_none()) {
                let shock = Self::surface_status(g, to) == Some(Status::KnockedDown)
                    && !self.unit(id).is_some_and(Unit::is_insulated);
                let hard_fall = if self.impact_rules == ImpactRules::Original {
                    matches!(land.effective_levels, 1 | 2)
                } else {
                    land.effective_levels >= 2
                };
                // A Borer lands on its back from any height, and rolls over (ADR 0059).
                let flipped =
                    land.levels > 0 && self.unit(id).is_some_and(|u| u.kind == UnitKind::Borer);
                if shock || (hard_fall && !flipped) {
                    let _ = self.record_knockdown(e, id);
                } else if flipped || land.effective_levels == 1 {
                    self.lay_prone(e, id);
                }
                if Self::surface_status(g, to) == Some(Status::Burning) {
                    let _ = self.add_condition(id, Status::Burning, BURN_TURNS);
                }
            }
        } else {
            self.crowd.displace(from, to);
            if land.damage > 0 || Self::surface_status(g, to).is_some() {
                self.crowd.impact(to, from, e.shoved, land.damage.max(1));
            }
        }
    }
    /// How far `force` moves whoever stands at `at`. Blast displacement has one tile of it.
    fn push_distance(&self, at: GridPos, force: u16) -> u16 {
        if !self.movable(at) {
            return 0;
        }
        match self.occupant(at) {
            Some(u) if self.impact_rules == ImpactRules::Current => u.knockback_distance(force),
            _ => force,
        }
    }
    fn can_push(&self, at: GridPos) -> bool {
        self.push_distance(at, 1) > 0
    }
    fn movable(&self, at: GridPos) -> bool {
        self.units().any(|u| {
            u.pos == at && u.can_be_thrown() && u.down.is_none() && !self.is_knocked_down(u.id)
        }) || self
            .crowd
            .present()
            .iter()
            .any(|c| c.pos() == at && c.down().is_none())
    }
    pub(super) fn clear_prone(&mut self, id: UnitId) {
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.conditions.retain(|c| c.status != Status::Prone);
        }
    }

    pub(super) fn lay_prone(&mut self, e: &mut ActionEffects, id: UnitId) {
        if self
            .unit(id)
            .is_some_and(|u| u.down.is_none() && u.can_be_thrown())
            && !self.is_knocked_down(id)
            && !self.has_status(id, Status::Prone)
        {
            self.drop_agent(id);
            self.set_watch(id, 0);
            self.set_haymaker(id, None);
            self.clear_kneel(id);
            let _ = self.add_condition(id, Status::Prone, 1);
            e.events.push(Event::Prone { unit: id });
            self.practise(id, Knack::Breakfall);
        }
    }

    pub(super) fn stand_if_ready(&mut self, id: UnitId, e: &mut ActionEffects) {
        if self.has_status(id, Status::Prone)
            && let Some(ap) = self.ap_of(id).spend(STAND_AP * UNITS_PER_AP)
        {
            self.set_ap(id, ap);
            self.clear_prone(id);
            e.events.push(Event::Stood { unit: id });
        }
    }

    /// A fling follows the contact direction until a fall, collision or hazard stops it.
    pub(super) fn fling(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        attacker: GridPos,
        id: UnitId,
        tiles: u16,
    ) {
        let mut previous = attacker;
        for _ in 0..tiles {
            let Some(from) = self.unit(id).map(Unit::pos).filter(|p| self.movable(*p)) else {
                return;
            };
            let Some(to) = beyond(previous, from).filter(|p| g.in_bounds(*p)) else {
                break;
            };
            let step = self.force(g, e, from, to);
            // A haymaker can send a single victim two cells. It is one deed.
            if previous == attacker && self.unit(id).is_some_and(|u| u.pos != from) {
                self.practise(id, Knack::Counterweight);
            }
            match step {
                Step::Clear => previous = from,
                Step::Stop => return,
                Step::Collision(other) => {
                    if let Some(other) = other {
                        self.trip(e, other);
                    }
                    break;
                }
                Step::Barrier => {
                    if self.unit(id).is_some_and(|u| u.down.is_none()) {
                        self.topple(e, id);
                    }
                    return;
                }
            }
        }
        self.trip(e, id);
    }

    /// A close shotgun blast drives its target straight back. Armour stops the shot, not this.
    pub(super) fn drive_back(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        shooter: GridPos,
        id: UnitId,
        tiles: u16,
    ) {
        for _ in 0..tiles {
            let Some(from) = self.unit(id).map(Unit::pos) else {
                return;
            };
            let Some(to) = beyond(shooter, from).filter(|p| g.in_bounds(*p)) else {
                return;
            };
            if self.push_distance(from, tiles) == 0
                || !matches!(self.force(g, e, from, to), Step::Clear)
            {
                return;
            }
        }
    }

    fn force(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        from: GridPos,
        to: GridPos,
    ) -> Step {
        if !self.movable(from) || self.braced(g, from) {
            return Step::Stop;
        }
        if let Some(id) = self.occupant(from).map(Unit::id) {
            self.clear_kneel(id);
        }
        let rail = g.rail_to(from, to);
        let corner = crate::path::corner_blocked(g, from, to);
        let block = if corner {
            GridPos { x: to.x, ..from }
        } else {
            to
        };
        let slammed = rail.is_some()
            || corner
            || self.occupied(to)
            || !g.in_bounds(to)
            || g.get(to).is_some_and(|c| c.blocks());
        if slammed {
            e.events.push(Event::Slam {
                at: from,
                damage: SLAM_DAMAGE,
            });
            self.hurt_at(e, from, SLAM_DAMAGE);
            if let Some(q) = rail {
                let damage = g.strike_rail(from, q, SLAM_DAMAGE);
                e.part_damage(q, None, damage);
                if g.rail_to(from, to).is_some() {
                    return Step::Barrier;
                }
            } else if self.occupied(block) {
                let other = self.occupant(block).map(Unit::id);
                self.hurt_at(e, block, SLAM_DAMAGE);
                return Step::Collision(other);
            } else {
                e.record(self.round_number, None, g.damage_chain(block, SLAM_DAMAGE));
                if corner || !is_standable(g, to) {
                    return Step::Barrier;
                }
            }
            if !self.movable(from) {
                return Step::Barrier;
            }
        }
        if is_standable(g, to) && !self.occupied(to) {
            self.relocate(
                g,
                e,
                from,
                Landing {
                    at: to,
                    impact: to,
                    levels: 0,
                    effective_levels: 0,
                    damage: 0,
                },
            );
            if slammed { Step::Barrier } else { Step::Clear }
        } else if let Some(land) =
            self.landing(g, self.occupant(from).map(Unit::id), to, false, |q| {
                is_standable(g, q)
            })
        {
            self.relocate(g, e, from, land);
            Step::Stop
        } else {
            Step::Stop
        }
    }
    pub(super) fn terrain_actor(
        &self,
        id: UnitId,
        cost: u16,
    ) -> Result<(GridPos, Ap), BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        let u = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if u.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        Ok((
            u.pos,
            self.ap_of(id).spend(cost).ok_or(BattleError::NotEnoughAp)?,
        ))
    }
    pub(super) fn shove(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        (at, aim): (GridPos, Option<GridPos>),
        hit: bool,
    ) -> Result<(), BattleError> {
        let (from, ap) = self.terrain_actor(id, SHOVE_AP * UNITS_PER_AP)?;
        if at.z != from.z || !in_melee_reach(g, from, at) {
            return Err(BattleError::NotAdjacent);
        }
        let to = aim
            .or_else(|| beyond(from, at))
            .filter(|p| g.in_bounds(*p))
            .ok_or(BattleError::OffMap)?;
        let force = if self.unit(id).is_some_and(Unit::grafted) {
            GRAFTED_SHOVE_TILES
        } else {
            SHOVE_TILES
        };
        if matches!(g.device(at), Some(Device::Cart | Device::Barrel)) {
            if g.rail_to(at, to).is_some()
                || crate::path::corner_blocked(g, at, to)
                || self.occupied(to)
            {
                return Err(BattleError::Blocked);
            }
            let land = self.landing(g, None, to, false, |q| g.can_hold_prop(q));
            let end = land.map_or(to, |l| l.at);
            if let Some(l) = land {
                // A broken obstruction can leave rubble, fire or flood water.
                // Only commit its damage if the object can land afterwards.
                let mut board = g.clone();
                let impact = l.strike(&mut board);
                if !board.slide(at, end) {
                    return Err(BattleError::Blocked);
                }
                *g = board;
                self.landing_effects(e, l, impact);
                if l.damage > 0 {
                    e.record(self.round_number, None, g.damage_chain(end, l.damage));
                }
            } else if !g.slide(at, end) {
                return Err(BattleError::Blocked);
            }
            self.moved_cover(id);
            e.events.push(Event::Displaced {
                from: at,
                to: end,
                damage: land.map_or(0, |l| l.damage),
            });
        } else if self.braced(g, at) || self.push_distance(at, force) == 0 {
            return Err(if self.movable(at) {
                BattleError::ResistsShove
            } else {
                BattleError::Unavailable
            });
        } else if hit {
            e.shoved = self
                .crowd
                .present()
                .iter()
                .find(|c| c.pos() == at)
                .map(Civilian::id);
            let foe = (self.occupant(at).filter(|u| u.side == Side::Enemy)).map(|u| (u.id, u.hp));
            let first = e.events.len();
            // A wall, a drop or a second body ends the push early.
            let (mut from, mut to) = (at, Some(to));
            for _ in 0..self.push_distance(at, force) {
                let Some(next) = to else { break };
                if !matches!(self.force(g, e, from, next), Step::Clear) {
                    break;
                }
                to = beyond(from, next).filter(|p| g.in_bounds(*p));
                from = next;
            }
            e.shoved = None;
            if let Some((foe, hp)) = foe {
                // Into something, or off a ledge.
                let unharmed = |u: &Unit| u.down.is_none() && u.hp == hp && u.pos.z == at.z;
                if !self.unit(foe).is_some_and(unharmed) {
                    self.practise(id, Knack::Judo);
                }
                if self.unit(id).is_some_and(|u| u.has_knack(Knack::Bouncer)) {
                    self.trip(e, foe);
                }
                self.practise(id, Knack::Bouncer);
                if e.events[first..]
                    .iter()
                    .any(|event| matches!(event, Event::Slam { .. }))
                {
                    self.practise(id, Knack::FollowThrough);
                }
                if self.trained(id, Knack::FollowThrough) && !self.occupied(at) {
                    self.field_skills.advance.insert(id, at);
                }
            }
        } else {
            e.events.push(Event::TerrainMiss { unit: id, at });
        }
        self.set_ap(id, ap);
        face_target(&mut self.units, id, from, at);
        e.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        Ok(())
    }
    pub(super) fn break_rail(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        deck: GridPos,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let (from, ap) = self.terrain_actor(id, u16::from(ATTACK_AP) * UNITS_PER_AP)?;
        if from != deck && (from.z != deck.z || !in_melee_reach(g, from, deck)) {
            return Err(BattleError::NotAdjacent);
        }
        if g.rail_hp(deck, to) == 0 {
            return Err(BattleError::Unavailable);
        }
        let damage = self.unit(id).map_or(ATTACK_DAMAGE, Unit::part_damage);
        e.part_damage(deck, Some(from), g.strike_rail(deck, to, damage));
        e.events.push(Event::Rail { at: deck });
        self.set_ap(id, ap);
        Ok(())
    }
    pub(super) fn drop_from(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
    ) -> Result<(), BattleError> {
        let from = self.unit(id).ok_or(BattleError::UnknownUnit)?.pos;
        if from.z != to.z || !in_melee_reach(g, from, to) || g.rail_to(from, to).is_some() {
            return Err(BattleError::Blocked);
        }
        let cost = if from.x != to.x && from.y != to.y {
            DIAGONAL_STEP_UNITS
        } else {
            STRAIGHT_STEP_UNITS
        };
        let (_, ap) = self.terrain_actor(id, cost)?;
        let land = self
            .landing(g, Some(id), to, true, |q| is_standable(g, q))
            .ok_or(BattleError::Blocked)?;
        self.set_ap(id, ap);
        self.practise(id, Knack::Scrambler);
        self.relocate(g, e, from, land);
        Ok(())
    }
    /// Project only the provided (observed) blast chain. Resolve each impact
    /// on its own copy so unit order, intervening walls and rails agree with play.
    pub fn blast_motion(&self, grid: &TileGrid, damage: &Damage) -> Vec<Event> {
        let mut scratch = self.clone();
        let mut board = grid.clone();
        let mut effects = ActionEffects {
            blasts: damage.blasts.clone(),
            fallen: damage.fallen.clone(),
            ..ActionEffects::default()
        };
        scratch.resolve_hazards(&mut board, &mut effects);
        effects.events
    }
    pub(super) fn knockback(&mut self, g: &mut TileGrid, e: &mut ActionEffects, blast: &Blast) {
        if g.uses_legacy_terrain() || blast.profile.radius < KNOCKBACK_MIN_RADIUS {
            return;
        }
        let mut positions: Vec<_> = blast
            .area
            .iter()
            .copied()
            .filter(|p| {
                if *p == blast.source {
                    self.movable(*p)
                } else {
                    self.can_push(*p)
                }
            })
            .collect();
        positions.sort_by_key(|p| (std::cmp::Reverse(manhattan(*p, blast.source)), *p));
        for p in positions {
            if p == blast.source {
                let standing = self.units().find(|u| u.pos == p && u.down.is_none());
                if let Some(id) = standing.map(Unit::id) {
                    self.topple(e, id);
                }
            } else if let Some(to) = beyond(blast.source, p) {
                let displaced = self.occupant(p).map(Unit::id);
                self.force(g, e, p, to);
                if let Some(id) = displaced
                    && self.unit(id).is_some_and(|u| u.pos != p)
                {
                    self.practise(id, Knack::Counterweight);
                }
            }
        }
    }
    pub(super) fn operate(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        p: GridPos,
        d: Device,
    ) -> Result<(), BattleError> {
        use Device::*;
        let ok = match d {
            Door | Keypad(_) => {
                let target = d.link().unwrap_or(p);
                if self.occupied(target) {
                    return Err(BattleError::Occupied);
                }
                g.change_door(target)
            }
            Locked | Cart | Barrel => false,
            Hatch(q) | Bridge(q) => {
                if self.occupied(q) {
                    return Err(BattleError::Occupied);
                }
                g.fold(q)
            }
            Shelf(q) => !self.occupied(q) && g.slide(p, q),
            Curtain => {
                g.flip(p);
                true
            }
            // Nothing comes out while the mains are off.
            Hydrant if g.mains_off() => false,
            Hydrant => {
                g.flood(p, crate::grid::HYDRANT_FLOOD_RADIUS);
                true
            }
            Address => {
                self.crowd.announce(p);
                true
            }
            Drain => {
                g.drain(p);
                true
            }
            Shutoff(line) => {
                e.outages += u32::from(g.switch_line(line));
                true
            }
            Sprinkler(line) => {
                let sprayed = g.sprinkle(line);
                if sprayed {
                    e.events.push(Event::Sprinkler { at: line });
                }
                sprayed
            }
            Load(q) => self.release_load(g, e, p, q),
        };
        if ok {
            Ok(())
        } else {
            Err(BattleError::Unavailable)
        }
    }
    fn release_load(
        &mut self,
        g: &mut TileGrid,
        e: &mut ActionEffects,
        p: GridPos,
        q: GridPos,
    ) -> bool {
        if g.switched(p) {
            return false;
        }
        g.flip(p);
        let levels = g.dims().2.saturating_sub(1 + q.z).max(1);
        let damage = fall_damage(levels, false, g.permanent_pool(q));
        self.hurt_at(e, q, damage);
        if let Some(part) = g.get(q) {
            let hit = if part.blocks() { damage } else { part.hp };
            e.record(self.round_number, None, g.damage_chain(q, hit));
        }
        e.acts.push(Act {
            at: q,
            noise: Noise::Crash,
            seen: vec![q],
        });
        true
    }
    pub(super) fn broken_mounts(&mut self, g: &mut TileGrid, e: &mut ActionEffects) {
        let mounts: Vec<_> = g
            .fixtures()
            .iter()
            .filter_map(|&(p, f)| {
                if let Fixture::Device(Device::Load(q)) = f
                    && g.fixture(p).is_none()
                    && !g.switched(p)
                {
                    Some((p, q))
                } else {
                    None
                }
            })
            .collect();
        for (p, q) in mounts {
            self.release_load(g, e, p, q);
        }
    }
}
