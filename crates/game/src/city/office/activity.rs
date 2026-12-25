//! Small looping movements in the cutaway. All poses are local to their room.
use super::*;

#[derive(Component, Clone, Copy)]
pub(in crate::city) enum Movement {
    Tea(f32),
    Steam(f32),
    Bubble { side: f32, stream: f32, phase: f32 },
    Needle(i32),
}

pub(super) fn install(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    enamel: Handle<StandardMaterial>,
    mist: Handle<StandardMaterial>,
    fittings: &[(Space, Entity)],
) {
    let mut spawn = |parent, action, mesh: Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((
            ChildOf(parent),
            action,
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
        ));
    };
    // A curling ribbon thins at both ends as it rises.
    let mut m = Batch::enamel();
    let edge = |i: usize, s: f32| {
        let u = i as f32 / 16.;
        v(
            0.036 * (u * TAU).sin() + s * 0.022 * (u * TAU * 0.5).sin(),
            u * 0.28,
            0.,
        )
    };
    for i in 0..16 {
        m.quad(
            [edge(i, -1.), edge(i, 1.), edge(i + 1, 1.), edge(i + 1, -1.)],
            IVORY.tint(0x929190),
        );
    }
    let wisp = meshes.add(m.mesh());

    let mut m = Batch::enamel();
    m.beam(v(0., -0.021, 0.), up(0.103), 0.019, GOLD);
    round(&mut m, Vec3::Z * 0.013, 0.023, RED);
    let needle = meshes.add(m.mesh());
    // The glass is opaque. Trace the front arc so the highlights
    // follow the glass without dragging its reflections upwards.
    let mut m = Batch::enamel();
    round(&mut m, Vec3::ZERO, 0.021, IVORY.tint(0xc2ffff));
    round(&mut m, v(-0.009, 0.009, 0.003), 0.009, IVORY.tint(0xffffff));
    let bubble = meshes.add(m.mesh());

    for &(space, parent) in fittings {
        match space {
            Space::Dispatch => {
                for i in 0..2 {
                    spawn(parent, Movement::Tea(i as f32 / 2.), wisp.clone(), &mist);
                }
            }
            Space::Project(Room::Workshop) => {
                for i in 0..3 {
                    spawn(parent, Movement::Steam(i as f32 / 3.), wisp.clone(), &mist);
                }
            }
            Space::Project(Room::Containment) => {
                for i in -1..=1 {
                    spawn(parent, Movement::Needle(i), needle.clone(), &enamel);
                }
                for side in [-1., 1.] {
                    for stream in [-0.34, 0.04, 0.28] {
                        for phase in [0., 0.16, 0.53, 0.79] {
                            spawn(
                                parent,
                                Movement::Bubble {
                                    side,
                                    stream,
                                    phase,
                                },
                                bubble.clone(),
                                &mist,
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

impl Movement {
    fn pose(self, t: f32) -> Transform {
        match self {
            Self::Needle(j) => {
                let i = j as f32;
                let angle = 0.63 * i
                    + 0.32 * (t * (1.79 + i * 0.37) + i * 2.).sin()
                    + 0.06 * (t * 6.2).cos();
                Transform::from_translation(rooms::meter(j) + Vec3::Z * 0.048)
                    .with_rotation(Quat::from_rotation_z(angle))
            }
            Self::Steam(offset) | Self::Tea(offset) => {
                let (source, size) = match self {
                    Self::Tea(_) => (rooms::TEA + up(0.007), 0.58),
                    _ => (details::SPOUT, 1.),
                };
                let u = (t * 0.58 + offset).fract();
                let swell = (TAU * 0.5 * u).sin().max(0.001);
                let drift = v(
                    -0.063 * u + u * 0.082 * (t * 2.8 + offset * TAU).sin(),
                    u * 0.526,
                    0.,
                );
                Transform::from_translation(source + size * drift)
                    .with_scale(size * v(swell, 0.46 + u, 1.))
            }
            Self::Bubble {
                side,
                stream,
                phase,
            } => {
                let u = (t * (0.36 + stream * 0.19 + phase * 0.09) + phase + stream + side * 0.17)
                    .rem_euclid(1.);
                let x = stream + 0.051 * (t * 3.1 + phase * 24. + side).sin();
                let z = (0.674 * 0.674 - x * x).sqrt();
                let size = (u * (1. - u) * 16.).clamp(0.001, 1.) * (0.7 + phase);
                Transform::from_xyz(rooms::TANK_X * side + x, 0.666 + 1.41 * u, 0.13 + z)
                    .with_rotation(Quat::from_rotation_y(x.atan2(z)))
                    .with_scale(Vec3::splat(size))
            }
        }
    }
}

pub(in crate::city) fn animate(
    time: Res<Time>,
    selection: Res<Selection>,
    groups: Query<&Visibility>,
    mut moving: Query<(&Movement, &ChildOf, &mut Transform)>,
) {
    if selection.screen != Screen::Office {
        return;
    }
    let t = time.elapsed_secs();
    for (&action, parent, mut transform) in &mut moving {
        if !matches!(groups.get(parent.parent()), Ok(Visibility::Hidden)) {
            *transform = action.pose(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_parts_belong_to_dispatch_or_to_their_restored_fittings() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let mut meshes = Assets::<Mesh>::default();
        build(
            &mut world.commands(),
            root,
            &mut meshes,
            |_| Handle::default(),
            Handle::default(),
        );
        world.flush();
        let mut seen = [[false; 4]; 2];
        for (&motion, parent) in world.query::<(&Movement, &ChildOf)>().iter(&world) {
            let room = world.entity(parent.parent());
            let layer = room.get::<Layer>();
            let index = match motion {
                Movement::Tea(_) => {
                    assert!(layer.is_none());
                    assert_eq!(room.get::<Transform>().unwrap().translation, bay(0));
                    0
                }
                Movement::Steam(_) => {
                    assert!(matches!(
                        layer,
                        Some(Layer::Open(Room::Workshop) | Layer::Bay(_, _, Some(Room::Workshop)))
                    ));
                    1
                }
                Movement::Bubble { .. } | Movement::Needle(_) => {
                    assert!(matches!(
                        layer,
                        Some(
                            Layer::Open(Room::Containment)
                                | Layer::Bay(_, _, Some(Room::Containment))
                        )
                    ));
                    if matches!(motion, Movement::Needle(_)) {
                        2
                    } else {
                        3
                    }
                }
            };
            assert_ne!(motion.pose(0.), motion.pose(0.45));
            let underground = matches!(layer, Some(Layer::Bay(..)));
            seen[usize::from(underground)][index] = true;
        }
        assert_eq!(seen, [[true; 4], [false, true, true, true]]);
    }
}
