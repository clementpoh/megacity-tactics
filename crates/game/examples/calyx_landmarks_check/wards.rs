//! Quiet wards on the first day, then a city in trouble, then a day passing over it.
use super::*;
use sim::{
    battle::Outcome,
    city::{Campaign, MissionPlan},
    heat::DistrictId,
    results::{Disclosure, MissionReport, StandingChange},
};

const RESERVOIR: DistrictId = DistrictId(1);
const TERRACE: DistrictId = DistrictId(2);
const MARKET: DistrictId = DistrictId(3);

fn report(plan: &MissionPlan, outcome: Outcome, heat_added: u32) -> MissionReport {
    MissionReport {
        raid: None,
        gear: None,
        captives: vec![],
        assistance: vec![],
        encounters: default(),
        field: None,
        soldiers: plan
            .lineup
            .into_iter()
            .flat_map(|l| l.members())
            .map(|before| sim::soldiers::Service::returned(before, 0, false))
            .collect(),
        outcome: Some(outcome),
        collateral: default(),
        sabotage: Default::default(),
        public_witnesses: 0,
        press_witnesses: 0,
        faction_witnesses: default(),
        evacuated: 0,
        teams: vec![],
        protection: None,
        injury_cost: 0,
        civilians_hurt: 0,
        civilians_dead: 0,
        civilians_taken: 0,
        goods: false,
        chalk: 0,
        secret_spread: 0,
        vatborn_lost: false,
        standing: StandingChange {
            faction: plan.context.district_owner,
            stance: plan.context.stance,
            from_outcome: 0,
            from_deaths: 0,
            from_missing: 0,
            from_collateral: 0,
        },
        scrutiny: plan.heat + heat_added,
        heat_added,
        press_on_site: false,
        scrutiny_band: sim::scrutiny::Band::of(plan.heat + heat_added),
        cover_up_cost: 0,
    }
}

fn file(c: &mut Campaign, ward: DistrictId, outcome: Outcome, heat: u32) {
    let plan = c.launch(ward).expect("an open case");
    c.debrief_with(&report(&plan, outcome, heat), Disclosure::Suppress)
        .expect("the report settles the case");
}

/// Answer the next case in a ward, and win any other that comes up before it.
fn answer(c: &mut Campaign, ward: DistrictId, outcome: Outcome, heat: u32) {
    while c.incident(ward).is_none() {
        let other = c
            .districts()
            .iter()
            .map(|d| d.id)
            .find(|d| c.incident(*d).is_some());
        if let Some(other) = other {
            file(c, other, Outcome::SquadWon, 0);
        } else {
            c.wait().expect("no mission is under way");
        }
    }
    file(c, ward, outcome, heat);
}

/// Market has lost three cases, the press is at Reservoir and Pax has closed Terrace.
pub(super) fn trouble(c: &mut Campaign) {
    for _ in 0..3 {
        answer(c, MARKET, Outcome::EnemyWon, 0);
    }
    answer(c, RESERVOIR, Outcome::SquadWon, 15);
    answer(c, TERRACE, Outcome::SquadWon, 20);
    for d in c.districts() {
        println!(
            "{} | heat {} | spread {} | closed {:?} | case {}",
            d.name,
            c.heat(d.id),
            c.conditions(d.id).spread,
            c.closed_for(d.id),
            c.incident(d.id).is_some()
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    pending: Query<(), With<Screenshot>>,
    mut clock: ResMut<bevy::time::TimeUpdateStrategy>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    let Some(n) = frame.checked_sub(45) else {
        return;
    };
    keys.reset_all();
    let step = std::time::Duration::from_millis(100);
    *clock = bevy::time::TimeUpdateStrategy::ManualDuration(step);
    match n {
        0 => capture(&mut commands, &camera, &out, n),
        1 => {
            trouble(&mut city.campaign);
            city.news.clear();
        }
        20 => capture(&mut commands, &camera, &out, n),
        21 => keys.press(KeyCode::Space),
        // Ten pictures a second of the passing day.
        24..108 => capture(&mut commands, &camera, &out, n),
        108.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
