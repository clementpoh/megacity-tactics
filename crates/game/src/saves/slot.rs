//! The campaign being played: its file, its journal and the autosave.
use super::{
    Journal,
    attempt::Attempt,
    decision::{Deal, Decision, Pact},
    invalid, replace,
};
use crate::{
    battle_view::{BattleSim, Dispatch},
    city::CityLayer,
};
use bevy::prelude::*;
use sim::{
    city::{CaptiveId, Fate, Knowledge, Link, Payment, SpecimenChoice, StatementId, StatementUse},
    disclosure::Filing,
    equipment::Item,
    grid::FactionId,
    headquarters::Room,
    outposts::Outpost,
    projects::Project,
    results::Disclosure,
    soldiers::SoldierId,
};
use std::path::PathBuf;

#[derive(Resource)]
pub(crate) struct Slot {
    path: PathBuf,
    journal: Journal,
    last: Option<(usize, Option<u64>, Option<u64>)>,
    error: Option<Entity>,
}

impl Slot {
    pub(super) fn new(path: PathBuf, journal: Journal) -> Self {
        Self {
            path,
            journal,
            last: None,
            error: None,
        }
    }

    fn record(&mut self, decision: Decision) {
        self.journal.history.push(decision);
    }

    pub fn recruit(&mut self, id: SoldierId, aid: bool) {
        self.record(Decision::Appoint {
            id: id.0,
            aid,
            career_knack: true,
        });
    }

    pub fn equip(&mut self, id: SoldierId, item: Item) {
        self.record(Decision::Equip {
            id: id.0,
            item: item.key().into(),
        });
    }

    pub fn buy(&mut self, item: Item) {
        self.record(Decision::Purchase(item.key().into()));
    }

    pub fn smuggle(&mut self, item: Item) {
        self.record(Decision::Smuggle(item.key().into()));
    }

    pub fn research(&mut self, project: Project) {
        self.record(Decision::Research(project.code().into()));
    }

    pub fn license(&mut self, pattern: Project) {
        self.record(Decision::License(pattern.code().into()));
    }

    pub fn employ(&mut self, id: SoldierId) {
        self.record(Decision::Employ(id.0));
    }

    pub fn let_go(&mut self, id: SoldierId) {
        self.record(Decision::LetGo(id.0));
    }

    pub fn lease(&mut self, outpost: Outpost) {
        self.record(Decision::Lease(outpost.code().into()));
    }

    pub fn end_lease(&mut self, outpost: Outpost) {
        self.record(Decision::EndLease(outpost.code().into()));
    }

    pub fn stand_aside(&mut self) {
        self.record(Decision::StandAside);
    }

    pub fn pact(&mut self, pact: Pact) {
        self.record(pact.into());
    }

    pub fn deal(&mut self, deal: Deal) {
        self.record(Decision::Lender(deal.key().into()));
    }

    pub fn share(&mut self, finding: Knowledge, faction: FactionId, payment: Payment) {
        self.record(Decision::Share {
            finding: finding.code().into(),
            with: faction.0,
            payment,
        });
    }

    pub fn graft(&mut self, id: SoldierId) {
        self.record(Decision::Graft(id.0));
    }

    pub fn charter_order(&mut self, key: &str, subject: u64) {
        self.record(Decision::Charter {
            key: key.into(),
            subject,
        });
    }
    pub fn test_link(&mut self, link: Link) {
        self.record(Decision::Link {
            clue: link.clue.code(),
            thread: link.thread.code().into(),
        });
    }

    pub fn wait(&mut self) {
        self.record(Decision::Wait);
    }

    pub fn suppress_link(&mut self) {
        self.record(Decision::SuppressLink);
    }

    pub fn screen_patients(&mut self) {
        self.record(Decision::ScreenPatients);
    }

    pub fn assess_exposure(&mut self) {
        self.record(Decision::AssessExposure);
    }

    pub fn settle_captive(&mut self, id: CaptiveId, fate: Fate) {
        self.record(Decision::Captive {
            id: id.0,
            fate: fate.into(),
        });
    }

    pub fn question(&mut self, id: CaptiveId) {
        self.record(Decision::Question(id.0));
    }

    pub fn use_statement(&mut self, id: StatementId, how: StatementUse) {
        self.record(Decision::Statement { id: id.0, how });
    }

    pub fn study_vatborn(&mut self) {
        self.record(Decision::StudyVatborn);
    }

    pub fn study_heat_organ(&mut self) {
        self.record(Decision::StudyHeatOrgan);
    }

    pub fn order(&mut self, room: Room) {
        self.record(Decision::Restore(room.name().into()));
    }

    pub fn dig(&mut self) {
        self.record(Decision::Dig);
    }

    pub fn build(&mut self, depth: u8, room: Room) {
        self.record(Decision::Build {
            depth,
            room: room.name().into(),
        });
    }

    pub fn complete(
        &mut self,
        dispatch: Dispatch<'_>,
        filing: Filing,
        custody: Option<SpecimenChoice>,
    ) {
        let mut attempt = Box::new(Attempt::capture(dispatch));
        attempt.retained_vatborn = custody.map(|choice| choice == SpecimenChoice::Retain);
        self.record(match filing {
            Filing::Testimony(route) => Decision::Testimony { route, attempt },
            Filing::Account(Disclosure::Suppress) => Decision::Debrief(attempt),
            Filing::Account(Disclosure::Selective) => Decision::Selective(attempt),
            Filing::Account(Disclosure::Publish) => Decision::Publish(attempt),
        });
    }
}

pub(super) fn autosave(
    mut commands: Commands,
    mut slot: ResMut<Slot>,
    city: Res<CityLayer>,
    sim: Res<BattleSim>,
    fog: Option<Res<crate::fog::FogMemory>>,
) {
    // Until Take command the guided walk can be repeated from the platform.
    // Only the post-lift search is a campaign dispatch.
    let mission = city
        .campaign
        .mission()
        .filter(|plan| !(plan.is_opening() && sim.in_investigation()));
    let revision = (
        slot.journal.history.len(),
        mission.map(|_| sim.version()),
        mission.and_then(|_| fog.as_ref()?.revision()),
    );
    let dispatch = mission
        .map(|plan| {
            sim.dispatch(plan)
                .ok_or_else(|| invalid("battle does not match campaign assignment"))
        })
        .transpose();
    let read = slot.journal.bookmarks == city.bookmarks && slot.journal.kits == city.kits;
    if dispatch.is_ok() && read && slot.last == Some(revision) && slot.error.is_none() {
        return;
    }
    let result = dispatch.and_then(|active| {
        slot.journal.terrain = active
            .and_then(|_| fog.as_ref().map(|f| f.snapshot()))
            .unwrap_or_default();
        slot.journal.active = active.map(Attempt::capture);
        slot.journal.bookmarks = city.bookmarks.clone();
        slot.journal.kits = city.kits.clone();
        let data = serde_json::to_vec(&slot.journal)?;
        replace(&slot.path, &data)
    });
    match result {
        Ok(()) => {
            slot.last = Some(revision);
            if let Some(id) = slot.error.take() {
                commands.entity(id).despawn();
            }
        }
        Err(e) if slot.error.is_none() => {
            error!("Cannot save {}: {e}", slot.path.display());
            slot.error = Some(
                commands
                    .spawn((
                        Text::new("Autosave failed · check save folder"),
                        GlobalZIndex(200),
                        BackgroundColor(Color::srgb(0.45, 0.04, 0.03)),
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(72),
                            left: px(16),
                            ..default()
                        },
                    ))
                    .id(),
            );
        }
        Err(_) => {}
    }
}
