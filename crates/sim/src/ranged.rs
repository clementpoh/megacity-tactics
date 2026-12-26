//! Ranged combat rules (ADR 0023): the hit chance for one shot and the cover a
//! target has from a shooter. The preview reads the grid without consuming a roll.

use crate::battle::{Battle, Unit};
use crate::civilians::Noise;
use crate::fog::{SIGHT_RADIUS, in_front_arc};
use crate::grid::{GridPos, PartKind, TileGrid};
use crate::los::{Obstruction, trace, trace_boring, trace_shot};
use crate::turn::UnitId;

/// The lowest and highest chance a shot can have, in percent (ADR 0023: no shot is certain).
pub const MIN_HIT: u8 = 5;
pub const MAX_HIT: u8 = 95;
/// Lost accuracy per cell beyond the weapon's optimal range.
pub const RANGE_PENALTY: u8 = 5;
/// Lost accuracy for a watch shot (reaction fire).
pub const REACTION_PENALTY: u8 = 15;
/// Gained accuracy for a shooter on a higher level than its target.
pub const HEIGHT_BONUS: u8 = 10;
/// Lost accuracy from half cover (a prop, rubble or glass).
pub const HALF_COVER: u8 = 20;
/// Lost accuracy from full cover (a concrete, metal or wood wall).
pub const FULL_COVER: u8 = 40;

/// Gained accuracy for a kneeling shooter (ADR 0052).
pub const KNEEL_AIM: u8 = 10;
/// Lost accuracy against a kneeling target at `KNEEL_RANGE` or further.
pub const KNEEL_PENALTY: u8 = 15;
pub const KNEEL_RANGE: u16 = 2;

/// A weapon's fixed numbers. Damage is fixed per weapon (ADR 0023).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    pub ap: u8,
    pub damage: u16,
    pub accuracy: u8,
    pub optimal_range: u16,
    pub max_range: u16,
    /// Sets both how far a shot is heard and the scrutiny it draws (ADR 0024).
    pub suppressed: bool,
    /// Runs on a cell, and makes the water its target stands in live (research C4).
    pub electric: bool,
    /// Its shot spreads: hard up close, and weak beyond `CLOSE_RANGE` (ADR 0058).
    pub scatter: bool,
    /// Bulky, as loud as a blast and too long for a target beside the shooter (ADR 0024).
    pub heavy: bool,
    /// Fires a dart that puts someone to sleep and breaks nothing (ADR 0058).
    pub sedative: bool,
    /// Its shot goes through one tile of wall and on past whoever it misses (ADR 0057).
    pub boring: bool,
}

impl Weapon {
    /// Damage on a hit from `range` tiles away.
    pub fn damage_at(self, range: u16) -> u16 {
        if self.scatter && range > CLOSE_RANGE {
            SPREAD_DAMAGE
        } else {
            self.damage
        }
    }

    /// Tiles that a hit from `range` tiles away drives its target back.
    pub fn push_at(self, range: u16) -> u16 {
        if self.scatter && range <= CLOSE_RANGE {
            SCATTER_PUSH
        } else {
            0
        }
    }

    /// Shots in a mission, or `None` if it never runs dry.
    pub fn shots(self) -> Option<u8> {
        if self.electric {
            Some(CELL_SHOTS)
        } else {
            self.boring.then_some(GARRISON_SHOTS)
        }
    }

    /// Whether a target this near is inside the muzzle.
    pub fn too_close(self, range: u16) -> bool {
        self.heavy && range <= 1
    }

    pub fn noise(self) -> Noise {
        if self.heavy || self.boring {
            Noise::Explosion
        } else if self.suppressed {
            Noise::Muffled
        } else {
            Noise::Gunfire
        }
    }

    pub fn scrutiny(self) -> u32 {
        if self.heavy || self.boring {
            crate::scrutiny::EXPLOSION_ROUND
        } else if self.suppressed {
            0
        } else {
            crate::scrutiny::GUNFIRE_ROUND
        }
    }
}

