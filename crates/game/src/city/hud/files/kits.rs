//! Saved kits: a loadout with a name, to give to any agent (ADR 0024). A kit is the player's
//! own note, so the campaign does not know about it. Giving one is a run of equip orders.
use super::{
    loadout::{branded, frame, holders},
    *,
};
use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use serde::{Deserialize, Serialize};
use sim::{
    city::CityError,
    equipment::{Item, Loadout, Pouch, Slot},
};

/// As many as fit a 640 x 480 window.
pub(in crate::city) const MAX_KITS: usize = 6;
const MAX_NAME: usize = 18;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SavedKit", into = "SavedKit")]
pub struct Kit {
    pub name: String,
    pub loadout: Loadout,
}

/// A kit in the campaign file, with its items by key.
#[derive(Serialize, Deserialize)]
struct SavedKit {
    name: String,
    items: Vec<String>,
}

impl From<Kit> for SavedKit {
    fn from(kit: Kit) -> Self {
        Self {
            name: kit.name,
            items: kit.loadout.items().map(|item| item.key().into()).into(),
        }
    }
}

impl TryFrom<SavedKit> for Kit {
    type Error = &'static str;
    fn try_from(saved: SavedKit) -> Result<Self, Self::Error> {
        let keys = saved.items.iter();
        let items: Option<Vec<_>> = keys.map(|key| Item::from_key(key)).collect();
        Ok(Self {
            name: saved.name,
            loadout: items
                .and_then(|items| Loadout::from_items(&items))
                .ok_or("unknown equipment in a saved kit")?,
        })
    }
}

/// The open list of kits. The row after the last kit saves a new one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::city) struct Desk {
    pub at: usize,
    /// The name being typed for a new kit.
    pub naming: Option<String>,
    /// Delete was pressed once on this kit.
    pub doomed: bool,
}

impl Desk {
    pub fn select(&mut self, at: usize) {
        *self = Self {
            at,
            ..Self::default()
        };
    }
}

fn worn(c: &Campaign, id: SoldierId) -> Option<Loadout> {
    let mut members = c.roster().members().iter();
    members.find(|m| m.soldier.id == id).map(|m| m.loadout)
}

/// What giving a kit did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::city) struct Given {
    /// The equip orders that were accepted, in order.
    pub orders: Vec<Item>,
    /// What the stores could not supply. Those slots keep what they had.
    pub short: Vec<Item>,
}

