//! One agent's equipment (ADR 0024): the agent, a frame for each slot and the cards that fit
//! the open one. An item that waits for research is not listed.
use super::{kits::Desk, *};
pub(super) use crate::symbols::item_name as name;
use crate::symbols::made_name;
use sim::{
    battle::{
        ATTACK_AP, ATTACK_DAMAGE, CHALK_AP, CHALK_ROUNDS, CHALK_SPREAD, CUT_AP, DECOY_RADIUS,
        DOSE_AP, DOSE_HP, DRONE_RANGE, FLASH_AP, FLY_AP, GAG_AP, HAIL_AP, HAIL_RADIUS, HEAL_AP,
        HEAL_HP, JAM_RADIUS, KEY_AP, LAMP_RADIUS, LAMP_ROUNDS, LAMP_SPREAD, LEAP_AP, LEAP_RANGE,
        LITANY_AP, LITANY_RADIUS, LITANY_SPREAD, PLACE_AP, PROJECT_AP, PROJECT_RANGE, RELOAD_AP,
        SEAL_AP, STAND_TURNS, STIM_AP, STIM_HP, STUN_AP, STUN_RADIUS, SUBDUE_AP, SUBDUE_DAMAGE,
        THROW_AP, THROW_RANGE,
        helmet::{FOOTSTEP_RADIUS, HEAT_RADIUS, RINGING_AP},
    },
    city::{CityError, FRIENDLY, Supply},
    civilians::MUFFLED_RADIUS,
    equipment::{
        Armour, BULK_STEP, Backpack, Belt, COAT_HIDES, HAMMER_DAMAGE, HARNESS_USES, Helmet, Item,
        Loadout, MainWeapon, PACK_USES, Pouch, SHIELD_AIM, Secondary, Slot, UNARMED_DAMAGE,
    },
    fog::Arc,
    grid::{CHARGE_BLAST, GAS_FLASH, GAS_ROUNDS, HOME_CHARGE_BLAST, KEYSTONE_RADIUS, STEAM_ROUNDS},
    makers::Maker,
    projects::Project,
    ranged::{CELL_SHOTS, CLOSE_RANGE, GARRISON_SHOTS, Weapon},
};

fn gun(w: Weapon) -> String {
    let sound = if w.suppressed {
        format!("Heard within {MUFFLED_RADIUS} tiles, no scrutiny")
    } else {
        format!("Best within {} tiles", w.optimal_range)
    };
    format!(
        "{} damage · {} AP · {}% · {sound}",
        w.damage, w.ap, w.accuracy
    )
}

/// How long a cell carbine lasts.
pub(super) fn cell_shots(c: &Campaign) -> String {
    if c.researched(Project::HeatCell) {
        "Never runs out".into()
    } else {
        format!("{CELL_SHOTS} shots a mission")
    }
}

fn steps(units: u16) -> f32 {
    f32::from(units) / f32::from(sim::ap::UNITS_PER_AP)
}

