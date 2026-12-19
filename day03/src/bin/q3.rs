//! Day 3 題 3（挑戰）：打倒的怪物要拿掉
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut)]

use bevy::prelude::*;

#[derive(Component)]
struct Mob;

#[derive(Component)]
struct Hp(i32);

fn setup(mut commands: Commands) {
    commands.spawn((Mob, Name::new("赤鬼"), Hp(1)));
    commands.spawn((Mob, Name::new("天狗"), Hp(2)));
    commands.spawn((Mob, Name::new("雪女"), Hp(3)));
}

/// 每一幀：每隻怪物扣 1 點血
fn damage(mut mobs: Query<&mut Hp, With<Mob>>) {
    for mut hp in &mut mobs {
        hp.0 -= 1;
    }
}

/// 血量歸零的怪物：印出「○○ 倒下了」，再把整個實體拿掉
fn reap(mut commands: Commands, mobs: Query<(Entity, &Name, &Hp), With<Mob>>) {
    todo!("題 3：hp.0 <= 0 時，println! 再 commands.entity(e).despawn()")
}

/// 這一幀最後還剩幾隻
fn report(mobs: Query<(), With<Mob>>) {
    println!("還剩 {} 隻", mobs.iter().count());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (damage, reap, report).chain());

    for f in 0..4 {
        println!("--- 第 {f} 幀");
        app.update();
    }
}
