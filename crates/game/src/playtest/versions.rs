//! What each recording version brought. A new feature starts with a constant here.

/// What a recording is saved as now.
pub(super) const VERSION: u8 = 66;
/// The first version whose patrols bring their employer's own item (ADR 0022).
pub(super) const SIGNATURE: u8 = 66;
/// The first version that can field a Murmuration (ADR 0061).
pub(super) const MURMURATION: u8 = 63;
/// First version with additional ways to earn uncanny Knacks.
pub(super) const UNCANNY_DEEDS: u8 = 60;
/// The first version with the secret technology that allies lend (ADR 0057).
pub(super) const SECRETS: u8 = 59;
/// First version with the seal, the lamp, the stand-in projector and the litany.
pub(super) const MORE_SECRETS: u8 = 61;
/// First version with the Garrison rifle and the Vatborn on loan.
pub(super) const LAST_SECRETS: u8 = 64;
/// The first version that can field a Husk (ADR 0060).
pub(super) const HUSK: u8 = 58;
/// Personal press contact, Veteran slots and AP training.
pub(super) const VETERANS: u8 = 57;
/// The first version whose Reflex grows in the field.
pub(super) const REFLEXES: u8 = 56;
/// The first version that can field a Borer (ADR 0059).
pub(super) const BORER: u8 = 55;
/// The first version with helmets (ADR 0024).
pub(super) const HELMETS: u8 = 54;
/// The first version with help from allies (ADR 0057).
pub(super) const ALLIANCES: u8 = 53;
/// The first version whose Old Garrison brings a breaching charge.
pub(super) const BREACH: u8 = 50;
/// The first version with expanded knacks and pair histories (ADR 0037).
pub(super) const TALENTS: u8 = 51;
/// The first version with an item from every faction that anyone can buy (ADR 0058).
pub(super) const OPEN_RANGE: u8 = 49;
/// The first version with the items for friends (ADR 0058).
pub(super) const FRIENDS_RANGE: u8 = 52;
/// The first version whose Ferrymen come for a crate.
pub(super) const GOODS: u8 = 48;
/// The first version that counts deeds towards the third set of knacks.
pub(super) const STREETCRAFT: u8 = 47;
/// The first version that counts deeds towards the second set of knacks.
pub(super) const FIELDCRAFT: u8 = 45;
/// The first version whose squad starts in pairs by turn order.
pub(super) const SPREAD: u8 = 40;
/// The first version that names who works below, and whose opening takes nobody (ADR 0054).
pub(super) const CHANGED: u8 = 37;
/// The first recording whose patrols can use what the Bureau shared (ADR 0016).
pub(super) const GIFTS: u8 = 39;
/// The raid on the office joined the standalone cases.
pub(super) const OFFICE_RAID: u8 = 42;
/// The first version to record what is on the belt.
pub(super) const BELTS: u8 = 33;
/// The first version to record what is on the back.
pub(super) const BACKPACKS: u8 = 44;
/// The first version whose patrols have a name.
pub(super) const NAMED: u8 = 36;
/// The first version whose dead drop their gear.
pub(super) const SALVAGE: u8 = 35;
/// The first version that can field an agent with muscle grafts.
pub(super) const GRAFTS: u8 = 38;
