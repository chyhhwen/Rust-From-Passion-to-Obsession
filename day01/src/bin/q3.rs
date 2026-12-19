//! Day 1 題 3（挑戰）：跑幾幀就自己關掉
//!
//! 執行你的練習：MINI_FRAMES=120 cargo run --bin q3
//! 參考解答：examples/q3.rs（MINI_FRAMES=120 cargo run --example q3）
//!
//! Windows 的 PowerShell 要先打 $env:MINI_FRAMES=120，再 cargo run --bin q3。

// 還沒寫完時，有些東西用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// 讀環境變數 MINI_FRAMES。沒設、或不是數字，就回傳 None（一直跑下去）
fn frame_limit() -> Option<u32> {
    todo!("題 3：std::env::var(\"MINI_FRAMES\") 再 parse::<u32>()，失敗就是 None")
}

fn camera(mut commands: Commands) {
    commands.spawn(Camera3d::default());
}

fn main() {
    let limit = frame_limit();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: "迷你方塊世界".into(), ..default() }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, camera)
        // 系統也可以是閉包：move 把 limit 搬進閉包裡，每一幀都看得到它
        .add_systems(Update, move |frames: Res<FrameCount>, time: Res<Time<Real>>, mut exit: MessageWriter<AppExit>| {
            todo!("題 3：limit 是 Some(n) 而且 frames.0 >= n 時，印出跑了幾幀、花了幾秒，再送出 AppExit::Success")
        })
        .run();
}
