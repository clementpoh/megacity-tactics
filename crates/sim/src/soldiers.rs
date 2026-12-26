//! Persistent identities and debrief accounting (ADR 0037). UnitId is a seat on one sortie.
use crate::{
    battle::{
        Battle, Outcome,
        withdrawal::{Fate, FieldReport},
    },
    equipment::{Item, Loadout},
    heat::DistrictId,
    orchard::Party,
    projects::{Briefing, GREEN_MULTIPLIER, Project},
    staff::Profession,
    turn::UnitId,
};

use std::collections::VecDeque;

mod knacks;
mod partners;
mod personnel;
pub use knacks::{KNACK_CAP, Knack, Knacks, UNCANNY_CAP};
pub use personnel::{Biography, Career};

/// Starter identities are part of the campaign journal, independent of dispatch capacity.
pub const STARTING_AGENTS: usize = 4;
pub const FIELD_SIZE: usize = 6;
pub const LEGACY_FIELD_SIZE: usize = 4;
pub const ROSTER_LIMIT: usize = 6;
pub const RECRUIT_COST: i32 = 40;
/// Generated field applicants bring one occupational knack from this day.
pub const EXPERIENCED_RECRUIT_DAY: u64 = 15;
pub const RECOVERY_DAYS: u64 = 2;
/// Funds for one agent's muscle grafts, and days off duty afterwards (research H6).
pub const GRAFT_COST: i32 = 15;
pub const GRAFT_DAYS: u64 = 3;
pub const REFLEX_CAP: u8 = 3;
/// Guard hits on enemies and enemy melee misses that make one point of Reflex.
pub const REFLEXES_PER_POINT: u8 = 3;
pub const REFLEX_PER_MISSION: u8 = 1;
pub const AIM_CAP: u8 = 30;
pub const PROFICIENCY_CAP: u8 = 10;
pub const PROFICIENCY_PER_MISSION: u8 = 2;
pub const AIM_PER_MISSION: u8 = 4;
pub const AIM_HITS_PER_POINT: u8 = 2;
pub const TOUGHNESS_CAP: u8 = 10;
pub const BLEED_OUT_TURNS: u8 = 3;
pub const WAKE_TURNS: u8 = 3;
pub const WAKE_HP: u16 = 1;
pub const STABILISE_AP: u16 = 2;
pub const RESTRAIN_AP: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Down {
    Bleeding(u8),
    Unconscious(u8),
    /// Unconscious for the rest of the mission (ADR 0027).
    Restrained,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SoldierId(pub u64);
// Keep the six original badges distinct from ordinary starters and applicants.
const FOUNDER_BASE: u64 = 1 << 32;
// Professionals have files in the same register, with badges of their own.
const STAFF_BASE: u64 = 2 << 32;
pub const SERA: SoldierId = SoldierId(FOUNDER_BASE + 1);
pub const TOMAS: SoldierId = SoldierId(FOUNDER_BASE + 2);
pub const IMANI: SoldierId = SoldierId(FOUNDER_BASE + 3);
pub const REN: SoldierId = SoldierId(FOUNDER_BASE + 4);
pub const CASS: SoldierId = SoldierId(FOUNDER_BASE + 5);
pub const VALE: SoldierId = SoldierId(FOUNDER_BASE + 6);
pub const FOUNDERS: [&str; FIELD_SIZE] = ["Sera", "Tomas", "Imani", "Ren", "Cass", "Vale"];
impl SoldierId {
    /// The applicant for `profession` in one round of applications.
    pub(crate) fn professional(round: u64, profession: Profession) -> Self {
        let kinds = Profession::ALL.len() as u64;
        Self(STAFF_BASE + round * kinds + profession as u64 + 1)
    }
    /// The place in the order of professional applications, from 0.
    fn application(self) -> Option<u64> {
        self.0.checked_sub(STAFF_BASE + 1)
    }
    pub fn founder(self) -> Option<usize> {
        let index = usize::try_from(self.0.checked_sub(FOUNDER_BASE + 1)?).ok()?;
        (index < FOUNDERS.len()).then_some(index)
    }
    // Service IDs index these names in order. Append new names to keep existing files stable.
    const NAMES: [&str; 48] = [
        "Mara", "Ivo", "Nell", "Sol", "Rin", "Tavi", "Ada", "Kit", "Juno", "Basil", "Uma", "Teo",
        "Anja", "Karim", "Yui", "Arjun", "Shirin", "Cian", "Jiho", "Rania", "Nikos", "Freya",
        "Samir", "Kavya", "Salma", "Minh", "Lucia", "Oskar", "Lani", "Rami", "Aki", "Mads", "Jian",
        "Bruna", "Minho", "Edda", "Jules", "Yating", "Petra", "Kenji", "Rhys", "Xinyi", "Jiwon",
        "Eero", "Pilar", "Wei", "Nao", "Radu",
    ];
    /// Names of professionals, shared with no agent. Append new ones, as above.
    const STAFF_NAMES: [&str; 24] = [
        "Idris", "Odile", "Hana", "Marek", "Ines", "Tariq", "Greta", "Femi", "Noor", "Viktor",
        "Leila", "Anselm", "Priya", "Emil", "Zola", "Haruto", "Marta", "Kofi", "Sunniva", "Dev",
        "Celeste", "Yusuf", "Ngaio", "Tomasz",
    ];
    pub fn file_number(self) -> String {
        if let Some(n) = self.application() {
            return format!("P{:03}", n + 1);
        }
        match self.founder() {
            Some(i) => format!("F{:03}", i + 1),
            None => format!("{:04}", self.0),
        }
    }
    pub fn given_name(self) -> &'static str {
        if let Some(i) = self.founder() {
            return FOUNDERS[i];
        }
        if let Some(n) = self.application() {
            return Self::STAFF_NAMES[(n % Self::STAFF_NAMES.len() as u64) as usize];
        }
        Self::NAMES[(self.0.saturating_sub(1) % Self::NAMES.len() as u64) as usize]
    }
    pub fn name(self) -> String {
        let name = self.given_name();
        if self.founder().is_some()
            || self.application().is_some()
            || self.0 <= Self::NAMES.len() as u64
        {
            name.into()
        } else {
            format!("{name} {}", self.0)
        }
    }
}

