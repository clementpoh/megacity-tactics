//! Civilians and witnesses (design doc, "Witnesses, collateral and civilians").
//!
//! Civilians are not in the initiative round. They act together in one civilian phase
//! at the end of each round (ADR 0003), so a long crowd never drags the turn order.
//! A civilian becomes a witness when it sees a horror event by the same rule as units
//! (`fog::sees`: line of sight within `fog::SIGHT_RADIUS`, on its level). In the prototype
//! a visible Silt or turned Window creates a witness; horror tech and rule-breaking
//! effects come later. Ordinary gunfire never makes a witness.
//!
//! Prototype rules, provisional until playtesting (ADR 0008, amended):
//! - A civilian within `FLEE_RADIUS` tiles of a hazard (fire, electrified water or
//!   flood water) on its level flees on its own, with no order and no AP, and keeps
//!   fleeing until it leaves the map. A civilian that becomes a witness flees the same
//!   way (ADR 0008, review). Otherwise it stays unless ordered to evacuate.
//! - Violence and noise frighten bystanders (ADR 0025): a staying bystander who sees an
//!   act of violence (`Act::seen`), or is within its hearing radius (`Noise::radius`,
//!   counting `LEVEL_NOISE` tiles per level), flees. Fear only changes how a civilian
//!   moves; it never makes a witness. An unturned Window ignores violence, noise and
//!   panic, but still flees hazards.
//! - A frightened civilian remembers the cell it fled from (`Civilian::fear`) and heads
//!   for the nearest exit that is not closer to that cell than it is, or the nearest exit
//!   if every one is closer.
//! - Panic spreads: a staying bystander who can see, within `PANIC_RADIUS`, a civilian
//!   that started fleeing before this civilian phase becomes afraid of the same cell, and
//!   starts fleeing in the next phase. So a scare spreads one ring per round.
//! - A fleeing or evacuating civilian walks up to `CIVILIAN_STEPS` tiles per civilian
//!   phase along a shortest route (`path::neighbours`) to the nearest reachable exit
//!   (`TileGrid::is_exit`), and leaves the map from the exit tile. It never enters a
//!   hazard cell, a unit's tile or another civilian's tile. Ties between exits break on
//!   the lowest cell (level, then row, then column).
//! - With no exit reachable, it hides behind the nearest cover from what it fears
//!   (`hiding`). With none of that either, it steps away from the danger, or stays.
//! - Someone already standing in a hazard takes the shortest way out of it, through
//!   water before fire, and then flees as usual (`breakout`, ADR 0028). Only someone
//!   already in fire or live water runs through more of either. The press step out the
//!   same way, then go back to filming.
//! - Every `scrutiny::FLED_PER_SCRUTINY` bystanders who flee off the map draw scrutiny
//!   (ADR 0028). People the squad sent out do not.
//! - Witnessing is permanent: leaving the map does not unsee anything.
//! - Casualties keep their tile and skip the civilian phase until they recover or die.
//!
//! The press (ADR 0012, provisional): once a mission's scrutiny reaches
//! `SimState::press_threshold`, a news crew of `PRESS_CREW` civilians is dispatched, and
//! `scrutiny::press_travel` rounds later it arrives on the free exits nearest the chaos. Press never flee and take no orders. In each civilian phase
//! they walk up to `CIVILIAN_STEPS` tiles toward the nearest chaos (a hazard cell or a
//! unit) and stop within `PRESS_STANDOFF` tiles of it on its level. They witness like
//! anyone else, so steam blocks their view, but a press witness counts `PRESS_WEIGHT`
//! times in the cover-up (`Civilian::witness_weight`).

mod breakout;
mod encoding;
mod health;
mod hiding;
pub use health::CIVILIAN_HP;
use health::Health;
pub use hiding::HIDE_CLEARANCE;

use std::collections::{BTreeSet, VecDeque};

use crate::fog::sees;
use crate::grid::{FactionId, GridPos, Surface, TileGrid};
use crate::path::{corner_blocked, neighbours};
use crate::turn::UnitId;

/// Reach of a public address terminal on its floor.
pub const ADDRESS_RADIUS: u16 = 6;
/// How far a crash (a wall, prop or floor broken; a main or conduit bursting) is heard.
pub const CRASH_RADIUS: u16 = 6;
/// How far a shot is heard, hit or miss.
pub const GUNFIRE_RADIUS: u16 = 8;
/// How far an explosion (a gas line or tank, later grenades and charges) is heard.
pub const EXPLOSION_RADIUS: u16 = 12;
/// How far a suppressed shot is heard.
pub const MUFFLED_RADIUS: u16 = 3;
/// What one level of height difference counts as, in tiles, for hearing.
pub const LEVEL_NOISE: u16 = 4;
/// How far panic spreads from a civilian who starts fleeing, in tiles, in sight.
pub const PANIC_RADIUS: u16 = 3;

/// How loud an act is (ADR 0025).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Noise {
    /// Melee, or a part damaged but not broken: only seen, never heard.
    Quiet,
    /// A suppressed shot.
    Muffled,
    Crash,
    Gunfire,
    Explosion,
}

impl Noise {
    /// How far the act is heard, or `None` if it is quiet.
    pub fn radius(self) -> Option<u16> {
        match self {
            Noise::Quiet => None,
            Noise::Muffled => Some(MUFFLED_RADIUS),
            Noise::Crash => Some(CRASH_RADIUS),
            Noise::Gunfire => Some(GUNFIRE_RADIUS),
            Noise::Explosion => Some(EXPLOSION_RADIUS),
        }
    }
}

/// Something that happened that can frighten civilians (ADR 0025): where it happened, how
/// loud it was, and, for an act of violence, the cells whose sight frightens an onlooker
/// (the attacker and the target). An act with no `seen` cells is only heard, such as a
/// fire bringing down a stall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    pub at: GridPos,
    pub noise: Noise,
    pub seen: Vec<GridPos>,
}

/// Distance for hearing and for fleeing away: steps in x and y, plus `LEVEL_NOISE` per level.
pub fn noise_distance(a: GridPos, b: GridPos) -> u16 {
    distance(a, b).saturating_add(LEVEL_NOISE.saturating_mul(u16::from(a.z.abs_diff(b.z))))
}

