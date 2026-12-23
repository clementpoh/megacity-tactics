//! One agent's equipment (ADR 0024). Every item in the stores is listed, one key each.
use super::*;
use sim::{
    battle::{ATTACK_AP, ATTACK_DAMAGE, SUBDUE_AP, SUBDUE_DAMAGE},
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
                p.spawn(column(2.)).with_children(|p| {
                    p.spawn(self.label("EQUIPMENT", 14., GREEN, true));
                    p.spawn(self.label(id.name(), 23., INK, true));
                });
            });
            let mut slot = None;
            for (item, &key) in Item::all().zip(&DISTRICTS) {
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
                self.stock(p, city, member, item, self.keys.key(key).into());
            }
            rule(p);
            p.spawn(self.label(
                format!(
                    "Without a knife, melee does {UNARMED_DAMAGE} damage. Armour does not stop fire or falls. It is repaired between missions."
                ),
                14.,
                INK,
                false,
            ));
            p.spawn(row(8.)).with_children(|p| {
                self.button(p, Action::Back, "Done");
                self.button(p, Action::Previous, "‹ Prev agent");
                self.button(p, Action::Next, "Next agent ›");
            });
        });
        true
    }

    fn stock(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        member: &sim::soldiers::Member,
        item: Item,
        key: Keycap,
    ) {
        let equipped = member.loadout.carries(item);
        let left = city.campaign.roster().in_stores(item);
        p.spawn(row(if self.small { 6. } else { 12. }))
            .with_children(|p| {
                p.spawn(Node {
                    width: px(if self.small { 158. } else { 206. }),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|p| self.control(p, Action::Equip(item), name(item), Some(key)));
                p.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: px(0),
                        ..default()
                    },
                    self.label(effect(item), 14., INK, equipped),
                ));
                let (status, color) = match left {
                    _ if equipped => ("Equipped".to_owned(), GREEN),
                    Some(0) => ("None left".to_owned(), SEAL),
                    Some(n) => (format!("{n} in stores"), INK),
                    None => (String::new(), INK),
                };
                p.spawn(self.label(status, 14., color, true));
            });
    }
}