/// Percentage points earned separately for each specialised action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Proficiency {
    pub quick: u8,
    pub aimed: u8,
    pub guard: u8,
}

impl Proficiency {
    pub fn bonus(self, mode: crate::ranged::ShotMode) -> u8 {
        use crate::ranged::ShotMode;
        match mode {
            ShotMode::Quick => self.quick,
            ShotMode::Aimed => self.aimed,
            ShotMode::Standard | ShotMode::Sidearm => 0,
        }
    }

    /// A prepaid reaction has no voluntary shot mode.
    pub(crate) fn record(&mut self, mode: Option<crate::ranged::ShotMode>) {
        use crate::ranged::ShotMode;
        let points = match mode {
            Some(ShotMode::Quick) => &mut self.quick,
            Some(ShotMode::Aimed) => &mut self.aimed,
            Some(ShotMode::Standard | ShotMode::Sidearm) => return,
            None => &mut self.guard,
        };
        *points = points.saturating_add(1).min(PROFICIENCY_PER_MISSION);
    }

    fn trained(self, earned: Self) -> Self {
        let gain = |base: u8, points: u8| {
            base.saturating_add(points.min(PROFICIENCY_PER_MISSION))
                .min(PROFICIENCY_CAP)
        };
        Self {
            quick: gain(self.quick, earned.quick),
            aimed: gain(self.aimed, earned.aimed),
            guard: gain(self.guard, earned.guard),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Soldier {
    pub id: SoldierId,
    pub aim: u8,
    pub reflex: u8,
    pub toughness: u8,
    pub proficiency: Proficiency,
    pub knacks: Knacks,
    pub endurance: crate::ap::Endurance,
    /// A qualifying hit toward the next point carries across debriefs.
    pub credit: u8,
    /// The same towards the next point of Reflex.
    pub reflex_credit: u8,
    /// Has muscle grafts (research H6). For good.
    pub grafted: bool,
}
impl Soldier {
    pub(crate) fn green(id: u64) -> Self {
        Self {
            id: SoldierId(id),
            aim: 0,
            reflex: 0,
            toughness: 0,
            proficiency: Proficiency::default(),
            knacks: Knacks::default(),
            endurance: Default::default(),
            credit: 0,
            reflex_credit: 0,
            grafted: false,
        }
    }
    /// With `drilled`, a hit counts double until Aim reaches half its cap, and so does a
    /// mission survived for Toughness (ADR 0029). The mission limits still hold.
    fn veteran(mut self, hits: u8, drilled: bool) -> Self {
        (self.aim, self.credit) = AIM_COURSE.train(self.aim, self.credit, hits, drilled);
        let green = drilled && self.toughness < TOUGHNESS_CAP / 2;
        let survived = if green { GREEN_MULTIPLIER } else { 1 };
        self.toughness = (self.toughness + survived).min(TOUGHNESS_CAP);
        self
    }
    fn quickened(mut self, reflexes: u8, drilled: bool) -> Self {
        (self.reflex, self.reflex_credit) =
            REFLEX_COURSE.train(self.reflex, self.reflex_credit, reflexes, drilled);
        self
    }
}

/// How deeds in the field become points of one stat.
struct Course {
    deeds_per_point: u8,
    per_mission: u8,
    cap: u8,
}
const AIM_COURSE: Course = Course {
    deeds_per_point: AIM_HITS_PER_POINT,
    per_mission: AIM_PER_MISSION,
    cap: AIM_CAP,
};
const REFLEX_COURSE: Course = Course {
    deeds_per_point: REFLEXES_PER_POINT,
    per_mission: REFLEX_PER_MISSION,
    cap: REFLEX_CAP,
};
impl Course {
    /// The stat and its credit after one mission. Reaching a limit discards the credit.
    fn train(&self, stat: u8, mut credit: u8, deeds: u8, drilled: bool) -> (u8, u8) {
        let limit = self.per_mission.min(self.cap.saturating_sub(stat));
        let mut gained = 0;
        for _ in 0..deeds {
            if gained >= limit {
                break;
            }
            let green = drilled && 2 * (stat + gained) < self.cap;
            credit += if green { GREEN_MULTIPLIER } else { 1 };
            gained += credit / self.deeds_per_point;
            credit %= self.deeds_per_point;
        }
        if gained >= limit {
            credit = 0;
        }
        (stat + gained.min(limit), credit)
    }
}

/// What deeds an attempt counts, oldest rules first. Each stage keeps what came before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Growth {
    Original,
    Proficiency,
    Knacks,
    Spotting,
    Specialists,
    Fieldcraft,
    Streetcraft,
    Talents,
    Reflexes,
    Veterans,
    UncannyDeeds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lineup {
    slots: [Option<Soldier>; FIELD_SIZE],
    growth: Growth,
    pairs: [u8; 15],
    /// `None` for a dispatch from before loadouts, where every agent had the same issue.
    loadouts: Option<[Loadout; FIELD_SIZE]>,
    briefing: Briefing,
}
impl Lineup {
    /// The authored search. `Party::Six` leaves a vacant seat in the middle.
    pub(crate) fn founders(party: Party) -> Self {
        Self {
            slots: party
                .seats(true)
                .map(|badge| badge.map(|id| Soldier::green(id.0))),
            pairs: [0; 15],
            growth: Growth::Specialists,
            loadouts: None,
            briefing: Briefing::default(),
        }
    }
    pub(crate) fn seats(self) -> impl Iterator<Item = (UnitId, Soldier)> {
        self.slots
            .into_iter()
            .enumerate()
            .filter_map(|(i, s)| Some((UnitId(i as u16 + 1), s?)))
    }

    pub(crate) fn study() -> Self {
        let mut scout = Soldier::green(1);
        for _ in 0..Knack::Spotter.threshold() {
            scout.knacks.record(Knack::Spotter);
        }
        Self {
            slots: [Some(scout), Some(Soldier::green(2)), None, None, None, None],
            pairs: [0; 15],
            growth: Growth::Spotting,
            loadouts: None,
            briefing: Briefing::default(),
        }
    }

    pub fn checked<const N: usize>(entries: [Option<Soldier>; N]) -> Option<Self> {
        let mut slots = [None; FIELD_SIZE];
        slots.get_mut(..N)?.copy_from_slice(&entries);
        let n = slots.iter().flatten().count();
        if n == 0 {
            return None;
        }
        for (i, slot) in slots[..n].iter().enumerate() {
            let s = (*slot)?;
            if s.id.0 == 0
                || s.aim > AIM_CAP
                || s.reflex > REFLEX_CAP
                || s.toughness > TOUGHNESS_CAP
                || s.proficiency
                    .quick
                    .max(s.proficiency.aimed)
                    .max(s.proficiency.guard)
                    > PROFICIENCY_CAP
                || (s.endurance.returns() != 0 && !s.knacks.veteran)
                || s.credit >= AIM_HITS_PER_POINT
                || s.reflex_credit >= REFLEXES_PER_POINT
                || slots[..i].iter().flatten().any(|other| other.id == s.id)
            {
                return None;
            }
        }
        Some(Self {
            slots,
            pairs: [0; 15],
            growth: Growth::UncannyDeeds,
            loadouts: None,
            briefing: Briefing::default(),
        })
    }
    pub fn tracks_proficiency(self) -> bool {
        self.growth != Growth::Original
    }
    fn outfitted(mut self, members: &[Member]) -> Self {
        let loadout = |s: Option<Soldier>| {
            members
                .iter()
                .find(|m| s.is_some_and(|s| s.id == m.soldier.id))
                .map_or_else(Loadout::default, |m| m.loadout)
        };
        self.loadouts = Some(self.slots.map(loadout));
        self
    }
    /// Restore the loadouts of a recorded dispatch, in deployment order.
    pub fn with_loadouts(mut self, loadouts: [Loadout; FIELD_SIZE]) -> Self {
        self.loadouts = Some(loadouts);
        self
    }
    /// Dispatches from before belts carried nothing on them.
    pub fn pre_belts(mut self) -> Self {
        self.loadouts = self.loadouts.map(|all| all.map(Loadout::without_belt));
        self
    }
    pub fn has_belts(self) -> bool {
        self.seats()
            .filter_map(|(id, _)| self.loadout(id))
            .any(|l| l != l.without_belt())
    }
    /// Dispatches from before loadouts keep the standard issue.
    pub fn pre_loadouts(mut self) -> Self {
        self.loadouts = None;
        self
    }
    /// Send the squad out with this finished research.
    pub fn briefed(mut self, briefing: Briefing) -> Self {
        self.briefing = briefing;
        self
    }
    pub fn briefing(self) -> Briefing {
        self.briefing
    }
    pub fn has_loadouts(self) -> bool {
        self.loadouts.is_some()
    }
    pub fn loadout(self, id: UnitId) -> Option<Loadout> {
        self.at(id)?;
        self.loadouts?
            .get(usize::from(id.0.checked_sub(1)?))
            .copied()
    }
    /// Before explicit squad selection, dispatch took the first four ready agents.
    pub(crate) fn pre_selection(mut self) -> Self {
        self.slots[LEGACY_FIELD_SIZE..].fill(None);
        self.pre_loadouts()
    }
    pub fn tracks_knacks(self) -> bool {
        self.growth >= Growth::Knacks
    }
    pub fn tracks_spotting(self) -> bool {
        self.growth >= Growth::Spotting
    }
    pub fn tracks_specialists(self) -> bool {
        self.growth >= Growth::Specialists
    }
    /// Whether deeds count towards `Knack::FIELDCRAFT`.
    pub fn tracks_fieldcraft(self) -> bool {
        self.growth >= Growth::Fieldcraft
    }
    /// Whether deeds count towards `Knack::STREETCRAFT`.
    pub fn tracks_streetcraft(self) -> bool {
        self.growth >= Growth::Streetcraft
    }
    /// Whether this attempt counts deeds towards `k` at all.
    pub fn counts(self, k: Knack) -> bool {
        match k {
            Knack::Quickdraw | Knack::Sentinel | Knack::Medic | Knack::Usher => {
                self.tracks_knacks()
            }
            Knack::Spotter => self.tracks_spotting(),
            Knack::Deadeye | Knack::Anatomist => self.tracks_specialists(),
            _ if Knack::FIELDCRAFT.contains(&k) => self.tracks_fieldcraft(),
            _ if Knack::STREETCRAFT.contains(&k) => self.tracks_streetcraft(),
            _ => self.tracks_talents() && !k.shared(),
        }
    }
    pub fn tracks_talents(self) -> bool {
        self.growth >= Growth::Talents
    }
    /// Personal press credit, Veteran slots and AP training arrived together.
    pub fn tracks_veterans(self) -> bool {
        self.growth >= Growth::Veterans
    }

    /// Additional ways to learn Cold Reader, Matador and Undertow.
    pub fn tracks_uncanny_deeds(self) -> bool {
        self.growth >= Growth::UncannyDeeds
    }

    pub fn pre_uncanny_deeds(mut self) -> Self {
        self.growth = self.growth.min(Growth::Veterans);
        self
    }

    pub fn pre_veterans(mut self) -> Option<Self> {
        if self
            .members()
            .any(|s| s.endurance.returns() != 0 || s.knacks.uncanny() > UNCANNY_CAP)
        {
            return None;
        }
        self.growth = self.growth.min(Growth::Reflexes);
        Some(self)
    }

    /// Whether Guard hits and enemy melee misses count towards Reflex.
    pub fn tracks_reflexes(self) -> bool {
        self.growth >= Growth::Reflexes
    }
    /// Attempts from before Reflex grew in the field.
    pub fn pre_reflexes(mut self) -> Option<Self> {
        self = self.pre_veterans()?;
        if self.members().any(|s| s.reflex_credit != 0) {
            return None;
        }
        self.growth = self.growth.min(Growth::Talents);
        Some(self)
    }
    pub fn pre_talents(mut self) -> Option<Self> {
        self = self.pre_reflexes()?;
        if self.practised(&Knack::TALENTS) || self.pairs != [0; 15] {
            return None;
        }
        self.growth = self.growth.min(Growth::Streetcraft);
        Some(self)
    }
    fn practised(self, set: &[Knack]) -> bool {
        self.members()
            .any(|s| set.iter().any(|&k| s.knacks.count(k) != 0))
    }
    /// Attempts from before the third set of knacks. Those with older rules stay as they are.
    pub fn pre_streetcraft(mut self) -> Option<Self> {
        self = self.pre_talents()?;
        if self.practised(&Knack::STREETCRAFT) {
            return None;
        }
        self.growth = self.growth.min(Growth::Fieldcraft);
        Some(self)
    }
    /// The same for the second set.
    pub fn pre_fieldcraft(mut self) -> Option<Self> {
        self = self.pre_streetcraft()?;
        if self.practised(&Knack::FIELDCRAFT) {
            return None;
        }
        self.growth = self.growth.min(Growth::Specialists);
        Some(self)
    }
    pub fn pre_specialists(mut self) -> Option<Self> {
        self = self.pre_fieldcraft()?;
        if self
            .members()
            .any(|s| s.knacks.count(Knack::Deadeye) != 0 || s.knacks.count(Knack::Anatomist) != 0)
        {
            return None;
        }
        self.growth = Growth::Spotting;
        Some(self)
    }
    pub fn pre_spotting(mut self) -> Option<Self> {
        self = self.pre_specialists()?;
        if self.members().any(|s| s.knacks.count(Knack::Spotter) != 0) {
            return None;
        }
        self.growth = Growth::Knacks;
        Some(self)
    }
    pub fn pre_knacks(mut self) -> Option<Self> {
        if self
            .members()
            .any(|s| Knack::ALL.into_iter().any(|k| s.knacks.count(k) != 0))
        {
            return None;
        }
        self.growth = Growth::Proficiency;
        Some(self)
    }
    /// Original staffed attempts keep their hash and never earn retroactive bonuses.
    pub fn pre_proficiency(mut self) -> Option<Self> {
        if self
            .members()
            .any(|s| s.proficiency != Proficiency::default())
        {
            return None;
        }
        self = self.pre_knacks()?;
        self.growth = Growth::Original;
        Some(self)
    }
    pub fn members(self) -> impl Iterator<Item = Soldier> {
        self.slots.into_iter().flatten()
    }
    pub fn at(self, id: UnitId) -> Option<Soldier> {
        *self.slots.get(usize::from(id.0.checked_sub(1)?))?
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub soldier: Soldier,
    pub ready_day: u64,
    /// Kept between missions (ADR 0024).
    pub loadout: Loadout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roster {
    partners: partners::History,
    seed: u64,
    members: Vec<Member>,
    missing: Vec<(Soldier, DistrictId)>,
    losses: u64,
    next: u64,
    /// Founders who have not joined yet, in the order they apply (ADR 0054).
    founders: VecDeque<SoldierId>,
}
impl Default for Roster {
    fn default() -> Self {
        Self::new(crate::city::PROTOTYPE_SEED)
    }
}
impl Roster {
    pub(crate) fn founders(seed: u64, party: Party) -> Self {
        Self {
            founders: match party {
                Party::Four => [REN, CASS].into(),
                Party::Six => VecDeque::new(),
            },
            members: Lineup::founders(party)
                .members()
                .map(|soldier| Member {
                    soldier,
                    ready_day: 1,
                    loadout: Loadout::default(),
                })
                .collect(),
            ..Self::new(seed)
        }
    }

    pub(crate) fn new(seed: u64) -> Self {
        let members = (1..=STARTING_AGENTS as u64)
            .map(|id| Member {
                soldier: Soldier::green(id),
                ready_day: 1,
                loadout: Loadout::default(),
            })
            .collect();
        Self {
            seed,
            members,
            partners: Default::default(),
            missing: vec![],
            losses: 0,
            next: STARTING_AGENTS as u64 + 1,
            founders: VecDeque::new(),
        }
    }
    /// Fixed pre-service facts, independent of dispatch position and growth.
    pub fn biography(&self, id: SoldierId) -> Biography {
        personnel::biography(self.seed, id)
    }
    pub(crate) fn member_mut(&mut self, id: SoldierId) -> Option<&mut Member> {
        self.members.iter_mut().find(|m| m.soldier.id == id)
    }
    pub(crate) fn transfer_in(&mut self, soldier: Soldier, day: u64) {
        self.members.push(Member {
            soldier,
            ready_day: day,
            loadout: Loadout::default(),
        });
    }
    pub(crate) fn lost_in_ward(&mut self, id: SoldierId) {
        if self.transfer_out(id).is_some() {
            self.losses = self.losses.saturating_add(1);
        }
    }
    pub(crate) fn transfer_out(&mut self, id: SoldierId) -> Option<Soldier> {
        let i = self.members.iter().position(|m| m.soldier.id == id)?;
        Some(self.members.remove(i).soldier)
    }
    pub fn members(&self) -> &[Member] {
        &self.members
    }
    pub fn losses(&self) -> u64 {
        self.losses
    }
    /// Agents fit for duty on `day`.
    pub fn ready(&self, day: u64) -> impl Iterator<Item = Soldier> {
        let fit = self.members.iter().filter(move |m| m.ready_day <= day);
        fit.map(|m| m.soldier)
    }
    pub fn lineup(&self, day: u64) -> Option<Lineup> {
        let mut ready = self.ready(day);
        Lineup::checked::<FIELD_SIZE>(std::array::from_fn(|_| ready.next()))
            .map(|l| l.outfitted(&self.members).with_history(self))
    }
    pub(crate) fn selected(&self, day: u64, ids: &[SoldierId]) -> Option<Lineup> {
        let mut slots = [None; FIELD_SIZE];
        for (i, &id) in ids.iter().enumerate() {
            let member = self
                .members
                .iter()
                .find(|m| m.soldier.id == id && m.ready_day <= day)?;
            *slots.get_mut(i)? = Some(member.soldier);
        }
        Lineup::checked(slots).map(|l| l.outfitted(&self.members).with_history(self))
    }
    /// Swap `item` into its slot. The old item goes back to the stores. False if the agent
    /// is unknown. The campaign checks the stores.
    pub(crate) fn equip(&mut self, id: SoldierId, item: Item) -> bool {
        let Some(member) = self.members.iter_mut().find(|m| m.soldier.id == id) else {
            return false;
        };
        member.loadout = member.loadout.with(item);
        true
    }
    /// Take a ready agent off duty for the operation. False if they cannot have it.
    pub(crate) fn graft(&mut self, id: SoldierId, day: u64) -> bool {
        let fit = |m: &&mut Member| m.soldier.id == id && !m.soldier.grafted && m.ready_day <= day;
        let Some(member) = self.members.iter_mut().find(fit) else {
            return false;
        };
        member.soldier.grafted = true;
        member.ready_day = day.saturating_add(GRAFT_DAYS);
        true
    }
    /// The next applicant. Founders who have not joined yet apply first, with the same
    /// record as those who have.
    pub fn candidate(&self, day: u64) -> Option<Soldier> {
        self.applicant(day, day >= EXPERIENCED_RECRUIT_DAY)
    }
    pub(crate) fn applicant(&self, day: u64, experienced: bool) -> Option<Soldier> {
        if let Some(id) = self.founders.front() {
            return (self.members.len() < ROSTER_LIMIT).then(|| Soldier::green(id.0));
        }
        self.candidate_id(day)
            .map(|id| personnel::applicant(self.seed, id, experienced))
    }
    pub(crate) fn legacy_candidate(&self, day: u64) -> Option<Soldier> {
        self.candidate_id(day).map(|id| Soldier::green(id.0))
    }
    fn candidate_id(&self, day: u64) -> Option<SoldierId> {
        let id = self.next.max(day.checked_add(STARTING_AGENTS as u64)?);
        (id < FOUNDER_BASE && self.members.len() < ROSTER_LIMIT).then_some(SoldierId(id))
    }
    pub(crate) fn enlist(&mut self, soldier: Soldier, day: u64) {
        // A founder's badge is outside the numbers that applicants draw from.
        if self.founders.front() == Some(&soldier.id) {
            self.founders.pop_front();
        } else {
            self.next = soldier.id.0 + 1;
        }
        self.members.push(Member {
            soldier,
            ready_day: day,
            loadout: Loadout::default(),
        });
    }
    /// Agents in the infirmary until `day`, in roster order.
    pub(crate) fn recovering_until(&self, day: u64) -> Vec<SoldierId> {
        let members = self.members.iter().filter(|m| m.ready_day == day);
        members.map(|m| m.soldier.id).collect()
    }
    /// Shorten one agent's stay.
    pub(crate) fn hasten(&mut self, id: SoldierId, days: u64) {
        if let Some(m) = self.members.iter_mut().find(|m| m.soldier.id == id) {
            m.ready_day = m.ready_day.saturating_sub(days);
        }
    }
    /// Whether anyone will still be in the infirmary tomorrow.
    pub(crate) fn anyone_recovering(&self, day: u64) -> bool {
        let tomorrow = day.saturating_add(1);
        self.members.iter().any(|m| m.ready_day > tomorrow)
    }
    /// Have everyone fit tomorrow.
    pub(crate) fn heal_overnight(&mut self, day: u64) {
        for m in &mut self.members {
            m.ready_day = m.ready_day.min(day.saturating_add(1));
        }
    }
    pub fn missing(&self) -> &[(Soldier, DistrictId)] {
        &self.missing
    }
    pub fn recovery_target(&self, district: DistrictId) -> Option<SoldierId> {
        self.missing
            .iter()
            .find(|(_, d)| *d == district)
            .map(|(s, _)| s.id)
    }
    pub(crate) fn recognise_veteran(&mut self, id: SoldierId) {
        if let Some(member) = self.members.iter_mut().find(|m| m.soldier.id == id) {
            member.soldier.knacks.veteran = true;
        }
    }
    pub(crate) fn settle(
        &mut self,
        returns: &[Service],
        day: u64,
        district: DistrictId,
        field: Option<&FieldReport>,
    ) -> bool {
        if let Some(f) = field {
            if f.agents.len() != returns.len()
                || f.agents.iter().zip(returns).any(|((_, fate), service)| {
                    service.after.is_some() != matches!(fate, Fate::Extracted | Fate::Recovered)
                })
                || f.survivor.map(|(id, _)| id) != self.recovery_target(district)
            {
                return false;
            }
            if let Some((id, fate)) = f.survivor
                && fate != Fate::Missing
                && let Some(i) = self.missing.iter().position(|(s, _)| s.id == id)
            {
                let (soldier, _) = self.missing.remove(i);
                if fate == Fate::Dead {
                    self.losses += 1;
                } else {
                    // Hiring limits never prevent a colleague coming home.
                    let order = |id: SoldierId| (id.founder().is_none(), id.0);
                    let slot = self
                        .members
                        .iter()
                        .position(|m| order(m.soldier.id) > order(id))
                        .unwrap_or(self.members.len());
                    self.members.insert(
                        slot,
                        Member {
                            soldier,
                            ready_day: day + 1 + RECOVERY_DAYS,
                            loadout: Loadout::default(),
                        },
                    );
                }
            }
            for ((_, fate), r) in f.agents.iter().zip(returns) {
                if *fate == Fate::Missing {
                    self.missing.push((r.before, district));
                }
            }
        }
        self.file_pairs(returns);
        self.members.retain_mut(|member| {
            let Some(r) = returns.iter().find(|r| r.before.id == member.soldier.id) else {
                return true;
            };
            let Some(soldier) = r.after else {
                if !self.missing.iter().any(|(s, _)| s.id == r.before.id) {
                    self.losses += 1;
                }
                return false;
            };
            member.soldier = soldier;
            member.ready_day = day + 1 + if r.wounded { RECOVERY_DAYS } else { 0 };
            true
        });
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Service {
    joint: Option<[[u8; 5]; FIELD_SIZE]>,
    before: Soldier,
    after: Option<Soldier>,
    wounded: bool,
}
impl Service {
    pub fn before(self) -> Soldier {
        self.before
    }
    pub fn after(self) -> Option<Soldier> {
        self.after
    }
    pub fn wounded(self) -> bool {
        self.wounded
    }
    pub fn returned(before: Soldier, hits: u8, wounded: bool) -> Self {
        Self::returned_with_practice(before, hits, wounded, Proficiency::default())
    }
    pub fn returned_with_practice(
        before: Soldier,
        hits: u8,
        wounded: bool,
        earned: Proficiency,
    ) -> Self {
        Self::trained(before, hits, wounded, earned, false)
    }
    fn trained(
        before: Soldier,
        hits: u8,
        wounded: bool,
        earned: Proficiency,
        drilled: bool,
    ) -> Self {
        let mut after = before.veteran(hits, drilled);
        after.proficiency = before.proficiency.trained(earned);
        Self {
            before,
            joint: None,
            after: Some(after),
            wounded,
        }
    }
}
pub(crate) fn report(b: &Battle) -> Vec<Service> {
    let (Some(lineup), Some(outcome)) = (b.lineup(), b.outcome()) else {
        return vec![];
    };
    lineup
        .seats()
        .map(|(id, before)| {
            let returning = if b.extraction_enabled() {
                b.safe_agent(id)
                    .or_else(|| b.unit(id).filter(|_| b.holds_field()))
            } else {
                b.unit(id)
                    .filter(|u| u.down().is_none() || outcome == Outcome::SquadWon)
            };
            match returning {
                Some(u) => {
                    let drilled = lineup.briefing().has(Project::Training);
                    let mut service =
                        Service::trained(before, u.hits(), u.was_downed(), u.practice(), drilled);
                    if lineup.tracks_talents() {
                        service.joint = Some(b.pair_report(id));
                    }
                    if let Some(after) = &mut service.after {
                        if u.trained_endurance() {
                            after.endurance = before.endurance.trained();
                        }
                        if lineup.tracks_reflexes() {
                            *after = after.quickened(u.reflexes(), drilled);
                        }
                        after.knacks = u.pending_knacks();
                        for k in b.closing_deeds(u) {
                            after.knacks.record(k);
                        }
                        // A historical attempt used one slot. Keep present eligibility at HQ.
                        after.knacks.veteran = before.knacks.veteran;
                    }
                    service
                }
                None => Service {
                    before,
                    joint: None,
                    after: None,
                    wounded: false,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
