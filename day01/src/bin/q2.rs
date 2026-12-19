//! Day 1 題 2：天空藍的背景，按 Esc 關視窗
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut)]

use bevy::prelude::*;

/// 背景的顏色。voxel-Bevy 用的是 Color::srgb(0.55, 0.7, 0.9)
fn sky() -> ClearColor {
    todo!("題 2：回傳天空藍的 ClearColor")
}

/// 每一幀都會被呼叫一次：這一幀剛按下 Esc，就送出「結束程式」
fn quit_on_esc(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    todo!("題 2：keys.just_pressed(KeyCode::Escape) 的時候，exit.write(AppExit::Success)")
}

/// 開始時放一台相機。沒有相機，畫面上什麼都不會畫，背景色也不會出現
fn camera(mut commands: Commands) {
    commands.spawn(Camera3d::default());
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
        .insert_resource(sky())
        .add_systems(Startup, camera)
        .add_systems(Update, quit_on_esc)
        .run();
}
