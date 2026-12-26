//! The facts behind the Catalogue and the generated rules reference (ADR 0050).
//!
//! A card lists typed facts read from the constants the rules use. Wording belongs to the
//! reader: the game for players, `examples/reference.rs` for developers. `progress` decides
//! which cards and lines a campaign has earned. The matches have no catch-all arm, so a new kind cannot be added without
//! deciding on its card.

use crate::ap::UNITS_PER_AP;
use crate::battle::{
    ATTACK_AP, ATTACK_DAMAGE, BASE_HIT_CHANCE, BORER_HP, BULWARK_HP, BULWARK_VALUE, BURN_DAMAGE,
    BURN_TURNS, DIG_DAMAGE, FIRE_FEAR, FLANK_HIT_BONUS, FLOCK_BIRDS, HAYMAKER_TILES, HIDE, HUSK_HP,
    KNOCKDOWN_TURNS, ORGAN_OBSERVERS, PUNCH_TILES, SHELL_FACTOR, SLAM_DAMAGE, STOKER_HP,
    STOKER_REGEN, SWOOP_AP, SWOOP_LEVEL, SWOOP_RANGE, UnitKind, VATBORN_HP, VATBORN_VALUE,
    VENT_INTERVAL,
};
use crate::grid::{
    Cloud, ELECTRIFIED_ROUNDS, FIRE_PART_DAMAGE, FIRE_ROUNDS, FOAM_ROUNDS, GAS_FLASH, GAS_ROUNDS,
    OIL_FACTOR, OIL_FIRE_ROUNDS, STEAM_ROUNDS, Surface, VENT_STEAM_ROUNDS,
};
use crate::projects::Project;
use crate::ranged::{CARBINE, ShotMode};
use crate::silt::{DRY_FACTOR, DRY_LIMIT, SILT_HP};
use crate::windows::{WINDOW_HP, WINDOW_INITIATIVE};

mod progress;
pub(crate) use progress::entries;
pub use progress::{CreatureFile, EXPERIENCE, Encounters, Entry, Files, RARE_EXPERIENCE};

/// Declares the cards once, so the list of all cards cannot miss one.
macro_rules! cards {
    ($($card:ident),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Card {
            $($card),+
        }

        impl Card {
            pub const ALL: &'static [Self] = &[$(Self::$card),+];
        }
    };
}

cards! {
    Carbine,
    Silt,
    Window,
    Stoker,
    Bulwark,
    Vatborn,
    Borer,
    Husk,
    Murmuration,
    Water,
    LiveWater,
    Fire,
    Steam,
    Oil,
    Foam,
    Gas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    Weapon,
    Creature,
    Surface,
}

/// One thing that is true under the current rules. AP is in quarter-points
/// (`ap::UNITS_PER_AP`), chances are percentages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fact {
    Hp(u16),
    Initiative(u8),
    /// The same attack for every unit.
    Melee {
        ap_units: u16,
        damage: u16,
        front: u8,
        flank: u8,
    },
    /// Occupies 2×2 cells.
    LargeBody,
    /// Property charged to House Amarant when it is destroyed.
    AmarantLoss(u32),
    KilledByLiveWater,

    ShotDamage(u16),
    Range {
        optimal: u16,
        max: u16,
    },
    Shot {
        mode: ShotMode,
        ap_units: u16,
        accuracy: u8,
    },

    DryStepFactor(u16),
    DryTurnsToLive(u8),

    TurnsOnWitnessingHorror,
    SharesSight,

    BreaksWalls,
    HealsOnDryGround(u16),
    VentsSteam {
        every: u32,
        rounds: u8,
    },
    CooledByWater,
    OrganNeedsObservers(usize),
    OrganStoppedByAimedHit,

    FrontPlate,
    /// Findings from the research web (ADR 0016).
    AimedShotFindsGap,
    MarkedInACrowd,
    MarkedUnderWater,
    MarkedThroughWalls,
    ShellStepsMarked,
    AimedShotFindsLead,

    PunchTiles(u16),
    HaymakerTiles(u16),
    WallSlamDamage(u16),
    ResistsDisplacement,

    /// What the hide takes off a hit while the creature is on its feet.
    HideStops(u16),
    /// Damage to a wall or raised floor with one bite.
    Digs {
        ap_units: u16,
        damage: u16,
    },
    DoesNotBurn,
    HideFailsOffItsFeet,

    /// Killed, it gets up as a shell that no hit can hurt.
    WalksOn,
    ShellPace(u16),
    ShellBreaks,
    ShellWalksIntoHazards,
    /// The mission does not wait for a shell.
    ShellNotCounted,

    FliesOverWalls {
        ap_units: u16,
        tiles: u16,
        level: u16,
    },
    OneBirdPerHit,
    /// It does this much less with every bird lost.
    WeakensWithLosses,
    ScatteredByFire,
    KeepsFromFire(u16),
    OffTheGround,

    CarriesCurrent,
    BoilsToSteam,
    Lasts(u8),
    KnocksDown {
        turns: u8,
    },
    Burns {
        damage: u16,
        turns: u8,
    },
    DamagesFlammableParts(u16),
    BlocksSight,
    SmokeBlocksSight,
    StepFactor(u32),
    LightsAllAtOnce,
    BurnsFor(u8),
    WaterLeavesItBurning,
    PutsOutFire,
    CoversLiveWater,
    FlashDamage(u16),
    HangsAfterLeak(u8),
}