/// Tiles an evacuating civilian walks in one civilian phase.
pub const CIVILIAN_STEPS: u8 = 2;
/// How close a hazard must be, in tiles on the same level, for a civilian to flee it.
pub const FLEE_RADIUS: u16 = 2;
/// AP a squad unit spends to order an adjacent civilian to evacuate.
pub const EVACUATE_AP: u8 = 1;
/// How many press civilians arrive when scrutiny calls them.
pub const PRESS_CREW: u16 = 2;
/// Press civilians get ids from here up, clear of the ids a map hands out.
pub const PRESS_FIRST_ID: u16 = 1000;
/// How far, in tiles on the same level, the press keeps back from the chaos. It approaches
/// to this gap and holds it, never closer (ADR 0012, provisional).
pub const PRESS_STANDOFF: u16 = 4;
/// How close the press comes to an agent it has agreed to follow.
pub const PRESS_FOLLOW: u16 = 2;
/// How many witnesses one press witness counts as: their footage reaches everyone.
pub const PRESS_WEIGHT: u32 = 2;

/// Identifies one civilian. Separate from `UnitId`, so a civilian can never be the
/// target of a unit command such as an attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilianId(pub u16);

/// Who a witness reports to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Affiliation {
    /// An ordinary citizen: what they see lowers citywide secrecy.
    Public,
    /// Faction personnel: they report to their faction, which learns part of the truth.
    Faction(FactionId),
}

/// Whether a civilian has seen a horror event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Awareness {
    Unaware,
    Witness,
}

/// Who a civilian is on the street, which decides how it moves and how much its
/// sighting costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Shoppers, passers-by and staff: they stay, flee hazards or evacuate.
    Bystander,
    /// A news crew (ADR 0012): heads for the chaos, takes no orders, and its sightings
    /// count double.
    Press,
}

/// What a civilian really is. A Window (ADR 0021) looks and acts like anyone else until
/// it turns into an enemy, so the view must not show this.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Nature {
    #[default]
    Human,
    /// Someone the sleeper sees through. It turns into an enemy at the start of the
    /// civilian phase after it first witnesses a horror (ADR 0021).
    Window,
}

/// What a civilian does in the civilian phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Staying,
    /// Ordered out by the squad.
    Evacuating,
    /// Running from fire, flooding, a horror it saw, or violence and noise, on its own
    /// (ADR 0008, ADR 0025).
    Fleeing,
    /// Told to stay out of sight (the Discretion knack). Violence and panic do not move
    /// them, but a hazard or a horror they see does.
    Sheltering,
}

/// One civilian. Fields are private: a civilian starts unaware and staying, and only
/// battle commands and the civilian phase change it (ADR 0006).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Civilian {
    id: CivilianId,
    pos: GridPos,
    affiliation: Affiliation,
    role: Role,
    nature: Nature,
    awareness: Awareness,
    movement: Movement,
    /// The cell this civilian keeps to while idle (ADR 0014). `None` for passers-by.
    home: Option<GridPos>,
    /// The cell a fleeing civilian ran from (ADR 0025): the act it noticed, the horror it
    /// saw, the nearest hazard, or the cell another fleeing civilian ran from.
    fear: Option<GridPos>,
    // Keep the selected destination, never a path through stale terrain.
    destination: Option<GridPos>,
    /// Started fleeing since the last civilian phase, so its panic still spreads.
    spreading: bool,
    /// Immune to the next ring of panic after a Steady Voice order.
    reassured: bool,
    carrier: Option<UnitId>,
    health: Health,
    burning: u8,
    /// Carries a pistol. A civilian never fires it (ADR 0021).
    armed: bool,
    /// Was hurt and then treated from a field medical pack.
    treated: bool,
    /// Served with a gag order: they saw it, and nobody will hear about it (ADR 0058).
    gagged: bool,
    /// Put on the floor by a crowd stunner, until the next civilian phase is over (ADR 0057).
    dazed: bool,
}

/// How far a shopper wanders from its home cell, in steps (ADR 0014, provisional).
pub const ROUTINE_RADIUS: u16 = 2;

impl Civilian {
    pub fn new(id: CivilianId, pos: GridPos, affiliation: Affiliation) -> Self {
        Self {
            id,
            pos,
            affiliation,
            role: Role::Bystander,
            nature: Nature::Human,
            awareness: Awareness::Unaware,
            movement: Movement::Staying,
            home: None,
            fear: None,
            destination: None,
            spreading: false,
            reassured: false,
            carrier: None,
            health: Health::Active(CIVILIAN_HP),
            burning: 0,
            treated: false,
            gagged: false,
            dazed: false,
            armed: false,
        }
    }

    /// A shopper: a civilian that keeps to `home` while idle (ADR 0014). It starts at `pos`,
    /// which is normally `home` itself, so it begins where its stall is.
    pub fn with_home(
        id: CivilianId,
        pos: GridPos,
        affiliation: Affiliation,
        home: GridPos,
    ) -> Self {
        Self {
            home: Some(home),
            ..Self::new(id, pos, affiliation)
        }
    }

    /// A member of a news crew. The press reports to the public.
    pub fn press(id: CivilianId, pos: GridPos) -> Self {
        Self {
            role: Role::Press,
            ..Self::new(id, pos, Affiliation::Public)
        }
    }

    /// The same civilian, with another nature: `Nature::Window` hides a Window in the crowd.
    pub fn with_nature(mut self, nature: Nature) -> Self {
        self.nature = nature;
        self
    }

    /// The same civilian, carrying a pistol.
    pub fn with_pistol(mut self) -> Self {
        self.armed = true;
        self
    }

    /// The gun it carries. The view shows this to anyone who can see the civilian, and it
    /// says nothing about their nature.
    pub fn weapon(&self) -> Option<crate::ranged::Weapon> {
        self.armed.then_some(crate::ranged::PISTOL)
    }

    pub fn nature(&self) -> Nature {
        self.nature
    }

    /// Where a shopper keeps to while idle, if it has a routine.
    pub fn home(&self) -> Option<GridPos> {
        self.home
    }

    pub fn id(&self) -> CivilianId {
        self.id
    }

    pub fn pos(&self) -> GridPos {
        self.pos
    }