pub(super) fn effect(c: &Campaign, item: Item) -> String {
    match item {
        Item::Main(main) if main.weapon().electric => {
            let w = main.weapon();
            let shots = cell_shots(c);
            format!(
                "{} damage · {} AP · {}% · {shots} · Makes water under its target live",
                w.damage, w.ap, w.accuracy
            )
        }
        Item::Main(main) if main.weapon().scatter => {
            let w = main.weapon();
            format!(
                "{} damage and a push within {CLOSE_RANGE} tiles, {} beyond · {} AP · {}%",
                w.damage,
                w.damage_at(w.max_range),
                w.ap,
                w.accuracy
            )
        }
        Item::Main(main) if main.weapon().boring => {
            let w = main.weapon();
            format!(
                "{} damage · {} AP · {}% · {GARRISON_SHOTS} shots a mission · Shoots through a wall at anyone a teammate sees",
                w.damage, w.ap, w.accuracy
            )
        }
        Item::Main(MainWeapon::HeavyGun) => {
            let w = MainWeapon::HeavyGun.weapon();
            format!(
                "{} damage · {} AP · {}% · Cannot fire at anyone beside you · +{} AP per step",
                w.damage,
                w.ap,
                w.accuracy,
                steps(MainWeapon::HeavyGun.bulk())
            )
        }
        Item::Main(main) => gun(main.weapon()),
        Item::Secondary(Secondary::Knife) => {
            format!("{ATTACK_DAMAGE} damage in melee · {ATTACK_AP} AP · No gunfire")
        }
        Item::Secondary(Secondary::Baton) => {
            format!(
                "Subdue: {SUBDUE_DAMAGE} damage, {SUBDUE_AP} AP · \
                 Unarmed strike: {UNARMED_DAMAGE} damage, {ATTACK_AP} AP · Neither kills"
            )
        }
        Item::Secondary(Secondary::Hammer) => format!(
            "{HAMMER_DAMAGE} damage to walls and props, {ATTACK_DAMAGE} to people · {ATTACK_AP} AP · No gunfire"
        ),
        Item::Secondary(Secondary::Loudhailer) => format!(
            "Sends civilians within {HAIL_RADIUS} tiles to an exit · {HAIL_AP} AP · Enemies hear it"
        ),
        Item::Secondary(Secondary::RiotShield) => format!(
            "Full cover from the front while standing · −{SHIELD_AIM} to hit with your own guns"
        ),
        Item::Secondary(Secondary::SedativePistol) => {
            let w = sim::ranged::SEDATIVE_PISTOL;
            format!(
                "Puts a person or a Vatborn to sleep · {} AP · {}% · Armour stops it · No scrutiny",
                w.ap, w.accuracy
            )
        }
        Item::Secondary(sidearm) => sidearm.sidearm().map(gun).unwrap_or_default(),
        Item::Armour(Armour::None) => "Nothing to stop a hit".into(),
        Item::Armour(Armour::Vest) => {
            format!("Stops the first {} damage", Armour::Vest.points())
        }
        Item::Armour(Armour::Plate) => format!(
            "Stops the first {} damage · +{} AP per step · Resists shoves",
            Armour::Plate.points(),
            steps(BULK_STEP)
        ),
        Item::Armour(Armour::Composite) => {
            format!("Stops the first {} damage", Armour::Composite.points())
        }
        Item::Armour(Armour::SealedSuit) => format!(
            "Stops the first {} damage · Live water does not knock you down",
            Armour::SealedSuit.points()
        ),
        Item::Armour(Armour::BulwarkPlate) => format!(
            "Stops the first {} damage · Resists shoves · No extra AP per step",
            Armour::BulwarkPlate.points()
        ),
        Item::Armour(Armour::WatchersCoat) => format!(
            "Stops the first {} damage · Horrors notice you {COAT_HIDES} tiles later",
            Armour::WatchersCoat.points()
        ),
        Item::Belt(_, Belt::None) => "Nothing in this slot".into(),
        Item::Belt(_, Belt::FoamCanister) => {
            format!("Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Puts out fire")
        }
        Item::Belt(_, Belt::FlashCanister) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Whoever sees it loses {FLASH_AP} AP and their Guard"
        ),
        Item::Belt(_, Belt::DecoySpeaker) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Draws enemies within {DECOY_RADIUS} tiles"
        ),
        Item::Belt(_, Belt::SpareCell) => {
            format!("Refills a cell carbine · {RELOAD_AP} AP · {CELL_SHOTS} shots")
        }
        Item::Belt(_, Belt::Tonic) => {
            format!("+{DOSE_AP} AP this turn · Costs {DOSE_HP} HP when it ends")
        }
        Item::Belt(_, Belt::SteamCanister) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Steam blocks sight for {STEAM_ROUNDS} rounds"
        ),
        Item::Belt(_, Belt::GagOrder) => format!(
            "Serve it on a witness beside you, press too · {GAG_AP} AP · They no longer count · Never comes back"
        ),
        Item::Belt(_, Belt::GasCanister) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Gas for {GAS_ROUNDS} rounds, {} damage once lit",
            GAS_FLASH.unit_damage
        ),
        Item::Belt(_, Belt::WaterCanister) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Puts out fire · Carries current"
        ),
        Item::Belt(_, Belt::ShapedCharge) => format!(
            "Place on a wall or prop · {PLACE_AP} AP · Goes off next turn · {} damage, none to anyone near",
            CHARGE_BLAST.source_damage
        ),
        Item::Belt(_, Belt::WardingChalk) => format!(
            "Mark a doorway beside you · {CHALK_AP} AP · No horror walks through for {CHALK_ROUNDS} rounds · +{CHALK_SPREAD} spread"
        ),
        Item::Belt(_, Belt::CrowdStunner) => format!(
            "Knocks down everyone within {STUN_RADIUS} tiles but you · {STUN_AP} AP · Hurts nobody · Not horrors"
        ),
        Item::Belt(_, Belt::MainsKey) => format!(
            "Flood or drain the room from a water main beside you · {KEY_AP} AP · Nobody bills you for the water"
        ),
        Item::Belt(_, Belt::KeystoneCharge) => format!(
            "Place on a wall · {PLACE_AP} AP · Next turn drops the floor above or below it, {KEYSTONE_RADIUS} tiles around · No blast"
        ),
        Item::Belt(_, Belt::MasterSeal) => format!(
            "Lock or unlock any door or shutter you can see · {SEAL_AP} AP · Never locks a civilian in"
        ),
        Item::Belt(_, Belt::DaylightLamp) => format!(
            "Throw up to {THROW_RANGE} tiles · {THROW_AP} AP · Shows everyone within {LAMP_RADIUS} tiles for {LAMP_ROUNDS} rounds, through walls · +{LAMP_SPREAD} spread"
        ),
        Item::Belt(_, Belt::StandInProjector) => format!(
            "Put a copy of yourself up to {PROJECT_RANGE} tiles away · {PROJECT_AP} AP · People attack it for one round · Horrors do not"
        ),
        Item::Belt(_, Belt::Litany) => format!(
            "Horrors within {LITANY_RADIUS} tiles ignore the squad for one round, unless attacked · {LITANY_AP} AP · +{LITANY_SPREAD} spread"
        ),
        Item::Belt(_, Belt::BreachingCharge) => format!(
            "Place on a wall or prop · {PLACE_AP} AP · Goes off next turn · {} damage, {} to anyone near",
            CHARGE_BLAST.source_damage, CHARGE_BLAST.unit_damage
        ),
        Item::Belt(_, Belt::HomeCharge) => format!(
            "Place on a wall or prop · {PLACE_AP} AP · Goes off next turn · {} damage, {} to walls and {} to anyone within {} tiles",
            HOME_CHARGE_BLAST.source_damage,
            HOME_CHARGE_BLAST.area_damage,
            HOME_CHARGE_BLAST.unit_damage,
            HOME_CHARGE_BLAST.radius
        ),
        Item::Belt(_, Belt::LastStand) => format!(
            "Works by itself at 0 HP · {STAND_TURNS} more turns on your feet, then down and bleeding · Treatment in time saves you"
        ),
        Item::Belt(_, Belt::FieldStim) => format!(
            "Use on a downed agent beside you · {STIM_AP} AP · Back up at once at {STIM_HP} HP"
        ),
        Item::Backpack(Backpack::None) => "Nothing in this slot".into(),
        Item::Backpack(Backpack::MedicalPack) => format!(
            "Heal someone beside you by {HEAL_HP} HP · {HEAL_AP} AP · {PACK_USES} uses a mission"
        ),
        Item::Backpack(Backpack::SpotterDrone) => format!(
            "Fly it up to {DRONE_RANGE} tiles · {FLY_AP} AP · Shows what it sees until your next turn"
        ),
        Item::Backpack(Backpack::CuttingRig) => format!(
            "Cuts straight through a wall, door or raised floor beside you · {CUT_AP} AP · Heard within {MUFFLED_RADIUS} tiles, no blast"
        ),
        Item::Backpack(Backpack::FlightHarness) => format!(
            "Leap up to {LEAP_RANGE} tiles, over gaps or up a floor through open air · {LEAP_AP} AP · {HARNESS_USES} leaps a mission · Loud"
        ),
        Item::Backpack(Backpack::Jammer) => {
            format!("Press cameras within {JAM_RADIUS} tiles film nothing · Always on")
        }
        Item::Helmet(helmet) => {
            let sight = helmet.sight();
            match helmet {
                Helmet::Standard => format!("Sees {sight} tiles in five of eight directions"),
                Helmet::RangeVisor => {
                    format!("Sees {sight} tiles · Only the three directions ahead")
                }
                Helmet::TunnelHelmet => {
                    format!("Sees all round and is never flanked · Only {sight} tiles")
                }
                Helmet::FlashVisor => {
                    format!("Flash canisters do not dazzle · Sees {sight} tiles")
                }
                Helmet::ListeningHeadset => format!(
                    "Marks footsteps you cannot see within {FOOTSTEP_RADIUS} tiles · Gunfire drowns them · Explosions cost {RINGING_AP} AP"
                ),
                Helmet::ThermalVisor => format!(
                    "People show through steam within {HEAT_RADIUS} tiles · Sees {sight} tiles · Never shows Silt"
                ),
            }
        }
    }
}

/// What an item does, line by line. Items in one slot have the same lines, so two of them
/// can be compared.
fn facts(item: Item) -> Vec<(&'static str, String)> {
    let mut lines = numbers(item);
    if let Item::Secondary(kind) = item {
        let shield = kind == Secondary::RiotShield;
        let pick = |a: String, b: &str| if shield { a } else { b.to_owned() };
        lines.push(("Cover", pick("full from the front".into(), "none")));
        lines.push(("Your guns", pick(format!("−{SHIELD_AIM}%"), "unchanged")));
    }
    lines
}

