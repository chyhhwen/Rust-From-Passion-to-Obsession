//! Day 29 題 2：拆成好幾個檔
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2/（cargo run --example q2）
//!
//! 題 1 的完整版拆成好幾個檔：每一件事一個檔、一個 Plugin，main.rs 只負責把它們接起來。
//! 系統和函式都已經搬到各自的檔了，你要寫每個檔最後的 Plugin::build：這個 Plugin 要放哪些資源、
//! 哪些系統、排在哪個排程。玩法跟題 1 一樣。
//!
//! src/bin/q2/
//!   main.rs   接起來
//!   dig.rs    挖和放（DigPlugin）
//!   save.rs   存檔（SavePlugin）
//!   fps.rs    量幀數（FpsPlugin）
//!   shot.rs   截圖（ShotPlugin）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code, unused_imports)]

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
