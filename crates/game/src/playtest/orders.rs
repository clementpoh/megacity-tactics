//! How each battle order is written in a recording or a campaign journal.
use serde::{Deserialize, Serialize};
use sim::{
    battle::{Command, taps::Order as PassageOrder, trial::TrialOrder},
    civilians::CivilianId,
    fog::Facing,
    grid::GridPos,
    results::Disclosure,
    turn::UnitId,
};

// Remote derives keep serialization out of sim and check the command schema against
// the real Rust types, including exhaustiveness when a command variant is added.
#[derive(Serialize, Deserialize)]
#[serde(remote = "UnitId")]
struct UnitIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "CivilianId")]
struct CivilianIdDef(u16);

#[derive(Serialize, Deserialize)]
#[serde(remote = "GridPos")]
struct GridPosDef {
    x: u16,
    y: u16,
    z: u8,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Facing", rename_all = "snake_case")]
enum FacingDef {
    All,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "PassageOrder", rename_all = "snake_case")]
enum PassageOrderDef {
    Follow,
    Copy,
    Hold,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Command", rename_all = "snake_case")]
enum CommandDef {
    Talent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "knack_key")]
        knack: sim::soldiers::Knack,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        choice: u8,
    },
    Passage {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "PassageOrderDef")]
        order: PassageOrder,
    },
    CarryAgent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    SetDownAgent {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Extract {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Secure {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Abandon {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    #[serde(alias = "ward")]
    Trial {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "TrialOrderDef")]
        order: TrialOrder,
    },
    #[serde(alias = "file_ward")]
    FileTrial(#[serde(with = "DisclosureDef")] Disclosure),
    Shove {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    ShootRail {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        deck: GridPos,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    BreakRail {
        #[serde(with = "GridPosDef")]
        deck: GridPos,
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Drop {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    TerrainShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },

    PullCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    CarryCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    SetDownCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    SubdueCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    RestrainCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    StabiliseCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Stabilise {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Interact {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Move {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Attack {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Subdue {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Restrain {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    QuickShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    AimedShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    SidearmShot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Watch {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Kneel {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Stand {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    // Keep old journals reproducible, including mixed sessions resumed today.
    #[serde(rename = "shoot")]
    LegacyShoot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    ShootPart {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    #[serde(rename = "shoot_exposure")]
    Shoot {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    AttackPart {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Delay {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Turn {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "FacingDef")]
        facing: Facing,
    },
    Evacuate {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Ignite {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    KnockDown {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    EndTurn,
    Throw {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    PlaceCharge {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Stim {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    LiftGoods {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    LowerGoods {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Take {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "item_key")]
        item: sim::equipment::Item,
    },
    Heal {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    HealCivilian {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    DelayAfter {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        after: UnitId,
    },
    Swap {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        target: UnitId,
    },
    Judo {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Climb {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Swoop {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    Shelter {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    LeadPress {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    Toss {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "belt_key")]
        item: sim::equipment::Belt,
    },
    Hail {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Reload {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Dose {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    Gag {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "CivilianIdDef")]
        civilian: CivilianId,
    },
    PlaceShaped {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Fly {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
    ShootDrone {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "UnitIdDef")]
        owner: UnitId,
    },
    Chalk {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Stun {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    TurnKey {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "FlowDef")]
        flow: sim::grid::Flow,
    },
    PlaceKeystone {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
        #[serde(with = "StoreyDef")]
        storey: sim::grid::Storey,
    },
    Seal {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Project {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    PlayLitany {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
    },
    PlaceHomeCharge {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Cut {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        at: GridPos,
    },
    Leap {
        #[serde(with = "UnitIdDef")]
        unit: UnitId,
        #[serde(with = "GridPosDef")]
        to: GridPos,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "sim::grid::Flow", rename_all = "snake_case")]
enum FlowDef {
    Flood,
    Drain,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "sim::grid::Storey", rename_all = "snake_case")]
enum StoreyDef {
    Above,
    Below,
}

/// A belt item is recorded by the fixed name it has in the first slot.
mod belt_key {
    use serde::{Deserializer, Serializer, de::Error};
    use sim::equipment::{Belt, Item, Pouch};

    pub fn serialize<S: Serializer>(item: &Belt, to: S) -> Result<S::Ok, S::Error> {
        super::item_key::serialize(&Item::Belt(Pouch::First, *item), to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Belt, D::Error> {
        match super::item_key::deserialize(from)? {
            Item::Belt(_, item) => Ok(item),
            _ => Err(D::Error::custom("not a belt item")),
        }
    }
}

mod knack_key {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use sim::soldiers::Knack;
    pub fn serialize<S: Serializer>(k: &Knack, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(*k as u8)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Knack, D::Error> {
        let i = u8::deserialize(d)?;
        Knack::ALL
            .get(usize::from(i))
            .copied()
            .ok_or_else(|| D::Error::custom("unknown knack"))
    }
}
/// Gear is recorded by its fixed name.
mod item_key {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use sim::equipment::Item;

    pub fn serialize<S: Serializer>(item: &Item, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(item.key())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Item, D::Error> {
        let key = String::deserialize(from)?;
        Item::from_key(&key).ok_or_else(|| D::Error::custom("unknown equipment"))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "TrialOrder", rename_all = "snake_case")]
enum TrialOrderDef {
    Collect,
    Return,
    Transmit,
    Extract,
    SendList,
}
#[derive(Serialize, Deserialize)]
#[serde(remote = "Disclosure", rename_all = "snake_case")]
enum DisclosureDef {
    Suppress,
    Selective,
    Publish,
}

/// One order, on a line of its own in a recording.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Entry(#[serde(with = "CommandDef")] pub Command);
