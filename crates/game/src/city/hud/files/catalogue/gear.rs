//! The Daybook's pages about equipment. A page shows the picture, the maker and the numbers
//! that the equipment screen shows. Only the sentence is written here.
use super::super::loadout::{cell_shots, effect, numbers};
use super::*;
use sim::{
    city::Supply,
    equipment::{Armour, Backpack, Belt, Helmet, MainWeapon, Pouch, Secondary},
};

/// Every item with a page of its own. The carbine has a card, and an empty slot has nothing
/// to say. A belt item fits either pouch, so the first stands for both.
pub(super) fn all() -> impl Iterator<Item = Item> {
    Item::all().filter(|&item| {
        !item.is_empty()
            && item != Item::Main(MainWeapon::Carbine)
            && !matches!(item, Item::Belt(Pouch::Second, _))
    })
}

/// The pages the campaign has. Nothing hints at an item that waits for
/// research, or at what only an ally would show us.
pub(super) fn listed(c: &Campaign) -> impl Iterator<Item = Item> {
    all().filter(|&item| c.knows_of(item) && !matches!(c.supply(item), Supply::Locked(_)))
}

pub(super) fn drawer(item: Item) -> Drawer {
    match item {
        Item::Main(_) | Item::Secondary(_) => Drawer::Weapons,
        Item::Armour(_) | Item::Helmet(_) | Item::Backpack(_) => Drawer::Armour,
        Item::Belt(..) => Drawer::Belt,
    }
}

/// The items with a painting. The rest show their picture from the equipment screen.
pub(super) fn picture(item: Item) -> Option<&'static str> {
    Some(match item {
        Item::Main(MainWeapon::MarksmanRifle) => "marksman-rifle",
        Item::Secondary(Secondary::Knife) => "knife",
        Item::Secondary(Secondary::Baton) => "baton",
        Item::Secondary(Secondary::Pistol) => "pistol",
        Item::Secondary(Secondary::SuppressedPistol) => "suppressed-pistol",
        Item::Armour(Armour::Vest) => "vest",
        Item::Armour(Armour::Plate) => "plate",
        Item::Armour(Armour::Composite) => "composite-vest",
        Item::Armour(Armour::SealedSuit) => "sealed-suit",
        Item::Armour(Armour::BulwarkPlate) => "bulwark-plate",
        Item::Belt(_, Belt::SteamCanister) => "steam-canister",
        Item::Belt(_, Belt::BreachingCharge) => "breaching-charge",
        _ => return None,
    })
}

