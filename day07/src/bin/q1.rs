//! Day 7 題 1：WASD 照面向的方向走
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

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
    todo!(
        "題 1：W/S 加減 mv、D/A 加減 mu（宣告成 f32）；斜著走長度大於 1 就縮回 1；再照 yaw 換成 x、z 加到 tf.translation"
    )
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
