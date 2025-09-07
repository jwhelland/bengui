use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_renet::{
    RenetChannelsExt, RepliconRenetPlugins,
    netcode::{ClientAuthentication, NetcodeClientTransport},
    renet::{ConnectionConfig, RenetClient},
};
use protocol::{register_protocol, Position, NetworkId};
use std::{net::UdpSocket, time::SystemTime};

const PROTOCOL_ID: u64 = 0;

#[derive(Component)]
struct SpriteMarker;

fn setup(mut commands: Commands) {
    // 2D camera
    commands.spawn((Camera2d, Camera::default(), Transform::default()));
}

fn setup_client(mut commands: Commands, channels: Res<RepliconChannels>) {
    let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    let client_id = current_time.as_millis() as u64;
    let server_addr = "127.0.0.1:5000".parse().unwrap();
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    
    let authentication = ClientAuthentication::Unsecure {
        client_id,
        protocol_id: PROTOCOL_ID,
        server_addr,
        user_data: None,
    };

    let client = RenetClient::new(ConnectionConfig {
        server_channels_config: channels.server_configs(),
        client_channels_config: channels.client_configs(),
        ..Default::default()
    });

    let transport = NetcodeClientTransport::new(current_time, authentication, socket).unwrap();
    
    commands.insert_resource(client);
    commands.insert_resource(transport);
}

// Create sprites for new replicated entities that don't have them yet
fn handle_new_entities(
    mut commands: Commands,
    new_entities: Query<Entity, (With<NetworkId>, With<Position>, Without<SpriteMarker>)>,
) {
    for entity in &new_entities {
        // Add sprite components to the replicated entity
        commands.entity(entity).insert((
            Sprite::from_color(Color::srgb(1.0, 1.0, 0.0), Vec2::splat(10.0)),
            Transform::default(),
            SpriteMarker,
        ));
    }
}

// Sync sprite positions with replicated Position components
fn sync_sprite_positions(
    mut query: Query<(&mut Transform, &Position), With<SpriteMarker>>,
) {
    for (mut transform, position) in &mut query {
        transform.translation.x = position.0.x;
        transform.translation.y = position.0.y;
        transform.translation.z = 0.0;
    }
}

fn main() {
    let mut app = App::new();
    
    app.add_plugins((
            DefaultPlugins,
            RepliconPlugins,
            RepliconRenetPlugins,
        ))
        .add_systems(Startup, (setup, setup_client).chain())
        .add_systems(Update, (handle_new_entities, sync_sprite_positions));
    
    register_protocol(&mut app);
    
    println!("Starting bevy_replicon client, connecting to 127.0.0.1:5000...");
    app.run();
}
