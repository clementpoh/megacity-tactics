//! A tactical battle: the map, the units, the round and the commands that change them.
//!
//! Every rule here is a prototype choice, recorded as provisional. Numbers live in
//! named constants so tuning them is a one-line change (ADR 0003 leaves them open).
//! Walls, props, edge rails and fitted controls can be targeted. Ordinary
//! floors stay intact. Replay decides hits and stray directions.

mod awareness;
mod belt;
mod pack;
pub use belt::{CANISTER_RADIUS, Charge, PLACE_AP, STIM_AP, STIM_HP, THROW_AP, THROW_RANGE};
pub use gadgets::{
    DECOY_RADIUS, DOSE_AP, DOSE_HP, FLASH_AP, FOAM_CANISTER_RADIUS, GAG_AP, GAS_CANISTER_RADIUS,
    HAIL_AP, HAIL_RADIUS, RELOAD_AP, WATER_CANISTER_RADIUS,
};
pub(crate) use pack::is_jammed;
pub use pack::{HEAL_AP, HEAL_HP, JAM_RADIUS};
mod aid;
mod responders;
pub use responders::{Assignment, ResponseTeam};
mod borer;
mod bulwark;
mod flock;
mod husk;
mod vatborn;
pub use borer::{BORER_HP, BORER_SEED, DIG_DAMAGE, HIDE, borer_study};
pub use bulwark::{BULWARK_HP, BULWARK_SEED, BULWARK_VALUE, bulwark_study};
pub use flock::{
    FIRE_FEAR, FLOCK_BIRDS, MURMURATION_SEED, SWOOP_AP, SWOOP_LEVEL, SWOOP_RANGE, flight,
    murmuration_study, near_fire,
};
pub use husk::{HUSK_HP, HUSK_SEED, HuskState, SHELL_FACTOR, husk_study};
pub use vatborn::{VATBORN_HP, VATBORN_SEED, VATBORN_VALUE, vatborn_study};
mod capture;
mod chalk;
mod drone;
pub use capture::{Captive, SUBDUE_AP, SUBDUE_DAMAGE};
pub use chalk::{CHALK_AP, CHALK_ROUNDS, CHALK_SPREAD};
pub use drone::{DRONE_RANGE, FLY_AP};
mod casualties;
pub(crate) mod charter;
#[cfg(test)]
mod creature_tests;
mod encoding;
mod encounters;
mod footprint;
mod formation;
mod gadgets;
mod gear;
pub mod helmet;
mod insight;
mod inventions;
pub mod rescue;
pub mod withdrawal;
pub use footprint::Footprint;
pub mod goods;
mod knacks;
mod kneeling;
mod lasting;
mod patrol;
pub mod raid;
mod salvage;
mod sapper;
mod secrets;
pub use inventions::{CUT_AP, LEAP_AP, LEAP_RANGE, STAND_TURNS};
pub use kneeling::{KNEEL_AP, RISE_UNITS};
pub use lasting::{
    LAMP_RADIUS, LAMP_ROUNDS, LAMP_SPREAD, LITANY_AP, LITANY_RADIUS, LITANY_SPREAD, PROJECT_AP,
    PROJECT_RANGE, in_litany,
};
pub use salvage::{Dropped, GearReport, TAKE_AP};
pub use secrets::{KEY_AP, SEAL_AP, STUN_AP, STUN_RADIUS};
mod civic_knacks;
mod field_knacks;
mod partners;
mod spotting;
mod stoker;
mod streetcraft;
mod uncanny;
pub use spotting::SPOTTER_BONUS;
pub use stoker::{
    HeatOrgan, ORGAN_OBSERVERS, STOKER_HP, STOKER_REGEN, STUDY_SEED, VENT_INTERVAL,
    large_stoker_study, stoker_study,
};
pub use streetcraft::{BRIEF_PRESS_AP, CLIMB_AP, SHELTER_AP, SWAP_AP};
mod collapse;
mod collector;
pub mod early_ward;
pub mod shift;
pub mod taps;
mod terrain;
pub mod trial;
pub mod ward;
mod wrecker;
pub use terrain::{
    GRAFTED_SHOVE_TILES, HAYMAKER_TILES, ImpactRules, Landing, PUNCH_TILES, SHOVE_AP, SHOVE_TILES,
    SLAM_DAMAGE, STAND_AP, beyond, fall_damage,
};

use crate::ap::{Ap, Endurance, UNITS_PER_AP};
use crate::civilians::{Act, Civilian, CivilianId, Crowd, EVACUATE_AP, EvacuateError, Noise};
use crate::equipment::Belt;
use crate::events::Event;
use crate::grid::{
    Blast, Damage, DamageOutcome, EmbeddedSystem, GridPos, PartKind, Surface, TileGrid,
};
use crate::ranged::{ShotMode, ShotPreview};
use crate::soldiers::Knack;
use crate::turn::{Entry, Round, UnitId};

enum Contact {
    Direct(Option<ShotMode>),
    Stray,
}

/// Who a confirmed squad area attack may mark as deliberate harm (ADR 0028).
#[derive(Clone, Debug)]
enum AreaIntent {
    /// Civilians the squad can see now, in the primary blast or the floor it drops.
    Seen,
    /// Civilians the charge preview listed, still in the primary blast when it goes off.
    Listed(std::collections::BTreeSet<CivilianId>),
}

/// Damage per attack.
pub const ATTACK_DAMAGE: u16 = 4;
/// What one blow from a person on a patrol does. They strike as often as their AP allows, so
/// each blow is lighter than an agent's (ADR 0003, amended 2026-12-26).
pub const PERSON_DAMAGE: u16 = 2;
/// AP per attack.
pub const ATTACK_AP: u8 = 2;
/// AP per tile moved.
pub const MOVE_AP: u8 = 1;
pub const INTERACT_AP: u16 = 1;
/// Cost of a straight step, in quarter-points (ADR 0011): 1 AP.
pub const STRAIGHT_STEP_UNITS: u16 = 4;
/// Cost of a diagonal step, in quarter-points (ADR 0011): 1.5 AP, a rounded √2.
pub const DIAGONAL_STEP_UNITS: u16 = 6;

/// Which force a unit belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Squad,
    Enemy,
    Faction(crate::grid::FactionId),
}

impl Side {
    /// Independent participants may decline cooperation while remaining friendly.
    pub fn hostile_to(self, other: Self) -> bool {
        matches!(self, Self::Enemy) != matches!(other, Self::Enemy)
    }
}

/// What kind of creature a unit is, where kinds follow different rules (roster in
/// `docs/design/enemies.md`). Most units are `Standard`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnitKind {
    #[default]
    Standard,
    /// Crawls slowly on dry ground, dries out there and dies in electrified water (ADR 0020).
    Silt,
    /// A civilian the sleeper sees through, turned (ADR 0021). Shares its sight with every
    /// enemy.
    Window,
    Stoker(HeatOrgan),
    Bulwark,
    Vatborn,
    /// Bites through walls and floors to reach the squad (ADR 0059).
    Borer,
    /// Gets up again as a shell when it is killed (ADR 0060).
    Husk(HuskState),
    /// A flock of birds that flies over walls and between floors (ADR 0061).
    Murmuration,
}

impl UnitKind {
    pub fn is_horror(self) -> bool {
        matches!(
            self,
            Self::Silt
                | Self::Window
                | Self::Stoker(_)
                | Self::Bulwark
                | Self::Vatborn
                | Self::Borer
                | Self::Husk(_)
                | Self::Murmuration
        )
    }
}

/// Base melee accuracy out of 100 (ADR 0019).
pub const BASE_HIT_CHANCE: u8 = 80;
/// Extra chance, out of 100, for a melee attack from outside the target's front arc
/// (ADR 0019, option 1). Capped so the total never exceeds 100.
pub const FLANK_HIT_BONUS: u8 = 20;

/// The chance, out of 100, that a melee attack from `attacker` lands on a target at
/// `target` facing `facing` and seeing `arc`. A front attack gets the base; a flank adds `FLANK_HIT_BONUS`.
/// A target with no facing (`All`) has no front, so it cannot be flanked.
pub fn hit_chance(
    attacker: GridPos,
    target: GridPos,
    facing: crate::fog::Facing,
    arc: crate::fog::Arc,
) -> u8 {
    if crate::fog::in_arc(target, attacker, facing, arc) {
        BASE_HIT_CHANCE
    } else {
        BASE_HIT_CHANCE.saturating_add(FLANK_HIT_BONUS).min(100)
    }
}

/// The facing for a one-cell step from `from` to `to` on one level, or `None` for a stair
/// step between levels or a step that is not one of the eight directions (ADR 0019).
/// Turn `id` to face the cell `target` from `from` (ADR 0019): an attack or an evacuation order
/// faces what it acts on. Costs nothing extra; the action's own AP already paid for it.
fn face_target(units: &mut [(Unit, Ap)], id: UnitId, from: GridPos, target: GridPos) {
    if let Some(dir) = facing_of_step(from, target)
        && let Some((u, _)) = units.iter_mut().find(|(u, _)| u.id == id)
        // A flock looks every way at once.
        && !u.flies()
    {
        u.facing = dir;
    }
}

fn facing_of_step(from: GridPos, to: GridPos) -> Option<crate::fog::Facing> {
    if from.z != to.z {
        return None;
    }
    crate::fog::Facing::from_step(
        i32::from(to.x) - i32::from(from.x),
        i32::from(to.y) - i32::from(from.y),
    )
}

/// How many people on a section's patrol carry a pistol.
pub const ARMED_PATROL: usize = 1;

/// What a turn costs, in quarter-points (ADR 0019): half an AP. Kept in quarter-points so the
/// pool stays exact and the cost is one number to change. `turn` spends it like every cost.
pub const TURN_UNITS: u16 = 2;
pub const BURN_DAMAGE: u16 = 2;
/// Turns a burn lasts, counted in the affected unit's own turns (ADR 0009, provisional).
pub const BURN_TURNS: u8 = 3;
/// Skipped turns a knockdown lasts before the unit stands up (ADR 0009, provisional).
pub const KNOCKDOWN_TURNS: u8 = 1;

/// A timed condition or a posture that lasts until recovery (ADR 0009).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Burning,
    KnockedDown,
    Prone,
    Kneeling,
    /// Saw a flash canister go off: less AP on the next turn (ADR 0058).
    Dazzled,
    /// Took a tonic, and pays for it when the turn ends (ADR 0058).
    Tonic,
}

/// A status and how many of its turns are left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Condition {
    pub status: Status,
    pub turns: u8,
}

/// Replay decides the roll and carries the selected cover into resolution (ADR 0023).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AttackRoll {
    Hit,
    Miss { cover: Option<GridPos> },
    Stray(crate::ranged::Stray),
}

/// Ranged misses may stray. A reaction in melee never hits a bystander.
#[derive(Clone, Copy)]
pub(crate) enum Reaction {
    Melee(u8),
    Shot(ShotPreview),
}
impl Reaction {
    pub(crate) fn chance(self) -> u8 {
        match self {
            Self::Melee(chance) => chance,
            Self::Shot(preview) => preview.chance,
        }
    }
    pub(crate) fn cover(self) -> Option<GridPos> {
        match self {
            Self::Melee(_) => None,
            Self::Shot(preview) => preview.cover,
        }
    }
}

enum PartHit {
    Cover,
    Direct,
    Stray,
}

/// A ranged impact on a map part. Keep the part's original kind for playback after destruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoverImpact {
    pub at: GridPos,
    pub kind: PartKind,
    pub damage: u16,
    pub destroyed: bool,
    pub released: Option<EmbeddedSystem>,
}

/// Transient results of a command, kept outside the battle and replay hash.
#[derive(Default)]
pub(crate) struct ActionEffects {
    ruptures: Vec<(GridPos, EmbeddedSystem)>,
    left_door: Option<(UnitId, GridPos)>,
    shoved: Option<CivilianId>,
    pub(crate) outages: u32,
    pub(crate) amarant_loss: u32,
    pub(crate) isolated: Vec<crate::grid::Embedded>,
    pub(crate) damage: Vec<DamageOutcome>,
    /// What a gunman's charge did, which is not the Bureau's bill (ADR 0053).
    pub(crate) sabotage: Vec<DamageOutcome>,
    pub(crate) burning_rounds: u32,
    pub(crate) events: Vec<Event>,
    /// One command can span multiple rounds if units skip turns.
    pub(crate) explosion_rounds: Vec<u32>,
    /// Violence and noise not yet shown to the crowd (ADR 0025).
    pub(crate) acts: Vec<Act>,
    /// How many of them have reached a listening headset.
    acts_rung: usize,
    /// Every explosion during the command (ADR 0026), and how many have hurt the units and
    /// civilians in them so far.
    pub(crate) blasts: Vec<Blast>,
    blasts_resolved: usize,
    /// Raised floors that gave way, and how many have landed so far (ADR 0055).
    pub(crate) fallen: Vec<crate::grid::Fallen>,
    fallen_resolved: usize,
    /// Scrutiny of the loudest shot this command fired.
    pub(crate) gunfire: u32,
}

impl ActionEffects {
    /// Record everything one hit on the map did. The part hit first was broken by `by`, if
    /// an attack broke it; what its release broke in turn was not anyone's attack.
    fn record(&mut self, round: u32, by: Option<GridPos>, damage: Damage) {
        for (i, (at, outcome)) in damage.outcomes.into_iter().enumerate() {
            self.part_damage(at, by.filter(|_| i == 0), outcome);
        }
        if !damage.blasts.is_empty() && self.explosion_rounds.last() != Some(&round) {
            self.explosion_rounds.push(round);
        }
        self.isolated.extend(damage.isolated);
        self.blasts.extend(damage.blasts);
        self.fallen.extend(damage.fallen);
        self.events
            .extend(damage.leaks.into_iter().map(|at| Event::GasLeak { at }));
        self.events.extend(
            damage
                .sprinklers
                .into_iter()
                .map(|at| Event::Sprinkler { at }),
        );
    }

    /// Record damage to the part at `at`. A part broken by an attack is violence seen at
    /// `by` and `at`; one broken by fire is only heard (`by` is `None`). Either way it is as
    /// loud as what it released (ADR 0025, section 2).
    fn part_damage(&mut self, at: GridPos, by: Option<GridPos>, outcome: DamageOutcome) {
        // A part broken by an attack is violence seen and heard; a part an attack only
        // damages is violence seen and quiet (ADR 0025, section 2, as amended 2026-12-19:
        // a stall hit in full view startles the shoppers who see it). Fire damage that
        // breaks nothing is not an act.
        let breaks = matches!(outcome, DamageOutcome::Destroyed { .. });
        if breaks || by.is_some() {
            self.acts.push(Act {
                at,
                noise: noise_of(&outcome),
                seen: by.map_or(Vec::new(), |by| vec![by, at]),
            });
        }
        if let DamageOutcome::Destroyed {
            released: Some(line),
            ..
        } = outcome
            && matches!(
                line.system,
                EmbeddedSystem::PowerConduit | EmbeddedSystem::WaterMain
            )
        {
            self.ruptures.push((at, line.system));
        }
        self.damage.push(outcome);
    }
}

/// How loud a damage outcome is (ADR 0025): a broken part crashes, and a released gas
/// system explodes. Damage that breaks nothing is quiet.
pub fn noise_of(outcome: &DamageOutcome) -> Noise {
    match outcome {
        DamageOutcome::Destroyed {
            released: Some(e), ..
        } if matches!(e.system, EmbeddedSystem::GasLine | EmbeddedSystem::GasTank) => {
            Noise::Explosion
        }
        DamageOutcome::Destroyed { .. } => Noise::Crash,
        _ => Noise::Quiet,
    }
}

