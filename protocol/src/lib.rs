use bevy::prelude::*;
use bevy_replicon::prelude::*;

pub mod channels;
pub mod components;

pub use components::*;

pub fn register_protocol(app: &mut App) {
    app
        // Register components for reflection
        .register_type::<Position>()
        .register_type::<NetworkId>()
        
        // Configure component replication
        .replicate::<Position>()
        .replicate::<NetworkId>();
}
