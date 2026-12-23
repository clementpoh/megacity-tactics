//! Exercise the live ledger, the work order and a connected campaign's empty bunk.
use super::*;
use sim::{city::Campaign, headquarters::Room};

fn after_orchard() -> CityLayer {
    let mut campaign = Campaign::opening(sim::city::PROTOTYPE_SEED);
    let plan = campaign.mission().unwrap();
    let mut state = campaign.start_operation(plan);
    let withdraw = sim::battle::Command::Abandon {
        unit: sim::turn::UnitId(1),
    };
    sim::replay::apply(&mut state, &sim::replay::Command::Battle(withdraw)).unwrap();
    let news = campaign
        .debrief(&sim::results::mission_report(&state, plan.context))
        .unwrap();
    CityLayer::new(campaign, news)
}

pub(super) fn run(
    mut frame: Local<usize>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut city: ResMut<CityLayer>,
    mut commands: Commands,
    camera: Single<&RenderTarget, With<Camera3d>>,
    out: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    keys.reset_all();
    let Some(n) = frame.checked_sub(38) else {
        return;
    };
    match n {
        0 => keys.press(KeyCode::KeyB),
        8 | 21 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 => {
            capture(&mut commands, &camera, &out, n)
        }
        12 => city.campaign.restore(Room::Workshop).unwrap(),
        25 => keys.press(KeyCode::ArrowRight),
        33 => {
            keys.press(KeyCode::ArrowLeft);
            city.news = city.campaign.wait().unwrap();
            for room in [Room::Quarters, Room::Laboratory, Room::Containment] {
                while city.campaign.funding() < room.price() {
                    let before = city.campaign.funding();
                    city.news = city.campaign.wait().unwrap();
                    assert!(city.campaign.funding() > before, "tour needs grant income");
                }
                city.campaign.restore(room).unwrap();
                city.news = city.campaign.wait().unwrap();
            }
        }
        44 => keys.press(KeyCode::Enter),
        54 | 64 | 74 | 84 | 94 | 104 => keys.press(KeyCode::ArrowRight),
        113 => {
            *city = after_orchard();
            city.campaign.restore(Room::Quarters).unwrap();
            city.news = city.campaign.wait().unwrap();
        }
        114 | 116 | 118 => keys.press(KeyCode::ArrowLeft),
        132 => {
            exit.write(AppExit::Success);
        }
        _ => (),
    }
}
