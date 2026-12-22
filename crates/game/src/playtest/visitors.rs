//! A staged cast for the Seedling Walk capture. Only installed by the example.
//! No campaign civilian or hidden identity is used to select the cast.
use bevy::prelude::*;
use sim::{battle::UnitKind, grid::GridPos, turn::UnitId};

use crate::{
    battle_view::{BattleSim, UnitMarker},
    models::{
        actors::{Accent, Actor, ActorLook},
        fall::UnitFall,
        motion::{CombatPlayback, WalkMotion},
        people, scene,
        window::{self, WindowBody, WindowReveal},
    },
};

#[derive(Resource, Default)]
pub struct Visitors {
    pub ready: bool,
    pub reveal: bool,
}

impl Visitors {
    pub fn stage(app: &mut App) {
        app.init_resource::<Self>()
            .init_resource::<CombatPlayback>()
            .add_observer(window::bind_window_reveal)
            // Without the battle plugin nothing else puts the spare hair away.
            .add_observer(people::bind)
            .add_systems(Startup, cast)
            .add_systems(
                Update,
                (
                    check_cast,
                    window::play_window_reveals.run_if(|cast: Res<Visitors>| cast.reveal),
                    window::pose_windows,
                )
                    .chain(),
            );
    }
}

#[derive(Component)]
struct Visitor(f32);

fn cast(mut commands: Commands, server: Res<AssetServer>, sim: Res<BattleSim>) {
    let pos = GridPos { x: 12, y: 12, z: 0 };
    let centre = sim.storey().centre(pos);
    commands.spawn((
        WorldAssetRoot(scene(&server, Actor::Window.name())),
        ActorLook(Actor::Window, Accent::Normal),
        UnitMarker(UnitId(u16::MAX), pos),
        WalkMotion::at(pos, 0, sim.storey()),
        UnitFall::new(UnitKind::Window, false),
        WindowReveal::default(),
        Transform::from_translation(centre)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));
    for (actor, side, depth) in [(Actor::Staff, -1., 0.46), (Actor::Public, 1., 0.72)] {
        commands.spawn((
            WorldAssetRoot(scene(&server, actor.name())),
            Visitor(side),
            Transform::from_translation(centre + Vec3::new(side * 0.67, 0., depth)),
        ));
    }
}

fn check_cast(
    mut cast: ResMut<Visitors>,
    window: Query<(), With<WindowBody>>,
    mut visitors: Query<(&Visitor, &mut Transform), With<Children>>,
    time: Res<Time>,
    mut elapsed: Local<f32>,
) {
    cast.ready = !window.is_empty() && visitors.iter().len() == 2;
    if cast.reveal {
        *elapsed += time.delta_secs();
    }
    for (Visitor(side), mut transform) in &mut visitors {
        // The two visitors turn towards the sound a fraction apart.
        let turn = ((*elapsed - 0.34 - side * 0.045) / 0.36).clamp(0., 1.);
        let glance = 0.075 * (time.elapsed_secs() * 1.8 + side).sin();
        transform.rotation = Quat::from_rotation_y(
            std::f32::consts::PI + side * (0.28 + 0.57 * turn * turn * (3. - 2. * turn)) + glance,
        );
    }
}
