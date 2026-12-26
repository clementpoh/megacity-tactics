//! Mission results (AGENTS.md, "Current milestone", item 5; design doc, "Witnesses,
//! collateral and civilians").
//!
//! The report is computed from the final `SimState`, so a replay of the same log gives
//! the same report. It tallies collateral per faction, counts witnesses by who they
//! report to, and works out one standing change: for the faction whose district the
//! mission was in.
//!
//! The standing rule is a prototype choice, provisional until playtesting:
//!
//! `change = outcome bonus - collateral against that faction / tolerance`
//!
//! The tolerance is how much damage costs one point of standing. A faction that asked
//! for the mission tolerates more damage than one whose district the agency entered
//! uninvited (design doc, "Collateral"). Witnesses do not move standing here: they cost
//! secrecy, which the city layer will track. Numbers live in named constants.
//!
//! The report also carries the mission's scrutiny band (ADR 0012) and what covering up
//! its witnesses would cost under it. Both public and faction witnesses count, at the
//! same base cost: ADR 0012 does not split them yet. A press witness counts as
//! `civilians::PRESS_WEIGHT` witnesses. The scrutiny includes the district's heat at the
//! start, and the report says how much heat the mission adds to the district.

use std::collections::BTreeMap;

use crate::battle::{Battle, Outcome};
use crate::civilians::{Affiliation, Role};
use crate::grid::FactionId;
use crate::replay::SimState;
use crate::scrutiny::{self, Band};
use crate::soldiers::SoldierId;

/// Standing gained with the district's faction when the squad wins.
pub const VICTORY_STANDING: i32 = 10;
/// Standing lost with the district's faction when the squad loses.
pub const DEFEAT_STANDING: i32 = -10;
/// Collateral value that costs one point of standing, when the faction asked for the
/// mission.
pub const REQUESTED_TOLERANCE: u32 = 50;
/// Collateral value that costs one point of standing, when the agency came uninvited.
pub const UNINVITED_TOLERANCE: u32 = 20;

/// Standing lost with the owner of a building that the Bureau raided, however it went.
pub const RAID_STANDING: i32 = -12;
/// The same when the owner was hostile already, or the Bureau had proof against them.
pub const JUSTIFIED_RAID_STANDING: i32 = -6;
/// Heat that a raid adds to its district on top of what happened there.
pub const RAID_HEAT: u32 = 4;

/// The Bureau broke in on its own account (ADR 0056).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raid {
    pub goal: crate::city::Goal,
    /// The owner was hostile already, or the Bureau had proof against them.
    pub justified: bool,
}

impl Raid {
    pub fn standing(self) -> i32 {
        if self.justified {
            JUSTIFIED_RAID_STANDING
        } else {
            RAID_STANDING
        }
    }
}

/// How the district's faction feels about the agency being there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// The faction asked for the mission, so it tolerates more damage.
    Requested,
    /// The agency entered the faction's district uninvited.
    Uninvited,
    /// There was no incident. The agency came to take something.
    Raid(Raid),
}

impl Stance {
    pub fn raid(self) -> Option<Raid> {
        match self {
            Stance::Raid(raid) => Some(raid),
            Stance::Requested | Stance::Uninvited => None,
        }
    }

    pub fn tolerance(self) -> u32 {
        match self {
            Stance::Requested => REQUESTED_TOLERANCE,
            Stance::Uninvited | Stance::Raid(_) => UNINVITED_TOLERANCE,
        }
    }
}

/// The host of the mission and whether they asked for assistance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissionContext {
    /// The site owner, which may differ from the dominant district faction.
    pub district_owner: FactionId,
    pub stance: Stance,
}

/// The one standing change the prototype reports, with its parts so the results
/// screen can explain it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandingChange {
    pub faction: FactionId,
    pub stance: Stance,
    /// From winning or losing; 0 while the battle is still running.
    pub from_outcome: i32,
    /// From damage to the faction's property; never positive.
    pub from_collateral: i32,
    pub from_deaths: i32,
    pub from_missing: i32,
}

impl StandingChange {
    pub fn total(&self) -> i32 {
        self.from_outcome
            .saturating_add(self.from_collateral)
            .saturating_add(self.from_deaths)
            .saturating_add(self.from_missing)
    }
}