/// The squad's prototype carbine (ADR 0023, section 7).
pub const CARBINE: Weapon = Weapon {
    ap: 2,
    damage: 4,
    accuracy: 75,
    optimal_range: 5,
    max_range: 8,
    suppressed: false,
    electric: false,
    scatter: false,
    heavy: false,
    sedative: false,
    boring: false,
};

/// What an armed patrol carries (ADR 0023, section 7).
pub const PISTOL: Weapon = Weapon {
    ap: 2,
    damage: 3,
    accuracy: 70,
    optimal_range: 3,
    max_range: 6,
    suppressed: false,
    electric: false,
    scatter: false,
    heavy: false,
    sedative: false,
    boring: false,
};

/// Reach and accuracy for more AP (ADR 0024, "Choosing a gun").
pub const MARKSMAN_RIFLE: Weapon = Weapon {
    ap: 3,
    damage: 6,
    accuracy: 85,
    optimal_range: 8,
    max_range: 8,
    suppressed: false,
    electric: false,
    scatter: false,
    heavy: false,
    sedative: false,
    boring: false,
};

/// A shot that does not clear the street or draw gunfire scrutiny (ADR 0024).
pub const SUPPRESSED_PISTOL: Weapon = Weapon {
    ap: 2,
    damage: 3,
    accuracy: 70,
    optimal_range: 2,
    max_range: 5,
    suppressed: true,
    electric: false,
    scatter: false,
    heavy: false,
    sedative: false,
    boring: false,
};

/// How close a shotgun has to be to do its full damage and push.
pub const CLOSE_RANGE: u16 = 2;
/// What a shotgun does from further away.
pub const SPREAD_DAMAGE: u16 = 3;
pub const SCATTER_PUSH: u16 = 1;

/// For the next room and no further (ADR 0058).
pub const SHOTGUN: Weapon = Weapon {
    ap: 2,
    damage: 6,
    accuracy: 80,
    optimal_range: 2,
    max_range: 5,
    suppressed: false,
    electric: false,
    scatter: true,
    heavy: false,
    sedative: false,
    boring: false,
};

/// Kills in one hit and tears cover away, for a squad that does not mind being heard
/// (ADR 0024, "Choosing a gun").
pub const HEAVY_GUN: Weapon = Weapon {
    ap: 3,
    damage: 12,
    accuracy: 65,
    heavy: true,
    ..CARBINE
};

/// Takes captives from across a room (ADR 0058). Armour stops the dart.
pub const SEDATIVE_PISTOL: Weapon = Weapon {
    damage: 0,
    optimal_range: 3,
    sedative: true,
    ..SUPPRESSED_PISTOL
};

/// Shots for the Garrison rifle in one mission. Nothing gives it more.
pub const GARRISON_SHOTS: u8 = 2;
/// How far past its target a miss from the Garrison rifle can still hit somebody.
pub const GARRISON_CARRY: u16 = 4;

/// What the Founders' Reserve lends an ally (ADR 0057): it shoots through a wall at someone a
/// teammate can see, and no wall or prop is cover against it.
pub const GARRISON_RIFLE: Weapon = Weapon {
    ap: 3,
    damage: 8,
    accuracy: 80,
    optimal_range: 8,
    max_range: 8,
    boring: true,
    ..CARBINE
};

/// Shots in a Pax cell carbine's cell. A spare cell on the belt fills it again.
pub const CELL_SHOTS: u8 = 4;

/// Pax Mutual's energy weapon (ADR 0024): a carbine that carries current into water.
pub const CELL_CARBINE: Weapon = Weapon {
    electric: true,
    ..CARBINE
};

/// Voluntary unit shots. Map shots and Watch always cost the standard AP.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShotMode {
    Quick,
    #[default]
    Standard,
    Aimed,
    /// A standard shot with the gun in the secondary slot (ADR 0024).
    Sidearm,
}

