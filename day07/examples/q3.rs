//! Day 7 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3
//! 點一下畫面抓住滑鼠，WASD 走、滑鼠看，Esc 放開滑鼠。
//! MINI_FRAMES=300 cargo run --example q3：跑 300 幀自己關掉，印出最後在哪

use bevy::diagnostic::FrameCount;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

const MOUSE_SENS: f32 = 0.0025;
const PITCH_MAX: f32 = 1.55;
/// 每秒走幾格
const SPEED: f32 = 5.0;

#[derive(Component, Default)]
struct Me {
    yaw: f32,
    pitch: f32,
}

/// 放相機、燈，和一片 9×9 的方塊地板，才看得出自己在動
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Me::default(),
        Camera3d::default(),
        Transform::from_xyz(0.0, 2.0, 6.0),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 8000.0,
            ..default()
        },
        Transform::from_xyz(3.0, 10.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let grass = materials.add(Color::srgb(0.35, 0.65, 0.3));
    let dirt = materials.add(Color::srgb(0.55, 0.4, 0.25));
    for x in -4..=4 {
        for z in -4..=4 {
            let m = if (x + z) % 2 == 0 {
                grass.clone()
            } else {
                dirt.clone()
            };
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(m),
                Transform::from_xyz(x as f32, 0.0, z as f32),
            ));
        }
    }
}

fn grabbed(c: &CursorOptions) -> bool {
    c.grab_mode != CursorGrabMode::None
}

/// 點畫面抓住滑鼠，Esc 放開
fn grab_cursor(
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    } else if mouse.just_pressed(MouseButton::Left) && !grabbed(&cursor) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

/// 滑鼠被抓住時才轉視角：不然在視窗外移滑鼠也會轉
fn look(
    cursor: Single<&CursorOptions, With<PrimaryWindow>>,
    motion: Res<AccumulatedMouseMotion>,
    me: Single<(&mut Me, &mut Transform)>,
) {
    if !grabbed(&cursor) {
        return;
    }
    let (mut me, mut tf) = me.into_inner();
    me.yaw -= motion.delta.x * MOUSE_SENS;
    me.pitch = (me.pitch - motion.delta.y * MOUSE_SENS).clamp(-PITCH_MAX, PITCH_MAX);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, me.yaw, me.pitch, 0.0);
}

/// WASD 照面向的方向走，Space 往上、Shift 往下。這次乘上經過的時間：每秒 SPEED 格
fn walk(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, me: Single<(&Me, &mut Transform)>) {
    let (me, mut tf) = me.into_inner();
    let mut mv: f32 = 0.0;
    let mut mu: f32 = 0.0;
    let mut up: f32 = 0.0;
    if keys.pressed(KeyCode::KeyW) {
        mv += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        mv -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        mu += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        mu -= 1.0;
    }
    if keys.pressed(KeyCode::Space) {
        up += 1.0;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        up -= 1.0;
    }
    let len = (mu * mu + mv * mv).sqrt();
    if len > 1.0 {
        mu /= len;
        mv /= len;
    }
    let step = SPEED * time.delta_secs();
    let (s, c) = me.yaw.sin_cos();
    tf.translation.x += (-s * mv + c * mu) * step;
    tf.translation.z += (-c * mv - s * mu) * step;
    tf.translation.y += up * step;
}

fn main() {
    let limit: Option<u32> = std::env::var("MINI_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok());
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, setup)
        // 先處理滑鼠抓放，再轉視角，最後走路：走的方向要用這一幀轉過之後的 yaw
        .add_systems(Update, (grab_cursor, look, walk).chain())
        .add_systems(
            Last,
            move |frames: Res<FrameCount>,
                  me: Single<&Transform, With<Me>>,
                  mut exit: MessageWriter<AppExit>| {
                if let Some(n) = limit
                    && frames.0 >= n
                {
                    let p = me.translation;
                    println!(
                        "跑了 {} 幀，最後在 ({:.1}, {:.1}, {:.1})",
                        frames.0, p.x, p.y, p.z
                    );
                    exit.write(AppExit::Success);
                }
            },
        )
        .run();
}
