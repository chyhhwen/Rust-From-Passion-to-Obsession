//! Day 3 題 1：生出三隻方塊怪，讓牠們每一幀往前走
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些東西用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code)]

use bevy::prelude::*;

/// 「這個實體是怪物」。沒有欄位，只用來分辨，這種元件叫標記（marker）
#[derive(Component)]
struct Mob;

/// 每一幀往前（+z）走幾格
#[derive(Component)]
struct Speed(f32);

/// 開始時生出三隻怪物：
/// 赤鬼在 x = 0、速度 1；天狗在 x = 2、速度 2；雪女在 x = 4、速度 3。z 都從 0 開始。
fn spawn_mobs(mut commands: Commands) {
    todo!(
        "題 1：用 commands.spawn((Mob, Name::new(\"赤鬼\"), Speed(1.0), Transform::from_xyz(0.0, 0.0, 0.0))) 生出三隻"
    )
}

/// 每一幀：每隻怪物的 z 加上牠的速度
fn walk(mut mobs: Query<(&mut Transform, &Speed), With<Mob>>) {
    todo!("題 1：for (mut t, speed) in &mut mobs，讓 t.translation.z 加上 speed.0")
}

/// 每一幀最後：印出每隻怪物在哪
fn report(mobs: Query<(&Name, &Transform), With<Mob>>) {
    for (name, t) in &mobs {
        println!("{name}：x = {}, z = {}", t.translation.x, t.translation.z);
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, spawn_mobs)
        .add_systems(Update, walk)
        .add_systems(Last, report);

    for f in 0..3 {
        println!("--- 第 {f} 幀");
        app.update();
    }
}
