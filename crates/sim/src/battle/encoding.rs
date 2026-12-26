//! Fixed replay encoding. Preserve field order for existing journals.
use super::{Battle, Side, Unit, UnitKind};
use crate::replay::Fnv1a;

/// Marks a unit kind other than standard in the battle encoding (ADR 0020).
const KIND_TAG: u64 = 0x5117;
/// Marks a unit's weapon in the battle encoding (ADR 0023). Written only for an armed unit,
/// so battles without weapons hash as they did before weapons existed.
const WEAPON_TAG: u64 = 0x9EA0;
/// Marks a chosen loadout and the armour left (ADR 0024).
const LOADOUT_TAG: u64 = 0x4C4F_4144;
/// Marks an enemy's own suit, and one trained to go on Guard (ADR 0022).
const SUIT_TAG: u64 = 0x5355_4954;
const DRILL_TAG: u64 = 0x4452_494C;
const HAMMER_TAG: u64 = 0x4841_4D52;
/// Marks what is left on a belt (ADR 0024).
const BELT_TAG: u64 = 0x4245_4C54;
/// Marks the treatments left in a field medical pack (ADR 0024).
const PACK_TAG: u64 = 0x5041_434B;
/// Marks the shots left in a cell carbine, and an agent with muscle grafts (ADR 0016).
const CHARGE_TAG: u64 = 0x4345_4C4C;
const GRAFT_TAG: u64 = 0x4752_4654;
/// Marks an agent on their last stand (ADR 0016).
const STAND_TAG: u64 = 0x5354_4E44;
/// Marks finished research taken into the mission (ADR 0016).
const BRIEFING_TAG: u64 = 0x4252_4945;
/// Marks an enemy knocked out or restrained (ADR 0027).
const DOWN_TAG: u64 = 0x444F_574E;

fn encode_proficiency(h: &mut Fnv1a, p: crate::soldiers::Proficiency) {
    for points in [p.quick, p.aimed, p.guard] {
        h.write_u64(u64::from(points));
    }
}

fn encode_knacks(
    h: &mut Fnv1a,
    progress: crate::soldiers::Knacks,
    lineup: crate::soldiers::Lineup,
) {
    use crate::soldiers::Knack;
    if lineup.tracks_veterans() {
        h.write_u64(progress.uncanny_cap() as u64);
    }
    for k in Knack::ALL {
        if lineup.counts(k) {
            h.write_u64(u64::from(progress.count(k)));
        }
    }
}

