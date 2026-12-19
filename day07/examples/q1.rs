//! Day 7 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::input::InputPlugin;
use bevy::prelude::*;

/// 自己（相機）面向哪裡。yaw 是左右轉了幾弧度：0 是看著 -z，往左轉是正的
#[derive(Component, Default)]
struct Me {
    yaw: f32,
}

/// 每一幀最多走幾格
const SPEED: f32 = 1.0;

/// WASD：照面向的方向走。W 是往前、D 是往右
fn walk(keys: Res<ButtonInput<KeyCode>>, me: Single<(&Me, &mut Transform)>) {
    let (me, mut tf) = me.into_inner();
    // mv 是往前後、mu 是往左右：先只看按了哪幾個鍵，都是 -1、0、1
    let mut mv: f32 = 0.0;
    let mut mu: f32 = 0.0;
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
    // 斜著走（同時按 W 和 D）時長度是 √2，要縮回 1，不然斜著走比較快
    let len = (mu * mu + mv * mv).sqrt();
    if len > 1.0 {
        mu /= len;
        mv /= len;
    }
    // 照 yaw 轉成世界的方向：往前是 (-sin, -cos)，往右是 (cos, -sin)
    let (s, c) = me.yaw.sin_cos();
    tf.translation.x += (-s * mv + c * mu) * SPEED;
    tf.translation.z += (-c * mv - s * mu) * SPEED;
}

fn report(me: Single<&Transform, With<Me>>, mut last: Local<Vec3>) {
    let p = me.translation;
    println!(
        "在 ({:.2}, {:.2})，這一幀走了 {:.2} 格",
        p.x,
        p.z,
        p.distance(*last)
    );
    *last = p;
}

fn main() {
    let mut app = App::new();
    // InputPlugin：鍵盤、滑鼠的狀態。DefaultPlugins 裡已經有了
    app.add_plugins((MinimalPlugins, InputPlugin))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Me::default(), Transform::default()));
        })
        .add_systems(Update, walk)
        .add_systems(Last, report);
    app.update();

    // 不開視窗，直接告訴 Bevy「W 被按著」
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyW);
    println!("按住 W：");
    app.update();
    app.update();

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyD);
    println!("再按住 D：");
    app.update();
    app.update();
}