pub(super) fn numbers(item: Item) -> Vec<(&'static str, String)> {
    let reach = |w: Weapon| {
        let far = w.damage_at(w.max_range);
        if far == w.damage {
            w.damage.to_string()
        } else {
            format!("{} close, {far} far", w.damage)
        }
    };
    let shot = |w: Weapon| {
        let heard = w.noise().radius().unwrap_or_default();
        vec![
            ("Damage", reach(w)),
            ("AP", w.ap.to_string()),
            ("Accuracy", format!("{}%", w.accuracy)),
            ("Best range", format!("{} tiles", w.optimal_range)),
            ("Shot heard", format!("{heard} tiles")),
            ("Kills", "yes".into()),
        ]
    };
    let melee = |damage: String, ap: String, kills: &str| {
        vec![
            ("Damage", damage),
            ("AP", ap),
            ("Accuracy", "melee".into()),
            ("Best range", "adjacent".into()),
            ("Shot heard", "no shot".into()),
            ("Kills", kills.into()),
        ]
    };
    match item {
        Item::Main(main) => {
            let mut lines = shot(main.weapon());
            let water = if main.weapon().electric {
                "goes live"
            } else {
                "unchanged"
            };
            lines.push(("Water at the target", water.into()));
            let push = match main.weapon().push_at(1) {
                0 => "none".to_owned(),
                tiles => format!("{tiles} tile within {CLOSE_RANGE}"),
            };
            lines.push(("Push", push));
            let shots = match main.weapon().shots() {
                // A heat cell never runs out, so this is what the cell holds.
                Some(n) if main.weapon().electric => format!("cell of {n}"),
                Some(n) => format!("{n} a mission"),
                None => "no limit".to_owned(),
            };
            lines.push(("Shots", shots));
            lines.push(("Extra AP per step", steps(main.bulk()).to_string()));
            let belt = if main.fills_belt() { "1" } else { "2" };
            lines.push(("Belt slots", belt.into()));
            lines
        }
        Item::Secondary(Secondary::Knife) => {
            melee(ATTACK_DAMAGE.to_string(), ATTACK_AP.to_string(), "yes")
        }
        Item::Secondary(Secondary::Baton) => {
            // An ordinary attack with a baton in hand is still an unarmed strike.
            let (subdue, strike) = (SUBDUE_AP, u16::from(ATTACK_AP));
            let ap = if subdue == strike {
                subdue.to_string()
            } else {
                format!("Subdue {subdue}, strike {strike}")
            };
            let damage = format!("Subdue {SUBDUE_DAMAGE}, strike {UNARMED_DAMAGE}");
            melee(damage, ap, "never")
        }
        Item::Secondary(Secondary::Hammer) => melee(
            format!("{ATTACK_DAMAGE}, or {HAMMER_DAMAGE} to walls and props"),
            ATTACK_AP.to_string(),
            "yes",
        ),
        Item::Secondary(Secondary::RiotShield) => melee(
            format!("strike {UNARMED_DAMAGE}"),
            ATTACK_AP.to_string(),
            "never",
        ),
        Item::Secondary(Secondary::SedativePistol) => {
            let mut lines = shot(sim::ranged::SEDATIVE_PISTOL);
            for (label, value) in &mut lines {
                match *label {
                    "Damage" => *value = "none, puts to sleep".into(),
                    "Kills" => *value = "never".into(),
                    _ => {}
                }
            }
            lines
        }
        // An ordinary attack with a loudhailer in hand is an unarmed strike.
        Item::Secondary(Secondary::Loudhailer) => melee(
            format!("strike {UNARMED_DAMAGE}"),
            format!("Call out {HAIL_AP}, strike {ATTACK_AP}"),
            "never",
        ),
        Item::Secondary(sidearm) => sidearm.sidearm().map(shot).unwrap_or_default(),
        Item::Armour(armour) => {
            let pick = |yes, a: &str, b: &str| if yes { a } else { b }.to_owned();
            vec![
                ("Damage stopped", armour.points().to_string()),
                ("Extra AP per step", steps(armour.bulk()).to_string()),
                ("Shoves", pick(armour.is_heavy(), "resisted", "normal")),
                (
                    "Live water",
                    pick(armour.is_sealed(), "safe", "knocks down"),
                ),
                (
                    "Horrors notice you",
                    if armour == Armour::WatchersCoat {
                        format!("{COAT_HIDES} tiles later")
                    } else {
                        "as usual".into()
                    },
                ),
            ]
        }
        Item::Belt(_, belt) => {
            let target = match belt {
                Belt::None => "nothing",
                Belt::SteamCanister => "open ground",
                Belt::BreachingCharge => "a wall or prop",
                Belt::FieldStim => "a downed agent",
                Belt::FoamCanister => "a fire",
                Belt::FlashCanister => "whoever sees it",
                Belt::DecoySpeaker => "whoever hears it",
                Belt::SpareCell => "a cell carbine",
                Belt::Tonic => "yourself",
                Belt::GagOrder => "a witness",
                Belt::GasCanister => "whoever is in the cloud",
                Belt::WaterCanister => "a fire or dry floor",
                Belt::ShapedCharge => "only the wall or prop",
                Belt::WardingChalk => "a doorway",
                Belt::CrowdStunner => "everyone but horrors",
                Belt::MainsKey => "a water main",
                Belt::KeystoneCharge => "a wall with a floor to drop",
                Belt::MasterSeal => "a door or shutter",
                Belt::DaylightLamp => "whoever is near it",
                Belt::StandInProjector => "people, not horrors",
                Belt::Litany => "horrors",
                Belt::HomeCharge => "a wall or prop, and whoever is near",
                Belt::LastStand => "yourself",
            };
            let (ap, reach) = match belt {
                Belt::None => ("none".into(), "none".into()),
                Belt::SteamCanister
                | Belt::FoamCanister
                | Belt::FlashCanister
                | Belt::DecoySpeaker
                | Belt::GasCanister
                | Belt::WaterCanister
                | Belt::DaylightLamp => (THROW_AP.to_string(), format!("{THROW_RANGE} tiles")),
                Belt::SpareCell => (RELOAD_AP.to_string(), "your own".into()),
                Belt::Tonic => ("0".into(), "yourself".into()),
                Belt::LastStand => ("works by itself".into(), "yourself".into()),
                Belt::BreachingCharge | Belt::ShapedCharge | Belt::HomeCharge => {
                    (PLACE_AP.to_string(), "adjacent".into())
                }
                Belt::GagOrder => (GAG_AP.to_string(), "adjacent".into()),
                Belt::WardingChalk => (CHALK_AP.to_string(), "adjacent".into()),
                Belt::CrowdStunner => (STUN_AP.to_string(), format!("{STUN_RADIUS} tiles")),
                Belt::MainsKey => (KEY_AP.to_string(), "adjacent".into()),
                Belt::KeystoneCharge => (PLACE_AP.to_string(), "adjacent".into()),
                Belt::MasterSeal => (SEAL_AP.to_string(), "in sight".into()),
                Belt::StandInProjector => {
                    (PROJECT_AP.to_string(), format!("{PROJECT_RANGE} tiles"))
                }
                Belt::Litany => (LITANY_AP.to_string(), format!("{LITANY_RADIUS} tiles")),
                Belt::FieldStim => (STIM_AP.to_string(), "adjacent".into()),
            };
            vec![("AP", ap), ("Range", reach), ("Used on", target.into())]
        }
        Item::Backpack(pack) => {
            let (ap, reach, target) = match pack {
                Backpack::None => ("none".into(), "none".into(), "nothing"),
                Backpack::MedicalPack => (HEAL_AP.to_string(), "adjacent".into(), "a hurt person"),
                Backpack::SpotterDrone => (
                    FLY_AP.to_string(),
                    format!("{DRONE_RANGE} tiles"),
                    "a place to look from",
                ),
                Backpack::CuttingRig => (
                    CUT_AP.to_string(),
                    "adjacent".into(),
                    "a wall, door or raised floor",
                ),
                Backpack::FlightHarness => (
                    LEAP_AP.to_string(),
                    format!("{LEAP_RANGE} tiles"),
                    "a place to land",
                ),
                Backpack::Jammer => (
                    "always on".into(),
                    format!("{JAM_RADIUS} tiles"),
                    "press cameras",
                ),
            };
            vec![("AP", ap), ("Range", reach), ("Used on", target.into())]
        }
        Item::Helmet(helmet) => {
            let pick = |is, yes: String, no: &str| if is { yes } else { no.to_owned() };
            let ears = helmet == Helmet::ListeningHeadset;
            let heat = helmet == Helmet::ThermalVisor;
            let around = match helmet.arc() {
                Arc::Front => "5 of 8",
                Arc::Ahead => "3 of 8",
                Arc::All => "all 8",
            };
            let dark = helmet == Helmet::FlashVisor;
            vec![
                ("Sees", format!("{} tiles", helmet.sight())),
                ("Directions", around.into()),
                ("Flash canister", pick(dark, "no effect".into(), "dazzles")),
                (
                    "Unseen footsteps",
                    pick(
                        ears,
                        format!("marked within {FOOTSTEP_RADIUS} tiles"),
                        "unheard",
                    ),
                ),
                (
                    "Explosion nearby",
                    pick(ears, format!("−{RINGING_AP} AP"), "no effect"),
                ),
                (
                    "People in steam",
                    pick(heat, format!("seen within {HEAT_RADIUS} tiles"), "hidden"),
                ),
                ("Silt", pick(heat, "never seen".into(), "seen")),
            ]
        }
    }
}

