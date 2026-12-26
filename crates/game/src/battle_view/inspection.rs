//! The pointer and keyboard cursor see the same properties and consequences.
//! Do not infer a civilian's identity or reaction from a forecast.
use super::*;
use sim::{
    battle::goods::{ELBOW_ROOM, Place},
    city::GOODS_FUNDS,
    civilians::{ADDRESS_RADIUS, Noise, noise_distance},
    grid::{Cloud, Device::*, Fixture, Surface},
};

pub(super) fn civilian_status(sim: &BattleSim, c: &Civilian) -> String {
    use sim::soldiers::Down;
    if !sim.state().civilian_health() {
        return if c.is_hurt() { "Injured" } else { "Civilian" }.into();
    }
    let mut label = match c.care_deadline(sim.state().grid()) {
        Some(Down::Bleeding(n)) => format!("0 HP · Bleeding {n}"),
        Some(Down::Unconscious(_)) if c.threatened_by_fire(sim.state().grid()) => {
            "Move out of fire".into()
        }
        Some(Down::Unconscious(_)) if c.carrier().is_some() => "Stable · set down to wake".into(),
        Some(Down::Unconscious(n)) => format!("Stable · wakes in {n}"),
        Some(Down::Restrained) => "Restrained".into(),
        None => format!("{}/{} HP", c.hp(), sim::civilians::CIVILIAN_HP),
    };
    if c.threatened_by_fire(sim.state().grid()) && !matches!(c.down(), Some(Down::Unconscious(_))) {
        label.push_str(" · Burning");
    }
    label
}

/// What an enemy carries, and what each piece means for the squad (ADR 0022).
fn enemy_gear(u: &sim::battle::Unit) -> Vec<String> {
    use sim::equipment::{Armour, Belt, Item, Pouch, Secondary};
    let made = |item| crate::symbols::made_name(item, sim::makers::patrol_maker(item));
    let mut facts = Vec::new();
    if let Some(gun) = u.weapon() {
        let name = Item::of_weapon(gun).map_or_else(|| "Gun".to_owned(), made);
        facts.push(format!(
            "{name} · {} damage · {} cells",
            gun.damage, gun.max_range
        ));
        if u.aim_penalty() > 0 {
            facts.push(format!("Aims badly · {}% off", u.aim_penalty()));
        }
    }
    let suit = made(Item::Armour(u.suit()));
    match u.suit() {
        Armour::None => {}
        Armour::SealedSuit => facts.push(format!("{suit} · live water has no effect")),
        Armour::Plate => facts.push(format!("{suit} · slow, hard to shove")),
        Armour::Vest | Armour::Composite | Armour::BulwarkPlate | Armour::WatchersCoat => {
            facts.push(suit)
        }
    }
    if u.is_drilled() {
        facts.push("Drilled · keeps a shot for Guard".into());
    }
    // Someone who has turned still has these but does not use them (ADR 0021).
    if u.kind() == sim::battle::UnitKind::Standard {
        if u.has_hammer() {
            let hammer = made(Item::Secondary(Secondary::Hammer));
            facts.push(format!("{hammer} · comes through walls"));
        }
        if u.holds(Belt::Tonic) {
            let tonic = made(Item::Belt(Pouch::First, Belt::Tonic));
            facts.push(format!("{tonic} · can rush you once"));
        }
    }
    facts
}

