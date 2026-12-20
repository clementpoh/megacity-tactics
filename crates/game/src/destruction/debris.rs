//! Reuse the exported cloth and shared meshes for small flying pieces.
//! Flight and bounce are sampled by age so they survive a slow frame.
use std::f32::consts::{FRAC_PI_2, PI};

use super::collapse::Section;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::{Change, Impact, Sight};
use crate::visual::Debris;

#[derive(Resource)]
pub(crate) struct Palette {
    pub(super) bar: Handle<Mesh>,
    pub(super) dark: Handle<StandardMaterial>,
    pub(super) chalk: Handle<StandardMaterial>,
    splinter: Handle<Mesh>,
    grain: Handle<Mesh>,
    glass: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    timber: Handle<StandardMaterial>,
    fruit: [Handle<StandardMaterial>; 3],
    haze: [Handle<StandardMaterial>; 12],
}

pub(crate) fn materials(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paint: ResMut<Assets<StandardMaterial>>,
) {
    let triangle = Triangle2d::new(
        Vec2::new(-0.49, -0.34),
        Vec2::new(0.51, -0.17),
        Vec2::new(-0.09, 0.51),
    );
    commands.insert_resource(Palette {
        bar: meshes.add(Cuboid::new(1., 1., 1.)),
        splinter: meshes.add(Extrusion::new(triangle, 1.)),
        grain: meshes.add(Sphere::new(0.5).mesh().uv(10, 7)),
        dark: paint.add(Color::srgb(0.16, 0.13, 0.105)),
        chalk: paint.add(Color::srgb(0.96, 0.91, 0.78)),
        glass: paint.add(StandardMaterial {
            base_color: Color::srgba(0.54, 0.92, 0.98, 0.77),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.12,
            metallic: 0.32,
            ..default()
        }),
        metal: paint.add(StandardMaterial {
            base_color: Color::srgb(0.39, 0.58, 0.64),
            metallic: 0.78,
            perceptual_roughness: 0.29,
            ..default()
        }),
        stone: paint.add(Color::srgb(0.62, 0.60, 0.54)),
        timber: paint.add(Color::srgb(0.55, 0.31, 0.16)),
        fruit: [
            Color::srgb(1., 0.51, 0.05),
            Color::srgb(0.54, 0.76, 0.13),
            Color::srgb(0.91, 0.19, 0.1),
        ]
        .map(|c| paint.add(c)),
        haze: std::array::from_fn(|i| {
            paint.add(StandardMaterial {
                base_color: Color::srgba(0.86, 0.79, 0.67, 0.029 * i as f32),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })
        }),
    });
}

#[derive(Component)]
pub(crate) enum Piece {
    Panel {
        section: Section,
        rest: Transform,
    },
    Fragment {
        from: Vec3,
        to: Vec3,
        size: Vec3,
        lift: f32,
        spin: f32,
        keep: bool,
    },
    Puff {
        offset: Vec3,
        size: f32,
        delay: f32,
    },
}

pub(super) fn scatter(commands: &mut Commands, root: Entity, p: &Palette, change: Change) {
    let broken = change.remaining == 0.;
    let surface = change.original.surface();
    let glass = surface.debris == Debris::Glass;
    let pane = change.original.pane_depth();
    let stall = surface.debris == Debris::Produce;
    let wood = surface.debris == Debris::Timber || stall;
    let height = if stall && broken {
        0.63
    } else {
        surface.height
    };
    let seed = f32::from(change.pos.x) * 1.71 + f32::from(change.pos.y) * 0.93;
    for panel in change.panels {
        commands.spawn((
            Name::new(if matches!(panel.section, Section::Canvas(_)) {
                "Folding canvas"
            } else {
                "Buckling frame"
            }),
            ChildOf(root),
            panel.mesh,
            panel.material,
            Piece::Panel {
                section: panel.section,
                rest: panel.rest,
            },
        ));
    }
    let count = if !broken {
        6
    } else if glass {
        30
    } else {
        18
    };
    for i in 0..count {
        let angle = seed + i as f32 * 2.399963;
        let dir = Vec3::new(angle.cos(), 0., angle.sin());
        let variation = ((i * 7) % 11) as f32 / 10.;
        let fruit = stall && broken && i < 12;
        let (name, mesh, material, size) = if fruit {
            ("Loose fruit", &p.grain, &p.fruit[i % 3], Vec3::splat(0.091))
        } else if glass {
            (
                "Glass shard",
                &p.splinter,
                &p.glass,
                Vec3::new(0.145, 0.23, 0.012),
            )
        } else if surface.debris == Debris::Metal {
            (
                "Metal offcut",
                &p.bar,
                &p.metal,
                Vec3::new(0.28, 0.125, 0.022),
            )
        } else if wood {
            ("Timber", &p.bar, &p.timber, Vec3::new(0.32, 0.046, 0.048))
        } else {
            (
                "Masonry chip",
                &p.splinter,
                if i % 3 == 0 { &p.chalk } else { &p.stone },
                Vec3::new(0.22, 0.15, 0.105),
            )
        };
        let size = if fruit {
            size
        } else {
            size * (0.46 + 0.71 * variation) * if broken { 1. } else { 0.42 }
        };
        let from = if fruit {
            Vec3::new(
                (i % 3) as f32 * 0.25 - 0.29 + (i / 3 % 2) as f32 * 0.09,
                0.592,
                0.23 - (i / 6) as f32 * 0.17,
            )
        } else if let Some(depth) = pane {
            // Start across the face of the pane, including its lower edge.
            if broken {
                Vec3::new(
                    0.14 * (i % 6) as f32 - 0.35,
                    height * (0.30 + 0.15 * (i / 6) as f32),
                    depth,
                )
            } else {
                Vec3::new(-0.06, height * 0.51, depth)
            }
        } else if broken {
            dir * (0.12 + 0.26 * variation) + Vec3::Y * height * (0.55 + 0.44 * variation)
        } else {
            Vec3::new(-0.12, height, 0.06)
        };
        let distance = if fruit {
            0.45 + variation * 0.43
        } else {
            0.28 + variation * 0.43
        };
        let mut to = dir * distance + Vec3::Y * (0.201 + size.z * 0.5);
        if let Some(depth) = pane {
            to.x = from.x + 0.32 * dir.x;
            to.z = depth + 0.46 * dir.z;
        }
        // A fragment that remains after the impact must stay on its own
        // rubble. Neighbouring cells can be water, a cutaway or empty air.
        let keep = broken && (i % 3 == 0 || fruit && i % 2 == 0);
        if keep {
            let margin = 0.49 - 0.5 * size.xy().length();
            to.x = to.x.clamp(-margin, margin);
            to.z = to.z.clamp(-margin, margin);
        }
        let from = from.with_y(from.y.max(to.y));
        commands.spawn((
            Name::new(name),
            ChildOf(root),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Piece::Fragment {
                from,
                to,
                size,
                lift: 0.5 + 1.18 * variation,
                spin: angle,
                keep,
            },
        ));
    }
    // A snapped pane or a bent metal panel does not throw masonry dust.
    if glass || surface.debris == Debris::Metal {
        return;
    }
    for i in 0..if broken { 13 } else { 5 } {
        let a = seed + i as f32 * 2.4;
        let size = (0.39 + 0.07 * (i % 5) as f32) * if broken { 1. } else { 0.52 };
        let offset = Vec3::new(a.cos() * 0.58, 0.18 + (i % 3) as f32 * 0.14, a.sin() * 0.58);
        commands.spawn((
            Name::new("Settling dust"),
            ChildOf(root),
            NotShadowCaster,
            Mesh3d(p.grain.clone()),
            MeshMaterial3d(p.haze[0].clone()),
            Piece::Puff {
                offset,
                size,
                delay: 0.03 * (i % 6) as f32,
            },
        ));
    }
}

