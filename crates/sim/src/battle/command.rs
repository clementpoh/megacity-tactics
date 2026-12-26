//! Every tactical command, and why one can be refused.
use super::*;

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
    /// Whether carrying it out can put its own actor out of the fight before anything else
    /// happens, so the turn belongs to whoever had it when the order was given.
    pub(super) fn can_fell_its_actor(self) -> bool {
        matches!(
            self,
            Self::PullCivilian { .. }
                | Self::Drop { .. }
                | Self::Interact { .. }
                | Self::Shove { .. }
                | Self::Judo { .. }
                | Self::Extract { .. }
                | Self::Talent {
                    knack: Knack::LastOneOut,
                    ..
                }
                | Self::Trial { .. }
        )
    }

    /// Whoever ends up somewhere new by it.
    pub(super) fn arrivals(self) -> [Option<UnitId>; 2] {
        match self {
            Self::Move { unit, .. }
            | Self::PullCivilian { unit, .. }
            | Self::Interact { unit, .. }
            | Self::Climb { unit, .. }
            | Self::Leap { unit, .. }
            | Self::Talent {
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
            | Self::Drop { unit, .. } => [Some(unit), None],
            Self::Swap { unit, target } => [Some(unit), Some(target)],
            _ => [None, None],
        }
    }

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
