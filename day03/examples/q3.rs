//! Day 3 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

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
    for (e, name, hp) in &mobs {
        if hp.0 <= 0 {
            println!("{name} 倒下了");
            // Commands 只是先記下來「要拿掉 e」，這個系統跑完才真的拿掉。
            // 所以在這裡數 mobs，還會數到剛剛那隻。
            commands.entity(e).despawn();
        }
    }
}

/// 這一幀最後還剩幾隻。Query<(), With<Mob>> 什麼都不拿，只用來數
fn report(mobs: Query<(), With<Mob>>) {
    println!("還剩 {} 隻", mobs.iter().count());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, setup)
        // .chain() 除了排順序，也會在 reap 和 report 之間把 Commands 記下來的事做完
        .add_systems(Update, (damage, reap, report).chain());

    for f in 0..4 {
        println!("--- 第 {f} 幀");
        app.update();
    }
}
