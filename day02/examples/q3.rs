//! Day 2 題 3（挑戰）參考解答
//!
//! 執行：MINI_FPS=1 cargo run --example q3

use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// 每一幀把經過的時間加起來，滿 1 秒就印一行「幾幀/秒」，再從頭算
fn fps_log(time: Res<Time<Real>>, mut acc: Local<(u32, f32)>) {
    let (n, t) = &mut *acc;
    *n += 1;
    *t += time.delta_secs();
    if *t >= 1.0 {
        println!("[fps] {:.0} 幀/秒", *n as f32 / *t);
        *acc = default();
    }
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
    app.add_plugins(
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / 60.0,
        ))),
    )
    .add_systems(Update, stop_after_3s)
    // Last 是每一幀最後跑的排程；run_if 收一個回傳 bool 的函式，true 這一幀才跑
    .add_systems(
        Last,
        fps_log.run_if(|| std::env::var_os("MINI_FPS").is_some()),
    );
    app
}

fn main() {
    // app.run() 一直跑到有人送出 AppExit
    build().run();
}
