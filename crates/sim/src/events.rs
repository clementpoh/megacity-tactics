//! What a command caused (ADR 0006, amended 2026-12-15). The sim reports its own changes as a
//! list of values, for the log and callouts to read. Events are not state: they are not stored
//! on `SimState` and are not part of the state hash. Wording is the game's (decision 4).

use crate::battle::CoverImpact;
use crate::equipment::Item;
use crate::grid::GridPos;
use crate::replay::{Command, SimState, StepError, apply_recording_effects};
use crate::turn::UnitId;

/// Why a whole flock broke up at once (ADR 0061, research U11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scatter {
    Fire,
    /// The bird that steered it was shot.
    Lead,
}

/// One thing a command caused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Silt ended an activation on land. Zero means it dried out.
    Drying {
        unit: UnitId,
        remaining: u8,
    },
    /// No eligible target remained on the advertised tile.
    HaymakerMiss {
        unit: UnitId,
    },
    TerrainMiss {
        unit: UnitId,
        at: GridPos,
    },
    Displaced {
        from: GridPos,
        to: GridPos,
        damage: u16,
    },
    /// Part of a raised floor fell from `at` and hit `to` (ADR 0055).
    Collapsed {
        at: GridPos,
        to: GridPos,
        kind: crate::grid::PartKind,
    },
    /// A damaged gas line or container started to leak (ADR 0010).
    GasLeak {
        at: GridPos,
    },
    /// A sprinkler covered the cells around it with foam.
    Sprinkler {
        at: GridPos,
    },
    Slam {
        at: GridPos,
        damage: u16,
    },
    Rail {
        at: GridPos,
    },
    Bleeding {
        unit: UnitId,
    },
    Stabilised {
        unit: UnitId,
        target: UnitId,
    },
    Woke {
        unit: UnitId,
    },
    /// A cell carbine's shot made the water at `at` live, `cells` of it.
    WaterLive {
        at: GridPos,
        cells: usize,
    },
    /// A field stim got `target` back up.
    Revived {
        unit: UnitId,
        target: UnitId,
    },
    /// A field medical pack gave `target` back `hp` hit points.
    Healed {
        unit: UnitId,
        target: UnitId,
        hp: u16,
    },
    /// The same for the civilian at `at`.
    HealedCivilian {
        unit: UnitId,
        at: GridPos,
        hp: u16,
    },
    /// A non-lethal hit put an enemy out, or kept it out for longer.
    KnockedOut {
        unit: UnitId,
    },
    Restrained {
        unit: UnitId,
        target: UnitId,
    },
    /// Two agents changed places (Guardian).
    Swapped {
        unit: UnitId,
        target: UnitId,
    },
    /// An agent climbed onto the floor above (Scrambler).
    Climbed {
        unit: UnitId,
        to: GridPos,
    },
    /// An agent flew to `to` with a flight harness.
    Leapt {
        unit: UnitId,
        to: GridPos,
    },
    /// An agent cut through the part at `at` with a cutting rig.
    Cut {
        unit: UnitId,
        at: GridPos,
    },
    /// An agent with no hit points left is still on their feet.
    Stands {
        unit: UnitId,
    },
    /// A Murmuration flew to `to` (ADR 0061).
    Swooped {
        unit: UnitId,
        to: GridPos,
    },
    /// A Murmuration broke up all at once.
    Scattered {
        unit: UnitId,
        cause: Scatter,
    },
    /// The civilian at `at` was told to take shelter (Discretion).
    Sheltering {
        unit: UnitId,
        at: GridPos,
    },
    /// The news crew at `at` agreed to follow an agent (Press Liaison).
    PressFollows {
        unit: UnitId,
        at: GridPos,
    },
    /// An agent knocked out the civilian at `at`, or kept them out for longer.
    CivilianKnockedOut {
        at: GridPos,
    },
    CivilianMissed {
        unit: UnitId,
        at: GridPos,
    },
    CivilianRestrained {
        unit: UnitId,
        at: GridPos,
    },
    /// An enemy struck the water main at `at`, and it may have burst.
    Sabotage {
        unit: UnitId,
        at: GridPos,
        burst: bool,
    },
    /// A Borer bit into the wall, prop or floor at `at`, or came `through` it. Anyone on the
    /// map can hear it.
    Dug {
        at: GridPos,
        through: bool,
    },
    /// An enemy took hold of a member of the public and means to leave with them.
    TookHold {
        unit: UnitId,
        at: GridPos,
    },
    /// Whoever held the civilian at `at` can hold them no longer.
    Freed {
        at: GridPos,
    },
    /// An enemy left the map with the person they held.
    TakenAway {
        unit: UnitId,
    },
    /// Someone picked up the Ferrymen's crate.
    LiftedGoods {
        unit: UnitId,
        at: GridPos,
    },
    /// The crate was put down, or fell with whoever had it.
    LeftGoods {
        at: GridPos,
    },
    /// A Ferryman left the map with the crate.
    ShippedGoods {
        unit: UnitId,
    },
    /// A unit stepped to `to`.
    Moved {
        unit: UnitId,
        to: GridPos,
    },
    /// A working Stoker released steam at the end of the round.
    Vented {
        unit: UnitId,
    },
    Watching {
        unit: UnitId,
    },
    /// An agent went down on one knee (ADR 0052).
    Knelt {
        unit: UnitId,
    },
    /// An agent stood up from one knee, on an order or to walk.
    Rose {
        unit: UnitId,
    },
    Reaction {
        unit: UnitId,
        target: UnitId,
        at: GridPos,
        chance: u8,
    },
    /// An attack landed on `target` for `damage`. A kill is reported as well.
    Hit {
        attacker: UnitId,
        target: UnitId,
        damage: u16,
    },
    /// Armour took `soaked` damage of the hit that this event precedes.
    ArmourHit {
        unit: UnitId,
        soaked: u16,
        left: u16,
    },
    /// A hired guard left through an exit, unhurt or not.
    WalkedOut {
        unit: UnitId,
    },
    /// A unit left the battle with no hit points.
    Killed {
        unit: UnitId,
    },
    /// A Husk was killed, and its shell is still walking.
    WalksOn {
        unit: UnitId,
    },
    Prone {
        unit: UnitId,
    },
    Stood {
        unit: UnitId,
    },
    /// The unit fell, even if this command also spent the turn it skips.
    KnockedDown {
        unit: UnitId,
    },
    /// The attack missed its intended target. A cover impact may follow.
    Missed {
        attacker: UnitId,
        target: UnitId,
    },
    HitCover(CoverImpact),
    ShotPart(CoverImpact),
    StrayPart(CoverImpact),
    StrayCivilian {
        at: GridPos,
    },
    StrayUnit {
        at: GridPos,
        target: UnitId,
        damage: u16,
        friendly: bool,
    },
    Operated {
        unit: UnitId,
        fixture: crate::grid::Fixture,
    },
    Visitors(crate::factions::FieldTeam),
    /// A steam canister landed on `at` and opened.
    Threw {
        unit: UnitId,
        at: GridPos,
    },
    /// A canister or decoy speaker landed on `at` and went off.
    Tossed {
        unit: UnitId,
        at: GridPos,
        item: crate::equipment::Belt,
    },
    /// A flash canister left `unit` with less to do next turn.
    Dazzled {
        unit: UnitId,
    },
    /// A flash or an explosion rang in the ears of a listening headset's wearer, who has less
    /// to do next turn.
    EarsRung {
        unit: UnitId,
    },
    /// A loudhailer sent `people` to an exit.
    Hailed {
        unit: UnitId,
        people: usize,
    },
    Reloaded {
        unit: UnitId,
    },
    /// An agent took a tonic.
    Dosed {
        unit: UnitId,
    },
    /// A tonic wore off, for `hp` hit points.
    WoreOff {
        unit: UnitId,
        hp: u16,
    },
    /// The witness at `at` was served a gag order.
    Gagged {
        unit: UnitId,
        at: GridPos,
    },
    /// A sedative dart hit. Armour stops it, and most creatures sleep through nothing.
    Darted {
        attacker: UnitId,
        target: UnitId,
        asleep: bool,
    },
    /// A spotter drone took off and hovers over `to`.
    Flew {
        unit: UnitId,
        to: GridPos,
    },
    /// `attacker` shot at `owner`'s drone over `at`, and it is `down` for good or still flying.
    ShotDrone {
        attacker: UnitId,
        owner: UnitId,
        at: GridPos,
        down: bool,
    },
    /// The doorway at `at` was marked against horrors.
    Chalked {
        unit: UnitId,
        at: GridPos,
    },
    /// An agent locked or unlocked the door at `at` from a distance.
    Sealed {
        unit: UnitId,
        at: GridPos,
        latch: crate::grid::Latch,
    },
    /// An agent put a stand-in at `at`.
    Projected {
        unit: UnitId,
        at: GridPos,
    },
    /// `attacker` shot or swung at `owner`'s stand-in, and it went straight through.
    StruckStandIn {
        attacker: UnitId,
        owner: UnitId,
        at: GridPos,
    },
    /// An agent started the litany.
    PlayedLitany {
        unit: UnitId,
    },
    /// An agent set off a crowd stunner. Whoever fell is reported as usual.
    Stunned {
        unit: UnitId,
        at: GridPos,
        /// Civilians it put on the floor.
        people: usize,
    },
    /// An agent flooded or drained a room.
    TurnedKey {
        unit: UnitId,
        at: GridPos,
        flow: crate::grid::Flow,
    },
    PlacedCharge {
        unit: UnitId,
        at: GridPos,
    },
    /// A breaching charge exploded. Damage to parts and units is reported as usual.
    ChargeWentOff {
        at: GridPos,
    },
    /// Someone who died left gear on the floor.
    DroppedGear {
        unit: UnitId,
        at: GridPos,
    },
    /// An agent took gear from the floor, and put down what was in the slot.
    Took {
        unit: UnitId,
        item: Item,
        left: Option<Item>,
    },
    /// What the raiders came for changed hands (ADR 0017).
    Prize {
        prize: crate::battle::raid::Prize,
        custody: crate::battle::raid::Custody,
    },
    /// A raider gave up and left by the street.
    RaiderLeft {
        unit: UnitId,
    },
}

/// Apply `command` and return the events it caused, in the order they happened. A refused
/// command returns its error and no events, but still advances the replay tick.
pub fn apply_with_events(state: &mut SimState, command: &Command) -> Result<Vec<Event>, StepError> {
    apply_events(state, command, None)
}

/// Apply a known attack roll for tests, including any effects of hitting cover.
pub fn apply_with_events_decided(
    state: &mut SimState,
    command: &Command,
    hits: bool,
) -> Result<Vec<Event>, StepError> {
    apply_events(state, command, Some(hits))
}

fn apply_events(
    state: &mut SimState,
    command: &Command,
    roll: Option<bool>,
) -> Result<Vec<Event>, StepError> {
    let (_, effects) = apply_recording_effects(state, command, roll)?;
    Ok(effects.events)
}
