use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use bevy_replicon::prelude::*;
use bevy_replicon_renet::{
    RenetChannelsExt, RepliconRenetPlugins,
    netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig},
    renet::{ConnectionConfig, RenetServer},
};
use protocol::{register_protocol, Position, NetworkId};
use std::{net::UdpSocket, time::{Duration, SystemTime}};

const PROTOCOL_ID: u64 = 0;

#[derive(Component, Debug, Default, Clone, Copy)]
struct Velocity(Vec2);

fn spawn(mut commands: Commands) {
    // Entity 1 with NetworkId 1 - marked for replication
    commands.spawn((
        Position(Vec2::new(100.0, 100.0)), // Start in visible screen area
        Velocity(Vec2::new(10.0, 5.0)),    // Slower movement - pixels per second
        NetworkId(1),
        Replicated,
    ));
    
    // Entity 2 with NetworkId 2 - marked for replication
    commands.spawn((
        Position(Vec2::new(300.0, 200.0)), // Start in visible screen area
        Velocity(Vec2::new(-5.0, 10.0)),   // Slower movement - pixels per second
        NetworkId(2),
        Replicated,
    ));
}

fn integrate(mut q: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
    let dt = time.delta().as_secs_f32();
    for (mut p, v) in &mut q {
        p.0 += v.0 * dt;
    }
}

fn log_positions(q: Query<&Position>) {
    let positions: Vec<String> = q
        .iter()
        .map(|p| format!("{:.2},{:.2}", p.0.x, p.0.y))
        .collect();
    println!("Positions: [{}]", positions.join(" | "));
}

fn setup_server(mut commands: Commands, channels: Res<RepliconChannels>) {
    let current_time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
    let server_addr = "127.0.0.1:5000".parse().unwrap();
    let socket = UdpSocket::bind(server_addr).unwrap();
    
    let server_config = ServerConfig {
        current_time,
        max_clients: 10,
        protocol_id: PROTOCOL_ID,
        authentication: ServerAuthentication::Unsecure,
        public_addresses: vec![server_addr],
    };
    
    let server = RenetServer::new(ConnectionConfig {
        server_channels_config: channels.server_configs(),
        client_channels_config: channels.client_configs(),
        ..Default::default()
    });

    let transport = NetcodeServerTransport::new(server_config, socket).unwrap();
    
    commands.insert_resource(server);
    commands.insert_resource(transport);
}

fn main() {
    let mut app = App::new();
    
    app.add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 60.0,
            ))),
            RepliconPlugins,
            RepliconRenetPlugins,
        ))
        .add_systems(Startup, (setup_server, spawn).chain())
        .add_systems(Update, (integrate, log_positions));
    
    register_protocol(&mut app);
    
    println!("Starting bevy_replicon server on 127.0.0.1:5000...");
    app.run();
}

