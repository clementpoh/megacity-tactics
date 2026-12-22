//! A trace of ordinary work at the entrance and a second detail at the
//! dispatch marker. These are presentation only, attached to existing cells.
use super::*;
use Architecture::*;
use sim::{
    grid::{GridPos, PartKind},
    objectives::Task,
};

pub(crate) fn desk(site: Location) -> GridPos {
    site.reception()
}

pub(crate) fn call(site: Location) -> &'static str {
    scene(site.area()).0
}
pub(crate) fn detail(site: Location) -> &'static str {
    scene(site.area()).1
}

// Keep each dispatch with its physical clue and the object the player inspects.
// None retains the purpose-built desk for that architectural family.
fn scene(area: Area) -> (&'static str, &'static str, Option<Piece>) {
    use Area::*;
    match area {
        Assembly => (
            "The roll call stopped halfway through the visitors’ gallery.",
            "Ballot desk · Two visitor passes bear the same thumbprint.",
            None,
        ),
        Concourse => (
            "The ticket bell keeps calling the same visitor.",
            "Ticket desk · Every slip since noon carries the number 38.",
            Some(Files),
        ),
        Archives => (
            "A clerk found her own retirement file in the founding rolls.",
            "Returns · The clerk signed this file eighty years before her birth.",
            Some(Ledger),
        ),
        Observatory => (
            "The noon instrument has started showing stars.",
            "Sky model · One brass moon is still warm from the caster.",
            Some(Orrery),
        ),
        Control => (
            "The day crew can hear a second handover on the line.",
            "Duty meter · A second needle has been drawn on the glass in pencil.",
            Some(Dial),
        ),
        Substation => (
            "The fitters sent back a full drum of cable.",
            "Reel · Both ends still carry the factory seal.",
            Some(Cable),
        ),
        Banking => (
            "The tellers have closed every counter but one.",
            "Bond desk · Someone has paid the whole queue’s debts in their own names.",
            Some(Bonds),
        ),
        Offices => (
            "A typist keeps getting copies of letters she hasn’t sent.",
            "Out tray · Tomorrow’s post has a ring from this morning’s cup.",
            Some(Files),
        ),
        Vault => (
            "The custody book lists a deposit from an empty box.",
            "Sealed packets · A child’s milk tooth rattles in each one.",
            Some(Bonds),
        ),
        Reservoir => (
            "The night reading is one household short.",
            "Gauge · A family name has been scratched into the dial at zero.",
            Some(Dial),
        ),
        Treatment => (
            "The sample courier left her bicycle in the lift.",
            "Sample rack · All four bottles have the same street address.",
            Some(LaboratoryBench),
        ),
        Aqueduct => (
            "The survey crew left their lunch on the parapet.",
            "Lunch tray · The bread is dry. The tea tastes of salt.",
            Some(Tea),
        ),
        Glasshouse => (
            "The school tour left before collecting its seedlings.",
            "Class tray · A child has given each seedling a name. One is yours.",
            None,
        ),
        Laboratory => (
            "The porter found a second set of slides in the lift.",
            "Slide bench · Each label names the person looking through the lens.",
            Some(LaboratoryBench),
        ),
        Beds => (
            "The pickers are being paid for a harvest still on the vine.",
            "Seed tray · Every envelope has been sewn shut with a single root.",
            Some(Planter),
        ),
        Security => (
            "The reception camera signed in a visitor without a face.",
            "Reception monitor · The reflection in the glass has a visitor badge.",
            Some(Console),
        ),
        Detention => (
            "The kitchen is one tray short again.",
            "Meal cart · A spoon has been polished into a tiny mirror.",
            Some(Tea),
        ),
        Studio => (
            "The presenter keeps hearing applause from an empty gallery.",
            "Studio camera · A paper face is taped over the viewfinder.",
            Some(StudioCamera),
        ),
        Transmission => (
            "The relay picked up yesterday’s closing music.",
            "Signal rack · The warm channel has no cable.",
            Some(Relay),
        ),
        Nave => (
            "The singers stopped. The last note is still here.",
            "Votive stand · A wick has burned down into the marble.",
            Some(Candles),
        ),
        Access => (
            "A chalk circle appeared on the inside of the Canopy.",
            "Sky chart · Someone has added a floor above the sky.",
            Some(Orrery),
        ),
        Halls => (
            "The line is stamping blanks during the tea break.",
            "Press · A wedding date is set into the die.",
            Some(Press),
        ),
        Tunnels => (
            "The night shift clocked out twice.",
            "Time clock · Both cards are warm. The second shift ends tomorrow.",
            None,
        ),
        Excavation => (
            "The crew unearthed a crate with this morning’s seal.",
            "Freight label · The delivery address is another hundred floors down.",
            Some(Pallet),
        ),
        Plaza => (
            "The fountain crowd left their tables all at once.",
            "Café table · Every cup has a neat crescent of lipstick on the inside.",
            Some(Tea),
        ),
        Market => (
            "The scales are still printing receipts.",
            "Fruit scale · The last three slips give the weight of an empty street.",
            None,
        ),
        Residence => (
            "The breakfast service keeps sending trays to a vacant flat.",
            "Breakfast tray · Two cups, one key. The tea is still hot.",
            None,
        ),
        Factory => (
            "The line has been packing the same parcel since dawn.",
            "Roller table · The parcel is addressed to the worker who packed it.",
            Some(Rollers),
        ),
        Hospital => (
            "The pharmacy is filling prescriptions for a ward that closed years ago.",
            "Dispensary · A patient has signed for every bottle in the same unsteady hand.",
            Some(Dispensary),
        ),
        Shop => (
            "A dressmaker called about a customer who never came out.",
            "Swatches · The tailor has pinned a return ticket to a bolt of cloth.",
            Some(Cloth),
        ),
    }
}
pub(super) fn desk_model(area: Area) -> Option<Piece> {
    scene(area).2
}