pub(super) fn describe(
    sim: &BattleSim,
    memory: &FogMemory,
    names: &FactionNames,
    p: GridPos,
    aim: &mut ShotHover,
) {
    if !memory.visible.contains(&p) {
        return;
    }
    let g = sim.state().grid();
    let Some(part) = g.get(p) else { return };
    let mut facts = Vec::new();
    if let Some(b) = sim.battle() {
        facts.extend(dropped::summary(b, p));
        if b.goods().is_some_and(|g| g.place() == Place::Floor(p)) {
            facts.push(format!(
                "The Ferrymen's crate · {GOODS_FUNDS} funds if you keep it"
            ));
        }
        if let Some(u) = b.occupant(p) {
            let who = unit_role(u);
            if let Side::Faction(f) = u.side()
                && let Some(team) = (b.responders().iter())
                    .find(|t| t.faction == f && t.members().any(|id| id == u.id()))
            {
                facts.push(
                    protection_hint(sim, memory, p).unwrap_or_else(|| team.intent().to_string()),
                );
                if team.cooperation == sim::factions::Cooperation::Reserved {
                    facts.push("Own assignment only · low standing".into());
                }
            }
            facts.push(format!("{who} {} · {}", u.id().0, unit_condition(b, u)));
            facts.push(format!(
                "AP {} of {} · facing {:?}",
                b.ap(u.id()),
                sim::ap::AP_CAP,
                u.facing()
            ));
            if u.side() == Side::Squad
                && let Some(load) = u.loadout()
            {
                facts.push(format!(
                    "{} · {} · armour {}",
                    crate::symbols::item_name(sim::equipment::Item::Main(load.main)),
                    crate::symbols::item_name(sim::equipment::Item::Secondary(load.secondary)),
                    u.armour()
                ));
            }
            if let Some(down) = u.down() {
                let can = squad_active(sim)
                    .and_then(|id| b.unit(id))
                    .is_some_and(|me| in_melee_reach(g, me.pos(), p));
                if can && matches!(down, sim::soldiers::Down::Bleeding(_)) {
                    facts.push("Stabilise".into());
                } else if can
                    && u.side() == Side::Enemy
                    && matches!(down, sim::soldiers::Down::Unconscious(_))
                {
                    facts.push("Restrain".into());
                }
            }
            if u.side() == Side::Enemy {
                facts.extend(enemy_gear(u));
                // Who hired them is for a captive to say (ADR 0053).
                if sim.raid().is_some() && !u.kind().is_horror() {
                    facts.push("Guards this building".into());
                }
                if let Some(crew) = b.crew().filter(|_| !u.kind().is_horror()) {
                    facts.push(crew.member().into());
                    aim.crew = Some(crew);
                    if b.has_goods(u.id()) {
                        facts.push("Has the crate".into());
                    } else if b.fetching(u.id()).is_some() {
                        facts.push("Here for the crate".into());
                    }
                    if b.sapping(u.id()) {
                        facts.push("Has a breaching charge".into());
                    }
                    if b.minds_its_business(u.id()) {
                        facts.push(format!("Leaves you alone beyond {ELBOW_ROOM} tiles"));
                    }
                    if b.wrecking(u.id())
                        && g.iter()
                            .any(|(at, _)| sim::battle::Battle::worth_breaking(g, at))
                    {
                        facts.push("Here for the water".into());
                        facts.push("Stop them or shut the line off".into());
                    } else if b.walking_out(u.id()) {
                        facts.push("Walking out".into());
                    } else if b.guard_post(u.id()).is_some() {
                        facts.push("Holds their ground".into());
                    }
                }
            }
            if let Some(patient) = b.agent_passenger(u.id()) {
                facts.push(format!(
                    "Carrying S{}{}",
                    patient.id().0,
                    if u.grafted() { "" } else { " · 2× move" }
                ));
            }
            if let Some(c) = b.held_by(u.id()) {
                facts.push(format!("Has hold of C{} · 2× move", c.id().0));
                facts.push("Stop them before an exit".into());
            } else if let Some(c) = b.crowd().passenger(u.id()) {
                facts.push(format!("C{} · {}", c.id().0, civilian_status(sim, c)));
                facts.push(
                    if g.is_exit(p) {
                        "Evacuate patient here"
                    } else {
                        "Set down beside agent"
                    }
                    .into(),
                );
            }
        } else if let Some(c) = b.crowd().present().iter().find(|c| c.pos() == p) {
            let role = if c.role() == Role::Press {
                "Press"
            } else {
                "Civilian"
            };
            let state = match c.movement() {
                _ if b.crowd().is_hiding(g, c.id()) => "hiding",
                Movement::Staying => "calm",
                Movement::Fleeing => "fleeing",
                Movement::Evacuating => "evacuating",
                Movement::Sheltering => "sheltering",
            };
            facts.push(format!(
                "{role} C{} · {}",
                c.id().0,
                civilian_status(sim, c)
            ));
            if let Some(cover) = protection_hint(sim, memory, p) {
                facts.push(cover);
            }
            match c.down() {
                Some(sim::soldiers::Down::Bleeding(_)) => facts.push(format!(
                    "Stabilise adjacent · {} AP",
                    sim::soldiers::STABILISE_AP
                )),
                Some(_) => facts.push("Pull or pick up".into()),
                None if c.is_dazed() => facts.push("Knocked down · up next round".into()),
                None => facts.push(state.into()),
            }
            if c.weapon().is_some() {
                facts.push("Carries a pistol".into());
            }
            if let Some(order @ Command::Evacuate { unit, civilian }) = command_for_click(g, b, p)
                && b.unit(unit)
                    .is_some_and(|u| u.has_knack(sim::soldiers::Knack::Usher))
                && b.check(g, order).is_ok()
            {
                let count = 1 + b.usher_group(g, unit, civilian).len();
                if count > 1 {
                    aim.knacks.push(sim::soldiers::Knack::Usher);
                }
                facts.push(format!(
                    "Usher · order {count} to evacuate · {} AP",
                    sim::civilians::EVACUATE_AP
                ));
            }
            if c.is_gagged() {
                facts.push("Under a gag order".into());
            } else if c.awareness() == Awareness::Witness {
                facts.push("Witness".into());
            } else if c.role() == Role::Press && b.camera_jammed(p) {
                facts.push("Camera jammed · films nothing here".into());
            }
            if let Affiliation::Faction(owner) = c.affiliation() {
                facts.push(names.name(owner).to_owned());
            }
        }
    }
    if let Some(s) = g.surface(p) {
        facts.push(match s {
            Surface::Water if g.permanent_pool(p) => "Pool · cushions falls".into(),
            Surface::Water => "Spill · can be drained".into(),
            Surface::Fire { rounds } => format!("Fire · {rounds} rounds"),
            Surface::Oil => "Oil · steps cost double · burns all at once".into(),
            Surface::BurningOil { rounds } => {
                format!("Burning oil · {rounds} rounds · only foam puts it out")
            }
            Surface::Foam { rounds } => format!("Foam · safe to cross · {rounds} rounds"),
            Surface::ElectrifiedWater { rounds } => format!("Live water · {rounds} rounds"),
        });
    }
    match g.cloud(p) {
        Some(Cloud::Steam { rounds }) => {
            facts.push(format!("Steam blocks sight · {rounds} rounds"));
        }
        Some(Cloud::Gas { rounds }) => facts.push(format!(
            "Leaking gas · {rounds} rounds · {} damage if lit",
            sim::grid::GAS_FLASH.unit_damage
        )),
        None => {}
    }
    if let Some((_, rounds)) = sim
        .battle()
        .and_then(|b| b.chalked().find(|&(at, _)| at == p))
    {
        let s = if rounds == 1 { "" } else { "s" };
        facts.push(format!(
            "Warded · no horror walks through · {rounds} round{s}"
        ));
    }
    if let Some(rounds) = g.leaking(p) {
        facts.push(format!("Leaking · {rounds} rounds of gas left"));
    }
    if let Some(e) = part.embedded {
        facts.push(utility_name(e.system).to_owned());
    }
    if g.fixture(p).is_some() || part.kind != PartKind::Floor {
        let mut property = format!(
            "{:?} {} · {} HP",
            part.material,
            part_name(part.kind),
            part.hp
        );
        if let Some(owner) = part.owner {
            property.push_str(&format!(" · {} · value {}", names.name(owner), part.value));
        }
        facts.push(property);
        let cover = match sim::ranged::cover_at(g, p) {
            sim::ranged::Cover::Full => "full cover",
            sim::ranged::Cover::Half => "half cover",
            sim::ranged::Cover::None => "no cover",
        };
        let sight = if part.kind == PartKind::Wall {
            "blocks sight"
        } else {
            "does not block sight"
        };
        let movement = if part.blocks() {
            "blocks movement"
        } else {
            "does not block movement"
        };
        facts.push(format!("{cover} · {sight} · {movement}"));
        if part.embedded.is_some() {
            facts.push("Breaking it releases the system".into());
        } else if part.kind != PartKind::Floor {
            facts.push("Breaking it leaves rubble".into());
        }
        let cooking = part.embedded.is_some_and(|e| {
            matches!(
                e.system,
                sim::grid::EmbeddedSystem::GasTank | sim::grid::EmbeddedSystem::OilBarrel
            )
        }) && std::iter::once(p)
            .chain(sim::path::neighbours(g, p))
            .any(|q| g.surface(q).is_some_and(sim::grid::Surface::burns));
        if cooking {
            facts.push(if part.hp <= sim::grid::FIRE_PART_DAMAGE {
                "Explodes next round".into()
            } else {
                "Cooking in the fire".into()
            });
        }
    }
    if !facts.is_empty() {
        let hint = aim.text.get_or_insert_default();
        if !hint.is_empty() {
            hint.push('\n');
        }
        hint.push_str(&facts.join("  ·  "));
    }
}