pub const QUICKDRAW_DISCOUNT: u16 = crate::ap::UNITS_PER_AP / 2;
pub const QUICK_PENALTY: u8 = 20;
pub const AIMED_BONUS: u8 = 15;

impl ShotMode {
    pub fn base_accuracy(self, weapon: Weapon) -> u8 {
        match self {
            Self::Quick => weapon.accuracy.saturating_sub(QUICK_PENALTY),
            Self::Standard | Self::Sidearm => weapon.accuracy,
            Self::Aimed => weapon.accuracy.saturating_add(AIMED_BONUS),
        }
    }

    pub fn ap_units(self, weapon: Weapon) -> u16 {
        use crate::ap::UNITS_PER_AP;
        let base = u16::from(weapon.ap) * UNITS_PER_AP;
        match self {
            Self::Quick => base.saturating_sub(UNITS_PER_AP / 2),
            Self::Standard | Self::Sidearm => base,
            Self::Aimed => base + UNITS_PER_AP,
        }
    }

    pub fn cost_for(self, weapon: Weapon, actor: &Unit) -> u16 {
        let base = self.ap_units(weapon);
        if self == Self::Quick && actor.quickdraw_ready() {
            base.saturating_sub(QUICKDRAW_DISCOUNT)
        } else {
            base
        }
    }

    pub fn command(self, unit: UnitId, target: UnitId) -> crate::battle::Command {
        use crate::battle::Command;
        match self {
            Self::Quick => Command::QuickShot { unit, target },
            Self::Standard => Command::Shoot { unit, target },
            Self::Aimed => Command::AimedShot { unit, target },
            Self::Sidearm => Command::SidearmShot { unit, target },
        }
    }
}

/// What stands between a target and a shooter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    None,
    Half,
    Full,
}

impl Cover {
    /// The accuracy this cover costs the shooter.
    pub fn penalty(self) -> u8 {
        match self {
            Cover::None => 0,
            Cover::Half => HALF_COVER,
            Cover::Full => FULL_COVER,
        }
    }
}

