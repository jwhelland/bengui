use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use bevy::remote::http::RemoteHttpPlugin;
use bevy::remote::{BrpError, RemotePlugin};
use serde_json::{Value, json};
use std::net::Ipv4Addr;
use std::time::Duration;

#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component)]
struct Position(Vec2);

#[derive(Component, Reflect, Debug, Default, Clone, Copy)]
#[reflect(Component)]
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

// Custom bevy_remote method: "demo/list_positions"
fn list_positions(_: In<Option<Value>>, world: &mut World) -> Result<Value, BrpError> {
    let mut items = Vec::new();
    let mut q = world.query::<(Entity, &Position)>();
    for (e, p) in q.iter(world) {
        items.push(json!({
            "entity": e.index(),
            "pos": [p.0.x, p.0.y]
        }));
    }
    Ok(Value::Array(items))
}

fn main() {
    App::new()
        .add_plugins((
            // MinimalPlugins already includes ScheduleRunnerPlugin; configure it via `.set(...)`
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 60.0,
            ))),
            // Bevy Remote with a custom method for positions, exposed over HTTP on 127.0.0.1:9000
            RemotePlugin::default().with_method("demo/list_positions", list_positions),
            RemoteHttpPlugin::default()
                .with_address(Ipv4Addr::new(127, 0, 0, 1))
                .with_port(9000),
        ))
        .add_systems(Startup, spawn)
        .add_systems(Update, (integrate, log_positions))
        // Register custom component types for reflection-based remote access
        .register_type::<Position>()
        .register_type::<Velocity>()
        .run();
}
