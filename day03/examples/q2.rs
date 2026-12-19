//! Day 3 題 2 參考解答
//!
//! 執行：cargo run --example q2

use bevy::prelude::*;

#[derive(Component)]
struct Mob;

#[derive(Component)]
struct Player;

fn setup(mut commands: Commands) {
    commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 0.0)));
    commands.spawn((Mob, Name::new("赤鬼"), Transform::from_xyz(5.0, 0.0, 0.0)));
}

/// 每一幀：每隻怪物往玩家走一格
///
/// 兩個參數都碰到 Transform，其中一個還要改。Bevy 不知道「玩家」和「怪物」會不會是同一個實體，
/// 所以要用 Without<Mob> 跟它保證：玩家這邊一定沒有 Mob，兩邊碰不到同一個 Transform。
/// 玩家只有一個，用 Single 比 Query 再 single() 簡單。
fn chase(
    player: Single<&Transform, (With<Player>, Without<Mob>)>,
    mut mobs: Query<&mut Transform, With<Mob>>,
) {
    let p = player.translation;
    for mut t in &mut mobs {
        let step = (p - t.translation).clamp_length_max(1.0);
        t.translation += step;
    }
}

fn report(mobs: Query<(&Name, &Transform), With<Mob>>) {
    for (name, t) in &mobs {
        println!("{name}：離玩家 {} 格", t.translation.length());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, chase)
        .add_systems(Last, report);

    for _ in 0..3 {
        app.update();
    }
}
