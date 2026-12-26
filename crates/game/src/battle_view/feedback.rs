//! Translate the simulation's event stream into presentation work. Commands
//! can arrive in batches, including several moves before the next frame.
use super::{CombatCue, ShotCue, ShotEnd};
use crate::models::motion::{
    CreatureAction,
    hands::{Gesture, Load, Task},
};
use sim::{
    battle::{Battle, Command, Side, Unit, UnitKind},
    events::Event,
    grid::GridPos,
    turn::UnitId,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct UnitSteps {
    pub origin: GridPos,
    pub destinations: Vec<GridPos>,
}

#[derive(Default)]
pub(super) struct Pending {
    pub steps: BTreeMap<UnitId, UnitSteps>,
    pub combat_cues: Vec<CombatCue>,
    pub knockdowns: BTreeSet<UnitId>,
    pub crossing: Option<UnitId>,
    /// What an enemy just did in sight of the squad, for the camera to follow.
    pub action: Option<GridPos>,
    /// The other end of a watch shot, shown after the first.
    pub follow_next: Option<GridPos>,
    pub callouts: Vec<super::callouts::Callout>,
}

/// Keep the roster for labels and poses even when an actor leaves the map.
pub(super) struct Before {
    pub units: Vec<Unit>,
    pub civilians: Vec<sim::civilians::Civilian>,
    pub grid: sim::grid::TileGrid,
    contact: Option<GridPos>,
    visible_creatures: Vec<UnitId>,
}

impl Before {
    pub fn capture(battle: Option<&Battle>, grid: &sim::grid::TileGrid, command: Command) -> Self {
        let Some(battle) = battle else {
            return Self {
                units: vec![],
                civilians: vec![],
                grid: grid.clone(),
                contact: None,
                visible_creatures: vec![],
            };
        };
        let units = battle.units().cloned().collect();
        let contact = command.unit_shot().and_then(|(id, target, _)| {
            Some(sim::ranged::target_cell(
                grid,
                battle.unit(id)?,
                battle.unit(target)?,
            ))
        });
        // Record visible creatures before steam or an end-of-turn change in sight.
        let visible_creatures = battle
            .units()
            .filter(|u| {
                matches!(
                    u.kind(),
                    UnitKind::Stoker(_)
                        | UnitKind::Vatborn
                        | UnitKind::Borer
                        | UnitKind::Husk(_)
                        | UnitKind::Murmuration
                )
            })
            .filter(|u| {
                battle.units().any(|observer| {
                    observer.side() == Side::Squad
                        && observer.down().is_none()
                        && observer.sees_unit(grid, u)
                })
            })
            .map(Unit::id)
            .collect();
        Self {
            units,
            civilians: battle.crowd().present().to_vec(),
            grid: grid.clone(),
            contact,
            visible_creatures,
        }
    }

    pub(super) fn saw_creature(&self, unit: UnitId) -> bool {
        self.visible_creatures.contains(&unit)
    }

    pub fn log_casualties(
        &self,
        state: &sim::replay::SimState,
        log: &mut crate::combat_log::CombatLog,
    ) {
        use sim::soldiers::Down;
        let Some(b) = state.battle().filter(|_| state.civilian_health()) else {
            return;
        };
        for old in &self.civilians {
            let id = old.id();
            // Whoever breaks free of a gang has a line of their own.
            let ours = |id| self.actor(id).is_some_and(|u| u.side() == Side::Squad);
            if old.carrier().is_some_and(ours) {
                if b.crowd().evacuated().iter().any(|c| c.id() == id) {
                    log.push(format!("C{} · evacuated", id.0));
                    continue;
                }
                if b.crowd().get(id).is_some_and(|c| c.carrier().is_none()) {
                    log.push(format!("C{} · set down", id.0));
                }
            }
            // Someone who ran is news. Someone the squad sent out is not (ADR 0028).
            if let Some(gone) = b.crowd().evacuated().iter().find(|c| c.id() == id)
                && gone.movement() == sim::civilians::Movement::Fleeing
                && gone.down().is_none()
                && crate::battle_input::squad_sees(state.grid(), b, gone.pos())
            {
                log.push(format!("C{} · fled", id.0));
            }
            let Some(c) = b
                .crowd()
                .get(id)
                .or_else(|| b.crowd().dead().iter().find(|c| c.id() == id))
            else {
                continue;
            };
            let change = match (old.down(), c.down()) {
                (_, None) if c.hp() == 0 => "died",
                (Some(Down::Bleeding(_)), Some(Down::Unconscious(_))) => "stabilised",
                (Some(Down::Unconscious(_)), None) => "awake",
                (None | Some(Down::Unconscious(_)), Some(Down::Bleeding(_))) => "bleeding",
                (_, None) if c.hp() < old.hp() => "injured",
                _ => continue,
            };
            if crate::battle_input::squad_sees(state.grid(), b, c.pos()) {
                log.push(format!("C{} · {change}", id.0));
            }
        }
    }
    // Only accepted orders reach Pending. Look up the original target before
    // a pickup or evacuation removes it from the map.
    fn gesture(&self, command: Command, events: &[Event]) -> Option<Gesture> {
        use Command::*;
        let person = |id| {
            self.civilians
                .iter()
                .find(|c| c.id() == id)
                .map(|c| c.pos())
        };
        let (unit, task, at) = match command {
            Heal { unit, target } => (unit, Task::Bandage, self.actor(target)?.pos()),
            HealCivilian { unit, civilian } => (unit, Task::Bandage, person(civilian)?),
            Stabilise { unit, target } | Stim { unit, target } => {
                (unit, Task::Treat, self.actor(target)?.pos())
            }
            StabiliseCivilian { unit, civilian } => (unit, Task::Treat, person(civilian)?),
            Restrain { unit, target } => (unit, Task::Fasten, self.actor(target)?.pos()),
            RestrainCivilian { unit, civilian } => (unit, Task::Fasten, person(civilian)?),
            CarryAgent { unit, target } => (unit, Task::Hoist, self.actor(target)?.pos()),
            CarryCivilian { unit, civilian } => (unit, Task::Hoist, person(civilian)?),
            PullCivilian { unit, civilian } => (unit, Task::Lift, person(civilian)?),
            SetDownAgent { unit, to } => {
                let patient = self.units.iter().find(|u| u.carrier() == Some(unit))?;
                (unit, Task::Lower(Load::Agent(patient.id())), to)
            }
            SetDownCivilian { unit, to } => {
                let patient = self.civilians.iter().find(|c| c.carrier() == Some(unit))?;
                (unit, Task::Lower(Load::Civilian(patient.id())), to)
            }
            LiftGoods { unit } => (
                unit,
                Task::Lift,
                events.iter().find_map(|e| {
                    if let Event::LiftedGoods { at, .. } = e {
                        Some(*at)
                    } else {
                        None
                    }
                })?,
            ),
            LowerGoods { unit } => (unit, Task::Lower(Load::Goods), self.actor(unit)?.pos()),
            Reload { unit } => (unit, Task::Reload, self.actor(unit)?.pos()),
            Take { unit, at, .. } => (unit, Task::Lift, at),
            Interact { unit, at }
            | PlaceCharge { unit, at }
            | PlaceHomeCharge { unit, at }
            | Cut { unit, at } => (unit, Task::Switch, at),
            Throw { unit, at } | Toss { unit, at, .. } => (unit, Task::Throw, at),
            _ => return None,
        };
        let actor = self.actor(unit)?;
        (actor.side() == Side::Squad).then_some(Gesture {
            unit,
            task,
            at,
            adjacent: actor.pos() != at,
        })
    }

    fn actor(&self, id: UnitId) -> Option<&Unit> {
        self.units.iter().find(|u| u.id() == id)
    }
}

impl Pending {
    pub fn process(&mut self, before: Before, command: Command, events: &[Event]) {
        if let Some(gesture) = before.gesture(command, events) {
            self.combat_cues.push(CombatCue {
                gesture: Some(gesture),
                ..Default::default()
            });
        }
        // Every reaction belongs to the step which triggered it. Split the
        // event stream so two watchers never share a tracer or a recoil.
        let mut health = BTreeMap::new();
        let mut rest = events;
        let mut reaction = None;
        while let Some(i) = rest
            .iter()
            .position(|e| matches!(e, Event::Reaction { .. }))
        {
            self.cue(&before, command, reaction, &rest[..i], &mut health);
            if let Event::Reaction {
                unit, target, at, ..
            } = rest[i]
            {
                reaction = Some((unit, target, at));
            }
            rest = &rest[i + 1..];
        }
        self.cue(&before, command, reaction, rest, &mut health);
        for event in events {
            if let Event::Vented { unit } = *event {
                self.combat_cues.push(CombatCue {
                    creature: Some(CreatureAction::Vent(unit)),
                    ..Default::default()
                });
            }
        }
    }

    fn cue(
        &mut self,
        before: &Before,
        command: Command,
        reaction: Option<(UnitId, UnitId, GridPos)>,
        events: &[Event],
        health: &mut BTreeMap<UnitId, u16>,
    ) {
        let mut creature = None;
        // Keep a punched victim at the contact cell until the fist arrives.
        // Ordinary steps and the attacker's own approach still use WalkMotion.
        let toss = if let Command::Attack { unit, target } = command
            && reaction.is_none()
            && before
                .actor(unit)
                .is_some_and(|u| u.kind() == UnitKind::Vatborn)
            && events.iter().any(|event| match *event {
                Event::Hit {
                    target: id, damage, ..
                } => id == target && damage > 0,
                // Armour can stop the whole punch and not the throw.
                Event::Moved { unit: id, .. } => id == target,
                _ => false,
            }) {
            before.actor(target).map(|u| (target, u.pos()))
        } else {
            None
        };
        let mut thrown_to = None;
        let mut defeated = Vec::new();
        let mut recoil = None;
        let mut destination = None;
        for &event in events {
            match event {
                Event::TerrainMiss { at, .. } => {
                    destination = Some((at, ShotEnd::Miss(UnitKind::Standard)))
                }
                Event::ShotDrone { at, down, .. } => {
                    destination = Some((
                        at,
                        if down {
                            ShotEnd::Unit(UnitKind::Standard)
                        } else {
                            ShotEnd::Miss(UnitKind::Standard)
                        },
                    ))
                }
                Event::StruckStandIn { at, .. } => {
                    destination = Some((at, ShotEnd::Miss(UnitKind::Standard)))
                }
                Event::Rail { at } => {
                    destination = Some((at, ShotEnd::Cover(sim::grid::PartKind::Prop)))
                }
                Event::Drying { .. }
                | Event::Vented { .. }
                | Event::WalksOn { .. }
                | Event::Swooped { .. }
                | Event::Leapt { .. }
                | Event::Cut { .. }
                | Event::Stands { .. }
                | Event::Scattered { .. }
                | Event::GasLeak { .. }
                | Event::Sprinkler { .. }
                | Event::Threw { .. }
                | Event::Tossed { .. }
                | Event::Dazzled { .. }
                | Event::EarsRung { .. }
                | Event::Hailed { .. }
                | Event::Reloaded { .. }
                | Event::Dosed { .. }
                | Event::WoreOff { .. }
                | Event::Gagged { .. }
                | Event::Flew { .. }
                | Event::Chalked { .. }
                | Event::Stunned { .. }
                | Event::TurnedKey { .. }
                | Event::Sealed { .. }
                | Event::Projected { .. }
                | Event::PlayedLitany { .. }
                | Event::PlacedCharge { .. }
                | Event::ChargeWentOff { .. }
                | Event::DroppedGear { .. }
                | Event::Took { .. }
                | Event::Prize { .. }
                | Event::RaiderLeft { .. }
                | Event::Slam { .. }
                | Event::Collapsed { .. }
                | Event::Dug { .. }
                | Event::Displaced { .. }
                | Event::Watching { .. }
                | Event::ArmourHit { .. }
                | Event::Knelt { .. }
                | Event::Swapped { .. }
                | Event::Climbed { .. }
                | Event::Sheltering { .. }
                | Event::PressFollows { .. }
                | Event::Rose { .. }
                | Event::WalkedOut { .. }
                | Event::Sabotage { .. }
                | Event::TookHold { .. }
                | Event::Freed { .. }
                | Event::TakenAway { .. }
                | Event::LiftedGoods { .. }
                | Event::LeftGoods { .. }
                | Event::ShippedGoods { .. }
                | Event::WaterLive { .. }
                | Event::Reaction { .. } => {}
                Event::Moved { unit, to } => {
                    let Some(actor) = before.actor(unit) else {
                        continue;
                    };
                    let origin = actor.pos();
                    if to.z != origin.z && actor.side() == Side::Squad {
                        self.crossing = Some(unit);
                    }
                    if toss.is_some_and(|(id, _)| id == unit) {
                        thrown_to = Some(to);
                        continue;
                    }
                    self.steps
                        .entry(unit)
                        .or_insert_with(|| UnitSteps {
                            origin,
                            destinations: vec![],
                        })
                        .destinations
                        .push(to);
                }
                Event::Darted { target, .. } => {
                    destination = before
                        .actor(target)
                        .map(|u| (u.pos(), ShotEnd::Unit(u.kind())));
                }
                Event::Killed { unit } => defeated.push(unit),
                Event::Stabilised { .. }
                | Event::Revived { .. }
                | Event::Healed { .. }
                | Event::HealedCivilian { .. }
                | Event::Restrained { .. }
                | Event::Woke { .. }
                | Event::Stood { .. } => {}
                Event::Bleeding { unit }
                | Event::KnockedOut { unit }
                | Event::KnockedDown { unit }
                | Event::Prone { unit } => {
                    self.knockdowns.insert(unit);
                }
                Event::HitCover(impact) | Event::ShotPart(impact) | Event::StrayPart(impact) => {
                    destination = Some((impact.at, ShotEnd::Cover(impact.kind)));
                }
                Event::StrayCivilian { at } => {
                    destination = Some((at, ShotEnd::Unit(UnitKind::Standard)))
                }
                Event::Hit { target, damage, .. } | Event::StrayUnit { target, damage, .. } => {
                    destination = before
                        .actor(target)
                        .map(|u| (u.pos(), ShotEnd::Unit(u.kind())));
                    recoil = before
                        .actor(target)
                        .filter(|u| {
                            matches!(
                                u.kind(),
                                UnitKind::Standard
                                    | UnitKind::Stoker(_)
                                    | UnitKind::Bulwark
                                    | UnitKind::Vatborn
                                    | UnitKind::Borer
                                    | UnitKind::Husk(_)
                                    | UnitKind::Murmuration
                            )
                        })
                        .map(|u| {
                            if damage == 0 && u.kind() == UnitKind::Bulwark {
                                creature = Some(CreatureAction::Block);
                            }
                            let current = health.entry(target).or_insert(u.hp());
                            let hp = *current;
                            *current = hp.saturating_sub(damage);
                            (target, hp)
                        });
                }
                Event::HaymakerMiss { unit } => {
                    self.combat_cues.push(CombatCue {
                        creature: Some(CreatureAction::Strike),
                        swing: Some(unit),
                        ..Default::default()
                    });
                }
                Event::Missed { .. }
                | Event::CivilianKnockedOut { .. }
                | Event::CivilianMissed { .. }
                | Event::CivilianRestrained { .. }
                | Event::Visitors(_)
                | Event::Operated { .. } => {}
            }
        }
        let mut shot = None;
        let action = reaction.map_or(command, |(unit, target, _)| Command::Shoot { unit, target });
        let swing = match action {
            Command::QuickShot { unit, target }
            | Command::AimedShot { unit, target }
            | Command::SidearmShot { unit, target }
            | Command::Shoot { unit, target }
            | Command::LegacyShoot { unit, target } => {
                let victim = before.actor(target);
                if let (Some(actor), None, Some((to, end))) =
                    (before.actor(unit), victim, destination)
                {
                    // A stand-in is nobody, so only the event says where it is.
                    shot = Some(ShotCue {
                        sidearm: false,
                        wait_for: None,
                        from: actor.pos(),
                        to,
                        end,
                    });
                }
                if let (Some(actor), Some(victim)) = (before.actor(unit), victim) {
                    let position =
                        reaction.map_or(before.contact.unwrap_or(victim.pos()), |(_, _, at)| at);
                    if events.iter().any(|e| matches!(e, Event::Hit { .. })) {
                        destination = Some((position, ShotEnd::Unit(victim.kind())));
                    }
                    let (to, end) = destination.unwrap_or((position, ShotEnd::Miss(victim.kind())));
                    shot = Some(ShotCue {
                        sidearm: matches!(action, Command::SidearmShot { .. }),
                        wait_for: reaction.map(|(_, target, _)| target),
                        from: actor.pos(),
                        to,
                        end,
                    });
                }
                Some(unit)
            }
            Command::ShootRail { unit, .. }
            | Command::ShootDrone { unit, .. }
            | Command::TerrainShot { unit, .. }
            | Command::ShootPart { unit, .. } => {
                if let (Some(actor), Some((to, end))) = (before.actor(unit), destination) {
                    shot = Some(ShotCue {
                        sidearm: matches!(action, Command::SidearmShot { .. }),
                        wait_for: reaction.map(|(_, target, _)| target),
                        from: actor.pos(),
                        to,
                        end,
                    });
                }
                Some(unit)
            }
            Command::Attack { unit, .. }
            | Command::Subdue { unit, .. }
            | Command::SubdueCivilian { unit, .. }
            | Command::AttackPart { unit, .. } => match before.actor(unit).map(Unit::kind) {
                Some(
                    UnitKind::Bulwark
                    | UnitKind::Stoker(_)
                    | UnitKind::Vatborn
                    | UnitKind::Borer
                    | UnitKind::Husk(_)
                    | UnitKind::Murmuration,
                ) => {
                    creature = Some(if matches!(action, Command::AttackPart { .. }) {
                        CreatureAction::Breach
                    } else {
                        CreatureAction::Strike
                    });
                    Some(unit)
                }
                Some(UnitKind::Standard | UnitKind::Window) => Some(unit),
                _ => None,
            },
            _ => None,
        };
        if let Some((unit, from)) = toss {
            let other = events.iter().find_map(|e| match *e {
                Event::Prone { unit: id } if id != unit => Some(id),
                _ => None,
            });
            // Removed units have no final position for sync_units to read.
            if let Some(to) = thrown_to
                && defeated.contains(&unit)
            {
                self.steps.insert(
                    unit,
                    UnitSteps {
                        origin: from,
                        destinations: vec![to],
                    },
                );
            }
            creature = Some(CreatureAction::Fling {
                unit,
                from,
                to: thrown_to.unwrap_or(from),
                other,
            });
        }
        if swing.is_some() || recoil.is_some() || !defeated.is_empty() {
            self.combat_cues.push(CombatCue {
                gesture: None,
                creature,
                swing,
                recoil,
                shot,
                defeated,
            });
        }
    }
}

/// Keep the actual impacts in replay. A hidden contact cannot give away
/// an occupant, utility or landing cell through the log or a tracer, and an
/// enemy out of sight cannot be named moving, guarding or falling.
pub(super) fn visible_impact(event: &Event, before: &Before, visible: &BTreeSet<GridPos>) -> bool {
    let seen = |id: UnitId| {
        before
            .actor(id)
            .is_none_or(|u| u.side() == Side::Squad || u.cells().any(|p| visible.contains(&p)))
    };
    match event {
        // Everyone hears a charge being fixed, and has to know where it is to get clear.
        Event::PlacedCharge { .. } => true,
        // A Borer is heard before it is seen. That is the warning.
        Event::Dug { .. } => true,
        Event::Displaced { from, to, .. } => visible.contains(from) && visible.contains(to),
        Event::Collapsed { at, to, .. } => visible.contains(at) || visible.contains(to),
        Event::GasLeak { at }
        | Event::Sprinkler { at }
        | Event::Slam { at, .. }
        | Event::StrayCivilian { at }
        | Event::StrayUnit { at, .. } => visible.contains(at),
        Event::StrayPart(part) | Event::HitCover(part) => visible.contains(&part.at),
        Event::Moved { unit, to } | Event::Swooped { unit, to } => {
            seen(*unit) || visible.contains(to)
        }
        Event::Sabotage { unit, at, .. } => seen(*unit) || visible.contains(at),
        Event::TookHold { at, .. }
        | Event::Freed { at }
        | Event::LiftedGoods { at, .. }
        | Event::LeftGoods { at } => visible.contains(at),
        Event::Hit {
            attacker, target, ..
        }
        | Event::Missed { attacker, target } => seen(*attacker) || seen(*target),
        Event::Drying { unit, .. }
        | Event::HaymakerMiss { unit }
        | Event::Prone { unit }
        | Event::Stood { unit }
        | Event::Woke { unit }
        | Event::KnockedOut { unit }
        | Event::Killed { unit }
        | Event::WalksOn { unit }
        | Event::Scattered { unit, .. }
        | Event::KnockedDown { unit }
        | Event::Watching { unit }
        | Event::Knelt { unit }
        | Event::Rose { unit }
        | Event::WalkedOut { unit }
        | Event::TakenAway { unit }
        | Event::ShippedGoods { unit }
        | Event::TerrainMiss { unit, .. } => seen(*unit),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_view::BattleSim;
    use sim::equipment::{Armour, Loadout};
    use sim::grid::{MapPart, Material, PartKind, TileGridBuilder};

    #[test]
    fn only_accepted_orders_start_a_gesture() {
        let unit = UnitId(1);
        let at = |x| GridPos { x, y: 13, z: 0 };
        let battle = Battle::new(vec![
            Unit::new(unit, Side::Squad, at(10), 10, 20).with_loadout(Loadout::default()),
            Unit::new(UnitId(2), Side::Enemy, at(14), 10, 1),
        ]);
        let mut sim = BattleSim::new(sim::replay::SimState::mission(
            sim::prototype_map::prototype_map(),
            3,
            battle,
            0,
        ));
        sim.send(Command::Throw { unit, at: at(11) });
        assert_eq!(sim.refusal(), None);
        let g = sim.pending.combat_cues[0].gesture.unwrap();
        assert_eq!((g.unit, g.task, g.at), (unit, Task::Throw, at(11)));
        sim.send(Command::Throw { unit, at: at(12) });
        assert!(sim.refusal().is_some());
        assert_eq!(sim.pending.combat_cues.len(), 1);
        sim.restart();
        assert!(sim.pending.combat_cues.is_empty());
    }

    #[test]
    fn a_haymaker_that_plate_stops_still_plays_the_throw() {
        let at = |x| GridPos { x, y: 0, z: 0 };
        let mut grid = TileGridBuilder::new(8, 1, 1);
        for x in 0..8 {
            grid.place(
                at(x),
                MapPart {
                    kind: PartKind::Floor,
                    material: Material::Concrete,
                    owner: None,
                    value: 0,
                    hp: 4,
                    embedded: None,
                },
            );
        }
        let plate = Loadout {
            armour: Armour::Plate,
            ..Default::default()
        };
        let (agent, brute) = (UnitId(1), UnitId(2));
        let battle = sim::battle::Battle::new(vec![
            Unit::new(agent, Side::Squad, at(2), 10, 5).with_loadout(plate),
            Unit::new(brute, Side::Enemy, at(1), 12, 9).with_kind(UnitKind::Vatborn),
        ]);
        let mut sim = BattleSim::new(sim::replay::SimState::mission(grid.build(), 3, battle, 0));
        // The brute winds up, and the agent stays where they are.
        sim.send(Command::EndTurn);
        sim.send(Command::EndTurn);
        sim.pending.combat_cues.clear();
        sim.send(Command::Attack {
            unit: brute,
            target: agent,
        });
        assert_eq!(sim.refusal(), None);
        assert_eq!(sim.battle().unwrap().unit(agent).unwrap().hp(), 10);
        assert!(sim.pending.combat_cues.iter().any(|c| matches!(
            c.creature,
            Some(CreatureAction::Fling { unit, from, to, .. })
                if unit == agent && from == at(2) && to == at(3)
        )));
    }
}
