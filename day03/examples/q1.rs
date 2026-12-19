//! Day 3 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::prelude::*;

/// 「這個實體是怪物」。沒有欄位，只用來分辨，這種元件叫標記（marker）
#[derive(Component)]
struct Mob;

/// 每一幀往前（+z）走幾格
#[derive(Component)]
struct Speed(f32);

/// 開始時生出三隻怪物。一個 tuple 裡的元件會掛在同一個實體上
fn spawn_mobs(mut commands: Commands) {
    commands.spawn((
        Mob,
        Name::new("赤鬼"),
        Speed(1.0),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((
        Mob,
        Name::new("天狗"),
        Speed(2.0),
        Transform::from_xyz(2.0, 0.0, 0.0),
    ));
    commands.spawn((
        Mob,
        Name::new("雪女"),
        Speed(3.0),
        Transform::from_xyz(4.0, 0.0, 0.0),
    ));
}

/// 每一幀：每隻怪物的 z 加上牠的速度
fn walk(mut mobs: Query<(&mut Transform, &Speed), With<Mob>>) {
    // &mut mobs 走過每一個「有 Transform、有 Speed、也有 Mob」的實體
    for (mut t, speed) in &mut mobs {
        t.translation.z += speed.0;
    }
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
