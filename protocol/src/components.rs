use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component, Reflect, Debug, Default, Clone, Copy, Serialize, Deserialize)]
#[reflect(Component)]
pub struct Position(pub Vec2);

#[derive(Component, Reflect, Debug, Default, Clone, Copy, Serialize, Deserialize)]
#[reflect(Component)]
pub struct NetworkId(pub u32);
