//! The office's own file while raiders are at its door (ADR 0017), and the words for a raid.
use super::*;
use sim::{
    city::{Raiders, Target},
    headquarters::{Room, RoomStatus},
    heat::DistrictId,
};

/// What they want, in the middle of a sentence.
pub(in crate::city) fn wanted(c: &Campaign, target: Target) -> String {
    match target {
        Target::Captive(id) => match c.captives().iter().find(|held| held.id == id) {
            Some(held) => match held.crew {
                Some(crew) => format!("the {} we are holding", crew.member()),
                None => "someone we are holding".into(),
            },
            None => "someone we were holding".into(),
        },
        Target::Papers(project) => format!("our papers on {}", research::name(project)),
    }
}

/// How to keep them away once the letter has come.
pub(super) fn way_out(target: Target) -> &'static str {
    match target {
        Target::Captive(_) => "If the captive is gone by then, nobody will come.",
        Target::Papers(_) => "We can't unlearn the work, so expect them.",
    }
}

pub(super) fn warning(c: &Campaign, target: Target) -> String {
    let wanted = wanted(c, target);
    format!(
        "Raiders are coming to our office tomorrow for {wanted}. The note is unsigned and doesn't say who is paying them. {} Any agent fit for duty can defend the house.",
        way_out(target)
    )
}

pub(super) fn arrival(c: &Campaign, target: Target) -> String {
    format!(
        "They are at the street door, and they want {}. Everything else waits until we have dealt with them. Choose who defends the office, or stand aside and let them take it.",
        wanted(c, target)
    )
}

/// The raid under way in this district, if it is the one with the office in it.
pub(in crate::city) fn at_door(c: &Campaign, district: DistrictId) -> Option<Raiders> {
    c.raid_today()
        .filter(|_| district == Building::Office.district())
}

impl Layout {
    /// The office in the panel under the city map.
    pub(in crate::city::hud) fn raid_details(
        &self,
        p: &mut ChildSpawnerCommands,
        city: &CityLayer,
        raid: Raiders,
    ) {
        let wanted = wanted(&city.campaign, raid.target);
        p.spawn(Node {
            flex_grow: 1.,
            ..row(self.margin)
        })
        .with_children(|p| {
            self.mark(p, Mark::Patch(raid.crew), 48., WHITE);
            p.spawn(column(2.)).with_children(|p| {
                p.spawn(self.label("Raiders at our door", 21., WHITE, true));
                p.spawn(self.label(format!("They want {wanted}."), 16., CORAL, true));
                let note = city.refusal.map_or(
                    "Nothing else can happen until we have dealt with them.",
                    explain,
                );
                p.spawn(self.label(note, 14., MUTED, false));
            });
        });
    }

    pub(super) fn raid_file(
        &self,
        commands: &mut Commands,
        city: &CityLayer,
        index: usize,
        raid: Raiders,
    ) {
        let c = &city.campaign;
        self.sheet(commands, |p| {
            p.spawn(row(10.)).with_children(|p| {
                self.mark(p, Mark::Patch(raid.crew), 44., WHITE);
                p.spawn(column(2.)).with_children(|p| {
                    p.spawn(self.label("Raiders at the door", 24., INK, true));
                    let who = format!("They are {}. We don't know who pays them.", raid.crew.name());
                    p.spawn(self.label(who, 15., INK, false));
                });
            });
            rule(p);
            p.spawn(self.label(
                format!("They want {}.", wanted(c, raid.target)),
                17.,
                SEAL,
                true,
            ));
            let ready = c.roster().ready(c.day()).count();
            let open: Vec<_> = Room::ALL
                .into_iter()
                .filter(|&room| c.headquarters().status(room, c.day()) == RoomStatus::Open)
                .map(Room::name)
                .collect();
            let staff: Vec<_> = c
                .staff()
                .iter()
                .filter(|e| c.staff_rest(e.id).is_none())
                .map(|e| format!("{} ({})", bureau::full_name(c, e.id), bureau::job(e.profession)))
                .collect();
            let list = |names: Vec<String>, none: &str| {
                if names.is_empty() {
                    none.to_owned()
                } else {
                    names.join(", ")
                }
            };
            let rooms = list(open.into_iter().map(Into::into).collect(), "none yet");
            for line in [
                format!("Agents fit to defend: {ready}"),
                format!("Staff in the building: {}", list(staff, "nobody")),
                format!("Restored rooms: {rooms}"),
            ] {
                p.spawn(self.label(line, 15., INK, false));
            }
            rule(p);
            p.spawn(self.label(
                match raid.target {
                    Target::Captive(_) => "Staff can be killed. If they break into the cells, Containment closes until we repair it.",
                    Target::Papers(_) => "Staff can be killed. A wrecked room closes until we repair it.",
                },
                15.,
                INK,
                false,
            ));
            p.spawn(self.label(
                "Stand aside and they take what they want, but nobody is hurt.",
                15.,
                INK,
                false,
            ));
            if let Some(refusal) = city.refusal {
                p.spawn(self.label(explain(refusal), 15., SEAL, true));
            }
            p.spawn(row(6.)).with_children(|p| {
                if ready > 0 {
                    self.button(p, Action::Launch(index), "Defend the office");
                    self.button(p, Action::Review(index), "Choose squad");
                }
                self.button(p, Action::StandAside, "Stand aside");
                self.button(p, Action::Back, "Map");
            });
        });
    }
}
