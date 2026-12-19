//! Day 4 題 2 參考解答
//!
//! 執行：cargo run --example q2

use std::thread::sleep;
use std::time::{Duration, Instant};

use bevy::prelude::*;

/// 時間。只有 clock 要改它
#[derive(Resource, Default)]
struct Clock {
    tod: f32,
}

/// 天氣。只有 weather 要改它
#[derive(Resource, Default)]
struct Weather {
    rain: bool,
}

/// 時間往前走。假裝這要算 100 毫秒
fn clock(mut c: ResMut<Clock>) {
    sleep(Duration::from_millis(100));
    c.tod += 0.1;
}

/// 換天氣。假裝這也要算 100 毫秒
fn weather(mut w: ResMut<Weather>) {
    sleep(Duration::from_millis(100));
    w.rain = !w.rain;
}

fn main() {
    let mut app = App::new();
    // 兩個系統改的是不同的資源，Bevy 就能把它們放在兩條執行緒上同時跑
    app.add_plugins(MinimalPlugins)
        .init_resource::<Clock>()
        .init_resource::<Weather>()
        .add_systems(Update, (clock, weather));

    let start = Instant::now();
    for _ in 0..5 {
        app.update();
    }
    println!("5 幀花了 {:.2} 秒", start.elapsed().as_secs_f32());
}
