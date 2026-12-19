//! Day 2 題 1：開始時跑一次、每一幀跑一次
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 今天的題目都不開視窗：MinimalPlugins 只有時間、幀數和工作執行緒，
//! app.update() 是「跑一幀」，所以可以自己決定跑幾幀。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code)]

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// 遊戲開始時跑一次
fn hello() {
    todo!("題 1：印出「世界準備好了」")
}

/// 每一幀跑一次
fn tick(frames: Res<FrameCount>) {
    todo!("題 1：印出「第 N 幀」，N 是 frames.0")
}

/// 做出這一題的 App
fn build() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    todo!("題 1：把 hello 加進 Startup、tick 加進 Update，再回傳 app")
}

fn main() {
    let mut app = build();
    for _ in 0..3 {
        app.update();
    }
}
