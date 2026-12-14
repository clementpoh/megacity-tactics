//! Model names and the material variants baked from each figure's Sculta source.

use bevy::gltf::Gltf;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Actor {
    Squad,
    Enemy,
    Silt,
    Window,
    Public,
    Staff,
    Press,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Variant {
    Normal,
    Active,
    Burning,
    Leaving,
    Witness,
}

impl Actor {
    pub(crate) const COMBATANTS: [Self; 4] = [Self::Squad, Self::Enemy, Self::Silt, Self::Window];
    pub(crate) const CIVILIANS: [Self; 3] = [Self::Public, Self::Staff, Self::Press];

    pub(crate) fn load(self, server: &AssetServer, variant: Variant) -> Handle<Gltf> {
        server.load(format!("models/{}.glb", self.model_name(variant)))
    }

    pub(crate) fn model_name(self, variant: Variant) -> String {
        let name = match self {
            Self::Squad => "squad",
            Self::Enemy => "enemy",
            Self::Silt => "silt",
            Self::Window => "window",
            Self::Public => "public",
            Self::Staff => "staff",
            Self::Press => "press",
        };
        let suffix = match variant {
            Variant::Normal => "",
            Variant::Active => "-active",
            Variant::Burning => "-burning",
            Variant::Leaving => "-leaving",
            Variant::Witness => "-witness",
        };
        format!("{name}{suffix}")
    }
}