    pub fn affiliation(&self) -> Affiliation {
        self.affiliation
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn awareness(&self) -> Awareness {
        self.awareness
    }

    /// How many witnesses this civilian counts as once it has seen a horror: 1, or
    /// `PRESS_WEIGHT` for the press. 0 while it is unaware, or once it is gagged.
    pub fn witness_weight(&self) -> u32 {
        if self.gagged {
            return 0;
        }
        match (self.awareness, self.role) {
            (Awareness::Unaware, _) => 0,
            (Awareness::Witness, Role::Bystander) => 1,
            (Awareness::Witness, Role::Press) => PRESS_WEIGHT,
        }
    }

    pub fn is_dazed(&self) -> bool {
        self.dazed
    }

    pub fn is_gagged(&self) -> bool {
        self.gagged
    }

    /// Whether there is something they could tell, and they are awake to be told not to.
    pub fn can_be_gagged(&self) -> bool {
        self.awareness == Awareness::Witness && !self.gagged && self.down().is_none()
    }

    pub fn movement(&self) -> Movement {
        self.movement
    }

    /// The cell this civilian is fleeing from, if it is frightened (ADR 0025).
    pub fn fear(&self) -> Option<GridPos> {
        self.fear
    }

    /// The exit this civilian is already walking toward, if one was chosen.
    pub fn destination(&self) -> Option<GridPos> {
        self.destination
    }

    /// Whether it started fleeing since the last civilian phase, so its panic will spread.
    pub fn is_spreading_panic(&self) -> bool {
        self.spreading
    }

    /// A staying bystander starts fleeing from `from`. The press never flee, and an
    /// evacuating or already fleeing civilian keeps its course.
    fn take_fright(&mut self, from: GridPos) {
        // Whoever scares someone out of their shelter has got past what the agent said.
        if self.movement == Movement::Sheltering {
            self.movement = Movement::Staying;
        }
        if self.down().is_none()
            && self.role == Role::Bystander
            && self.movement == Movement::Staying
        {
            self.movement = Movement::Fleeing;
            self.fear = Some(from);
            self.spreading = true;
        }
    }

    /// Whether violence and panic can frighten it: a staying human bystander. An unturned
    /// Window keeps its routine (ADR 0025, section 4).
    fn can_be_frightened(&self) -> bool {
        self.down().is_none()
            && self.carrier.is_none()
            && self.role == Role::Bystander
            && self.movement == Movement::Staying
            && self.nature == Nature::Human
    }
}

/// Why an evacuation order was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvacuateError {
    /// No civilian with that id is on the map (unknown, or already evacuated).
    NotPresent,
    AlreadyEvacuating,
    Down,
    /// The press takes no orders from the agency.
    Press,
}

/// Every civilian in a battle: those still on the map, and those who have left it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crowd {
    // Older dispatches reconsidered the exit at every step.
    pub(crate) persistent_exits: bool,
    // Older dispatches never looked for a hiding place (ADR 0025, amended).
    pub(crate) hides: bool,
    // Older dispatches kept people inside a hazard and never counted who fled (ADR 0028).
    pub(crate) unrest: bool,
    // Older dispatches gave up an exit when someone else leaving stood in the way.
    pub(crate) queues: bool,
    /// On the map, sorted by id so every phase processes them in the same order.
    present: Vec<Civilian>,
    /// Left the map by evacuating, in the order they left.
    evacuated: Vec<Civilian>,
    dead: Vec<Civilian>,
    // Walked off the map by a gang (ADR 0053). Missing, and not a witness anyone can find.
    taken: Vec<Civilian>,
    pub(crate) legacy_injuries: bool,
    // An injury still made news if the civilian later turned.
    injured_before_turning: usize,
    // Charge the deliberate increment once, even after evacuation or turning.
    deliberate: std::collections::BTreeSet<CivilianId>,
    // The agent the news crew agreed to follow (the Press Liaison knack).
    led_by: Option<UnitId>,
}

impl Crowd {
    pub(crate) fn infiltrate(&mut self) {
        if let Some(person) = self.present.iter_mut().find(|c| {
            c.can_be_frightened()
                && c.id != crate::objectives::STAFF
                && !crate::factions::CREW.contains(&c.id)
        }) {
            person.nature = Nature::Window;
        }
    }

    /// Give `count` residents a pistol, starting from one the seed picks. Whether they are
    /// a Window plays no part, so a gun is never a tell.
    pub(crate) fn arm_residents(&mut self, count: usize, seed: u64) {
        let mut residents: Vec<&mut Civilian> = self
            .present
            .iter_mut()
            .filter(|c| {
                c.role == Role::Bystander
                    && c.affiliation == Affiliation::Public
                    && c.down().is_none()
                    && c.id != crate::objectives::STAFF
                    && !crate::factions::CREW.contains(&c.id)
            })
            .collect();
        let Some(first) = seed
            .checked_rem(residents.len() as u64)
            .and_then(|n| usize::try_from(n).ok())
        else {
            return;
        };
        residents.rotate_left(first);
        for resident in residents.into_iter().take(count) {
            resident.armed = true;
        }
    }

    /// A crowd from a starting list. Duplicate ids and civilians sharing a tile with an
    /// earlier civilian keep the first one, so the crowd starts in a state the rules can
    /// reach.
    pub fn new(civilians: impl IntoIterator<Item = Civilian>) -> Self {
        let mut present: Vec<Civilian> = Vec::new();
        for c in civilians {
            if !present.iter().any(|p| p.id == c.id || p.pos == c.pos) {
                present.push(c);
            }
        }
        present.sort_by_key(|c| c.id);
        Self {
            present,
            persistent_exits: false,
            hides: false,
            unrest: false,
            queues: false,
            evacuated: Vec::new(),
            dead: Vec::new(),
            taken: Vec::new(),
            legacy_injuries: false,
            injured_before_turning: 0,
            deliberate: Default::default(),
            led_by: None,
        }
    }

    pub(crate) fn transfer_visitors(&mut self) {
        self.present
            .retain(|c| !crate::factions::CREW.contains(&c.id()));
    }

    pub(crate) fn keep_only(&mut self, stays: impl Fn(&Civilian) -> bool) {
        self.present.retain(stays);
    }

    /// Civilians still on the map, in id order.
    pub fn present(&self) -> &[Civilian] {
        &self.present
    }

    /// The exit this civilian would walk toward from where they stand: the one already
    /// chosen, or the nearest reachable exit. Ties break on the lowest cell.
    pub fn way_out(&self, grid: &TileGrid, id: CivilianId) -> Option<GridPos> {
        let person = self.get(id)?;
        if let Some(exit) = person.destination {
            return Some(exit);
        }
        let from = person.pos;
        let open = |q: GridPos| crate::path::is_standable(grid, q) || grid.is_exit(q);
        if grid.is_exit(from) {
            return Some(from);
        }
        route_to(grid, from, &open, &|q| grid.is_exit(q)).map(|(exit, _)| exit)
    }

