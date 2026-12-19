//! A trace of ordinary work at the entrance and a second detail at the
//! dispatch marker. These are presentation only, attached to existing cells.
use super::*;
use Architecture::*;
use sim::{
    grid::{GridPos, PartKind},
    objectives::Task,
    sites::Wing,
};

pub(crate) fn desk(site: Location) -> GridPos {
    if site.area() == Area::Market && site.wing() == Wing::Front {
        let (x, y) = sim::prototype_map::STALLS[0];
        return GridPos { x, y, z: 0 };
    }
    GridPos {
        x: site.entrance() - 1,
        y: 2,
        z: 0,
    }
}

pub(crate) fn call(site: Location) -> &'static str {
    match site.area() {
        Area::Assembly => "The roll call stopped halfway through the visitors’ gallery.",
        Area::Glasshouse => "The school tour left before collecting its seedlings.",
        Area::Tunnels => "The night shift clocked out twice.",
        Area::Residence => "The breakfast service keeps sending trays to a vacant flat.",
        Area::Market | Area::Shop => "The scales are still printing receipts.",
        a => match a.architecture() {
            Civic => "The queue has stopped moving. The ticket bell is still ringing.",
            Garden => "Someone has switched the sample labels.",
            Works => "The shift bell rang an hour early.",
            Arcade => "The morning delivery is waiting for a signature.",
            Residential => "Breakfast has been left outside.",
        },
    }
}
pub(crate) fn detail(site: Location) -> &'static str {
    match site.area() {
        Area::Assembly => "Ballot desk · Two visitor passes bear the same thumbprint.",
        Area::Glasshouse => "Class tray · A child has given each seedling a name. One is yours.",
        Area::Tunnels => "Time clock · Both cards are warm. The second shift ends tomorrow.",
        Area::Residence => "Breakfast tray · Two cups, one key. The tea is still hot.",
        Area::Market | Area::Shop => {
            "Fruit scale · The last three slips give the weight of an empty street."
        }
        a => match a.architecture() {
            Civic => "Ticket desk · Every slip since noon carries the number 38.",
            Garden => "Sample tray · The new labels are in the same cramped handwriting.",
            Works => "Time clock · Half the punch cards are still in their slots.",
            Arcade => "Delivery cart · A single orange rolls back against the slope.",
            Residential => "A cup of tea has gone cold.",
        },
    }
}

pub(crate) fn inspect(sim: &crate::battle_view::BattleSim, cell: GridPos) -> Option<&'static str> {
    let site = sim.location()?;
    let part = sim.state().grid().get(cell)?;
    if cell == desk(site) && part.kind == PartKind::Prop {
        return Some(detail(site));
    }
    if part.kind == PartKind::Rubble {
        return None;
    }
    let start = sim.start().battle()?;
    let objective = start.objective();
    let index = objective.markers(start).iter().position(|&p| p == cell)?;
    Some(match objective.task() {
        Task::Combat => return None,
        Task::Investigation if index == 0 => {
            "A carbon copy · The dispatch stamp matches the one upstairs."
        }
        Task::Investigation => {
            "The original · Someone signed for the delivery a day before it was sent."
        }
        Task::Rescue => "Duty post · A note asks the next shift to leave the lift light on.",
        Task::Infiltration => "Tenant register · A new name appears each time the list refreshes.",
        Task::Containment => "Seal · A courier has chalked a detour around this spot.",
        Task::Evacuation => "Public exit · A paper arrow points to the family meeting place.",
    })
}

