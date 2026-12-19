//! Day 3 題 2：怪物往玩家靠近
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 這一題的程式看起來沒問題，也編譯得過，但一跑就會停下來。
//! 先跑一次，讀錯誤訊息，再改 chase 的參數，讓它跑得起來。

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
fn chase(player: Query<&Transform, With<Player>>, mut mobs: Query<&mut Transform, With<Mob>>) {
    // single()：這個 Query 應該剛好找到一個實體；找到零個或兩個以上就是 Err
    let p = player.single().expect("要剛好有一個玩家").translation;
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