impl Unit {
    fn encode(&self, h: &mut Fnv1a, legacy: bool, lineup: Option<crate::soldiers::Lineup>) {
        h.write_u64(match self.side() {
            Side::Squad => 0,
            Side::Enemy => 1,
            Side::Faction(f) => 2 + u64::from(f.0),
        });
        h.write_u64(u64::from(self.pos().x));
        h.write_u64(u64::from(self.pos().y));
        h.write_u64(u64::from(self.pos().z));
        h.write_u64(u64::from(self.hp()));
        h.write_u64(u64::from(self.initiative()));
        // Only an armed unit writes its weapon, so battles without weapons hash as they did
        // before weapons existed (ADR 0023).
        if lineup.is_some_and(|l| l.tracks_spotting()) && self.side() == Side::Enemy {
            h.write_u64(u64::from(self.sighting.is_some()));
            if let Some(s) = self.sighting {
                h.write_u64(u64::from(s.scout.0));
                h.write_u64(u64::from(s.round));
                h.write_u64(u64::from(s.assisted));
                h.write_u64(s.mark.map_or(u64::MAX, |p| {
                    u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32
                }));
            }
        }
        if let Some(id) = self.carrier {
            h.write_u64(0x43415252);
            h.write_u64(id.0.into());
        }
        if self.soldier.is_some() || self.wounded {
            use crate::soldiers::Down;
            if let (Some(deeds), Some(lineup)) = (self.deeds, lineup) {
                encode_knacks(h, deeds, lineup);
                h.write_u64(u64::from(self.quickdraw_used));
                h.write_u64(u64::from(self.reactions));
                h.write_u64(self.evacuation_orders.len() as u64);
                for id in &self.evacuation_orders {
                    h.write_u64(u64::from(id.0));
                }
            }
            if lineup.is_some_and(|l| l.tracks_veterans()) {
                h.write_u64(u64::from(self.contacted_press));
                h.write_u64(u64::from(self.turn_spending));
                h.write_u64(u64::from(self.trained_endurance));
            }
            h.write_u64(u64::from(self.hits));
            if self.practice != crate::soldiers::Proficiency::default() {
                h.write_u64(0x50524143);
                encode_proficiency(h, self.practice);
            }
            if self.reflexes > 0 {
                h.write_u64(0x52464c58);
                h.write_u64(self.reflexes.into());
            }
            h.write_u64(u64::from(self.wounded));
            h.write_u64(match self.down {
                None => 0,
                Some(Down::Bleeding(n)) => u64::from(n),
                Some(Down::Unconscious(n)) => 256 + u64::from(n),
                Some(Down::Restrained) => 512,
            });
        } else if let Some(down) = self.down {
            // Only a captured enemy has no service record. Written only while it is
            // down, so battles without captures hash as they did before.
            use crate::soldiers::Down;
            h.write_u64(DOWN_TAG);
            h.write_u64(match down {
                Down::Bleeding(n) => u64::from(n),
                Down::Unconscious(n) => 256 + u64::from(n),
                Down::Restrained => 512,
            });
        }
        if let Some(w) = self.weapon() {
            h.write_u64(WEAPON_TAG);
            h.write_u64(u64::from(w.ap));
            h.write_u64(u64::from(w.damage));
            h.write_u64(u64::from(w.accuracy));
            h.write_u64(u64::from(w.optimal_range));
            h.write_u64(u64::from(w.max_range));
        }
        if let Some(loadout) = self.loadout {
            h.write_u64(LOADOUT_TAG);
            h.write_u64(loadout.code());
            h.write_u64(u64::from(self.armour));
            // Only a unit sent out with a belt writes it, so older loadouts hash as before.
            if loadout != loadout.without_belt() {
                h.write_u64(BELT_TAG);
                for item in self.belt {
                    h.write_u64(item as u64);
                }
            }
            if self.pack_uses > 0 {
                h.write_u64(PACK_TAG);
                h.write_u64(self.pack_uses.into());
            }
        }
        // Only a patrol that brings a charge has a belt without a loadout.
        if self.loadout.is_none() && self.belt().next().is_some() {
            h.write_u64(BELT_TAG);
            for item in self.belt {
                h.write_u64(item as u64);
            }
        }
        if self.worn != crate::equipment::Armour::None {
            h.write_u64(SUIT_TAG);
            h.write_u64(self.worn as u64);
            h.write_u64(u64::from(self.armour));
        }
        if self.charter_kit {
            h.write_u64(0x43484152544552);
            h.write_u64(u64::from(self.reserve_shots));
            h.write_u64(u64::from(self.regarded));
        }
        if let Some(shots) = self.charge {
            h.write_u64(CHARGE_TAG);
            h.write_u64(u64::from(shots));
        }
        if self.grafted() {
            h.write_u64(GRAFT_TAG);
        }
        if let Some(turns) = self.last_stand {
            h.write_u64(STAND_TAG);
            h.write_u64(turns.into());
        }
        if self.drilled {
            h.write_u64(DRILL_TAG);
        }
        if self.hammer {
            h.write_u64(HAMMER_TAG);
        }
        if !self.briefing.is_empty() {
            h.write_u64(BRIEFING_TAG);
            h.write_u64(self.briefing.code());
        }
        // Only kinds other than standard are written, so battles without them hash
        // as they did before kinds existed. The tag keeps it apart from the AP after.
        if self.kind() != UnitKind::Standard {
            if self.footprint() == super::Footprint::Square {
                h.write_u64(0x325832);
            }
            h.write_u64(KIND_TAG);
            h.write_u64(match self.kind() {
                UnitKind::Standard => 0,
                UnitKind::Silt => 1,
                UnitKind::Window => 2,
                UnitKind::Stoker(super::HeatOrgan::Unknown) => 3,
                UnitKind::Stoker(super::HeatOrgan::Exposed) => 4,
                UnitKind::Stoker(super::HeatOrgan::Disabled) => 5,
                UnitKind::Bulwark => 6,
                UnitKind::Vatborn => 7,
                UnitKind::Borer => 8,
                UnitKind::Husk(super::HuskState::Living) => 9,
                UnitKind::Husk(super::HuskState::Shell) => 10,
                UnitKind::Murmuration => 11,
            });
        }
        if !legacy {
            if self.dry_turns != 0 {
                h.write_u64(0x445259);
                h.write_u64(u64::from(self.dry_turns));
            }
            if self.heavy_armour {
                h.write_u64(0x48454156);
            }
            if let Some(cell) = self.haymaker {
                h.write_u64(0x4841594D);
                h.write_u64(u64::from(cell.x));
                h.write_u64(u64::from(cell.y));
                h.write_u64(u64::from(cell.z));
            }
            if self.deeds.is_none() && self.watching() {
                h.write_u64(0x57415443);
            }
            if self.facing != crate::fog::Facing::All {
                h.write_u64(0x46414345);
                h.write_u64(self.facing as u64);
            }
            if !self.conditions.is_empty() {
                h.write_u64(0x53544154);
                h.write_u64(self.conditions.len() as u64);
                for condition in &self.conditions {
                    h.write_u64(condition.status as u64);
                    h.write_u64(u64::from(condition.turns));
                }
            }
        }
    }
}
impl Battle {
    pub(crate) fn encode_assistance(&self, h: &mut Fnv1a) {
        if self.stabilisations.is_empty() && self.staff_guide.is_none() {
            return;
        }
        h.write_u64(0x48454c50);
        h.write_u64(self.staff_guide.map_or(u64::MAX, |id| u64::from(id.0)));
        h.write_u64(self.stabilisations.len() as u64);
        for (helper, patient) in &self.stabilisations {
            h.write_u64(u64::from(helper.0));
            h.write_u64(u64::from(patient.0));
        }
    }

