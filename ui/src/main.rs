use bevy::prelude::*;
use bevy::time::{Timer, TimerMode};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::error::TryRecvError;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

#[derive(Resource, Clone)]
struct TokioRuntime(Arc<Runtime>);

#[derive(Resource, Clone)]
struct ReqClient(reqwest::Client);

#[derive(Resource, Clone)]
struct RemoteConfig {
    base_url: String,
}

#[derive(Resource, Default)]
struct RemotePositions(HashMap<u32, Vec2>);

#[derive(Resource)]
struct PollTimer(Timer);

#[derive(Resource, Clone)]
struct UpdatesTx(UnboundedSender<Vec<(u32, Vec2)>>);

#[derive(Resource)]
struct UpdatesRx(UnboundedReceiver<Vec<(u32, Vec2)>>);

#[derive(Component)]
struct RemoteSprite {
    entity_id: u32,
}

fn setup(mut commands: Commands) {
    // 2D camera (0.16+: Camera2d is a component)
    commands.spawn((Camera2d, Camera::default(), Transform::default()));

    // Async runtime + networking resources
    let rt = Runtime::new().expect("create tokio runtime");
    let (tx, rx) = unbounded_channel();

    commands.insert_resource(TokioRuntime(Arc::new(rt)));
    commands.insert_resource(ReqClient(reqwest::Client::new()));
    commands.insert_resource(RemoteConfig {
        base_url: "http://127.0.0.1:9000".to_string(),
    });
    commands.insert_resource(UpdatesTx(tx));
    commands.insert_resource(UpdatesRx(rx));
    commands.insert_resource(RemotePositions::default());
    commands.insert_resource(PollTimer(Timer::from_seconds(0.25, TimerMode::Repeating)));
}

// Periodically poll the engine's bevy_remote HTTP endpoint for positions
fn poll_engine_positions(
    time: Res<Time>,
    mut timer: ResMut<PollTimer>,
    rt: Res<TokioRuntime>,
    client: Res<ReqClient>,
    config: Res<RemoteConfig>,
    tx: Res<UpdatesTx>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    let client = client.0.clone();
    let url = format!("{}/", config.base_url.trim_end_matches('/'));
    let tx = tx.0.clone();

    rt.0.spawn(async move {
        let body = serde_json::json!({
            "jsonrpc": "2.0",
            "method": "demo/list_positions",
            "id": 1,
            "params": null
        });

        if let Ok(resp) = client.post(url).json(&body).send().await {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                let mut out: Vec<(u32, Vec2)> = Vec::new();
                if let Some(arr) = val.get("result").and_then(|r| r.as_array()) {
                    for item in arr {
                        let eid = item.get("entity").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        let pos = item
                            .get("pos")
                            .and_then(|p| p.as_array())
                            .cloned()
                            .unwrap_or_default();
                        let x = pos.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let y = pos.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        out.push((eid, Vec2::new(x, y)));
                    }
                }
                let _ = tx.send(out);
            }
        }
    });
}

// Drain async updates into a resource
fn apply_remote_updates(mut rx: ResMut<UpdatesRx>, mut positions: ResMut<RemotePositions>) {
    loop {
        match rx.0.try_recv() {
            Ok(list) => {
                for (id, p) in list {
                    positions.0.insert(id, p);
                }
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => break,
        }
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
        .add_plugins((DefaultPlugins,))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (poll_engine_positions, apply_remote_updates, sync_sprites),
        )
        .run();
}