fn flight(from: Vec3, to: Vec3, lift: f32, age: f32) -> (Vec3, f32) {
    let g = 9.81;
    let speed = (lift * lift + 2. * g * (from.y - to.y).max(0.)).sqrt();
    let land = (speed + lift) / g;
    let hop = 0.32 * speed;
    let bounce = (age - land).clamp(0., 2. * hop / g);
    let y = if age < land {
        from.y + lift * age - 0.5 * g * age * age
    } else {
        to.y + hop * bounce - 0.5 * g * bounce * bounce
    };
    let progress = (age / (land + 0.32)).min(1.);
    let travel = 1. - (1. - progress).powi(2);
    (from.lerp(to, travel).with_y(y), travel)
}

pub(crate) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    sight: Sight,
    p: Res<Palette>,
    mut impacts: Query<(Entity, &Children, &mut Impact)>,
    mut pieces: Query<(
        &Piece,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    const SETTLED: f32 = 1.35;
    for (root, children, mut impact) in &mut impacts {
        impact.age += time.delta_secs();
        let visible = sight.shows(impact.pos);
        let age = if visible { impact.age } else { SETTLED };
        let finished = age >= SETTLED;
        let mut retained = false;
        for &entity in children {
            let Ok((piece, mut transform, mut paint)) = pieces.get_mut(entity) else {
                continue;
            };
            let keep = match *piece {
                Piece::Panel { section, rest } => {
                    let cloth = matches!(section, Section::Canvas(_));
                    if !cloth && age >= 0.47 {
                        commands.entity(entity).despawn();
                        continue;
                    }
                    *transform = section.collapse(rest, age);
                    cloth
                }
                Piece::Fragment {
                    from,
                    to,
                    size,
                    lift,
                    spin,
                    keep,
                } => {
                    let (position, u) = flight(from, to, lift, age);
                    let scale = if keep {
                        1.
                    } else {
                        ((1.29 - age) * 4.).clamp(0.001, 1.)
                    };
                    *transform = Transform::from_translation(position)
                        .with_rotation(Quat::from_euler(
                            EulerRot::YXZ,
                            spin + u * PI,
                            FRAC_PI_2 + (1. - u) * 8.,
                            (1. - u) * spin,
                        ))
                        .with_scale(size * scale);
                    keep
                }
                Piece::Puff {
                    offset,
                    size,
                    delay,
                } => {
                    let t = ((age - delay) / 1.15).clamp(0., 1.);
                    let opacity = (t * 8.).min(1.) * (1. - t).powi(2);
                    let diameter = (size * t.sqrt() * 1.65).max(0.001);
                    *transform = Transform::from_translation(
                        Vec3::Y * 0.27 + offset * t.sqrt() + Vec3::X * t * 0.19,
                    )
                    .with_scale(Vec3::new(diameter, diameter * 0.76, diameter));
                    paint.0 = p.haze[(opacity * 11.) as usize].clone();
                    false
                }
            };
            if finished {
                if keep {
                    commands.entity(entity).remove::<Piece>();
                    retained = true;
                } else {
                    commands.entity(entity).despawn();
                }
            }
        }
        if finished {
            if retained {
                commands.entity(root).remove::<Impact>();
            } else {
                commands.entity(root).despawn();
            }
        }
    }
}