/// No digits: every number comes from the rules.
pub(super) fn description(item: Item) -> &'static str {
    match item {
        Item::Main(MainWeapon::Carbine) => super::description(Card::Carbine),
        Item::Main(MainWeapon::MarksmanRifle) => {
            "For whoever has the long view and the patience. It is no help in a stairwell."
        }
        Item::Main(MainWeapon::CellCarbine) => {
            "It puts current where the bullet goes. Look at the floor before you fire."
        }
        Item::Main(MainWeapon::Shotgun) => {
            "Made for one room at a time. Close up, it moves people."
        }
        Item::Main(MainWeapon::HeavyGun) => {
            "It gets through whatever they are hiding behind. Keep someone close to whoever carries it."
        }
        Item::Main(MainWeapon::GarrisonRifle) => {
            "The Reserve never says what its garrison was for. Somebody has to tell you where to point it."
        }
        Item::Secondary(Secondary::Knife) => {
            "Quiet, cheap and issued to everyone. You have to be standing next to them."
        }
        Item::Secondary(Secondary::Baton) => "For people you would rather ask questions of.",
        Item::Secondary(Secondary::Pistol) => {
            "Something to fall back on when the main weapon is wrong for the room."
        }
        Item::Secondary(Secondary::SuppressedPistol) => {
            "The street outside does not hear it. The next room still might."
        }
        Item::Secondary(Secondary::Hammer) => {
            "Caisson crews open walls with it. People are not what it is for."
        }
        Item::Secondary(Secondary::Loudhailer) => {
            "Senate issue, for crowd safety. People walk to an exit when they are told firmly. Everyone else hears it too."
        }
        Item::Secondary(Secondary::RiotShield) => {
            "Pax stands behind these on parade days. It only covers the way you are facing."
        }
        Item::Secondary(Secondary::SedativePistol) => {
            "House Amarant developed it for difficult patients. Restrain them before they wake."
        }
        Item::Armour(Armour::None) | Item::Belt(_, Belt::None) | Item::Backpack(Backpack::None) => {
            ""
        }
        Item::Armour(Armour::Vest) => "Ivory plates over blue cloth. Every agent has one.",
        Item::Armour(Armour::Plate) => {
            "It stops more and it weighs more. Allow extra time to get anywhere."
        }
        Item::Armour(Armour::Composite) => {
            "Our own work. It stops more than the vest and slows nobody down."
        }
        Item::Armour(Armour::SealedSuit) => {
            "For flooded floors with a cable in them. Check the seals before you go in, not after."
        }
        Item::Armour(Armour::BulwarkPlate) => {
            "Cut to the pattern of the plates we took off a Bulwark. It is lighter than it has any right to be."
        }
        Item::Armour(Armour::WatchersCoat) => {
            "Skyward makes them for the night watch. Some things are slower to notice whoever is wearing one."
        }
        Item::Helmet(Helmet::Standard) => {
            "Everyone starts with one. It keeps the dust out and leaves the rest to you."
        }
        Item::Helmet(Helmet::RangeVisor) => {
            "For whoever watches the far end of the street. Have someone else watch the near end."
        }
        Item::Helmet(Helmet::TunnelHelmet) => {
            "Caisson crews hang mirrors on the brim, because in a tunnel trouble comes from behind."
        }
        Item::Helmet(Helmet::FlashVisor) => {
            "It is dark enough for a flash, and so it is dark the rest of the time too."
        }
        Item::Helmet(Helmet::ListeningHeadset) => {
            "Panorama made it for studio work. Keep the shooting down, or all you hear is shooting."
        }
        Item::Helmet(Helmet::ThermalVisor) => {
            "It finds the warm ones. Not everything down there is warm."
        }
        Item::Belt(_, Belt::SteamCanister) => {
            "A white wall when you need one. It hides both sides."
        }
        Item::Belt(_, Belt::BreachingCharge) => {
            "Set it, step back and wait. It does not care who is on the other side."
        }
        Item::Belt(_, Belt::FieldStim) => {
            "It puts a fallen agent back on their feet. It does nothing about why they fell."
        }
        Item::Belt(_, Belt::FoamCanister) => {
            "Watershed’s answer to a fire, in a size you can throw."
        }
        Item::Belt(_, Belt::FlashCanister) => {
            "Whoever throws it looks away. Tell the others to do the same."
        }
        Item::Belt(_, Belt::DecoySpeaker) => {
            "It plays gunfire from somewhere you are not. A guard with a post will look, and stay."
        }
        Item::Belt(_, Belt::SpareCell) => "It fits the cell carbine and nothing else.",
        Item::Belt(_, Belt::Tonic) => {
            "House Amarant calls it a restorative. The bill comes when the turn ends."
        }
        Item::Belt(_, Belt::GagOrder) => {
            "One signature, one witness. The Senate does not issue the same one twice."
        }
        Item::Belt(_, Belt::GasCanister) => {
            "People walk away from the smell. Any flame will find it, so be somewhere else."
        }
        Item::Belt(_, Belt::WaterCanister) => {
            "A puddle where you want one. Check what else likes water first."
        }
        Item::Belt(_, Belt::ShapedCharge) => {
            "Everything goes into the wall. Whoever is beside it keeps their eyebrows."
        }
        Item::Belt(_, Belt::WardingChalk) => {
            "Skyward will not say why it works. People can walk straight over it."
        }
        Item::Belt(_, Belt::CrowdStunner) => {
            "Pax has never admitted to building it. Whoever holds it stays up, and nobody else does."
        }
        Item::Belt(_, Belt::MainsKey) => {
            "It fits every main in Daymark, which the Conservancy says is impossible. Look for a cable before you turn it."
        }
        Item::Belt(_, Belt::KeystoneCharge) => {
            "Caisson knows where every building wants to break. Be on another floor when this one does."
        }
        Item::Belt(_, Belt::MasterSeal) => {
            "A founding-era pass. Every lock in the city still knows it, though the Senate says there is only one."
        }
        Item::Belt(_, Belt::DaylightLamp) => {
            "Wellspring's own daylight in a jar. Walls do not stop it, and Wellspring will not say why."
        }
        Item::Belt(_, Belt::StandInProjector) => {
            "Panorama built it for actors who were late. It waves, if you ask it to."
        }
        Item::Belt(_, Belt::Litany) => {
            "A recording from Skyward's oldest chapel. Nobody on it is singing in a language we know."
        }
        Item::Belt(_, Belt::HomeCharge) => {
            "Mixed on the premises. It is stronger than the one we buy, and nobody has got it to be any smaller."
        }
        Item::Belt(_, Belt::LastStand) => {
            "Pressed from what keeps a Husk's shell walking. It works by itself, and it wears off."
        }
        Item::Backpack(Backpack::MedicalPack) => {
            "For anyone hurt and still standing. The injury stays in the report."
        }
        Item::Backpack(Backpack::SpotterDrone) => {
            "It sees round the corner so that nobody has to. Guards shoot at it."
        }
        Item::Backpack(Backpack::CuttingRig) => {
            "It goes through concrete the way the Borer did. The owner of the wall will still want paying."
        }
        Item::Backpack(Backpack::FlightHarness) => {
            "Built on the frame of a bird that should not have been able to fly. Look at where you will land."
        }
        Item::Backpack(Backpack::Jammer) => {
            "Panorama sells the cameras, and also this. The crew films again once you walk away."
        }
    }
}

