//! Plays a mission against the Ferrymen until the crate is on the floor, with an agent or
//! with one of them, to check how it looks by eye (ADR 0053):
//!   cargo run -p megacity-tactics --example goods_scene -- <output-dir> floor
//! The other keys are `agent` and `ferryman`.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::WindowResolution;
use megacity_tactics::MapViewPlugin;
use megacity_tactics::battle_view::BattlePlugin;
use megacity_tactics::camera::CameraTarget;
use sim::battle::goods::Place;
use sim::battle::{Battle, Command, Side};
use sim::city::Campaign;
use sim::grid::GridPos;
use sim::path::find_path;
use sim::replay::{self, SimState, apply};

#[derive(Resource)]
struct Out(String);

/// The next step of whoever has the turn. The squad walks to the crate, and takes it if
/// `take` is set.
fn order(state: &SimState, battle: &Battle, take: bool) -> Command {
    let done = Command::EndTurn;
    let Some(me) = battle.active().and_then(|id| battle.unit(id)) else {
        return done;
    };
    let Some(at) = battle.goods().and_then(|g| g.at()) else {
        return done;
    };
    if battle.beside_goods(state.grid(), me.id()) {
        return if take {
            Command::LiftGoods { unit: me.id() }
        } else {
            done
        };
    }
    let path = find_path(state.grid(), me.pos(), at, |p| {
        p != at && !battle.grid_free(p)
    });
    let step = path.and_then(|p| p.steps.first().copied());
    step.filter(|&to| battle.grid_free(to))
        .map_or(done, |to| Command::Move { unit: me.id(), to })
}

fn scene(key: &str) -> SimState {
    let (campaign, _) = Campaign::prototype();
    let plan = campaign
        .districts()
        .iter()
        .find_map(|d| campaign.clone().launch(d.id).ok().filter(|p| p.goods))
        .expect("a case with a crate");
    let mut state = plan.start();
    for _ in 0..400 {
        let battle = state.battle().expect("a battle");
        let holder = match battle.goods().expect("a crate").place() {
            Place::Carried(id) => battle.unit(id).map(|u| u.side()),
            _ => None,
        };
        let ready = match key {
            "agent" => holder == Some(Side::Squad),
            "ferryman" => holder == Some(Side::Enemy),
            _ => true,
        };
        if ready {
            break;
        }
        let active = battle.active().and_then(|id| battle.unit(id));
        let command = if active.is_some_and(|u| u.side() == Side::Enemy) {
            if key == "agent" {
                Command::EndTurn
            } else {
                let plan = sim::enemy_ai::plan_turn(state.grid(), battle);
                plan.first().copied().unwrap_or(Command::EndTurn)
            }
        } else {
            order(&state, battle, key == "agent")
        };
        if apply(&mut state, &replay::Command::Battle(command)).is_err() {
            let _ = apply(&mut state, &replay::Command::Battle(Command::EndTurn));
        }
    }
    state
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| ".".into());
    let key = args.next().unwrap_or_else(|| "floor".into());
    let state = scene(&key);
    let goods = state.battle().and_then(Battle::goods).expect("a crate");
    println!("{key}: {:?}", goods.place());
    let at = goods.at().unwrap_or(GridPos { x: 0, y: 0, z: 0 });
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MapViewPlugin {
            grid: state.grid().clone(),
            focus: (f32::from(at.x), f32::from(at.y)),
        })
        .add_plugins(BattlePlugin {
            state,
            enemy_delay: std::time::Duration::from_secs(600),
        })
        .insert_resource(Out(format!("{out}/{key}")))
        .add_systems(PreUpdate, drive.after(bevy::input::InputSystems))
        .run();
}

fn drive(
    mut frame: Local<u32>,
    mut commands: Commands,
    out: Res<Out>,
    mut camera: ResMut<CameraTarget>,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        60 => shoot(&mut commands, &out.0, "1-play"),
        61 => camera.rig.zoom(-14.),
        90 => shoot(&mut commands, &out.0, "2-near"),
        100 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, out: &str, name: &str) {
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(format!("{out}-{name}.png")));
}
