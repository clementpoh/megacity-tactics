//! The creatures the squad has seen and defeated, for the Catalogue (ADR 0050).
//! Not hashed: no rule reads it.
use super::*;
use crate::catalogue::Encounters;

impl Battle {
    pub fn encounters(&self) -> &Encounters {
        &self.encounters
    }

    /// Forget what the anonymous map showed before the real squad and creatures were placed.
    pub(crate) fn restart_encounters(&mut self, grid: &TileGrid) {
        self.encounters = Encounters::default();
        self.record_sightings(grid);
    }

    /// An unturned Window is a civilian, not a unit, so it can never be recorded here.
    pub(crate) fn record_sightings(&mut self, grid: &TileGrid) {
        self.practise_sightings(grid);
        for (creature, _) in &self.units {
            let seen = creature.kind.is_horror()
                && (self.units().any(|u| {
                    u.side == Side::Squad && u.down.is_none() && u.sees_unit(grid, creature)
                }) || self
                    .drones()
                    .any(|(_, at)| creature.cells().any(|p| crate::fog::sees(grid, at, p))));
            if seen {
                self.encounters.sight(creature.kind);
            }
        }
    }
}