/// One unit in a battle. Fields are private: position and hit points change only through
/// battle commands, so the rules (one unit per tile, no healing past the start) hold for
/// every caller (ADR 0006).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    id: UnitId,
    side: Side,
    pos: GridPos,
    footprint: Footprint,
    hp: u16,
    /// Hit points it started with. Healing never goes past them.
    full_hp: u16,
    initiative: u8,
    kind: UnitKind,
    dry_turns: u8,
    heavy_armour: bool,
    haymaker: Option<GridPos>,
    conditions: Vec<Condition>,
    /// Which way the unit faces (ADR 0019). `All` by default: all-round sight.
    facing: crate::fog::Facing,
    /// The unit's gun, if it has one (ADR 0023). `None` by default: melee only.
    weapon: Option<crate::ranged::Weapon>,
    loadout: Option<crate::equipment::Loadout>,
    briefing: crate::projects::Briefing,
    /// An enemy's own suit, and whether it holds a lane on Guard (`patrol`).
    worn: crate::equipment::Armour,
    drilled: bool,
    armour: u16,
    /// Shots left in a cell carbine, or `None` for a gun that never runs dry.
    charter_kit: bool,
    regarded: bool,
    reserve_shots: u8,
    charge: Option<u8>,
    /// What is left on the belt.
    belt: [crate::equipment::Belt; 2],
    /// Treatments left in a field medical pack.
    pack_uses: u8,
    sighting: Option<spotting::Sighting>,
    reactions: u8,
    quickdraw_used: bool,
    /// This agent finished a turn beside a reporter during this attempt.
    contacted_press: bool,
    turn_spending: u16,
    trained_endurance: bool,
    deeds: Option<crate::soldiers::Knacks>,
    evacuation_orders: Vec<CivilianId>,
    soldier: Option<crate::soldiers::Soldier>,
    hits: u8,
    practice: crate::soldiers::Proficiency,
    /// Guard hits on enemies and enemy melee misses this mission (ADR 0029).
    reflexes: u8,
    wounded: bool,
    carrier: Option<UnitId>,
    down: Option<crate::soldiers::Down>,
    /// Turns left on their feet with no hit points (`inventions`).
    last_stand: Option<u8>,
}

impl Unit {
    /// Consecutive turns a Silt has ended out of water.
    pub fn dry_turns(&self) -> u8 {
        self.dry_turns
    }

    pub fn new(id: UnitId, side: Side, pos: GridPos, hp: u16, initiative: u8) -> Self {
        Self {
            id,
            side,
            pos,
            hp,
            full_hp: hp,
            initiative,
            footprint: Footprint::Single,
            kind: UnitKind::Standard,
            dry_turns: 0,
            heavy_armour: false,
            haymaker: None,
            conditions: Vec::new(),
            facing: crate::fog::Facing::All,
            weapon: None,
            loadout: None,
            briefing: crate::projects::Briefing::default(),
            worn: crate::equipment::Armour::None,
            drilled: false,
            armour: 0,
            charter_kit: false,
            regarded: false,
            reserve_shots: 0,
            charge: None,
            belt: Default::default(),
            pack_uses: 0,
            sighting: None,
            reactions: 0,
            quickdraw_used: false,
            contacted_press: false,
            turn_spending: 0,
            trained_endurance: false,
            deeds: None,
            evacuation_orders: Vec::new(),
            soldier: None,
            hits: 0,
            practice: crate::soldiers::Proficiency::default(),
            reflexes: 0,
            wounded: false,
            carrier: None,
            down: None,
            last_stand: None,
        }
    }

    pub fn watching(&self) -> bool {
        self.reactions > 0
    }

    /// The same unit, armed with `weapon` (ADR 0023).
    pub fn with_weapon(mut self, weapon: crate::ranged::Weapon) -> Self {
        self.weapon = Some(weapon);
        self
    }

    /// The unit's gun, if it has one.
    pub fn weapon(&self) -> Option<crate::ranged::Weapon> {
        self.weapon
    }

    /// The same unit, of another kind.
    pub fn with_kind(mut self, kind: UnitKind) -> Self {
        self.footprint = match kind {
            UnitKind::Bulwark => Footprint::Square,
            _ => Footprint::Single,
        };
        self.kind = kind;
        self
    }

    pub fn kind(&self) -> UnitKind {
        self.kind
    }

    /// A unit that starts facing `facing` (ADR 0019). Facing is set at setup here, and changes
    /// through movement, actions and turns. A remembered sound can redirect an enemy on activation.
    pub fn with_facing(
        id: UnitId,
        side: Side,
        pos: GridPos,
        hp: u16,
        initiative: u8,
        facing: crate::fog::Facing,
    ) -> Self {
        Self {
            facing,
            ..Self::new(id, side, pos, hp, initiative)
        }
    }

