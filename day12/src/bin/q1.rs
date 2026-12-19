//! Day 12 題 1：自己的材質
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! MINI_SHOT=shot.png cargo run --bin q1：第 60 幀截一張圖存起來，然後結束。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::shader::ShaderRef;
use day12::cam::{CamPlugin, Me};
use day12::mesh::{build, to_mesh};
use day12::terrain::generate;
use day12::world::{CW, World};

/// 自己的材質：只有一個色調。#[uniform(0)] 表示放進第 0 號 binding
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct TintMaterial {
    #[uniform(0)]
    tint: LinearRgba,
}

impl Material for TintMaterial {
    /// 片段著色器在哪裡（從 assets/ 算起）
    fn fragment_shader() -> ShaderRef {
        todo!("回傳 \"shaders/q1.wesl\".into()")
    }
}

/// 傍晚的色調：紅多、藍少
fn tint() -> TintMaterial {
    todo!("回傳色調 (1.0, 0.85, 0.7) 的 TintMaterial")
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<TintMaterial>>,
) {
    let mut w = World::default();
    for cz in -3..=3 {
        for cx in -3..=3 {
            w.chunks.insert((cx, cz), generate((cx, cz), 1));
        }
    }
    let t = tint();
    let c = t.tint;
    // 25 塊都用同一份材質：handle 複製幾份都指到同一個
    let mat = materials.add(t);
    let mut faces = 0;
    for cz in -2..=2 {
        for cx in -2..=2 {
            let m = build(&w, (cx, cz));
            faces += m.idx.len() / 6;
            commands.spawn((
                Mesh3d(meshes.add(to_mesh(m))),
                MeshMaterial3d(mat.clone()),
                Transform::from_xyz((cx * CW) as f32, 0.0, (cz * CW) as f32),
            ));
        }
    }
    println!(
        "25 塊一共 {faces} 面，材質 {} 份（色調 {:.2}, {:.2}, {:.2}）",
        materials.len(),
        c.red,
        c.green,
        c.blue
    );
    commands.spawn((
        Me {
            yaw: -0.6,
            pitch: -0.35,
        },
        Camera3d::default(),
        Transform::from_xyz(-30.0, 45.0, 30.0).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            -0.6,
            -0.35,
            0.0,
        )),
    ));
}

/// MINI_SHOT 有設：第 60 幀截圖，第 90 幀結束
fn shot(mut commands: Commands, frames: Res<FrameCount>, mut exit: MessageWriter<AppExit>) {
    let Ok(path) = std::env::var("MINI_SHOT") else {
        return;
    };
    if frames.0 == 60 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
    if frames.0 == 90 {
        exit.write(AppExit::Success);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        // 自己的材質要自己加外掛：它會準備著色器、管線、把材質傳上 GPU
        .add_plugins(MaterialPlugin::<TintMaterial>::default())
        .add_plugins(CamPlugin)
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, setup)
        .add_systems(Update, shot)
        .run();
}
