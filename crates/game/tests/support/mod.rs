//! Find a shortcut by its actual row, independent of text spacing or node order.
use bevy::prelude::*;
use megacity_tactics::keycap::Keycap;

pub fn shortcut(app: &mut App, key: KeyCode, caption: &str) -> Option<Entity> {
    let world = app.world_mut();
    world
        .query::<(Entity, &Keycap, &ChildOf)>()
        .iter(world)
        .find_map(|(entity, cap, parent)| {
            if *cap != Keycap::Key(key) {
                return None;
            }
            world
                .get::<Children>(parent.parent())?
                .iter()
                .any(|child| {
                    world
                        .get::<Text>(child)
                        .is_some_and(|t| t.starts_with(caption))
                })
                .then_some(entity)
        })
}