/// What changes if `new` takes the place of `old`.
pub(crate) fn difference(old: Item, new: Item) -> Vec<String> {
    facts(old)
        .into_iter()
        .zip(facts(new))
        .filter(|((_, a), (_, b))| a != b)
        .map(|((label, a), (_, b))| format!("{label} {a} → {b}"))
        .collect()
}

/// Which slot is open, and the card under the cursor. No card means the cursor is on the slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::city) struct Rack {
    pub slot: Slot,
    pub card: Option<Item>,
}

impl Rack {
    pub fn open(slot: Slot, card: Item) -> Self {
        Self {
            slot,
            card: Some(card),
        }
    }
}

/// Cards in a row. The belt has too many for rows of three, and allies add to it. Three rows
/// is all that a small window has room for.
fn columns(cards: usize) -> usize {
    match cards {
        0..=9 => 3,
        10..=15 => 5,
        _ => 6,
    }
}

/// The cards for one slot. An item nobody has invented is left out, and so is an ally's
/// secret that nobody has told the Bureau about.
fn cards(c: &Campaign, slot: Slot) -> Vec<(Item, Supply)> {
    Item::all()
        .filter(|&item| item.slot() == slot && c.knows_of(item))
        .map(|item| (item, c.supply(item)))
        // A friend or a smuggler may sell what the Bureau cannot make yet.
        .filter(|&(item, supply)| {
            !matches!(supply, Supply::Locked(_))
                || c.price(item).is_some()
                || c.smuggled_price(item).is_some()
        })
        .collect()
}

/// The card one step left, right, up or down of `from`, if there is one. Down onto a short
/// last row stops at its end.
pub(in crate::city) fn step(
    c: &Campaign,
    from: Item,
    [left, right, up, down]: [bool; 4],
) -> Option<Item> {
    let cards = cards(c, from.slot());
    let at = cards.iter().position(|(item, _)| *item == from)?;
    let columns = columns(cards.len());
    let to = if left {
        at.checked_sub(1)?
    } else if right {
        at + 1
    } else if up {
        at.checked_sub(columns)?
    } else if down {
        let last = cards.len() - 1;
        if at / columns == last / columns {
            return None;
        }
        (at + columns).min(last)
    } else {
        return None;
    };
    cards.get(to).map(|(item, _)| *item)
}

/// For the middle of a line, where "No armour" loses its capital.
fn in_sentence(c: &Campaign, item: Item) -> String {
    match c.maker(item) {
        Some(_) => branded(c, item),
        None => name(item).to_lowercase(),
    }
}

pub(super) fn branded(c: &Campaign, item: Item) -> String {
    made_name(item, c.maker(item))
}

/// Who carries an item, if anyone does.
pub(super) fn holders(c: &Campaign, item: Item) -> Option<String> {
    let names: Vec<_> = c
        .roster()
        .members()
        .iter()
        .filter(|m| {
            let kit = m.loadout;
            kit.carries(item) || matches!(item, Item::Belt(_, kind) if kit.belt.contains(&kind))
        })
        .map(|m| m.soldier.id.name())
        .collect();
    match &names[..] {
        [] => None,
        [rest @ .., last] if !rest.is_empty() => Some(format!("{} and {last}", rest.join(", "))),
        _ => Some(names.concat()),
    }
}

/// The buying line for an item that has a price, and whether it can be bought now. If not,
/// the line says why.
fn offer(c: &Campaign, item: Item) -> Option<(String, bool)> {
    let Some((maker, price)) = c.price(item) else {
        // Its maker sells it to friends alone, so the line says what that takes.
        let maker = c.maker(item).filter(|_| item.is_for_friends())?;
        let faction = maker.faction()?;
        let line = format!(
            "{} sells this only to friends · Standing {} of {FRIENDLY}{}",
            maker.name(),
            c.standing(faction),
            patron(maker)
        );
        return Some((line, false));
    };
    if c.supply(item) == Supply::Unlimited {
        return None;
    }
    let refused = c.can_buy(item).err();
    Some((
        offer_line(c, item, maker, price, refused),
        refused.is_none(),
    ))
}