/// Team losses affect the employer independently of premises cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeamReport {
    pub faction: FactionId,
    pub progress: crate::factions::Progress,
    pub lost: u8,
}

impl TeamReport {
    pub fn standing(self) -> i32 {
        const LOSS_COST: i32 = 1;
        -i32::from(self.lost) * LOSS_COST
    }
}

/// Confirmed actions, attributed using the original deployment seats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assistance {
    Stabilised {
        helper: SoldierId,
        patient: SoldierId,
    },
    EvacuatedStaff {
        helper: SoldierId,
    },
}

fn assistance(state: &SimState) -> Vec<Assistance> {
    let Some(b) = state.battle().filter(|b| b.outcome().is_some()) else {
        return Vec::new();
    };
    let Some(lineup) = b.lineup() else {
        return Vec::new();
    };
    let mut actions: Vec<_> = b
        .stabilisations
        .iter()
        .filter_map(|&(helper, patient)| {
            Some(Assistance::Stabilised {
                helper: lineup.at(helper)?.id,
                patient: lineup.at(patient)?.id,
            })
        })
        .collect();
    if (b.extraction_enabled() || b.outcome() == Some(Outcome::SquadWon))
        && let Some(guide) = b.staff_guide.and_then(|id| lineup.at(id))
        && b.crowd()
            .evacuated()
            .iter()
            .any(|c| c.id() == crate::objectives::STAFF)
    {
        actions.push(Assistance::EvacuatedStaff { helper: guide.id });
    }
    actions
}

/// Everything the results screen shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissionReport {
    pub field: Option<crate::battle::withdrawal::FieldReport>,
    pub soldiers: Vec<crate::soldiers::Service>,
    /// How a raid on the office went. `None` for every other mission.
    pub raid: Option<crate::office::Aftermath>,
    pub assistance: Vec<Assistance>,
    /// Gear lost and brought home (ADR 0024). `None` for a mission from before that rule.
    pub gear: Option<crate::battle::GearReport>,
    /// Enemies brought in alive (ADR 0027).
    pub captives: Vec<crate::battle::Captive>,
    /// Creatures seen and defeated, for the Catalogue (ADR 0050). A captive is a defeat.
    pub encounters: crate::catalogue::Encounters,
    /// `None` when there is no battle, or it has not ended.
    pub outcome: Option<Outcome>,
    /// Value of destroyed property, per owning faction.
    pub collateral: BTreeMap<FactionId, u32>,
    /// What hired gunmen broke on purpose, which costs the Bureau nothing (ADR 0053).
    pub sabotage: BTreeMap<FactionId, u32>,
    /// Ordinary citizens who saw a horror event: a cost to citywide secrecy. Press
    /// witnesses are counted apart, in `press_witnesses`.
    pub public_witnesses: u32,
    /// Press who saw a horror event (ADR 0012). Each counts as
    /// `civilians::PRESS_WEIGHT` witnesses in the cover-up cost.
    pub press_witnesses: u32,
    /// Faction personnel who saw a horror event, per faction they report to.
    pub faction_witnesses: BTreeMap<FactionId, u32>,
    /// Civilians who left the map before the end.
    pub evacuated: u32,
    pub teams: Vec<TeamReport>,
    pub protection: Option<crate::policing::ContractResult>,
    /// Surviving casualties. Counts are people, only costs are weighted.
    pub civilians_hurt: u32,
    pub civilians_dead: u32,
    /// People a gang took away (ADR 0053). Missing, not dead.
    pub civilians_taken: u32,
    /// Whether the squad came away with the Ferrymen's crate (ADR 0053).
    pub goods: bool,
    /// Doorways marked with Skyward's chalk (ADR 0058).
    pub chalk: u8,
    /// What borrowed secrets add to the spread in the district (ADR 0057).
    pub secret_spread: u8,
    /// The Vatborn on loan from House Amarant was killed (ADR 0057).
    pub vatborn_lost: bool,
    pub standing: StandingChange,
    /// The mission's scrutiny (ADR 0012): the district's heat at the start, plus events
    /// and rounds past the grace period.
    pub scrutiny: u32,
    /// What the mission adds to its district's heat: its scrutiny without the heat it
    /// started with (`heat::DistrictHeat::record_mission`).
    pub heat_added: u32,
    /// Whether a news crew came to the mission.
    pub press_on_site: bool,
    pub scrutiny_band: Band,
    /// Injury component of the full suppression price, after the band multiplier.
    pub injury_cost: u32,
    /// Full suppression price for all witnesses and injuries.
    pub cover_up_cost: u32,
}

