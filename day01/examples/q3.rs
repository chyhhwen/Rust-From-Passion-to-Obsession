//! Day 1 題 3（挑戰）參考解答
//!
//! 執行：MINI_FRAMES=120 cargo run --example q3

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;

/// 讀環境變數 MINI_FRAMES。沒設、或不是數字，就回傳 None（一直跑下去）
fn frame_limit() -> Option<u32> {
    std::env::var("MINI_FRAMES").ok()?.parse().ok()
}

fn camera(mut commands: Commands) {
    commands.spawn(Camera3d::default());
}

fn main() {
    let limit = frame_limit();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.55, 0.7, 0.9)))
        .add_systems(Startup, camera)
        .add_systems(
            Update,
            move |frames: Res<FrameCount>,
                  time: Res<Time<Real>>,
                  mut exit: MessageWriter<AppExit>| {
                // FrameCount 從 0 開始數，這一幀還沒算進去，所以用 >=
                if let Some(n) = limit
                    && frames.0 >= n
                {
                    println!("跑了 {} 幀，花了 {:.2} 秒", frames.0, time.elapsed_secs());
                    exit.write(AppExit::Success);
                }
            },
        )
        .run();
}