pub(crate) fn inspect(sim: &crate::battle_view::BattleSim, cell: GridPos) -> Option<&'static str> {
    let part = sim.state().grid().get(cell)?;
    if sim.is_orchard() && part.kind != PartKind::Rubble {
        if cell.x == sim::orchard::LIFT.x
            && cell.y == sim::orchard::LIFT.y
            && sim.state().grid().fixture(cell).is_none()
        {
            return Some("Inspection lift offline · Use the stairs at either end of the arcade.");
        }
        if cell == sim::orchard::RADIO
            && sim
                .battle()
                .and_then(|b| b.objective().search())
                .is_some_and(|s| !s.radio)
        {
            return Some("Duty radio · Move beside the desk to log the transmission.");
        }
        return super::orchard::inspect(cell);
    }
    let site = sim.location()?;
    if cell == desk(site) && part.kind == PartKind::Prop {
        let start = sim.start().battle()?;
        if start.objective().task() == Task::Evacuation
            && start.team().is_some_and(|t| t.faction == sim::sites::PAX)
            && start
                .protection()
                .is_some_and(|cover| cover.occupant.is_some())
        {
            return Some("Pax register · A single name is underlined on the evacuation list.");
        }
        return Some(detail(site));
    }
    if part.kind == PartKind::Rubble {
        return None;
    }
    if part.kind == PartKind::Prop
        && (cell.x + cell.y * 3).is_multiple_of(7)
        && work::prop(site, cell, sim.state().grid()) == Some(Ward)
    {
        return Some("Ward bed · The occupancy lamp is red. The sheet has no crease.");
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

// The baggage left on the apron belongs to this dispatch. Keep it outside
// the grid so it cannot mask a route, a marker or an unexplored room.
pub(super) fn incident(m: &mut Batch, site: Location, task: Task) {
    let v = Vec3::new;
    let p = v(f32::from(site.entrance()) - 10.24, 0.12, -14.19);
    match task {
        Task::Evacuation | Task::Rescue => {
            let medical = task == Task::Rescue;
            for i in 0..if medical { 1 } else { 2 } {
                let a = p + v(i as f32 * 0.44 - 0.18, 0., 0.);
                m.block(
                    a + up(0.23),
                    v(0.39, 0.47, 0.58),
                    0.,
                    if medical {
                        IVORY
                    } else if i == 0 {
                        OAK
                    } else {
                        COPPER
                    },
                );
                m.block(a + up(0.5), v(0.08, 0.077, 0.24), 0., NAVY);
                if medical {
                    for size in [v(0.25, 0.068, 0.02), v(0.068, 0.25, 0.02)] {
                        m.block(a + v(0., 0.23, 0.296), size, 0., work::PLUM);
                    }
                } else {
                    for z in [-0.17, 0.17] {
                        m.block(a + v(0., 0.23, z), v(0.401, 0.49, 0.055), 0., BRASS);
                    }
                }
            }
        }
        Task::Investigation | Task::Infiltration => {
            let slips = task == Task::Investigation;
            for i in 0..3 {
                let a = p + v(i as f32 * 0.27 - 0.3, i as f32 * 0.023, 0.);
                let angle = i as f32 * 0.39;
                m.block(
                    a,
                    v(0.36, 0.022, 0.51),
                    angle,
                    if slips { STONE } else { NAVY },
                );
                m.block(
                    a + up(0.019),
                    v(0.26, 0.02, if slips { 0.039 } else { 0.16 }),
                    angle,
                    if slips { RED } else { BRASS },
                );
            }
        }
        Task::Containment => {
            for s in [-1., 1.] {
                m.disk(p + Vec3::X * 0.41 * s, 0.131, 0.44, NAVY);
                m.disk(p + Vec3::X * 0.41 * s + up(0.44), 0.135, 0.12, LIGHT);
            }
            m.block(p + up(0.34), v(0.86, 0.12, 0.042), 0., SUN);
        }
        Task::Combat => {
            // Overturned stool with the legs pointing towards the lift.
            m.block(p + v(0., 0.265, 0.18), v(0.54, 0.54, 0.096), 0., OAK);
            for x in [-0.2, 0.2] {
                for h in [0.06, 0.46] {
                    m.block(p + v(x, h, -0.06), v(0.052, 0.052, 0.42), 0., BRASS);
                }
            }
        }
    }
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
        assert_eq!(details.len(), sections().count());
    }
}
