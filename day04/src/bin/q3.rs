//! Day 4 題 3（挑戰）：每 4 幀自動存檔一次
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut)]

use bevy::prelude::*;

#[derive(Resource)]
struct Clock {
    day: u32,
    tod: f32,
}

fn tick(mut clock: ResMut<Clock>) {
    clock.tod += 0.25;
    if clock.tod >= 1.0 {
        clock.tod -= 1.0;
        clock.day += 1;
    }
}

/// 每 4 幀「存檔」一次：印出存了什麼。
///
/// 數到第幾幀用 Local<u32>：只有 autosave 自己看得到，跨幀會留著，一開始是 u32 的預設值 0。
fn autosave(mut frames: Local<u32>, clock: Res<Clock>) {
    todo!("題 3：frames 加一；是 4 的倍數時印出「存檔：第 N 天 HH:00」")
}

/// 另一個系統也用 Local<u32>，但跟 autosave 的那個是兩個不同的變數
fn count_frames(mut n: Local<u32>) {
    *n += 1;
    println!("count_frames 數到 {}", *n);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Clock { day: 1, tod: 0.25 })
        .add_systems(Update, (tick, autosave, count_frames).chain());

    for _ in 0..8 {
        app.update();
    }
}