pub(super) fn model(style: Architecture) -> Mesh {
    let v = Vec3::new;
    let mut m = Batch::enamel();
    m.block(up(0.075), v(1., 0.15, 1.), 0., STONE);
    m.block(up(0.36), v(0.77, 0.45, 0.62), 0., NAVY);
    m.block(up(0.60), v(0.96, 0.07, 0.77), 0., OAK);
    m.block(up(0.65), v(0.87, 0.04, 0.71), 0., IVORY);
    match style {
        Civic => {
            m.block(v(-0.21, 0.81, -0.08), v(0.38, 0.28, 0.38), 0., RED);
            m.block(v(-0.21, 0.96, -0.08), v(0.41, 0.05, 0.41), 0., BRASS);
            m.block(v(-0.21, 0.99, -0.08), v(0.28, 0.02, 0.052), 0., NAVY);
            for i in 0..4 {
                let a = i as f32;
                m.block(
                    v(0.18, 0.68 + 0.017 * a, 0.16 - 0.09 * a),
                    v(0.28, 0.018, 0.17),
                    a * 0.24,
                    if i % 2 == 0 { COPPER } else { STONE },
                );
            }
        }
        Garden => {
            for i in 0..3 {
                let p = v(i as f32 * 0.27 - 0.27, 0.67, 0.02);
                m.drum(p, 0.08, 0.115, 0.14, 10, CLAY);
                m.disk(p + up(0.14), 0.099, 0.01, OAK);
                for j in 0..4 {
                    m.beam(
                        p + up(0.15),
                        p + radial(j as f32 * 1.57) * 0.11 + up(0.24 + i as f32 * 0.054),
                        0.065,
                        if j % 2 == 0 { JADE } else { LIME },
                    );
                }
                m.block(p + v(0., 0.22, 0.10), v(0.09, 0.09, 0.02), 0., IVORY);
            }
        }
        Works => {
            m.block(v(0., 0.86, -0.12), v(0.48, 0.39, 0.36), 0., CLAY);
            m.block(v(0., 0.9, 0.07), v(0.35, 0.14, 0.03), 0., NAVY);
            for x in [-0.09, 0.09] {
                m.block(v(x, 1.12, -0.1), v(0.13, 0.15, 0.018), 0., STONE);
                m.block(v(x, 1.15, -0.085), v(0.09, 0.036, 0.018), 0., RED);
            }
        }
        Residential => {
            m.block(up(0.694), v(0.73, 0.04, 0.54), 0.18, COPPER);
            for s in [-1., 1.] {
                let p = v(s * 0.16, 0.72, -s * 0.09);
                m.disk(p, 0.132, 0.02, STONE);
                m.drum(p + up(0.02), 0.078, 0.097, 0.159, 12, IVORY);
                m.disk(p + up(0.181), 0.079, 0.006, OAK);
                m.block(p + v(0.105 * s, 0.1, 0.), v(0.07, 0.06, 0.043), 0., IVORY);
            }
            m.ring(v(-0.16, 0.725, -0.14), 0.047, 0.014, 0.015, BRASS);
            m.block(v(-0.06, 0.733, -0.14), v(0.15, 0.016, 0.026), 0., BRASS);
        }
        Arcade => {
            m.drum(up(0.67), 0.21, 0.28, 0.13, 12, COPPER);
            for i in 0..7 {
                m.drum(
                    up(0.79) + radial(i as f32 * 0.9) * 0.18,
                    0.086,
                    0.062,
                    0.138,
                    8,
                    if i % 2 == 0 { LIGHT } else { CLAY },
                );
            }
            m.disk(up(0.88), 0.102, 0.12, LIME);
            m.block(v(0.32, 0.71, 0.22), v(0.12, 0.02, 0.4), 0.21, STONE);
        }
    }
    m.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{battle_view::BattleSim, playtest::sections};
    #[test]
    fn each_study_has_a_desk_and_a_second_trace_at_the_dispatch_site() {
        let mut details = std::collections::BTreeSet::new();
        for (_, plan) in sections() {
            let mut sim = BattleSim::new(plan.start());
            sim.launch(plan);
            let site = plan.location;
            let Some(b) = sim.battle() else {
                panic!("missing battle")
            };
            assert!(details.insert(inspect(&sim, desk(site)).unwrap()));
            for p in b.objective().markers(b) {
                assert!(inspect(&sim, p).is_some());
            }
        }
        assert_eq!(details.len(), 5);
    }
}