/// Whether the buying line for `item` goes to the Ferrymen today, because nobody else sells
/// it to the Bureau. They cost more, so they are not mentioned while a maker still does.
pub(in crate::city) fn from_ferrymen(c: &Campaign, item: Item) -> bool {
    let refused = matches!(
        c.can_buy(item),
        Err(CityError::SupplierRefuses | CityError::NotForSale)
    );
    refused && c.smuggled_price(item).is_some()
}

/// What to say about their restricted item before anyone finds its card.
fn tip(c: &Campaign) -> Option<String> {
    let item = c
        .restricted_goods()
        .filter(|&item| from_ferrymen(c, item))?;
    let price = c.smuggled_price(item)?;
    let thing = branded(c, item);
    Some(format!(
        "The Ferrymen have one {thing} this week · {price} funds"
    ))
}

/// Their line under the maker's refusal, and whether the Bureau can pay.
fn market(c: &Campaign, item: Item) -> Option<(String, bool)> {
    let price = c.smuggled_price(item).filter(|_| from_ferrymen(c, item))?;
    let scarce = c.restricted_goods() == Some(item.stored());
    let note = if scarce { "Only one" } else { "No questions" };
    let line = format!("Buy from the Ferrymen · {price} funds · {note}");
    Some(match c.can_smuggle(item) {
        Ok(_) => (line, true),
        Err(error) => (format!("{line} · {}", explain(error)), false),
    })
}

/// Greaves goes by its patron's standing, so a line about it has to name the patron.
fn patron(maker: Maker) -> &'static str {
    match maker {
        Maker::Greaves => " with the Founders’ Reserve",
        _ => "",
    }
}

fn offer_line(
    c: &Campaign,
    item: Item,
    maker: Maker,
    price: i32,
    refused: Option<CityError>,
) -> String {
    let secret = item.is_secret();
    let rate = match maker.faction() {
        Some(f) if c.is_ally(f) => " · Ally’s price",
        Some(f) if c.is_friend(f) => " · Friend’s price",
        _ => "",
    };
    let line = if secret {
        format!("Borrow from {} · {price} funds", maker.label())
    } else {
        format!("Buy from {} · {price} funds{rate}", maker.label())
    };
    match (refused, maker.faction()) {
        (None, _) => line,
        (Some(CityError::SupplierRefuses), Some(faction)) => {
            let patron = patron(maker);
            let standing = signed(c.standing(faction));
            format!(
                "{} refuses to sell · Standing {standing}{patron}",
                maker.name()
            )
        }
        (Some(error), _) => format!("{line} · {}", explain(error)),
    }
}

pub(super) fn title(slot: Slot) -> &'static str {
    match slot {
        Slot::Main => "MAIN WEAPON",
        Slot::Secondary => "SECONDARY",
        Slot::Armour => "ARMOUR",
        Slot::Belt(Pouch::First) => "BELT 1",
        Slot::Belt(Pouch::Second) => "BELT 2",
        Slot::Backpack => "BACKPACK",
        Slot::Helmet => "HELMET",
    }
}

/// The order the arrow keys go through the slots, which is how the frames are laid out.
pub(in crate::city) const SLOT_ORDER: [Slot; 7] = [
    Slot::Main,
    Slot::Secondary,
    Slot::Helmet,
    Slot::Armour,
    Slot::Belt(Pouch::First),
    Slot::Belt(Pouch::Second),
    Slot::Backpack,
];

pub(super) fn frame(lit: bool, node: Node) -> impl Bundle {
    (
        Node {
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(5)),
            ..node
        },
        BorderColor::all(if lit { GREEN } else { RULE }),
        BackgroundColor(CARD),
    )
}

impl Layout {
    /// False if `id` is no longer on the roster.
    pub(in crate::city::hud) fn loadout(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        id: SoldierId,
        rack: Rack,
        kits: Option<&Desk>,
    ) -> bool {
        let roster = city.campaign.roster();
        let Some(member) = roster.members().iter().find(|m| m.soldier.id == id) else {
            return false;
        };
        let worn = member.loadout;
        self.wide_sheet(commands, 1120., |p| {
            p.spawn(row(12.)).with_children(|p| {
                p.spawn(self.portraits.agent(id, if self.small { 38. } else { 56. }));
                p.spawn(Node {
                    flex_grow: 1.,
                    ..column(2.)
                })
                .with_children(|p| {
                    let open = rack.card.filter(|_| self.small);
                    let heading = match open {
                        Some(_) => title(rack.slot),
                        None if self.small && kits.is_some() => "SAVED KITS",
                        None => "EQUIPMENT",
                    };
                    p.spawn(self.label(heading, 14., GREEN, true));
                    p.spawn(self.label(id.name(), 23., INK, true));
                });
                self.button(p, Action::Previous, "‹ Prev");
                self.button(p, Action::Next, "Next ›");
                if kits.is_some() || self.small && rack.card.is_some() {
                    self.control(p, Action::Slots, "Slots", Some(ESC));
                } else {
                    let key = self.keys.key(Bind::Kits).into();
                    self.control(p, Action::Kits, "Kits", Some(key));
                }
                let key = self.keys.key(Bind::Equipment).into();
                self.control(p, Action::Back, "Done", Some(key));
            });
            rule(p);
            // A small window has room for the slots or for the cards of one.
            let both = !self.small;
            p.spawn(Node {
                align_items: AlignItems::FlexStart,
                ..row(24.)
            })
            .with_children(|p| {
                if both || rack.card.is_none() && kits.is_none() {
                    self.agent_and_slots(p, city, worn, rack);
                }
                if let Some(desk) = kits {
                    self.kit_list(p, city, id, worn, desk);
                } else if both || rack.card.is_some() {
                    self.gear_cards(p, city, worn, rack);
                }
            });
            rule(p);
            if let Some(error) = city.refusal {
                let note = format!("Unavailable · {}", explain(error));
                p.spawn(self.label(note, 14., SEAL, true));
            } else {
                self.gear_keys(p, rack.card.is_some(), kits);
            }
        });
        true
    }

    fn gear_keys(&self, p: &mut ChildSpawnerCommands, open: bool, kits: Option<&Desk>) {
        let [left, right, up, down] = [Bind::Previous, Bind::Next, Bind::Above, Bind::Below]
            .map(|b| Keycap::from(self.keys.key(b)));
        let hints: &[(&[Keycap], &str)] = if let Some(desk) = kits {
            if desk.naming.is_some() {
                &[]
            } else {
                &[
                    (&[up, down], "Choose a kit"),
                    (&[ENTER], "Give or save it"),
                    (&[left, right], "Change agent"),
                ]
            }
        } else if open {
            &[
                (&[left, right, up, down], "Choose a card"),
                (&[ENTER], "Equip"),
                (&[ESC], "Back to the slots"),
            ]
        } else {
            &[
                (&[up, down], "Choose a slot"),
                (&[ENTER], "Open it"),
                (&[left, right], "Change agent"),
            ]
        };
        p.spawn(row(18.)).with_children(|p| {
            for (keys, text) in hints {
                p.spawn(row(4.)).with_children(|p| {
                    for &key in *keys {
                        keycap::compact(p, &self.bold, key);
                    }
                    p.spawn(self.label(*text, 14., INK, false));
                });
            }
        });
    }