/// Debrief policy for the Bureau's account of the incident (ADR 0035).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disclosure {
    Suppress,
    Selective,
    Publish,
}

impl Disclosure {
    /// Suppression charge and extra district heat, before claims and fallout.
    pub(crate) fn terms(self, bill: u32) -> (u32, u32) {
        match (self, bill) {
            (_, 0) => (0, 0),
            (Disclosure::Suppress, n) => (n, 0),
            (Disclosure::Selective, n) => (n.div_ceil(SELECTIVE_DIVISOR), SELECTIVE_HEAT),
            (Disclosure::Publish, _) => (0, PUBLIC_HEAT),
        }
    }
}

pub const SELECTIVE_HEAT: u32 = 1;
pub const PUBLIC_HEAT: u32 = 3;
pub const SELECTIVE_DIVISOR: u32 = 2;
pub const CLAIM_MINIMUM: u32 = 100;
pub const CLAIM_DIVISOR: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub cover_up_paid: i32,
    pub compensation: i32,
    pub heat_added: u32,
}

impl MissionReport {
    pub fn has_testimony(&self) -> bool {
        self.cover_up_cost > self.injury_cost
    }

    /// Rescue contacts can be safe even if the last agent never made it out.
    pub fn primary_complete(&self) -> bool {
        self.field
            .as_ref()
            .map_or(self.outcome == Some(Outcome::SquadWon), |field| {
                field.primary_complete
            })
    }

    /// One claim per outside owner. The host's loss already affects standing.
    pub fn claims(&self) -> impl Iterator<Item = (FactionId, u32)> + '_ {
        self.collateral.iter().filter_map(|(&owner, &loss)| {
            (owner != self.standing.faction && loss >= CLAIM_MINIMUM)
                .then_some((owner, loss / CLAIM_DIVISOR))
        })
    }

    /// The preview and campaign ledger use the same figures. With nothing
    /// to suppress all three choices have the same effect.
    pub fn settlement(&self, choice: Disclosure) -> Settlement {
        let (price, extra) = choice.terms(self.cover_up_cost);
        let claims = self
            .claims()
            .map(|(_, cost)| cost)
            .fold(0u32, u32::saturating_add);
        Settlement {
            cover_up_paid: i32::try_from(price).unwrap_or(i32::MAX),
            compensation: i32::try_from(claims).unwrap_or(i32::MAX),
            heat_added: self.heat_added.saturating_add(extra),
        }
    }
}

pub const STANDING_PER_DEATH: i32 = 1;
/// What the host thinks of the Bureau for each person a gang walked off with.
pub const STANDING_PER_MISSING: i32 = 1;
const OLD_WITNESS_PRICE: u32 = 10;

