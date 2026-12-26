//! What explosions, falls and surfaces did during a command, and which civilians a confirmed
//! blast harmed on purpose (ADR 0028).
use super::*;

/// Who a confirmed squad area attack may mark as deliberate harm (ADR 0028).
#[derive(Clone, Debug)]
pub(super) enum AreaIntent {
    /// Civilians the squad can see now, in the primary blast or the floor it drops.
    Seen,
    /// Civilians the charge preview listed, still in the primary blast when it goes off.
    Listed(std::collections::BTreeSet<CivilianId>),
}

impl Battle {
    pub(super) fn intent_for(&self, command: Command) -> Option<AreaIntent> {
        if !self.deliberate_area {
            return None;
        }
        let unit = match command {
            Command::AttackPart { unit, .. }
            | Command::Cut { unit, .. }
            | Command::TerrainShot { unit, .. }
            | Command::ShootPart { unit, .. } => unit,
            Command::Toss {
                unit,
                item: Belt::GasCanister,
                ..
            } => unit,
            _ => return None,
        };
        self.unit(unit)
            .filter(|u| u.side() == Side::Squad)
            .map(|_| AreaIntent::Seen)
    }

    pub(super) fn civilian_health(&self) -> std::collections::BTreeMap<CivilianId, (u16, GridPos)> {
        self.crowd
            .present()
            .iter()
            .map(|c| (c.id(), (c.hp(), c.pos())))
            .collect()
    }

    pub(super) fn mark_area_harm(&mut self, grid: &TileGrid, area: Option<&[GridPos]>) {
        let Some(intent) = self.area_intent.clone() else {
            return;
        };
        let seen = crate::fog::squad_view(grid, self);
        let ids: Vec<_> = self
            .crowd
            .present()
            .iter()
            .filter(|c| area.is_none_or(|area| area.contains(&c.pos())))
            .filter(|c| match &intent {
                AreaIntent::Seen => seen.contains(&c.pos()),
                AreaIntent::Listed(listed) => listed.contains(&c.id()),
            })
            .map(Civilian::id)
            .collect();
        for id in ids {
            self.crowd.mark_deliberate(id);
        }
    }

    pub(super) fn mark_fallen_harm(
        &mut self,
        grid: &TileGrid,
        before: &std::collections::BTreeMap<CivilianId, (u16, GridPos)>,
    ) {
        if !matches!(self.area_intent, Some(AreaIntent::Seen)) {
            return;
        }
        let seen = crate::fog::squad_view(grid, self);
        let ids: Vec<_> = before
            .iter()
            .filter(|&(id, &(hp, at))| {
                seen.contains(&at) && self.crowd.get(*id).is_some_and(|c| c.hp() < hp)
            })
            .map(|(&id, _)| id)
            .collect();
        for id in ids {
            self.crowd.mark_deliberate(id);
        }
    }

    /// What the map did to units and civilians during a command, after it. Runs after every
    /// accepted command.
    ///
    /// - Explosions (ADR 0026): every unit in a blast's area takes its unit damage, on
    ///   either side, including civilians. The blast is heard.
    /// - Every Silt or Bulwark touching electrified water dies (ADR 0020), whether the Silt stepped in, a
    ///   conduit was cut, or the environment phase spread the charge.
    ///
    /// If the active unit dies, the next unit's turn starts, as after any other ended turn.
    pub(super) fn resolve_hazards(&mut self, grid: &mut TileGrid, effects: &mut ActionEffects) {
        let mut primary = self.area_intent.is_some();
        loop {
            self.broken_mounts(grid, effects);
            while let Some(blast) = effects.blasts.get(effects.blasts_resolved).cloned() {
                effects.blasts_resolved += 1;
                self.blow_up(grid, effects, &blast, primary);
                primary = false;
            }
            if primary {
                let before = self.civilian_health();
                self.bring_down(grid, effects);
                self.mark_fallen_harm(grid, &before);
                primary = false;
            } else {
                self.bring_down(grid, effects);
            }
            // A surge or a hydrant can light gas with no damage of its own to report.
            if grid.sparked() {
                let mut flash = Damage::default();
                grid.settle(&mut flash);
                effects.record(self.round_number, None, flash);
            }
            if effects.blasts_resolved == effects.blasts.len() {
                break;
            }
        }
        self.surfaces_strike(grid, effects);
    }

    /// One blast: everyone in it, the noise, the push and what it shakes loose.
    fn blow_up(
        &mut self,
        grid: &mut TileGrid,
        effects: &mut ActionEffects,
        blast: &Blast,
        primary: bool,
    ) {
        let victims: Vec<_> = self
            .units()
            .filter(|u| u.cells().any(|p| blast.area.contains(&p)))
            .map(Unit::id)
            .collect();
        // A carrier and their passenger share a cell. Resolve each body once.
        for id in victims {
            let damage = self.soak(id, blast.profile.unit_damage, effects);
            self.hurt_unit(effects, id, damage);
        }
        self.crowd
            .injure(&blast.area, blast.source, blast.profile.unit_damage);
        if primary {
            self.mark_area_harm(grid, Some(&blast.area));
        }
        effects.acts.push(Act {
            at: blast.source,
            noise: Noise::Explosion,
            seen: Vec::new(),
        });
        self.knockback(grid, effects, blast);
        self.broken_mounts(grid, effects);
    }

    /// What water, live current and fire do to the creatures touching them now.
    fn surfaces_strike(&mut self, grid: &TileGrid, effects: &mut ActionEffects) {
        // Rehydrate on contact, including flooding during another unit's action.
        for (unit, _) in &mut self.units {
            if unit.dry_turns > 0 && crate::silt::is_water(grid, unit.pos) {
                unit.dry_turns = 0;
            }
        }
        let dead: Vec<_> = self
            .units()
            .filter(|u| {
                matches!(u.kind, UnitKind::Silt | UnitKind::Bulwark)
                    && u.cells().any(|p| crate::silt::is_live(grid, p))
            })
            .map(Unit::id)
            .collect();
        for id in dead {
            self.lethal(id, effects);
        }
        let broken: Vec<_> = self
            .units()
            .filter(|u| u.shell_breaks(grid))
            .map(Unit::id)
            .collect();
        for id in broken {
            self.remove(id, effects);
        }
        let scattered: Vec<_> = self
            .units()
            .filter(|u| u.scatters(grid))
            .map(Unit::id)
            .collect();
        for id in scattered {
            effects.events.push(Event::Scattered {
                unit: id,
                cause: crate::events::Scatter::Fire,
            });
            self.remove(id, effects);
        }
    }
}