/// What puts a line on the player's card. A study is never replaced by defeats, so killing
/// enough creatures cannot stand in for the laboratory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Learned {
    /// Known from the first day.
    Issued,
    Sight,
    /// `Card::experience` defeats.
    Experience,
    Study,
    /// One project of the research web, such as a creature's own study.
    Finding(Project),
    ExperienceOrStudy,
}

/// A fact and the ID of the row in `docs/design/implemented.md` that names its test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line {
    pub fact: Fact,
    pub rule: &'static str,
    pub learned: Learned,
}

fn line(learned: Learned, rule: &'static str, fact: Fact) -> Line {
    Line {
        fact,
        rule,
        learned,
    }
}

fn melee() -> Line {
    blow(ATTACK_DAMAGE)
}

fn blow(damage: u16) -> Line {
    line(
        Learned::Experience,
        "0035.flank",
        Fact::Melee {
            ap_units: u16::from(ATTACK_AP) * UNITS_PER_AP,
            damage,
            front: BASE_HIT_CHANCE,
            flank: BASE_HIT_CHANCE.saturating_add(FLANK_HIT_BONUS),
        },
    )
}

fn shot(mode: ShotMode) -> Line {
    line(
        Learned::Issued,
        "0040.modes",
        Fact::Shot {
            mode,
            ap_units: mode.ap_units(CARBINE),
            accuracy: mode.base_accuracy(CARBINE),
        },
    )
}

impl Card {
    /// `None` states that a kind has no card. Standard enemies are ordinary people, who
    /// get cards when factions field their own rosters.
    pub fn of_unit(kind: UnitKind) -> Option<Self> {
        match kind {
            UnitKind::Standard => None,
            UnitKind::Silt => Some(Self::Silt),
            UnitKind::Window => Some(Self::Window),
            UnitKind::Stoker(_) => Some(Self::Stoker),
            UnitKind::Bulwark => Some(Self::Bulwark),
            UnitKind::Vatborn => Some(Self::Vatborn),
            UnitKind::Borer => Some(Self::Borer),
            UnitKind::Husk(_) => Some(Self::Husk),
            UnitKind::Murmuration => Some(Self::Murmuration),
        }
    }

    pub fn of_surface(surface: Surface) -> Self {
        match surface {
            Surface::Water => Self::Water,
            Surface::ElectrifiedWater { .. } => Self::LiveWater,
            Surface::Fire { .. } => Self::Fire,
            Surface::Oil | Surface::BurningOil { .. } => Self::Oil,
            Surface::Foam { .. } => Self::Foam,
        }
    }

    pub fn of_cloud(cloud: Cloud) -> Self {
        match cloud {
            Cloud::Steam { .. } => Self::Steam,
            Cloud::Gas { .. } => Self::Gas,
        }
    }

