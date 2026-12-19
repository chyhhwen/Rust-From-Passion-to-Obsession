//! Day 7 題 2：用滑鼠轉視角，而且不會翻過頭
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::input::InputPlugin;
use bevy::input::mouse::{AccumulatedMouseMotion, MouseMotion};
use bevy::prelude::*;

/// 滑鼠移動 1 個像素，轉幾弧度（跟 voxel-Bevy 一樣）
const MOUSE_SENS: f32 = 0.0025;
/// 抬頭、低頭最多幾弧度：差一點點就是 90 度（π/2 ≈ 1.571）
const PITCH_MAX: f32 = 1.55;

/// 自己記住左右轉了多少（yaw）、上下看了多少（pitch），每一幀再從這兩個數字算出相機的方向
#[derive(Component, Default)]
struct Me {
    yaw: f32,
    pitch: f32,
}

/// 對照組：每一幀直接轉 Transform，不記角度
#[derive(Component)]
struct Naive;

fn look(motion: Res<AccumulatedMouseMotion>, me: Single<(&mut Me, &mut Transform)>) {
    todo!(
        "題 2：yaw 減 d.x * MOUSE_SENS、pitch 減 d.y * MOUSE_SENS 再夾在 ±PITCH_MAX，最後用 Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0) 設 tf.rotation"
    )
}

fn naive_look(motion: Res<AccumulatedMouseMotion>, mut tf: Single<&mut Transform, With<Naive>>) {
    let d = motion.delta;
    tf.rotate_y(-d.x * MOUSE_SENS);
    tf.rotate_local_x(-d.y * MOUSE_SENS);
}

/// 印出相機往上看了幾度、頭頂朝上還是朝下
fn report(me: Single<&Transform, With<Me>>, naive: Single<&Transform, With<Naive>>) {
    let show = |tf: &Transform| {
        let up = tf.forward().y.asin().to_degrees();
        let head = if tf.up().y >= 0.0 {
            "頭頂朝上"
        } else {
            "頭頂朝下"
        };
        format!("仰角 {up:5.1} 度，{head}")
    };
    println!("記角度：{}　直接轉：{}", show(&me), show(&naive));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Me::default(), Transform::default()));
            commands.spawn((Naive, Transform::default()));
        })
        .add_systems(Update, (look, naive_look))
        .add_systems(Last, report);

    // 不開視窗，直接送出「滑鼠往上移了 300 像素」，連送 3 幀
    for _ in 0..3 {
        app.world_mut().write_message(MouseMotion {
            delta: Vec2::new(0.0, -300.0),
        });
        app.update();
    }
}
