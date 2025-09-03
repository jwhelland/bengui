use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use bevy_renet::RenetServerPlugin;
use bevy_renet::netcode::NetcodeServerPlugin;
use bevy_renet::renet::{ConnectionConfig, DefaultChannel, RenetServer, ServerEvent};
use protocol::{ClientCommand, PROTOCOL_ID, SERVER_ADDR, ServerMessage, decode, encode};
use renet_netcode::{NetcodeServerTransport, ServerAuthentication, ServerConfig};
use std::net::UdpSocket;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Component, Debug, Default, Clone, Copy)]
struct Position(Vec2);

#[derive(Component, Debug, Default, Clone, Copy)]
struct Velocity(Vec2);

fn spawn(mut commands: Commands) {
    commands.spawn((Position(Vec2::new(0.0, 0.0)), Velocity(Vec2::new(1.0, 0.5))));
    commands.spawn((
        Position(Vec2::new(5.0, -2.0)),
        Velocity(Vec2::new(-0.5, 1.0)),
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

fn handle_server_events(mut events: EventReader<ServerEvent>) {
    for event in events.read() {
        match event {
            ServerEvent::ClientConnected { client_id } => {
                info!("Client {client_id} connected");
            }
            ServerEvent::ClientDisconnected { client_id, reason } => {
                info!("Client {client_id} disconnected: {reason}");
            }
        }
    }
}

fn receive_client_commands(mut server: ResMut<RenetServer>, mut q: Query<(Entity, &mut Velocity)>) {
    for client_id in server.clients_id() {
        while let Some(bytes) = server.receive_message(client_id, DefaultChannel::ReliableOrdered) {
            if let Some(cmd) = decode::<ClientCommand>(&bytes) {
                match cmd {
                    ClientCommand::SetVelocity { entity_id, vel } => {
                        for (e, mut v) in &mut q {
                            if e.index() == entity_id {
                                v.0 = Vec2::new(vel[0], vel[1]);
                            }
                        }
                    }
                }
            }
        }
    }
}

fn broadcast_positions(mut server: ResMut<RenetServer>, q: Query<(Entity, &Position)>) {
    let list: Vec<(u32, [f32; 2])> = q.iter().map(|(e, p)| (e.index(), [p.0.x, p.0.y])).collect();
    let msg = ServerMessage::PositionUpdate(list);
    let bytes = encode(&msg);
    server.broadcast_message(DefaultChannel::Unreliable, bytes);
}

fn main() {
    let mut app = App::new();

    // Core + networking plugins
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        ))),
        RenetServerPlugin,
        NetcodeServerPlugin,
    ));

    // Renet server resource
    let server = RenetServer::new(ConnectionConfig::default());
    app.insert_resource(server);

    // Netcode transport resource
    let server_addr = SERVER_ADDR.parse().expect("valid server addr");
    let socket = UdpSocket::bind(server_addr).expect("bind udp");
    let server_config = ServerConfig {
        current_time: SystemTime::now().duration_since(UNIX_EPOCH).unwrap(),
        max_clients: 64,
        protocol_id: PROTOCOL_ID,
        public_addresses: vec![server_addr],
        authentication: ServerAuthentication::Unsecure,
    };
    let transport = NetcodeServerTransport::new(server_config, socket).expect("transport");
    app.insert_resource(transport);

    // Gameplay systems
    app.add_systems(Startup, spawn)
        .add_systems(
            Update,
            (
                integrate,
                log_positions,
                handle_server_events,
                receive_client_commands,
                broadcast_positions,
            ),
        )
        .run();
}