    pub fn subject(self) -> Subject {
        match self {
            Self::Carbine => Subject::Weapon,
            Self::Silt
            | Self::Window
            | Self::Stoker
            | Self::Bulwark
            | Self::Vatborn
            | Self::Borer
            | Self::Husk
            | Self::Murmuration => Subject::Creature,
            Self::Water
            | Self::LiveWater
            | Self::Fire
            | Self::Steam
            | Self::Oil
            | Self::Foam
            | Self::Gas => Subject::Surface,
        }
    }

    /// The number of the decision record that explains this card's rules.
    pub fn decision(self) -> &'static str {
        match self {
            Self::Carbine => "0023",
            Self::Silt => "0020",
            Self::Window => "0021",
            Self::Stoker => "0041",
            Self::Bulwark => "0046",
            Self::Vatborn => "0047",
            Self::Borer => "0059",
            Self::Husk => "0060",
            Self::Murmuration => "0061",
            Self::Water
            | Self::LiveWater
            | Self::Fire
            | Self::Steam
            | Self::Oil
            | Self::Foam
            | Self::Gas => "0010",
        }
    }

    pub fn lines(self) -> Vec<Line> {
        use Fact::*;
        use Learned::*;
        match self {
            Self::Carbine => vec![
                line(Issued, "0023.7", ShotDamage(CARBINE.damage)),
                line(
                    Issued,
                    "0023.7",
                    Range {
                        optimal: CARBINE.optimal_range,
                        max: CARBINE.max_range,
                    },
                ),
                shot(ShotMode::Quick),
                shot(ShotMode::Standard),
                shot(ShotMode::Aimed),
            ],
            Self::Silt => vec![
                line(Sight, "0020.fragile", Hp(SILT_HP)),
                melee(),
                line(Sight, "0020.water", DryStepFactor(DRY_FACTOR)),
                line(Experience, "0020.dry", DryTurnsToLive(DRY_LIMIT)),
                line(Experience, "0020.live", KilledByLiveWater),
                line(
                    Learned::Finding(Project::SiltSample),
                    "0016.pools",
                    MarkedUnderWater,
                ),
            ],
            Self::Window => vec![
                line(Sight, "0021.turn", Hp(WINDOW_HP)),
                line(Experience, "0021.turn", Initiative(WINDOW_INITIATIVE)),
                melee(),
                line(Experience, "0021.turn", TurnsOnWitnessingHorror),
                line(Experience, "0021.shared", SharesSight),
                line(
                    Learned::Finding(Project::WindowAutopsy),
                    "0016.tell",
                    MarkedInACrowd,
                ),
            ],
            Self::Stoker => vec![
                line(Sight, "0040.stoker", Hp(STOKER_HP)),
                melee(),
                line(Sight, "0041.placement", LargeBody),
                line(Sight, "0041.movement", BreaksWalls),
                line(Experience, "0040.stoker", HealsOnDryGround(STOKER_REGEN)),
                line(
                    Experience,
                    "0040.stoker",
                    VentsSteam {
                        every: VENT_INTERVAL,
                        rounds: VENT_STEAM_ROUNDS,
                    },
                ),
                line(Experience, "0040.stoker", CooledByWater),
                line(Study, "0040.stoker", OrganNeedsObservers(ORGAN_OBSERVERS)),
                line(Study, "0040.stoker", OrganStoppedByAimedHit),
            ],
            Self::Bulwark => vec![
                line(Sight, "0046.loss", Hp(BULWARK_HP)),
                melee(),
                line(Sight, "0046.plate", LargeBody),
                line(ExperienceOrStudy, "0046.plate", FrontPlate),
                line(ExperienceOrStudy, "0046.water", KilledByLiveWater),
                line(Study, "0046.loss", AmarantLoss(BULWARK_VALUE)),
                line(
                    Learned::Finding(Project::PlateGraft),
                    "0016.gap",
                    AimedShotFindsGap,
                ),
            ],
            Self::Vatborn => vec![
                line(Sight, "0047.body", Hp(VATBORN_HP)),
                melee(),
                line(Experience, "0047.throw", PunchTiles(PUNCH_TILES)),
                line(Experience, "0047.haymaker", HaymakerTiles(HAYMAKER_TILES)),
                line(Experience, "0047.throw", WallSlamDamage(SLAM_DAMAGE)),
                line(Experience, "0036.resistance", ResistsDisplacement),
                line(Study, "0047.body", AmarantLoss(VATBORN_VALUE)),
            ],
            Self::Borer => vec![
                line(Sight, "0059.hide", Hp(BORER_HP)),
                melee(),
                line(
                    Sight,
                    "0059.dig",
                    Digs {
                        ap_units: u16::from(ATTACK_AP) * UNITS_PER_AP,
                        damage: DIG_DAMAGE,
                    },
                ),
                line(Sight, "0059.hide", HideStops(HIDE)),
                line(Sight, "0059.hide", HideFailsOffItsFeet),
                line(Experience, "0059.fire", DoesNotBurn),
                line(Experience, "0036.resistance", ResistsDisplacement),
                line(
                    Learned::Finding(Project::GutStone),
                    "0016.digs",
                    MarkedThroughWalls,
                ),
            ],
            Self::Husk => vec![
                line(Sight, "0060.shell", Hp(HUSK_HP)),
                melee(),
                line(Sight, "0060.shell", WalksOn),
                line(Sight, "0060.shell", ShellPace(SHELL_FACTOR)),
                line(Sight, "0060.count", ShellNotCounted),
                line(Sight, "0060.break", ShellBreaks),
                line(Experience, "0060.path", ShellWalksIntoHazards),
                line(
                    Learned::Finding(Project::HuskTissue),
                    "0016.steps",
                    ShellStepsMarked,
                ),
            ],
            Self::Murmuration => vec![
                line(Sight, "0061.birds", Hp(FLOCK_BIRDS)),
                blow(FLOCK_BIRDS.div_ceil(2)),
                line(Sight, "0061.birds", OneBirdPerHit),
                line(Sight, "0061.birds", WeakensWithLosses),
                line(
                    Sight,
                    "0061.fly",
                    FliesOverWalls {
                        ap_units: u16::from(SWOOP_AP) * UNITS_PER_AP,
                        tiles: SWOOP_RANGE,
                        level: SWOOP_LEVEL,
                    },
                ),
                line(Sight, "0061.fire", ScatteredByFire),
                line(Experience, "0061.fire", KeepsFromFire(FIRE_FEAR)),
                line(Experience, "0061.ground", OffTheGround),
                line(
                    Learned::Finding(Project::FlockDissection),
                    "0016.lead",
                    AimedShotFindsLead,
                ),
            ],
            Self::Water => vec![
                line(Issued, "0010.water", CarriesCurrent),
                line(Issued, "0010.steam", BoilsToSteam),
            ],
            Self::LiveWater => vec![
                line(Issued, "0010.timed", Lasts(ELECTRIFIED_ROUNDS)),
                line(
                    Issued,
                    "0009.knock",
                    KnocksDown {
                        turns: KNOCKDOWN_TURNS,
                    },
                ),
            ],
            Self::Fire => vec![
                line(Issued, "0010.timed", Lasts(FIRE_ROUNDS)),
                line(
                    Issued,
                    "0009.burn",
                    Burns {
                        damage: BURN_DAMAGE,
                        turns: BURN_TURNS,
                    },
                ),
                line(Issued, "0010.fire", DamagesFlammableParts(FIRE_PART_DAMAGE)),
            ],
            Self::Steam => vec![
                line(Issued, "0010.timed", Lasts(STEAM_ROUNDS)),
                line(Issued, "0010.steam", BlocksSight),
            ],
            Self::Oil => vec![
                line(Issued, "0010.oil", StepFactor(OIL_FACTOR)),
                line(Issued, "0010.oil", LightsAllAtOnce),
                line(Issued, "0010.oil", BurnsFor(OIL_FIRE_ROUNDS)),
                line(Issued, "0010.oil", WaterLeavesItBurning),
                line(Issued, "0010.smoke", SmokeBlocksSight),
            ],
            Self::Foam => vec![
                line(Issued, "0010.foam", Lasts(FOAM_ROUNDS)),
                line(Issued, "0010.foam", PutsOutFire),
                line(Issued, "0010.foam", CoversLiveWater),
            ],
            Self::Gas => vec![
                line(Issued, "0010.gas", FlashDamage(GAS_FLASH.unit_damage)),
                line(Issued, "0010.gas", LightsAllAtOnce),
                line(Issued, "0010.gas", HangsAfterLeak(GAS_ROUNDS)),
            ],
        }
    }
}