/// The command can still be attempted, but its availability must not
/// disclose the current state or occupants of a remote device.
pub(super) fn hidden_link(g: &TileGrid, memory: &FogMemory, p: GridPos) -> bool {
    let q = match g.fixture(p) {
        Some(Fixture::Device(d)) => d.link(),
        Some(Fixture::Console { door }) => Some(door),
        _ => None,
    };
    q.is_some_and(|at| !memory.visible.contains(&at))
}

pub(super) fn fixture(g: &TileGrid, memory: &FogMemory, p: GridPos, aim: &mut ShotHover) {
    if !memory.visible.contains(&p) {
        return;
    }
    let Some(f) = g.fixture(p) else {
        return;
    };
    let overlay = &mut aim.overlay;
    let mut text = String::new();
    let linked = match f {
        Fixture::Console { door } => Some(door),
        Fixture::Device(d) => d.link(),
        _ => None,
    };
    if let Some(q) = linked {
        if !memory.visible.contains(&q) {
            aim.text
                .get_or_insert_default()
                .push_str("\nLinked tile outside view");
            return;
        }
        aim.landing = Some(q);
    }
    match f {
        Fixture::Device(Shelf(q)) => {
            overlay.opens.insert(p);
            overlay.closes.insert(q);
            text.push_str("Shelf slides · green opens, red closes");
        }
        Fixture::Device(Bridge(q) | Hatch(q)) => {
            if g.folded(q) {
                overlay.opens.insert(q);
                text.push_str("Restore the marked crossing");
            } else {
                overlay.closes.insert(q);
                text.push_str("Remove the marked floor · open drop");
            }
        }
        Fixture::Door | Fixture::Console { .. } | Fixture::Device(Door | Keypad(_)) => {
            let q = linked.unwrap_or(p);
            if g.sealed(q) {
                text.push_str("Only breaking it lets anybody through");
            } else if matches!(f, Fixture::Console { .. }) && g.fixture(q) != Some(Fixture::Door) {
                text.push_str("Shutter already open or destroyed");
            } else if g.get(q).is_some_and(|s| s.blocks()) {
                overlay.opens.insert(q);
                text.push_str("Open passage and sight");
            } else {
                overlay.closes.insert(q);
                text.push_str(if g.device(q) == Some(Door) {
                    "Block sight · walking through costs +0.5 AP"
                } else {
                    "Close passage and sight"
                });
            }
        }
        Fixture::Device(Curtain) => {
            text.push_str(if g.screened(p) {
                "Restore sight · passage stays open"
            } else {
                "Block sight · passage stays open"
            });
        }
        Fixture::Device(Address) => {
            overlay.field.extend(
                memory
                    .visible
                    .iter()
                    .copied()
                    .filter(|&q| q.z == p.z && noise_distance(p, q) <= ADDRESS_RADIUS),
            );
            text.push_str(&format!(
                "Evacuate within {ADDRESS_RADIUS} tiles · press stay"
            ));
        }
        Fixture::Device(Shutoff(q)) => {
            text.push_str(if g.switched(q) {
                "Restore supply"
            } else if g.outage_recorded(q) {
                "Isolate again · no new scrutiny"
            } else {
                "First outage · +1 scrutiny"
            });
        }
        Fixture::Device(Load(q)) if !g.switched(p) => {
            let damage = sim::battle::fall_damage(
                g.dims().2.saturating_sub(1 + q.z).max(1),
                false,
                g.permanent_pool(q),
            );
            text.push_str(&format!("Impact · {damage} damage · property loss"));
            overlay.sound(q, Noise::Crash);
        }
        Fixture::Device(Drain | Hydrant | Sprinkler(_)) | Fixture::Vent => {
            let changed = g.affected_surfaces(p, &memory.visible);
            let n = changed.len();
            if f == Fixture::Device(Drain) {
                overlay.field.extend(changed);
                text.push_str(&format!("Clear {n} visible spill tiles · keep basins"));
            } else {
                overlay.risks.extend(changed);
                let effect = match f {
                    Fixture::Vent => "Steam blocks sight",
                    Fixture::Device(Sprinkler(_)) => "Foam puts out fire and covers oil",
                    _ => "Flood · may carry current",
                };
                text.push_str(&format!("{effect} · {n} visible tiles"));
            }
        }
        _ => {}
    }
    if !text.is_empty() {
        let hint = aim.text.get_or_insert_default();
        if !hint.is_empty() {
            hint.push('\n');
        }
        hint.push_str(&text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::{
        battle::Unit,
        issue::{Grade, Kit},
    };

    #[test]
    fn an_enemys_gear_names_its_maker() {
        let gear = |kit| {
            let at = GridPos { x: 0, y: 0, z: 0 };
            let unit = Unit::new(UnitId(9), Side::Enemy, at, 8, 5).with_weapon(sim::ranged::PISTOL);
            enemy_gear(&unit.with_kit(kit, Grade::Full)).join("\n")
        };
        assert!(gear(Kit::Plated).contains("Caisson plate armour · slow"));
        // The Bureau has to invent its own suit, so a patrol's is the Conservancy's.
        assert!(gear(Kit::Sealed).contains("Conservancy sealed suit · live water"));
        assert!(gear(Kit::Plated).contains("Greaves "));
    }

    #[test]
    fn an_enemys_signature_item_is_named_until_they_turn() {
        use sim::{battle::UnitKind, issue::Signature};
        let at = GridPos { x: 0, y: 0, z: 0 };
        let with = |item| Unit::new(UnitId(9), Side::Enemy, at, 8, 5).with_signature(item);
        for (item, line) in [
            (Signature::Shotgun, "Greaves shotgun"),
            (Signature::Hammer, "breaching hammer · comes through walls"),
            (Signature::Tonic, "tonic · can rush you once"),
        ] {
            let gear = enemy_gear(&with(item)).join("\n");
            assert!(gear.contains(line), "{gear}");
        }
        assert!(enemy_gear(&with(Signature::Tonic).with_kind(UnitKind::Window)).is_empty());
    }
}
