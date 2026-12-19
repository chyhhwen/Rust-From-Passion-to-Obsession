//! Day 18 題 1：Query 的順序
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use bevy::prelude::*;

/// 一隻怪物：自己的編號（照生出來的順序）
#[derive(Component)]
struct Mob {
    id: u32,
}

/// 下一隻的編號
#[derive(Resource, Default)]
struct Seq(u32);

/// Query 走一遍，照它給的順序把編號列出來
fn ids(world: &mut World) -> Vec<u32> {
    todo!("用 world.query::<&Mob>() 走一遍，照順序收集編號")
}

/// 這一幀：生一隻新的，然後馬上數一數有幾隻
fn spawn_and_count(mut commands: Commands, mut seq: ResMut<Seq>, q: Query<&Mob>) {
    let before = q.iter().count();
    commands.spawn(Mob { id: seq.0 });
    seq.0 += 1;
    let after = q.iter().count();
    println!("同一個系統裡：生之前 {before} 隻，生之後 {after} 隻");
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).init_resource::<Seq>();
    let w = app.world_mut();
    let mut list = Vec::new();
    for id in 0..6 {
        list.push(w.spawn(Mob { id }).id());
    }
    println!("生了 0..6：{:?}", ids(w));
    // 打倒 1 號和 3 號，再生 6、7 號
    w.despawn(list[1]);
    w.despawn(list[3]);
    w.spawn(Mob { id: 6 });
    w.spawn(Mob { id: 7 });
    println!("拿掉 1、3，再生 6、7：{:?}", ids(w));
    let mut sorted = ids(w);
    sorted.sort();
    println!("照編號排好：{sorted:?}");

    w.resource_mut::<Seq>().0 = 8;
    app.add_systems(Update, spawn_and_count);
    app.update();
    println!("下一幀開始前：{} 隻", ids(app.world_mut()).len());
    app.update();
}