    /// Civilians who have left the map, in the order they left.
    pub fn evacuated(&self) -> &[Civilian] {
        &self.evacuated
    }

    pub(crate) fn bystanders_safe(&self) -> usize {
        self.evacuated
            .iter()
            .filter(|c| c.role() == Role::Bystander)
            .count()
    }

    /// Every civilian, on the map or not, who has seen a horror event and can say so.
    pub fn witnesses(&self) -> impl Iterator<Item = &Civilian> + '_ {
        self.onlookers().filter(|c| !c.gagged)
    }

    /// `witnesses`, with whoever was served a gag order.
    pub(crate) fn onlookers(&self) -> impl Iterator<Item = &Civilian> + '_ {
        self.present
            .iter()
            .chain(&self.evacuated)
            .chain(&self.dead)
            .filter(|c| c.awareness == Awareness::Witness)
    }

    /// Put everyone on these cells on the floor for one civilian phase, unhurt. Returns how
    /// many fell.
    pub(crate) fn daze(&mut self, area: &[GridPos]) -> usize {
        let standing = self
            .present
            .iter_mut()
            .filter(|c| area.contains(&c.pos) && c.down().is_none());
        standing.map(|c| c.dazed = true).count()
    }

    /// Everyone who missed this civilian phase gets up.
    pub(crate) fn rise(&mut self) {
        for c in &mut self.present {
            c.dazed = false;
        }
    }

    pub(crate) fn gag(&mut self, id: CivilianId) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id) {
            c.gagged = true;
        }
    }

    pub fn get(&self, id: CivilianId) -> Option<&Civilian> {
        self.present.iter().find(|c| c.id == id)
    }

    pub(crate) fn occupies(&self, pos: GridPos) -> bool {
        self.present.iter().any(|c| c.pos == pos)
    }

    /// The agent the news crew has agreed to follow.
    pub fn led_by(&self) -> Option<UnitId> {
        self.led_by
    }

    pub(crate) fn follow_agent(&mut self, unit: Option<UnitId>) {
        self.led_by = unit;
    }

    pub(crate) fn order_evacuation(&mut self, id: CivilianId) -> Result<(), EvacuateError> {
        self.orderable(id)?.movement = Movement::Evacuating;
        Ok(())
    }

    /// Set a preferred exit. The ordinary route fallback still applies.
    pub(crate) fn direct_to(&mut self, id: CivilianId, exit: GridPos) {
        if let Some(c) = self.present.iter_mut().find(|c| c.id == id) {
            c.destination = Some(exit);
        }
    }

    /// Calm fleeing bystanders close enough to see the speaker. An immediate
    /// hazard can still send them running in the next civilian phase.
    pub(crate) fn calm(&mut self, grid: &TileGrid, from: GridPos) {
        for c in &mut self.present {
            if c.movement == Movement::Fleeing
                && c.down().is_none()
                && from.z == c.pos.z
                && distance(from, c.pos) <= 2
                && sees(grid, from, c.pos)
            {
                c.movement = Movement::Staying;
                c.reassured = true;
                c.fear = None;
                c.destination = None;
                c.spreading = false;
            }
        }
    }

    /// Someone who will do as the squad says.
    fn orderable(&mut self, id: CivilianId) -> Result<&mut Civilian, EvacuateError> {
        let c = self
            .present
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or(EvacuateError::NotPresent)?;
        if c.down().is_some() || c.carrier.is_some() {
            return Err(EvacuateError::Down);
        }
        if c.role == Role::Press {
            return Err(EvacuateError::Press);
        }
        if c.movement == Movement::Evacuating {
            return Err(EvacuateError::AlreadyEvacuating);
        }
        Ok(c)
    }

    /// Every civilian on the map who can see a horror event, within sight range
    /// (`fog::sees`), becomes a witness. A bystander who was staying put starts fleeing
    /// to an exit (ADR 0008, review); the press stays to film.
    /// A camera near one of `jammers` films nothing, so its crew are not witnesses yet
    /// (ADR 0024).
    pub(crate) fn notice(&mut self, grid: &TileGrid, horrors: &[GridPos], jammers: &[GridPos]) {
        for c in &mut self.present {
            if c.down().is_some() || c.awareness != Awareness::Unaware {
                continue;
            }
            if c.role == Role::Press && crate::battle::is_jammed(jammers, c.pos) {
                continue;
            }
            if let Some(h) = horrors.iter().find(|h| sees(grid, c.pos, **h)) {
                c.awareness = Awareness::Witness;
                // It runs away from the horror it saw (ADR 0025, section 3).
                c.take_fright(*h);
            }
        }
    }

    /// Violence and noise frighten staying bystanders (ADR 0025): one who can see an act's
    /// attacker or target, or is within its hearing radius, starts fleeing from it. The
    /// first act that frightens a civilian is the one it flees. Fear makes no witnesses.
    pub(crate) fn alarm(&mut self, grid: &TileGrid, acts: &[Act]) {
        if acts.is_empty() {
            return;
        }
        for c in &mut self.present {
            if !c.can_be_frightened() {
                continue;
            }
            let frightening = acts.iter().find(|act| {
                act.noise
                    .radius()
                    .is_some_and(|r| noise_distance(c.pos, act.at) <= r)
                    || act.seen.iter().any(|p| sees(grid, c.pos, *p))
            });
            if let Some(act) = frightening {
                c.take_fright(act.at);
            }
        }
    }

    /// Take every Window on the map that has witnessed a horror out of the crowd, in id
    /// order, so the battle can turn them into enemies (ADR 0021). A Window that left the
    /// map never turns.
    pub(crate) fn take_turning_windows(&mut self) -> Vec<Civilian> {
        let (turning, staying): (Vec<Civilian>, Vec<Civilian>) =
            self.present.drain(..).partition(|c| {
                c.down().is_none()
                    && c.nature == Nature::Window
                    && c.awareness == Awareness::Witness
            });
        self.injured_before_turning += turning.iter().filter(|c| c.is_hurt()).count();
        self.present = staying;
        turning
    }

    /// Put a civilian back on the map, keeping id order.
    pub(crate) fn return_civilian(&mut self, c: Civilian) {
        self.injured_before_turning = self
            .injured_before_turning
            .saturating_sub(usize::from(c.is_hurt()));
        self.present.push(c);
        self.present.sort_by_key(|c| c.id);
    }

    /// An evacuated or lost press crew has already arrived.
    pub fn has_press(&self) -> bool {
        self.present
            .iter()
            .chain(&self.evacuated)
            .chain(&self.dead)
            .any(|c| c.role == Role::Press)
    }

    /// Bring a news crew onto the map: up to `PRESS_CREW` press civilians, one on each
    /// free exit, nearest the chaos first (ties on the lowest cell). `units` are the
    /// units' cells, which count as chaos and as taken. Returns how many arrived; none
    /// arrive if every exit is taken, and the caller may try again later.
    pub(crate) fn admit_press(
        &mut self,
        grid: &TileGrid,
        units: &[GridPos],
        reserved: Option<GridPos>,
    ) -> u16 {
        let chaos = chaos(grid, units);
        let mut exits: Vec<GridPos> = grid
            .exits()
            .iter()
            .copied()
            .filter(|p| {
                Some(*p) != reserved
                    && !units.contains(p)
                    && !self.occupies(*p)
                    && !is_hazard(grid, *p)
            })
            .collect();
        exits.sort_by_key(|p| {
            let near = chaos
                .iter()
                .map(|c| distance(*c, *p).saturating_add(u16::from(c.z.abs_diff(p.z))))
                .min()
                .unwrap_or(u16::MAX);
            (near, p.z, p.y, p.x)
        });
        let mut arrived = 0u16;
        for pos in exits.into_iter().take(usize::from(PRESS_CREW)) {
            let id = CivilianId(PRESS_FIRST_ID.saturating_add(arrived));
            self.present.push(Civilian::press(id, pos));
            arrived = arrived.saturating_add(1);
        }
        self.present.sort_by_key(|c| c.id);
        arrived
    }

    /// The civilian phase: civilians near a hazard start fleeing, then every fleeing or
    /// evacuating civilian walks toward the nearest exit and leaves from it, the press
    /// walks toward the chaos, and idle shoppers keep to their stalls. `units` are the
    /// cells units stand on, and `guide` is where the agent leading the press stands.
    pub(crate) fn civilian_phase(
        &mut self,
        grid: &mut TileGrid,
        (units, guide): (&[GridPos], Option<GridPos>),
        escorts: &[(CivilianId, GridPos)],
        reserved: Option<GridPos>,
        alarmed: bool,
    ) {
        let unit_at = |p: GridPos| units.contains(&p);
        self.flee_hazards(grid);
        // Everyone who started fleeing before this phase spreads panic from where it was
        // when it started, which is where it stands now, before anyone moves.
        let panicking: Vec<(GridPos, GridPos)> = self
            .present
            .iter_mut()
            .filter_map(|c| {
                let spreading = std::mem::take(&mut c.spreading);
                c.fear.filter(|_| spreading).map(|f| (c.pos, f))
            })
            .collect();
        self.run_fleeing_and_evacuation(grid, &unit_at, escorts);
        self.run_shelter(grid, &unit_at);
        self.run_press(grid, units, guide, reserved);
        self.run_routines(grid, &unit_at);
        self.spread_panic(
            grid,
            &panicking,
            PANIC_RADIUS
                + if alarmed {
                    crate::pressure::PANIC_BONUS
                } else {
                    0
                },
        );
    }

    /// Panic spreads one ring per round (ADR 0025): a staying bystander who can see, within
    /// the current panic radius on its level, a cell where a civilian started fleeing becomes afraid
    /// of the same cell. It starts fleeing in the next civilian phase, and spreads from there.
    fn spread_panic(&mut self, grid: &TileGrid, panicking: &[(GridPos, GridPos)], radius: u16) {
        for c in &mut self.present {
            if std::mem::take(&mut c.reassured) || !c.can_be_frightened() {
                continue;
            }
            let source = panicking.iter().find(|(at, _)| {
                at.z == c.pos.z && distance(*at, c.pos) <= radius && sees(grid, c.pos, *at)
            });
            if let Some((_, fear)) = source {
                c.take_fright(*fear);
            }
        }
    }

    /// A staying bystander within `FLEE_RADIUS` of a hazard on its level flees it, Windows
    /// included (ADR 0008, amended): it is afraid of the nearest hazard cell.
    fn flee_hazards(&mut self, grid: &TileGrid) {
        let hazards: Vec<GridPos> = grid
            .iter()
            .map(|(p, _)| p)
            .filter(|p| is_hazard(grid, *p))
            .collect();
        for c in &mut self.present {
            let idle = matches!(c.movement, Movement::Staying | Movement::Sheltering);
            if c.role != Role::Bystander || !idle || c.carrier.is_some() {
                continue;
            }
            let nearest = hazards
                .iter()
                .filter(|h| h.z == c.pos.z && distance(**h, c.pos) <= FLEE_RADIUS)
                .min_by_key(|h| (distance(**h, c.pos), h.z, h.y, h.x));
            if let Some(h) = nearest {
                c.take_fright(*h);
            }
        }
    }

    /// The press walks up to `CIVILIAN_STEPS` tiles toward the nearest chaos and stops
    /// within `PRESS_STANDOFF` of it (ADR 0012). It never enters a hazard or an occupied
    /// cell. With a `guide`, it walks up to that agent instead.
    fn run_press(
        &mut self,
        grid: &mut TileGrid,
        units: &[GridPos],
        guide: Option<GridPos>,
        reserved: Option<GridPos>,
    ) {
        let (chaos, gap) = match guide {
            Some(at) => (vec![at], PRESS_FOLLOW),
            None => (chaos(grid, units), PRESS_STANDOFF),
        };
        let near_chaos = |q: GridPos| chaos.iter().any(|c| c.z == q.z && distance(*c, q) <= gap);
        let ids: Vec<CivilianId> = self
            .present
            .iter()
            .filter(|c| c.role == Role::Press && (self.legacy_injuries || c.can_act(grid)))
            .map(|c| c.id)
            .collect();
        for id in ids {
            for _ in 0..CIVILIAN_STEPS {
                let Some(i) = self.present.iter().position(|c| c.id == id) else {
                    break;
                };
                let pos = self.present[i].pos;
                if self.unrest && is_hazard(grid, pos) {
                    let free = |q: GridPos| {
                        Some(q) != reserved && !units.contains(&q) && !self.occupies(q)
                    };
                    let Some(next) = breakout::step(grid, pos, &free) else {
                        break;
                    };
                    self.walk(grid, i, next);
                    continue;
                }
                if near_chaos(pos) {
                    break;
                }
                let open = |q: GridPos| {
                    Some(q) != reserved
                        && !is_hazard(grid, q)
                        && !units.contains(&q)
                        && !self.occupies(q)
                };
                match step_toward(grid, pos, &open, &near_chaos) {
                    Some(next) => self.walk(grid, i, next),
                    None => break,
                }
            }
        }
    }

    /// Step onto `next`, opening a door in the way.
    fn walk(&mut self, grid: &mut TileGrid, i: usize, next: GridPos) {
        if grid.walk_door(next) {
            grid.change_door(next);
        }
        self.present[i].pos = next;
    }

    /// Calm passers without a home walk between public exits, changing direction
    /// every four rounds. Never displace shoppers, evacuees or fleeing residents.
    pub(crate) fn cross_street(&mut self, grid: &mut TileGrid, units: &[GridPos], round: u32) {
        if grid.exits().is_empty() {
            return;
        }
        for i in 0..self.present.len() {
            let c = self.present[i];
            if c.home.is_some()
                || c.role != Role::Bystander
                || c.affiliation != Affiliation::Public
                || c.movement != Movement::Staying
                || !c.can_act(grid)
                || c.carrier.is_some()
            {
                continue;
            }
            let target =
                grid.exits()[(usize::from(c.id.0) + (round as usize - 1) / 4) % grid.exits().len()];
            let open = |p| {
                !is_hazard(grid, p) && !units.contains(&p) && !self.occupies(p) && !grid.is_exit(p)
            };
            let near = |p: GridPos| p.z == target.z && distance(p, target) <= 1;
            if !near(c.pos)
                && let Some(next) = step_toward(grid, c.pos, &open, &near)
            {
                self.walk(grid, i, next);
            }
        }
    }

    /// Idle shoppers keep to their stall (ADR 0014): a staying civilian with a home cell
    /// takes one step to a legal cell within `ROUTINE_RADIUS` of it, chosen in a fixed order
    /// (no randomness), or stays put if none is legal. Fleeing and evacuating civilians
    /// never reach this step.
    fn run_routines(&mut self, grid: &TileGrid, unit_at: &impl Fn(GridPos) -> bool) {
        let hazards: Vec<GridPos> = grid
            .iter()
            .map(|(p, _)| p)
            .filter(|p| is_hazard(grid, *p))
            .collect();
        for i in 0..self.present.len() {
            let c = self.present[i];
            let Some(home) = c.home else { continue };
            if !(self.legacy_injuries || c.can_act(grid)) || c.movement != Movement::Staying {
                continue;
            }
            let others: Vec<GridPos> = self.present.iter().map(|o| o.pos).collect();
            let open = |q: GridPos| {
                q.z == home.z
                    && grid
                        .get(q)
                        .is_some_and(|p| p.kind == crate::grid::PartKind::Floor)
                    && !is_hazard(grid, q)
                    && !unit_at(q)
                    && !others.contains(&q)
                    && !hazards.contains(&q)
                    && distance(q, home) <= ROUTINE_RADIUS
            };
            let next = neighbours(grid, c.pos)
                .into_iter()
                .filter(|q| *q != c.pos && open(*q))
                .filter(|q| !corner_blocked(grid, c.pos, *q))
                .min_by_key(|q| (q.y, q.x));
            if let Some(next) = next {
                self.present[i].pos = next;
            }
        }
    }

    // Visiting staff have no shopper routine. Once frightened or evacuated
    // they follow the ordinary civilian rules and never take a second move.
    pub(crate) fn approach(
        &mut self,
        grid: &TileGrid,
        units: &[GridPos],
        id: CivilianId,
        target: GridPos,
    ) -> bool {
        let Some(i) = self.present.iter().position(|c| {
            c.id == id
                && (self.legacy_injuries || c.can_act(grid))
                && c.role == Role::Bystander
                && c.movement == Movement::Staying
        }) else {
            return false;
        };
        let near = |p: GridPos| p.z == target.z && distance(p, target) <= 1;
        for _ in 0..CIVILIAN_STEPS {
            let pos = self.present[i].pos;
            if near(pos) {
                return true;
            }
            let open = |p| {
                !is_hazard(grid, p) && !units.contains(&p) && !self.occupies(p) && !grid.is_exit(p)
            };
            let Some(next) = step_toward(grid, pos, &open, &near) else {
                return false;
            };
            self.present[i].pos = next;
        }
        near(self.present[i].pos)
    }

    /// The next step toward the exit this civilian chose, when only people leaving by the
    /// same exit are in the way (ADR 0025). Each of them is nearer to it, so the line always
    /// moves. Nobody queues inside a hazard.
    fn queue_step(
        &self,
        grid: &TileGrid,
        i: usize,
        unit_at: &impl Fn(GridPos) -> bool,
    ) -> Option<GridPos> {
        let c = self.present.get(i)?;
        let exit = c.destination?;
        if !self.queues || is_hazard(grid, c.pos) {
            return None;
        }
        let ahead = |o: &Civilian| {
            o.destination == Some(exit)
                && o.movement != Movement::Staying
                && (self.legacy_injuries || o.can_act(grid))
        };
        let passable = |q: GridPos| {
            !is_hazard(grid, q)
                && !unit_at(q)
                && self.present.iter().all(|o| o.pos != q || ahead(o))
        };
        route_to(grid, c.pos, &passable, &|q| q == exit).map(|(_, step)| step)
    }

    fn run_fleeing_and_evacuation(
        &mut self,
        grid: &mut TileGrid,
        unit_at: &impl Fn(GridPos) -> bool,
        escorts: &[(CivilianId, GridPos)],
    ) {
        let hazards: Vec<GridPos> = grid
            .iter()
            .map(|(p, _)| p)
            .filter(|p| is_hazard(grid, *p))
            .collect();
        let ids: Vec<CivilianId> = self
            .present
            .iter()
            .filter(|c| {
                (self.legacy_injuries || c.can_act(grid))
                    && !matches!(c.movement, Movement::Staying | Movement::Sheltering)
            })
            .map(|c| c.id)
            .collect();
        for id in ids {
            for _ in 0..CIVILIAN_STEPS {
                let Some(i) = self.present.iter().position(|c| c.id == id) else {
                    break;
                };
                let pos = self.present[i].pos;
                if grid.is_exit(pos) {
                    let c = self.present.remove(i);
                    self.evacuated.push(c);
                    break;
                }
                let open = |q: GridPos| !is_hazard(grid, q) && !unit_at(q) && !self.occupies(q);
                // Follow a Familiar Face until the agent reaches an exit or goes down.
                // A follower in danger always takes the ordinary escape route.
                if !is_hazard(grid, pos)
                    && let Some(&(_, guide)) = escorts.iter().find(|(c, _)| *c == id)
                {
                    let near = |q: GridPos| guide.z == q.z && distance(guide, q) <= 1;
                    if near(pos) {
                        break;
                    }
                    if let Some(next) = step_toward(grid, pos, &open, &near) {
                        self.walk(grid, i, next);
                    } else {
                        break;
                    }
                    continue;
                }
                // A frightened civilian runs away from what it fled: the nearest exit that is
                // not closer to that cell than it already is, else the nearest exit
                // (ADR 0025). With no exit reachable, it steps away from that cell.
                let fear = self.present[i].fear;
                let away = |q: GridPos| {
                    fear.is_none_or(|f| noise_distance(f, q) >= noise_distance(f, pos))
                };
                let dangers = fear.map_or(hazards.clone(), |f| vec![f]);
                let kept = self.present[i]
                    .destination
                    .and_then(|exit| route_to(grid, pos, &open, &|q| q == exit));
                if kept.is_none()
                    && let Some(step) = self.queue_step(grid, i, unit_at)
                {
                    if !open(step) {
                        break;
                    }
                    self.walk(grid, i, step);
                    continue;
                }
                let route = kept
                    .or_else(|| route_to(grid, pos, &open, &|q| grid.is_exit(q) && away(q)))
                    .or_else(|| route_to(grid, pos, &open, &|q| grid.is_exit(q)));
                // With no way out, get behind something and stay there.
                let refuge =
                    |q: GridPos| fear.is_some_and(|f| hiding::hides_from(grid, q, f, &hazards));
                if self.hides && route.is_none() && refuge(pos) {
                    self.present[i].destination = None;
                    break;
                }
                // A clear route starts with a clear cell, so it is already the shortest way
                // out of a hazard. Without one, push through (ADR 0028).
                let next = route
                    .map(|(_, step)| step)
                    .or_else(|| {
                        let free = |q: GridPos| !unit_at(q) && !self.occupies(q);
                        (self.unrest && is_hazard(grid, pos))
                            .then(|| breakout::step(grid, pos, &free))
                            .flatten()
                    })
                    .or_else(|| {
                        self.hides
                            .then(|| step_toward(grid, pos, &open, &refuge))
                            .flatten()
                    })
                    .or_else(|| step_from_hazards(grid, pos, &dangers, &open));
                if self.persistent_exits {
                    self.present[i].destination = route.map(|(exit, _)| exit);
                }
                match next {
                    Some(next) => self.walk(grid, i, next),
                    None => break,
                }
            }
        }
    }
}

