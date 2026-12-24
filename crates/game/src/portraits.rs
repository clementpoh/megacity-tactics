//! Portraits belong to service files. Squad slots and uniform numbers can change.
use bevy::prelude::*;
use sim::{
    city::{Campaign, ServiceEvent},
    soldiers::{FOUNDERS, SoldierId},
};
use std::collections::BTreeMap;

// The numbered portrait collection grows independently of the name list.
const REGULAR: usize = 48;
const COUNT: usize = REGULAR + FOUNDERS.len();

fn path(index: usize) -> String {
    if index < REGULAR {
        // Match the ages in the four original personnel files.
        let number = [2, 1, 4, 3].get(index).copied().unwrap_or(index + 1);
        format!("portraits/{number:02}.png")
    } else {
        format!("portraits/f{:03}.png", index - REGULAR + 1)
    }
}

#[derive(Resource, Clone)]
pub(crate) struct Portraits {
    images: [Handle<Image>; COUNT],
    assignments: BTreeMap<u64, usize>,
}

impl FromWorld for Portraits {
    fn from_world(world: &mut World) -> Self {
        let server = world
            .get_resource::<AssetServer>()
            .filter(|_| world.contains_resource::<Assets<Image>>());
        Self {
            images: std::array::from_fn(|i| server.map(|s| s.load(path(i))).unwrap_or_default()),
            assignments: BTreeMap::new(),
        }
    }
}

fn preferred(id: SoldierId) -> usize {
    id.founder().map_or_else(
        || (id.0.saturating_sub(1) % REGULAR as u64) as usize,
        |i| REGULAR + i,
    )
}

impl Portraits {
    // Applicants can skip file numbers. Reconstruct from the journal so a late
    // hire never displaces an existing colleague, including one still missing.
    pub fn assigned(&self, campaign: &Campaign) -> Self {
        let mut book = self.clone();
        let mut in_use = [0usize; REGULAR];
        let mut uses = [0usize; REGULAR];
        let changes = campaign.service_entries().filter_map(|e| {
            if matches!(e.event, ServiceEvent::Joined) {
                Some((e.agent, true))
            } else if e.is_loss() {
                Some((e.agent, false))
            } else {
                None
            }
        });
        let offer = campaign
            .roster()
            .candidate(campaign.day())
            .map(|s| (s.id, true));
        for (id, joining) in changes.chain(offer) {
            if id.founder().is_some() {
                continue;
            }
            if joining {
                let start = preferred(id);
                let face = (0..REGULAR)
                    .map(|i| (start + i) % REGULAR)
                    .min_by_key(|&i| (in_use[i], uses[i]))
                    .unwrap_or(start);
                book.assignments.insert(id.0, face);
                in_use[face] += 1;
                uses[face] += 1;
            } else if let Some(&face) = book.assignments.get(&id.0) {
                in_use[face] = in_use[face].saturating_sub(1);
            }
        }
        book
    }

    fn index(&self, id: SoldierId) -> usize {
        self.assignments
            .get(&id.0)
            .copied()
            .unwrap_or_else(|| preferred(id))
    }

    pub fn agent(&self, id: SoldierId, size: f32) -> impl Bundle + use<> {
        self.tile(self.index(id), size)
    }

    pub fn standalone(&self, seat: u16, orchard: bool, size: f32) -> impl Bundle + use<> {
        let i = usize::from(seat.saturating_sub(1));
        let founder = orchard
            .then(|| crate::battle_view::founder(sim::turn::UnitId(seat)))
            .flatten();
        self.tile(founder.map_or(i % REGULAR, preferred), size)
    }

    fn tile(&self, index: usize, size: f32) -> impl Bundle + use<> {
        (
            ImageNode::new(self.images[index].clone()),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_portrait_is_a_distinct_square_png() {
        let shipped = std::fs::read_dir(crate::asset_root().join("portraits"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "png"))
            .count();
        assert_eq!(shipped, COUNT, "every portrait must be reachable");
        let mut pictures = Vec::new();
        for index in 0..COUNT {
            let bytes = std::fs::read(crate::asset_root().join(path(index))).unwrap();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            assert_eq!(&bytes[16..24], &[0, 0, 0, 96, 0, 0, 0, 96]);
            assert!(!pictures.contains(&bytes));
            pictures.push(bytes);
        }
    }

    #[test]
    fn all_six_founders_keep_their_own_faces_including_a_missing_file() {
        // This older opening files all six, with Tomas already missing.
        let campaign = Campaign::opening_without_tomas(1);
        let portraits = Portraits::from_world(&mut World::new()).assigned(&campaign);
        let mut indices = Vec::new();
        for entry in campaign
            .service_entries()
            .filter(|e| matches!(e.event, ServiceEvent::Joined))
        {
            let index = portraits.index(entry.agent);
            assert_eq!(FOUNDERS[index - REGULAR], entry.agent.given_name());
            indices.push(index);
        }
        indices.sort();
        assert_eq!(indices, (REGULAR..COUNT).collect::<Vec<_>>());
    }

    #[test]
    fn offers_use_every_regular_portrait_before_names_repeat() {
        let (mut campaign, _) = Campaign::prototype();
        let portraits = Portraits::from_world(&mut World::new());
        for index in sim::soldiers::STARTING_AGENTS..REGULAR {
            let id = campaign.roster().candidate(campaign.day()).unwrap().id;
            assert_eq!(id.name(), id.given_name());
            assert_eq!(portraits.assigned(&campaign).index(id), index);
            campaign.wait().unwrap();
        }
    }

    #[test]
    fn a_late_applicant_keeps_the_preview_face_without_duplicating_a_starter() {
        let (mut campaign, _) = Campaign::prototype();
        // Skip enough applications to exhaust the numbered images once.
        for _ in sim::soldiers::STARTING_AGENTS..REGULAR {
            campaign.wait().unwrap();
        }
        let portraits = Portraits::from_world(&mut World::new());
        let applicant = campaign.roster().candidate(campaign.day()).unwrap().id;
        assert_eq!(preferred(applicant), preferred(SoldierId(1)));
        let preview = portraits.assigned(&campaign).index(applicant);
        assert_eq!(campaign.recruit().unwrap().id, applicant);
        let book = portraits.assigned(&campaign);
        assert_eq!(preview, book.index(applicant));
        for i in 1..=4 {
            assert_eq!(book.index(SoldierId(i)), (i - 1) as usize);
            assert_ne!(book.index(SoldierId(i)), preview);
        }
    }
}
