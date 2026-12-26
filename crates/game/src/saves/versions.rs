//! What each journal version brought. A new feature starts with a constant here.

/// What a journal is saved as now.
pub const VERSION: u8 = SIGNATURE;
/// First version in which a patrol brings its employer's own item (ADR 0022).
pub(super) const SIGNATURE: u8 = 84;
/// First journal that can sign and issue orders under the Continuity Charter.
pub(super) const CHARTER: u8 = 83;
/// First version with the projects behind the Borer, the Husk and the Murmuration, and what
/// they lead to (ADR 0016).
pub(super) const INVENTIONS: u8 = 82;
/// First version in which a Murmuration can come with a patrol (ADR 0061).
pub(super) const MURMURATION: u8 = 79;
/// First version with additional ways to earn uncanny Knacks.
pub(super) const UNCANNY_DEEDS: u8 = 75;
/// First version with the secret technology that allies lend (ADR 0057).
pub(super) const SECRETS: u8 = 74;
/// First version with the seal, the lamp, the stand-in projector and the litany.
pub(super) const MORE_SECRETS: u8 = 76;
/// First version with the Garrison rifle and the Vatborn on loan.
pub(super) const LAST_SECRETS: u8 = 80;
/// First version in which friends send tip-offs (ADR 0057).
pub(super) const TIPS: u8 = 81;
/// First version in which a Husk can come with a patrol (ADR 0060).
pub(super) const HUSK: u8 = 73;
/// Personal press contact, Veteran slots and AP training.
pub(super) const VETERANS: u8 = 72;
/// First version in which Reflex grows in the field (ADR 0029).
pub(super) const REFLEXES: u8 = 71;
/// First version in which a Borer can come with a patrol (ADR 0059).
pub(super) const BORER: u8 = 70;
/// Older laboratory work orders keep their original price on every replay.
pub(super) const LAB_PRICE: u8 = 69;
/// First version with helmets to choose (ADR 0024).
pub(super) const HELMETS: u8 = 68;
/// First version with alliances (ADR 0057).
pub(super) const ALLIANCES: u8 = 67;
/// First journal that can commission civilian suppression therapy.
pub(super) const SUPPRESSION: u8 = 66;
/// First version in which the Ferrymen also have one restricted item a week (ADR 0053).
pub(super) const RESTRICTED: u8 = 65;
/// First version with the items that each faction sells only to its friends (ADR 0058).
pub(super) const FRIENDS_RANGE: u8 = 64;
/// First version with expanded knacks and pair histories (ADR 0037).
pub(super) const TALENTS: u8 = 63;
/// First version in which the Ferrymen sell to the Bureau (ADR 0053).
pub(super) const MARKET: u8 = 60;
/// The first version whose Old Garrison brings a breaching charge.
pub(super) const BREACH: u8 = 62;
/// First version with an item from every faction that anyone can buy (ADR 0058).
pub(super) const OPEN_RANGE: u8 = 59;
/// First version in which the Ferrymen come for a crate (ADR 0053).
pub(super) const GOODS: u8 = 58;
/// First version in which Evenhand lends to the Bureau (ADR 0053).
pub(super) const LENDER: u8 = 57;
/// First version in which friendly factions give better terms (ADR 0057).
pub(super) const FRIENDS: u8 = 54;
/// First version that counts deeds towards the second set of knacks (ADR 0037).
pub(super) const FIELDCRAFT: u8 = 52;
/// The first version that counts deeds towards the third.
pub(super) const STREETCRAFT: u8 = 56;
/// First version in which the Bureau can raid a building (ADR 0056).
pub(super) const FORAYS: u8 = 49;
/// First version whose squad starts in pairs by turn order (ADR 0037).
pub(super) const SPREAD: u8 = 46;
/// First version whose opening takes nobody and casts a changed worker (ADR 0054).
pub(super) const CHANGED: u8 = 42;
/// First version whose office can be raided (ADR 0017).
pub(super) const RAIDS: u8 = 48;
/// First version whose patrols belong to a named group that keeps its client secret
/// (ADR 0053).
pub(super) const NAMED: u8 = 41;
/// First version whose patrols carry their employer's kit (ADR 0022).
pub(super) const ISSUED: u8 = 35;
/// The first journal that can dig below the office.
pub(super) const DIGGING: u8 = 34;
/// The first journal with case boards (ADR 0016).
pub(super) const BOARDS: u8 = 38;
/// The first version to store the campaign seed. Earlier saves all used `PROTOTYPE_SEED`.
pub(super) const SEEDED: u8 = 19;
/// The first version to bring captives home. Older reports listed them and let them go.
pub(super) const CAPTIVES: u8 = 30;
/// First version in which captives can be questioned (ADR 0027).
pub(super) const QUESTIONS: u8 = 37;
/// First version in which agents choose their equipment (ADR 0024).
pub(super) const LOADOUTS: u8 = 31;
/// First version with belt items, and with buying more of them (ADR 0024).
pub(super) const BELTS: u8 = 36;
/// First version with backpacks (ADR 0024).
pub(super) const BACKPACKS: u8 = 51;
/// The first version whose missions can cost the Bureau gear.
pub(super) const SALVAGE: u8 = 39;
/// First version with makers, who sell more than belt items and can refuse.
pub(super) const MAKERS: u8 = 40;
/// First version with professionals on the payroll and leased rooms (ADR 0017, 0048).
pub(super) const BUREAU: u8 = 45;
/// First version in which findings can be shared (ADR 0016).
pub(super) const SHARING: u8 = 44;
/// The first version that can give an agent muscle grafts (research H6).
pub(super) const GRAFTS: u8 = 43;
/// First version with the research web (ADR 0016).
pub(super) const RESEARCH: u8 = 32;

/// The three secrets that allies lent first. The others came later.
pub(crate) fn is_first_secret(item: sim::equipment::Item) -> bool {
    use sim::equipment::{Belt, Item};
    let Item::Belt(_, belt) = item else {
        return false;
    };
    matches!(
        belt,
        Belt::CrowdStunner | Belt::MainsKey | Belt::KeystoneCharge
    )
}

/// The first version whose journals can name `item`. Add a line here with each new range.
pub(super) fn introduced(item: sim::equipment::Item) -> u8 {
    use sim::equipment::{Backpack, Belt, Item};
    match item {
        Item::Belt(_, Belt::HomeCharge | Belt::LastStand)
        | Item::Backpack(Backpack::CuttingRig | Backpack::FlightHarness) => INVENTIONS,
        Item::Helmet(_) => HELMETS,
        Item::Main(_) if item.is_secret() => LAST_SECRETS,
        _ if is_first_secret(item) => SECRETS,
        _ if item.is_secret() => MORE_SECRETS,
        _ if item.is_open_range() => OPEN_RANGE,
        _ if item.is_for_friends() => FRIENDS_RANGE,
        Item::Backpack(_) => BACKPACKS,
        Item::Belt(..) => BELTS,
        Item::Main(_) | Item::Secondary(_) | Item::Armour(_) => LOADOUTS,
    }
}

/// The first version whose journals can start `project`.
pub(super) fn proposed(project: sim::projects::Project) -> u8 {
    use sim::projects::Project::*;
    match project {
        HomeCharges | SedativeDarts | SpotterDrone | GutStone | HuskTissue | FlockDissection
        | CuttingRig | LastStand | FlightHarness => INVENTIONS,
        _ => RESEARCH,
    }
}