    /// Hash a battle in a fixed order: round, active unit, every unit with its AP, and the
    /// queue order. Units are written sorted by id so the encoding does not depend on the
    /// order they were added.
    pub(crate) fn encode(&self, h: &mut Fnv1a, legacy: bool) {
        if let Some(w) = self.early_ward() {
            h.write_u64(0x0642);
            h.write_u64(w.returnee.code().into());
            h.write_u64(w.checked.into());
            h.write_u64(w.transfer.into());
        }
        if let Some(s) = self.third_shift() {
            s.encode(h);
        }
        if let Some(t) = self.two_taps() {
            t.encode(h);
        }
        if let Some(raid) = self.raid() {
            raid.encode(h);
        }
        if let Some(goods) = self.goods() {
            goods.encode(h);
        }
        if let Some(w) = &self.withdrawal {
            h.write_u64(0x45584954);
            h.write_u64(w.closed.into());
            h.write_u64(w.survivor.map_or(0, |id| id.0));
            h.write_u64(w.seats.len() as u64);
            for seat in &w.seats {
                h.write_u64(seat.0.into());
            }
            h.write_u64(w.safe.len() as u64);
            for (id, agent) in &w.safe {
                h.write_u64(id.0.into());
                agent.encode(h, legacy, self.lineup());
            }
        }
        self.encode_awareness(h);
        if let Some(trial) = self.trial() {
            trial.encode(h);
        }
        if let Some(lineup) = self.lineup() {
            if lineup.tracks_talents() {
                self.encode_civic(h);
                self.encode_field_skills(h);
                self.encode_uncanny(h);
                self.encode_pairs(h);
                for mask in lineup.pairs() {
                    h.write_u64(mask.into());
                }
            }
            h.write_u64(if lineup.tracks_uncanny_deeds() {
                0x524f5342
            } else if lineup.tracks_veterans() {
                0x524f5341
            } else if lineup.tracks_reflexes() {
                0x524f5339
            } else if lineup.tracks_talents() {
                0x524f5338
            } else if lineup.tracks_streetcraft() {
                0x524f5337
            } else if lineup.tracks_fieldcraft() {
                0x524f5336
            } else if lineup.tracks_specialists() {
                0x524f5335
            } else if lineup.tracks_spotting() {
                0x524f5334
            } else if lineup.tracks_knacks() {
                0x524f5333
            } else if lineup.tracks_proficiency() {
                0x524f5332
            } else {
                0x524f5354
            });
            h.write_u64(lineup.members().count() as u64);
            for s in lineup.members() {
                h.write_u64(s.id.0);
                h.write_u64(u64::from(s.aim));
                h.write_u64(u64::from(s.toughness));
                // Old lineups encode zero Reflex exactly as before. Credit is 0 or 1.
                h.write_u64(
                    u64::from(s.credit)
                        | (u64::from(s.reflex) << 8)
                        | (u64::from(s.reflex_credit) << 16),
                );
                if lineup.tracks_veterans() {
                    h.write_u64(u64::from(s.endurance.returns()));
                }
                if lineup.tracks_proficiency() {
                    encode_proficiency(h, s.proficiency);
                }
                if lineup.tracks_knacks() {
                    encode_knacks(h, s.knacks, lineup);
                }
            }
        }
        if let Some(cover) = self.protection() {
            h.write_u64(0x504158);
            h.write_u64(cover.tier as u64);
            h.write_u64(cover.occupant.map_or(u64::MAX, |id| u64::from(id.0)));
        }
        self.encode_responders(h);
        if self.marked {
            h.write_u64(0x4e414d45);
        }
        if let Some(team) = self.team {
            h.write_u64(0x43524557);
            h.write_u64(u64::from(team.faction.0));
            h.write_u64(team.progress as u64);
        }
        let objective = self.objective();
        if objective.task() != crate::objectives::Task::Combat {
            h.write_u64(0x4f424a454354);
            h.write_u64(objective.task() as u64);
            h.write_u64(u64::from(objective.progress));
            h.write_u64(objective.courier.map_or(u64::MAX, |id| u64::from(id.0)));
            if let Some(search) = objective.search() {
                h.write_u64(0x4f524348);
                h.write_u64(u64::from(search.contact));
                h.write_u64(u64::from(search.radio));
            }
            for p in objective.points {
                h.write_u64(p.map_or(u64::MAX, |p| {
                    u64::from(p.x) | u64::from(p.y) << 16 | u64::from(p.z) << 32
                }));
            }
        }
        h.write_u64(u64::from(self.round_number()));
        h.write_u64(self.active().map_or(u64::MAX, |u| u64::from(u.0)));
        let mut roster: Vec<_> = self.units.iter().collect();
        roster.sort_unstable_by_key(|(unit, _)| unit.id());
        h.write_u64(roster.len() as u64);
        for (unit, ap) in roster {
            h.write_u64(u64::from(unit.id().0));
            unit.encode(h, legacy, self.lineup());
            h.write_u64(u64::from(ap.units()));
        }
        self.round.encode(h, legacy);
        // Patrols (ADR 0014): each enemy's beat and where it is heading, in unit id order. A
        // battle with no patrols writes nothing here, so its hash is the one it had before.
        let mut patrols: Vec<_> = self.patrols().collect();
        patrols.sort_by_key(|p| p.id());
        for p in patrols {
            h.write_u64(1);
            h.write_u64(u64::from(p.id().0));
            h.write_u64(p.beat().len() as u64);
            for c in p.beat() {
                h.write_u64(u64::from(c.x));
                h.write_u64(u64::from(c.y));
                h.write_u64(u64::from(c.z));
            }
            h.write_u64(p.heading_index() as u64);
            h.write_u64(u64::from(p.is_forward()));
        }
        self.crowd.encode(h, legacy);
        if self.even_rescue && !legacy {
            h.write_u64(0x524553435545);
        }
        if self.deliberate_area && !legacy {
            h.write_u64(0x41524541);
        }
        self.encode_charges(h);
        self.encode_chalk(h);
        self.encode_lasting(h);
        self.encode_drones(h);
        self.encode_ears(h);
        if self.charter != 0 {
            h.write_u64(0x564947494C);
            h.write_u64(u64::from(self.charter));
            if let Some(p) = self.trace_anchor {
                h.write_u64(1);
                h.write_u64(u64::from(p.x));
                h.write_u64(u64::from(p.y));
                h.write_u64(u64::from(p.z));
            } else {
                h.write_u64(0);
            }
        }
        self.encode_salvage(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        battle::{Condition, Status},
        grid::GridPos,
        turn::UnitId,
    };

    #[test]
    fn pending_watch_changes_the_replay_hash() {
        let mut unit = Unit::new(UnitId(1), Side::Squad, GridPos { x: 0, y: 0, z: 0 }, 10, 1)
            .with_weapon(crate::ranged::CARBINE);
        let mut plain = Fnv1a::new();
        unit.encode(&mut plain, false, None);
        unit.reactions = 1;
        let mut waiting = Fnv1a::new();
        unit.encode(&mut waiting, false, None);
        assert_ne!(plain.finish(), waiting.finish());
    }

    #[test]
    fn remaining_status_duration_changes_the_replay_hash() {
        let hash = |turns, legacy| {
            let mut unit = Unit::new(UnitId(1), Side::Squad, GridPos { x: 0, y: 0, z: 0 }, 10, 1);
            unit.conditions.push(Condition {
                status: Status::Burning,
                turns,
            });
            let mut h = Fnv1a::new();
            unit.encode(&mut h, legacy, None);
            h.finish()
        };
        assert_ne!(hash(1, false), hash(2, false));
        assert_eq!(hash(1, true), hash(2, true));
    }
}