    fn agent_and_slots(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        worn: Loadout,
        rack: Rack,
    ) {
        let [main, secondary, helmet, armour, first, second, pack] = SLOT_ORDER;
        let stack = |p: &mut ChildSpawnerCommands, slots: &[Slot]| {
            p.spawn(column(10.)).with_children(|p| {
                for &slot in slots {
                    self.gear_slot(p, city, worn, rack, slot);
                }
            });
        };
        // A small window is too short for three frames in one column.
        if self.small {
            p.spawn(Node {
                flex_grow: 1.,
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::Center,
                ..row(8.)
            })
            .with_children(|p| {
                stack(p, &[main, secondary]);
                self.figure(p, worn);
                stack(p, &[helmet, armour]);
                stack(p, &[first, second]);
                stack(p, &[pack]);
            });
            return;
        }
        p.spawn(Node {
            width: percent(42),
            flex_shrink: 0.,
            ..column(10.)
        })
        .with_children(|p| {
            let across = || Node {
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::SpaceBetween,
                ..row(8.)
            };
            p.spawn(across()).with_children(|p| {
                stack(p, &[main, secondary]);
                self.figure(p, worn);
                stack(p, &[helmet, armour]);
            });
            // The two belt slots are side by side, which leaves the head its own place.
            p.spawn(across()).with_children(|p| {
                for slot in [first, second, pack] {
                    self.gear_slot(p, city, worn, rack, slot);
                }
            });
        });
    }

    /// The agent in the helmet and armour and with the main weapon they carry.
    fn figure(&self, p: &mut ChildSpawnerCommands, worn: Loadout) {
        let height = match self.size.x {
            _ if self.small => 250.,
            x if x < 1200. => 250.,
            _ => 290.,
        };
        self.symbols.figure(p, worn, height);
    }