/// The chance, in percent, that one shot hits: the weapon's accuracy less the range, cover
/// and watch penalties, plus the height bonus, kept within `MIN_HIT..=MAX_HIT`. The value
/// the preview shows is this value, and the roll uses it unchanged.
pub fn hit_chance(weapon: &Weapon, range: u16, cover: Cover, watch: bool, higher: bool) -> u8 {
    modifiers(weapon, range, cover, watch, higher).chance()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Modifiers {
    pub aim: u8,
    pub proficiency: u8,
    pub spotting: u8,
    pub deadeye: u8,
    pub accuracy: u8,
    pub range_cost: u16,
    pub cover: Cover,
    pub reaction: u8,
    pub height: u8,
    /// The shooter's own kneel, and the target's.
    pub kneeling: u8,
    pub low_target: u8,
}

impl Modifiers {
    pub fn raw(self) -> i32 {
        i32::from(self.accuracy)
            + i32::from(self.aim)
            + i32::from(self.proficiency)
            + i32::from(self.spotting)
            + i32::from(self.deadeye)
            - i32::from(self.range_cost)
            - i32::from(self.cover.penalty())
            - i32::from(self.reaction)
            + i32::from(self.height)
            + i32::from(self.kneeling)
            - i32::from(self.low_target)
    }
    pub fn chance(self) -> u8 {
        self.raw().clamp(i32::from(MIN_HIT), i32::from(MAX_HIT)) as u8
    }
}

fn modifiers(weapon: &Weapon, range: u16, cover: Cover, watch: bool, higher: bool) -> Modifiers {
    let beyond = range.saturating_sub(weapon.optimal_range);
    let range_cost = u16::from(RANGE_PENALTY).saturating_mul(beyond);
    Modifiers {
        aim: 0,
        proficiency: 0,
        spotting: 0,
        deadeye: 0,
        accuracy: weapon.accuracy,
        range_cost,
        cover,
        reaction: if watch { REACTION_PENALTY } else { 0 },
        height: if higher { HEIGHT_BONUS } else { 0 },
        kneeling: 0,
        low_target: 0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AimError {
    Unarmed,
    Range {
        distance: u16,
        limit: u16,
    },
    Facing,
    Blocked(Obstruction),
    /// A heavy gun cannot be brought to bear on someone beside it.
    TooClose,
    /// A thermal visor does not show Silt.
    Cold,
}

/// What a target on one knee costs a shooter this far away.
fn low_target(kneeling: bool, range: u16) -> u8 {
    if kneeling && range >= KNEEL_RANGE {
        KNEEL_PENALTY
    } else {
        0
    }
}

fn steady(shooter: &Unit) -> u8 {
    if shooter.kneeling() { KNEEL_AIM } else { 0 }
}

pub fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

/// Geometry only. Turn ownership, target side and AP remain Battle checks.
pub fn sight(grid: &TileGrid, attacker: &Unit, to: GridPos) -> Result<Weapon, AimError> {
    sight_with(grid, attacker, to, ShotMode::Standard)
}

/// `sight` for the gun that `mode` fires.
pub fn sight_with(
    grid: &TileGrid,
    attacker: &Unit,
    to: GridPos,
    mode: ShotMode,
) -> Result<Weapon, AimError> {
    let weapon = attacker.gun(mode).ok_or(AimError::Unarmed)?;
    let from = attacker.pos();
    let distance = distance(from, to);
    let limit = weapon.max_range.min(attacker.helmet().sight());
    if distance > limit {
        return Err(AimError::Range { distance, limit });
    }
    if weapon.too_close(distance) {
        return Err(AimError::TooClose);
    }
    if !attacker.faces(from, to) {
        return Err(AimError::Facing);
    }
    trace(grid, from, to).map_err(AimError::Blocked)?;
    Ok(weapon)
}

/// Whether any part of `target` is too near for the gun that `mode` fires.
fn crowds(attacker: &Unit, target: &Unit, mode: ShotMode) -> bool {
    attacker.gun(mode).is_some_and(|gun| {
        target
            .cells()
            .any(|p| p.z == attacker.pos().z && gun.too_close(distance(attacker.pos(), p)))
    })
}

/// `sight_with` for a chosen shot at `target`, with what the shooter's own helmet makes of it: a
/// thermal visor finds people in steam, and misses Silt.
fn own_aim(
    grid: &TileGrid,
    attacker: &Unit,
    target: &Unit,
    mode: ShotMode,
) -> Result<Weapon, AimError> {
    let to = target_cell(grid, attacker, target);
    match sight_with(grid, attacker, to, mode) {
        Ok(_) if !attacker.can_make_out(target) => Err(AimError::Cold),
        Err(AimError::Blocked(Obstruction::Steam(_)))
            if attacker.can_make_out(target) && attacker.feels_heat(grid, to) =>
        {
            attacker.gun(mode).ok_or(AimError::Unarmed)
        }
        own => own,
    }
}

/// `sight_with` for a chosen shot at `target`. With Linked sights (research H2) an agent
/// can use a teammate's view: the target may stand behind them or beyond steam or smoke, if the
/// bullet has a clear path and the gun reaches. The Garrison rifle needs no such training, and
/// needs only one tile of wall or less in the way.
pub fn aim_at(
    grid: &TileGrid,
    battle: &Battle,
    attacker: &Unit,
    target: &Unit,
    mode: ShotMode,
) -> Result<Weapon, AimError> {
    if crowds(attacker, target, mode) {
        return Err(AimError::TooClose);
    }
    let to = target_cell(grid, attacker, target);
    let own = own_aim(grid, attacker, target, mode);
    if let Some(gun) = attacker.gun(mode).filter(|g| g.boring)
        && matches!(own, Err(AimError::Cold | AimError::Blocked(_)))
        && battle.teammate_sees(grid, attacker, target)
    {
        return trace_boring(grid, attacker.pos(), to)
            .map(|()| gun)
            .map_err(AimError::Blocked);
    }
    if !matches!(
        own,
        Err(AimError::Facing
            | AimError::Cold
            | AimError::Blocked(Obstruction::Steam(_) | Obstruction::Smoke(_)))
    ) || !battle.shares_sight(grid, attacker, target)
    {
        return own;
    }
    trace_shot(grid, attacker.pos(), to).map_err(AimError::Blocked)?;
    attacker.gun(mode).ok_or(AimError::Unarmed)
}

/// The hit roll and the destination of a covered miss come from the same part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShotPreview {
    /// Damage on a hit, before armour (`Unit::past_armour`) and before capping at remaining
    /// HP. Misses still use full part damage.
    pub damage: u16,
    pub chance: u8,
    pub ap_units: u16,
    pub cover: Option<GridPos>,
}

pub fn shot_preview(grid: &TileGrid, attacker: &Unit, target: &Unit) -> Option<ShotPreview> {
    shot_details(grid, attacker, target, ShotMode::Standard).map(|(preview, _)| preview)
}

/// One deterministic contact per action. A blocked preview can explain the nearest cell.
pub fn target_cell(grid: &TileGrid, actor: &Unit, target: &Unit) -> GridPos {
    if target.footprint() == crate::battle::Footprint::Single {
        return target.pos();
    }
    let from = actor.pos();
    target
        .cells()
        .min_by_key(|&p| {
            (
                sight(grid, actor, p).is_err(),
                distance(from, p),
                from.x.abs_diff(p.x).saturating_add(from.y.abs_diff(p.y)),
                p,
            )
        })
        .unwrap_or(target.pos())
}

pub fn shot_details(
    grid: &TileGrid,
    attacker: &Unit,
    target: &Unit,
    mode: ShotMode,
) -> Option<(ShotPreview, Modifiers)> {
    let mut weapon = attacker.gun(mode)?;
    weapon.accuracy = mode
        .base_accuracy(weapon)
        .saturating_sub(attacker.aim_penalty());
    let from = attacker.pos();
    let to = target_cell(grid, attacker, target);
    let range = distance(from, to);
    let (cover, at) = match cover_source(grid, to, from) {
        // A dart that misses breaks nothing.
        (cover, _) if weapon.sedative => (cover, None),
        _ if weapon.boring => (Cover::None, None),
        found => found,
    };
    let (cover, at) = if cover != Cover::Full && target.shielded_from(from) {
        (Cover::Full, None)
    } else {
        (cover, at)
    };
    let mut parts = modifiers(&weapon, range, cover, false, from.z > to.z);
    parts.kneeling = steady(attacker);
    parts.low_target = low_target(target.kneeling(), range);
    // Keep the protecting part intact for the miss and collateral forecast.
    if mode == ShotMode::Aimed && attacker.has_knack(crate::soldiers::Knack::Deadeye) {
        parts.deadeye = cover.penalty() / 2;
    }
    if target.marked_for(attacker) {
        parts.spotting = crate::battle::SPOTTER_BONUS;
    }
    if let Some(soldier) = attacker.soldier() {
        parts.aim = soldier.aim;
        parts.proficiency = soldier.proficiency.bonus(mode);
    }
    Some((
        ShotPreview {
            damage: target.shot_damage(attacker, mode, weapon.damage_at(range)),
            chance: parts.chance(),
            ap_units: mode.cost_for(weapon, attacker),
            cover: at,
        },
        parts,
    ))
}

/// The chance of a standard shot from a cell nobody has walked to yet, or `None` when the
/// target is out of range or sight from there. The caller still has to face the target.
pub(crate) fn chance_from(
    grid: &TileGrid,
    weapon: &Weapon,
    from: GridPos,
    target: &Unit,
) -> Option<u8> {
    let to = target.pos();
    let range = distance(from, to);
    if range > weapon.max_range.min(SIGHT_RADIUS) || trace(grid, from, to).is_err() {
        return None;
    }
    if weapon.too_close(range) {
        return None;
    }
    let cover = if target.shielded_from(from) {
        Cover::Full
    } else if weapon.boring {
        Cover::None
    } else {
        cover_against(grid, to, from)
    };
    let mut parts = modifiers(weapon, range, cover, false, from.z > to.z);
    parts.low_target = low_target(target.kneeling(), range);
    Some(parts.chance())
}

/// Whether `watcher` can cover `to` on Guard. The mirrors of a tunnel helmet show what is behind,
/// but the gun still points forward (ADR 0024).
fn guards_towards(watcher: &Unit, to: GridPos) -> bool {
    in_front_arc(watcher.pos(), to, watcher.facing())
}

/// Whether Guard covers the cell `to`, for somebody walking onto it.
pub fn guards(grid: &TileGrid, watcher: &Unit, to: GridPos) -> bool {
    guards_towards(watcher, to) && sight(grid, watcher, to).is_ok()
}

/// A watch shot is prepaid. Apply the penalty before clamping.
pub fn reaction(grid: &TileGrid, watcher: &Unit, mover: &Unit) -> Option<ShotPreview> {
    if !watcher.watching() || mover.down().is_some() || !watcher.side().hostile_to(mover.side()) {
        return None;
    }
    // Nobody wastes a Guard shot on something that a shot cannot stop.
    if mover.is_shell() || crowds(watcher, mover, ShotMode::Standard) {
        return None;
    }
    let at = target_cell(grid, watcher, mover);
    own_aim(grid, watcher, mover, ShotMode::Standard).ok()?;
    if !guards_towards(watcher, at) {
        return None;
    }
    let (mut preview, mut parts) = shot_details(grid, watcher, mover, ShotMode::Standard)?;
    parts.reaction = REACTION_PENALTY;
    parts.proficiency = watcher.soldier().map_or(0, |s| s.proficiency.guard);
    preview.chance = parts.chance();
    preview.ap_units = 0;
    Some(preview)
}

/// Geometric protection on the target level. Sight, including an opaque
/// wall directly in the way, is checked separately before a shot is legal.
pub fn cover_against(grid: &TileGrid, target: GridPos, shooter: GridPos) -> Cover {
    cover_source(grid, target, shooter).0
}

/// Maximum protection supplied by one adjacent part.
pub fn cover_at(grid: &TileGrid, p: GridPos) -> Cover {
    let Some(part) = grid.get(p) else {
        return Cover::None;
    };
    match part.kind {
        PartKind::Wall if part.material == crate::grid::Material::Glass => Cover::Half,
        PartKind::Wall => Cover::Full,
        PartKind::Prop | PartKind::Rubble => Cover::Half,
        PartKind::Floor | PartKind::Stairs => Cover::None,
    }
}

const RING: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn offset(at: GridPos, (x, y): (i32, i32)) -> Option<GridPos> {
    Some(GridPos {
        x: u16::try_from(i32::from(at.x) + x).ok()?,
        y: u16::try_from(i32::from(at.y) + y).ok()?,
        ..at
    })
}

/// Five samples in the target footprint. A square intersects the open ray
/// when its projection onto the ray normal straddles zero. The half-width of
/// that projection is half a cell times the normal's Manhattan length.
/// Strict comparison excludes contact at just one corner.
fn cover_source(grid: &TileGrid, target: GridPos, shooter: GridPos) -> (Cover, Option<GridPos>) {
    use crate::los::CELL;
    if distance(target, shooter) <= 1 {
        return (Cover::None, None);
    }
    let dx = (i64::from(shooter.x) - i64::from(target.x)) * CELL;
    let dy = (i64::from(shooter.y) - i64::from(target.y)) * CELL;
    let r = CELL / 3;
    let samples = [(0, 0), (r, 0), (-r, 0), (0, r), (0, -r)];
    let mut best = (Cover::None, None);
    let mut score = (0, 0);
    for dir in RING {
        let Some(at) = offset(target, dir) else {
            continue;
        };
        let protection = cover_at(grid, at);
        if protection == Cover::None {
            continue;
        }
        let (x, y) = (i64::from(dir.0) * CELL, i64::from(dir.1) * CELL);
        if x * dx + y * dy <= 0 {
            continue;
        }
        let count = samples
            .iter()
            .filter(|&&(sx, sy)| {
                let (u, v) = (dx - sx, dy - sy);
                ((x - sx) * v - (y - sy) * u).abs() < (CELL / 2) * (u.abs() + v.abs())
            })
            .count();
        if count == 0 {
            continue;
        }
        let grade = if count >= 2 { protection } else { Cover::Half };
        if (rank(grade), count) > score {
            best = (grade, Some(at));
            score = (rank(grade), count);
        }
    }
    best
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stray {
    Lost,
    Part(GridPos),
    Combatant(GridPos, UnitId),
    Civilian(GridPos),
}

impl Stray {
    pub fn at(self) -> Option<GridPos> {
        match self {
            Self::Lost => None,
            Self::Part(p) | Self::Combatant(p, _) | Self::Civilian(p) => Some(p),
        }
    }
}

impl From<Obstruction> for Stray {
    fn from(value: Obstruction) -> Self {
        match value {
            Obstruction::Corner(at, _) | Obstruction::Deck(at) | Obstruction::Wall(at) => {
                Self::Part(at)
            }
            Obstruction::OutsideMap | Obstruction::Steam(_) | Obstruction::Smoke(_) => Self::Lost,
        }
    }
}

/// A miss chooses one of eight directions, including off-map exits. Only
/// the first contact counts. An unseen segment ends a player forecast.
pub fn strays(
    grid: &TileGrid,
    battle: &Battle,
    from: GridPos,
    to: GridPos,
    known: impl Fn(GridPos) -> bool,
) -> [Stray; 8] {
    RING.map(|dir| {
        let Some(end) = offset(to, dir) else {
            return Stray::Lost;
        };
        let hit = crate::los::walk(grid, from, end, |at| {
            if at == to {
                return Ok(());
            }
            if !known(at) {
                return Err(Stray::Lost);
            }
            if grid.get(at).is_some_and(|part| part.blocks()) {
                return Err(Stray::Part(at));
            }
            if let Some(unit) = battle.occupant(at).filter(|u| !u.occupies(to)) {
                return Err(Stray::Combatant(at, unit.id()));
            }
            if battle.crowd().present().iter().any(|c| c.pos() == at) {
                return Err(Stray::Civilian(at));
            }
            Ok(())
        })
        .err()
        .unwrap_or(Stray::Lost);
        if matches!(hit,Stray::Part(p) if !grid.get(p).is_some_and(|part|part.blocks()))
            || hit.at().is_some_and(|at| !known(at))
        {
            Stray::Lost
        } else {
            hit
        }
    })
}

/// Where a miss that no cover stopped can go, each as likely as the next. A shot from the
/// Garrison rifle keeps to its line and meets the first thing past the target.
pub fn misses(
    grid: &TileGrid,
    battle: &Battle,
    gun: Option<Weapon>,
    from: GridPos,
    to: GridPos,
    known: impl Fn(GridPos) -> bool,
) -> [Stray; 8] {
    if !gun.is_some_and(|g| g.boring) {
        return strays(grid, battle, from, to, known);
    }
    let range = i32::from(distance(from, to).max(1));
    let past = |step: u16| {
        let along = |a: u16, b: u16| {
            let run = (i32::from(b) - i32::from(a)) * i32::from(step) * 2;
            // Round to the nearest tile, the same way in every direction.
            (run + run.signum() * range) / (2 * range)
        };
        offset(to, (along(from.x, to.x), along(from.y, to.y))).filter(|&p| grid.in_bounds(p))
    };
    let struck = (1..=GARRISON_CARRY).map_while(past).find_map(|at| {
        if !known(at) {
            return Some(Stray::Lost);
        }
        if grid.get(at).is_some_and(|part| part.blocks()) {
            return Some(Stray::Part(at));
        }
        let standing = battle.occupant(at).filter(|u| !u.occupies(to));
        if let Some(unit) = standing {
            return Some(Stray::Combatant(at, unit.id()));
        }
        let person = battle.crowd().present().iter().any(|c| c.pos() == at);
        person.then_some(Stray::Civilian(at))
    });
    [struck.unwrap_or(Stray::Lost); 8]
}

/// Old recordings used a three-neighbour fan and discarded open misses.
pub(crate) fn legacy_shot(
    grid: &TileGrid,
    attacker: &Unit,
    target: &Unit,
) -> Option<(u8, Option<GridPos>)> {
    let weapon = attacker.weapon()?;
    let (from, to) = (attacker.pos(), target.pos());
    let (grade, part) = legacy_cover(grid, to, from);
    Some((
        hit_chance(&weapon, distance(from, to), grade, false, from.z > to.z),
        part,
    ))
}

fn legacy_cover(grid: &TileGrid, target: GridPos, shooter: GridPos) -> (Cover, Option<GridPos>) {
    // The shooter's side is read from the x and y offset alone, so a shooter on another
    // level meets the same cover on the target's level: height adds its bonus but does
    // not cancel cover (ADR 0023, review). A shooter within one cell in x and y, on any
    // level, has nothing between it and the target.
    let dx = i32::from(shooter.x) - i32::from(target.x);
    let dy = i32::from(shooter.y) - i32::from(target.y);
    if dx.abs().max(dy.abs()) <= 1 {
        return (Cover::None, None);
    }
    // The shooter's side: the neighbour in the direction nearest the shooter, and the two
    // beside it on the ring. "Nearest" is an exact integer test: a direction is closer the
    // larger its dot product with the shooter's offset, after scaling each direction by its
    // length, so a diagonal is not favoured just for being longer. Mirror shooters get
    // mirror sides, which a plain dot-product sort does not give at knight's-move offsets.
    let score = |(ox, oy): (i32, i32)| -> i64 {
        let len2 = i64::from(ox * ox + oy * oy);
        let dot = i64::from(ox * dx + oy * dy);
        // dot / |dir| compared exactly: the square keeps the sign only when dot is positive.
        if dot <= 0 {
            i64::MIN
        } else {
            dot * dot * 1_000_000 / len2
        }
    };
    let nearest = (0..8)
        .max_by_key(|&i| (score(RING[i]), std::cmp::Reverse(i)))
        .unwrap_or(0);
    let side = [nearest, (nearest + 1) % 8, (nearest + 7) % 8];
    // Keep the first equal candidate in the existing ring order, including rubble.
    let mut best = (Cover::None, None);
    for i in side {
        let (ox, oy) = RING[i];
        let (nx, ny) = (i32::from(target.x) + ox, i32::from(target.y) + oy);
        let (Ok(nx), Ok(ny)) = (u16::try_from(nx), u16::try_from(ny)) else {
            continue;
        };
        let p = GridPos {
            x: nx,
            y: ny,
            z: target.z,
        };
        let c = cover_at(grid, p);
        if rank(c) > rank(best.0) {
            best = (c, Some(p));
        }
    }
    best
}

fn rank(c: Cover) -> u8 {
    match c {
        Cover::None => 0,
        Cover::Half => 1,
        Cover::Full => 2,
    }
}

/// Standard terrain shot, with the acting agent's aim and no unit cover.
pub fn terrain_chance(actor: &Unit, at: GridPos) -> Option<u8> {
    let mut weapon = actor.weapon()?;
    weapon.accuracy = weapon.accuracy.saturating_sub(actor.aim_penalty());
    let mut m = modifiers(
        &weapon,
        distance(actor.pos(), at),
        Cover::None,
        false,
        actor.pos().z > at.z,
    );
    m.kneeling = steady(actor);
    if let Some(s) = actor.soldier() {
        m.aim = s.aim;
        m.proficiency = s.proficiency.bonus(ShotMode::Standard);
    }
    Some(m.chance())
}
