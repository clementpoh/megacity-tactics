//! What a command did, kept until everyone has reacted to it. Not state, not hashed.
use super::*;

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
    pub(super) ruptures: Vec<(GridPos, EmbeddedSystem)>,
    pub(super) left_door: Option<(UnitId, GridPos)>,
    pub(super) shoved: Option<CivilianId>,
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
    pub(super) acts_rung: usize,
    /// Every explosion during the command (ADR 0026), and how many have hurt the units and
    /// civilians in them so far.
    pub(crate) blasts: Vec<Blast>,
    pub(super) blasts_resolved: usize,
    /// Raised floors that gave way, and how many have landed so far (ADR 0055).
    pub(crate) fallen: Vec<crate::grid::Fallen>,
    pub(super) fallen_resolved: usize,
    /// Scrutiny of the loudest shot this command fired.
    pub(crate) gunfire: u32,
}

impl ActionEffects {
    /// Record everything one hit on the map did. The part hit first was broken by `by`, if
    /// an attack broke it; what its release broke in turn was not anyone's attack.
    pub(super) fn record(&mut self, round: u32, by: Option<GridPos>, damage: Damage) {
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
    pub(super) fn part_damage(&mut self, at: GridPos, by: Option<GridPos>, outcome: DamageOutcome) {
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