/// Give an agent as much of a kit as the stores can supply.
pub(in crate::city) fn give(
    c: &mut Campaign,
    id: SoldierId,
    kit: Loadout,
) -> Result<Given, CityError> {
    let before = worn(c, id).ok_or(CityError::WrongSquad)?;
    let mut given = Given::default();
    // Empty the belt first, so an item can move from one pouch to the other.
    for slot in Pouch::ALL.map(Slot::Belt) {
        let old = before.item(slot);
        if !kit.carries(old) && !old.is_empty() {
            let empty = Item::Belt(
                match slot {
                    Slot::Belt(pouch) => pouch,
                    _ => continue,
                },
                sim::equipment::Belt::None,
            );
            c.equip(id, empty)?;
            given.orders.push(empty);
        }
    }
    let carries = |c: &Campaign, item| worn(c, id).is_some_and(|now| now.carries(item));
    for item in kit.items() {
        if carries(c, item) {
            continue;
        }
        match c.equip(id, item) {
            Ok(()) => given.orders.push(item),
            Err(CityError::OutOfStock | CityError::NotInvented | CityError::NoRoom) => {
                given.short.push(item);
            }
            Err(error) => return Err(error),
        }
    }
    for item in &given.short {
        let old = before.item(item.slot());
        // The other pouch may have taken it.
        if !carries(c, old) && c.equip(id, old).is_ok() {
            given.orders.push(old);
        }
    }
    if worn(c, id) == Some(before) {
        given.orders.clear();
    }
    Ok(given)
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl CityLayer {
    /// Save what an agent carries under the typed name. A name already in use replaces
    /// that kit. False if there is no name or no room.
    pub(in crate::city) fn save_kit(&mut self, desk: &mut Desk, id: SoldierId) -> bool {
        let name = desk.naming.as_deref().unwrap_or_default().trim().to_owned();
        let Some(loadout) = worn(&self.campaign, id).filter(|_| !name.is_empty()) else {
            return false;
        };
        let used = self.kits.iter().position(|k| same_name(&k.name, &name));
        let kit = Kit { name, loadout };
        let at = match used {
            Some(at) => {
                self.kits[at] = kit;
                at
            }
            None if self.kits.len() < MAX_KITS => {
                self.kits.push(kit);
                self.kits.len() - 1
            }
            None => return false,
        };
        desk.select(at);
        true
    }
}

/// While a kit is being named, every key belongs to its name.
pub(in crate::city) fn type_name(
    mut typed: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut selection: ResMut<Selection>,
    mut city: ResMut<CityLayer>,
) {
    let id = selection.loadout;
    let Some((id, mut desk)) = id.zip(selection.kits.clone().filter(|d| d.naming.is_some())) else {
        // The key that opened the field is not its first letter.
        typed.clear();
        return;
    };
    for key in typed.read().filter(|k| k.state == ButtonState::Pressed) {
        let Some(name) = &mut desk.naming else {
            break;
        };
        match &key.logical_key {
            Key::Enter => {
                city.save_kit(&mut desk, id);
            }
            Key::Escape => desk.naming = None,
            Key::Backspace => {
                name.pop();
            }
            _ => {
                let text = key.text.as_deref().unwrap_or_default().chars();
                let room = MAX_NAME.saturating_sub(name.chars().count());
                name.extend(text.filter(|c| !c.is_control()).take(room));
            }
        }
    }
    if selection.kits.as_ref() != Some(&desk) {
        selection.kits = Some(desk);
    }
    keys.reset_all();
}

impl Layout {
    pub(super) fn kit_list(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        id: SoldierId,
        worn: Loadout,
        desk: &Desk,
    ) {
        p.spawn(Node {
            flex_grow: 1.,
            flex_basis: px(0),
            min_width: px(0),
            ..column(if self.small { 4. } else { 8. })
        })
        .with_children(|p| {
            if !self.small {
                p.spawn(self.label("SAVED KITS", 14., GREEN, true));
            }
            for (i, kit) in city.kits.iter().enumerate() {
                let lit = desk.naming.is_none() && desk.at == i;
                self.kit_row(p, city, id, worn, kit, (i, lit));
            }
            if let Some(name) = &desk.naming {
                self.name_field(p, city, name);
                return;
            }
            p.spawn((
                Action::NameKit,
                frame(
                    desk.at >= city.kits.len(),
                    Node {
                        padding: UiRect::axes(px(10), px(if self.small { 3. } else { 7. })),
                        ..row(8.)
                    },
                ),
            ))
            .with_children(|p| {
                let text = format!("Save what {} carries as a kit…", id.name());
                p.spawn(self.label(text, 15., GREEN, true));
            });
            if let Some(kit) = city.kits.get(desk.at) {
                self.kit_detail(p, city, id, worn, kit, desk.doomed);
            } else if city.kits.is_empty() {
                let text = "A kit remembers all six slots. Give it to anyone later.";
                p.spawn(self.label(text, 14., INK, false));
            }
        });
    }

    fn kit_row(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        id: SoldierId,
        worn: Loadout,
        kit: &Kit,
        (index, lit): (usize, bool),
    ) {
        let short =
            give(&mut city.campaign.clone(), id, kit.loadout).map_or(0, |given| given.short.len());
        let (status, color) = match short {
            _ if worn == kit.loadout => ("Equipped".to_owned(), GREEN),
            0 => ("Ready".to_owned(), INK),
            n => (format!("{n} missing"), SEAL),
        };
        p.spawn((
            Action::Kit(index),
            frame(
                lit,
                Node {
                    padding: UiRect::axes(px(10), px(if self.small { 2. } else { 5. })),
                    ..row(4.)
                },
            ),
        ))
        .with_children(|p| {
            p.spawn(Node {
                flex_grow: 1.,
                flex_basis: px(0),
                min_width: px(0),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_child(self.label(&kit.name, 15., INK, true));
            let picture = if !self.small && self.size.x >= 1200. {
                46.
            } else {
                38.
            };
            for item in kit.loadout.items() {
                p.spawn(self.symbols.gear(item, picture));
            }
            p.spawn(Node {
                width: px(74),
                flex_shrink: 0.,
                justify_content: JustifyContent::End,
                ..default()
            })
            .with_child(self.label(status, 13., color, true));
        });
    }

    fn kit_detail(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        id: SoldierId,
        worn: Loadout,
        kit: &Kit,
        doomed: bool,
    ) {
        let c = &city.campaign;
        let mut after = c.clone();
        let short = give(&mut after, id, kit.loadout)
            .map(|given| given.short)
            .unwrap_or_default();
        let now = self::worn(&after, id).unwrap_or(worn);
        let takes: Vec<_> = Slot::ALL
            .into_iter()
            .filter(|&slot| now.item(slot) != worn.item(slot))
            .map(|slot| match now.item(slot) {
                Item::Belt(..) | Item::Backpack(_) if now.item(slot).is_empty() => {
                    format!("nothing in {}", super::loadout::title(slot).to_lowercase())
                }
                item => branded(c, item),
            })
            .collect();
        let name = id.name();
        let text = match takes.as_slice() {
            [] if short.is_empty() => format!("{name} already carries this kit."),
            [] => format!("Nothing changes for {name}."),
            _ => format!("{name} takes: {}", takes.join(", ")),
        };
        p.spawn(self.label(text, 14., INK, false));
        if !short.is_empty() {
            let missing: Vec<_> = short
                .iter()
                .map(|&item| {
                    let item_name = super::loadout::name(item).to_lowercase();
                    match holders(c, item) {
                        Some(who) => format!("{item_name} (with {who})"),
                        None => format!("{item_name} (none in stores)"),
                    }
                })
                .collect();
            let text = format!("Not available: {}", missing.join(", "));
            p.spawn(self.label(text, 14., SEAL, true));
        }
        let key = self.keys.key(Bind::DropKit).into();
        let text = if doomed {
            format!("Press again to delete {}", kit.name)
        } else {
            "Delete kit".to_owned()
        };
        p.spawn(row(8.))
            .with_children(|p| self.control(p, Action::DropKit, text, Some(key)));
    }

    fn name_field(&self, p: &mut ChildSpawnerCommands, city: &CityLayer, name: &str) {
        p.spawn(frame(
            true,
            Node {
                padding: UiRect::axes(px(10), px(5)),
                ..row(8.)
            },
        ))
        .with_children(|p| {
            p.spawn(self.label("Name", 14., GREEN, true));
            p.spawn(self.label(format!("{name}|"), 15., INK, true));
        });
        let used = city.kits.iter().any(|k| same_name(&k.name, name));
        let hint = if used {
            "This replaces the kit with the same name."
        } else if city.kits.len() >= MAX_KITS {
            "No room for another kit. Type a saved name to replace it."
        } else {
            "Type a name for this kit."
        };
        p.spawn(self.label(hint, 14., INK, false));
        p.spawn(row(8.)).with_children(|p| {
            self.control(p, Action::SaveKit, "Save", Some(ENTER));
            self.control(p, Action::Slots, "Cancel", Some(ESC));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::equipment::{Armour, Backpack, Belt};

    fn dressed(c: &mut Campaign, id: SoldierId, items: &[Item]) {
        for &item in items {
            c.equip(id, item).unwrap();
        }
    }

    #[test]
    fn a_kit_gives_what_it_can_and_leaves_the_other_slots_alone() {
        let (mut c, _) = Campaign::prototype();
        let [a, b, d] = [0, 1, 2].map(|i| c.roster().members()[i].soldier.id);
        let pack = Item::Backpack(Backpack::MedicalPack);
        let jammer = Item::Backpack(Backpack::Jammer);
        dressed(&mut c, a, &[Item::Armour(Armour::Plate), pack]);
        dressed(&mut c, b, &[pack]);
        dressed(&mut c, d, &[jammer]);
        let kit = worn(&c, a).unwrap();
        // Every medical pack and the only plate are out.
        let before = c.clone();
        let given = give(&mut c, d, kit).unwrap();
        assert_eq!(given.short, [Item::Armour(Armour::Plate), pack]);
        assert!(given.orders.is_empty());
        assert_eq!(c, before);

        dressed(&mut c, a, &[Item::Armour(Armour::None)]);
        let given = give(&mut c, d, kit).unwrap();
        assert_eq!(given.orders, [Item::Armour(Armour::Plate)]);
        assert_eq!(given.short, [pack]);
        assert_eq!(worn(&c, d).unwrap().backpack, Backpack::Jammer);
    }

    #[test]
    fn a_kit_moves_the_last_charge_from_one_pouch_to_the_other() {
        let (mut c, _) = Campaign::prototype();
        let [a, b] = [0, 1].map(|i| c.roster().members()[i].soldier.id);
        let charge = |pouch| Item::Belt(pouch, Belt::BreachingCharge);
        // Leave none in the stores.
        dressed(&mut c, a, &[charge(Pouch::First)]);
        for pouch in Pouch::ALL {
            let _ = c.equip(b, charge(pouch));
        }
        assert!(matches!(
            c.supply(charge(Pouch::First)),
            sim::city::Supply::Limited { free: 0, .. }
        ));
        let mut kit = worn(&c, a).unwrap();
        kit.belt = [Belt::None, Belt::BreachingCharge];
        let mut replayed = c.clone();
        let given = give(&mut c, a, kit).unwrap();
        assert!(given.short.is_empty());
        assert_eq!(worn(&c, a), Some(kit));
        // The orders alone lead to the same campaign, which is all a save records.
        dressed(&mut replayed, a, &given.orders);
        assert_eq!(replayed, c);
    }

    #[test]
    fn a_name_is_needed_and_a_used_one_replaces_its_kit() {
        let mut city = CityLayer::prototype();
        let id = city.campaign.roster().members()[0].soldier.id;
        let save = |city: &mut CityLayer, name: &str| {
            let mut desk = Desk {
                naming: Some(name.into()),
                ..default()
            };
            city.save_kit(&mut desk, id).then_some(desk.at)
        };
        assert_eq!(save(&mut city, "  "), None);
        for i in 0..MAX_KITS {
            assert_eq!(save(&mut city, &format!("Kit {i}")), Some(i));
        }
        assert_eq!(save(&mut city, "One more"), None);
        city.campaign.equip(id, Item::Armour(Armour::None)).unwrap();
        assert_eq!(save(&mut city, " kit 2 "), Some(2));
        assert_eq!(city.kits[2].loadout.armour, Armour::None);
        assert_eq!(city.kits.len(), MAX_KITS);
    }

    #[test]
    fn a_kit_is_saved_by_item_name() {
        let kit = Kit {
            name: "Medic".into(),
            loadout: Loadout {
                backpack: Backpack::MedicalPack,
                belt: [Belt::None, Belt::SteamCanister],
                ..default()
            },
        };
        let mut json = serde_json::to_value(&kit).unwrap();
        assert_eq!(serde_json::from_value::<Kit>(json.clone()).unwrap(), kit);
        json["items"][0] = "a stick".into();
        assert!(serde_json::from_value::<Kit>(json).is_err());
    }
}