/// Whether `c` would do what a loudhailer at `at` tells them.
fn in_earshot(c: &Civilian, at: GridPos, radius: u16) -> bool {
    c.down().is_none()
        && c.carrier.is_none()
        && c.role != Role::Press
        && c.movement != Movement::Evacuating
        && c.pos.z == at.z
        && distance(c.pos, at) <= radius
}

/// What the press heads for: every hazard cell and every unit.
fn chaos(grid: &TileGrid, units: &[GridPos]) -> Vec<GridPos> {
    grid.iter()
        .map(|(p, _)| p)
        .filter(|p| is_hazard(grid, *p))
        .chain(units.iter().copied())
        .collect()
}

/// Fire, electrified water, flood water and leaking gas: what civilians flee and never step into.
fn is_hazard(grid: &TileGrid, p: GridPos) -> bool {
    grid.surface(p)
        .is_some_and(|s| s.burns() || s.live() || s == Surface::Water)
        || matches!(grid.cloud(p), Some(crate::grid::Cloud::Gas { .. }))
}

fn distance(a: GridPos, b: GridPos) -> u16 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

/// The first step of a shortest route from `from` to the nearest cell where `goal`
/// holds (an exit, or a spot near the chaos), through cells where `open` holds.
/// Breadth-first, so every route found is shortest in steps; of the nearest goals, the
/// lowest cell wins, and so does the first route found to it.
fn step_toward(
    grid: &TileGrid,
    from: GridPos,
    open: &impl Fn(GridPos) -> bool,
    goal: &impl Fn(GridPos) -> bool,
) -> Option<GridPos> {
    // Each entry: a cell, and the first step taken from `from` to reach it.
    route_to(grid, from, open, goal).map(|(_, step)| step)
}