/// What it does, then who makes it and how many the Bureau has.
pub(super) fn lines(c: &Campaign, item: Item) -> Vec<(&'static str, String)> {
    let mut lines = match item {
        Item::Main(main) => {
            let mut lines = unusual(item, Item::Main(MainWeapon::Carbine), 6);
            if main.weapon().electric {
                lines.push(("Its cell", cell_shots(c)));
            } else if let Some(shots) = main.weapon().shots() {
                lines.push(("Its magazine", format!("{shots} shots a mission")));
                lines.push(("Walls", "goes through one".into()));
            }
            lines
        }
        Item::Armour(_) => unusual(item, Item::Armour(Armour::Vest), 1),
        Item::Helmet(_) => unusual(item, Item::Helmet(Helmet::Standard), 2),
        Item::Secondary(Secondary::Knife | Secondary::Pistol | Secondary::SuppressedPistol) => {
            numbers(item)
        }
        // These do a job of their own, which a table of damage and range leaves out.
        Item::Secondary(_) | Item::Belt(..) | Item::Backpack(_) => {
            vec![("In use", effect(c, item))]
        }
    };
    if item.is_for_friends() {
        lines.push(("Sold to", "Friends of the maker only".into()));
    }
    if item.is_secret() {
        lines.push(("On loan", "One of each, while the alliance lasts".into()));
    }
    lines.extend(stock(c, item));
    lines
}

/// The first `always` numbers, then only those that differ from ordinary issue. There is no
/// second item on the page to compare the rest with.
fn unusual(item: Item, issue: Item, always: usize) -> Vec<(&'static str, String)> {
    let ordinary = numbers(issue);
    let lines = numbers(item).into_iter().enumerate();
    lines
        .filter(|(i, line)| *i < always || !ordinary.contains(line))
        .map(|(_, line)| line)
        .collect()
}

/// The maker, and what is left to issue today.
pub(super) fn stock(c: &Campaign, item: Item) -> Vec<(&'static str, String)> {
    let maker = c.maker(item).map(|maker| ("Made by", maker.name().into()));
    let stores = match c.supply(item) {
        Supply::Locked(_) => None,
        Supply::Unlimited => Some("As many as we need".to_owned()),
        Supply::Limited { owned: 0, .. } => Some("None yet".into()),
        Supply::Limited { free, owned } => Some(format!("{free} of {owned}")),
    };
    let stores = stores.map(|text| ("In stores", text));
    maker.into_iter().chain(stores).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_has_a_page_with_its_maker_and_its_stock() {
        let (c, _) = Campaign::prototype();
        let pages: Vec<_> = all().map(Topic::Item).collect();
        for item in Item::all().filter(|item| !item.is_empty()) {
            assert!(!description(item).is_empty(), "{item:?}");
            let paged = item == Item::Main(MainWeapon::Carbine)
                || pages
                    .iter()
                    .any(|page| page.item().map(Item::stored) == Some(item.stored()));
            assert!(paged, "{item:?}");
        }
        assert_eq!(
            Topic::Card(Card::Carbine).item(),
            Some(Item::Main(MainWeapon::Carbine))
        );
        let vest = lines(&c, Item::Armour(Armour::Vest));
        assert!(vest.contains(&("In stores", "As many as we need".into())));
        let plate = lines(&c, Item::Armour(Armour::Plate));
        assert!(plate.contains(&("In stores", "1 of 1".into())));
        let coat = lines(&c, Item::Armour(Armour::WatchersCoat));
        assert!(coat.contains(&("In stores", "None yet".into())));
        assert!(plate.contains(&("Shoves", "resisted".into())));
        assert!(!plate.iter().any(|(label, _)| *label == "Live water"));
        let shield = lines(&c, Item::Secondary(Secondary::RiotShield));
        assert!(shield.iter().any(|(label, _)| *label == "Sold to"));
        assert!(plate.contains(&("Made by", "Caisson Syndicate".into())));
    }

    #[test]
    fn an_item_that_waits_for_research_has_no_page() {
        let (c, _) = Campaign::prototype();
        let waiting: Vec<_> = all()
            .filter(|item| !listed(&c).any(|i| i == *item))
            .collect();
        let invented = [
            Item::Armour(Armour::Composite),
            Item::Armour(Armour::SealedSuit),
            Item::Armour(Armour::BulwarkPlate),
            Item::Belt(Pouch::First, Belt::HomeCharge),
            Item::Belt(Pouch::First, Belt::LastStand),
            Item::Backpack(Backpack::CuttingRig),
            Item::Backpack(Backpack::FlightHarness),
        ];
        // Nor does anything say what an ally would lend us.
        let (secret, waiting): (Vec<Item>, Vec<_>) =
            waiting.into_iter().partition(|item| item.is_secret());
        assert_eq!(secret.len(), 8);
        assert_eq!(waiting, invented);
        // One mark for both places: looking at the card reads the page.
        let mut looked = Bookmarks::default();
        looked.look_at(waiting[0]);
        assert!(looked.0.contains_key(&Topic::Item(waiting[0]).key()));
    }
}
