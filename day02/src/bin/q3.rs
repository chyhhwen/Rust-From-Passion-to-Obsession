//! Day 2 題 3（挑戰）：有設 MINI_FPS 才每秒印一次幀數
//!
//! 執行你的練習：MINI_FPS=1 cargo run --bin q3
//! 參考解答：examples/q3.rs（MINI_FPS=1 cargo run --example q3）
//!
//! Windows 的 PowerShell 要先打 $env:MINI_FPS=1，再 cargo run --bin q3。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code)]

use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// 每一幀把經過的時間加起來，滿 1 秒就印一行「幾幀/秒」，再從頭算。
///
/// `Local` 是只有這個系統自己看得到的變數，跨幀會留著（第 4 天會細講）。
/// 這裡的 (u32, f32) 是「這一秒跑了幾幀、已經過了幾秒」。
fn fps_log(time: Res<Time<Real>>, mut acc: Local<(u32, f32)>) {
    todo!(
        "題 3：幀數加一、時間加上 time.delta_secs()；滿 1 秒就印出 [fps] 和幾幀/秒，再把 acc 歸零"
    )
}

/// 跑滿 3 秒就結束
fn stop_after_3s(time: Res<Time<Real>>, mut exit: MessageWriter<AppExit>) {
    if time.elapsed_secs() >= 3.0 {
        println!("跑完 3 秒");
        exit.write(AppExit::Success);
    }
}

/// 做出這一題的 App
fn build() -> App {
    let mut app = App::new();
    // MinimalPlugins 預設一幀跑完馬上跑下一幀；這裡改成每秒最多 60 幀，像一般的遊戲
    app.add_plugins(
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        ))),
    )
    .add_systems(Update, stop_after_3s);
    todo!(
        "題 3：把 fps_log 加進 Last，而且只在環境變數 MINI_FPS 有設的時候才跑（用 .run_if），再回傳 app"
    )
}

fn main() {
    build().run();
}