/// Return the chosen destination with the first legal step toward it.
fn route_to(
    grid: &TileGrid,
    from: GridPos,
    open: &impl Fn(GridPos) -> bool,
    goal: &impl Fn(GridPos) -> bool,
) -> Option<(GridPos, GridPos)> {
    let mut seen = BTreeSet::from([from]);
    // The first step obeys the corner rule too: a diagonal out of `from` cannot cut a
    // sealed corner into an exit (the bug this line fixes was checking it only from layer 2).
    let mut frontier: VecDeque<(GridPos, GridPos)> = neighbours(grid, from)
        .into_iter()
        .filter(|q| !corner_blocked(grid, from, *q) && open(*q))
        .map(|q| (q, q))
        .collect();
    seen.extend(frontier.iter().map(|(q, _)| *q));
    while !frontier.is_empty() {
        let layer: Vec<(GridPos, GridPos)> = frontier.drain(..).collect();
        let goals: Vec<(GridPos, GridPos)> =
            layer.iter().copied().filter(|(q, _)| goal(*q)).collect();
        if let Some(route) = goals.into_iter().min_by_key(|(q, _)| (q.z, q.y, q.x)) {
            return Some(route);
        }
        for (q, step) in layer {
            for n in neighbours(grid, q) {
                // A diagonal may not cut a sealed corner (ADR 0011, the battle's rule).
                if corner_blocked(grid, q, n) {
                    continue;
                }
                if open(n) && seen.insert(n) {
                    frontier.push_back((n, step));
                }
            }
        }
    }
    None
}

