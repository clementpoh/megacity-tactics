//! Ranged combat rules (ADR 0023): the hit chance for one shot and the cover a
//! target has from a shooter. The preview reads the grid without consuming a roll.

use crate::battle::Unit;
use crate::grid::{GridPos, PartKind, TileGrid};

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
/// Scrutiny added once per round in which any shot is fired (ADR 0012).
pub const GUNFIRE_ROUND: u8 = 1;

/// A weapon's fixed numbers. Damage is fixed per weapon (ADR 0023).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    pub ap: u8,
    pub damage: u16,
    pub accuracy: u8,
    pub optimal_range: u16,
    pub max_range: u16,
}

/// The squad's prototype carbine (ADR 0023, section 7).
pub const CARBINE: Weapon = Weapon {
    ap: 2,
    damage: 4,
    accuracy: 75,
    optimal_range: 5,
    max_range: 8,
};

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
    let beyond = range.saturating_sub(weapon.optimal_range);
    let range_cost = u16::from(RANGE_PENALTY).saturating_mul(beyond);
    let mut chance =
        i32::from(weapon.accuracy) - i32::from(range_cost.min(1000)) - i32::from(cover.penalty());
    if watch {
        chance -= i32::from(REACTION_PENALTY);
    }
    if higher {
        chance += i32::from(HEIGHT_BONUS);
    }
    chance.clamp(i32::from(MIN_HIT), i32::from(MAX_HIT)) as u8
}

/// The hit roll and the destination of a covered miss come from the same part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShotPreview {
    pub chance: u8,
    pub ap: u8,
    pub cover: Option<GridPos>,
}

pub fn shot_preview(grid: &TileGrid, attacker: &Unit, target: &Unit) -> Option<ShotPreview> {
    let weapon = attacker.weapon()?;
    let from = attacker.pos();
    let to = target.pos();
    let range = from.x.abs_diff(to.x).max(from.y.abs_diff(to.y));
    let (cover, at) = cover_source(grid, to, from);
    Some(ShotPreview {
        chance: hit_chance(&weapon, range, cover, false, from.z > to.z),
        ap: weapon.ap,
        cover: at,
    })
}

/// The cover `target` has from `shooter`: the best part on the shooter's side of the target
/// (the neighbour toward the shooter and the two beside it). Walls of any material are full
/// cover, except glass, which is half. Props and rubble are half. A shooter standing next to
/// the target has no cover. The side ignores levels: a shooter above or below the target
/// meets the same parts beside it. Nothing is stored: this reads the grid each time.
pub fn cover_against(grid: &TileGrid, target: GridPos, shooter: GridPos) -> Cover {
    cover_source(grid, target, shooter).0
}

fn cover_source(grid: &TileGrid, target: GridPos, shooter: GridPos) -> (Cover, Option<GridPos>) {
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
        let Some(part) = grid.get(p) else { continue };
        let c = match part.kind {
            PartKind::Wall if part.material == crate::grid::Material::Glass => Cover::Half,
            PartKind::Wall => Cover::Full,
            PartKind::Prop | PartKind::Rubble => Cover::Half,
            PartKind::Floor | PartKind::Stairs => Cover::None,
        };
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
