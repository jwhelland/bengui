use bevy::prelude::*;
use bevy_renet::RenetClientPlugin;
use bevy_renet::netcode::NetcodeClientPlugin;
use bevy_renet::renet::{ConnectionConfig, DefaultChannel, RenetClient};
use protocol::{ClientCommand, PROTOCOL_ID, SERVER_ADDR, ServerMessage, decode, encode};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};
use std::collections::HashMap;
use std::net::UdpSocket;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Resource, Default)]
struct RemotePositions(HashMap<u32, Vec2>);

#[derive(Component)]
struct RemoteSprite {
    entity_id: u32,
}

fn setup(mut commands: Commands) {
    // Camera
    commands.spawn((Camera2d, Camera::default(), Transform::default()));

    // Renet client + transport
    let client = RenetClient::new(ConnectionConfig::default());
    commands.insert_resource(client);

    let authentication = ClientAuthentication::Unsecure {
        server_addr: SERVER_ADDR.parse().expect("valid server addr"),
        client_id: 0,
        user_data: None,
        protocol_id: PROTOCOL_ID,
    };
    let socket = UdpSocket::bind("127.0.0.1:0").expect("bind udp");
    let current_time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let transport =
        NetcodeClientTransport::new(current_time, authentication, socket).expect("transport");
    commands.insert_resource(transport);

    commands.insert_resource(RemotePositions::default());
}

// Receive server->client position updates (Unreliable)
fn receive_positions(mut client: ResMut<RenetClient>, mut positions: ResMut<RemotePositions>) {
    while let Some(bytes) = client.receive_message(DefaultChannel::Unreliable) {
        if let Some(msg) = decode::<ServerMessage>(&bytes) {
            if let ServerMessage::PositionUpdate(list) = msg {
                for (id, p) in list {
                    positions.0.insert(id, Vec2::new(p[0], p[1]));
                }
            }
        }
    }
}

// Optional: send a reliable control command when Space is pressed
fn send_control(
    kb: Res<ButtonInput<KeyCode>>,
    mut client: ResMut<RenetClient>,
    mut toggle: Local<bool>,
) {
    if kb.just_pressed(KeyCode::Space) {
        *toggle = !*toggle;
        let vel = if *toggle { [2.0, 0.0] } else { [-2.0, 0.0] };
        let cmd = ClientCommand::SetVelocity { entity_id: 0, vel };
        client.send_message(DefaultChannel::ReliableOrdered, encode(&cmd));
    }
}

// Create/update sprites to reflect remote positions
fn sync_sprites(
    positions: Res<RemotePositions>,
    mut commands: Commands,
    mut q: Query<(&RemoteSprite, &mut Transform)>,
) {
    use std::collections::HashSet;
    let mut seen: HashSet<u32> = HashSet::new();

    for (marker, mut transform) in &mut q {
        if let Some(pos) = positions.0.get(&marker.entity_id) {
            transform.translation.x = pos.x;
            transform.translation.y = pos.y;
            seen.insert(marker.entity_id);
        }
    }

    for (id, pos) in positions.0.iter() {
        if !seen.contains(id) {
            commands.spawn((
                Sprite::from_color(Color::srgb(1.0, 1.0, 0.0), Vec2::splat(10.0)),
                Transform::from_translation(Vec3::new(pos.x, pos.y, 0.0)),
                RemoteSprite { entity_id: *id },
            ));
        }
    }
}

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, RenetClientPlugin, NetcodeClientPlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, (receive_positions, send_control, sync_sprites))
        .run();
}