    fn gear_slot(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        worn: Loadout,
        rack: Rack,
        slot: Slot,
    ) {
        let item = worn.item(slot);
        let width = match self.size.x {
            _ if self.small => 100.,
            x if x < 1200. => 108.,
            _ => 124.,
        };
        p.spawn((
            Action::Slot(slot),
            frame(
                slot == rack.slot,
                Node {
                    width: px(width),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(6)),
                    ..column(4.)
                },
            ),
        ))
        .with_children(|p| {
            p.spawn(self.label(title(slot), 13., GREEN, true));
            p.spawn(self.symbols.gear(item, width - 28.));
            let taken = slot == Slot::Belt(Pouch::Second) && worn.main.fills_belt();
            let label = if taken {
                "Heavy gun’s ammunition".to_owned()
            } else {
                branded(&city.campaign, item)
            };
            p.spawn((
                self.label(label, 13., INK, true),
                TextLayout::justify(Justify::Center),
            ));
            let mut new = cards(&city.campaign, slot).into_iter();
            if new.any(|(item, _)| city.bookmarks.new_gear(&city.campaign, item)) {
                p.spawn(self.label("NEW", 13., SEAL, true));
            }
        });
    }

    fn gear_cards(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        worn: Loadout,
        rack: Rack,
    ) {
        p.spawn(Node {
            flex_grow: 1.,
            flex_basis: px(0),
            ..column(if self.small { 6. } else { 10. })
        })
        .with_children(|p| {
            if !self.small {
                p.spawn(self.label(title(rack.slot), 14., GREEN, true));
            }
            let cards = cards(&city.campaign, rack.slot);
            let columns = columns(cards.len());
            p.spawn(Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::flex(columns as u16, 1.),
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            })
            .with_children(|p| {
                // A third row only fits a low window without the words, which the lines
                // below the cards give for the one that is lit.
                let brief = cards.len() > 2 * columns && (self.small || self.size.y < 900.);
                for (item, supply) in cards {
                    let lit = rack.card == Some(item);
                    self.gear_card(p, city, worn, [lit, brief, columns > 3, columns > 5], item, supply);
                }
            });
            let old = worn.item(rack.slot);
            let (heading, detail) = match rack.card {
                // Belt items and backpacks do different jobs, so their numbers say little.
                Some(card @ (Item::Belt(..) | Item::Backpack(_))) if card != old => {
                    (branded(&city.campaign, card), effect(&city.campaign, card))
                }
                Some(card) if card != old => (
                    format!(
                        "{} instead of {}",
                        branded(&city.campaign, card),
                        in_sentence(&city.campaign, old)
                    ),
                    difference(old, card).join(" · "),
                ),
                _ if rack.slot == Slot::Belt(Pouch::Second) && worn.main.fills_belt() => (
                    "No room".to_owned(),
                    "Choose another main weapon to use this slot.".to_owned(),
                ),
                _ if matches!(
                    old,
                    Item::Belt(_, Belt::None) | Item::Backpack(Backpack::None)
                ) =>
                (
                    "Empty slot".to_owned(),
                    "Choose an item to fill it.".to_owned(),
                ),
                _ => (
                    format!("{} · Equipped", branded(&city.campaign, old)),
                    effect(&city.campaign, old),
                ),
            };
            p.spawn(self.label(heading, 15., GREEN, true));
            p.spawn(self.label(detail, 14., INK, false));
            let note = match rack.slot {
                Slot::Main if rack.card == Some(Item::Main(MainWeapon::HeavyGun)) => {
                    Some("Its ammunition fills Belt 2. Anything there goes back to the stores.".to_owned())
                }
                Slot::Main if rack.card == Some(Item::Main(MainWeapon::GarrisonRifle)) => Some(
                    "Nothing they hide behind helps them. A miss flies on and hits whoever is next."
                        .to_owned(),
                ),
                Slot::Main => rack
                    .card
                    .filter(|_| !city.campaign.researched(Project::HeatCell))
                    .filter(|card| matches!(card, Item::Main(main) if main.weapon().electric))
                    .map(|_| {
                        format!("{CELL_SHOTS} shots a mission. A spare cell on the belt gives {CELL_SHOTS} more.")
                    }),
                Slot::Secondary => Some(format!(
                    "Without a knife or hammer, melee does {UNARMED_DAMAGE} damage and never kills."
                )),
                Slot::Armour => Some("Armour does not stop fire or falls.".to_owned()),
                Slot::Belt(Pouch::Second) if worn.main.fills_belt() => {
                    Some("The heavy gun’s ammunition fills this slot.".to_owned())
                }
                Slot::Belt(_) if matches!(rack.card.unwrap_or(old), Item::Belt(_, Belt::GagOrder)) => {
                    Some("One for each agent, and a used order is gone for good.".to_owned())
                }
                Slot::Belt(_) => Some(
                    "One use each mission. Used items come back free before the next one."
                        .to_owned(),
                ),
                Slot::Backpack => match rack.card.unwrap_or(old) {
                    Item::Backpack(Backpack::MedicalPack) => Some(
                        "For agents and civilians who are still standing. It does not wake anyone."
                            .to_owned(),
                    ),
                    Item::Backpack(Backpack::Jammer) => Some(
                        "The crew films again once you walk away. It hides nothing from anyone else."
                            .to_owned(),
                    ),
                    _ => None,
                },
                Slot::Helmet => match rack.card.unwrap_or(old) {
                    Item::Helmet(Helmet::ListeningHeadset) => Some(
                        "A mark never says who it is, and the first ones come on your second turn."
                            .to_owned(),
                    ),
                    Item::Helmet(Helmet::ThermalVisor) => Some(
                        "Silt are as cold as their water, so this agent cannot see one at all."
                            .to_owned(),
                    ),
                    _ => Some("A helmet changes what an agent senses. None of them stop damage.".to_owned()),
                },
            };
            if let Some(note) = note {
                p.spawn(self.label(note, 14., INK, false));
            }
            if let Some(tip) = tip(&city.campaign).filter(|_| rack.card.is_none()) {
                p.spawn(self.label(tip, 14., GREEN, true));
            }
            let Some(card) = rack.card else { return };
            let maker = offer(&city.campaign, card).map(|line| (line, Action::Buy(card)));
            let ferrymen = market(&city.campaign, card).map(|line| (line, Action::Smuggle(card)));
            for ((text, open), action) in [maker, ferrymen].into_iter().flatten() {
                p.spawn(row(12.)).with_children(|p| {
                    if !open {
                        p.spawn(self.label(text, 14., SEAL, true));
                        return;
                    }
                    let key = self.keys.key(Bind::Buy).into();
                    self.control(p, action, text, Some(key));
                    let funds = format!("{} funds left", city.campaign.funding());
                    p.spawn(self.label(funds, 14., INK, false));
                });
            }
        });
    }

    fn gear_card(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        worn: Loadout,
        [lit, brief, tight, narrow]: [bool; 4],
        item: Item,
        supply: Supply,
    ) {
        let equipped = worn.carries(item);
        let picture = match self.size.y {
            _ if self.small && brief => 40.,
            _ if self.small => 56.,
            _ if brief => 60.,
            y if y < 700. => 72.,
            _ => 100.,
        };
        // The whole phrase takes two lines on the narrowest cards.
        let none = if narrow { "None" } else { "None in stores" };
        let (status, color) = match supply {
            _ if equipped => ("Equipped".to_owned(), GREEN),
            Supply::Limited { free: 0, .. } => {
                let who = holders(&city.campaign, item);
                let status = match who {
                    Some(who) => format!("With {who}"),
                    None if item.is_for_friends() && city.campaign.price(item).is_none() => {
                        "Friends only".into()
                    }
                    None if item.is_secret() => "Allies lend it".into(),
                    None => none.into(),
                };
                (status, SEAL)
            }
            Supply::Limited { .. } if item.is_secret() => ("On loan".to_owned(), INK),
            Supply::Limited { free, .. } => (format!("{free} in stores"), INK),
            _ if item.is_empty() => (String::new(), INK),
            Supply::Locked(_) => (none.to_owned(), SEAL),
            Supply::Unlimited => ("In stock".to_owned(), INK),
        };
        p.spawn((
            Action::Equip(item),
            frame(
                lit,
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(6)),
                    ..column(3.)
                },
            ),
        ))
        .with_children(|p| {
            p.spawn(self.symbols.gear(item, picture));
            if let Some(crest) = city
                .campaign
                .maker(item)
                .and_then(Maker::faction)
                .and_then(Crest::of)
            {
                // In the corner, so the name keeps the whole width.
                p.spawn(Node {
                    position_type: PositionType::Absolute,
                    top: px(5),
                    left: px(5),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(
                        self.symbols
                            .crest(crest, if self.small { 22. } else { 28. }),
                    );
                });
            }
            // Rows of five leave no width for the maker, whose crest is in the corner.
            let (text, size) = if tight {
                (name(item).to_owned(), 13.)
            } else {
                (branded(&city.campaign, item), 15.)
            };
            p.spawn((
                self.label(text, size, INK, true),
                TextLayout::justify(Justify::Center),
            ));
            // In the corner opposite the crest, because the longest names fill the card.
            if city.bookmarks.new_gear(&city.campaign, item) {
                let corner = Node {
                    position_type: PositionType::Absolute,
                    top: px(6),
                    right: px(8),
                    ..default()
                };
                p.spawn(corner)
                    .with_child(self.label("NEW", 13., SEAL, true));
            }
            if !brief {
                p.spawn((
                    self.label(effect(&city.campaign, item), 13., INK, false),
                    TextLayout::justify(Justify::Center),
                ));
            }
            p.spawn(self.label(status, 13., color, true));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::equipment::MainWeapon;

    #[test]
    fn items_in_a_slot_can_be_compared_line_by_line() {
        for old in Item::all() {
            for new in Item::all().filter(|new| new.slot() == old.slot()) {
                let labels = |item| facts(item).into_iter().map(|(label, _)| label);
                assert!(labels(old).eq(labels(new)), "{old:?} and {new:?}");
                assert_eq!(difference(old, new).is_empty(), old == new);
            }
        }
        let rifle = difference(
            Item::Main(MainWeapon::Carbine),
            Item::Main(MainWeapon::MarksmanRifle),
        );
        assert!(rifle.iter().any(|line| line.starts_with("Damage ")));
    }

    #[test]
    fn cards_name_the_maker_and_the_buying_line_says_why_it_cannot_sell() {
        let (mut c, _) = Campaign::prototype();
        let rifle = Item::Main(MainWeapon::MarksmanRifle);
        assert_eq!(branded(&c, rifle), "Greaves marksman rifle");
        assert_eq!(
            branded(&c, Item::Armour(Armour::BulwarkPlate)),
            "Bureau Bulwark plate"
        );
        assert_eq!(branded(&c, Item::Armour(Armour::None)), "No armour");

        let line = |c: &Campaign| offer(c, rifle).unwrap();
        assert_eq!(line(&c), ("Buy from Greaves · 15 funds".into(), true));
        while c.can_buy(rifle).is_ok() {
            c.buy(rifle).unwrap();
        }
        let (short, open) = line(&c);
        assert!(!open && short.ends_with(explain(CityError::InsufficientFunds)));
        let refuses = |maker| offer_line(&c, rifle, maker, 15, Some(CityError::SupplierRefuses));
        assert_eq!(
            refuses(Maker::Greaves),
            "Greaves Ordnance refuses to sell · Standing 0 with the Founders’ Reserve"
        );
        assert_eq!(
            refuses(Maker::Pax),
            "Pax Mutual refuses to sell · Standing 0"
        );
        assert!(offer(&c, Item::Main(MainWeapon::Carbine)).is_none());
    }

    #[test]
    fn a_friends_only_item_is_listed_with_what_it_takes_to_buy_it() {
        let (c, _) = Campaign::prototype();
        for item in Item::all().filter(|item| item.is_for_friends()) {
            assert!(cards(&c, item.slot()).iter().any(|(card, _)| *card == item));
            let (line, sells) = offer(&c, item).unwrap();
            let needs = format!("sells this only to friends · Standing 0 of {FRIENDLY}");
            assert!(!sells && line.contains(&needs), "{line}");
        }
    }

    #[test]
    fn nobody_mentions_an_allys_secret_to_anybody_else() {
        let (mut c, _) = Campaign::prototype();
        let secrets: Vec<_> = Item::all().filter(|item| item.is_secret()).collect();
        let hidden =
            |c: &Campaign, item: Item| !cards(c, item.slot()).iter().any(|(card, _)| *card == item);
        assert!(!secrets.is_empty() && secrets.iter().all(|&item| hidden(&c, item)));
        c.preserve_escape_from(10_000);
        for _ in 0..30 {
            c.wait().unwrap();
            assert!(
                secrets.iter().all(|&item| hidden(&c, item)),
                "day {}",
                c.day()
            );
        }
    }

    #[test]
    fn the_ferrymen_are_offered_once_the_maker_refuses() {
        use sim::{battle::Outcome, results::mission_report, sites::RESERVE};
        let (mut c, _) = Campaign::prototype();
        let rifle = Item::Main(MainWeapon::MarksmanRifle);
        assert_eq!(market(&c, rifle), None, "the maker is cheaper");
        let open = c.districts().iter().map(|d| d.id);
        let district = open.into_iter().find(|&d| c.incident(d).is_some());
        let plan = c.launch(district.unwrap()).unwrap();
        let mut report = mission_report(&plan.start(), plan.context);
        report.outcome = Some(Outcome::EnemyWon);
        report.standing.faction = RESERVE;
        report.standing.from_collateral = -40;
        let squad = plan.lineup.into_iter().flat_map(|l| l.members());
        report.soldiers = squad
            .map(|agent| sim::soldiers::Service::returned(agent, 0, false))
            .collect();
        c.debrief(&report).unwrap();
        let (refused, sells) = offer(&c, rifle).unwrap();
        assert!(!sells && refused.starts_with("Greaves Ordnance refuses"));
        let line = "Buy from the Ferrymen · 25 funds · No questions";
        assert_eq!(market(&c, rifle), Some((line.into(), true)));
        while c.can_smuggle(rifle).is_ok() {
            c.smuggle(rifle).unwrap();
        }
        let (short, sells) = market(&c, rifle).unwrap();
        assert!(!sells && short.ends_with(explain(CityError::InsufficientFunds)));
        // They have no ordinary carbines, and nothing from makers who still sell.
        assert_eq!(market(&c, Item::Main(MainWeapon::Carbine)), None);
        assert_eq!(market(&c, Item::Armour(Armour::Plate)), None);
    }

    #[test]
    fn a_restricted_item_is_announced_and_offered_until_it_is_sold() {
        let (mut c, _) = Campaign::prototype();
        c.preserve_escape_from(10_000);
        let suit = Item::Armour(Armour::SealedSuit);
        let listed = |c: &Campaign| cards(c, Slot::Armour).iter().any(|(i, _)| *i == suit);
        assert!(!listed(&c) && tip(&c).is_none());
        while c.restricted_goods() != Some(suit) || c.funding() < sim::makers::RESTRICTED_PRICE {
            // While a maker sells it for less, nobody mentions the Ferrymen.
            if let Some(goods) = c.restricted_goods()
                && !matches!(
                    c.can_buy(goods),
                    Err(CityError::SupplierRefuses | CityError::NotForSale)
                )
            {
                assert_eq!((tip(&c), market(&c, goods)), (None, None));
            }
            c.wait().unwrap();
        }
        assert!(listed(&c));
        assert_eq!(
            tip(&c).unwrap(),
            "The Ferrymen have one Conservancy sealed suit this week · 50 funds"
        );
        assert_eq!(offer(&c, suit), None);
        let line = "Buy from the Ferrymen · 50 funds · Only one";
        assert_eq!(market(&c, suit), Some((line.into(), true)));
        c.smuggle(suit).unwrap();
        assert!(listed(&c), "it is in the stores now");
        assert_eq!((tip(&c), market(&c, suit)), (None, None));
    }

    #[test]
    fn the_baton_names_both_of_its_blows() {
        let baton = Item::Secondary(Secondary::Baton);
        let subdue = format!("Subdue: {SUBDUE_DAMAGE} damage, {SUBDUE_AP} AP");
        let strike = format!("Unarmed strike: {UNARMED_DAMAGE} damage, {ATTACK_AP} AP");
        let shown = effect(&Campaign::prototype().0, baton);
        assert!(shown.contains(&subdue) && shown.contains(&strike));
        let change = difference(Item::Secondary(Secondary::Knife), baton);
        let damage =
            format!("Damage {ATTACK_DAMAGE} → Subdue {SUBDUE_DAMAGE}, strike {UNARMED_DAMAGE}");
        assert!(change.contains(&damage), "{change:?}");
    }

    #[test]
    fn arrows_stay_on_the_cards_that_are_listed() {
        let (campaign, _) = Campaign::prototype();
        let [none, vest, plate] = [Armour::None, Armour::Vest, Armour::Plate].map(Item::Armour);
        let go = |from, keys| step(&campaign, from, keys);
        let [left, right, up, down] = std::array::from_fn(|i| std::array::from_fn(|j| i == j));
        assert_eq!(go(none, right), Some(vest));
        assert_eq!(go(plate, left), Some(vest));
        assert_eq!(go(none, left), None);
        // Nothing is invented yet, so the coat is alone in the second row.
        let coat = Item::Armour(Armour::WatchersCoat);
        assert_eq!(go(plate, right), Some(coat));
        assert_eq!(go(plate, down), Some(coat));
        assert_eq!(go(coat, up), Some(none));
        assert_eq!([go(coat, right), go(coat, down)], [None, None]);
        let main = |weapon| Item::Main(weapon);
        let [carbine, shotgun] = [MainWeapon::Carbine, MainWeapon::Shotgun].map(main);
        let heavy = main(MainWeapon::HeavyGun);
        assert_eq!(go(shotgun, right), Some(heavy));
        assert_eq!(go(heavy, right), None);
        assert_eq!(go(carbine, down), Some(shotgun), "after three guns");
    }
}
