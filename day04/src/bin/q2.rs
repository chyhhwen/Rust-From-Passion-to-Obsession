//! Day 4 題 2：兩個不相干的系統，為什麼不能一起跑
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 先跑一次，記下 5 幀花了幾秒。再把 Game 拆開，讓兩個系統一起跑。

use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::prelude::*;

/// 遊戲的所有狀態都放在這一份裡
#[derive(Resource, Default)]
struct Game {
    tod: f32,
    rain: bool,
}

/// 時間往前走。假裝這要算 100 毫秒
fn clock(mut g: ResMut<Game>) {
    sleep(Duration::from_millis(100));
    g.tod += 0.1;
}

/// 換天氣。假裝這也要算 100 毫秒
fn weather(mut g: ResMut<Game>) {
    sleep(Duration::from_millis(100));
    g.rain = !g.rain;
}

fn main() {
    let mut app = App::new();
    // 題 2：把 Game 拆成 Clock 和 Weather 兩份資源，clock 只拿 Clock、weather 只拿 Weather
    app.add_plugins(MinimalPlugins)
        .init_resource::<Game>()
        .add_systems(Update, (clock, weather));

    let start = Instant::now();
    for _ in 0..5 {
        app.update();
    }
    println!("5 幀花了 {:.2} 秒", start.elapsed().as_secs_f32());
}