/// With no exit reachable: the open neighbour farthest from the nearest hazard, if it is
/// farther than where the civilian stands. Ties go to the earlier neighbour.
fn step_from_hazards(
    grid: &TileGrid,
    from: GridPos,
    hazards: &[GridPos],
    open: &impl Fn(GridPos) -> bool,
) -> Option<GridPos> {
    let clearance = |p: GridPos| {
        hazards
            .iter()
            .filter(|h| h.z == p.z)
            .map(|h| distance(*h, p))
            .min()
    };
    let here = clearance(from)?;
    let mut best: Option<(GridPos, u16)> = None;
    for q in neighbours(grid, from)
        .into_iter()
        .filter(|q| !corner_blocked(grid, from, *q) && open(*q))
    {
        let d = clearance(q).unwrap_or(u16::MAX);
        if d > best.map_or(here, |(_, b)| b) {
            best = Some((q, d));
        }
    }
    best.map(|(q, _)| q)
}

impl Crowd {
    pub(crate) fn displace(&mut self, from: GridPos, to: GridPos) {
        if let Some(c) = self.present.iter_mut().find(|c| c.pos == from) {
            c.pos = to;
        }
    }
    /// Everyone in earshot of a loudhailer at `at` calms down and makes for an exit. Returns
    /// who changed course.
    pub(crate) fn hail(&mut self, at: GridPos, radius: u16) -> Vec<CivilianId> {
        let mut heard = Vec::new();
        for c in &mut self.present {
            if in_earshot(c, at, radius) {
                c.movement = Movement::Evacuating;
                c.fear = None;
                c.spreading = false;
                heard.push(c.id);
            }
        }
        heard
    }

