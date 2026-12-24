//! One agent's equipment (ADR 0024). Every item the Bureau can issue is listed.
use super::*;
use sim::{
    battle::{ATTACK_AP, ATTACK_DAMAGE, SUBDUE_AP, SUBDUE_DAMAGE},
    city::Supply,
    civilians::MUFFLED_RADIUS,
    equipment::{Armour, BULK_STEP, Item, MainWeapon, Secondary, UNARMED_DAMAGE},
    ranged::Weapon,
};

pub(super) fn name(item: Item) -> &'static str {
    match item {
        Item::Main(MainWeapon::Carbine) => "Carbine",
        Item::Main(MainWeapon::MarksmanRifle) => "Marksman rifle",
        Item::Secondary(Secondary::Knife) => "Knife",
        Item::Secondary(Secondary::Baton) => "Stun baton",
        Item::Secondary(Secondary::Pistol) => "Pistol",
        Item::Secondary(Secondary::SuppressedPistol) => "Suppressed pistol",
        Item::Armour(Armour::None) => "No armour",
        Item::Armour(Armour::Vest) => "Vest",
        Item::Armour(Armour::Plate) => "Plate armour",
        Item::Armour(Armour::Composite) => "Composite vest",
        Item::Armour(Armour::SealedSuit) => "Sealed suit",
        Item::Armour(Armour::BulwarkPlate) => "Bulwark plate",
    }
}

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

fn effect(item: Item) -> String {
    match item {
        Item::Main(main) => gun(main.weapon()),
        Item::Secondary(Secondary::Knife) => {
            format!("{ATTACK_DAMAGE} damage in melee · {ATTACK_AP} AP · No gunfire")
        }
        Item::Secondary(Secondary::Baton) => {
            format!("{SUBDUE_DAMAGE} damage in melee · {SUBDUE_AP} AP · Knocks out, never kills")
        }
        Item::Secondary(sidearm) => sidearm.sidearm().map(gun).unwrap_or_default(),
        Item::Armour(Armour::None) => "Nothing to stop a hit".into(),
        Item::Armour(Armour::Vest) => {
            format!("Stops the first {} damage", Armour::Vest.points())
        }
        Item::Armour(Armour::Plate) => format!(
            "Stops the first {} damage · +{} AP per step · Resists shoves",
            Armour::Plate.points(),
            f32::from(BULK_STEP) / f32::from(sim::ap::UNITS_PER_AP)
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
    }
}

impl Layout {
    /// False if `id` is no longer on the roster.
    pub(in crate::city::hud) fn loadout(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        id: SoldierId,
    ) -> bool {
        let roster = city.campaign.roster();
        let Some(member) = roster.members().iter().find(|m| m.soldier.id == id) else {
            return false;
        };
        self.wide_sheet(commands, 760., |p| {
            p.spawn(row(12.)).with_children(|p| {
                p.spawn(self.portraits.agent(id, if self.small { 38. } else { 56. }));
                p.spawn(Node {
                    flex_grow: 1.,
                    ..column(2.)
                })
                .with_children(|p| {
                    p.spawn(self.label("EQUIPMENT", 14., GREEN, true));
                    p.spawn(self.label(id.name(), 23., INK, true));
                });
                // Up here, a long list can never push them off a small window.
                self.button(p, Action::Previous, "‹ Prev");
                self.button(p, Action::Next, "Next ›");
                self.button(p, Action::Back, "Done");
            });
            // The first nine items have a key. Later ones are picked with the mouse.
            let keys = DISTRICTS.iter().map(Some).chain(std::iter::repeat(None));
            let listed: Vec<_> = Item::all()
                .zip(keys)
                .map(|(item, key)| (item, key, city.campaign.supply(item)))
                .filter(|(.., supply)| !matches!(supply, Supply::Locked(_)))
                .collect();
            let gap = if listed.len() > DISTRICTS.len() || self.small {
                2.
            } else {
                8.
            };
            p.spawn(column(gap)).with_children(|p| {
                let mut slot = None;
                for (item, key, supply) in listed {
                    let title = match item {
                        Item::Main(_) => "MAIN WEAPON",
                        Item::Secondary(_) => "SECONDARY",
                        Item::Armour(_) => "ARMOUR",
                    };
                    if slot != Some(title) {
                        slot = Some(title);
                        rule(p);
                        p.spawn(self.label(title, 14., GREEN, true));
                    }
                    let key = key.map(|&key| self.keys.key(key).into());
                    self.stock(p, supply, member, item, key);
                }
                rule(p);
            });
            p.spawn(self.label(
                format!(
                    "Without a knife, melee does {UNARMED_DAMAGE} damage and never kills. Armour does not stop fire or falls."
                ),
                14.,
                INK,
                false,
            ));
        });
        true
    }

    fn stock(
        &self,
        p: &mut ChildSpawnerCommands,
        supply: Supply,
        member: &sim::soldiers::Member,
        item: Item,
        key: Option<Keycap>,
    ) {
        let equipped = member.loadout.carries(item);
        p.spawn(row(if self.small { 6. } else { 12. }))
            .with_children(|p| {
                p.spawn(Node {
                    width: px(if self.small { 158. } else { 206. }),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|p| self.control(p, Action::Equip(item), name(item), key));
                p.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px(0),
                        ..default()
                    },
                    self.label(effect(item), 14., INK, equipped),
                ));
                let (status, color) = match supply {
                    _ if equipped => ("Equipped".to_owned(), GREEN),
                    Supply::Limited { free: 0, .. } => ("None left".to_owned(), SEAL),
                    Supply::Limited { free, .. } => (format!("{free} in stores"), INK),
                    Supply::Unlimited | Supply::Locked(_) => (String::new(), INK),
                };
                p.spawn(self.label(status, 14., color, true));
            });
    }
}
