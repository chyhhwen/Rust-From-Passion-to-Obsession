//! Day 29 題 2 參考解答
//!
//! 執行：cargo run --example q2
//!
//! 題 1 的完整版拆成好幾個檔：每一件事一個檔、一個 Plugin，main.rs 只負責把它們接起來。
//! 玩法跟題 1 一樣。MINI_SHOT=shot.png cargo run --example q2 也跟題 1 一樣。
//!
//! examples/q2/
//!   main.rs   接起來
//!   dig.rs    挖和放（DigPlugin）
//!   save.rs   存檔（SavePlugin）
//!   fps.rs    量幀數（FpsPlugin）
//!   shot.rs   截圖（ShotPlugin）

mod dig;
mod fps;
mod save;
mod shot;

use bevy::prelude::*;
use day29::mobs::MobsPlugin;
use day29::sky::SkyPlugin;
use day29::stream::StreamPlugin;
use day29::walk::{WalkPlugin, spawn_player};

fn setup(mut commands: Commands) {
    spawn_player(&mut commands, [-0.5, 64.0, 18.5], 2.2, -0.2);
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "迷你方塊世界".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((StreamPlugin, WalkPlugin, MobsPlugin, SkyPlugin))
        .add_plugins((
            dig::DigPlugin,
            save::SavePlugin {
                dir: std::env::temp_dir().join("mini-world-day29"),
            },
            fps::FpsPlugin,
            shot::ShotPlugin,
        ))
        .add_systems(Startup, setup)
        .run();
}
