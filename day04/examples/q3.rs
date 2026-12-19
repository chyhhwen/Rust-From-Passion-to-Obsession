//! Day 4 題 3（挑戰）參考解答
//!
//! 執行：cargo run --example q3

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

/// 每 4 幀「存檔」一次：印出存了什麼
fn autosave(mut frames: Local<u32>, clock: Res<Clock>) {
    // Local 用起來像 &mut u32：要改裡面的值就寫 *frames
    *frames += 1;
    if frames.is_multiple_of(4) {
        println!(
            "存檔：第 {} 天 {:02}:00",
            clock.day,
            (clock.tod * 24.0) as u32
        );
    }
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
