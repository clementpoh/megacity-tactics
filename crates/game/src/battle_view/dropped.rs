//! Gear on the floor (ADR 0024), shown with the same pictures as the equipment screen.
use super::*;
use crate::symbols::{Gear, Symbols, item_name};
use sim::equipment::Item;
use std::collections::BTreeMap;

/// The pictures on one tile lie side by side.
const PLACES: [Vec2; 4] = [
    Vec2::new(-0.23, -0.2),
    Vec2::new(0.23, 0.2),
    Vec2::new(0.23, -0.2),
    Vec2::new(-0.23, 0.2),
];

/// One picture on the map, and everything that decides how it is drawn.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) struct Picture {
    at: GridPos,
    item: Item,
    place: Option<usize>,
}

impl Picture {
    /// Flat on the floor, with its top edge away from the camera.
    fn lie(&self, storey: crate::view::Storey, facing: f32) -> Transform {
        let turn = Quat::from_rotation_y(facing);
        let offset = self.place.map_or(Vec2::ZERO, |i| PLACES[i]);
        let floor = storey
            .centre(self.at)
            .with_y(storey.floor(self.at.z) + 0.04);
        Transform::from_translation(floor + turn * Vec3::new(offset.x, 0., offset.y))
            .with_rotation(turn * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
    }
}

/// "Marksman rifle, Vest", for the tile description.
pub(super) fn summary(b: &Battle, at: GridPos) -> Option<String> {
    let items = b.dropped().iter().filter(|d| d.at == at).map(|d| d.item);
    let names: Vec<_> = order(items.collect()).into_iter().map(item_name).collect();
    (!names.is_empty()).then(|| format!("On the floor · {}", names.join(", ")))
}

/// The scarce things first, each kind once.
fn order(mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by_key(|item| (item.stock().is_none(), *item));
    items.dedup();
    items
}

/// Gear as the player last saw it, so it stays put when nobody is looking.
fn pictures(memory: &FogMemory, shown: impl Fn(GridPos) -> bool) -> Vec<Picture> {
    let mut piles: BTreeMap<GridPos, Vec<Item>> = BTreeMap::new();
    for (at, item) in memory.gear().filter(|&(at, _)| shown(at)) {
        piles.entry(at).or_default().push(item);
    }
    let mut out = Vec::new();
    for (at, items) in piles {
        let items = order(items);
        let alone = items.len() == 1;
        for (i, item) in items.into_iter().take(PLACES.len()).enumerate() {
            let place = (!alone).then_some(i);
            out.push(Picture { at, item, place });
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync(
    mut commands: Commands,
    sim: Res<BattleSim>,
    (memory, cut, playback): (
        Res<FogMemory>,
        Option<Res<crate::cutaway::Cutaway>>,
        Option<Res<CombatPlayback>>,
    ),
    view: Option<Res<View>>,
    symbols: Option<Res<Symbols>>,
    images: Option<Res<Assets<Image>>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut current: Query<(Entity, &Picture, &mut Transform)>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    guns: Query<(Entity, &GunVisual)>,
) {
    // A shot shows its victim fall before their gear appears.
    if sim.shot_in_progress(playback.as_deref()) {
        return;
    }
    // What a body held is on the floor now.
    if let Some(battle) = sim.battle().filter(|b| b.leaves_gear()) {
        for (gun, visual) in &guns {
            if battle.body(visual.0).is_some() {
                commands.entity(gun).despawn();
            }
        }
    }
    let shown = |at: GridPos| {
        view.as_ref().is_none_or(|v| v.0.shows(at.z)) && cut.as_ref().is_none_or(|c| !c.hides(at))
    };
    let mut wanted = if sim.battle().is_some() {
        pictures(&memory, shown)
    } else {
        Vec::new()
    };
    // Turn each card upright for the player, however the camera has orbited.
    let facing = camera.iter().next().map_or(0., |eye| {
        let ahead = eye.forward();
        f32::atan2(-ahead.x, -ahead.z)
    });
    let storey = sim.storey();
    for (entity, picture, mut transform) in &mut current {
        match wanted.iter().position(|w| w == picture) {
            Some(i) => {
                wanted.swap_remove(i);
                let placed = picture.lie(storey, facing);
                if *transform != placed {
                    *transform = placed;
                }
            }
            None => commands.entity(entity).despawn(),
        }
    }
    let (Some(symbols), Some(images), Some(mut meshes), Some(mut materials)) =
        (symbols, images, meshes, materials)
    else {
        return;
    };
    let sheet = symbols.small_gear_sheet();
    let Some(size) = images.get(&sheet).map(Image::size_f32) else {
        return;
    };
    for picture in wanted {
        let width = if picture.place.is_some() { 0.46 } else { 0.8 };
        let card = Rectangle::new(width, width * Gear::SIZE.y / Gear::SIZE.x);
        let area = Gear::from(picture.item).rect(Gear::SMALL);
        let (min, max) = (area.min / size, area.max / size);
        let mut mesh = Mesh::from(card);
        // Rectangle lists its corners from the top right, anticlockwise.
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_UV_0,
            vec![
                [max.x, min.y],
                [min.x, min.y],
                [min.x, max.y],
                [max.x, max.y],
            ],
        );
        let mut paint = |base_color_texture, base_color, alpha_mode| {
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color,
                base_color_texture,
                alpha_mode,
                unlit: true,
                ..default()
            }))
        };
        // Pale gear needs a dark card on a pale floor.
        let back = paint(None, hud::SLATE.with_alpha(1.), AlphaMode::Opaque);
        let front = paint(Some(sheet.clone()), Color::WHITE, AlphaMode::Blend);
        commands
            .spawn((
                Name::new(format!("Dropped {}", item_name(picture.item))),
                picture,
                Mesh3d(meshes.add(Mesh::from(card))),
                back,
                picture.lie(storey, facing),
            ))
            .with_child((
                Mesh3d(meshes.add(mesh)),
                front,
                Transform::from_xyz(0., 0., 0.01),
            ));
    }
}