    /// Whether a loudhailer at `at` would send this person to an exit.
    pub fn would_heed(&self, id: CivilianId, at: GridPos, radius: u16) -> bool {
        self.get(id).is_some_and(|c| in_earshot(c, at, radius))
    }

    pub(crate) fn announce(&mut self, at: GridPos) {
        for c in &mut self.present {
            if c.down().is_none()
                && c.pos.z == at.z
                && c.role != Role::Press
                && distance(c.pos, at) <= ADDRESS_RADIUS
            {
                c.movement = Movement::Evacuating;
            }
        }
    }
}

#[cfg(test)]
mod destination_tests {
    use super::*;
    use crate::grid::{Material, PartKind, TileGridBuilder};
    fn at(x: u16) -> GridPos {
        GridPos { x, y: 0, z: 0 }
    }
    #[test]
    fn blocked_exit_is_replaced_and_reopening_it_does_not_reverse_the_route() {
        let mut builder = TileGridBuilder::new(12, 1, 1);
        for x in 0..12 {
            builder.place(
                at(x),
                crate::prototype_map::part(PartKind::Floor, Material::Concrete, None, 0),
            );
        }
        builder.exit(at(0)).exit(at(11));
        let mut grid = builder.build();
        let id = CivilianId(20);
        let mut crowd = Crowd::new([Civilian::new(id, at(4), Affiliation::Public)]);
        crowd.persistent_exits = true;
        assert_eq!(crowd.order_evacuation(id), Ok(()));
        crowd.run_fleeing_and_evacuation(&mut grid, &|_| false, &[]);
        assert_eq!(crowd.get(id).and_then(|c| c.destination), Some(at(0)));
        crowd.run_fleeing_and_evacuation(&mut grid, &|p| p == at(1), &[]);
        assert_eq!(crowd.get(id).and_then(|c| c.destination), Some(at(11)));
        for _ in 0..6 {
            crowd.run_fleeing_and_evacuation(&mut grid, &|_| false, &[]);
        }
        assert_eq!(crowd.evacuated().first().map(Civilian::pos), Some(at(11)));
    }
    /// A corridor with an exit at each end and people leaving from the given cells.
    fn corridor(queues: bool, people: &[(u16, u16, u16)]) -> (TileGrid, Crowd) {
        let mut builder = TileGridBuilder::new(12, 1, 1);
        for x in 0..12 {
            builder.place(
                at(x),
                crate::prototype_map::part(PartKind::Floor, Material::Concrete, None, 0),
            );
        }
        builder.exit(at(0)).exit(at(11));
        let mut crowd = Crowd::new(
            people
                .iter()
                .map(|(id, x, _)| Civilian::new(CivilianId(*id), at(*x), Affiliation::Public)),
        );
        crowd.persistent_exits = true;
        crowd.queues = queues;
        for (id, _, exit) in people {
            assert_eq!(crowd.order_evacuation(CivilianId(*id)), Ok(()));
            let c = crowd.present.iter_mut().find(|c| c.id.0 == *id).unwrap();
            c.destination = Some(at(*exit));
        }
        (builder.build(), crowd)
    }
    /// Which exit each person left by, after enough phases for anyone to cross twice.
    fn left_by(queues: bool, people: &[(u16, u16, u16)]) -> Vec<(u16, u16)> {
        let (mut grid, mut crowd) = corridor(queues, people);
        for _ in 0..20 {
            crowd.run_fleeing_and_evacuation(&mut grid, &|_| false, &[]);
        }
        let mut left: Vec<_> = crowd.evacuated.iter().map(|c| (c.id.0, c.pos.x)).collect();
        left.sort_unstable();
        left
    }
    #[test]
    fn someone_waits_behind_a_person_leaving_by_the_same_exit() {
        // The one behind moves first, so the way is blocked when it looks.
        let people = [(20, 3, 0), (21, 2, 0)];
        assert_eq!(left_by(true, &people), [(20, 0), (21, 0)]);
        assert_eq!(left_by(false, &people), [(20, 11), (21, 0)]);
    }
    #[test]
    fn people_heading_for_opposite_exits_do_not_wait_for_each_other() {
        let left = left_by(true, &[(20, 6, 0), (21, 5, 11)]);
        assert_eq!(left.len(), 2, "both get out: {left:?}");
    }
    #[test]
    fn nobody_waits_behind_someone_who_cannot_leave() {
        // A unit in the way stops the whole line, so everyone turns to the other exit.
        let (mut grid, mut crowd) = corridor(true, &[(20, 4, 0), (21, 3, 0)]);
        for _ in 0..20 {
            crowd.run_fleeing_and_evacuation(&mut grid, &|p| p == at(1), &[]);
        }
        assert_eq!(crowd.evacuated.len(), 2);
        assert!(crowd.evacuated.iter().all(|c| c.pos == at(11)));
    }
}