    /// Which way the unit faces (ADR 0019).
    pub fn facing(&self) -> crate::fog::Facing {
        self.facing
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
    Talent {
        unit: UnitId,
        knack: Knack,
        at: GridPos,
        choice: u8,
    },
    Passage {
        unit: UnitId,
        order: taps::Order,
    },
    Trial {
        unit: UnitId,
        order: trial::TrialOrder,
    },
    FileTrial(crate::results::Disclosure),
    CarryAgent {
        unit: UnitId,
        target: UnitId,
    },
    SetDownAgent {
        unit: UnitId,
        to: GridPos,
    },
    Extract {
        unit: UnitId,
    },
    Secure {
        unit: UnitId,
    },
    Abandon {
        unit: UnitId,
    },
    Shove {
        unit: UnitId,
        at: GridPos,
    },
    Drop {
        unit: UnitId,
        to: GridPos,
    },
    BreakRail {
        unit: UnitId,
        deck: GridPos,
        to: GridPos,
    },
    ShootRail {
        unit: UnitId,
        deck: GridPos,
        to: GridPos,
    },
    TerrainShot {
        unit: UnitId,
        at: GridPos,
    },
    PullCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    CarryCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    SetDownCivilian {
        unit: UnitId,
        to: GridPos,
    },
    StabiliseCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    Stabilise {
        unit: UnitId,
        target: UnitId,
    },
    Interact {
        unit: UnitId,
        at: GridPos,
    },
    Move {
        unit: UnitId,
        to: GridPos,
    },
    Attack {
        unit: UnitId,
        target: UnitId,
    },
    /// Strike an enemy in melee reach without killing it (ADR 0027).
    Subdue {
        unit: UnitId,
        target: UnitId,
    },
    /// Turn an adjacent unconscious enemy into a captive (ADR 0027).
    Restrain {
        unit: UnitId,
        target: UnitId,
    },
    /// Knock out an adjacent civilian. Deliberate harm (ADR 0027, section 6).
    SubdueCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Keep an adjacent unconscious civilian down until the mission ends. They are never
    /// a captive.
    RestrainCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Shoot an enemy the unit can see, within its weapon's range (ADR 0023). The hit is
    /// rolled by `replay`, as for melee, and passed in; `Battle` draws no number.
    Shoot {
        unit: UnitId,
        target: UnitId,
    },
    QuickShot {
        unit: UnitId,
        target: UnitId,
    },
    AimedShot {
        unit: UnitId,
        target: UnitId,
    },
    /// Fire the gun in the secondary slot (ADR 0024).
    SidearmShot {
        unit: UnitId,
        target: UnitId,
    },
    /// Go down on one knee until the agent stands (ADR 0052).
    Kneel {
        unit: UnitId,
    },
    Stand {
        unit: UnitId,
    },
    Watch {
        unit: UnitId,
    },
    /// Playback only. Old journals used a different cover rule and no strays.
    LegacyShoot {
        unit: UnitId,
        target: UnitId,
    },
    /// Legacy journal entry. Live orders use TerrainShot.
    ShootPart {
        unit: UnitId,
        at: GridPos,
    },
    /// Attack the wall or prop at `at`.
    AttackPart {
        unit: UnitId,
        at: GridPos,
    },
    Delay {
        unit: UnitId,
    },
    /// Turn to face `facing` (ADR 0019). Costs `TURN_AP`; the unit does not move.
    Turn {
        unit: UnitId,
        facing: crate::fog::Facing,
    },
    /// A squad unit tells an adjacent civilian to leave the map. The civilian walks in
    /// the civilian phase at the end of the round.
    Evacuate {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Set a unit on fire: it takes `BURN_DAMAGE` at the start of each of its turns for
    /// `BURN_TURNS` turns. A burn on a burning unit refreshes it; it does not stack.
    Ignite {
        unit: UnitId,
    },
    /// Knock a unit down: it skips its turns until it has skipped `KNOCKDOWN_TURNS`.
    KnockDown {
        unit: UnitId,
    },
    EndTurn,
    /// Throw a steam canister from the belt (ADR 0024).
    Throw {
        unit: UnitId,
        at: GridPos,
    },
    /// Fix a breaching charge from the belt to an adjacent wall or prop (ADR 0024).
    PlaceCharge {
        unit: UnitId,
        at: GridPos,
    },
    /// Get an adjacent downed agent back on their feet with a field stim (ADR 0027).
    Stim {
        unit: UnitId,
        target: UnitId,
    },
    /// Take gear from the floor into its slot, and leave what the slot held (ADR 0024). A
    /// belt item names the slot it goes into.
    Take {
        unit: UnitId,
        at: GridPos,
        item: crate::equipment::Item,
    },
    /// Give a hurt agent beside this one hit points from a field medical pack (ADR 0024).
    Heal {
        unit: UnitId,
        target: UnitId,
    },
    HealCivilian {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Pick up the crate the Ferrymen came for, from beside it (ADR 0053).
    LiftGoods {
        unit: UnitId,
    },
    /// Put the crate down where the unit stands.
    LowerGoods {
        unit: UnitId,
    },
    /// After You: delay, but act straight after `after` instead of last.
    DelayAfter {
        unit: UnitId,
        after: UnitId,
    },
    /// Guardian: change places with an adjacent teammate.
    Swap {
        unit: UnitId,
        target: UnitId,
    },
    /// Judo: a shove that sends its target to `to` instead of straight back.
    Judo {
        unit: UnitId,
        at: GridPos,
        to: GridPos,
    },
    /// Scrambler: climb onto the floor above.
    Climb {
        unit: UnitId,
        to: GridPos,
    },
    /// A Murmuration flies to `to`, over whatever is in the way (ADR 0061).
    Swoop {
        unit: UnitId,
        to: GridPos,
    },
    /// Discretion: send an adjacent civilian behind cover.
    Shelter {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Press Liaison: have the news crew follow the agent for a round.
    LeadPress {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Throw a canister or decoy speaker from the belt (ADR 0058).
    Toss {
        unit: UnitId,
        at: GridPos,
        item: crate::equipment::Belt,
    },
    /// Send everyone in earshot to an exit with a loudhailer (ADR 0058).
    Hail {
        unit: UnitId,
    },
    /// Put a spare cell in a cell carbine (ADR 0058).
    Reload {
        unit: UnitId,
    },
    /// Take a tonic from the belt (ADR 0058).
    Dose {
        unit: UnitId,
    },
    /// Serve a gag order on an adjacent witness (ADR 0058).
    Gag {
        unit: UnitId,
        civilian: CivilianId,
    },
    /// Fix a shaped charge from the belt to an adjacent wall or prop (ADR 0058).
    PlaceShaped {
        unit: UnitId,
        at: GridPos,
    },
    /// Fly the spotter drone to `to` and look around from there (ADR 0058).
    Fly {
        unit: UnitId,
        to: GridPos,
    },
    /// An enemy's standard shot at the drone that `owner` has up (ADR 0058).
    ShootDrone {
        unit: UnitId,
        owner: UnitId,
    },
    /// Mark a doorway that no horror may cross (ADR 0058).
    Chalk {
        unit: UnitId,
        at: GridPos,
    },
    /// Set off a crowd stunner where the agent stands (ADR 0057).
    Stun {
        unit: UnitId,
    },
    /// Turn a mains key in a water main within reach, to flood or drain the room (ADR 0057).
    TurnKey {
        unit: UnitId,
        at: GridPos,
        flow: crate::grid::Flow,
    },
    /// Fix a keystone charge to an adjacent wall, to drop the floor above it or below it
    /// (ADR 0057).
    PlaceKeystone {
        unit: UnitId,
        at: GridPos,
        storey: crate::grid::Storey,
    },
    /// Lock or unlock a door or shutter that the agent can see, with the master seal (ADR 0057).
    Seal {
        unit: UnitId,
        at: GridPos,
    },
    /// Project a copy of the agent, which people take for the real one (ADR 0057).
    Project {
        unit: UnitId,
        at: GridPos,
    },
    /// Play the litany, so horrors near the agent leave the squad alone (ADR 0057).
    PlayLitany {
        unit: UnitId,
    },
    /// Fix a home-made charge from the belt to an adjacent wall or prop (research S5).
    PlaceHomeCharge {
        unit: UnitId,
        at: GridPos,
    },
    /// Cut through an adjacent wall, door, prop or raised floor (research H5).
    Cut {
        unit: UnitId,
        at: GridPos,
    },
    /// Fly to `to` with a flight harness (research H10).
    Leap {
        unit: UnitId,
        to: GridPos,
    },
}

impl Command {
    /// Who attacks whom, and how for a shot.
    pub(crate) fn aimed_at(self) -> Option<(UnitId, UnitId, Option<ShotMode>)> {
        match self {
            Self::Attack { unit, target } | Self::Subdue { unit, target } => {
                Some((unit, target, None))
            }
            _ => self
                .unit_shot()
                .map(|(unit, target, mode)| (unit, target, Some(mode))),
        }
    }

    /// Only contemporary shots use exposure and seeded strays.
    pub fn unit_shot(self) -> Option<(UnitId, UnitId, ShotMode)> {
        match self {
            Self::Shoot { unit, target } => Some((unit, target, ShotMode::Standard)),
            Self::QuickShot { unit, target } => Some((unit, target, ShotMode::Quick)),
            Self::AimedShot { unit, target } => Some((unit, target, ShotMode::Aimed)),
            Self::SidearmShot { unit, target } => Some((unit, target, ShotMode::Sidearm)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleError {
    HandsFull,
    Unavailable,
    ResistsShove,
    /// The cell carbine has no shots left.
    EmptyCell,
    /// The agent has to stand up first (ADR 0052).
    Kneeling,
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
    /// Only intact walls and props can be targeted: not floors, rubble or empty cells.
    NotTargetable,
    /// The unit is knocked down and cannot act until it stands up.
    KnockedDown,
    /// No civilian with that id is on the map.
    UnknownCivilian,
    AlreadyEvacuating,
    /// Only the squad can give civilians orders.
    NotSquad,
    /// The press takes no orders (ADR 0012).
    Press,
    /// The order needs a knack this agent has not earned.
    Untrained,
    /// Legacy missions restricted Silt to flood water (ADR 0020).
    NeedsWater,
    /// A locked door would leave a civilian with no way out (ADR 0057).
    LocksIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    SquadWon,
    EnemyWon,
}

/// A patrolling enemy's beat (ADR 0014): the cells it walks, the index of the cell it is
/// heading for, and which way along the beat it is walking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patrol {
    id: UnitId,
    beat: Vec<GridPos>,
    heading: usize,
    forward: bool,
}

impl Patrol {
    /// The beat cell the enemy is walking toward.
    pub fn target(&self) -> Option<GridPos> {
        self.beat.get(self.heading).copied()
    }

    pub fn id(&self) -> UnitId {
        self.id
    }

    pub fn beat(&self) -> &[GridPos] {
        &self.beat
    }

    pub fn heading_index(&self) -> usize {
        self.heading
    }

    pub fn is_forward(&self) -> bool {
        self.forward
    }

    /// Head for the next cell along the beat, turning round at either end.
    fn advance(&mut self) {
        let last = self.beat.len().saturating_sub(1);
        if self.forward && self.heading >= last {
            self.forward = false;
        } else if !self.forward && self.heading == 0 {
            self.forward = true;
        }
        self.heading = if self.forward {
            self.heading.saturating_add(1).min(last)
        } else {
            self.heading.saturating_sub(1)
        };
    }
}

#[derive(Clone, Debug)]
pub struct Battle {
    pub(crate) charter: u16,
    trace_anchor: Option<GridPos>,
    early_ward: Option<early_ward::Ward>,
    shift: Option<shift::Shift>,
    taps: Option<taps::Encounter>,
    raid: Option<raid::Raid>,
    goods: Option<goods::Goods>,
    withdrawal: Option<withdrawal::Withdrawal>,
    trial: Option<trial::Trial>,
    encounters: crate::catalogue::Encounters,
    // Not hashed: its effects are on the units.
    issue: Option<crate::issue::Issue>,
    // Not hashed: they decide what enemies choose to do, and a recording holds the choices.
    crew: Option<crate::crews::Crew>,
    /// Where each person on the patrol was told to stand.
    posts: std::collections::BTreeMap<UnitId, GridPos>,
    /// Hired hands who went home. Nobody saw them die.
    walked_out: Vec<UnitId>,
    pub(crate) amphibious_silt: bool,
    /// Agents and civilians share the fire and first aid rules, and evacuation orders
    /// reach the eight neighbours (ADR 0028, sections 5 and 11).
    pub(crate) even_rescue: bool,
    /// Whether people on a patrol strike again while their AP lasts, for `PERSON_DAMAGE` a blow
    /// (ADR 0003). Not hashed: the units hold the result.
    pub(crate) lighter_blows: bool,
    /// Confirmed in-sight area harm counts as deliberate (ADR 0028). Earlier attempts
    /// keep accidental scoring.
    pub(crate) deliberate_area: bool,
    /// Who a confirmed squad area attack may mark. Transient, not hashed.
    area_intent: Option<AreaIntent>,
    pub(crate) impact_rules: ImpactRules,
    pub(crate) pressure: Option<crate::pressure::Conditions>,
    leads: std::collections::BTreeMap<UnitId, awareness::Lead>,
    civic: civic_knacks::CivicState,
    field_skills: field_knacks::FieldSkills,
    uncanny: uncanny::UncannyState,
    partners: partners::PartnerState,
    lineup: Option<crate::soldiers::Lineup>,
    // Keep the seats even if a participant is later removed from the map.
    pub(crate) stabilisations: Vec<(UnitId, UnitId)>,
    pub(crate) staff_guide: Option<UnitId>,
    pub(crate) protection: Option<crate::policing::Protection>,
    team: Option<crate::factions::FieldTeam>,
    responders: Vec<ResponseTeam>,
    /// Every hidden Window is named (ADR 0057).
    marked: bool,
    objective: crate::objectives::Objective,
    // Immutable exit markers copied at dispatch for the objective display.
    pub(crate) evacuation_exits: Vec<GridPos>,
    units: Vec<(Unit, Ap)>,
    crowd: Crowd,
    round: Round,
    round_number: u32,
    /// Each patrolling enemy's beat (ADR 0014): the cells it walks, reversing at each end.
    /// Enemies with no beat do not patrol.
    beats: Vec<Patrol>,
    charges: Vec<belt::Charge>,
    chalk: chalk::Chalk,
    lasting: lasting::Lasting,
    /// Where each agent's spotter drone hovers.
    drones: std::collections::BTreeMap<UnitId, GridPos>,
    /// What everyone in a listening headset has heard.
    ears: std::collections::BTreeMap<UnitId, helmet::Ears>,
    salvage: Option<salvage::Salvage>,
    /// The dead, where they fell. Not hashed: they no longer take part.
    fallen: Vec<Unit>,
}

impl Battle {
    #[cfg(debug_assertions)]
    pub(crate) fn assert_invariants(&self) {
        for u in self.units() {
            if let Some(id) = u.carrier {
                debug_assert!(u.down.is_some());
                debug_assert_eq!(self.unit(id).map(Unit::pos), Some(u.pos));
                debug_assert_eq!(self.agent_passenger(id).map(Unit::id), Some(u.id));
                debug_assert!(self.crowd.passenger(id).is_none());
            }
        }
        for c in self.crowd.present() {
            if let Some(id) = c.carrier() {
                debug_assert!(c.down().is_some() || self.held_by(id).is_some());
                debug_assert_eq!(self.unit(id).map(Unit::pos), Some(c.pos()));
                debug_assert_eq!(self.crowd.passenger(id).map(Civilian::id), Some(c.id()));
            }
        }

        debug_assert!(
            self.units
                .iter()
                .all(|(u, ap)| ap.units() <= u16::from(u.endurance().cap()) * UNITS_PER_AP),
            "a unit's action points exceeded the battle cap"
        );
    }

    /// Start a battle. Every unit gets its first turn's AP when its turn begins, not here.
    pub fn new(units: Vec<Unit>) -> Self {
        Self::with_civilians(units, Vec::new())
    }

    /// Start a battle with civilians on the map. A civilian placed on a unit's tile is
    /// left out, so no tile starts with two occupants.
    pub fn with_civilians(units: Vec<Unit>, civilians: Vec<Civilian>) -> Self {
        let crowd = Crowd::new(
            civilians
                .into_iter()
                .filter(|c| !units.iter().any(|u| u.occupies(c.pos()))),
        );
        let round = Round::new(units.iter().map(|u| Entry {
            unit: u.id,
            initiative: u.initiative,
        }));
        let units = units.into_iter().map(|u| (u, Ap::empty())).collect();
        let mut battle = Self {
            charter: 0,
            trace_anchor: None,
            early_ward: None,
            shift: None,
            taps: None,
            raid: None,
            goods: None,
            withdrawal: None,
            trial: None,
            encounters: Default::default(),
            issue: None,
            crew: None,
            posts: Default::default(),
            walked_out: Vec::new(),
            amphibious_silt: true,
            even_rescue: true,
            lighter_blows: true,
            deliberate_area: true,
            area_intent: None,
            impact_rules: ImpactRules::Current,
            pressure: None,
            leads: Default::default(),
            civic: Default::default(),
            field_skills: Default::default(),
            uncanny: Default::default(),
            partners: Default::default(),
            lineup: None,
            stabilisations: Vec::new(),
            staff_guide: None,
            protection: None,
            team: None,
            responders: Vec::new(),
            marked: false,
            objective: Default::default(),
            evacuation_exits: Vec::new(),
            units,
            crowd,
            round,
            round_number: 1,
            beats: Vec::new(),
            charges: Vec::new(),
            chalk: Default::default(),
            lasting: Default::default(),
            drones: Default::default(),
            ears: Default::default(),
            salvage: None,
            fallen: Vec::new(),
        };
        // Nobody has a status yet, so the first turn only needs its AP. Surfaces under
        // a unit at the start take effect from its next turn.
        if let Some(id) = battle.active() {
            let ap = battle.ap_of(id).begin_turn();
            battle.set_ap(id, ap);
        }
        battle
    }

    /// Give an enemy a patrol beat (ADR 0014): the cells it walks in order, reversing at
    /// each end. The enemy should stand on the beat's first cell; it heads for the second.
    /// Consecutive cells must be adjacent on one level, so every step is a single move; a
    /// beat that is not is refused, rather than stored as a patrol that can never move.
    /// A beat of fewer than two cells removes the patrol.
    pub fn set_beat(&mut self, id: UnitId, beat: Vec<GridPos>) -> Result<(), BattleError> {
        let adjacent =
            |a: GridPos, b: GridPos| a.z == b.z && a.x.abs_diff(b.x) + a.y.abs_diff(b.y) == 1;
        if beat.windows(2).any(|w| !adjacent(w[0], w[1])) {
            return Err(BattleError::NotAdjacent);
        }
        self.beats.retain(|p| p.id != id);
        if beat.len() >= 2 {
            self.beats.push(Patrol {
                id,
                beat,
                heading: 1,
                forward: true,
            });
        }
        Ok(())
    }

    /// Every patrol, in the order they were set.
    pub fn patrols(&self) -> impl Iterator<Item = &Patrol> {
        self.beats.iter()
    }

    /// The patrol of an enemy, if it patrols.
    pub fn patrol_of(&self, id: UnitId) -> Option<&Patrol> {
        self.beats.iter().find(|p| p.id == id)
    }

    /// Once a patrolling enemy reaches the cell it was heading for, it heads for the next
    /// one along its beat, reversing at each end (ADR 0014).
    fn advance_patrol(&mut self, id: UnitId, now_at: GridPos) {
        if let Some(p) = self.beats.iter_mut().find(|p| p.id == id)
            && p.target() == Some(now_at)
        {
            p.advance();
        }
    }

    pub fn active(&self) -> Option<UnitId> {
        self.round.next_actor()
    }

    pub fn same_turn(&self, round: u32, actor: UnitId) -> bool {
        self.round_number == round && self.active() == Some(actor)
    }

    pub fn round_number(&self) -> u32 {
        self.round_number
    }

    /// Living units in roster order, without allocating or looking up each id.
    pub fn units(&self) -> impl Iterator<Item = &Unit> {
        self.units.iter().map(|(unit, _)| unit)
    }

    /// The standing carrier takes priority for a tile action even if their
    /// passenger has an earlier seat. Area effects still visit both bodies.
    pub fn occupant(&self, at: GridPos) -> Option<&Unit> {
        self.units()
            .filter(|u| u.occupies(at))
            .min_by_key(|u| u.down.is_some())
    }

    pub fn unit(&self, id: UnitId) -> Option<&Unit> {
        self.units().find(|u| u.id == id)
    }

    /// The exact pool in quarter-points (ADR 0011).
    pub fn ap_units(&self, id: UnitId) -> u16 {
        self.ap_of(id).units()
    }

    /// The facing of a unit (ADR 0019); `All` for an unknown id.
    pub fn facing(&self, id: UnitId) -> crate::fog::Facing {
        self.unit(id).map_or(crate::fog::Facing::All, Unit::facing)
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

    pub(crate) fn use_legacy_injuries(&mut self) {
        self.crowd.legacy_injuries = true;
        self.even_rescue = false;
        self.deliberate_area = false;
    }
    pub(crate) fn set_persistent_exits(&mut self, enabled: bool) {
        self.crowd.persistent_exits = enabled;
        self.crowd.hides = enabled;
        self.crowd.unrest = enabled;
        self.crowd.queues = enabled;
    }
    /// Whether people use cover on their own (ADR 0025, amended 2026-12-23).
    pub fn uses_cover(&self) -> bool {
        self.crowd.hides
    }
    /// Whether people run out through a hazard and a fleeing crowd draws scrutiny (ADR 0028).
    pub fn counts_unrest(&self) -> bool {
        self.crowd.unrest
    }
    /// Whether people wait behind others leaving by the same exit (ADR 0025).
    pub fn queues_at_exits(&self) -> bool {
        self.crowd.queues
    }
    pub(crate) fn forget_queues(&mut self) {
        self.crowd.queues = false;
    }
    pub(crate) fn forget_exits(&mut self) {
        self.crowd.persistent_exits = false;
    }
    /// Whether a burning agent can be saved like a civilian, and evacuation orders work
    /// diagonally (ADR 0028, sections 5 and 11).
    pub fn even_rescue(&self) -> bool {
        self.even_rescue
    }
    /// Whether people on a patrol strike again while their AP lasts, for `PERSON_DAMAGE` a blow
    /// instead of one of `ATTACK_DAMAGE`.
    pub fn lighter_blows(&self) -> bool {
        self.lighter_blows
    }
    /// What a melee hit by `attacker` does before armour.
    fn blow_damage(&self, attacker: &Unit) -> u16 {
        let person = attacker.side == Side::Enemy && attacker.kind == UnitKind::Standard;
        if self.lighter_blows && person {
            PERSON_DAMAGE
        } else {
            attacker.melee_damage()
        }
    }
    /// Whether confirmed in-sight area harm counts as deliberate (ADR 0028).
    pub fn deliberate_area(&self) -> bool {
        self.deliberate_area
    }
    fn intent_for(&self, command: Command) -> Option<AreaIntent> {
        if !self.deliberate_area {
            return None;
        }
        let unit = match command {
            Command::AttackPart { unit, .. }
            | Command::Cut { unit, .. }
            | Command::TerrainShot { unit, .. }
            | Command::ShootPart { unit, .. } => unit,
            Command::Toss {
                unit,
                item: Belt::GasCanister,
                ..
            } => unit,
            _ => return None,
        };
        self.unit(unit)
            .filter(|u| u.side() == Side::Squad)
            .map(|_| AreaIntent::Seen)
    }

    fn civilian_health(&self) -> std::collections::BTreeMap<CivilianId, (u16, GridPos)> {
        self.crowd
            .present()
            .iter()
            .map(|c| (c.id(), (c.hp(), c.pos())))
            .collect()
    }

    fn mark_area_harm(&mut self, grid: &TileGrid, area: Option<&[GridPos]>) {
        let Some(intent) = self.area_intent.clone() else {
            return;
        };
        let seen = crate::fog::squad_view(grid, self);
        let ids: Vec<_> = self
            .crowd
            .present()
            .iter()
            .filter(|c| area.is_none_or(|area| area.contains(&c.pos())))
            .filter(|c| match &intent {
                AreaIntent::Seen => seen.contains(&c.pos()),
                AreaIntent::Listed(listed) => listed.contains(&c.id()),
            })
            .map(Civilian::id)
            .collect();
        for id in ids {
            self.crowd.mark_deliberate(id);
        }
    }

    fn mark_fallen_harm(
        &mut self,
        grid: &TileGrid,
        before: &std::collections::BTreeMap<CivilianId, (u16, GridPos)>,
    ) {
        if !matches!(self.area_intent, Some(AreaIntent::Seen)) {
            return;
        }
        let seen = crate::fog::squad_view(grid, self);
        let ids: Vec<_> = before
            .iter()
            .filter(|&(id, &(hp, at))| {
                seen.contains(&at) && self.crowd.get(*id).is_some_and(|c| c.hp() < hp)
            })
            .map(|(&id, _)| id)
            .collect();
        for id in ids {
            self.crowd.mark_deliberate(id);
        }
    }

    /// Whether someone at `from` is close enough to order `to` out.
    pub fn in_order_reach(&self, grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
        if self.even_rescue {
            in_melee_reach(grid, from, to)
        } else {
            orthogonal_neighbour(grid, from, to)
        }
    }
    pub(crate) fn forget_unrest(&mut self) {
        self.crowd.unrest = false;
    }
    pub(crate) fn forget_cover(&mut self) {
        self.crowd.hides = false;
        for (unit, _) in &mut self.units {
            if unit.side == Side::Enemy {
                unit.weapon = None;
            }
        }
    }
    /// The civilians, on the map and evacuated, with what they have seen.
    pub fn crowd(&self) -> &Crowd {
        &self.crowd
    }

    /// Bring the news crew onto the map, once (ADR 0012). The replay layer calls this
    /// when a dispatched crew's travel time is up (`SimState::press_due`). Does nothing once
    /// the press is here or the battle is over. The crew looks around as it arrives.
    /// Returns whether any press arrived.
    pub(crate) fn admit_press(&mut self, grid: &TileGrid) -> bool {
        if self.crowd.has_press() || self.outcome().is_some() {
            return false;
        }
        let units: Vec<GridPos> = self.units().flat_map(Unit::cells).collect();
        let arrived = self.crowd.admit_press(grid, &units, self.reserved_exit()) > 0;
        if arrived {
            self.tram_press_arrived();
            self.notice_horrors(grid);
        }
        arrived
    }

    /// Whether no unit or civilian stands on `pos`. Used to find a free cell to move
    /// into; it does not check the map (use `TileGrid::in_bounds` for that).
    pub fn grid_free(&self, pos: GridPos) -> bool {
        !self.occupied(pos)
    }

    /// Whether a living unit has `status`.
    pub fn has_status(&self, id: UnitId, status: Status) -> bool {
        self.status_turns(id, status).is_some()
    }

    /// The turns left on a status, if the unit has it.
    pub fn status_turns(&self, id: UnitId, status: Status) -> Option<u8> {
        self.unit(id)?
            .conditions
            .iter()
            .find(|c| c.status == status)
            .map(|c| c.turns)
    }

    pub fn living(&self, side: Side) -> usize {
        self.units
            .iter()
            .filter(|(u, _)| u.side == side && u.down.is_none() && !u.is_shell())
            .count()
    }

    pub(crate) fn install_protection(&mut self, cover: crate::policing::Protection) {
        self.protection = Some(cover);
        if cover.occupant.is_some()
            && self.objective.task() == crate::objectives::Task::Evacuation
            && let Some(team) = &mut self.team
            && team.faction == crate::sites::PAX
        {
            team.acknowledge_order();
        }
    }
    pub fn team(&self) -> Option<crate::factions::FieldTeam> {
        self.team.or_else(|| {
            self.responders
                .iter()
                .find(|t| t.assignment == Assignment::Protection)
                .map(ResponseTeam::status)
        })
    }
    pub(crate) fn welcome_team(&mut self, faction: crate::grid::FactionId) {
        use crate::civilians::Affiliation;
        let mut people = self.crowd.present().to_vec();
        self.team = Some(crate::factions::FieldTeam {
            faction,
            progress: crate::factions::Progress::Assigned,
        });
        for (id, p) in crate::factions::CREW
            .into_iter()
            .zip(crate::factions::ARRIVAL)
        {
            people.push(
                if faction == crate::sites::PANORAMA && id == crate::factions::CREW[0] {
                    Civilian::press(id, p)
                } else {
                    Civilian::new(id, p, Affiliation::Faction(faction))
                },
            );
        }
        self.crowd = Crowd::new(people);
        if matches!(
            faction,
            crate::sites::CAISSON | crate::prototype_map::BIOTECH_HOUSE
        ) {
            let _ = self.crowd.order_evacuation(CivilianId(1));
        }
    }
    fn reserved_exit(&self) -> Option<GridPos> {
        (self.objective.task() == crate::objectives::Task::Infiltration)
            .then_some(crate::objectives::EXIT)
    }

    pub fn objective(&self) -> crate::objectives::Objective {
        self.objective
    }
    pub(crate) fn begin_search(&mut self, search: crate::orchard::Search) {
        self.objective.search = Some(search);
    }

    fn observe_search(&mut self, grid: &TileGrid) {
        if let Some(mut search) = self.objective.search {
            search.observe(grid, self);
            self.objective.search = Some(search);
        }
    }

    pub(crate) fn set_objective(
        &mut self,
        grid: &TileGrid,
        task: crate::objectives::Task,
        site: Option<crate::sites::Location>,
    ) {
        self.objective = crate::objectives::Objective::new(task, grid, self, site);
        if task == crate::objectives::Task::Evacuation {
            self.evacuation_exits = grid.exits().to_vec();
        }
    }
    pub fn outcome(&self) -> Option<Outcome> {
        if let Some(raid) = self.raid {
            return raid.result(self);
        }
        match &self.withdrawal {
            Some(w) => self.withdrawal_result(w),
            None => self.objective.result(self),
        }
    }

    /// Whether `command` would succeed, without applying it. For the view and the enemy
    /// AI, which need to ask before they act.
    pub fn check(&self, grid: &TileGrid, command: Command) -> Result<(), BattleError> {
        self.clone().apply(&mut grid.clone(), command).map(|_| ())
    }

    /// Every cell the active unit can reach by single steps with its remaining AP, and the
    /// AP left there. Built on `check`, so it agrees with `apply` cell for cell: a cell is
    /// listed only if the game would accept a legal path of steps to it. The unit's own
    /// cell is not listed. Empty when the unit cannot act.
    pub fn reach(&self, grid: &TileGrid) -> std::collections::BTreeMap<GridPos, u8> {
        let Some(start) = self.active().and_then(|id| self.unit(id)).map(Unit::pos) else {
            return std::collections::BTreeMap::new();
        };
        self.search_reach(grid)
            .into_iter()
            .filter(|(cell, _)| *cell != start)
            .map(|(cell, (units, _))| (cell, u8::try_from(units / UNITS_PER_AP).unwrap_or(u8::MAX)))
            .collect()
    }

    /// The steps the active unit would take to reach `to` for the least AP, in order and
    /// ending at `to`, or `None` if `reach` does not list it. Each step is a `Move` that
    /// `apply` accepts in turn, so the view can send them one by one.
    pub fn route(&self, grid: &TileGrid, to: GridPos) -> Option<Vec<GridPos>> {
        let start = self.unit(self.active()?)?.pos;
        if to == start {
            return None;
        }
        let found = self.search_reach(grid);
        let mut steps = vec![to];
        let mut at = to;
        while let Some((_, Some(prev))) = found.get(&at) {
            if *prev == start {
                steps.reverse();
                return Some(steps);
            }
            steps.push(*prev);
            at = *prev;
        }
        None
    }

    /// Dijkstra on AP spent from the active unit's cell: for every reachable cell, the
    /// most AP (in quarter-points) the unit can have left there, and the cell it steps
    /// from on that route (`None` for the start).
    fn search_reach(
        &self,
        grid: &TileGrid,
    ) -> std::collections::BTreeMap<GridPos, (u16, Option<GridPos>)> {
        let mut best: std::collections::BTreeMap<GridPos, (u16, Option<GridPos>)> =
            std::collections::BTreeMap::new();
        let Some(id) = self.active() else { return best };
        let Some(start) = self.unit(id).map(Unit::pos) else {
            return best;
        };
        let start_pool = self.ap_of(id).units();
        // Retain the state reached by the best path. A probe starts where
        // its predecessor actually ended, including objectives and hazards.
        let mut paths = std::collections::BTreeMap::new();
        paths.insert(start, (self.clone(), grid.clone()));
        let mut open = std::collections::BinaryHeap::new();
        best.insert(start, (start_pool, None));
        open.push((start_pool, start));
        while let Some((pool, pos)) = open.pop() {
            if best.get(&pos).is_some_and(|(b, _)| *b > pool) {
                continue;
            }
            let Some((current, board)) = paths.remove(&pos) else {
                continue;
            };
            for next in step_cells(pos) {
                let cost = if current
                    .unit(id)
                    .is_some_and(|u| u.footprint == Footprint::Square)
                {
                    current.square_step(&board, id, pos, next).ok()
                } else {
                    current
                        .movement_cost(&board, id, pos, next)
                        .map(|cost| cost + current.rise_units(id))
                };
                let Some(left) = cost.and_then(|cost| pool.checked_sub(cost)) else {
                    continue;
                };
                if best.get(&next).is_some_and(|(b, _)| *b >= left) {
                    continue;
                }
                let mut probe = current.clone();
                let cmd = Command::Move { unit: id, to: next };
                let mut next_board = board.clone();
                if probe.apply(&mut next_board, cmd).is_err() {
                    continue;
                }
                best.insert(next, (left, Some(pos)));
                // A final step can be legal even though the turn or mission
                // ends there. Never use a later activation's AP in this route.
                if left > 0 && probe.outcome().is_none() && probe.same_turn(self.round_number(), id)
                {
                    paths.insert(next, (probe, next_board));
                    open.push((left, next));
                }
            }
        }
        best
    }

    /// Apply a command. The map belongs to the caller (`SimState`). A battle reads it to
    /// check moves and what civilians can see, and changes it only through `TileGrid`'s
    /// rule-checked methods (ADR 0006, amended): `damage` when a unit attacks a part, and
    /// `tick_surfaces` in the environment phase at the end of each round. Every damage
    /// dealt is returned, in order, so the caller can tally collateral.
    ///
    /// Mission deployment resolves opening sightings. Only accepted orders
    /// can produce further sightings.
    pub fn apply(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
    ) -> Result<Vec<DamageOutcome>, BattleError> {
        self.apply_with_hit(grid, command, true)
    }

    /// `apply`, with the attack's hit or miss already decided by the caller (ADR 0019).
    /// Every command goes through the same horror checks and game-over check; `hits` only
    /// matters to an attack, and `apply` passes `true`.
    pub fn apply_with_hit(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
        hits: bool,
    ) -> Result<Vec<DamageOutcome>, BattleError> {
        let roll = if hits {
            AttackRoll::Hit
        } else {
            let cover = self
                .attack_preview(grid, command)
                .and_then(|(_, cover)| cover);
            AttackRoll::Miss { cover }
        };
        self.apply_recording_effects(grid, command, roll, |_, _, _, _, preview| {
            if hits {
                AttackRoll::Hit
            } else {
                AttackRoll::Miss {
                    cover: preview.cover(),
                }
            }
        })
        .map(|effects| effects.damage)
    }

    /// Chance and possible cover impact for a legal attack. Melee never hits cover.
    pub(crate) fn attack_preview(
        &self,
        grid: &TileGrid,
        command: Command,
    ) -> Option<(u8, Option<GridPos>)> {
        match command {
            Command::Shove { unit, at } | Command::Judo { unit, at, .. } => {
                let actor = self.unit(unit)?;
                if let Some(u) = self.occupant(at) {
                    Some((
                        hit_chance(actor.pos(), at, u.facing(), u.helmet().arc()),
                        None,
                    ))
                } else {
                    self.crowd.occupies(at).then_some((BASE_HIT_CHANCE, None))
                }
            }
            Command::ShootRail { unit, deck: at, .. } | Command::TerrainShot { unit, at } => {
                Some((crate::ranged::terrain_chance(self.unit(unit)?, at)?, None))
            }
            Command::ShootDrone { unit, owner } => {
                let at = *self.drones.get(&owner)?;
                Some((crate::ranged::terrain_chance(self.unit(unit)?, at)?, None))
            }
            Command::Attack { unit, target } | Command::Subdue { unit, target } => {
                let victim = self.unit(target)?;
                let (from, at) = self.unit(unit)?.contact(grid, victim)?;
                Some((victim.melee_chance(from, at), None))
            }
            Command::SubdueCivilian { .. } => Some((BASE_HIT_CHANCE, None)),
            Command::LegacyShoot { unit, target } => {
                crate::ranged::legacy_shot(grid, self.unit(unit)?, self.unit(target)?)
            }
            _ => {
                let (unit, target, mode) = command.unit_shot()?;
                let (preview, _) =
                    crate::ranged::shot_details(grid, self.unit(unit)?, self.unit(target)?, mode)?;
                Some((preview.chance, preview.cover))
            }
        }
    }

    pub(crate) fn apply_recording_effects(
        &mut self,
        grid: &mut TileGrid,
        command: Command,
        roll: AttackRoll,
        mut reaction: impl FnMut(&Battle, &TileGrid, &Unit, &Unit, Reaction) -> AttackRoll,
    ) -> Result<ActionEffects, BattleError> {
        if let Command::FileTrial(choice) = command {
            self.file_trial(choice)?;
            return Ok(ActionEffects::default());
        }
        if self.outcome().is_some() {
            return Err(BattleError::BattleOver);
        }
        let mut before: Vec<GridPos> = self.units.iter().map(|(u, _)| u.pos).collect();
        let ids: Vec<UnitId> = self.units.iter().map(|(u, _)| u.id).collect();
        let mut effects = ActionEffects::default();
        // A deliberate drop can itself incapacitate its actor before the
        // hazard queue runs. Ordinary end-turn commands have already advanced.
        let initial = self.active();
        let ferrymen = self.ferry_state(command);
        let start = self.before();
        self.check_hands(grid, command)?;
        self.check_posture(command)?;
        self.check_grapple(grid, command)?;
        let calm = self.before_blow(command);
        self.apply_command(grid, &mut effects, command, roll)?;
        if matches!(command, Command::Secure { .. } | Command::Abandon { .. }) {
            if self.lineup.is_some_and(|l| l.tracks_talents()) {
                self.credit_field_skills(grid, &effects, command);
            }
            return Ok(effects);
        }
        let actor = if matches!(
            command,
            Command::PullCivilian { .. }
                | Command::Drop { .. }
                | Command::Interact { .. }
                | Command::Shove { .. }
                | Command::Judo { .. }
                | Command::Extract { .. }
                | Command::Talent {
                    knack: Knack::LastOneOut,
                    ..
                }
                | Command::Trial { .. }
        ) {
            initial
        } else {
            self.active()
        };
        if let Command::Move { unit, to } = command
            && let Some(index) = ids.iter().position(|&id| id == unit)
        {
            self.field_step(grid, &mut effects, unit, before[index], to, &mut reaction);
        }
        self.area_intent = self.intent_for(command);
        self.resolve_hazards(grid, &mut effects);
        self.area_intent = None;
        // A reaction may remove the creature the moment it enters view.
        self.observe_search(grid);
        // New arrivals from a chain reaction join the tail of this queue.
        // Each reaction spends a charge, so the queue is finite.
        let mut cursor = 0;
        while let Some(event) = effects.events.get(cursor).copied() {
            cursor += 1;
            if let Event::Bleeding { unit } = event {
                self.help_fallen_partner(grid, &mut effects, unit);
            }
            let Event::Moved { unit, to } = event else {
                continue;
            };
            if self
                .unit(unit)
                .is_none_or(|u| u.pos != to || u.down.is_some())
            {
                continue;
            }
            if let Some(i) = ids.iter().position(|&id| id == unit)
                && let Some(mover) = self.unit(unit)
            {
                before[i] = mover.pos;
            }
            self.scout(grid, initial);
            // A creature shot on the way in was still seen.
            self.record_sightings(grid);
            // Resolve each watcher against the terrain left by the previous shot.
            // Defer advancing a killed mover's turn until damage has settled.
            let mut watchers: Vec<_> = self
                .units()
                .filter(|u| u.watching())
                .map(|u| (std::cmp::Reverse(u.initiative()), u.id()))
                .collect();
            watchers.sort_unstable();
            for (_, id) in watchers {
                let Some(mover) = self.unit(unit) else { break };
                if self.outcome().is_some() {
                    break;
                }
                let Some(watcher) = self.unit(id) else {
                    continue;
                };
                let Some(preview) = crate::ranged::reaction(grid, watcher, mover) else {
                    continue;
                };
                let roll = reaction(self, grid, watcher, mover, Reaction::Shot(preview));
                let impact_cell = crate::ranged::target_cell(grid, watcher, mover);
                let victim = mover.clone();
                let remaining = watcher.reactions.saturating_sub(1);
                self.set_watch(id, remaining);
                effects.events.push(Event::Reaction {
                    unit: id,
                    target: unit,
                    at: impact_cell,
                    chance: preview.chance,
                });
                self.resolve_shot(grid, &mut effects, id, &victim, roll, None)?;
                self.resolve_hazards(grid, &mut effects);
            }
        }
        if self.outcome().is_none() {
            if let Some(id) = self.active()
                && self.is_knocked_down(id)
            {
                self.skip_active_turn(grid, &mut effects);
            } else if actor != self.active() {
                self.advance_turn(grid, &mut effects);
            } else if let Some(id) = self.active() {
                // A drop or a reaction can put the acting unit on the ground.
                self.stand_if_ready(id, &mut effects);
            }
        }
        self.rouse(&effects.events, calm);
        let arrived = match command {
            Command::Move { unit, .. }
            | Command::PullCivilian { unit, .. }
            | Command::Interact { unit, .. }
            | Command::Climb { unit, .. }
            | Command::Leap { unit, .. }
            | Command::Talent {
                unit,
                knack:
                    Knack::Sidestep
                    | Knack::Slipstream
                    | Knack::FollowThrough
                    | Knack::FiremansLift
                    | Knack::Leapfrog
                    | Knack::FurnitureMover
                    | Knack::Matador,
                ..
            }
            | Command::Drop { unit, .. } => [Some(unit), None],
            Command::Swap { unit, target } => [Some(unit), Some(target)],
            _ => [None, None],
        };
        for unit in arrived.into_iter().flatten() {
            let Some(actor) = self
                .unit(unit)
                .filter(|u| u.side() == Side::Squad && u.down.is_none())
            else {
                continue;
            };
            let at = actor.pos();
            self.objective.visit(unit, at);
            if let Some(search) = &mut self.objective.search {
                search.visit(grid, at);
            }
            self.visit_ward(at);
            self.visit_clock(at);
            self.visit_lift(grid, at);
            self.visit_reception(at);
        }
        let finished = initial.filter(|_| command == Command::EndTurn);
        self.advance_raid(grid, finished, &mut effects);
        self.free_the_held(grid, &mut effects);
        self.land_drones();
        self.end_lasting();
        self.settle_goods(grid, initial, ferrymen, &mut effects);
        // A unit dying is violence to anyone who sees where it fell (ADR 0025).
        for (id, pos) in ids.into_iter().zip(before) {
            if self.unit(id).is_none()
                && self.safe_agent(id).is_none()
                && !self.walked_out.contains(&id)
                && !self.trial().is_some_and(|w| w.escaped().contains(&id))
            {
                effects.acts.push(Act {
                    at: pos,
                    noise: Noise::Quiet,
                    seen: vec![pos],
                });
            }
        }
        self.alarm(grid, &mut effects);
        self.notice_horrors(grid);
        self.tram_casualties();
        self.observe(grid);
        self.scout(grid, initial);
        self.observe_organ(grid);
        self.record_sightings(grid);
        self.credit_streetcraft(grid, &effects, &start, command != Command::EndTurn);
        if self.lineup.is_some_and(|l| l.tracks_talents()) {
            self.credit_civic(grid, &effects, command);
            self.credit_field_skills(grid, &effects, command);
            self.credit_uncanny(grid, &effects, command);
            self.credit_pairs(grid, &effects, command, initial);
        }
        Ok(effects)
    }

    fn apply_command(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        command: Command,
        roll: AttackRoll,
    ) -> Result<(), BattleError> {
        if let Some((unit, target, mode)) = command.aimed_at()
            && let Some(copy) = self.stand_in(target)
        {
            return self.strike_stand_in(grid, effects, unit, copy, mode);
        }
        match command {
            Command::Passage { unit, order } => self.tap_order(unit, order),
            Command::Trial { unit, order } => self.trial_order(grid, unit, order),
            Command::FileTrial(_) => Err(BattleError::Unavailable),
            Command::CarryAgent { unit, target } => self.carry_agent(grid, unit, target),
            Command::SetDownAgent { unit, to } => self.lower_agent(grid, unit, to),
            Command::Extract { unit } => self.extract(grid, effects, unit),
            Command::Secure { unit } => self.close_operation(unit, true),
            Command::Abandon { unit } => self.close_operation(unit, false),
            Command::Shove { unit, at } => {
                self.shove(grid, effects, unit, (at, None), roll == AttackRoll::Hit)
            }
            Command::Judo { unit, at, to } => {
                self.judo(grid, effects, unit, (at, to), roll == AttackRoll::Hit)
            }
            Command::Drop { unit, to } => self.drop_from(grid, effects, unit, to),
            Command::BreakRail { unit, deck, to } => self.break_rail(grid, effects, unit, deck, to),
            Command::ShootRail { unit, deck, to } => {
                self.terrain_actor(unit, 0)?;
                if grid.rail_hp(deck, to) == 0 {
                    return Err(BattleError::Unavailable);
                }
                let (from, damage) =
                    self.fire(grid, effects, unit, deck, Some(ShotMode::Standard), None)?;
                if roll == AttackRoll::Hit {
                    effects.part_damage(deck, Some(from), grid.strike_rail(deck, to, damage));
                    effects.events.push(Event::Rail { at: deck });
                } else {
                    effects.events.push(Event::TerrainMiss { unit, at: deck });
                }
                Ok(())
            }
            Command::Interact { unit, at } => self.interact(grid, effects, unit, at),
            Command::Move { unit, to } => {
                self.require_up(unit)?;
                let knelt = self.unit(unit).is_some_and(Unit::kneeling);
                let from = self.unit(unit).map(Unit::pos);
                self.move_unit(grid, unit, to, 0)?;
                let to = if self.unit(unit).is_some_and(|u| u.side == Side::Squad)
                    && let Some(exit) = self.folded_exit(grid, to)
                {
                    if grid.walk_door(exit) {
                        grid.change_door(exit);
                    }
                    if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == unit) {
                        u.pos = exit;
                    }
                    self.follow_passengers(unit, exit);
                    exit
                } else {
                    to
                };
                if let Some(at) =
                    from.filter(|&p| grid.device(p) == Some(crate::grid::Device::Door))
                {
                    effects.left_door = Some((unit, at));
                }
                if knelt {
                    effects.events.push(Event::Rose { unit });
                }
                effects.events.push(Event::Moved { unit, to });
                self.step_onto_surface(grid, effects, unit);
                Ok(())
            }
            Command::Attack { unit, target } => self
                .require_up(unit)
                .and_then(|()| self.attack(grid, effects, unit, target, roll == AttackRoll::Hit)),
            Command::Subdue { unit, target } => {
                self.subdue(grid, effects, unit, target, roll == AttackRoll::Hit)
            }
            Command::Restrain { unit, target } => self.restrain(grid, effects, unit, target),
            Command::SubdueCivilian { unit, civilian } => {
                self.subdue_civilian(grid, effects, unit, civilian, roll == AttackRoll::Hit)
            }
            Command::RestrainCivilian { unit, civilian } => {
                self.restrain_civilian(grid, effects, unit, civilian)
            }
            Command::Shoot { unit, target }
            | Command::QuickShot { unit, target }
            | Command::AimedShot { unit, target }
            | Command::SidearmShot { unit, target }
            | Command::LegacyShoot { unit, target } => {
                self.require_up(unit)?;
                self.require_active(unit)?;
                let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
                let victim = self.unit(target).ok_or(BattleError::UnknownUnit)?.clone();
                if !actor.side.hostile_to(victim.side) {
                    return Err(BattleError::FriendlyFire);
                }
                let mode = command
                    .unit_shot()
                    .map_or(ShotMode::Standard, |(_, _, mode)| mode);
                // Nothing to add to someone already tied up.
                if victim.down == Some(crate::soldiers::Down::Restrained)
                    && self
                        .unit(unit)
                        .and_then(|u| u.gun(mode))
                        .is_some_and(|g| g.sedative)
                {
                    return Err(BattleError::Unavailable);
                }
                self.resolve_shot(grid, effects, unit, &victim, roll, Some(mode))
            }
            Command::Throw { unit, at } => self.throw(grid, effects, unit, at),
            Command::PlaceCharge { unit, at } => {
                self.place(grid, effects, unit, at, Belt::BreachingCharge)
            }
            Command::PlaceShaped { unit, at } => {
                self.place(grid, effects, unit, at, Belt::ShapedCharge)
            }
            Command::Gag { unit, civilian } => self.gag(grid, effects, unit, civilian),
            Command::Fly { unit, to } => self.fly(grid, effects, unit, to),
            Command::ShootDrone { unit, owner } => {
                self.shoot_drone(grid, effects, unit, owner, roll)
            }
            Command::Chalk { unit, at } => self.mark_doorway(grid, effects, unit, at),
            Command::Stun { unit } => self.stun(grid, effects, unit),
            Command::Seal { unit, at } => self.seal(grid, effects, unit, at),
            Command::Project { unit, at } => self.project(grid, effects, unit, at),
            Command::PlayLitany { unit } => self.play_litany(effects, unit),
            Command::PlaceHomeCharge { unit, at } => {
                self.place(grid, effects, unit, at, Belt::HomeCharge)
            }
            Command::Cut { unit, at } => self.cut(grid, effects, unit, at),
            Command::Leap { unit, to } => self.leap(grid, effects, unit, to),
            Command::TurnKey { unit, at, flow } => self.turn_key(grid, effects, unit, at, flow),
            Command::PlaceKeystone { unit, at, storey } => {
                self.place_keystone(grid, effects, unit, at, storey)
            }
            Command::Stim { unit, target } => self.stim(grid, effects, unit, target),
            Command::Take { unit, at, item } => self.take(grid, effects, unit, at, item),
            Command::Heal { unit, target } => self.heal(grid, effects, unit, target),
            Command::HealCivilian { unit, civilian } => {
                self.heal_civilian(grid, effects, unit, civilian)
            }
            Command::Toss { unit, at, item } => self.toss(grid, effects, unit, at, item),
            Command::Hail { unit } => self.hail(effects, unit),
            Command::Reload { unit } => self.reload(effects, unit),
            Command::Dose { unit } => self.dose(effects, unit),
            Command::LiftGoods { unit } => self.lift_goods(grid, effects, unit),
            Command::LowerGoods { unit } => self.lower_goods(effects, unit),
            Command::Kneel { unit } => self.kneel(effects, unit),
            Command::Stand { unit } => self.rise(effects, unit),
            Command::Watch { unit } => {
                self.require_up(unit)?;
                self.require_active(unit)?;
                let actor = self.unit(unit).ok_or(BattleError::UnknownUnit)?;
                let weapon = actor.weapon().ok_or(BattleError::Unavailable)?;
                if actor.gun(ShotMode::Standard).is_none() {
                    return Err(BattleError::EmptyCell);
                }
                let capacity = actor.guard_capacity();
                let ap = self
                    .ap_of(unit)
                    .spend(ShotMode::Standard.ap_units(weapon))
                    .ok_or(BattleError::NotEnoughAp)?;
                self.set_ap(unit, ap);
                self.set_watch(unit, capacity);
                effects.events.push(Event::Watching { unit });
                self.end_turn(grid, effects);
                Ok(())
            }
            Command::ShootPart { unit, at } | Command::TerrainShot { unit, at } => {
                self.require_up(unit)?;
                self.require_active(unit)?;
                if !grid.in_bounds(at) {
                    return Err(BattleError::OffMap);
                }
                if !grid.targetable(at) {
                    return Err(BattleError::NotTargetable);
                }
                let (from, damage) =
                    self.fire(grid, effects, unit, at, Some(ShotMode::Standard), None)?;
                if roll == AttackRoll::Hit && self.carries_current(unit, None) {
                    Self::discharge(grid, effects, &[at]);
                }
                if roll == AttackRoll::Hit || matches!(command, Command::ShootPart { .. }) {
                    self.impact(grid, effects, from, at, damage, PartHit::Direct);
                } else {
                    effects.events.push(Event::TerrainMiss { unit, at });
                }
                Ok(())
            }
            Command::AttackPart { unit, at } => {
                self.require_up(unit)?;
                self.attack_part_recording(grid, effects, unit, at)
            }
            Command::Delay { unit } => self.delay(grid, effects, unit),
            Command::Talent {
                unit,
                knack,
                at,
                choice,
            } => {
                self.require_active(unit)?;
                self.require_up(unit)?;
                if !grid.in_bounds(at) {
                    return Err(BattleError::OffMap);
                }
                if knack.shared() {
                    return self.pair_order(grid, effects, unit, knack, at, choice);
                }
                if !self.trained(unit, knack) {
                    return Err(BattleError::Untrained);
                }
                match knack {
                    Knack::Plumber
                    | Knack::LiveWire
                    | Knack::Doorman
                    | Knack::FurnitureMover
                    | Knack::Locksmith
                    | Knack::Improviser
                    | Knack::FamiliarFace
                    | Knack::TrafficWarden
                    | Knack::SteadyVoice => {
                        self.civic_order(grid, effects, unit, knack, at, choice)
                    }
                    Knack::Matador if choice == 0 => self.matador(grid, effects, unit, at),
                    _ => self.field_order(grid, effects, unit, knack, at, choice),
                }
            }
            Command::DelayAfter { unit, after } => self.delay_after(grid, effects, unit, after),
            Command::Swap { unit, target } => self.swap(grid, effects, unit, target),
            Command::Climb { unit, to } => self.climb(grid, effects, unit, to),
            Command::Swoop { unit, to } => self.swoop(grid, effects, unit, to),
            Command::Shelter { unit, civilian } => self.shelter(grid, effects, unit, civilian),
            Command::LeadPress { unit, civilian } => self.lead_press(grid, effects, unit, civilian),
            Command::Turn { unit, facing } => self.turn(unit, facing),
            Command::PullCivilian { unit, civilian } => self.pull(grid, effects, unit, civilian),
            Command::CarryCivilian { unit, civilian } => {
                if self.unit(unit).is_some_and(|u| u.side == Side::Enemy) {
                    self.take_hold(grid, effects, unit, civilian)
                } else {
                    self.pick_up(grid, unit, civilian)
                }
            }
            Command::SetDownCivilian { unit, to } => self.set_down(grid, unit, to),
            Command::StabiliseCivilian { unit, civilian } => {
                self.stabilise_civilian(grid, unit, civilian)
            }
            Command::Stabilise { unit, target } => self.stabilise(grid, effects, unit, target),
            Command::Evacuate { unit, civilian } => self.evacuate(grid, effects, unit, civilian),
            Command::Ignite { unit } => self.add_condition(unit, Status::Burning, BURN_TURNS),
            Command::KnockDown { unit } => self.knock_down(grid, effects, unit),
            Command::EndTurn => {
                self.end_turn(grid, effects);
                Ok(())
            }
        }
    }

    /// What the surface under a unit does to it (ADR 0010): fire sets it burning, and
    /// electrified water knocks it down. Applied when it steps onto the cell and when
    /// its turn starts there.
    fn surface_status(grid: &TileGrid, pos: GridPos) -> Option<Status> {
        match grid.surface(pos) {
            Some(Surface::Fire { .. } | Surface::BurningOil { .. }) => Some(Status::Burning),
            Some(Surface::ElectrifiedWater { .. }) => Some(Status::KnockedDown),
            Some(Surface::Water | Surface::Oil | Surface::Foam { .. }) | None => None,
        }
    }

    fn step_onto_surface(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects, id: UnitId) {
        match self.unit(id).and_then(|u| u.floor_status(grid)) {
            Some(Status::Burning) => {
                let _ = self.add_condition(id, Status::Burning, BURN_TURNS);
            }
            Some(Status::KnockedDown) => {
                let _ = self.knock_down(grid, effects, id);
            }
            Some(Status::Prone | Status::Kneeling | Status::Dazzled | Status::Tonic) | None => {}
        }
    }

    fn attack_part(
        &mut self,
        grid: &mut TileGrid,
        id: UnitId,
        at: GridPos,
    ) -> Result<Damage, BattleError> {
        self.require_active(id)?;
        if !grid.in_bounds(at) {
            return Err(BattleError::OffMap);
        }
        let down = self.unit(id).is_some_and(|u| u.digs_down(grid, at));
        let from = self
            .unit(id)
            .and_then(|u| u.cells().find(|&p| down || in_melee_reach(grid, p, at)))
            .ok_or(BattleError::OutOfRange)?;
        if !grid.targetable(at) && !down {
            return Err(BattleError::NotTargetable);
        }
        let ap = self
            .ap_of(id)
            .spend(u16::from(ATTACK_AP) * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        face_target(&mut self.units, id, from, at);
        if down {
            // It lands on its back with nothing left to get up with.
            self.set_ap(id, Ap::empty());
        }
        let damage = self.unit(id).map_or(ATTACK_DAMAGE, Unit::part_damage);
        Ok(grid.damage_chain(at, damage))
    }

    /// `attack_part`, recording the damage and the noise it made.
    fn attack_part_recording(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        let by = self.unit(id).map(Unit::pos);
        let pipe = Self::worth_breaking(grid, at) && self.wrecking(id);
        let digging = self.unit(id).is_some_and(|u| u.kind == UnitKind::Borer);
        let damage = self.attack_part(grid, id, at)?;
        if digging {
            let through = damage
                .outcomes
                .first()
                .is_some_and(|(_, o)| matches!(o, DamageOutcome::Destroyed { .. }));
            effects.events.push(Event::Dug { at, through });
        }
        if pipe {
            effects.events.push(Event::Sabotage {
                unit: id,
                at,
                burst: !Self::worth_breaking(grid, at),
            });
        }
        effects.record(self.round_number, by, damage);
        Ok(())
    }

    /// Show the crowd the violence and noise recorded so far (ADR 0025), once.
    fn alarm(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        self.ring(effects);
        effects.acts_rung = 0;
        let acts = std::mem::take(&mut effects.acts);
        self.hear(&acts);
        self.crowd.alarm(grid, &acts);
    }

    pub(crate) fn notice_horrors(&mut self, grid: &TileGrid) {
        self.observe_search(grid);
        let horrors: Vec<GridPos> = self
            .units
            .iter()
            .filter(|(u, _)| u.kind.is_horror())
            .flat_map(|(u, _)| u.cells())
            .collect();
        self.crowd.notice(grid, &horrors, &self.jammers());
        self.remember_witnesses(grid);
        self.notice_responders(grid, &horrors);
    }

    fn interact(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.operate_for(grid, effects, id, at)
    }
    fn operate_for(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        at: GridPos,
    ) -> Result<(), BattleError> {
        use crate::grid::Fixture;
        self.require_up(id)?;
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        if actor.side() != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let from = actor.pos();
        let diagonal = from.x != at.x && from.y != at.y;
        if from.z != at.z
            || (grid.uses_legacy_terrain() && diagonal)
            || (from != at && !in_melee_reach(grid, from, at))
        {
            return Err(BattleError::OutOfRange);
        }
        let fixture = grid.fixture(at).ok_or(BattleError::Unavailable)?;
        let ap = self
            .ap_of(id)
            .spend(self.interaction_cost(id, fixture))
            .ok_or(BattleError::NotEnoughAp)?;
        match fixture {
            Fixture::Door | Fixture::Console { .. } => {
                let door = if let Fixture::Console { door } = fixture {
                    door
                } else {
                    at
                };
                if !grid.open_door(door) {
                    return Err(BattleError::Unavailable);
                }
            }
            Fixture::Device(d) => {
                let swimmers = self.swimmers(grid, d);
                let credit = self.control_deed(grid, id, at, d);
                self.operate(grid, effects, at, d)?;
                self.credit_stranded(grid, id, swimmers);
                self.credit_control(grid, id, at, credit);
            }
            Fixture::Vent => grid.vent(at),
            Fixture::Lift => {
                let to = GridPos { z: at.z ^ 1, ..at };
                if grid.fixture(to) != Some(Fixture::Lift) {
                    return Err(BattleError::Unavailable);
                }
                if (from != at && self.occupied(at)) || self.occupied(to) {
                    return Err(BattleError::Occupied);
                }
                let (actor, _) = self
                    .units
                    .iter_mut()
                    .find(|(actor, _)| actor.id == id)
                    .ok_or(BattleError::UnknownUnit)?;
                actor.pos = to;
                self.follow_passengers(id, to);
                effects.events.push(Event::Moved { unit: id, to });
            }
        }
        self.set_ap(id, ap);
        effects.events.push(Event::Operated { unit: id, fixture });
        if fixture == Fixture::Lift {
            self.step_onto_surface(grid, effects, id);
        }
        Ok(())
    }

    fn evacuate(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        civilian: CivilianId,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        let unit = self.unit(id).ok_or(BattleError::UnknownUnit)?.clone();
        if unit.side != Side::Squad {
            return Err(BattleError::NotSquad);
        }
        let target = self
            .crowd
            .get(civilian)
            .ok_or(BattleError::UnknownCivilian)?;
        let target_pos = target.pos();
        let panicked = target.movement() == crate::civilians::Movement::Fleeing;
        if !self.in_order_reach(grid, unit.pos, target_pos) {
            return Err(BattleError::OutOfRange);
        }
        let ap = self
            .ap_of(id)
            .spend(u16::from(EVACUATE_AP) * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.crowd.order_evacuation(civilian).map_err(|e| match e {
            EvacuateError::NotPresent => BattleError::UnknownCivilian,
            EvacuateError::AlreadyEvacuating => BattleError::AlreadyEvacuating,
            EvacuateError::Down => BattleError::Unavailable,
            EvacuateError::Press => BattleError::Press,
        })?;
        self.set_ap(id, ap);
        // Only the primary recipient of an accepted order has a known guide.
        // This also applies to an experienced Usher with no further deed credit.
        if self.lineup.is_some()
            && self.objective.task() == crate::objectives::Task::Rescue
            && civilian == crate::objectives::STAFF
        {
            self.staff_guide = Some(id);
        }
        let group = self.usher_group(grid, id, civilian);
        self.guide(id, civilian, panicked);
        for &other in &group {
            let frightened = self
                .crowd
                .get(other)
                .is_some_and(|c| c.movement() == crate::civilians::Movement::Fleeing);
            if self.crowd.order_evacuation(other).is_ok() {
                self.guide(id, other, frightened);
            }
        }
        if let Some((agent, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
            && agent.deeds.is_some()
            && !agent.has_knack(Knack::Usher)
        {
            agent.evacuation_orders.push(civilian);
        }
        let told: Vec<_> = group.into_iter().chain([civilian]).collect();
        self.orders_given(&told, effects);
        // The order faces the civilian (ADR 0019), once it is accepted.
        face_target(&mut self.units, id, unit.pos, target_pos);
        Ok(())
    }

    /// Visiting crews help once the Bureau has started moving the public out.
    fn orders_given(&mut self, told: &[CivilianId], effects: &mut ActionEffects) {
        if told.iter().all(|c| crate::factions::CREW.contains(c)) {
            return;
        }
        if let Some(team) = &mut self.team {
            let before = *team;
            team.acknowledge_order();
            if *team != before {
                effects.events.push(Event::Visitors(*team));
            }
        }
        self.request_support(effects);
    }

    /// What the map did to units and civilians during a command, after it. Runs after every
    /// accepted command.
    ///
    /// - Explosions (ADR 0026): every unit in a blast's area takes its unit damage, on
    ///   either side, including civilians. The blast is heard.
    /// - Every Silt or Bulwark touching electrified water dies (ADR 0020), whether the Silt stepped in, a
    ///   conduit was cut, or the environment phase spread the charge.
    ///
    /// If the active unit dies, the next unit's turn starts, as after any other ended turn.
    fn resolve_hazards(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        let mut primary = self.area_intent.is_some();
        loop {
            self.broken_mounts(grid, effects);
            while let Some(blast) = effects.blasts.get(effects.blasts_resolved).cloned() {
                effects.blasts_resolved += 1;
                let victims: Vec<_> = self
                    .units()
                    .filter(|u| u.cells().any(|p| blast.area.contains(&p)))
                    .map(Unit::id)
                    .collect();
                // A carrier and their passenger share a cell. Resolve each body once.
                for id in victims {
                    let damage = self.soak(id, blast.profile.unit_damage, effects);
                    self.hurt_unit(effects, id, damage);
                }
                self.crowd
                    .injure(&blast.area, blast.source, blast.profile.unit_damage);
                if primary {
                    self.mark_area_harm(grid, Some(&blast.area));
                    primary = false;
                }
                effects.acts.push(Act {
                    at: blast.source,
                    noise: Noise::Explosion,
                    seen: Vec::new(),
                });
                self.knockback(grid, effects, &blast);
                self.broken_mounts(grid, effects);
            }
            if primary {
                let before = self.civilian_health();
                self.bring_down(grid, effects);
                self.mark_fallen_harm(grid, &before);
                primary = false;
            } else {
                self.bring_down(grid, effects);
            }
            // A surge or a hydrant can light gas with no damage of its own to report.
            if grid.sparked() {
                let mut flash = Damage::default();
                grid.settle(&mut flash);
                effects.record(self.round_number, None, flash);
            }
            if effects.blasts_resolved == effects.blasts.len() {
                break;
            }
        }
        // Rehydrate on contact, including flooding during another unit's action.
        for (unit, _) in &mut self.units {
            if unit.dry_turns > 0 && crate::silt::is_water(grid, unit.pos) {
                unit.dry_turns = 0;
            }
        }
        let dead: Vec<_> = self
            .units()
            .filter(|u| {
                matches!(u.kind, UnitKind::Silt | UnitKind::Bulwark)
                    && u.cells().any(|p| crate::silt::is_live(grid, p))
            })
            .map(Unit::id)
            .collect();
        for id in dead {
            self.lethal(id, effects);
        }
        let broken: Vec<_> = self
            .units()
            .filter(|u| u.shell_breaks(grid))
            .map(Unit::id)
            .collect();
        for id in broken {
            self.remove(id, effects);
        }
        let scattered: Vec<_> = self
            .units()
            .filter(|u| u.scatters(grid))
            .map(Unit::id)
            .collect();
        for id in scattered {
            effects.events.push(Event::Scattered {
                unit: id,
                cause: crate::events::Scatter::Fire,
            });
            self.remove(id, effects);
        }
    }

    fn require_active(&self, unit: UnitId) -> Result<(), BattleError> {
        if self.active() == Some(unit) {
            Ok(())
        } else {
            Err(BattleError::NotActive)
        }
    }

    /// Face `facing`, at `TURN_AP` (ADR 0019). A refused turn changes nothing.
    fn turn(&mut self, id: UnitId, facing: crate::fog::Facing) -> Result<(), BattleError> {
        self.require_active(id)?;
        self.require_up(id)?;
        let ap = self
            .ap_of(id)
            .spend(TURN_UNITS)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.facing = facing;
        }
        Ok(())
    }

    fn move_unit(
        &mut self,
        grid: &mut TileGrid,
        id: UnitId,
        to: GridPos,
        extra: u16,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        if !grid.in_bounds(to) {
            return Err(BattleError::OffMap);
        }
        let mover = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        // Birds only `Swoop`.
        if mover.flies() {
            return Err(BattleError::Unavailable);
        }
        let from = mover.pos;
        if !is_step(from, to) {
            return Err(BattleError::NotAdjacent);
        }
        // ADR 0011: a diagonal step may not pass between two walls (shared with `path`).
        if crate::path::corner_blocked(grid, from, to) {
            return Err(BattleError::Blocked);
        }
        let cost = if self
            .unit(id)
            .is_some_and(|u| u.footprint == Footprint::Square)
        {
            self.square_step(grid, id, from, to)?
        } else {
            if self.occupied(to) {
                return Err(BattleError::Occupied);
            }
            // ADR 0007: one walkability rule for movement, shared with pathfinding.
            if !crate::path::is_standable(grid, to) && !grid.walk_door(to) {
                return Err(BattleError::Blocked);
            }
            if !self.amphibious_silt
                && self.unit(id).is_some_and(|u| u.kind == UnitKind::Silt)
                && !crate::silt::is_water(grid, to)
            {
                return Err(BattleError::NeedsWater);
            }
            // ADR 0007: rubble costs double, by the same cost rule as pathfinding.
            self.movement_cost(grid, id, from, to)
                .ok_or(BattleError::Blocked)?
        } + extra
            + self.rise_units(id);
        let ap = self.ap_of(id).spend(cost).ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        if grid.walk_door(to) {
            grid.change_door(to);
        }
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.pos = to;
            u.haymaker = None;
            u.clear_kneel();
            // A unit faces the way it moved (ADR 0019): the step's direction, when it is one
            // of the eight. A stair step between levels leaves the facing as it was.
            if let Some(dir) = facing_of_step(from, to) {
                u.facing = dir;
            }
        }
        self.follow_passengers(id, to);
        self.advance_patrol(id, to);
        Ok(())
    }

    fn attack(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        target: UnitId,
        hits: bool,
    ) -> Result<(), BattleError> {
        self.require_active(id)?;
        let attacker = self.unit(id).ok_or(BattleError::UnknownUnit)?.clone();
        let victim = self.unit(target).ok_or(BattleError::UnknownUnit)?.clone();
        if !attacker.side.hostile_to(victim.side) {
            return Err(BattleError::FriendlyFire);
        }
        if attacker.unarmed() && victim.down == Some(crate::soldiers::Down::Restrained) {
            return Err(BattleError::Unavailable);
        }
        let (from, at) = attacker
            .contact(grid, &victim)
            .ok_or(BattleError::OutOfRange)?;
        if attacker.haymaker.is_some_and(|cell| !victim.occupies(cell)) {
            return Err(BattleError::OutOfRange);
        }
        let ap = self
            .ap_of(id)
            .spend(u16::from(ATTACK_AP) * UNITS_PER_AP)
            .ok_or(BattleError::NotEnoughAp)?;
        self.set_ap(id, ap);
        face_target(&mut self.units, id, from, at);
        // The cloned attacker retains the charge for this hit only.
        if attacker.haymaker.is_some() {
            self.set_haymaker(id, None);
        }
        // Melee is quiet, but seen, hit or miss (ADR 0025).
        effects.acts.push(Act {
            at,
            noise: Noise::Quiet,
            seen: vec![from, at],
        });
        // A miss spends the AP and deals nothing (ADR 0019): the roll is made by the caller.
        if !hits {
            if attacker.side == Side::Enemy && victim.side == Side::Squad && victim.down.is_none() {
                self.react(target);
                self.practise(target, Knack::Sidestep);
                if attacker.kind.is_horror()
                    && self.lineup.is_some_and(|l| l.tracks_uncanny_deeds())
                {
                    self.practise(target, Knack::Matador);
                }
                if victim.has_knack(Knack::Sidestep) {
                    self.field_skills.dodge.insert(target);
                }
            }
            effects.events.push(Event::Missed {
                attacker: id,
                target,
            });
            return Ok(());
        }
        if attacker.side == Side::Squad
            && victim.side == Side::Enemy
            && victim.down.is_none()
            && !victim.faces(at, from)
        {
            self.practise(id, Knack::Opportunist);
        }
        self.melee_hit(grid, effects, &attacker, &victim, from);
        Ok(())
    }

    fn melee_hit(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        attacker: &Unit,
        victim: &Unit,
        from: GridPos,
    ) {
        let id = attacker.id;
        let target = victim.id;
        if attacker.unarmed() && victim.down.is_some() {
            self.knock_out(target, effects);
            return;
        }
        let impact = victim.impact_damage(from, self.blow_damage(attacker));
        if impact > 0 && attacker.side == Side::Squad && victim.hp > 0 {
            self.assist(id, target);
            if victim.side == Side::Enemy && attacker.has_blade() {
                self.practise(id, Knack::Knifework);
            }
        }
        let damage = if attacker.finds_gaps() {
            impact
        } else {
            self.soak(target, impact, effects)
        };
        let remaining = victim.hp.saturating_sub(damage);
        effects.events.push(Event::Hit {
            attacker: id,
            target,
            damage: victim.hp - remaining,
        });
        if remaining == 0 && attacker.unarmed() {
            self.knock_out(target, effects);
        } else if remaining == 0 {
            self.lethal(target, effects);
        } else if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            u.hp = remaining;
            // Armour stops the bruise, not the shove.
            if attacker.kind == UnitKind::Vatborn && impact > 0 {
                let tiles = self.punch_distance(attacker, victim);
                if tiles > 0 {
                    self.fling(grid, effects, from, target, tiles);
                }
            }
        }
    }

    /// Project an adjacent Vatborn hit without spending AP or drawing a roll.
    /// Like blast_motion, the view must filter the result through squad sight.
    pub fn vatborn_impact(
        &self,
        grid: &TileGrid,
        attacker: UnitId,
        target: UnitId,
    ) -> Option<Vec<Event>> {
        let a = self.unit(attacker)?;
        let victim = self.unit(target)?;
        if self.impact_rules == ImpactRules::Original
            || a.kind != UnitKind::Vatborn
            || a.haymaker.is_some_and(|cell| !victim.occupies(cell))
            || !a.side.hostile_to(victim.side)
            || a.down.is_some()
            || victim.down.is_some()
        {
            return None;
        }
        let (from, _) = a.contact(grid, victim)?;
        let mut projected = self.clone();
        let mut board = grid.clone();
        let mut effects = ActionEffects::default();
        projected.melee_hit(&mut board, &mut effects, a, victim, from);
        projected.resolve_hazards(&mut board, &mut effects);
        Some(effects.events)
    }

    fn set_watch(&mut self, id: UnitId, reactions: u8) {
        if let Some((unit, _)) = self.units.iter_mut().find(|(unit, _)| unit.id == id) {
            unit.reactions = reactions;
        }
    }

    fn resolve_shot(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        victim: &Unit,
        roll: AttackRoll,
        mode: Option<ShotMode>,
    ) -> Result<(), BattleError> {
        let target = victim.id;
        let at = crate::ranged::target_cell(
            grid,
            self.unit(id).ok_or(BattleError::UnknownUnit)?,
            victim,
        );
        let (from, damage) = self.fire(grid, effects, id, at, mode, Some(victim))?;
        if roll != AttackRoll::Hit {
            effects.events.push(Event::Missed {
                attacker: id,
                target,
            });
        }
        let gun = self.unit(id).and_then(|u| u.gun(mode.unwrap_or_default()));
        if gun.is_some_and(|g| g.sedative) {
            if roll == AttackRoll::Hit {
                self.dart(effects, id, victim);
            }
            return Ok(());
        }
        use crate::ranged::Stray;
        if self.carries_current(id, mode) {
            let struck = self.earths(roll, victim);
            Self::discharge(grid, effects, &struck);
        }
        match roll {
            AttackRoll::Hit => {
                let push = self
                    .unit(id)
                    .and_then(|u| u.gun(mode.unwrap_or_default()))
                    .map_or(0, |gun| gun.push_at(crate::ranged::distance(from, at)));
                self.hit_unit(effects, id, victim, damage, Contact::Direct(mode));
                self.drive_back(grid, effects, from, target, push);
            }
            AttackRoll::Miss { cover: Some(at) } => {
                self.impact(grid, effects, from, at, damage, PartHit::Cover)
            }
            AttackRoll::Stray(Stray::Part(at)) => {
                self.impact(grid, effects, from, at, damage, PartHit::Stray)
            }
            AttackRoll::Stray(Stray::Civilian(at)) => {
                self.crowd.injure(&[at], from, damage);
                effects.events.push(Event::StrayCivilian { at });
            }
            AttackRoll::Stray(Stray::Combatant(_, other)) => {
                if let Some(other) = self.unit(other).cloned() {
                    self.hit_unit(effects, id, &other, damage, Contact::Stray);
                }
            }
            AttackRoll::Miss { cover: None } | AttackRoll::Stray(Stray::Lost) => {}
        }
        Ok(())
    }

    /// Whether a shot from `id` came from a cell carbine. Its last shot counts too.
    fn carries_current(&self, id: UnitId, mode: Option<ShotMode>) -> bool {
        let gun = self.unit(id).and_then(Unit::weapon);
        mode != Some(ShotMode::Sidearm) && gun.is_some_and(|w| w.electric)
    }

    fn discharge(grid: &mut TileGrid, effects: &mut ActionEffects, struck: &[GridPos]) {
        let pools = struck.iter().map(|&p| (p, grid.discharge(p)));
        if let Some((at, cells)) = pools.max_by_key(|&(_, cells)| cells)
            && cells > 0
        {
            effects.events.push(Event::WaterLive { at, cells });
        }
    }

    /// The cells that whatever this shot strikes stands on. Current from a cell carbine
    /// reaches the water there.
    fn earths(&self, roll: AttackRoll, victim: &Unit) -> Vec<GridPos> {
        use crate::ranged::Stray;
        match roll {
            AttackRoll::Hit => victim.cells().collect(),
            AttackRoll::Stray(Stray::Combatant(at, other)) => self
                .unit(other)
                .map_or_else(|| vec![at], |u| u.cells().collect()),
            AttackRoll::Miss { cover: Some(at) }
            | AttackRoll::Stray(Stray::Part(at) | Stray::Civilian(at)) => vec![at],
            AttackRoll::Miss { cover: None } | AttackRoll::Stray(Stray::Lost) => Vec::new(),
        }
    }

    /// The water that a hit on whatever stands on `cells` would make live, for a forecast.
    /// Empty unless the gun that `mode` fires runs on a cell.
    pub fn live_water(
        &self,
        grid: &TileGrid,
        shooter: UnitId,
        mode: ShotMode,
        cells: impl IntoIterator<Item = GridPos>,
    ) -> Vec<GridPos> {
        let gun = self.unit(shooter).and_then(|u| u.gun(mode));
        if !gun.is_some_and(|g| g.electric) {
            return Vec::new();
        }
        let mut pool: Vec<_> = cells.into_iter().flat_map(|p| grid.pool_at(p)).collect();
        pool.sort_unstable();
        pool.dedup();
        pool
    }

    /// Watch has already paid the standard cost when the turn ended.
    fn fire(
        &mut self,
        grid: &TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
        to: GridPos,
        mode: Option<ShotMode>,
        victim: Option<&Unit>,
    ) -> Result<(GridPos, u16), BattleError> {
        let actor = self.unit(id).ok_or(BattleError::UnknownUnit)?;
        let from = actor.pos;
        // A teammate's eyes help with a chosen shot, never with a reaction.
        let weapon = match (mode, victim) {
            (Some(mode), Some(victim)) => crate::ranged::aim_at(grid, self, actor, victim, mode),
            _ => crate::ranged::sight_with(grid, actor, to, mode.unwrap_or_default()),
        }
        .map_err(|_| BattleError::OutOfRange)?;
        if let Some(mode) = mode {
            let ap = self
                .ap_of(id)
                .spend(mode.cost_for(weapon, actor))
                .ok_or(BattleError::NotEnoughAp)?;
            if mode == ShotMode::Quick
                && actor.quickdraw_ready()
                && let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
            {
                u.quickdraw_used = true;
            }
            self.set_ap(id, ap);
        }
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            if mode == Some(ShotMode::Sidearm) && u.charter_kit {
                u.reserve_shots = u.reserve_shots.saturating_sub(1);
            } else if mode != Some(ShotMode::Sidearm) {
                u.charge = u.charge.map(|shots| shots.saturating_sub(1));
            }
        }
        face_target(&mut self.units, id, from, to);
        effects.acts.push(Act {
            at: from,
            noise: weapon.noise(),
            seen: vec![from, to],
        });
        effects.gunfire = effects.gunfire.max(weapon.scrutiny());
        Ok((from, weapon.damage_at(crate::ranged::distance(from, to))))
    }

    fn impact(
        &self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        from: GridPos,
        at: GridPos,
        amount: u16,
        cause: PartHit,
    ) {
        let Some(part) = grid.get(at) else { return };
        let kind = part.kind;
        let damage = part.hp.min(amount);
        let chain = grid.damage_chain(at, amount);
        let first = chain.outcomes.first().map(|(_, o)| o);
        let released = match first {
            Some(DamageOutcome::Destroyed { released, .. }) => released.map(|e| e.system),
            _ => None,
        };
        let impact = CoverImpact {
            at,
            kind,
            damage,
            destroyed: matches!(first, Some(DamageOutcome::Destroyed { .. })),
            released,
        };
        effects.events.push(match cause {
            PartHit::Cover => Event::HitCover(impact),
            PartHit::Direct => Event::ShotPart(impact),
            PartHit::Stray => Event::StrayPart(impact),
        });
        effects.record(self.round_number, Some(from), chain);
    }

    fn hit_unit(
        &mut self,
        effects: &mut ActionEffects,
        attacker: UnitId,
        victim: &Unit,
        amount: u16,
        contact: Contact,
    ) {
        let target = victim.id;
        let impact = self.unit(attacker).map_or(amount, |actor| match contact {
            Contact::Direct(Some(mode)) => victim.shot_damage(actor, mode, amount),
            _ => victim.impact_damage(actor.pos, amount),
        });
        let damage = victim.hp.min(self.soak(target, impact, effects));
        // A shot that armour stops still landed.
        let landed = impact > 0 && victim.hp > 0;
        let organ_hit = landed
            && matches!(contact, Contact::Direct(Some(mode))
            if self.unit(attacker).is_some_and(|u| u.targets_heat_organ(victim, mode)));
        if victim.side == Side::Enemy
            && landed
            && let Some((shooter, _)) = self
                .units
                .iter_mut()
                .find(|(u, _)| u.id == attacker && u.soldier.is_some())
        {
            shooter.hits = shooter.hits.saturating_add(1);
            if let Contact::Direct(mode) = contact
                && self.lineup.is_some_and(|l| l.tracks_proficiency())
            {
                shooter.practice.record(mode);
                match mode {
                    Some(ShotMode::Aimed)
                        if self.lineup.is_some_and(|l| l.tracks_specialists()) =>
                    {
                        // Give the rarer deed priority if both complete the last slot.
                        if organ_hit {
                            shooter.record_deed(Knack::Anatomist);
                        }
                        shooter.record_deed(Knack::Deadeye);
                    }
                    Some(ShotMode::Quick) => shooter.record_deed(Knack::Quickdraw),
                    None => shooter.record_deed(Knack::Sentinel),
                    _ => {}
                }
            }
        }
        if victim.side == Side::Enemy
            && landed
            && matches!(contact, Contact::Direct(_))
            && self.unit(attacker).is_some_and(Unit::kneeling)
        {
            self.practise(attacker, Knack::Steady);
        }
        if victim.side == Side::Enemy && landed && matches!(contact, Contact::Direct(None)) {
            self.react(attacker);
        }
        if landed && self.unit(attacker).is_some_and(|u| u.side == Side::Squad) {
            self.assist(attacker, target);
        }
        effects.events.push(if matches!(contact, Contact::Stray) {
            Event::StrayUnit {
                at: victim.pos,
                target,
                damage,
                friendly: self
                    .unit(attacker)
                    .is_some_and(|u| !u.side.hostile_to(victim.side)),
            }
        } else {
            Event::Hit {
                attacker,
                target,
                damage,
            }
        });
        if victim.hp == damage {
            let lead = self.unit(attacker).is_some_and(|actor| {
                matches!(contact, Contact::Direct(Some(mode)) if victim.leads_flock(actor, mode))
            });
            if lead {
                effects.events.push(Event::Scattered {
                    unit: target,
                    cause: crate::events::Scatter::Lead,
                });
            }
            self.lethal(target, effects);
        } else if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == target) {
            unit.hp -= damage;
            if organ_hit {
                unit.kind = UnitKind::Stoker(HeatOrgan::Disabled);
            }
        }
    }

    fn delay(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        self.round.delay(id).map_err(|_| BattleError::CannotDelay)?;
        // The next unit in the queue now has its turn, so it receives its AP.
        self.advance_turn(grid, effects);
        Ok(())
    }

    fn end_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        self.note_press_contact(grid);
        self.prepare_haymaker(grid, effects);
        self.finish_activation(grid, effects);
        self.advance_turn(grid, effects);
    }

    // Delaying only suspends a turn. Knockdown actually spends it. Pop the
    // actor before resolving death so the next actor keeps its place.
    fn finish_activation(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        let Some(id) = self.round.finish_turn() else {
            return;
        };
        self.wear_off(id, effects);
        self.end_stand(id, effects);
        self.finish_uncanny_turn(grid, id);
        self.finish_field_steps(id);
        if self.amphibious_silt
            && let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id)
            && unit.kind == UnitKind::Silt
            && !crate::silt::is_water(grid, unit.pos)
        {
            unit.dry_turns += 1;
            effects.events.push(Event::Drying {
                unit: id,
                remaining: crate::silt::DRY_LIMIT.saturating_sub(unit.dry_turns),
            });
            if unit.dry_turns >= crate::silt::DRY_LIMIT {
                self.lethal(id, effects);
            }
        }
    }

    /// Enter the next playable turn after a finish, delay, skip or removal.
    /// A delayed unit resumes its original activation, including its AP budget.
    fn advance_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        while self.outcome().is_none() {
            if self.round.is_over() {
                self.set_off_charges(grid, effects, None);
                if self.outcome().is_some() {
                    return;
                }
                self.start_new_round(grid, effects);
                if self.outcome().is_some() {
                    return;
                }
            }
            let Some(id) = self.active() else { return };
            self.set_watch(id, 0);
            let resume = self.round.has_delayed(id);
            if !resume {
                self.set_off_charges(grid, effects, Some(id));
                if self.outcome().is_some() || self.active() != Some(id) {
                    continue;
                }
                self.expire_marks(id);
                self.drones.remove(&id);
                self.lasting.expire(id);
                if let Some((unit, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
                    unit.quickdraw_used = false;
                }
                self.listen(id);
                match self.unit(id).and_then(|u| u.floor_status(grid)) {
                    Some(Status::Burning) => {
                        let _ = self.add_condition(id, Status::Burning, BURN_TURNS);
                    }
                    Some(Status::KnockedDown) => {
                        let _ = self.record_knockdown(effects, id);
                    }
                    Some(Status::Prone | Status::Kneeling | Status::Dazzled | Status::Tonic)
                    | None => {}
                }
                self.tick_burn(id, effects);
                if self.active() != Some(id) {
                    continue;
                }
            }
            if self.skip_down(grid, id, effects) {
                continue;
            }
            if self.is_knocked_down(id) {
                self.tick_knockdown(id);
                self.finish_activation(grid, effects);
                continue;
            }
            if !resume {
                let fresh = self.ap_of(id).begin_turn_for(self.endurance(id));
                let ap = self.dazzled(id, fresh);
                let ap = self.listen_in(grid, effects, id, ap);
                let ap = self.service_kit(id, ap);
                self.start_pool(id, ap);
            }
            self.stand_if_ready(id, effects);
            if let Some(Side::Faction(_)) = self.unit(id).map(Unit::side)
                && !self.is_lent(id)
            {
                self.respond(grid, id, effects);
                if self.active() == Some(id) {
                    self.round.finish_turn();
                }
                continue;
            }
            return;
        }
    }

    /// The end of a round. Civilians and the environment act together once per round
    /// (ADR 0003): civilians move, then surfaces tick (ADR 0010). Then the next round
    /// starts. Every round ends here, including one that ends on a skipped turn.
    fn start_new_round(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        self.charter_round(grid);
        self.advance_shift(grid);
        self.advance_passage();
        let supported: Vec<_> = self
            .crowd
            .present()
            .iter()
            .filter(|c| c.down().is_some() && self.keeping_alive(grid, c.pos()))
            .map(Civilian::id)
            .collect();
        self.crowd.health_phase(grid, &supported);
        self.turn_windows(grid);
        // Civilians react to this turn's violence before they move (ADR 0025).
        self.alarm(grid, effects);
        let units: Vec<GridPos> = self.units().flat_map(Unit::cells).collect();
        let previous_exits = self.crowd.evacuated().len();
        let guide = self.press_guide();
        let escorts = self.escorts(grid);
        self.crowd.civilian_phase(
            grid,
            (&units, guide),
            &escorts,
            self.reserved_exit(),
            self.pressure
                .is_some_and(|c| c.secrecy <= crate::pressure::PANIC_LEVEL),
        );
        if self.charter & charter::SUPPLIED != 0 {
            self.crowd.cross_street(grid, &units, self.round_number);
        }
        self.ward_procession(grid, &units);
        self.tram_departures();
        self.credit_evacuations(previous_exits);
        self.expire_seals(grid);
        let entered: Vec<_> = self
            .crowd
            .present()
            .iter()
            .map(Civilian::pos)
            .filter(|p| grid.walk_door(*p))
            .collect();
        for p in entered {
            grid.change_door(p);
        }
        if let Some(team) = &mut self.team
            && let Some((lead, _)) = self
                .units
                .iter()
                .find(|(u, _)| u.side == Side::Squad && u.down.is_none())
        {
            let before = *team;
            team.act(grid, &mut self.crowd, &units, lead.pos, self.protection);
            if *team != before {
                effects.events.push(Event::Visitors(*team));
            }
        }
        let burning = |grid: &TileGrid| {
            grid.iter()
                .any(|(p, _)| grid.surface(p).is_some_and(Surface::burns))
        };
        let before = burning(grid);
        effects.record(self.round_number, None, grid.tick_surfaces());
        self.chalk.fade();
        self.lasting.fade();
        self.pulse(grid, &mut effects.events);
        if before || burning(grid) {
            effects.burning_rounds += 1;
        }
        self.area_intent = None;
        self.resolve_hazards(grid, effects);
        if self.objective.task() == crate::objectives::Task::Containment {
            let occupied = self.units.iter().any(|(u, _)| {
                u.side == Side::Squad && u.down.is_none() && Some(u.pos) == self.objective.points[0]
            });
            self.objective.progress = if self.extraction_enabled() && self.objective.progress >= 2 {
                2
            } else if occupied {
                self.objective.progress.saturating_add(1)
            } else {
                0
            };
        }
        if self.outcome().is_some() {
            return;
        }
        self.crowd.rise();
        self.round_number += 1;
        self.round = Round::new(
            self.units
                .iter()
                .filter(|(u, _)| {
                    self.survivor().is_none()
                        || u.id != withdrawal::SURVIVOR
                        || u.side == Side::Enemy
                })
                .map(|(u, _)| Entry {
                    unit: u.id,
                    initiative: u.initiative,
                }),
        );
    }

    /// Windows that have witnessed a horror turn into enemies before civilians move, so a
    /// fleeing Window cannot slip out first (ADR 0021). They join the next round. A Window
    /// whose unit id is already taken stays a civilian.
    fn turn_windows(&mut self, grid: &TileGrid) {
        for c in self.crowd.take_turning_windows() {
            let unit = crate::windows::turned(&c);
            if self.unit(unit.id).is_some() {
                self.crowd.return_civilian(c);
                continue;
            }
            self.see_window_turn(grid, &unit);
            self.units.push((unit, Ap::empty()));
        }
    }

    fn add_condition(&mut self, id: UnitId, status: Status, turns: u8) -> Result<(), BattleError> {
        let unit = self
            .units
            .iter_mut()
            .find(|(u, _)| u.id == id)
            .map(|(u, _)| u)
            .ok_or(BattleError::UnknownUnit)?;
        if status == Status::Burning && unit.kind == UnitKind::Borer {
            return Ok(());
        }
        match unit.conditions.iter_mut().find(|c| c.status == status) {
            Some(existing) => existing.turns = turns,
            None => unit.conditions.push(Condition { status, turns }),
        }
        Ok(())
    }

    /// Knock a unit down. If it is the active unit, its turn is skipped straight away
    /// (ADR 0009): the knockdown takes effect now, not at its next turn start.
    fn knock_down(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        let was_active = self.active() == Some(id);
        self.record_knockdown(effects, id)?;
        if was_active {
            self.skip_active_turn(grid, effects);
        }
        Ok(())
    }

    fn record_knockdown(
        &mut self,
        effects: &mut ActionEffects,
        id: UnitId,
    ) -> Result<(), BattleError> {
        if self.unit(id).is_some_and(Unit::flies) {
            return Ok(());
        }
        self.drop_agent(id);
        self.set_watch(id, 0);
        self.clear_prone(id);
        self.clear_kneel(id);
        self.set_haymaker(id, None);
        let was_down = self.is_knocked_down(id);
        self.add_condition(id, Status::KnockedDown, KNOCKDOWN_TURNS)?;
        if !was_down {
            effects.events.push(Event::KnockedDown { unit: id });
            self.practise(id, Knack::Breakfall);
        }
        Ok(())
    }

    /// The active unit's turn ends without it acting: the round moves on, and the next
    /// unit's turn starts (which may itself be skipped).
    fn skip_active_turn(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        // The skipped turn is spent: count the knockdown off now, so the unit stands up
        // at the end of the turn it lost (ADR 0009) and acts on its next turn.
        if let Some(id) = self.active() {
            self.tick_knockdown(id);
        }
        self.finish_activation(grid, effects);
        self.advance_turn(grid, effects);
    }

    fn is_knocked_down(&self, id: UnitId) -> bool {
        self.has_status(id, Status::KnockedDown)
    }

    fn require_up(&self, id: UnitId) -> Result<(), BattleError> {
        if self.is_knocked_down(id) {
            Err(BattleError::KnockedDown)
        } else if self.has_status(id, Status::Prone) {
            // Automatic standing already spent its cost if affordable.
            Err(BattleError::NotEnoughAp)
        } else {
            Ok(())
        }
    }

    /// Burn damage at the start of the unit's turn, counting the burn down. A burn that
    /// kills removes the unit, which can decide the battle. An agent who is already down
    /// loses time instead (`burn_down_agent`).
    fn tick_burn(&mut self, id: UnitId, effects: &mut ActionEffects) {
        let Some(turns) = self.status_turns(id, Status::Burning) else {
            return;
        };
        let Some(hp) = self.unit(id).map(Unit::hp) else {
            return;
        };
        let remaining = hp.saturating_sub(BURN_DAMAGE);
        // Fire is what a Husk does not get up from (ADR 0060).
        let husk = matches!(self.unit(id).map(Unit::kind), Some(UnitKind::Husk(_)));
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.hp = remaining;
            u.conditions.retain(|c| c.status != Status::Burning);
            if turns > 1 {
                u.conditions.push(Condition {
                    status: Status::Burning,
                    turns: turns - 1,
                });
            }
        }
        if remaining == 0 && husk {
            self.remove(id, effects);
        } else if remaining == 0 && !self.burn_down_agent(id, effects) {
            self.lethal(id, effects);
        }
    }

    /// Count one skipped turn off a knockdown; the unit stands up at zero.
    fn tick_knockdown(&mut self, id: UnitId) {
        let Some(turns) = self.status_turns(id, Status::KnockedDown) else {
            return;
        };
        if let Some((u, _)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            u.conditions.retain(|c| c.status != Status::KnockedDown);
            if turns > 1 {
                u.conditions.push(Condition {
                    status: Status::KnockedDown,
                    turns: turns - 1,
                });
            }
        }
    }

    fn ap_of(&self, id: UnitId) -> Ap {
        self.units
            .iter()
            .find(|(u, _)| u.id == id)
            .map_or(Ap::empty(), |(_, ap)| *ap)
    }

    fn endurance(&self, id: UnitId) -> Endurance {
        self.unit(id)
            .map_or_else(Endurance::default, Unit::endurance)
    }

    // A fresh grant (including any flash penalty) starts a new tally. A
    // delayed turn resumes without another grant or resetting the tally.
    fn start_pool(&mut self, id: UnitId, ap: Ap) {
        if let Some((unit, slot)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            unit.turn_spending = 0;
            *slot = ap;
        }
    }

    fn set_ap(&mut self, id: UnitId, ap: Ap) {
        let own_turn = self.active() == Some(id);
        let training = self.lineup.is_some_and(|l| l.tracks_veterans());
        if let Some((unit, slot)) = self.units.iter_mut().find(|(u, _)| u.id == id) {
            // Only accepted payments count. AP grants, partner reactions and
            // clearing a casualty's pool do not train the agent.
            if own_turn
                && training
                && !unit.trained_endurance
                && let Some(s) = unit.soldier
                && s.knacks.veteran
                && s.endurance.training().is_some()
            {
                unit.turn_spending += slot.units().saturating_sub(ap.units());
                unit.trained_endurance = unit.turn_spending >= s.endurance.required_units();
            }
            *slot = ap;
        }
    }

    fn occupied(&self, pos: GridPos) -> bool {
        self.units.iter().any(|(u, _)| u.occupies(pos)) || self.crowd.occupies(pos)
    }

    fn remove(&mut self, id: UnitId, effects: &mut ActionEffects) {
        if let Some(pos) = self.unit(id).map(Unit::pos) {
            let held = self.held_by(id).map(Civilian::id);
            self.crowd.unload(id, pos, false);
            if let Some(person) = held {
                self.crowd.frighten(person, pos);
                effects.events.push(Event::Freed { at: pos });
            }
        }
        self.drop_agent(id);
        self.drop_register(id);
        let kind = self.unit(id).map(Unit::kind);
        // A shell was counted when the Husk died.
        // The one on loan was no enemy, and its owner is paid in goodwill.
        let kind = kind.filter(|_| !self.is_lent(id));
        if let Some(kind) = kind.filter(|&k| k != UnitKind::Husk(HuskState::Shell)) {
            self.encounters.defeat(kind);
        }
        let loss = match kind {
            Some(UnitKind::Bulwark) => BULWARK_VALUE,
            Some(UnitKind::Vatborn) => VATBORN_VALUE,
            _ => 0,
        };
        effects.amarant_loss = effects.amarant_loss.saturating_add(loss);
        effects.events.push(Event::Killed { unit: id });
        self.drop_gear(id, effects);
        if let Some(unit) = self.unit(id).cloned() {
            self.fallen.push(Unit {
                carrier: None,
                ..unit
            });
        }
        self.units.retain(|(u, _)| u.id != id);
        self.round.remove(id);
    }
}

/// The cost of moving from `from` to the adjacent cell `to`, in quarter-points, or `None`
/// if they are not adjacent or `to` cannot be entered. Straight steps (including stairs)
/// cost 1 AP; diagonals on one level cost 1.5 AP (ADR 0011); a step onto rubble costs
/// double (ADR 0007). This is `path::step_cost`, so the search and the battle cannot
/// disagree about what a move costs.
pub fn step_cost(grid: &TileGrid, from: GridPos, to: GridPos) -> Option<u16> {
    if !is_step(from, to) {
        return None;
    }
    crate::path::step_cost(grid, from, to).and_then(|c| u16::try_from(c).ok())
}

/// Whether `to` is one move from `from`: one of the eight neighbours on its level, or
/// the cell straight above or below.
fn is_step(from: GridPos, to: GridPos) -> bool {
    if from.z != to.z {
        return manhattan(from, to) == 1;
    }
    matches!(
        (from.x.abs_diff(to.x), from.y.abs_diff(to.y)),
        (1, 0) | (0, 1) | (1, 1)
    )
}

/// Whether a unit at `from` can attack `to` (ADR 0011, review): an orthogonal neighbour
/// (on its level, or straight above or below across stairs), or a diagonal neighbour on its level whose
/// corner is not sealed by two walls, the same corner rule as movement and sight.
pub fn in_melee_reach(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    orthogonal_neighbour(grid, from, to)
        || (from.z == to.z
            && from.x.abs_diff(to.x) == 1
            && from.y.abs_diff(to.y) == 1
            && !crate::path::corner_blocked(grid, from, to))
}

/// The cells one move from `p` may go to: the eight neighbours on its level (four straight,
/// four diagonal, ADR 0011) and the cells directly above and below (stairs). Only
/// in-range coordinates are returned; `step_cost` and `move_unit` decide what each costs
/// and whether it is allowed.
fn step_cells(p: GridPos) -> Vec<GridPos> {
    let xs = [p.x.checked_add(1), p.x.checked_sub(1)];
    let ys = [p.y.checked_add(1), p.y.checked_sub(1)];
    let mut out: Vec<GridPos> = Vec::with_capacity(10);
    for x in xs.into_iter().flatten() {
        out.push(GridPos { x, ..p });
    }
    for y in ys.into_iter().flatten() {
        out.push(GridPos { y, ..p });
    }
    for x in xs.into_iter().flatten() {
        for y in ys.into_iter().flatten() {
            out.push(GridPos { x, y, z: p.z });
        }
    }
    out.extend(
        [
            p.z.checked_add(1).map(|z| GridPos { z, ..p }),
            p.z.checked_sub(1).map(|z| GridPos { z, ..p }),
        ]
        .into_iter()
        .flatten(),
    );
    out
}

/// Whether `to` is a straight neighbour of `from`: one of the four on its level, or the
/// cell above or below when stairs join them (ADR 0007). A floor between two levels is a
/// ceiling to the one below, so nothing is done through it.
fn orthogonal_neighbour(grid: &TileGrid, from: GridPos, to: GridPos) -> bool {
    manhattan(from, to) == 1 && (from.z == to.z || crate::path::stairs_link(grid, from, to))
}

fn manhattan(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y) + u16::from(a.z.abs_diff(b.z))
}
