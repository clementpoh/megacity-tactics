//! District heat (ADR 0012): a mission's scrutiny adds to its district, decays on the
//! city clock, starts the next mission there hotter, and past its lines sets off an
//! exposé and then an inquiry.

use proptest::prelude::*;
use sim::heat::{
    DECAY_PER_DAY, DistrictHeat, DistrictId, EXPOSE_AT, Fallout, HOURS_PER_DAY, INQUIRY_AT,
};
use sim::prototype_map::prototype_state_with_heat;
use sim::replay::{Command, replay};
use sim::results::{MissionContext, Stance, mission_report};
use sim::scrutiny::{Band, PRESS_ARRIVES};

const NORTH: DistrictId = DistrictId(1);
const SOUTH: DistrictId = DistrictId(2);

fn mission() -> MissionContext {
    MissionContext {
        district_owner: sim::prototype_map::DISTRICT_OWNER,
        stance: Stance::Uninvited,
    }
}

#[test]
fn a_mission_adds_its_scrutiny_to_its_district_only() {
    let mut h = DistrictHeat::new();
    assert_eq!(h.record_mission(NORTH, 7), vec![]);
    assert_eq!(h.heat(NORTH), 7);
    assert_eq!(h.heat(SOUTH), 0);
    assert_eq!(h.hot().collect::<Vec<_>>(), vec![(NORTH, 7)]);
}

#[test]
fn heat_decays_one_a_day_and_stops_at_zero() {
    let mut h = DistrictHeat::new();
    h.record_mission(NORTH, 3);
    h.advance(HOURS_PER_DAY - 1);
    assert_eq!(h.heat(NORTH), 3, "no decay before the day is out");
    h.advance(1);
    assert_eq!(h.heat(NORTH), 3 - DECAY_PER_DAY);
    // Hours add up across calls: two half days are one day.
    h.advance(HOURS_PER_DAY / 2);
    h.advance(HOURS_PER_DAY / 2);
    assert_eq!(h.heat(NORTH), 3 - 2 * DECAY_PER_DAY);
    h.advance(30 * HOURS_PER_DAY);
    assert_eq!(h.heat(NORTH), 0);
    assert_eq!(h.hot().count(), 0);
}

#[test]
fn an_expose_then_an_inquiry_each_fire_once_per_climb() {
    let mut h = DistrictHeat::new();
    assert_eq!(h.record_mission(NORTH, EXPOSE_AT - 1), vec![]);
    assert_eq!(h.record_mission(NORTH, 1), vec![Fallout::Expose]);
    assert_eq!(h.record_mission(NORTH, 1), vec![], "already ran the exposé");
    assert_eq!(
        h.record_mission(NORTH, INQUIRY_AT - EXPOSE_AT),
        vec![Fallout::Inquiry]
    );
    // Cool below the exposé's line, and both lines re-arm.
    h.advance(u64::from(INQUIRY_AT) * HOURS_PER_DAY);
    assert!(h.heat(NORTH) < EXPOSE_AT);
    assert_eq!(h.record_mission(NORTH, 1), vec![]);
    // One very loud mission climbs past both lines at once.
    assert_eq!(
        h.record_mission(NORTH, INQUIRY_AT),
        vec![Fallout::Expose, Fallout::Inquiry]
    );
}

#[test]
fn cooling_below_the_inquiry_line_rearms_only_the_inquiry() {
    let mut h = DistrictHeat::new();
    assert_eq!(
        h.record_mission(NORTH, INQUIRY_AT),
        vec![Fallout::Expose, Fallout::Inquiry]
    );
    h.advance(HOURS_PER_DAY);
    assert_eq!(h.heat(NORTH), INQUIRY_AT - 1);
    assert_eq!(h.record_mission(NORTH, 1), vec![Fallout::Inquiry]);
}

/// The whole loop without a city layer: a loud mission's heat, carried into the next
/// mission in the same district, starts it with the press and a higher band.
#[test]
fn a_hot_district_starts_the_next_mission_with_press_and_costlier_cover_ups() {
    let first = replay(
        prototype_state_with_heat(0),
        &[
            Command::Damage {
                at: sim::prototype_map::WATER_MAIN_AT,
                amount: 99,
            },
            Command::Damage {
                at: sim::prototype_map::CONDUIT_AT,
                amount: 99,
            },
        ],
    );
    let report = mission_report(&first, mission());
    assert_eq!(report.heat_added, 4);
    assert!(
        !report.press_on_site,
        "two bursts stay under the press clock"
    );
    // Two such missions in the district in a row.
    let mut city = DistrictHeat::new();
    city.record_mission(NORTH, report.heat_added);
    city.record_mission(NORTH, report.heat_added);
    // A day later the district has cooled by one, still past the press clock.
    city.advance(HOURS_PER_DAY);
    let heat = city.heat(NORTH);
    assert!(heat >= PRESS_ARRIVES);
    let second = prototype_state_with_heat(heat);
    let opening = mission_report(&second, mission());
    assert!(opening.press_on_site);
    assert_eq!(opening.scrutiny, heat);
    assert_eq!(opening.heat_added, 0, "the start's heat is not added again");
    assert_eq!(opening.scrutiny_band, Band::High);
}

proptest! {
    /// Recording never cools a district, the clock never heats one, and the same
    /// fallout never fires twice without the heat dropping below its line in between.
    #[test]
    fn heat_only_moves_the_right_way(
        events in prop::collection::vec((any::<bool>(), 0u32..10, 0u64..100), 0..60)
    ) {
        let mut h = DistrictHeat::new();
        let mut armed = [true, true];
        for (mission, added, hours) in events {
            let before = h.heat(NORTH);
            if mission {
                let fired = h.record_mission(NORTH, added);
                prop_assert!(h.heat(NORTH) >= before);
                for f in fired {
                    let i = f as usize;
                    prop_assert!(armed[i], "{:?} fired twice in one climb", f);
                    armed[i] = false;
                }
            } else {
                h.advance(hours);
                prop_assert!(h.heat(NORTH) <= before);
            }
            let now = h.heat(NORTH);
            if now < EXPOSE_AT { armed[0] = true; }
            if now < INQUIRY_AT { armed[1] = true; }
        }
    }
}
