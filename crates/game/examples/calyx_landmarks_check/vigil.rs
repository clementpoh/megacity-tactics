//! Exercise the live ledger, the work order and a connected campaign's empty bunk.
#[path = "../support/office.rs"]
mod office;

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

#[derive(Resource)]
pub(super) struct Reel;

#[allow(clippy::too_many_arguments)]
pub(super) fn run(
    reel: Option<Res<Reel>>,
    pending: Query<(), With<Screenshot>>,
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
    // Hold on each room after the ordinary restoration sequence. Use the
    // live tour controls so the framing and visibility match the game.
    if reel.is_some() && n >= 55 {
        match n {
            60..150 => capture(&mut commands, &camera, &out, n - 60),
            150 | 152 | 154 | 156 | 158 | 252 | 254 | 256 => keys.press(KeyCode::ArrowRight),
            162..252 => capture(&mut commands, &camera, &out, n - 72),
            260..350 => capture(&mut commands, &camera, &out, n - 80),
            350.. if pending.is_empty() => {
                exit.write(AppExit::Success);
            }
            _ => {}
        }
        return;
    }
    match n {
        0 => keys.press(KeyCode::KeyB),
        8 | 15 | 21 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 | 140 | 160
            if reel.is_none() =>
        {
            capture(&mut commands, &camera, &out, n)
        }
        10 => keys.press(KeyCode::Enter),
        17 => keys.press(KeyCode::Escape),
        19 => city.campaign.restore(Room::Workshop).unwrap(),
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
        54 | 64 | 74 | 84 | 94 | 104 | 114 | 124 | 134 => keys.press(KeyCode::ArrowRight),
        143 => {
            *city = after_orchard();
            city.campaign.restore(Room::Quarters).unwrap();
            city.news = city.campaign.wait().unwrap();
        }
        144 | 146 | 148 | 150 | 152 => keys.press(KeyCode::ArrowLeft),
        161.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => (),
    }
}

// Wait for grant income until an order is affordable, then start it.
fn afford(city: &mut CityLayer, price: i32) {
    while city.campaign.funding() < price {
        let before = city.campaign.funding();
        city.news = city.campaign.wait().unwrap();
        assert!(city.campaign.funding() > before, "dig needs grant income");
    }
}
fn finish(city: &mut CityLayer) {
    while city.campaign.headquarters().busy() {
        city.news = city.campaign.wait().unwrap();
    }
}

/// Tour the dig down to the archive door, then inspect the house after a raid
/// and watch Containment reopen.
#[allow(clippy::too_many_arguments)]
pub(super) fn dig(
    pending: Query<(), With<Screenshot>>,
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
    let city = &mut *city;
    match n {
        0 => keys.press(KeyCode::KeyB),
        1 => {
            for room in Room::ALL {
                if city
                    .campaign
                    .headquarters()
                    .status(room, city.campaign.day())
                    == sim::headquarters::RoomStatus::Available
                {
                    afford(city, room.price());
                    city.campaign.restore(room).unwrap();
                    finish(city);
                }
            }
        }
        30 | 70 | 110 | 118 | 150 | 165 | 200 | 220 | 230 | 240 | 250 | 260 | 270 | 280 | 290
        | 310 | 330 | 340 | 350 | 360 | 370 | 380 => capture(&mut commands, &camera, &out, n),
        40 => {
            afford(city, sim::headquarters::Order::Dig(1).price());
            city.campaign.dig().unwrap();
        }
        80 => {
            finish(city);
            for room in [Room::Containment, Room::Laboratory] {
                afford(city, room.price());
                city.campaign.build(1, room).unwrap();
                finish(city);
            }
            afford(city, Room::Workshop.price());
            city.campaign.build(1, Room::Workshop).unwrap();
        }
        112 => keys.press(KeyCode::Enter),
        114 => keys.press(KeyCode::ArrowLeft),
        119 => keys.press(KeyCode::Escape),
        120 => {
            finish(city);
            for depth in 2..=4 {
                afford(city, sim::headquarters::Order::Dig(depth).price());
                city.campaign.dig().unwrap();
                finish(city);
            }
            afford(city, Room::Quarters.price());
            city.campaign.build(3, Room::Quarters).unwrap();
            finish(city);
        }
        160 => keys.press(KeyCode::Enter),
        170 | 180 | 190 => keys.press(KeyCode::ArrowRight),
        // Walk back through the house and wrap to the deepest stop.
        202 | 204 | 206 | 208 | 224 | 234 | 244 | 254 | 264 | 274 | 284 => {
            keys.press(KeyCode::ArrowLeft)
        }
        294 => keys.press(KeyCode::Escape),
        300 => {
            let (campaign, news) = office::raided(2, Room::ALL.to_vec());
            *city = CityLayer::new(campaign, news);
        }
        // Show all four wrecked rooms, then repair Containment under the same camera.
        304 => keys.press(KeyCode::Enter),
        312 | 314 | 316 | 318 | 332 | 334 | 344 | 354 | 356 => keys.press(KeyCode::ArrowRight),
        362 => {
            let price = city
                .campaign
                .headquarters()
                .price(sim::headquarters::Order::Restore(Room::Containment));
            afford(city, price);
            city.campaign.restore(Room::Containment).unwrap();
        }
        372 => finish(city),
        381.. if pending.is_empty() => {
            exit.write(AppExit::Success);
        }
        _ => (),
    }
}
