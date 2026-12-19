//! Translate the simulation's event stream into presentation work. Commands
//! can arrive in batches, including several moves before the next frame.
use super::{CombatCue, ShotCue, ShotEnd};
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
}

/// Keep the roster for labels and poses even when an actor leaves the map.
pub(super) struct Before {
    pub units: Vec<Unit>,
}

impl Before {
    pub fn capture(battle: Option<&Battle>) -> Self {
        let Some(battle) = battle else {
            return Self { units: vec![] };
        };
        let units = battle.units().cloned().collect();
        Self { units }
    }
    fn actor(&self, id: UnitId) -> Option<&Unit> {
        self.units.iter().find(|u| u.id() == id)
    }
}

impl Pending {
    pub fn process(&mut self, before: Before, command: Command, events: &[Event]) {
        let mut defeated = Vec::new();
        let mut recoil = None;
        let mut cover = None;
        let mut hit = false;
        for &event in events {
            match event {
                Event::Moved { unit, to } => {
                    let Some(actor) = before.actor(unit) else {
                        continue;
                    };
                    let origin = actor.pos();
                    if to.z != origin.z && actor.side() == Side::Squad {
                        self.crossing = Some(unit);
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
                Event::Killed { unit } => defeated.push(unit),
                Event::KnockedDown { unit } => {
                    self.knockdowns.insert(unit);
                }
                Event::HitCover(impact) => cover = Some(impact),
                Event::Hit { target, .. } => {
                    hit = true;
                    recoil = before
                        .actor(target)
                        .filter(|u| u.kind() == UnitKind::Standard)
                        .map(|u| (target, u.hp()));
                }
                Event::Missed { .. } | Event::Visitors(_) | Event::Operated { .. } => {}
            }
        }
        let mut shot = None;
        let swing = match command {
            Command::Shoot { unit, target } => {
                if let (Some(actor), Some(victim)) = (before.actor(unit), before.actor(target)) {
                    let (to, end) = match cover {
                        Some(impact) => (impact.at, ShotEnd::Cover(impact.kind)),
                        None if hit => (victim.pos(), ShotEnd::Unit(victim.kind())),
                        None => (victim.pos(), ShotEnd::Miss(victim.kind())),
                    };
                    shot = Some(ShotCue {
                        from: actor.pos(),
                        to,
                        end,
                    });
                }
                Some(unit)
            }
            Command::Attack { unit, .. } | Command::AttackPart { unit, .. } => before
                .actor(unit)
                .filter(|u| matches!(u.kind(), UnitKind::Standard | UnitKind::Window))
                .map(|_| unit),
            _ => None,
        };
        if swing.is_some() || recoil.is_some() || !defeated.is_empty() {
            self.combat_cues.push(CombatCue {
                swing,
                recoil,
                shot,
                defeated,
            });
        }
    }
}