/// Build the report for a mission from its current state.
pub fn mission_report(state: &SimState, mission: MissionContext) -> MissionReport {
    let battle = state.battle();
    let outcome = battle.and_then(Battle::outcome);
    let mut public_witnesses = 0u32;
    let mut press_witnesses = 0u32;
    let mut faction_witnesses: BTreeMap<FactionId, u32> = BTreeMap::new();
    let mut evacuated = 0u32;
    let mut civilians_hurt = 0u32;
    let mut civilians_dead = 0u32;
    let mut civilians_taken = 0u32;
    let mut weighted = 0u32;
    let mut teams = Vec::new();
    if let Some(battle) = battle {
        for team in battle.responders() {
            let count = team.witnesses(battle);
            if count > 0 {
                *faction_witnesses.entry(team.faction).or_default() += count;
                weighted += count;
            }
            teams.push(TeamReport {
                faction: team.faction,
                progress: team.progress,
                lost: team
                    .members()
                    .filter(|&id| battle.unit(id).is_none())
                    .count() as u8,
            });
        }
        for w in battle.crowd().witnesses() {
            weighted = weighted.saturating_add(w.witness_weight());
            match (w.role(), w.affiliation()) {
                (Role::Press, _) => press_witnesses = press_witnesses.saturating_add(1),
                (Role::Bystander, Affiliation::Public) => {
                    public_witnesses = public_witnesses.saturating_add(1);
                }
                (Role::Bystander, Affiliation::Faction(f)) => {
                    let n = faction_witnesses.entry(f).or_insert(0);
                    *n = n.saturating_add(1);
                }
            }
        }
        evacuated = u32::try_from(battle.crowd().evacuated().len()).unwrap_or(u32::MAX);
        civilians_dead = u32::try_from(battle.crowd().dead().len()).unwrap_or(u32::MAX);
        civilians_taken = u32::try_from(battle.missing()).unwrap_or(u32::MAX);
        civilians_hurt = u32::try_from(battle.crowd().hurt()).unwrap_or(u32::MAX);
    }
    let scrutiny = scrutiny::total(state);
    let scrutiny_band = Band::of(scrutiny);
    let damage = state
        .collateral()
        .get(&mission.district_owner)
        .copied()
        .unwrap_or(0);
    let injury_cost = scrutiny_band.multiply(battle.map_or(0, |b| b.crowd().harm_cost()));
    MissionReport {
        raid: crate::office::aftermath(state),
        teams,
        protection: battle.and_then(Battle::contract_result),
        assistance: assistance(state),
        gear: battle.and_then(Battle::gear_report).map(|mut g| {
            if state.charter_rules() != 0 {
                g.breaches = state.breaches();
            }
            g
        }),
        encounters: battle.map(Battle::reported_encounters).unwrap_or_default(),
        captives: battle.map(Battle::captives).unwrap_or_default(),
        field: battle.and_then(Battle::field_report),
        soldiers: battle.map(crate::soldiers::report).unwrap_or_default(),
        outcome,
        collateral: state.collateral().clone(),
        sabotage: state.sabotage().clone(),
        public_witnesses,
        press_witnesses,
        faction_witnesses,
        evacuated,
        civilians_hurt,
        civilians_dead,
        civilians_taken,
        goods: battle.is_some_and(Battle::goods_secured),
        chalk: battle.map_or(0, Battle::chalk_used),
        secret_spread: battle.map_or(0, Battle::secret_spread),
        vatborn_lost: battle.is_some_and(Battle::lost_loan),
        standing: StandingChange {
            from_deaths: i32::try_from(civilians_dead)
                .unwrap_or(i32::MAX)
                .saturating_mul(-STANDING_PER_DEATH),
            from_missing: i32::try_from(civilians_taken)
                .unwrap_or(i32::MAX)
                .saturating_mul(-STANDING_PER_MISSING),
            ..standing_change(mission, outcome, damage)
        },
        scrutiny,
        heat_added: scrutiny::drawn(state)
            .saturating_add(mission.stance.raid().map_or(0, |_| RAID_HEAT)),
        press_on_site: battle.is_some_and(|b| b.crowd().has_press()),
        scrutiny_band,
        injury_cost,
        cover_up_cost: (if state.legacy_prices {
            scrutiny_band.multiply(weighted.saturating_mul(OLD_WITNESS_PRICE))
        } else {
            scrutiny::cover_up_cost(weighted, scrutiny_band)
        })
        .saturating_add(injury_cost),
    }
}

/// The standing rule on its own, so it can be tested without building a battle.
pub fn standing_change(
    mission: MissionContext,
    outcome: Option<Outcome>,
    damage: u32,
) -> StandingChange {
    let from_outcome = match outcome {
        Some(_) if let Some(raid) = mission.stance.raid() => raid.standing(),
        Some(Outcome::SquadWon) => VICTORY_STANDING,
        Some(Outcome::EnemyWon) => DEFEAT_STANDING,
        None => 0,
    };
    let lost = damage / mission.stance.tolerance().max(1);
    let from_collateral = i32::try_from(lost).map_or(i32::MIN, |l| l.saturating_neg());
    StandingChange {
        faction: mission.district_owner,
        stance: mission.stance,
        from_outcome,
        from_collateral,
        from_deaths: 0,
        from_missing: 0,
    }
}
