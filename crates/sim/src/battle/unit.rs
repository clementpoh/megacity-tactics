//! Who is on the map: a unit, its side and kind, and what is wrong with it.
use super::*;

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

/// One unit in a battle. Fields are private: position and hit points change only through
/// battle commands, so the rules (one unit per tile, no healing past the start) hold for
/// every caller (ADR 0006).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    pub(super) id: UnitId,
    pub(super) side: Side,
    pub(super) pos: GridPos,
    pub(super) footprint: Footprint,
    pub(super) hp: u16,
    /// Hit points it started with. Healing never goes past them.
    pub(super) full_hp: u16,
    pub(super) initiative: u8,
    pub(super) kind: UnitKind,
    pub(super) dry_turns: u8,
    pub(super) heavy_armour: bool,
    pub(super) haymaker: Option<GridPos>,
    pub(super) conditions: Vec<Condition>,
    /// Which way the unit faces (ADR 0019). `All` by default: all-round sight.
    pub(super) facing: crate::fog::Facing,
    /// The unit's gun, if it has one (ADR 0023). `None` by default: melee only.
    pub(super) weapon: Option<crate::ranged::Weapon>,
    pub(super) loadout: Option<crate::equipment::Loadout>,
    pub(super) briefing: crate::projects::Briefing,
    /// An enemy's own suit, and whether it holds a lane on Guard (`patrol`).
    pub(super) worn: crate::equipment::Armour,
    pub(super) drilled: bool,
    /// Caisson's breaching hammer, in the hands of somebody on a patrol (ADR 0022).
    pub(super) hammer: bool,
    pub(super) armour: u16,
    pub(super) charter_kit: bool,
    pub(super) regarded: bool,
    pub(super) reserve_shots: u8,
    /// Shots left in a cell carbine, or `None` for a gun that never runs dry.
    pub(super) charge: Option<u8>,
    /// What is left on the belt.
    pub(super) belt: [crate::equipment::Belt; 2],
    /// Treatments left in a field medical pack.
    pub(super) pack_uses: u8,
    pub(super) sighting: Option<spotting::Sighting>,
    pub(super) reactions: u8,
    pub(super) quickdraw_used: bool,
    /// This agent finished a turn beside a reporter during this attempt.
    pub(super) contacted_press: bool,
    pub(super) turn_spending: u16,
    pub(super) trained_endurance: bool,
    pub(super) deeds: Option<crate::soldiers::Knacks>,
    pub(super) evacuation_orders: Vec<CivilianId>,
    pub(super) soldier: Option<crate::soldiers::Soldier>,
    pub(super) hits: u8,
    pub(super) practice: crate::soldiers::Proficiency,
    /// Guard hits on enemies and enemy melee misses this mission (ADR 0029).
    pub(super) reflexes: u8,
    pub(super) wounded: bool,
    pub(super) carrier: Option<UnitId>,
    pub(super) down: Option<crate::soldiers::Down>,
    /// Turns left on their feet with no hit points (`inventions`).
    pub(super) last_stand: Option<u8>,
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
            hammer: false,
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
