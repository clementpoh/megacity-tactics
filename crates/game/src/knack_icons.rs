//! Shared monochrome marks for the office ledger and tactical forecasts.
use bevy::prelude::*;
use sim::soldiers::Knack;

#[derive(Resource, Clone)]
pub(crate) struct KnackIcons([Handle<Image>; Knack::ALL.len()]);

impl FromWorld for KnackIcons {
    fn from_world(world: &mut World) -> Self {
        let assets = world
            .get_resource::<AssetServer>()
            .filter(|_| world.contains_resource::<Assets<Image>>());
        Self(Knack::ALL.map(|k| {
            assets
                .map(|server| server.load(path(k)))
                .unwrap_or_default()
        }))
    }
}

fn path(k: Knack) -> String {
    format!(
        "knacks/{}.png",
        k.name()
            .to_ascii_lowercase()
            .replace(' ', "-")
            .replace('’', "")
            .replace('é', "e")
            .replace('à', "a")
    )
}

impl KnackIcons {
    pub fn icon(&self, k: Knack, size: f32, color: Color) -> impl Bundle {
        (
            ImageNode::new(self.0[k as usize].clone()).with_color(color),
            Name::new(k.name()),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.,
                ..default()
            },
        )
    }
}

#[test]
fn each_knack_has_a_distinct_png_in_the_asset_root() {
    let icons = Knack::ALL.map(|k| std::fs::read(crate::asset_root().join(path(k))).unwrap());
    for (i, png) in icons.iter().enumerate() {
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(!icons[..i].contains(png));
    }
}
