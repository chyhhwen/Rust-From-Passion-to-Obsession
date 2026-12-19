//! Day 2 題 1 參考解答
//!
//! 執行：cargo run --example q1

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// 遊戲開始時跑一次
fn hello() {
    println!("世界準備好了");
}

/// 每一幀跑一次
fn tick(frames: Res<FrameCount>) {
    // FrameCount 在每一幀的最後（Last）才加一，所以第一幀的 Update 看到的是 0
    println!("第 {} 幀", frames.0);
}

/// 做出這一題的 App
fn build() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Startup, hello)
        .add_systems(Update, tick);
    app
}

fn main() {
    let mut app = build();
    // app.update() 是「跑一幀」：第一次會先跑 Startup，再跑 Update
    for _ in 0..3 {
        app.update();
    }
}
