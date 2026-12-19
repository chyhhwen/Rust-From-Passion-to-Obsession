//! Day 27 題 2：每秒印一行 fps
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 照 voxel-Bevy 的 `fps_log` 寫一個每秒印一行的系統，放在 Last。不開視窗：
//! 一個「工作」系統用 sleep 假裝每幀要花多少時間，跑兩段各 3 秒：
//! 偶爾一頓（平常 14 毫秒，每 45 幀卡 80 毫秒）、一直很慢（每幀 40 毫秒）。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimePlugin;

/// 這一段每一幀要花多少毫秒：平常、卡的時候、每幾幀卡一次
#[derive(Resource)]
struct Load {
    normal: u64,
    spike: u64,
    every: u32,
    frame: u32,
}

fn work(mut load: ResMut<Load>) {
    load.frame += 1;
    let ms = if load.frame.is_multiple_of(load.every) {
        load.spike
    } else {
        load.normal
    };
    std::thread::sleep(Duration::from_millis(ms));
}

/// 每秒印一行：幀數、平均、最慢一幀、超過 33 毫秒的幀數。
/// 用 `Time<Real>`：真的過了多久（`Time` 在 FixedUpdate 裡是固定的 1/64 秒，量不到卡頓）
fn fps_log(time: Res<Time<Real>>, mut acc: Local<(u32, f32, f32, u32, f32)>) {
    todo!(
        "用 Time<Real> 的 delta：幀數、總毫秒、最慢、超過 33.3 的幀數、經過的秒數存在 Local；滿一秒印一行再歸零"
    )
}

fn run(name: &str, load: Load) {
    println!("--- {name}");
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(load)
        .add_systems(Update, work)
        .add_systems(Last, fps_log);
    // 自己一幀一幀跑，跑滿 3 秒（第一幀的 delta 是 0，多跑一點點）
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(3050) {
        app.update();
    }
}

fn main() {
    run(
        "偶爾一頓",
        Load {
            normal: 14,
            spike: 80,
            every: 45,
            frame: 0,
        },
    );
    run(
        "一直很慢",
        Load {
            normal: 40,
            spike: 40,
            every: 1,
            frame: 0,
        },
    );
}
